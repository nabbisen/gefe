use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::string::String;
use std::vec::Vec;

use proptest::num::u64::ANY;
use proptest::test_runner::{RngAlgorithm, RngSeed, TestCaseError};

use super::{CASES_UNDER_INTERPRETER, cases_of_this_run, check, config};

/// The values that a run of `cases` cases draws.
fn values(seed: u64, cases: u32) -> Vec<u64> {
    let seen = RefCell::new(Vec::new());
    check(seed, cases, &ANY, |value| {
        seen.borrow_mut().push(value);
        Ok(())
    });
    seen.into_inner()
}

#[test]
fn a_run_has_the_stated_number_of_cases() {
    let expected = if cfg!(miri) {
        CASES_UNDER_INTERPRETER
    } else {
        300
    };
    assert_eq!(cases_of_this_run(300), expected);
    assert_eq!(u32::try_from(values(1, 300).len()), Ok(expected));
}

#[test]
fn a_small_number_of_cases_is_not_raised() {
    assert_eq!(cases_of_this_run(1), 1);
    assert_eq!(values(1, 1).len(), 1);
}

#[cfg(not(gefe_fresh_seeds))]
#[test]
fn a_seed_gives_the_same_values_at_every_run() {
    assert_eq!(values(7, 20), values(7, 20));
}

#[cfg(not(gefe_fresh_seeds))]
#[test]
fn another_seed_gives_other_values() {
    assert_ne!(values(7, 20), values(8, 20));
}

/// The values of one seed, written out: the same in every run, on every
/// platform, and from one build to the next. A generator of another kind, or
/// a version of the test library that draws in another way, fails here, and
/// is then a decision and no surprise.
#[cfg(not(gefe_fresh_seeds))]
#[test]
fn a_seed_gives_the_values_that_are_written_here() {
    assert_eq!(
        values(7, 3),
        [
            12_433_080_904_462_569_883,
            3_926_653_364_023_873_928,
            16_324_354_214_047_223_649,
        ]
    );
}

#[test]
fn the_configuration_takes_nothing_from_the_surroundings() {
    let config = config(7, 300);
    assert_eq!(config.cases, 300);
    assert!(matches!(config.rng_seed, RngSeed::Fixed(7)));
    assert!(matches!(config.rng_algorithm, RngAlgorithm::ChaCha));
    // No file of earlier failures is read or written.
    assert!(config.failure_persistence.is_none());
    assert!(config.source_file.is_none());
    assert!(config.test_name.is_none());
    // A number of steps bounds the search for a smaller case, and no span of time.
    assert_eq!(config.max_shrink_iters, 4096);
    assert_eq!(config.max_shrink_time, 0);
    assert_eq!(config.verbose, 0);
}

/// The fresh pass: the stated seed is not used. Two runs agree by chance once
/// in 2^64 pairs of seeds.
#[cfg(gefe_fresh_seeds)]
#[test]
fn a_fresh_seed_is_another_one_at_every_run() {
    assert_ne!(super::seed_of_this_run(7), super::seed_of_this_run(7));
    assert_ne!(values(7, 20), values(7, 20));
}

#[test]
fn a_failure_names_the_smallest_case_and_the_seed() {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        check(0x00c0_ffee, 500, &ANY, |value| {
            if value >= 1000 {
                Err(TestCaseError::fail("too large"))
            } else {
                Ok(())
            }
        });
    }));
    let Err(payload) = outcome else {
        panic!("a property that fails did not fail the test");
    };
    let Some(message) = payload.downcast_ref::<String>() else {
        panic!("the failure carries no message");
    };
    assert!(message.contains("too large"), "{message}");
    assert!(message.contains("minimal failing input: 1000"), "{message}");
    assert!(message.contains("Seed of the run: 0x"), "{message}");
    #[cfg(not(gefe_fresh_seeds))]
    assert!(
        message.contains("0x0000000000c0ffee, the fixed seed"),
        "{message}"
    );
}
