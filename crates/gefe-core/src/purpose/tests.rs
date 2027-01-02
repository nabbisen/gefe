use super::Purpose;
use crate::{RootKey, Seed};

/// Every purpose, in the order of the design.
const ALL: [Purpose; 7] = [
    Purpose::Initialization,
    Purpose::Variation,
    Purpose::DataSplit,
    Purpose::Caller,
    Purpose::DomainPoints,
    Purpose::TestVectors,
    Purpose::CheckSample,
];

/// The label of each purpose is the number that the design gives it, and so
/// is the purpose as a number.
///
/// The match has no last arm, so a purpose that is added does not build here
/// until it has its number. That is the moment to add it to the list above,
/// and to the example in the documentation of `Purpose` that must not
/// compile. Nothing counts whether that was done. What cannot happen is a
/// label that two purposes share: the compiler refuses it.
// trace: REP-10
#[test]
fn the_label_of_a_purpose_is_the_number_of_the_design() {
    for purpose in ALL {
        let of_the_design: u64 = match purpose {
            Purpose::Initialization => 1,
            Purpose::Variation => 2,
            Purpose::DataSplit => 3,
            Purpose::Caller => 4,
            Purpose::DomainPoints => 5,
            Purpose::TestVectors => 6,
            Purpose::CheckSample => 7,
        };
        assert_eq!(purpose.label(), of_the_design, "{purpose:?}");
        assert_eq!(purpose as u64, of_the_design, "{purpose:?}");
    }
}

// trace: REP-10
#[test]
fn the_check_sample_has_another_key_than_every_other_purpose_of_a_seed() {
    for seed in [0, 42, u64::MAX] {
        let root = RootKey::from_seed(Seed(seed));
        // Two keys that gave another first draw are two keys.
        let first = |purpose: Purpose| root.for_purpose(purpose).stream().next_u64();
        let of_the_sample = first(Purpose::CheckSample);
        let others = ALL
            .into_iter()
            .filter(|other| *other != Purpose::CheckSample);
        for other in others {
            assert_ne!(of_the_sample, first(other), "{other:?}, seed {seed}");
        }
    }
}
