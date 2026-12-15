//! What holds for every public type of the crate.

use gefe_core::{ConfigError, Key, Probability, Rng, Seed};

fn is_send_and_sync<T: Send + Sync>() {}

fn can_be_printed<T: core::fmt::Debug>() {}

/// Every public type can be sent to another thread and shared between
/// threads: none holds a shared pointer or a cell. Each unit adds its types.
#[test]
fn every_public_type_is_send_and_sync() {
    is_send_and_sync::<Seed>();
    is_send_and_sync::<Key>();
    is_send_and_sync::<Rng>();
    is_send_and_sync::<Probability>();
    is_send_and_sync::<ConfigError>();
}

#[test]
fn every_public_type_can_be_printed_in_a_message() {
    can_be_printed::<Seed>();
    can_be_printed::<Key>();
    can_be_printed::<Rng>();
    can_be_printed::<Probability>();
    can_be_printed::<ConfigError>();
}

#[test]
fn the_labels_of_the_purposes_are_those_of_the_design_and_none_is_used_twice() {
    use gefe_core::purpose;
    let labels = [
        purpose::INITIALIZATION,
        purpose::VARIATION,
        purpose::DATA_SPLIT,
        purpose::CALLER,
        purpose::DOMAIN_POINTS,
        purpose::TEST_VECTORS,
    ];
    assert_eq!(labels, [1, 2, 3, 4, 5, 6]);
}
