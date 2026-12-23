//! The generators of the property tests of this crate: lengths of
//! genotypes, chances, bounds of real spaces, values, and pairs of parents.
//!
//! Each generator makes its edge cases on purpose, and the tests of this
//! module count what each of them makes.

use std::vec::Vec;

use gefe_core::{Probability, Purpose, Rng, RootKey, Seed};
use proptest::prelude::{Just, Strategy, prop_oneof};

#[cfg(test)]
mod tests;

/// The longest genotype that a generator makes. Under the interpreter it is
/// 8: each value of a genotype costs much there, and a test of lengths up to
/// 70 takes minutes.
pub(crate) const LONGEST: usize = if cfg!(miri) { 8 } else { 70 };

/// The stream that a test draws from.
pub(crate) fn stream_of(seed: u64) -> Rng {
    RootKey::from_seed(Seed(seed))
        .for_purpose(Purpose::Caller)
        .stream()
}

/// A length of a genotype. Made on purpose: a length of one, where there is
/// no place to cut, and a length of two, where there is one.
pub(crate) fn length() -> impl Strategy<Value = usize> {
    prop_oneof![
        1 => Just(1),
        1 => Just(2),
        6 => 3..=LONGEST,
    ]
}

/// A chance of a mutation. Made on purpose: never and always.
pub(crate) fn chance() -> impl Strategy<Value = Probability> {
    prop_oneof![
        1 => Just(Probability::ZERO),
        1 => Just(Probability::ONE),
        4 => (0.0..=1.0_f64).prop_map(|value| Probability::new(value).unwrap()),
    ]
}

/// Two bit strings of one length.
pub(crate) fn bit_parents() -> impl Strategy<Value = (Vec<bool>, Vec<bool>)> {
    length().prop_flat_map(|length| {
        (
            proptest::collection::vec(proptest::bool::ANY, length),
            proptest::collection::vec(proptest::bool::ANY, length),
        )
    })
}

/// Pairs of bounds at the largest finite magnitudes, with a difference that is
/// still finite, and pairs of neighbours and of one number there.
pub(crate) const LARGEST_BOUNDS: [(f64, f64); 7] = [
    (0.0, f64::MAX),
    (-f64::MAX, 0.0),
    (-f64::MAX / 2.0, f64::MAX / 2.0),
    (f64::MAX.next_down(), f64::MAX),
    (-f64::MAX, (-f64::MAX).next_up()),
    (f64::MAX, f64::MAX),
    (-f64::MAX, -f64::MAX),
];

/// Pairs of bounds that a space accepts. Made on purpose: two equal bounds,
/// two neighbours, bounds of the largest finite magnitudes, and a negative
/// zero.
pub(crate) fn bounds() -> impl Strategy<Value = (f64, f64)> {
    prop_oneof![
        1 => (-1e6..1e6_f64).prop_map(|value| (value, value)),
        1 => (-1e6..1e6_f64).prop_map(|value| (value, value.next_up())),
        1 => proptest::sample::select(&LARGEST_BOUNDS[..]),
        1 => proptest::sample::select(
            &[(-0.0, 1.0), (-1.0, -0.0), (-0.0, -0.0), (0.0, -0.0)][..],
        ),
        4 => (-1e6..1e6_f64, -1e6..1e6_f64)
            .prop_map(|(a, b)| if a <= b { (a, b) } else { (b, a) }),
    ]
}

/// The pairs of bounds of a space, one for each position. Made on purpose:
/// the same pair for every position. Otherwise each position has its own.
pub(crate) fn space_bounds() -> impl Strategy<Value = Vec<(f64, f64)>> {
    length().prop_flat_map(|length| {
        prop_oneof![
            1 => bounds().prop_map(move |pair| std::vec![pair; length]),
            3 => proptest::collection::vec(bounds(), length),
        ]
    })
}

/// Where in its bounds a value of a genotype lies: from 0 at the lower bound
/// to 1 at the upper one. Made on purpose: the two bounds.
pub(crate) fn place() -> impl Strategy<Value = f64> {
    prop_oneof![
        1 => Just(0.0),
        1 => Just(1.0),
        4 => 0.0..1.0_f64,
    ]
}

/// The value at a place of a pair of bounds. It lies within them: the upper
/// bound is taken as it is, and for a place below 1 the sum does not pass it
/// while floats are rounded to the nearest (RFC 001, "`gefe-ga`").
pub(crate) fn value_at((lower, upper): (f64, f64), place: f64) -> f64 {
    if place >= 1.0 {
        upper
    } else {
        lower + place * (upper - lower)
    }
}

/// A value that a genotype outside every space can hold, or one inside. Made
/// on purpose: NaN, the infinities and the largest finite numbers.
pub(crate) fn any_value() -> impl Strategy<Value = f64> {
    prop_oneof![
        1 => Just(f64::NAN),
        1 => Just(f64::INFINITY),
        1 => Just(f64::NEG_INFINITY),
        1 => Just(f64::MAX),
        1 => Just(-f64::MAX),
        3 => -2e6..2e6_f64,
    ]
}

/// The `sigma` of a Gaussian mutation. Made on purpose: the smallest positive
/// number and the largest finite one.
pub(crate) fn sigma() -> impl Strategy<Value = f64> {
    prop_oneof![
        1 => Just(f64::from_bits(1)),
        1 => Just(f64::MAX),
        6 => 0.001..1e6_f64,
    ]
}

/// The bounds of a space and a genotype of its length: most values lie within
/// their bounds, and one in four is any value.
pub(crate) fn bounds_and_genotype() -> impl Strategy<Value = (Vec<(f64, f64)>, Vec<f64>)> {
    space_bounds().prop_flat_map(|bounds| {
        let values = proptest::collection::vec(
            (place(), any_value(), proptest::bool::weighted(0.25)),
            bounds.len(),
        );
        (Just(bounds), values).prop_map(|(bounds, values)| {
            let genotype = bounds
                .iter()
                .zip(values)
                .map(|(&pair, (place, other, is_other))| {
                    if is_other {
                        other
                    } else {
                        value_at(pair, place)
                    }
                })
                .collect();
            (bounds, genotype)
        })
    })
}

/// The bounds of a space, and two parents that lie in it.
pub(crate) fn real_parents() -> impl Strategy<Value = (Vec<(f64, f64)>, Vec<f64>, Vec<f64>)> {
    space_bounds().prop_flat_map(|bounds| {
        let length = bounds.len();
        (
            Just(bounds),
            proptest::collection::vec(place(), length),
            proptest::collection::vec(place(), length),
        )
            .prop_map(|(bounds, a, b)| {
                let parent = |places: Vec<f64>| {
                    bounds
                        .iter()
                        .zip(places)
                        .map(|(&pair, place)| value_at(pair, place))
                        .collect::<Vec<f64>>()
                };
                let (a, b) = (parent(a), parent(b));
                (bounds, a, b)
            })
    })
}
