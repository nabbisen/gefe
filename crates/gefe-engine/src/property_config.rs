//! The configuration of the property tests.
//!
//! Every package of gefe that has property tests holds this file, and the
//! file of its tests, as the same text. A check compares the copies.
//!
//! A property test is an ordinary test that calls [`check`]. It states its
//! seed and its number of cases:
//!
//! ```ignore
//! #[test]
//! fn a_sum_does_not_depend_on_the_order() {
//!     check(0x5eed_0001, 10_000, &(any::<u32>(), any::<u32>()), |(a, b)| {
//!         prop_assert_eq!(u64::from(a) + u64::from(b), u64::from(b) + u64::from(a));
//!         Ok(())
//!     });
//! }
//! ```
//!
//! # What it holds
//!
//! - **A fixed seed.** A commit gives the same result on every run and on
//!   every platform. A test states its seed.
//! - **A fresh seed, where the build asks for it.** In a build with the flag
//!   `gefe_fresh_seeds`, each call draws a new seed from the test library's
//!   own source, which is the system's. Nothing here reads a clock.
//! - **A failure can be repeated.** It prints the case, made as small as the
//!   library could make it, and the seed of the run. No file of earlier
//!   failures is written or read: a failure becomes a regression test.
//! - **Nothing comes from the surroundings.** Every value of the library's
//!   configuration is set below. The macro `proptest!` of the library is not
//!   used anywhere in gefe: it replaces values of a configuration by
//!   variables of the environment, such as `PROPTEST_CASES`, and without a
//!   configuration it takes a new seed at every run and writes a file of
//!   failures next to the sources. A check refuses the names through which
//!   a test could go around this module.
//! - **A strategy states its sizes.** A collection whose size is not stated
//!   takes the library's default range, which the library reads from the
//!   environment, whatever the configuration below says. The check refuses
//!   the name of that range, `SizeRange::default`. A strategy that takes it
//!   without naming it, such as `any::<Vec<u8>>()`, is found by a review.
//! - **Fewer cases under the interpreter**, which is slow: at most
//!   [`CASES_UNDER_INTERPRETER`].

use proptest::strategy::Strategy;
use proptest::test_runner::{
    Config, RngAlgorithm, RngSeed, TestCaseError, TestRunner, noop_result_cache,
};

#[cfg(test)]
mod tests;

/// The number of cases that a property test runs under the interpreter, at
/// most.
pub(crate) const CASES_UNDER_INTERPRETER: u32 = 32;

/// Runs `property` on `cases` values of `strategy`, and panics when one of
/// them fails.
///
/// `seed` is the fixed seed of the calling test.
pub(crate) fn check<S: Strategy>(
    seed: u64,
    cases: u32,
    strategy: &S,
    property: impl Fn(S::Value) -> Result<(), TestCaseError>,
) {
    let seed = seed_of_this_run(seed);
    let mut runner = runner(seed, cases_of_this_run(cases));
    if let Err(failure) = runner.run(strategy, property) {
        panic!("{failure}\n{}", how_to_repeat(seed));
    }
}

/// The runner of a run: its configuration is that of [`config`], whole.
fn runner(seed: u64, cases: u32) -> TestRunner {
    TestRunner::new(config(seed, cases))
}

/// The number of cases that a test runs, of the number that it states.
pub(crate) fn cases_of_this_run(stated: u32) -> u32 {
    if cfg!(miri) {
        stated.min(CASES_UNDER_INTERPRETER)
    } else {
        stated
    }
}

/// The seed of a run: the fixed one of the test.
#[cfg(not(gefe_fresh_seeds))]
fn seed_of_this_run(fixed: u64) -> u64 {
    fixed
}

/// The seed of a run: a fresh one, from the test library's own source.
#[cfg(gefe_fresh_seeds)]
fn seed_of_this_run(_fixed: u64) -> u64 {
    use proptest::strategy::ValueTree;

    // A runner that the library seeds from the system. The first number that
    // it draws is the seed, so that a failure can name it.
    let mut source = TestRunner::new(Config {
        rng_seed: RngSeed::Random,
        ..config(0, 1)
    });
    match proptest::num::u64::ANY.new_tree(&mut source) {
        Ok(drawn) => drawn.current(),
        Err(reason) => panic!("no fresh seed could be drawn: {reason}"),
    }
}

/// What a failure says about its seed.
#[cfg(not(gefe_fresh_seeds))]
fn how_to_repeat(seed: u64) -> std::string::String {
    std::format!(
        "Seed of the run: {seed:#018x}, the fixed seed of this test. The failure repeats with every run."
    )
}

/// What a failure says about its seed.
#[cfg(gefe_fresh_seeds)]
fn how_to_repeat(seed: u64) -> std::string::String {
    std::format!(
        "Seed of the run: {seed:#018x}, a fresh one. To repeat the failure, make the case above \
         a regression test, or state this seed in the test and build without `gefe_fresh_seeds`."
    )
}

/// The configuration of a run. Every field is set here.
///
/// The fields are written out, the hidden one among them, and no value is
/// taken from `Config::default()`: that one reads the environment. A version
/// of the library with a further field does not build here until someone has
/// decided its value.
fn config(seed: u64, cases: u32) -> Config {
    Config {
        cases,
        rng_seed: RngSeed::Fixed(seed),
        rng_algorithm: RngAlgorithm::ChaCha,
        // No file of earlier failures.
        failure_persistence: None,
        source_file: None,
        test_name: None,
        // How long the library looks for a smaller failing case: a number of
        // steps. The limit by a span of time is switched off: with it, the
        // case that a failure names would depend on the speed of the machine.
        max_shrink_iters: 4096,
        max_shrink_time: 0,
        // How often a strategy may refuse a value before the test gives up.
        max_local_rejects: 65_536,
        max_global_rejects: 1024,
        // How often, while it looks for a smaller case, the library draws
        // the inner value of a `prop_flat_map` again. When the steps above
        // are used up, it goes on drawing until these are used up too, and
        // runs no test meanwhile. With its own default, a million, a failing
        // test of a strategy that nests such maps took more than ten minutes
        // to say that it failed. No more of them than steps can be of use.
        max_flat_map_regens: 4096,
        // The library has this field for the size of a collection whose
        // strategy states none, and does not read it there: it reads its
        // own default configuration, and with it the environment. So gefe's
        // strategies state their sizes, and a check refuses the name of the
        // default range.
        max_default_size_range: 100,
        // No record of the values that a run has tried: each is tried as it
        // comes.
        result_cache: noop_result_cache,
        verbose: 0,
        _non_exhaustive: (),
    }
}
