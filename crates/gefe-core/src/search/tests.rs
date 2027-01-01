use std::cell::{Cell, RefCell};
use std::format;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::string::String;
use std::vec;
use std::vec::Vec;

use proptest::prelude::{Just, Strategy, prop_assert, prop_assert_eq};

use super::{Search, step};
use crate::generators::{at_least, count, evaluation, objectives, ties};
use crate::property_config::check;
use crate::{
    BatchCounts, Direction, Evaluate, Evaluation, Fault, Fitness, GenerationReport, Id, Individual,
    MAX_OBJECTIVES, Objective, Objectives, ProtocolError, Ranking, Seed, Ties,
};

// ---------------------------------------------------------------------------
// A small search, and evaluators, for these tests

/// A small search. Its candidates are the numbers 0, 1, 2 and so on, a
/// batch of them in each generation, and each is its own identifier. It
/// keeps the best `keep` of all that it has seen.
#[derive(Debug, Clone)]
struct Small {
    objectives: Objectives,
    ties: Ties,
    keep: usize,
    batch: usize,
    population: Ranking<u64>,
    pending: Vec<u64>,
    last: Option<GenerationReport>,
    broken: Option<ProtocolError>,
    made: u64,
    /// How often `ask` was called.
    asked: u32,
    /// A plan of its own, set by a test: the generation with this number is
    /// its last.
    ends_with: Option<u32>,
    /// A defect, switched on by a test: the search forgets its champion
    /// when it builds a report.
    forgets_its_champion: bool,
    /// A defect, switched on by a test: a check fails when the search
    /// prepares a batch.
    fails_when_asked: bool,
}

/// The check that fails in a search that `fails_when_asked`.
const CAN_PREPARE: &str = "the search of this test can prepare a batch";

impl Small {
    fn new(objectives: Objectives, ties: Ties, keep: usize, batch: usize) -> Small {
        assert!(keep > 0 && batch > 0);
        Small {
            ties,
            keep,
            batch,
            population: Ranking::empty(&objectives),
            pending: Vec::new(),
            last: None,
            broken: None,
            made: 0,
            asked: 0,
            ends_with: None,
            forgets_its_champion: false,
            fails_when_asked: false,
            objectives,
        }
    }

    /// Whether its last generation is completed.
    fn at_the_end(&self) -> bool {
        self.last
            .as_ref()
            .is_some_and(|last| last.next_batch() == 0)
    }
}

impl Search for Small {
    type Genotype = u64;

    fn objectives(&self) -> &Objectives {
        &self.objectives
    }

    fn seed(&self) -> Seed {
        // It draws nothing, and every search has a seed.
        Seed(0)
    }

    fn ask(&mut self) -> &[u64] {
        self.asked += 1;
        if self.pending.is_empty() && self.broken.is_none() && !self.at_the_end() {
            if self.fails_when_asked {
                // `ask` has no error: the batch stays empty, and the next
                // `tell` returns the error.
                self.broken = Some(ProtocolError::broken_invariant(CAN_PREPARE));
            } else {
                self.pending = (self.made..).take(self.batch).collect();
            }
        }
        &self.pending
    }

    fn tell(&mut self, evaluations: Vec<Evaluation>) -> Result<GenerationReport, ProtocolError> {
        if let Some(error) = &self.broken {
            return Err(error.clone());
        }
        if self.at_the_end() {
            return Err(ProtocolError::no_further_generation());
        }
        // A `tell` for which nothing was asked is refused here too.
        let counts = BatchCounts::check(&self.objectives, &self.pending, &evaluations)?;

        let born = self.last.as_ref().map_or(0, |last| last.generation() + 1);
        let next = if self.ends_with == Some(born) {
            0
        } else {
            self.batch
        };
        let mut individuals = self.population.as_slice().to_vec();
        for (candidate, evaluation) in self.pending.iter().zip(evaluations) {
            let id = Id::new(*candidate);
            individuals.push(Individual::new(id, born, &[], *candidate, evaluation));
        }
        let mut population = Ranking::sort(&self.objectives, self.ties, individuals);
        population.truncate(self.keep);

        // It keeps its best, so its best is its champion once it is valid.
        let champion = population.first().filter(|best| best.evaluation().is_ok());
        let champion = if self.forgets_its_champion {
            None
        } else {
            champion
        };
        let report = match &self.last {
            None => GenerationReport::first(counts, &population, champion, next),
            Some(last) => last.next(counts, &population, champion, next),
        };
        match report {
            Ok(report) => {
                self.made += self.pending.len() as u64;
                self.pending.clear();
                self.population = population;
                self.last = Some(report.clone());
                Ok(report)
            }
            Err(error) => {
                self.pending.clear();
                self.broken = Some(error.clone());
                Err(error)
            }
        }
    }

