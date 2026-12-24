//! Each limit ends a run of the loop, at the generation at which it holds and
//! not later. The numbers follow from the sizes of the engine: with a
//! population of 20 and one elite, generation 0 evaluates 20 candidates and
//! each later one 19.

use std::cell::Cell;

use gefe_core::{
    ConfigError, Evaluate, Evaluation, Objectives, Probability, ProtocolError, Search, Seed,
    StopReason, Ties, maximize, minimize,
};
use gefe_engine::{Config, Cross, Engine, Limits, Scheme, Tournament};
use gefe_ga::{BitSpace, OnePointCrossover};

use super::{RunError, run};
use crate::problems::{bit_counting, bit_space};

/// More evaluations than any test here comes to. A run that passes it did not
/// end at its limit, and the test fails instead of going on for ever.
const TOO_MANY: u64 = 10_000;

/// Counts how often it evaluated a bit string of an engine of 20.
struct Counted {
    calls: Cell<u64>,
    constant: bool,
}

impl Evaluate<Vec<bool>> for Counted {
    fn objectives(&self) -> Objectives {
        bit_counting().objectives()
    }

    fn evaluate(&self, candidate: &Vec<bool>) -> Evaluation {
        self.calls.set(self.calls.get() + 1);
        assert!(self.calls.get() <= TOO_MANY, "the run went past its limit");
        if self.constant {
            bit_counting().evaluate(&vec![false; candidate.len()])
        } else {
            bit_counting().evaluate(candidate)
        }
    }
}

fn counted(constant: bool) -> Counted {
    Counted {
        calls: Cell::new(0),
        constant,
    }
}

fn engine(objectives: Objectives) -> impl Search<Genotype = Vec<bool>> {
    let space: BitSpace = bit_space().unwrap();
    Engine::new(
        Config::new(20, Scheme::Generational { elites: 1 }, Ties::Older),
        objectives,
        Seed(7),
        space.initializer(),
        Tournament::new(2).unwrap(),
        Cross::new(
            OnePointCrossover,
            Probability::new(0.9).unwrap(),
            space.flip(Probability::new(1.0 / 64.0).unwrap()),
        ),
    )
    .unwrap()
}

// trace: ENG-07 ENG-08
#[test]
fn a_run_ends_at_the_generation_that_reaches_its_target() {
    let evaluator = counted(false);
    let mut search = engine(evaluator.objectives());
    let limits = Limits::through_generation(100).target(48.0).unwrap();
    let outcome = run(&mut search, &evaluator, &limits).unwrap();
    assert_eq!(outcome.reason, StopReason::TargetReached);
    let values: Vec<f64> = outcome
        .reports
        .iter()
        .map(|report| report.champion().unwrap().value())
        .collect();
    let (last, earlier) = values.split_last().unwrap();
    assert!(*last >= 48.0);
    assert!(earlier.iter().all(|&value| value < 48.0));
}

// trace: ENG-07 ENG-08
#[test]
fn a_run_ends_at_its_generation_limit() {
    let evaluator = counted(false);
    let mut search = engine(evaluator.objectives());
    let outcome = run(&mut search, &evaluator, &Limits::through_generation(5)).unwrap();
    assert_eq!(outcome.reason, StopReason::GenerationLimit);
    let generations: Vec<u32> = outcome.reports.iter().map(|r| r.generation()).collect();
    assert_eq!(generations, [0, 1, 2, 3, 4, 5]);
    assert_eq!(evaluator.calls.get(), 20 + 5 * 19);
}

// The run stops before the batch that would pass the limit: not after it,
// and not one batch early where the batch just fits.
// trace: ENG-07 ENG-08 INV-04
#[test]
fn a_run_ends_before_it_would_pass_its_evaluation_limit() {
    for (limit, last, evaluations) in [(100, 4, 96), (114, 4, 96), (115, 5, 115)] {
        let evaluator = counted(false);
        let mut search = engine(evaluator.objectives());
        let limits = Limits::through_generation(100).evaluations(limit).unwrap();
        let outcome = run(&mut search, &evaluator, &limits).unwrap();
        assert_eq!(outcome.reason, StopReason::EvaluationLimit);
        assert_eq!(outcome.reports.last().unwrap().generation(), last);
        assert_eq!(evaluator.calls.get(), evaluations);
    }
}

// Every candidate has the same fitness, so the champion never improves after
// generation 0: three generations of stagnation end the run at generation 3.
// trace: ENG-07 ENG-08
#[test]
fn a_run_ends_when_it_stagnates_for_as_long_as_its_limit() {
    let evaluator = counted(true);
    let mut search = engine(evaluator.objectives());
    let limits = Limits::through_generation(100).stagnation(3).unwrap();
    let outcome = run(&mut search, &evaluator, &limits).unwrap();
    assert_eq!(outcome.reason, StopReason::Stagnation);
    let stagnant: Vec<u32> = outcome.reports.iter().map(|r| r.stagnant()).collect();
    assert_eq!(stagnant, [0, 1, 2, 3]);
}

// trace: ENG-07 INV-04
#[test]
fn an_evaluation_limit_below_the_first_batch_is_refused_before_anything_is_evaluated() {
    let evaluator = counted(false);
    let mut search = engine(evaluator.objectives());
    let limits = Limits::through_generation(100).evaluations(19).unwrap();
    assert_eq!(
        run(&mut search, &evaluator, &limits),
        Err(RunError::Config(ConfigError::conflict(
            "evaluations",
            "batch"
        )))
    );
    assert_eq!(evaluator.calls.get(), 0);
    assert_eq!(search.generation(), None);

    // A limit of the size of the first batch is kept, and the run ends at it.
    let limits = Limits::through_generation(100).evaluations(20).unwrap();
    let outcome = run(&mut search, &evaluator, &limits).unwrap();
    assert_eq!(outcome.reason, StopReason::EvaluationLimit);
    assert_eq!(evaluator.calls.get(), 20);
}

#[test]
fn a_refusal_of_the_protocol_ends_a_run_with_it() {
    let mut search = engine(maximize(|_: &Vec<bool>| 0.0).objectives());
    let evaluator = minimize(|_: &Vec<bool>| 0.0);
    let outcome = run(&mut search, &evaluator, &Limits::through_generation(1));
    assert_eq!(
        outcome,
        Err(RunError::Protocol(ProtocolError::objective_mismatch(0)))
    );
}
