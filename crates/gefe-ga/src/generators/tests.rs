use gefe_core::Probability;

use super::{
    LONGEST, any_value, bit_parents, bounds, bounds_and_genotype, chance, length, place,
    real_parents, sigma, space_bounds,
};
use crate::counting::{at_least, count};

/// What a count asks of the bounds of a space.
type HoldsOfBounds = dyn Fn(&[(f64, f64)]) -> bool;

/// Whether two pairs are of the same numbers.
fn same(a: (f64, f64), b: (f64, f64)) -> bool {
    a.0.to_bits() == b.0.to_bits() && a.1.to_bits() == b.1.to_bits()
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_lengths_makes_each_kind_of_length() {
    let cases = length();
    let of = |seed: u64, holds: &dyn Fn(usize) -> bool| count(seed, &cases, |&n| holds(n));
    // One of eight each: 250 of the cases.
    at_least(of(0x0801_0101, &|n| n == 1), 170, "a length of one");
    at_least(of(0x0801_0102, &|n| n == 2), 170, "a length of two");
    // Six of eight, over the 68 lengths from 3 on, of which 38 are above 32.
    assert_eq!(LONGEST, 70);
    at_least(of(0x0801_0103, &|n| n > 32), 720, "a long genotype");
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_chances_makes_never_always_and_in_between() {
    let cases = chance();
    let of = |seed: u64, holds: &dyn Fn(Probability) -> bool| count(seed, &cases, |&p| holds(p));
    // One of six each, and four of six in between.
    at_least(of(0x0801_0104, &|p| p == Probability::ZERO), 250, "never");
    at_least(of(0x0801_0105, &|p| p == Probability::ONE), 250, "always");
    at_least(
        of(0x0801_0106, &|p| p.get() > 0.0 && p.get() < 1.0),
        1_220,
        "in between",
    );
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_bit_parents_makes_parents_that_differ() {
    let cases = bit_parents();
    let differ = count(0x0801_0107, &cases, |(a, b)| a != b);
    // Parents of one bit agree in one case of two, and of two bits in one of
    // four, and longer ones hardly ever: about 1,810 of the cases differ.
    at_least(differ, 1_740, "parents that differ");
    let alike = count(0x0801_0108, &cases, |(a, b)| a.len() == b.len());
    at_least(alike, 2_000, "parents of one length");
}

// Of eight parts of the pairs, four are ordinary and one each is of the four
// kinds made on purpose. Equal bounds come from one of those parts, from two
// of the seven pairs of the largest magnitudes and from two of the four with
// a negative zero. The widest bounds are three of the seven.
// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_bounds_makes_each_kind_of_pair() {
    let cases = bounds();
    let of = |seed: u64, holds: &dyn Fn(f64, f64) -> bool| {
        count(seed, &cases, |&(lower, upper)| holds(lower, upper))
    };
    at_least(of(0x0801_0109, &|l, u| l >= u), 350, "equal bounds");
    at_least(
        of(0x0801_010a, &|l, u| l < u && l.next_up() >= u),
        230,
        "neighbouring bounds",
    );
    at_least(
        of(0x0801_010b, &|l, u| {
            l.abs() > f64::MAX / 4.0 || u.abs() > f64::MAX / 4.0
        }),
        170,
        "bounds of the largest magnitudes",
    );
    at_least(
        of(0x0801_010c, &|l, u| u - l >= f64::MAX),
        50,
        "the widest bounds",
    );
    let negative_zero = (-0.0_f64).to_bits();
    at_least(
        of(0x0801_010d, &|l, u| {
            l.to_bits() == negative_zero || u.to_bits() == negative_zero
        }),
        170,
        "a bound of negative zero",
    );
}

// A length of one comes in one case of eight. The other kinds depend on the
// length, so their least numbers are measured.
// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_spaces_makes_each_kind_of_space() {
    let cases = space_bounds();
    let of = |seed: u64, holds: &HoldsOfBounds| count(seed, &cases, |bounds| holds(bounds));
    at_least(of(0x0801_010e, &|b| b.len() == 1), 170, "a length of one");
    at_least(
        of(0x0801_010f, &|b| b.iter().any(|&(l, u)| l >= u)),
        1_200,
        "a position with equal bounds",
    );
    at_least(
        of(0x0801_0110, &|b| {
            b.iter()
                .any(|&(l, u)| l.abs() > f64::MAX / 4.0 || u.abs() > f64::MAX / 4.0)
        }),
        1_050,
        "a position with bounds of the largest magnitudes",
    );
    at_least(
        of(0x0801_0111, &|b| b.iter().any(|&pair| !same(pair, b[0]))),
        1_210,
        "bounds that differ by position",
    );
    at_least(
        of(0x0801_0112, &|b| {
            b.len() > 1 && b.iter().all(|&pair| same(pair, b[0]))
        }),
        350,
        "the same bounds for every position",
    );
}

// The ranges of the generators give each of these: a bound is one place in
// six, NaN and each infinity one value in eight, a largest number two, and
// each end of `sigma` one in eight.
// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generators_of_values_make_their_edge_cases() {
    let places = place();
    at_least(
        count(0x0801_0113, &places, |&p| p == 0.0),
        240,
        "a lower bound",
    );
    at_least(
        count(0x0801_0114, &places, |&p| p >= 1.0),
        240,
        "an upper bound",
    );
    at_least(
        count(0x0801_0115, &places, |&p| p > 0.0 && p < 1.0),
        1_220,
        "a place between",
    );
    let values = any_value();
    at_least(count(0x0801_0116, &values, |v| v.is_nan()), 170, "NaN");
    at_least(
        count(0x0801_0117, &values, |&v| v.is_infinite() && v > 0.0),
        170,
        "infinity",
    );
    at_least(
        count(0x0801_0118, &values, |&v| v.is_infinite() && v < 0.0),
        170,
        "negative infinity",
    );
    at_least(
        count(0x0801_0119, &values, |&v| {
            v.is_finite() && v.abs() >= f64::MAX
        }),
        400,
        "a largest number",
    );
    let sigmas = sigma();
    at_least(
        count(0x0801_011a, &sigmas, |&s| s.to_bits() == 1),
        170,
        "the smallest sigma",
    );
    at_least(
        count(0x0801_011b, &sigmas, |&s| s >= f64::MAX),
        170,
        "the largest sigma",
    );
}

// Both depend on the length, so both least numbers are measured.
// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_genotypes_makes_values_inside_and_outside_their_bounds() {
    let cases = bounds_and_genotype();
    let outside = |(l, u): (f64, f64), v: f64| !(v >= l && v <= u);
    at_least(
        count(0x0801_011c, &cases, |(b, g)| {
            b.iter().zip(g).all(|(&pair, &v)| !outside(pair, v))
        }),
        290,
        "a genotype inside its space",
    );
    at_least(
        count(0x0801_011d, &cases, |(b, g)| {
            b.iter().zip(g).any(|(&pair, &v)| outside(pair, v))
        }),
        1_520,
        "a genotype with a value outside its bounds",
    );
}

// Measured: parents differ where they are not placed alike and their bounds
// are not all of one value.
// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_real_parents_makes_parents_that_differ() {
    let cases = real_parents();
    at_least(
        count(0x0801_011e, &cases, |(_, a, b)| a != b),
        1_720,
        "parents that differ",
    );
}
