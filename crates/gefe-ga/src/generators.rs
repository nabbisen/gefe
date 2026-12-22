//! The generators of the property tests of this crate: lengths of
//! genotypes, chances, and pairs of parents.
//!
//! Each generator makes its edge cases on purpose, and the tests of this
//! module count what each of them makes.

use std::vec::Vec;

use gefe_core::{Probability, Purpose, Rng, RootKey, Seed};
use proptest::prelude::{Just, Strategy, prop_oneof};

#[cfg(test)]
mod tests;

/// The longest genotype that a generator makes.
pub(crate) const LONGEST: usize = 70;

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
