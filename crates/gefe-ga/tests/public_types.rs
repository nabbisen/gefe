//! What holds for every public type of the crate.

use core::marker::PhantomData;

use gefe_core::{Crossover, Init, Mutate, Probability, Rng};
use gefe_ga::{
    BitFlip, BitInit, BitSpace, OnePointCrossover, RealGaussian, RealInit, RealReset, RealSpace,
    SpaceError, TwoPointCrossover, UniformCrossover,
};

/// Asks the compiler whether a type can be cloned or copied, or promises a
/// total equality, without a build that fails: the constants of the type
/// itself are found first where the type has the trait, and those of
/// `Otherwise` where it has not.
struct Asked<T>(PhantomData<T>);

trait Otherwise {
    const CLONE: bool = false;
    const COPY: bool = false;
    const EQ: bool = false;
}

impl<T> Otherwise for Asked<T> {}

impl<T: Clone> Asked<T> {
    const CLONE: bool = true;
}

impl<T: Copy> Asked<T> {
    const COPY: bool = true;
}

impl<T: Eq> Asked<T> {
    const EQ: bool = true;
}

fn is_send_and_sync<T: Send + Sync>() {}

fn can_be_printed<T: core::fmt::Debug>() {}

/// Every public type can be sent to another thread and shared between
/// threads: none holds a shared pointer or a cell.
#[test]
fn every_public_type_is_send_and_sync() {
    is_send_and_sync::<RealSpace>();
    is_send_and_sync::<RealInit>();
    is_send_and_sync::<RealGaussian>();
    is_send_and_sync::<RealReset>();
    is_send_and_sync::<BitSpace>();
    is_send_and_sync::<BitInit>();
    is_send_and_sync::<BitFlip>();
    is_send_and_sync::<OnePointCrossover>();
    is_send_and_sync::<TwoPointCrossover>();
    is_send_and_sync::<UniformCrossover>();
    is_send_and_sync::<SpaceError>();
}

#[test]
fn every_public_type_can_be_printed_in_a_message() {
    can_be_printed::<RealSpace>();
    can_be_printed::<RealInit>();
    can_be_printed::<RealGaussian>();
    can_be_printed::<RealReset>();
    can_be_printed::<BitSpace>();
    can_be_printed::<BitInit>();
    can_be_printed::<BitFlip>();
    can_be_printed::<OnePointCrossover>();
    can_be_printed::<TwoPointCrossover>();
    can_be_printed::<UniformCrossover>();
    can_be_printed::<SpaceError>();
}

/// The spaces and the parts are cloned, and not copied (RFC 001, "What holds
/// for every public type and function").
#[test]
fn the_spaces_the_parts_and_the_error_are_cloned_and_not_copied() {
    // (the type, whether it can be cloned, whether it can be copied)
    let asked = [
        // A type that is copied and one that is not even cloned, so that
        // both questions are answered each way.
        ("Rng", Asked::<Rng>::CLONE, Asked::<Rng>::COPY),
        (
            "Probability",
            Asked::<Probability>::CLONE,
            Asked::<Probability>::COPY,
        ),
        (
            "RealSpace",
            Asked::<RealSpace>::CLONE,
            Asked::<RealSpace>::COPY,
        ),
        (
            "RealInit",
            Asked::<RealInit>::CLONE,
            Asked::<RealInit>::COPY,
        ),
        (
            "RealGaussian",
            Asked::<RealGaussian>::CLONE,
            Asked::<RealGaussian>::COPY,
        ),
        (
            "RealReset",
            Asked::<RealReset>::CLONE,
            Asked::<RealReset>::COPY,
        ),
        (
            "BitSpace",
            Asked::<BitSpace>::CLONE,
            Asked::<BitSpace>::COPY,
        ),
        ("BitInit", Asked::<BitInit>::CLONE, Asked::<BitInit>::COPY),
        ("BitFlip", Asked::<BitFlip>::CLONE, Asked::<BitFlip>::COPY),
        (
            "OnePointCrossover",
            Asked::<OnePointCrossover>::CLONE,
            Asked::<OnePointCrossover>::COPY,
        ),
        (
            "TwoPointCrossover",
            Asked::<TwoPointCrossover>::CLONE,
            Asked::<TwoPointCrossover>::COPY,
        ),
        (
            "UniformCrossover",
            Asked::<UniformCrossover>::CLONE,
            Asked::<UniformCrossover>::COPY,
        ),
        (
            "SpaceError",
            Asked::<SpaceError>::CLONE,
            Asked::<SpaceError>::COPY,
        ),
    ];
    let expected = [
        ("Rng", false, false),
        ("Probability", true, true),
        ("RealSpace", true, false),
        ("RealInit", true, false),
        ("RealGaussian", true, false),
        ("RealReset", true, false),
        ("BitSpace", true, false),
        ("BitInit", true, false),
        ("BitFlip", true, false),
        ("OnePointCrossover", true, false),
        ("TwoPointCrossover", true, false),
        ("UniformCrossover", true, false),
        ("SpaceError", true, false),
    ];
    assert_eq!(asked, expected);
}

/// A space is compared, and promises no more than that.
#[test]
fn a_space_is_compared_and_promises_no_total_equality() {
    let asked = [
        // A type that promises it, so that the question can be answered
        // with yes.
        ("SpaceError", Asked::<SpaceError>::EQ),
        ("RealSpace", Asked::<RealSpace>::EQ),
        ("BitSpace", Asked::<BitSpace>::EQ),
    ];
    assert_eq!(
        asked,
        [
            ("SpaceError", true),
            ("RealSpace", false),
            ("BitSpace", false)
        ]
    );
}

/// A caller's own code reaches the parts through the traits of the core, also
/// behind a pointer.
#[test]
fn the_parts_are_used_through_the_traits_of_the_core() {
    let space = BitSpace::new(8).unwrap();
    let init: Box<dyn Init<Vec<bool>>> = Box::new(space.initializer());
    let cross: Box<dyn Crossover<Vec<bool>>> = Box::new(TwoPointCrossover);
    let mutate: Box<dyn Mutate<Vec<bool>>> = Box::new(space.flip(Probability::HALF));
    let mut rng = gefe_core::RootKey::from_seed(gefe_core::Seed(1))
        .for_purpose(gefe_core::Purpose::Caller)
        .stream();
    let (a, b) = (init.init(&mut rng), init.init(&mut rng));
    let mut child = cross.crossover(&a, &b, &mut rng);
    mutate.mutate(&mut child, &mut rng);
    assert!(space.contains(&child));
}

#[test]
fn the_parts_of_real_vectors_are_used_through_the_traits_of_the_core() {
    let space = RealSpace::new(8, -1.0, 1.0).unwrap();
    let init: Box<dyn Init<Vec<f64>>> = Box::new(space.initializer());
    let cross: Box<dyn Crossover<Vec<f64>>> = Box::new(UniformCrossover);
    let mutations: [Box<dyn Mutate<Vec<f64>>>; 2] = [
        Box::new(space.gaussian(Probability::HALF, 0.5).unwrap()),
        Box::new(space.reset(Probability::HALF)),
    ];
    let mut rng = gefe_core::RootKey::from_seed(gefe_core::Seed(1))
        .for_purpose(gefe_core::Purpose::Caller)
        .stream();
    let (a, b) = (init.init(&mut rng), init.init(&mut rng));
    let mut child = cross.crossover(&a, &b, &mut rng);
    for mutate in &mutations {
        mutate.mutate(&mut child, &mut rng);
    }
    assert!(space.contains(&child));
}