    fn population(&self) -> &[Individual<u64>] {
        self.population.as_slice()
    }

    fn champion(&self) -> Option<&Individual<u64>> {
        self.population
            .first()
            .filter(|best| best.evaluation().is_ok())
    }

    fn generation(&self) -> Option<u32> {
        self.last.as_ref().map(GenerationReport::generation)
    }
}

/// What can be observed of a search: its population, its champion, the
/// number of its last generation, and the batch that it asks for.
type Observed = (
    Vec<Individual<u64>>,
    Option<Individual<u64>>,
    Option<u32>,
    Vec<u64>,
);

fn observed(search: &mut Small) -> Observed {
    (
        search.population().to_vec(),
        search.champion().cloned(),
        search.generation(),
        search.ask().to_vec(),
    )
}

/// An evaluator that gives each candidate the evaluation at its place in a
/// list, from the start again after the last, and records its calls.
struct Listed {
    objectives: Objectives,
    evaluations: Vec<Evaluation>,
    seen: RefCell<Vec<u64>>,
}

impl Listed {
    fn new(objectives: &Objectives, evaluations: &[Evaluation]) -> Listed {
        Listed {
            objectives: objectives.clone(),
            evaluations: evaluations.to_vec(),
            seen: RefCell::new(Vec::new()),
        }
    }

    /// The evaluation of a candidate, without a record of a call.
    fn of(&self, candidate: u64) -> Evaluation {
        let at = usize::try_from(candidate).unwrap() % self.evaluations.len();
        self.evaluations[at].clone()
    }

    fn seen(&self) -> Vec<u64> {
        self.seen.borrow().clone()
    }
}

impl Evaluate<u64> for Listed {
    fn objectives(&self) -> Objectives {
        self.objectives.clone()
    }

    fn evaluate(&self, candidate: &u64) -> Evaluation {
        self.seen.borrow_mut().push(*candidate);
        self.of(*candidate)
    }
}

/// The objectives with the given names and directions.
fn objectives_of(named: &[(&str, Direction)]) -> Objectives {
    let objectives = named.iter().map(|(name, direction)| match direction {
        Direction::Minimize => Objective::minimize(name).unwrap(),
        Direction::Maximize => Objective::maximize(name).unwrap(),
    });
    Objectives::new(objectives.collect()).unwrap()
}

const MIN: Direction = Direction::Minimize;
const MAX: Direction = Direction::Maximize;

fn fit(values: &[f64]) -> Evaluation {
    Ok(Fitness::new(values).unwrap())
}

/// A search of one minimized objective with batches of three, and an
/// evaluator of the same objective.
fn one_objective() -> (Small, Listed) {
    let objectives = objectives_of(&[("error", MIN)]);
    let evaluations = [
        fit(&[5.0]),
        Err(Fault::Budget),
        fit(&[3.0]),
        fit(&[4.0]),
        fit(&[1.0]),
        fit(&[9.0]),
        fit(&[2.0]),
    ];
    let search = Small::new(objectives.clone(), Ties::Older, 2, 3);
    (search, Listed::new(&objectives, &evaluations))
}

// ---------------------------------------------------------------------------
// `step`

