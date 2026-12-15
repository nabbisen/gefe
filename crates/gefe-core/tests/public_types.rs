//! What holds for every public type of the crate.

use gefe_core::{ConfigError, Key, Probability, Purpose, Rng, RootKey, Seed};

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

/// A purpose can be compared and used as a key of a map: a caller that keeps
/// one stream for each purpose needs both.
#[test]
fn a_purpose_can_be_compared_and_copied() {
    let purpose = Purpose::Caller;
    let copy = purpose;
    assert_eq!(purpose, copy);
    assert_ne!(Purpose::Caller, Purpose::Variation);
    assert!(Purpose::Initialization < Purpose::Variation);
    assert!(Seed(1) < Seed(2));
}
