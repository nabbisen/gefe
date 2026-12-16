//! Counting what the generators of the property tests make. For tests only.
//!
//! A property test shows nothing about a kind of case that its generator
//! never makes. So each generator has a test that counts the kinds that
//! its property tests rely on.

use core::cell::Cell;

use proptest::strategy::Strategy;

use crate::property_config::check;

/// The cases of each count of what a generator makes. The interpreter runs
/// fewer, and a kind that is made in one case of some tens is then not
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

/// At least this many of the cases, where all of them are run.
///
/// Each number that a test passes here is five standard deviations of a
/// count of that size below what its generator makes, and rounded down:
/// below the count that follows from the ranges where the cases are drawn
/// evenly, and below what was counted with the seed of the test otherwise.
/// So a pass with fresh seeds holds too, and a generator that stops making
/// a kind of case fails here.
pub(crate) fn at_least(counted: u32, least: u32, what: &str) {
    if cfg!(miri) {
        return;
    }
    assert!(
        counted >= least,
        "{what}: {counted} of {CASES}, and at least {least} are expected"
    );
}
