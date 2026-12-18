//! The generators of the property tests of this crate: values of a fitness,
//! evaluations, sets of objectives, and populations.
//!
//! Each generator makes its edge cases on purpose, and the tests of this
//! module count what each of them makes.

use core::cell::Cell;
use std::vec::Vec;

use proptest::prelude::{Just, Strategy, prop_oneof};
use proptest::sample::select;

use crate::property_config::check;
use crate::{Evaluation, Fault, Fitness, Id, MAX_OBJECTIVES, Objective, Objectives, Ties};

#[cfg(test)]
mod tests;

/// The cases of each count of what a generator makes. The interpreter runs
/// fewer, and a class that is made in one case of some tens is then not
/// owed.
pub(crate) const CASES: u32 = 2_000;

/// Counts the cases of a generator for which `holds` is true.
pub(crate) fn count<S: Strategy>(
    seed: u64,
    strategy: &S,
    holds: impl Fn(&S::Value) -> bool,
) -> u32 {
    let counted = Cell::new(0);
    check(seed, CASES, strategy, |case| {
        if holds(&case) {
            counted.set(counted.get() + 1);
        }
        Ok(())
    });
    counted.get()
}

/// The least number of a kind of case, from the counts of eight seeds: five
/// standard deviations of a count of that size below their mean, rounded
/// down to tens.
///
/// One count is one draw, and a least number that is taken from it can lie
/// three standard deviations below what the generator makes. The mean of
/// eight is closer, by about a third of a standard deviation.
pub(crate) fn least_of(counts: [u32; 8]) -> u32 {
    let cases = u64::from(CASES);
    let total: u64 = counts.iter().map(|&counted| u64::from(counted)).sum();
    assert!(total <= 8 * cases, "a count is of at most {CASES} cases");
    // With the mean m of the counts and n cases, a number l is five
    // standard deviations below the mean where (m - l)^2 >= 25 m (n - m) / n.
    // In whole numbers, with m = total / 8 and both sides times 64 n:
    // (total - 8 l)^2 n >= 25 total (8 n - total).
    let spread = 25 * total * (8 * cases - total);
    let mut least = 0;
    loop {
        let next = least + 10;
        let Some(above) = total.checked_sub(8 * u64::from(next)) else {
            return least;
        };
        if above * above * cases < spread {
            return least;
        }
        least = next;
    }
}

/// Measures the least number of a kind of case: counts it with the seed of
/// the test and with seven further seeds, which differ from it in three
/// bits, and gives what [`least_of`] makes of the eight counts.
///
/// This is how a least number is found where the ranges of the generator do
/// not give the chance of the kind: call it in the place of `count` for a
/// moment, read the number from the failure, and write that number down.
/// The test then states a number, and does not measure one: a generator
/// that lost a kind would otherwise lower its own least number.
pub(crate) fn least_count<S: Strategy>(
    seed: u64,
    strategy: &S,
    holds: impl Fn(&S::Value) -> bool,
) -> u32 {
    let mut counts = [0; 8];
    for (further, counted) in (0_u64..).zip(&mut counts) {
        *counted = count(seed ^ (further << 40), strategy, &holds);
    }
    least_of(counts)
}

/// At least this many of the cases, where all of them are run.
///
/// Each number that a test passes here is five standard deviations of a
/// count of that size below the mean, and rounded down to tens: below the
/// mean that follows from the ranges of the generator where they give the
/// chance of the kind, and otherwise below the mean of the counts of eight
/// seeds, as [`least_count`] measures it. So a pass with fresh seeds holds
/// too, and a generator that stops making a kind of case fails here.
pub(crate) fn at_least(counted: u32, least: u32, what: &str) {
    if cfg!(miri) {
        return;
    }
    assert!(
        counted >= least,
        "{what}: {counted} of {CASES}, and at least {least} are expected"
    );
}

/// The largest population that a generator makes. Every three of its
/// individuals are compared, so it is small.
pub(crate) const LARGEST: usize = 12;

/// A number as an evaluator may return it: a few small ones, so that two
/// candidates often have the same; the ends of the range and both zeros;
/// what is not a number; and any finite one.
pub(crate) fn value() -> impl Strategy<Value = f64> {
    prop_oneof![
        5 => select(&[0.0, 1.0, 2.0][..]),
        2 => select(&[-0.0, -1.0, 5e-324, -5e-324, f64::MAX, f64::MIN][..]),
        1 => select(&[f64::NAN, f64::INFINITY, f64::NEG_INFINITY][..]),
        2 => proptest::num::f64::NORMAL | proptest::num::f64::SUBNORMAL | proptest::num::f64::ZERO,
    ]
}

