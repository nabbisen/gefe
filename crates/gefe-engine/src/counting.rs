//! Counting what the generators of the property tests make. For tests only.
//!
//! A property test shows nothing about a kind of case that its generator
//! never makes. So each generator has a test that counts the kinds that
//! its property tests rely on.

use core::cell::Cell;

use proptest::strategy::Strategy;

use crate::property_config::check;

#[cfg(test)]
mod tests;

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
