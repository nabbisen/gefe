//! What holds for every public type of the crate.

use core::marker::PhantomData;
use std::collections::{BTreeMap, HashSet};

use gefe_core::{ConfigError, Key, Probability, Purpose, Rng, RootKey, Seed};

/// Asks the compiler whether a type can be cloned or copied, without a build
/// that fails: the constants of the type itself are found first where the
/// type has the trait, and those of `Otherwise` where it has not.
struct Asked<T>(PhantomData<T>);

trait Otherwise {
    const CLONE: bool = false;
    const COPY: bool = false;
}

impl<T> Otherwise for Asked<T> {}

impl<T: Clone> Asked<T> {
    const CLONE: bool = true;
}

impl<T: Copy> Asked<T> {
    const COPY: bool = true;
}

/// A root key, a key and a stream can be neither cloned nor copied: one that
/// could be would give the same numbers in two places without a word.
// trace: REP-03
#[test]
fn a_root_key_a_key_and_a_stream_are_neither_cloned_nor_copied() {
    // (the type, whether it can be cloned, whether it can be copied)
    let asked = [
        // The question sees what it should see.
        ("Seed", Asked::<Seed>::CLONE, Asked::<Seed>::COPY),
        ("Purpose", Asked::<Purpose>::CLONE, Asked::<Purpose>::COPY),
        (
            "ConfigError",
            Asked::<ConfigError>::CLONE,
            Asked::<ConfigError>::COPY,
        ),
        ("RootKey", Asked::<RootKey>::CLONE, Asked::<RootKey>::COPY),
        ("Key", Asked::<Key>::CLONE, Asked::<Key>::COPY),
        ("Rng", Asked::<Rng>::CLONE, Asked::<Rng>::COPY),
    ];
    let expected = [
        ("Seed", true, true),
        ("Purpose", true, true),
        ("ConfigError", true, false),
        ("RootKey", false, false),
        ("Key", false, false),
        ("Rng", false, false),
    ];
    assert_eq!(asked, expected);
}

fn is_send_and_sync<T: Send + Sync>() {}

fn can_be_printed<T: core::fmt::Debug>() {}

/// Every public type can be sent to another thread and shared between
/// threads: none holds a shared pointer or a cell. Each unit adds its types.
#[test]
fn every_public_type_is_send_and_sync() {
    is_send_and_sync::<Seed>();
    is_send_and_sync::<RootKey>();
    is_send_and_sync::<Purpose>();
    is_send_and_sync::<Key>();
    is_send_and_sync::<Rng>();
    is_send_and_sync::<Probability>();
    is_send_and_sync::<ConfigError>();
}

#[test]
fn every_public_type_can_be_printed_in_a_message() {
    can_be_printed::<Seed>();
    can_be_printed::<RootKey>();
    can_be_printed::<Purpose>();
    can_be_printed::<Key>();
    can_be_printed::<Rng>();
    can_be_printed::<Probability>();
    can_be_printed::<ConfigError>();
}

/// What another crate can do: a root key from a seed, the key of a purpose,
/// its children, and one stream of each key. The same path gives the same
/// numbers, and two purposes give two streams.
// trace: REP-03 REP-11
#[test]
fn a_stream_is_made_from_a_seed_by_a_purpose_and_labels() {
    let first = |purpose| {
        RootKey::from_seed(Seed(42))
            .for_purpose(purpose)
            .derive(3)
            .derive(5)
            .stream()
            .next_u64()
    };
    assert_eq!(first(Purpose::Caller), first(Purpose::Caller));
    assert_ne!(first(Purpose::Caller), first(Purpose::Variation));
    assert_ne!(first(Purpose::Caller), first(Purpose::Initialization));
}

/// A purpose and a seed can be compared, and each is a key of a sorted map
/// and a member of a hashed set: a caller that keeps one stream for each
/// purpose, or one result for each seed, needs that.
#[test]
fn a_purpose_and_a_seed_are_keys_of_a_map() {
    let purpose = Purpose::Caller;
    let copy = purpose;
    assert_eq!(purpose, copy);
    assert_ne!(Purpose::Caller, Purpose::Variation);
    assert!(Purpose::Initialization < Purpose::Variation);
    assert!(Seed(1) < Seed(2));

    let mut streams = BTreeMap::new();
    for purpose in [Purpose::Variation, Purpose::Caller, Purpose::Initialization] {
        streams.insert(
            purpose,
            RootKey::from_seed(Seed(42)).for_purpose(purpose).stream(),
        );
    }
    let sorted: Vec<Purpose> = streams.keys().copied().collect();
    assert_eq!(
        sorted,
        [Purpose::Initialization, Purpose::Variation, Purpose::Caller]
    );

    let purposes: HashSet<Purpose> = [Purpose::Caller, Purpose::Caller, Purpose::DataSplit].into();
    assert_eq!(purposes.len(), 2);
    let seeds: HashSet<Seed> = [Seed(7), Seed(7), Seed(8)].into();
    assert_eq!(seeds.len(), 2);
    let by_seed: BTreeMap<Seed, u8> = [(Seed(9), 1), (Seed(3), 2)].into();
    assert_eq!(by_seed.keys().next(), Some(&Seed(3)));
}

/// A purpose as a number is its label, also from another crate: the number
/// of a variant is written out, and is not its place in the list.
// trace: REP-10
#[test]
fn a_purpose_as_a_number_is_its_label() {
    assert_eq!(Purpose::Initialization as u64, 1);
    assert_eq!(Purpose::Variation as u64, 2);
    assert_eq!(Purpose::DataSplit as u64, 3);
    assert_eq!(Purpose::Caller as u64, 4);
    assert_eq!(Purpose::DomainPoints as u64, 5);
    assert_eq!(Purpose::TestVectors as u64, 6);
}