/// A fault of any kind.
pub(crate) fn fault() -> impl Strategy<Value = Fault> {
    select(
        &[
            Fault::Mapping,
            Fault::Undefined,
            Fault::Budget,
            Fault::Limit,
            Fault::Infeasible,
        ][..],
    )
}

/// What an evaluation of `width` values gives: a fitness of those values,
/// the fault `undefined` where one of them is not finite, or a fault that
/// the evaluator states.
pub(crate) fn evaluation(width: usize) -> impl Strategy<Value = Evaluation> {
    prop_oneof![
        5 => proptest::collection::vec(value(), width).prop_map(|values| Fitness::new(&values)),
        1 => fault().prop_map(Err),
    ]
}

/// Objectives, each in either direction: one to three as a rule, and now
/// and then more, up to as many as the ceiling allows, so that an order
/// that stops looking after a few of them is found.
pub(crate) fn objectives() -> impl Strategy<Value = Objectives> {
    let count = prop_oneof![
        8 => 1..=3_usize,
        1 => 4..MAX_OBJECTIVES,
        1 => Just(MAX_OBJECTIVES),
    ];
    count
        .prop_flat_map(|count| proptest::collection::vec(proptest::bool::ANY, count))
        .prop_map(|maximized| {
            let objectives = maximized.iter().enumerate().map(|(at, maximized)| {
                let name = std::format!("objective_{at}");
                if *maximized {
                    Objective::maximize(&name).unwrap()
                } else {
                    Objective::minimize(&name).unwrap()
                }
            });
            Objectives::new(objectives.collect()).unwrap()
        })
}

/// Either rule for ties.
pub(crate) fn ties() -> impl Strategy<Value = Ties> {
    select(&[Ties::Older, Ties::Newer][..])
}

/// The individuals of one run, as their identifiers and evaluations: from 1
/// to [`LARGEST`], each with an identifier of its own, in no order, and each
/// evaluation of `width` values.
///
/// Made on purpose: a population of one, one in which every evaluation is
/// the same, one in which no individual is valid, and one in which several
/// individuals have one evaluation.
pub(crate) fn population(width: usize) -> impl Strategy<Value = Vec<(Id, Evaluation)>> {
    // Drawn from a few, so that several individuals have one evaluation.
    let few = proptest::collection::vec(evaluation(width), 1..=3);
    let from_a_few =
        (few, proptest::collection::vec(0..3_usize, 1..=LARGEST)).prop_map(|(few, picks)| {
            let picked = picks.into_iter().map(|pick| few[pick % few.len()].clone());
            picked.collect::<Vec<_>>()
        });
    let evaluations = prop_oneof![
        3 => proptest::collection::vec(evaluation(width), 1..=LARGEST),
        3 => from_a_few,
        1 => proptest::collection::vec(evaluation(width), 1),
        1 => (evaluation(width), 2..=LARGEST).prop_map(|(one, len)| std::vec![one; len]),
        1 => proptest::collection::vec(fault().prop_map(Err), 1..=LARGEST),
    ];
    // Identifiers that follow each other, from a start that is also near
    // either end of the range, handed out in no order.
    let room = u64::try_from(LARGEST).unwrap();
    let starts = prop_oneof![
        2 => Just(0),
        1 => Just(u64::MAX - room),
        2 => 0..=u64::MAX - room,
    ];
    (evaluations, starts)
        .prop_flat_map(|(evaluations, start)| {
            let numbers: Vec<u64> = (start..).take(evaluations.len()).collect();
            (Just(evaluations), Just(numbers).prop_shuffle())
        })
        .prop_map(|(evaluations, numbers)| {
            let ids = numbers.into_iter().map(Id::new);
            ids.zip(evaluations).collect()
        })
}

/// Objectives, and a population whose evaluations have their width.
pub(crate) fn objectives_and_population()
-> impl Strategy<Value = (Objectives, Vec<(Id, Evaluation)>)> {
    objectives().prop_flat_map(|objectives| {
        let width = objectives.len().get();
        (Just(objectives), population(width))
    })
}

/// Entries as no run makes them, and as a caller can pass them: few
/// identifiers, so that entries share one, and evaluations of 0 to 4
/// values, whatever the objectives are.
pub(crate) fn entries() -> impl Strategy<Value = Vec<(Id, Evaluation)>> {
    let entry = (0..4_u64, (0..=4_usize).prop_flat_map(evaluation));
    proptest::collection::vec(entry, 1..=LARGEST).prop_map(|entries| {
        entries
            .into_iter()
            .map(|(number, evaluation)| (Id::new(number), evaluation))
            .collect()
    })
}
