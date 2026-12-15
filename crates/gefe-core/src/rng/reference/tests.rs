use core::num::NonZeroU64;
use std::cell::RefCell;
use std::collections::BTreeSet;

use proptest::prelude::Strategy;

use super::{
    Reference, TWO_POW_32, TWO_POW_63, bounds, keys, numbers, stream_that_begins_with,
    words_handed_out,
};
use crate::property_config::check;
use crate::rng::{Key, Seed};

/// How many values a counting test looks at.
const COUNTED: u32 = 20_000;

#[test]
fn the_reference_is_placed_by_blocks_of_sixteen_words() {
    let key = [1, 2, 3, 4, 5, 6, 7, 8];
    let mut from_the_start = Reference::new(&key, 0);
    for _ in 0..16 * 3 {
        from_the_start.word();
    }
    let mut placed = Reference::at_block(&key, 0, 3);
    for _ in 0..32 {
        assert_eq!(placed.word(), from_the_start.word());
    }
}

#[test]
fn a_draw_of_the_reference_is_two_words_with_the_first_as_the_low_half() {
    let key = [9; 8];
    let mut words = Reference::new(&key, 0);
    let mut draws = Reference::new(&key, 0);
    let low = u64::from(words.word());
    let high = u64::from(words.word());
    assert_eq!(draws.draw(), low + high * TWO_POW_32);
}

#[test]
fn the_words_that_a_stream_handed_out_are_counted() {
    let mut rng = Key::from_seed(Seed(1)).stream();
    assert_eq!(words_handed_out(&rng), 0);
    for expected in 1..=40_u128 {
        rng.next_word();
        assert_eq!(words_handed_out(&rng), expected);
    }
    let before = words_handed_out(&rng);
    rng.next_u64();
    assert_eq!(words_handed_out(&rng) - before, 2);
}

#[test]
fn a_stream_begins_with_the_draws_that_a_test_gives_it() {
    let key = [7; 8];
    let mut rng = stream_that_begins_with(&[3, u64::MAX, TWO_POW_32], key);
    let start = words_handed_out(&rng);
    assert_eq!(rng.next_u64(), 3);
    assert_eq!(rng.next_u64(), u64::MAX);
    assert_eq!(rng.next_u64(), TWO_POW_32);
    assert_eq!(words_handed_out(&rng) - start, 6);
    // And then it goes on with the stream of its key, from the block after the given one.
    let mut reference = Reference::at_block(&key, 0, 1);
    for _ in 0..40 {
        assert_eq!(rng.next_word(), reference.word());
    }
}

/// The values that a strategy gives in a run.
fn drawn<S: Strategy>(seed: u64, strategy: &S) -> std::vec::Vec<S::Value> {
    let values = RefCell::new(std::vec::Vec::new());
    check(seed, COUNTED, strategy, |value| {
        values.borrow_mut().push(value);
        Ok(())
    });
    values.into_inner()
}

/// A kind of number: its name, whether a number is of it, and how many of
/// [`COUNTED`] values are of it at least.
///
/// Each arm of a strategy has a kind that almost only that arm gives. The
/// least number is far below the share of the arm, so that a run with a
/// fresh seed does not fail by chance, and far above what is left without
/// the arm, so that an arm that is lost or narrowed fails the test.
type Kind = (&'static str, fn(u64) -> bool, usize);

/// The kinds of [`numbers`]. Its sixteen shares are 1250 values each.
const KINDS_OF_NUMBERS: [Kind; 7] = [
    ("zero", |n| n == 0, 800),
    ("from 1 to 16", |n| (1..=16).contains(&n), 1800),
    // The five values around 2^32 share 2500.
    ("just below 2^32", |n| n == TWO_POW_32 - 1, 300),
    ("2^32", |n| n == TWO_POW_32, 300),
    (
        "just above 2^32",
        |n| n == TWO_POW_32 + 1 || n == TWO_POW_32 + 2,
        700,
    ),
    // Two arms give these: one has 5000, the other 7500.
    (
        "above 2^32 and its neighbors, below the largest",
        |n| n > TWO_POW_32 + 2 && n < u64::MAX,
        10_500,
    ),
    ("the largest", |n| n == u64::MAX, 800),
];

/// The kinds of [`bounds`]. Its 22 shares are about 909 values each.
const KINDS_OF_BOUNDS: [Kind; 8] = [
    ("one", |n| n == 1, 600),
    ("from 2 to 64", |n| (2..=64).contains(&n), 2200),
    (
        "a power of two above 64",
        |n| n > 64 && n.is_power_of_two(),
        1200,
    ),
    (
        "above 64 and below 2^32, no power of two",
        |n| n > 64 && n < TWO_POW_32 && !n.is_power_of_two(),
        2100,
    ),
    (
        "above 2^32 and below 2^63, no power of two",
        |n| n > TWO_POW_32 && n < TWO_POW_63 && !n.is_power_of_two(),
        3000,
    ),
    (
        "above 2^63, up to one and a half times 2^63",
        |n| n > TWO_POW_63 && n <= TWO_POW_63 + (TWO_POW_63 >> 1),
        4700,
    ),
    (
        "above one and a half times 2^63, below the largest",
        |n| n > TWO_POW_63 + (TWO_POW_63 >> 1) && n < u64::MAX,
        1300,
    ),
    ("the largest", |n| n == u64::MAX, 600),
];

/// Fails where fewer values are of a kind than the kind asks for.
fn assert_every_kind_has_its_share(values: &[u64], kinds: &[Kind]) {
    for (kind, holds, least) in kinds {
        let count = values.iter().filter(|n| holds(**n)).count();
        assert!(
            count >= *least,
            "of {COUNTED} values, {count} are {kind}, and at least {least} have to be"
        );
    }
}

// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generated_numbers_hold_every_kind_with_its_share() {
    assert_every_kind_has_its_share(&drawn(0x9e04_0001, &numbers()), &KINDS_OF_NUMBERS);
}

// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generated_bounds_hold_every_kind_with_its_share() {
    let bounds = drawn(0x9e04_0002, &bounds());
    assert!(bounds.iter().all(|n| *n != 0), "a bound of zero");
    assert_every_kind_has_its_share(&bounds, &KINDS_OF_BOUNDS);
}

/// The branch that refuses a draw and repeats it is what a weak generator of
/// bounds never reaches.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generated_bounds_make_a_stream_repeat_a_draw_often() {
    let repeated = drawn(0x9e04_0003, &(bounds(), keys()))
        .into_iter()
        .filter(|(bound, key)| {
            let mut rng = Key { words: *key }.stream();
            let before = words_handed_out(&rng);
            rng.below(NonZeroU64::new(*bound).unwrap());
            words_handed_out(&rng) - before > 2
        })
        .count();
    assert!(
        repeated >= 2000,
        "a draw was repeated in {repeated} of {COUNTED} cases"
    );
}

// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generated_keys_differ_in_every_word() {
    let keys = drawn(0x9e04_0004, &keys());
    for word in 0..8 {
        let values: BTreeSet<u32> = keys.iter().map(|key| key[word]).collect();
        // 20,000 draws of 32 bits: two that are equal are rare.
        assert!(
            values.len() >= 19_900,
            "word {word} of the keys has only {} values",
            values.len()
        );
        // Both halves of the word are used.
        assert!(values.iter().any(|value| *value > 0xffff));
        assert!(values.iter().any(|value| value & 0xffff != 0));
    }
}
