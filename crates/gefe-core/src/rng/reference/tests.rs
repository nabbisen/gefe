use core::num::NonZeroU64;
use std::cell::RefCell;
use std::collections::BTreeSet;

use proptest::prelude::Strategy;

use super::{
    Reference, TWO_POW_32, TWO_POW_63, bounds, keys, numbers, stream_that_begins_with,
    words_handed_out,
};
use crate::property_config::check;
use crate::rng::Key;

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
    let mut rng = Key { words: [1; 8] }.stream();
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

/// Where a number lies among those of its kind: its place, counted from 0,
/// and the number of places.
type Place = (fn(u64) -> u64, u64);

/// A kind of number: its name, whether a number is of it, how many of
/// [`COUNTED`] values are of it at least, and, for a kind that an arm gives
/// over a range, the place of a number in that range.
///
/// Each arm of a strategy has a kind that almost only that arm gives. The
/// least number is far below the share of the arm, so that a run with a
/// fresh seed does not fail by chance, and far above what is left without
/// the arm, so that an arm that is lost fails the test. The places are for
/// an arm that is narrowed: the numbers of a kind have to lie in every
/// quarter of its range.
type Kind = (&'static str, fn(u64) -> bool, usize, Option<Place>);

/// One and a half times 2^63.
const THREE_HALVES_OF_2_POW_63: u64 = TWO_POW_63 + (TWO_POW_63 >> 1);

/// The kinds of [`numbers`]. Its sixteen shares are 1250 values each.
const KINDS_OF_NUMBERS: [Kind; 10] = [
    ("zero", |n| n == 0, 800, None),
    (
        "from 1 to 16",
        |n| (1..=16).contains(&n),
        1800,
        Some((|n| n - 1, 16)),
    ),
    // The five values around 2^32 share 2500.
    ("two below 2^32", |n| n == TWO_POW_32 - 2, 300, None),
    ("one below 2^32", |n| n == TWO_POW_32 - 1, 300, None),
    ("2^32", |n| n == TWO_POW_32, 300, None),
    ("one above 2^32", |n| n == TWO_POW_32 + 1, 300, None),
    ("two above 2^32", |n| n == TWO_POW_32 + 2, 300, None),
    // An arm of its own has 2500 of each of the next two, and the arm of
    // every number has 3750.
    (
        "above 2^32 and its neighbors, below 2^63",
        |n| n > TWO_POW_32 + 2 && n < TWO_POW_63,
        5000,
        Some((|n| n >> 61, 4)),
    ),
    (
        "from 2^63, below the largest",
        |n| (TWO_POW_63..u64::MAX).contains(&n),
        5000,
        Some((|n| (n >> 61) - 4, 4)),
    ),
    ("the largest", |n| n == u64::MAX, 800, None),
];

/// The kinds of [`bounds`]. Its 22 shares are about 909 values each.
const KINDS_OF_BOUNDS: [Kind; 8] = [
    ("one", |n| n == 1, 600, None),
    (
        "from 2 to 64",
        |n| (2..=64).contains(&n),
        2200,
        Some((|n| n - 2, 63)),
    ),
    // The powers from 2^7 to 2^63.
    (
        "a power of two above 64",
        |n| n > 64 && n.is_power_of_two(),
        1200,
        Some((|n| u64::from(n.trailing_zeros()) - 7, 57)),
    ),
    (
        "above 64 and below 2^32, no power of two",
        |n| n > 64 && n < TWO_POW_32 && !n.is_power_of_two(),
        2100,
        Some((|n| n >> 30, 4)),
    ),
    (
        "above 2^32 and below 2^63, no power of two",
        |n| n > TWO_POW_32 && n < TWO_POW_63 && !n.is_power_of_two(),
        3000,
        Some((|n| n >> 61, 4)),
    ),
    (
        "above 2^63, up to one and a half times 2^63",
        |n| n > TWO_POW_63 && n <= THREE_HALVES_OF_2_POW_63,
        4700,
        Some((|n| (n - TWO_POW_63 - 1) >> 60, 4)),
    ),
    (
        "above one and a half times 2^63, below the largest",
        |n| n > THREE_HALVES_OF_2_POW_63 && n < u64::MAX,
        1300,
        Some((|n| (n - THREE_HALVES_OF_2_POW_63 - 1) >> 60, 4)),
    ),
    ("the largest", |n| n == u64::MAX, 600, None),
];

/// Fails where fewer values are of a kind than the kind asks for.
fn assert_every_kind_has_its_share(values: &[u64], kinds: &[Kind]) {
    for (kind, holds, least, _) in kinds {
        let count = values.iter().filter(|n| holds(**n)).count();
        assert!(
            count >= *least,
            "of {COUNTED} values, {count} are {kind}, and at least {least} have to be"
        );
    }
}

/// An arm that is narrowed still gives its share, of fewer numbers. So the
/// numbers of a kind have to lie in every quarter of the range of the kind,
/// and have to be many different ones.
///
/// A quarter gets a quarter of what the arm gives, which is more than a
/// quarter of the least number. A tenth of the least number is asked for:
/// fewer would be no chance, and a range that is cut to less than about four
/// fifths leaves its last quarter below that. A cut that is smaller is not
/// seen here.
fn assert_every_kind_spreads_over_its_range(values: &[u64], kinds: &[Kind]) {
    for (kind, holds, least, place) in kinds {
        let Some((place, places)) = place else {
            continue;
        };
        let of_the_kind: std::vec::Vec<u64> =
            values.iter().copied().filter(|n| holds(*n)).collect();
        for quarter in 0..4 {
            let count = of_the_kind
                .iter()
                .filter(|n| place(**n) * 4 / places == quarter)
                .count();
            assert!(
                count >= least / 10,
                "{kind}: {count} lie in quarter {quarter} of the range, and at least {} have to",
                least / 10
            );
        }
        // Half the least number of different values, or every value of a
        // kind that has fewer.
        let wanted = (least / 2).min(usize::try_from(*places).unwrap_or(usize::MAX));
        let different: BTreeSet<u64> = of_the_kind.iter().copied().collect();
        assert!(
            different.len() >= wanted,
            "{kind}: {} different numbers, and at least {wanted} have to be",
            different.len()
        );
    }
}

/// Fails where one of the lowest `bits` bits is set in fewer than four of
/// ten values, or in more than six of ten. With some thousands of values
/// whose bits are drawn alike, a share that far from one half is no chance.
fn assert_every_bit_varies(what: &str, values: &[u64], bits: u32) {
    assert!(values.len() >= 2000, "{what}: only {} values", values.len());
    for bit in 0..bits {
        let set = values.iter().filter(|n| (**n >> bit) & 1 == 1).count();
        assert!(
            set * 10 >= values.len() * 4 && set * 10 <= values.len() * 6,
            "{what}: bit {bit} is set in {set} of {} values",
            values.len()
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
fn the_generated_numbers_of_a_kind_spread_over_its_range() {
    let numbers = drawn(0x9e04_0005, &numbers());
    assert_every_kind_spreads_over_its_range(&numbers, &KINDS_OF_NUMBERS);
    // Above 2^32, three arms draw: one with the highest bit, one without it,
    // and one with every bit alike. Together every bit is set in one half.
    let large: std::vec::Vec<u64> = numbers
        .into_iter()
        .filter(|n| *n > TWO_POW_32 + 2 && *n < u64::MAX)
        .collect();
    assert_every_bit_varies("a number above 2^32", &large, 64);
}

// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generated_bounds_hold_every_kind_with_its_share() {
    let bounds = drawn(0x9e04_0002, &bounds());
    assert!(bounds.iter().all(|n| *n != 0), "a bound of zero");
    assert_every_kind_has_its_share(&bounds, &KINDS_OF_BOUNDS);
}

// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generated_bounds_of_a_kind_spread_over_its_range() {
    assert_every_kind_spreads_over_its_range(&drawn(0x9e04_0006, &bounds()), &KINDS_OF_BOUNDS);
}

/// A range that is whole can still be thinned: every second number of it, or
/// numbers whose lower half is always the same. So in each wide kind of
/// bounds, every bit below the ones that the range fixes has to vary.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn every_bit_of_the_wide_bounds_varies() {
    // Two batches, so that the smallest of these kinds has its 2000 values.
    let mut all = drawn(0x9e04_0007, &bounds());
    all.extend(drawn(0x9e04_0008, &bounds()));
    // (the kind, how many of its lowest bits are drawn alike)
    let wide = [
        ("above 64 and below 2^32, no power of two", 32),
        ("above 2^32 and below 2^63, no power of two", 63),
        ("above 2^63, up to one and a half times 2^63", 62),
        ("above one and a half times 2^63, below the largest", 62),
    ];
    for (name, bits) in wide {
        let (_, holds, _, _) = KINDS_OF_BOUNDS.iter().find(|kind| kind.0 == name).unwrap();
        let of_the_kind: std::vec::Vec<u64> = all.iter().copied().filter(|n| holds(*n)).collect();
        assert_every_bit_varies(name, &of_the_kind, bits);
    }
}

/// The kinds are decided by small functions of this file, and the places by
/// others. They are tried on the ends of each range.
#[test]
fn the_places_of_a_kind_are_those_of_its_range() {
    // (the kinds, the smallest and the largest number of each kind that has places)
    let ends_of_numbers = [
        (1, 16),
        (TWO_POW_32 + 3, TWO_POW_63 - 1),
        (TWO_POW_63, u64::MAX - 1),
    ];
    let ends_of_bounds = [
        (2, 64),
        (128, TWO_POW_63),
        (65, TWO_POW_32 - 1),
        (TWO_POW_32 + 1, TWO_POW_63 - 1),
        (TWO_POW_63 + 1, THREE_HALVES_OF_2_POW_63),
        (THREE_HALVES_OF_2_POW_63 + 1, u64::MAX - 1),
    ];
    for (kinds, ends) in [
        (&KINDS_OF_NUMBERS[..], &ends_of_numbers[..]),
        (&KINDS_OF_BOUNDS[..], &ends_of_bounds[..]),
    ] {
        let with_places = kinds.iter().filter(|kind| kind.3.is_some());
        assert_eq!(with_places.clone().count(), ends.len());
        for ((kind, holds, _, place), (smallest, largest)) in with_places.zip(ends) {
            let (place, places) = place.unwrap();
            assert!(holds(*smallest) && holds(*largest), "{kind}");
            assert_eq!(place(*smallest) * 4 / places, 0, "{kind}");
            assert_eq!(place(*largest) * 4 / places, 3, "{kind}");
        }
    }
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
        // Every bit of the word is drawn, and none more often than another.
        let wide: std::vec::Vec<u64> = keys.iter().map(|key| u64::from(key[word])).collect();
        assert_every_bit_varies("a word of a key", &wide, 32);
    }
    // Each word is drawn for itself: a key with two words that are equal is
    // one in some hundred million.
    let with_equal_words = keys
        .iter()
        .filter(|key| key.iter().collect::<BTreeSet<_>>().len() < 8)
        .count();
    assert!(
        with_equal_words <= 2,
        "{with_equal_words} of {COUNTED} keys have two words that are equal"
    );
}
