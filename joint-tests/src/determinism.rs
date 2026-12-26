//! A run gives the same however it is driven: twice, stopped at a generation
//! or limited to it, and with its batch evaluated in another order. These
//! tests compare whole records of the runs of the pinned definitions.
//!
//! The last two tests show that two of those definitions do what they are
//! there for.

use gefe_core::{Evaluate, StopReason, Ties, step};
use gefe_engine::Limits;

use crate::definitions::{self, Definition, GENERATIONS, for_each_definition};
use crate::driver::run;
use crate::written::{Written, champion_text, report_text};

/// A whole run: the text of every report, that of the champion, and why the
/// run ended.
#[derive(Debug, PartialEq)]
struct Record {
    reports: Vec<String>,
    champion: String,
    reason: StopReason,
}

fn record<G: Written>(mut definition: Definition<G>, generations: u32) -> Record {
    let limits = Limits::through_generation(generations);
    let outcome = run(
        definition.search.as_mut(),
        definition.evaluator.as_ref(),
        &limits,
    )
    .unwrap();
    Record {
        reports: outcome.reports.iter().map(report_text).collect(),
        champion: champion_text(definition.search.champion()),
        reason: outcome.reason,
    }
}

// trace: VER-19 REP-02 EVL-05 INV-07
#[test]
fn a_run_twice_gives_the_same_record() {
    fn check<G: Written>(build: fn() -> Definition<G>) {
        let first = record(build(), GENERATIONS);
        assert_eq!(first.reports.len(), 20);
        assert_eq!(record(build(), GENERATIONS), first);
    }
    for_each_definition!(check);
}

// trace: VER-19 INV-07
#[test]
fn a_run_stopped_after_a_generation_equals_a_run_limited_to_it() {
    fn check<G: Written>(build: fn() -> Definition<G>) {
        let whole = record(build(), GENERATIONS);
        for last in [0, 1, 7, GENERATIONS] {
            // Stopped by the one who drives it, which knows no limits.
            let mut stopped = build();
            let reports: Vec<String> = (0..=last)
                .map(|_| {
                    let report = step(stopped.search.as_mut(), stopped.evaluator.as_ref());
                    report_text(&report.unwrap())
                })
                .collect();
            let limited = record(build(), last);
            assert_eq!(limited.reason, StopReason::GenerationLimit);
            assert_eq!(limited.reports, reports);
            assert_eq!(limited.champion, champion_text(stopped.search.champion()));
            // As far as both go.
            assert_eq!(whole.reports[..reports.len()], reports);
        }
    }
    for_each_definition!(check);
}

// trace: VER-19 INV-08 EVL-05
#[test]
fn a_batch_evaluated_in_another_order_gives_the_same_reports() {
    fn check<G: Written + Clone>(build: fn() -> Definition<G>) {
        let mut in_order = build();
        let mut other = build();
        for _ in 0..=GENERATIONS {
            let expected = step(in_order.search.as_mut(), in_order.evaluator.as_ref()).unwrap();
            let batch = other.search.ask().to_vec();
            // From the last candidate to the first, beginning a third of the
            // way in, and each result put back at the place of its candidate.
            let mut order: Vec<usize> = (0..batch.len()).rev().collect();
            order.rotate_left(batch.len() / 3);
            let mut evaluations = vec![None; batch.len()];
            for at in order {
                evaluations[at] = Some(other.evaluator.evaluate(&batch[at]));
            }
            let evaluations = evaluations.into_iter().map(Option::unwrap).collect();
            let report = other.search.tell(evaluations).unwrap();
            assert_eq!(report_text(&report), report_text(&expected));
        }
        assert_eq!(
            champion_text(other.search.champion()),
            champion_text(in_order.search.champion())
        );
    }
    for_each_definition!(check);
}

#[test]
fn the_rule_for_ties_decides_something_in_the_run_that_is_pinned_with_it() {
    let older = record(definitions::bit_counting_under(Ties::Older), GENERATIONS);
    let newer = record(definitions::ties_newer(), GENERATIONS);
    assert_ne!(newer, older);
}

// About a quarter of the candidates is infeasible, by the rule of the
// evaluator. The run evaluates 602: 32, and then 30 in each generation beside
// the two elites. A quarter of them is about 150, and the bounds leave more
// than four standard deviations to each side.
#[test]
fn the_run_with_faults_has_them_and_has_valid_candidates() {
    let mut definition = definitions::faulty_evaluator();
    let mut faults = 0;
    let mut evaluated = 0;
    for generation in 0..=GENERATIONS {
        let report = step(definition.search.as_mut(), definition.evaluator.as_ref()).unwrap();
        let batch = report.batch();
        assert!(batch.faults().total() > 0, "generation {generation}");
        assert!(batch.valid() > 0, "generation {generation}");
        faults += batch.faults().total();
        evaluated += batch.evaluated();
    }
    assert_eq!(evaluated, 602);
    assert!((100..=200).contains(&faults), "{faults} of {evaluated}");
}