// trace: ENG-05
#[test]
fn step_asks_evaluates_each_candidate_once_in_order_and_tells() {
    let (mut search, evaluator) = one_objective();
    assert_eq!(search.generation(), None);

    let first = step(&mut search, &evaluator).unwrap();
    assert_eq!(first.generation(), 0);
    assert_eq!(first.evaluations(), 3);
    assert_eq!((first.batch().evaluated(), first.batch().valid()), (3, 2));
    assert_eq!(first.batch().faults().get(Fault::Budget), 1);
    assert_eq!(
        first.champion().map(|c| (c.id(), c.value())),
        Some((Id::new(2), 3.0))
    );
    // Each candidate of the batch once, in the order of the batch.
    assert_eq!(evaluator.seen(), [0, 1, 2]);
    assert_eq!(search.generation(), Some(0));

    let second = step(&mut search, &evaluator).unwrap();
    assert_eq!(second.generation(), 1);
    assert_eq!(second.evaluations(), 6);
    assert_eq!(
        second.champion().map(|c| (c.id(), c.value())),
        Some((Id::new(4), 1.0))
    );
    assert!(second.improved());
    assert_eq!(evaluator.seen(), [0, 1, 2, 3, 4, 5]);

    let third = step(&mut search, &evaluator).unwrap();
    assert_eq!(third.generation(), 2);
    assert!(!third.improved());
    assert_eq!(third.stagnant(), 1);
    assert_eq!(evaluator.seen(), [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    // The report is the one that the search made.
    assert_eq!(Some(third), search.last);

    let kept: Vec<u64> = search.population().iter().map(|i| *i.genotype()).collect();
    assert_eq!(kept, [4, 6]);
}

#[test]
fn step_evaluates_the_batch_that_was_asked_for_before() {
    // A batch that is pending is the one that `step` evaluates.
    let (mut search, evaluator) = one_objective();
    let asked = search.ask().to_vec();
    assert_eq!(search.ask(), asked);
    step(&mut search, &evaluator).unwrap();
    assert_eq!(evaluator.seen(), asked);
}

// trace: ENG-14 SAF-19
#[test]
fn step_refuses_another_number_of_objectives_before_anything_is_evaluated() {
    let (mut search, _) = one_objective();
    let two = objectives_of(&[("error", MIN), ("size", MIN)]);
    let evaluator = Listed::new(&two, &[fit(&[1.0, 2.0])]);
    let untouched = search.clone();

    let refused = step(&mut search, &evaluator);
    assert_eq!(refused, Err(ProtocolError::objective_count(1, 2)));
    assert_eq!(evaluator.seen(), []);
    // Before the search is asked: it has prepared no batch for this.
    assert_eq!(search.asked, 0);
    assert_eq!(observed(&mut search), observed(&mut untouched.clone()));

    // The other way round, with the numbers the other way round.
    let mut wide = Small::new(two, Ties::Older, 2, 3);
    let one = objectives_of(&[("error", MIN)]);
    let evaluator = Listed::new(&one, &[fit(&[1.0])]);
    let refused = step(&mut wide, &evaluator);
    assert_eq!(refused, Err(ProtocolError::objective_count(2, 1)));
    assert_eq!(evaluator.seen(), []);
    assert_eq!(wide.asked, 0);
    assert_eq!(wide.generation(), None);
}

// trace: ENG-14 SAF-19
#[test]
fn step_refuses_another_name_or_direction_with_the_index_of_the_first() {
    let ours = [("error", MIN), ("size", MIN), ("depth", MAX)];
    let cases: &[(&[(&str, Direction)], u64)] = &[
        // Another name.
        (&[("loss", MIN), ("size", MIN), ("depth", MAX)], 0),
        (&[("error", MIN), ("length", MIN), ("depth", MAX)], 1),
        (&[("error", MIN), ("size", MIN), ("height", MAX)], 2),
        // Another direction.
        (&[("error", MAX), ("size", MIN), ("depth", MAX)], 0),
        (&[("error", MIN), ("size", MAX), ("depth", MAX)], 1),
        (&[("error", MIN), ("size", MIN), ("depth", MIN)], 2),
        // Two differences: the first is named.
        (&[("error", MIN), ("length", MIN), ("depth", MIN)], 1),
        // The same objectives in another order.
        (&[("size", MIN), ("error", MIN), ("depth", MAX)], 0),
    ];
    for (theirs, index) in cases {
        let mut search = Small::new(objectives_of(&ours), Ties::Older, 2, 3);
        let untouched = search.clone();
        let evaluator = Listed::new(&objectives_of(theirs), &[fit(&[1.0, 2.0, 3.0])]);
        let refused = step(&mut search, &evaluator);
        assert_eq!(
            refused,
            Err(ProtocolError::objective_mismatch(*index)),
            "{theirs:?}"
        );
        assert_eq!(evaluator.seen(), [], "{theirs:?}");
        assert_eq!(search.asked, 0, "{theirs:?}");
        assert_eq!(observed(&mut search), observed(&mut untouched.clone()));
    }
    // The same objectives are accepted, and the search is asked once.
    let mut search = Small::new(objectives_of(&ours), Ties::Older, 2, 3);
    let evaluator = Listed::new(&objectives_of(&ours), &[fit(&[1.0, 2.0, 3.0])]);
    assert!(step(&mut search, &evaluator).is_ok());
    assert_eq!(search.asked, 1);
}

/// An evaluator that names a fault in front for every third candidate, and
/// records its calls.
struct Thirds {
    seen: RefCell<Vec<u64>>,
    asked_in_front: Cell<u32>,
}

impl Evaluate<u64> for Thirds {
    fn objectives(&self) -> Objectives {
        objectives_of(&[("error", MIN)])
    }

    fn evaluate(&self, candidate: &u64) -> Evaluation {
        self.seen.borrow_mut().push(*candidate);
        if candidate.is_multiple_of(3) {
            Err(Fault::Limit)
        } else {
            fit(&[1.0])
        }
    }

    fn fault_in_front(&self, candidate: &u64) -> Option<Fault> {
        self.asked_in_front.set(self.asked_in_front.get() + 1);
        candidate.is_multiple_of(3).then_some(Fault::Limit)
    }
}

// trace: EVL-11
#[test]
fn step_calls_evaluate_for_every_candidate_whatever_is_named_in_front() {
    let (mut search, _) = one_objective();
    let evaluator = Thirds {
        seen: RefCell::new(Vec::new()),
        asked_in_front: Cell::new(0),
    };
    for _ in 0..2 {
        let report = step(&mut search, &evaluator).unwrap();
        // The candidate with the fault in front has its fault from `evaluate`.
        assert_eq!(report.batch().faults().get(Fault::Limit), 1);
    }
    assert_eq!(*evaluator.seen.borrow(), [0, 1, 2, 3, 4, 5]);
    // And `step` asks no fault in front.
    assert_eq!(evaluator.asked_in_front.get(), 0);
}

/// An evaluator that panics at one candidate.
struct PanicsAt(u64);

impl Evaluate<u64> for PanicsAt {
    fn objectives(&self) -> Objectives {
        objectives_of(&[("error", MIN)])
    }

    fn evaluate(&self, candidate: &u64) -> Evaluation {
        assert!(*candidate != self.0, "the evaluator of this test panics");
        fit(&[1.0])
    }
}

// trace: ENG-14 SAF-19 SAF-22
#[test]
fn step_returns_the_width_error_of_an_evaluator_that_states_one_objective_and_returns_two_values() {
    let (mut search, good) = one_objective();
    step(&mut search, &good).unwrap();
    let untouched = search.clone();

    // It states the objective of the search, so `step` does not refuse it
    // beforehand. Its second evaluation has two values, and its third none.
    let objectives = objectives_of(&[("error", MIN)]);
    let evaluator = Listed::new(&objectives, &[fit(&[1.0]), fit(&[1.0, 2.0]), fit(&[])]);
    // The second batch is 3, 4, 5, so the candidates get the evaluations
    // at 0, 1 and 2 of the list.
    let refused = step(&mut search, &evaluator);
    assert_eq!(refused, Err(ProtocolError::fitness_width(1, 1, 2)));
    // Each candidate was evaluated: the widths are checked by `tell`.
    assert_eq!(evaluator.seen(), [3, 4, 5]);
    // The search is as it was, and is not broken: it asks for the same
    // batch, and goes on with an evaluator that keeps its word.
    assert_eq!(observed(&mut search), observed(&mut untouched.clone()));
    assert_eq!(search.ask(), [3, 4, 5]);
    let report = step(&mut search, &good).unwrap();
    assert_eq!(report.generation(), 1);
}

// trace: TH-29
#[test]
fn a_panic_of_the_evaluator_passes_through_step() {
    let (mut search, good) = one_objective();
    step(&mut search, &good).unwrap();
    let untouched = search.clone();

    // The second batch is 3, 4, 5.
    let caught = catch_unwind(AssertUnwindSafe(|| step(&mut search, &PanicsAt(4))));
    let payload = caught.expect_err("the panic is not caught by `step`");
    let message = payload.downcast_ref::<&str>().copied();
    assert_eq!(message, Some("the evaluator of this test panics"));

    // The search was asked, and not told: it is as it was.
    assert_eq!(observed(&mut search), observed(&mut untouched.clone()));
    assert_eq!(search.generation(), Some(0));
}

#[test]
fn step_drives_a_search_and_an_evaluator_whose_types_are_not_known() {
    let (mut search, evaluator) = one_objective();
    let search: &mut dyn Search<Genotype = u64> = &mut search;
    let evaluator: &dyn Evaluate<u64> = &evaluator;
    let report = step(search, evaluator).unwrap();
    assert_eq!(report.generation(), 0);
    let report = step(search, evaluator).unwrap();
    assert_eq!(report.generation(), 1);
    assert_eq!(search.generation(), Some(1));
}

// trace: LIM-generations TH-31 SAF-26
#[test]
fn step_and_tell_are_refused_after_the_generation_with_the_largest_number() {
    // No search of that length is run: the last report of a search is
    // moved to the end.
    let (mut search, evaluator) = one_objective();
    let report = step(&mut search, &evaluator).unwrap();
    search.last = Some(report.moved(u32::MAX - 1, 1_000, 0));
    let seen = evaluator.seen();

    // The last generation: it gives no next batch, though the search
    // stated one.
    let last = step(&mut search, &evaluator).unwrap();
    assert_eq!(last.generation(), u32::MAX);
    assert_eq!(last.next_batch(), 0);
    assert_eq!(search.generation(), Some(u32::MAX));
    let seen: Vec<u64> = seen.into_iter().chain([3, 4, 5]).collect();
    assert_eq!(evaluator.seen(), seen);

    // After it the search asks for nothing, and is told nothing.
    let untouched = search.clone();
    assert_eq!(search.ask(), []);
    assert_eq!(
        step(&mut search, &evaluator),
        Err(ProtocolError::no_further_generation())
    );
    assert_eq!(evaluator.seen(), seen);
    assert_eq!(
        search.tell(vec![]),
        Err(ProtocolError::no_further_generation())
    );
    assert_eq!(
        search.tell(vec![fit(&[1.0]); 3]),
        Err(ProtocolError::no_further_generation())
    );
    assert_eq!(observed(&mut search), observed(&mut untouched.clone()));
    assert_eq!(search.generation(), Some(u32::MAX));
}

// trace: ENG-14 SAF-19
#[test]
fn a_search_with_a_failed_check_is_broken_and_step_returns_its_error() {
    let (mut search, evaluator) = one_objective();
    step(&mut search, &evaluator).unwrap();
    search.forgets_its_champion = true;

    // The population has a valid individual, so the first of the checks
    // of the champion fails. The sentence is that of the documentation of
    // a report.
    let error = step(&mut search, &evaluator).unwrap_err();
    let check = "a search whose population has a valid individual has a champion";
    assert_eq!(error, ProtocolError::broken_invariant(check));
    let seen = evaluator.seen();
    assert_eq!(seen, [0, 1, 2, 3, 4, 5]);

    // From then on it asks for nothing, nothing is evaluated, and every
    // `tell` returns the same error.
    assert_eq!(search.ask(), []);
    assert_eq!(step(&mut search, &evaluator), Err(error.clone()));
    assert_eq!(search.tell(vec![]), Err(error.clone()));
    assert_eq!(step(&mut search, &evaluator), Err(error));
    assert_eq!(evaluator.seen(), seen);
    // What it had before the failed check, it still has.
    assert_eq!(search.generation(), Some(0));
}

// trace: ENG-14
#[test]
fn step_and_tell_are_refused_after_the_last_generation_of_a_search_that_ends_by_its_plan() {
    let (mut search, evaluator) = one_objective();
    search.ends_with = Some(1);
    let first = step(&mut search, &evaluator).unwrap();
    assert_eq!(first.next_batch(), 3);
    // Its last generation: the report gives no next batch.
    let last = step(&mut search, &evaluator).unwrap();
    assert_eq!((last.generation(), last.next_batch()), (1, 0));
    let seen = evaluator.seen();
    assert_eq!(seen, [0, 1, 2, 3, 4, 5]);

    // After it the search asks for nothing, and is told nothing. A `tell`
    // is refused because of the end, and not because nothing was asked.
    let untouched = search.clone();
    assert_eq!(search.ask(), []);
    let refused = Err(ProtocolError::no_further_generation());
    assert_eq!(step(&mut search, &evaluator), refused.clone());
    assert_eq!(search.tell(vec![]), refused.clone());
    assert_eq!(search.tell(vec![fit(&[1.0]); 3]), refused);
    assert_eq!(evaluator.seen(), seen);
    assert_eq!(observed(&mut search), observed(&mut untouched.clone()));
    assert_eq!(search.generation(), Some(1));

    // A search that ends with generation 0.
    let (mut search, evaluator) = one_objective();
    search.ends_with = Some(0);
    assert_eq!(step(&mut search, &evaluator).unwrap().next_batch(), 0);
    assert_eq!(
        step(&mut search, &evaluator),
        Err(ProtocolError::no_further_generation())
    );
    assert_eq!(evaluator.seen(), [0, 1, 2]);
}

// trace: ENG-14 SAF-19
#[test]
fn a_search_whose_check_fails_when_it_is_asked_gives_an_empty_batch_and_then_the_error() {
    let (mut search, evaluator) = one_objective();
    step(&mut search, &evaluator).unwrap();
    let seen = evaluator.seen();
    search.fails_when_asked = true;

    // `ask` has no error: the batch is empty.
    assert_eq!(search.ask(), []);
    // The next `tell` returns the error, and so does every later one,
    // whatever it is given.
    let error = ProtocolError::broken_invariant(CAN_PREPARE);
    assert_eq!(search.tell(vec![]), Err(error.clone()));
    assert_eq!(search.tell(vec![fit(&[1.0]); 3]), Err(error.clone()));
    assert_eq!(search.ask(), []);
    // Through `step`: nothing is evaluated, and the error is returned.
    assert_eq!(step(&mut search, &evaluator), Err(error.clone()));
    assert_eq!(evaluator.seen(), seen);
    assert_eq!(search.generation(), Some(0));

    // A search that meets it in its first `ask`, driven by `step` alone.
    let (mut search, evaluator) = one_objective();
    search.fails_when_asked = true;
    assert_eq!(step(&mut search, &evaluator), Err(error.clone()));
    assert_eq!(step(&mut search, &evaluator), Err(error));
    assert_eq!(evaluator.seen(), []);
    assert_eq!(search.generation(), None);
}

// trace: ENG-14
#[test]
fn tell_looks_at_a_broken_search_first_then_at_the_end_and_then_at_the_batch() {
    // After its last generation a search has nothing pending either, and
    // answers with the end, whatever it is told.
    let (mut search, evaluator) = one_objective();
    search.ends_with = Some(0);
    step(&mut search, &evaluator).unwrap();
    let end = Err(ProtocolError::no_further_generation());
    for evaluations in [vec![], vec![fit(&[1.0])], vec![fit(&[1.0, 2.0]); 3]] {
        assert_eq!(search.tell(evaluations), end.clone());
    }
    // A broken search answers with its error, also where its last
    // generation is completed.
    let broken = ProtocolError::broken_invariant(CAN_PREPARE);
    search.broken = Some(broken.clone());
    for evaluations in [vec![], vec![fit(&[1.0])], vec![fit(&[1.0, 2.0]); 3]] {
        assert_eq!(search.tell(evaluations), Err(broken.clone()));
    }
    // A search that goes on looks at whether anything was asked, then at
    // the number of the evaluations, and then at their widths.
    let (mut search, _) = one_objective();
    let wide = vec![fit(&[1.0, 2.0]); 3];
    assert_eq!(
        search.tell(wide.clone()),
        Err(ProtocolError::nothing_asked())
    );
    search.ask();
    assert_eq!(
        search.tell(wide[..2].to_vec()),
        Err(ProtocolError::batch_size(3, 2))
    );
    assert_eq!(
        search.tell(wide),
        Err(ProtocolError::fitness_width(0, 1, 2))
    );
}

// ---------------------------------------------------------------------------
// Generated runs

/// A run of the small search: its objectives and settings, the evaluations
/// that its evaluator hands out, and how many generations it is driven.
type Run = (Objectives, Ties, usize, usize, Vec<Evaluation>, usize);

fn runs() -> impl Strategy<Value = Run> {
    (objectives(), ties(), 1..=4_usize, 1..=4_usize, 0..=4_usize).prop_flat_map(
        |(objectives, ties, keep, batch, generations)| {
            let width = objectives.len().get();
            let evaluations = proptest::collection::vec(evaluation(width), 1..=12);
            (
                Just(objectives),
                Just(ties),
                Just(keep),
                Just(batch),
                evaluations,
                Just(generations),
            )
        },
    )
}

// Under the interpreter a count is of 32 cases and is compared with nothing.
// What this test runs of the library on the way, the property tests of the
// same generator run there too.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_runs_makes_late_champions_and_small_and_large_populations() {
    let strategy = runs();
    // The reports of a run, and whether one of them is as `holds` says.
    let some = |seed: u64, holds: &dyn Fn(&[GenerationReport]) -> bool| {
        count(seed, &strategy, |run| {
            let (objectives, ties, keep, batch, evaluations, generations) = run;
            let mut search = Small::new(objectives.clone(), *ties, *keep, *batch);
            let evaluator = Listed::new(objectives, evaluations);
            let reports: Vec<GenerationReport> = (0..=*generations)
                .map(|_| step(&mut search, &evaluator).unwrap())
                .collect();
            holds(&reports)
        })
    };
    at_least(
        some(0x0601_0110, &|reports| {
            reports.iter().any(|report| report.batch().valid() == 0)
        }),
        590,
        "a generation in which every candidate is invalid",
    );
    at_least(
        some(0x0601_0111, &|reports| {
            reports.iter().skip(1).any(|r| r.champion().is_none())
        }),
        140,
        "no champion after generation 0",
    );
    at_least(
        some(0x0601_0112, &|reports| {
            reports
                .windows(2)
                .any(|pair| pair[0].champion().is_none() && pair[1].champion().is_some())
        }),
        110,
        "a first champion after generation 0",
    );
    at_least(
        some(0x0601_0113, &|reports| {
            reports.iter().skip(1).any(GenerationReport::improved)
        }),
        530,
        "a champion that improves after generation 0",
    );
    at_least(
        some(0x0601_0114, &|reports| {
            reports
                .iter()
                .any(|r| r.population().valid() == 0 && r.batch().valid() < r.batch().evaluated())
        }),
        350,
        "a population without a valid individual",
    );
    at_least(
        count(0x0601_0115, &strategy, |run| run.2 < run.3),
        620,
        "a search that keeps fewer than a batch",
    );
    at_least(
        count(0x0601_0116, &strategy, |run| run.2 > run.3),
        630,
        "a search that keeps more than a batch",
    );
    at_least(
        count(0x0601_0117, &strategy, |run| run.5 == 0),
        300,
        "a run of one generation",
    );
    at_least(
        count(0x0601_0118, &strategy, |run| run.0.len().get() > 1),
        1_350,
        "several objectives",
    );
}

// trace: INV-03 TEL-01 ENG-05
#[test]
fn in_every_report_of_a_run_the_counts_add_up() {
    check(0x0601_0101, 2_000, &runs(), |run| {
        let (objectives, ties, keep, batch, evaluations, generations) = run;
        let mut search = Small::new(objectives.clone(), ties, keep, batch);
        let evaluator = Listed::new(&objectives, &evaluations);
        let mut evaluated = 0_u64;
        for number in 0..=generations {
            let asked = search.ask().to_vec();
            let report = step(&mut search, &evaluator).unwrap();
            prop_assert_eq!(report.generation() as usize, number);

            // The batch: what was asked for was evaluated, each candidate
            // is valid or has one fault, and the kinds are counted right.
            let counts = report.batch();
            prop_assert_eq!(counts.evaluated(), asked.len() as u64);
            prop_assert_eq!(counts.valid() + counts.faults().total(), counts.evaluated());
            let answers: Vec<Evaluation> = asked.iter().map(|c| evaluator.of(*c)).collect();
            let valid = answers.iter().filter(|answer| answer.is_ok()).count();
            prop_assert_eq!(counts.valid(), valid as u64);
            for (fault, count) in counts.faults().iter() {
                let slow = answers.iter().filter(|a| **a == Err(fault)).count();
                prop_assert_eq!(count, slow as u64);
            }

            // The run: the evaluations are the sum over the generations.
            evaluated += counts.evaluated();
            prop_assert_eq!(report.evaluations(), evaluated);
            prop_assert_eq!(report.next_batch(), batch as u64);
        }
        prop_assert_eq!(evaluator.seen().len() as u64, evaluated);
        Ok(())
    });
}

/// The search and a twin of it are driven one more generation, and have to
/// agree in the report and in everything that can be observed.
fn go_on_alike(
    search: &mut Small,
    twin: &mut Small,
    evaluator: &Listed,
) -> Result<(), proptest::test_runner::TestCaseError> {
    prop_assert_eq!(observed(search), observed(twin));
    let report = step(search, evaluator);
    prop_assert!(report.is_ok(), "{:?}", report);
    prop_assert_eq!(report, step(twin, evaluator));
    prop_assert_eq!(observed(search), observed(twin));
    Ok(())
}

// trace: ENG-14 SAF-19
#[test]
fn a_refused_call_changes_nothing() {
    let cases = (runs(), 0..100_usize, proptest::bool::ANY);
    check(0x0601_0102, 1_500, &cases, |(run, pick, narrower)| {
        let (objectives, ties, keep, batch, evaluations, generations) = run;
        let width = objectives.len().get();
        let evaluator = Listed::new(&objectives, &evaluations);
        let mut search = Small::new(objectives.clone(), ties, keep, batch);
        for _ in 0..generations {
            step(&mut search, &evaluator).unwrap();
        }
        // The search as it is now. Each refusal starts from a copy of it,
        // and is compared with another copy that saw no refused call.
        let start = search;

        // `tell` before anything was asked for.
        let (mut search, mut twin) = (start.clone(), start.clone());
        let answers: Vec<Evaluation> = (0..batch as u64).map(|c| evaluator.of(c)).collect();
        prop_assert_eq!(search.tell(answers), Err(ProtocolError::nothing_asked()));
        prop_assert_eq!(search.tell(vec![]), Err(ProtocolError::nothing_asked()));
        go_on_alike(&mut search, &mut twin, &evaluator)?;

        // A batch that is too short, and one that is too long.
        let (mut search, mut twin) = (start.clone(), start.clone());
        let asked = search.ask().to_vec();
        let answers: Vec<Evaluation> = asked.iter().map(|c| evaluator.of(*c)).collect();
        let short = answers[1..].to_vec();
        let long: Vec<Evaluation> = answers.iter().chain(&answers[..1]).cloned().collect();
        let size = batch as u64;
        prop_assert_eq!(
            search.tell(short),
            Err(ProtocolError::batch_size(size, size - 1))
        );
        prop_assert_eq!(
            search.tell(long),
            Err(ProtocolError::batch_size(size, size + 1))
        );
        prop_assert_eq!(search.tell(vec![]), Err(ProtocolError::batch_size(size, 0)));
        go_on_alike(&mut search, &mut twin, &evaluator)?;

        // A fitness that is too narrow or too wide, at one place of the
        // batch. The evaluations before it are valid or not, as they come.
        let (mut search, mut twin) = (start.clone(), start.clone());
        let at = pick % batch;
        let other = if narrower { width - 1 } else { width + 1 };
        let mut answers = answers;
        for answer in &mut answers[..at] {
            if answer.is_err() {
                *answer = Err(Fault::Limit);
            }
        }
        answers[at] = fit(&vec![1.0; other]);
        search.ask();
        let expected = ProtocolError::fitness_width(at as u64, width as u64, other as u64);
        prop_assert_eq!(search.tell(answers), Err(expected));
        go_on_alike(&mut search, &mut twin, &evaluator)?;

        // An evaluator with one objective more, or with one fewer where
        // the search has as many as the ceiling allows, and one with another
        // direction at one place.
        let (mut search, mut twin) = (start.clone(), start.clone());
        let turned_at = pick % width;
        let other_count = if width < MAX_OBJECTIVES {
            width + 1
        } else {
            width - 1
        };
        let names: Vec<String> = (0..=width).map(|at| format!("objective_{at}")).collect();
        let named: Vec<(&str, Direction)> = names
            .iter()
            .map(String::as_str)
            .zip(objectives.iter().map(Objective::direction).chain([MIN]))
            .collect();
        let another = Listed::new(&objectives_of(&named[..other_count]), &evaluations);
        let count = ProtocolError::objective_count(width as u64, other_count as u64);
        prop_assert_eq!(step(&mut search, &another), Err(count));
        let mut turned = named[..width].to_vec();
        turned[turned_at].1 = match turned[turned_at].1 {
            Direction::Minimize => MAX,
            Direction::Maximize => MIN,
        };
        let turned = Listed::new(&objectives_of(&turned), &evaluations);
        let mismatch = ProtocolError::objective_mismatch(turned_at as u64);
        prop_assert_eq!(step(&mut search, &turned), Err(mismatch));
        prop_assert_eq!(another.seen(), []);
        prop_assert_eq!(turned.seen(), []);
        go_on_alike(&mut search, &mut twin, &evaluator)?;

        // After the generation with the largest number. A twin cannot go
        // on there: what is observed before and after is compared.
        if let Some(last) = &start.last {
            let mut search = start.clone();
            search.last = Some(last.moved(u32::MAX, last.evaluations(), last.stagnant()));
            let before = observed(&mut search);
            let seen = evaluator.seen();
            let refused = Err(ProtocolError::no_further_generation());
            prop_assert_eq!(search.tell(vec![]), refused.clone());
            prop_assert_eq!(step(&mut search, &evaluator), refused);
            prop_assert_eq!(evaluator.seen(), seen);
            prop_assert_eq!(observed(&mut search), before);
        }
        Ok(())
    });
}
