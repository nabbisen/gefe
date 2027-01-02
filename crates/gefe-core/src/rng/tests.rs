use core::num::{NonZeroU64, NonZeroUsize};
use std::vec::Vec;

use gefe_math::{ln, sqrt};
use proptest::prelude::Strategy;

use super::block::{WORDS, block};
use super::reference::{
    DERIVE, DIGEST, Reference, SEED, STREAM, TWO_POW_32, TWO_POW_63, bounds, keys, numbers,
    stream_that_begins_with, words_handed_out,
};
use super::{Key, Rng, RootKey, Seed, as_u64, successor};
use crate::property_config::check;
use crate::{Probability, Purpose};

/// How many keys are compared with the reference, and over how many words
/// each.
const KEYS: u32 = 2_000;
const WORDS_OF_A_KEY: u32 = if cfg!(miri) { 64 } else { 1_024 };

/// How many words of one stream are compared with the reference.
const WORDS_OF_A_LONG_STREAM: u32 = if cfg!(miri) { 2_000 } else { 4_000_000 };

/// How many cases a property of a routine is tried on.
const CASES: u32 = 20_000;

/// The key with the given words.
fn key_of(words: [u32; 8]) -> Key {
    Key { words }
}

/// The stream that the code of a caller gets from a seed.
fn stream_of(seed: u64) -> Rng {
    RootKey::from_seed(Seed(seed))
        .for_purpose(Purpose::Caller)
        .stream()
}

/// The seven purposes with their labels, as the design numbers them.
const PURPOSES: [(Purpose, u64); 7] = [
    (Purpose::Initialization, 1),
    (Purpose::Variation, 2),
    (Purpose::DataSplit, 3),
    (Purpose::Caller, 4),
    (Purpose::DomainPoints, 5),
    (Purpose::TestVectors, 6),
    (Purpose::CheckSample, 7),
];

/// The words of a seed as a key: its low half, its high half, and zeros.
fn plain_of_a_seed(seed: u64) -> [u32; 8] {
    let low = u32::try_from(seed % TWO_POW_32).unwrap();
    let high = u32::try_from(seed / TWO_POW_32).unwrap();
    [low, high, 0, 0, 0, 0, 0, 0]
}

/// The words of a digest as a key: four bytes to a word, the low byte first.
fn plain_of_a_digest(digest: &[u8; 32]) -> [u32; 8] {
    let mut plain = [0; 8];
    for (position, word) in plain.iter_mut().enumerate() {
        *word = u32::from(digest[4 * position])
            + u32::from(digest[4 * position + 1]) * 0x100
            + u32::from(digest[4 * position + 2]) * 0x1_0000
            + u32::from(digest[4 * position + 3]) * 0x100_0000;
    }
    plain
}

/// The digest that holds the words of a key, as [`plain_of_a_digest`] reads
/// them.
fn digest_of(words: [u32; 8]) -> [u8; 32] {
    let mut digest = [0; 32];
    let (groups, _) = digest.as_chunks_mut::<4>();
    for (group, word) in groups.iter_mut().zip(words) {
        *group = word.to_le_bytes();
    }
    digest
}

/// Two streams with the same numbers: the same key, twice.
fn twins(words: [u32; 8]) -> (Rng, Rng) {
    (key_of(words).stream(), key_of(words).stream())
}

/// How many draws a routine took.
fn draws_between(before: u128, rng: &Rng) -> u128 {
    let words = words_handed_out(rng) - before;
    assert_eq!(words % 2, 0, "half a draw");
    words / 2
}

fn bound(n: u64) -> NonZeroU64 {
    NonZeroU64::new(n).unwrap()
}

fn length(n: usize) -> NonZeroUsize {
    NonZeroUsize::new(n).unwrap()
}

// ---------------------------------------------------------------------------
// The stream

// trace: REP-10 TH-23
#[test]
fn the_stream_of_a_key_is_the_words_of_the_reference() {
    check(0x57e4_0001, KEYS, &keys(), |words| {
        let mut rng = key_of(words).stream();
        let mut reference = Reference::new(&words, STREAM);
        for position in 0..WORDS_OF_A_KEY {
            proptest::prop_assert_eq!(rng.next_word(), reference.word(), "word {}", position);
        }
        Ok(())
    });
}

// trace: REP-10 TH-23
#[test]
fn a_long_stream_is_the_words_of_the_reference() {
    let key = RootKey::from_seed(Seed(42)).for_purpose(Purpose::Variation);
    let words = key.words;
    let mut rng = key.stream();
    let mut reference = Reference::new(&words, STREAM);
    for position in 0..WORDS_OF_A_LONG_STREAM {
        assert_eq!(rng.next_word(), reference.word(), "word {position}");
    }
}

// trace: REP-10
#[test]
fn a_stream_passes_its_first_2_pow_32_blocks() {
    // No test runs a stream that far. A stream is placed two blocks before
    // the place where the counter carries into its second word.
    let words = [0x0123_4567; 8];
    let start = TWO_POW_32 - 2;
    let mut rng = Rng {
        key: words,
        counter: start,
        block: [0; WORDS],
        next: WORDS,
    };
    let mut reference = Reference::at_block(&words, STREAM, start);
    for position in 0..4 * WORDS {
        assert_eq!(rng.next_word(), reference.word(), "word {position}");
    }
    assert_eq!(rng.counter, TWO_POW_32 + 2);
}

#[test]
fn after_its_last_block_a_stream_begins_again_and_does_not_panic() {
    let words = [0x89ab_cdef; 8];
    let mut rng = Rng {
        key: words,
        counter: u64::MAX,
        block: [0; WORDS],
        next: WORDS,
    };
    let last: Vec<u32> = (0..WORDS).map(|_| rng.next_word()).collect();
    assert_eq!(last, block(&words, u64::MAX, STREAM));
    let first: Vec<u32> = (0..WORDS).map(|_| rng.next_word()).collect();
    assert_eq!(first, block(&words, 0, STREAM));
}

#[test]
fn a_new_stream_holds_no_word_before_its_first_block() {
    let mut rng = key_of([5; 8]).stream();
    assert_eq!(words_handed_out(&rng), 0);
    let [first, ..] = block(&[5; 8], 0, STREAM);
    assert_eq!(rng.next_word(), first);
}

// ---------------------------------------------------------------------------
// Keys

// trace: REP-10
#[test]
fn the_root_key_of_a_seed_is_the_first_eight_words_of_a_block_in_the_domain_of_seeds() {
    check(0x57e4_0002, CASES, &numbers(), |seed| {
        let expected = Reference::at_block(&plain_of_a_seed(seed), SEED, 0).key();
        proptest::prop_assert_eq!(RootKey::from_seed(Seed(seed)).words, expected);
        Ok(())
    });
}

#[test]
fn the_low_half_of_a_seed_is_the_first_word() {
    // Two seeds that differ in one half only give two keys, and the halves
    // are not swapped.
    let expected = Reference::at_block(&[7, 0, 0, 0, 0, 0, 0, 0], SEED, 0).key();
    assert_eq!(RootKey::from_seed(Seed(7)).words, expected);
    let expected = Reference::at_block(&[0, 7, 0, 0, 0, 0, 0, 0], SEED, 0).key();
    assert_eq!(RootKey::from_seed(Seed(7 * TWO_POW_32)).words, expected);
    // The highest bit of a seed is a bit like the others.
    let expected = Reference::at_block(&[0, 0x8000_0000, 0, 0, 0, 0, 0, 0], SEED, 0).key();
    assert_eq!(RootKey::from_seed(Seed(TWO_POW_63)).words, expected);
}

// trace: REP-10
#[test]
fn the_root_key_of_a_digest_is_the_first_eight_words_of_a_block_in_the_domain_of_digests() {
    let digests = proptest::array::uniform32(proptest::num::u8::ANY);
    check(0x57e4_0003, CASES, &digests, |digest| {
        let expected = Reference::at_block(&plain_of_a_digest(&digest), DIGEST, 0).key();
        proptest::prop_assert_eq!(RootKey::from_digest(&digest).words, expected);
        Ok(())
    });
}

#[test]
fn the_bytes_of_a_digest_are_taken_in_their_order() {
    let mut digest = [0; 32];
    digest[0] = 1;
    let expected = Reference::at_block(&[1, 0, 0, 0, 0, 0, 0, 0], DIGEST, 0).key();
    assert_eq!(RootKey::from_digest(&digest).words, expected);
    let mut digest = [0; 32];
    digest[31] = 1;
    let expected = Reference::at_block(&[0, 0, 0, 0, 0, 0, 0, 0x0100_0000], DIGEST, 0).key();
    assert_eq!(RootKey::from_digest(&digest).words, expected);
}

// trace: REP-11
#[test]
fn a_seed_and_a_digest_give_different_root_keys() {
    check(0x57e4_0013, CASES, &numbers(), |seed| {
        // The digest that holds the bytes of the seed, and zeros: as a key,
        // it has the words of the seed.
        let digest = digest_of(plain_of_a_seed(seed));
        proptest::prop_assert_eq!(plain_of_a_digest(&digest), plain_of_a_seed(seed));
        proptest::prop_assert_ne!(
            RootKey::from_seed(Seed(seed)).words,
            RootKey::from_digest(&digest).words
        );
        Ok(())
    });
}

// trace: REP-11
#[test]
fn no_child_of_a_key_and_no_piece_of_its_stream_is_the_root_key_of_its_words() {
    // A seed or a digest whose words are those of a key gives a root key
    // that this key cannot derive: the label 0 is tried in every case,
    // because an earlier design made a root key with it.
    let labels = (keys(), numbers());
    check(0x57e4_0014, CASES, &labels, |(words, label)| {
        let of_a_digest = RootKey::from_digest(&digest_of(words)).words;
        for label in [0, label] {
            proptest::prop_assert_ne!(key_of(words).derive(label).words, of_a_digest);
            proptest::prop_assert_ne!(
                Reference::at_block(&words, STREAM, label).key(),
                of_a_digest
            );
        }
        Ok(())
    });
    check(0x57e4_0015, CASES, &numbers(), |seed| {
        let plain = plain_of_a_seed(seed);
        let of_the_seed = RootKey::from_seed(Seed(seed)).words;
        proptest::prop_assert_ne!(key_of(plain).derive(0).words, of_the_seed);
        proptest::prop_assert_ne!(Reference::new(&plain, STREAM).key(), of_the_seed);
        Ok(())
    });
}

// trace: REP-10 REP-11
#[test]
fn the_key_of_a_purpose_is_the_first_eight_words_of_the_block_of_its_label() {
    check(0x57e4_0016, 2_000, &keys(), |words| {
        let root = RootKey { words };
        for (purpose, label) in PURPOSES {
            let expected = Reference::at_block(&words, DERIVE, label).key();
            proptest::prop_assert_eq!(root.for_purpose(purpose).words, expected, "{:?}", purpose);
            // Asked for again, it is the same key.
            proptest::prop_assert_eq!(root.for_purpose(purpose).words, expected);
        }
        Ok(())
    });
}

// ---------------------------------------------------------------------------
// Known answers
//
// The numbers below were computed by an implementation that is neither this
// crate nor the reference of its tests, from the definition in the design:
// the block function with 8 rounds, the four domains, and the labels. That
// implementation gave the published block of a key of zeros, which a test of
// the block function holds. It is not in the repository. A reviewer computed
// every number below once more, with an implementation of their own. The
// first draw of the seventh purpose came later, by another implementation of
// the same kind, and was reviewed in the same way.
//
// They are the reproducibility promise in numbers. The tests above compare
// gefe with the reference, through the interface of the reference. These do
// not move when the reference changes, or when a line of gefe and a line of
// a test are changed together.

// trace: REP-10
#[test]
fn the_root_keys_are_the_known_ones() {
    assert_eq!(
        RootKey::from_seed(Seed(42)).words,
        [
            0x7e98_04fd,
            0x3a28_d901,
            0x9593_5bb3,
            0x8afc_f295,
            0xf543_85ec,
            0x8d98_c813,
            0x9d36_c229,
            0x954b_7a01,
        ]
    );
    assert_eq!(
        RootKey::from_seed(Seed(0xfedc_ba98_7654_3210)).words,
        [
            0x10ae_1bb3,
            0xf3a4_961d,
            0xdd59_ae37,
            0x0783_2db6,
            0xb4bd_01a4,
            0x0c5c_31ab,
            0x75e1_3c71,
            0x4ab0_91dd,
        ]
    );
    // The digest of the bytes 1 to 32.
    let mut digest = [0_u8; 32];
    for (byte, value) in digest.iter_mut().zip(1..) {
        *byte = value;
    }
    assert_eq!(
        RootKey::from_digest(&digest).words,
        [
            0x78fb_99c5,
            0xc6ca_18ef,
            0xfa9d_2296,
            0x9e52_8a22,
            0x96c2_2ca2,
            0x72c0_94dd,
            0x4ff2_63c7,
            0xbcd3_f11b,
        ]
    );
}

// trace: REP-10
#[test]
fn the_first_draw_of_each_purpose_is_the_known_one() {
    let known = [
        (Purpose::Initialization, 0xb739_40cb_f2d5_bd1f),
        (Purpose::Variation, 0xb03c_adbe_cc46_39f5),
        (Purpose::DataSplit, 0x7f1f_5da4_7ad6_7a57),
        (Purpose::Caller, 0x79b1_8a2f_0c2f_efb7),
        (Purpose::DomainPoints, 0x93d3_3d90_ab61_6f97),
        (Purpose::TestVectors, 0x509a_fbfe_d14a_be73),
        (Purpose::CheckSample, 0x5de0_279e_28c8_2f0d),
    ];
    let root = RootKey::from_seed(Seed(42));
    for (purpose, first) in known {
        let mut rng = root.for_purpose(purpose).stream();
        assert_eq!(rng.next_u64(), first, "{purpose:?}");
    }
}

// trace: REP-10
#[test]
fn the_draws_of_a_stream_are_the_known_ones() {
    let root = RootKey::from_seed(Seed(42));

    // The first draws of the stream of a caller, and the first of its second block.
    let mut rng = root.for_purpose(Purpose::Caller).stream();
    let first: Vec<u64> = (0..4).map(|_| rng.next_u64()).collect();
    assert_eq!(
        first,
        [
            0x79b1_8a2f_0c2f_efb7,
            0x29ca_7e3f_b9f7_39ad,
            0xfca1_dfa3_23c6_ca00,
            0x8852_904e_0a8e_e13e,
        ]
    );
    for _ in 4..8 {
        rng.next_u64();
    }
    assert_eq!(rng.next_u64(), 0x1467_8c02_2771_14f7);

    // Three levels down: the stream of slot 5 of generation 3.
    let mut rng = root
        .for_purpose(Purpose::Variation)
        .derive(3)
        .derive(5)
        .stream();
    let drawn: Vec<u64> = (0..4).map(|_| rng.next_u64()).collect();
    assert_eq!(
        drawn,
        [
            0x8bb8_1709_22a9_2d5b,
            0x25f7_3754_4e87_faa0,
            0x44da_b26c_0bbc_a706,
            0x8f29_5a37_aca9_bae9,
        ]
    );

    // The largest label.
    let mut rng = root.for_purpose(Purpose::Caller).derive(u64::MAX).stream();
    assert_eq!(
        [rng.next_u64(), rng.next_u64()],
        [0xf161_c0b5_f6aa_96d1, 0x037c_7829_cfd8_0084,]
    );

    // Below the root key of a digest: of the bytes 1 to 32.
    let mut digest = [0_u8; 32];
    for (byte, value) in digest.iter_mut().zip(1..) {
        *byte = value;
    }
    let mut rng = RootKey::from_digest(&digest)
        .for_purpose(Purpose::DomainPoints)
        .stream();
    assert_eq!(
        [rng.next_u64(), rng.next_u64()],
        [0x49a0_4b43_3d14_8e2d, 0x8396_96bb_7bef_78ad,]
    );
}

// ---------------------------------------------------------------------------
// Child keys

// trace: REP-10 REP-11
#[test]
fn a_child_key_is_the_first_eight_words_of_the_block_of_its_label() {
    check(
        0x57e4_0004,
        CASES,
        &(keys(), numbers()),
        |(words, label)| {
            let expected = Reference::at_block(&words, DERIVE, label).key();
            proptest::prop_assert_eq!(key_of(words).derive(label).words, expected);
            Ok(())
        },
    );
}

// trace: REP-11
#[test]
fn the_same_label_gives_the_same_stream_whatever_else_was_derived() {
    let labels = (keys(), numbers(), numbers());
    check(0x57e4_0005, 2_000, &labels, |(words, label, other)| {
        let parent = key_of(words);
        let mut first = parent.derive(label).stream();
        // Deriving another child, and drawing from it, changes nothing.
        let mut between = parent.derive(other).stream();
        between.next_u64();
        let mut again = parent.derive(label).stream();
        for _ in 0..2 * WORDS {
            proptest::prop_assert_eq!(first.next_word(), again.next_word());
        }
        Ok(())
    });
}

// trace: REP-11
#[test]
fn two_labels_give_two_streams() {
    let labels = (keys(), numbers(), numbers());
    check(0x57e4_0006, 2_000, &labels, |(words, label, other)| {
        if label == other {
            return Ok(());
        }
        let parent = key_of(words);
        proptest::prop_assert_ne!(parent.derive(label).words, parent.derive(other).words);
        let mut first = parent.derive(label).stream();
        let mut second = parent.derive(other).stream();
        let first: Vec<u32> = (0..8).map(|_| first.next_word()).collect();
        let second: Vec<u32> = (0..8).map(|_| second.next_word()).collect();
        proptest::prop_assert_ne!(first, second);
        Ok(())
    });
}

// trace: REP-11
#[test]
fn a_child_key_is_no_piece_of_the_stream_of_its_parent() {
    check(
        0x57e4_0007,
        2_000,
        &(keys(), 0..64_u64),
        |(words, label)| {
            let child = key_of(words).derive(label).words;
            // The eight words that the stream has at the place of that label.
            let mut at_the_same_place = Reference::at_block(&words, STREAM, label);
            proptest::prop_assert_ne!(child, at_the_same_place.key());
            Ok(())
        },
    );
}

// ---------------------------------------------------------------------------
// `next_u64`

// trace: REP-10
#[test]
fn a_draw_is_two_words_with_the_first_as_the_low_half() {
    check(0x57e4_0008, 2_000, &keys(), |words| {
        let mut rng = key_of(words).stream();
        let mut reference = Reference::new(&words, STREAM);
        // More draws than one block holds: eight. A draw is two whole words, so none
        // lies across two blocks, and the ninth is the first of the next block.
        for _ in 0..20 {
            let low = u64::from(reference.word());
            let high = u64::from(reference.word());
            proptest::prop_assert_eq!(rng.next_u64(), low + high * TWO_POW_32);
        }
        Ok(())
    });
}

// ---------------------------------------------------------------------------
// `below`

/// `below`, written a second way: with the remainder of a 128-bit division
/// for the threshold, and without the comparison that saves computing it.
fn below_by_definition(reference: &mut Reference, n: u64) -> (u64, u32) {
    let two_pow_64 = u128::from(u64::MAX) + 1;
    let threshold = (two_pow_64 - u128::from(n)) % u128::from(n);
    let mut draws = 0;
    loop {
        let product = u128::from(reference.draw()) * u128::from(n);
        draws += 1;
        if product % two_pow_64 >= threshold {
            return (u64::try_from(product / two_pow_64).unwrap(), draws);
        }
    }
}

// trace: REP-10
#[test]
fn a_bounded_draw_is_what_its_definition_gives_with_as_many_draws() {
    check(0x57e4_0009, CASES, &(keys(), bounds()), |(words, n)| {
        let mut rng = key_of(words).stream();
        let mut reference = Reference::new(&words, STREAM);
        // Several in a row: a draw that was repeated moves everything after it.
        for _ in 0..4 {
            let before = words_handed_out(&rng);
            let drawn = rng.below(bound(n));
            let (expected, draws) = below_by_definition(&mut reference, n);
            proptest::prop_assert_eq!(drawn, expected, "bound {}", n);
            proptest::prop_assert!(drawn < n);
            proptest::prop_assert_eq!(draws_between(before, &rng), u128::from(draws));
        }
        Ok(())
    });
}

/// The number that gives 1 when it is multiplied by 3 and the upper bits are
/// dropped.
const A_THIRD: u64 = 0xaaaa_aaaa_aaaa_aaab;

// trace: REP-10
#[test]
fn a_draw_is_repeated_exactly_while_the_low_half_is_below_the_threshold() {
    // (bound, the draws, the result, how many of the draws are taken)
    let table: [(u64, &[u64], u64, u128); 9] = [
        // With the bound 3 the threshold is 2^64 mod 3 = 1.
        // The draw 0 has the low half 0: below the threshold, and repeated.
        (3, &[0, 5], 0, 2),
        (3, &[0, 0, 0, A_THIRD], 2, 4),
        // The low half 1 is the threshold itself: not below it, and kept.
        (3, &[A_THIRD, 7], 2, 1),
        // The low half 2 is below the bound and not below the threshold: kept.
        (3, &[A_THIRD.wrapping_mul(2), 7], 1, 1),
        // With the bound 2^63 + 1 the threshold is 2^63 - 1.
        // The draw 2 has the low half 2: repeated. Without the repeat, the result would be 1.
        (TWO_POW_63 + 1, &[2, 1], 0, 2),
        // The draw 2^63 has the low half 2^63: below the bound, not below the threshold.
        (TWO_POW_63 + 1, &[TWO_POW_63, 2], TWO_POW_63 >> 1, 1),
        // A power of two has the threshold 0, and repeats nothing.
        (TWO_POW_32, &[0, 9], 0, 1),
        // The largest bound has the threshold 1, and gives its largest result.
        (u64::MAX, &[u64::MAX, 0], u64::MAX - 1, 1),
        (u64::MAX, &[0, u64::MAX], u64::MAX - 1, 2),
    ];
    for (n, draws, result, taken) in table {
        let mut rng = stream_that_begins_with(draws, [3; 8]);
        let before = words_handed_out(&rng);
        assert_eq!(rng.below(bound(n)), result, "bound {n}, draws {draws:?}");
        assert_eq!(
            draws_between(before, &rng),
            taken,
            "bound {n}, draws {draws:?}"
        );
    }
}

#[test]
fn the_bound_one_gives_zero_with_one_draw() {
    check(0x57e4_000a, 2_000, &keys(), |words| {
        let mut rng = key_of(words).stream();
        let before = words_handed_out(&rng);
        proptest::prop_assert_eq!(rng.below(bound(1)), 0);
        proptest::prop_assert_eq!(draws_between(before, &rng), 1);
        Ok(())
    });
}

#[test]
fn every_value_below_a_small_bound_is_drawn() {
    let mut rng = stream_of(7);
    let mut seen = [0_u32; 6];
    for _ in 0..600 {
        let drawn = usize::try_from(rng.below(bound(6))).unwrap();
        seen[drawn] += 1;
    }
    // Each of the six about a hundred times. The stream is fixed, so the counts are.
    assert!(seen.iter().all(|&count| count > 60), "{seen:?}");
}

// ---------------------------------------------------------------------------
// `index` and `pick`

// trace: REP-10
#[test]
fn an_index_is_the_bounded_draw_computed_in_64_bits() {
    let lengths = (
        keys(),
        bounds().prop_map(|n| usize::try_from(n).unwrap_or(usize::MAX)),
    );
    check(0x57e4_000b, CASES, &lengths, |(words, len)| {
        let (mut first, mut second) = twins(words);
        for _ in 0..3 {
            let index = first.index(length(len));
            let wide = u64::try_from(len).unwrap();
            proptest::prop_assert_eq!(u64::try_from(index).unwrap(), second.below(bound(wide)));
            proptest::prop_assert!(index < len);
        }
        proptest::prop_assert_eq!(words_handed_out(&first), words_handed_out(&second));
        Ok(())
    });
}

#[test]
fn the_largest_length_gives_an_index_below_it() {
    let mut rng = stream_that_begins_with(&[u64::MAX], [4; 8]);
    let index = rng.index(length(usize::MAX));
    assert!(index < usize::MAX);
    let mut rng = stream_that_begins_with(&[u64::MAX], [4; 8]);
    let wide = u64::try_from(usize::MAX).unwrap();
    assert_eq!(u64::try_from(index).unwrap(), rng.below(bound(wide)));
}

#[test]
fn a_length_is_the_same_number_in_64_bits() {
    for len in [1, 2, 3, 1 << 16, usize::MAX - 1, usize::MAX] {
        assert_eq!(as_u64(length(len)).get(), u64::try_from(len).unwrap());
    }
    check(0x57e4_000c, 2_000, &(1..=usize::MAX), |len| {
        proptest::prop_assert_eq!(as_u64(length(len)).get(), u64::try_from(len).unwrap());
        Ok(())
    });
}

#[test]
fn the_successor_of_a_position_is_one_more() {
    for i in [0, 1, 2, 1 << 16, usize::MAX - 1] {
        assert_eq!(successor(i).get(), i + 1);
    }
}

// trace: REP-10
#[test]
fn an_item_is_picked_at_the_index_of_the_length() {
    // Short slices, and slices longer than a byte or two can count.
    let lengths =
        proptest::prelude::prop_oneof![1..=40_usize, 41..=300_usize, 65_000..=66_000_usize];
    let cases = (keys(), lengths);
    check(0x57e4_000d, 2_000, &cases, |(words, len)| {
        let items: Vec<usize> = (0..len).map(|i| i * 3).collect();
        let (mut first, mut second) = twins(words);
        for _ in 0..3 {
            let picked = first.pick(&items);
            let index = second.index(length(len));
            proptest::prop_assert_eq!(picked, Some(&items[index]));
        }
        proptest::prop_assert_eq!(words_handed_out(&first), words_handed_out(&second));
        Ok(())
    });
}

// trace: REP-10
#[test]
fn nothing_is_picked_from_an_empty_slice_and_nothing_is_drawn() {
    let (mut rng, mut untouched) = twins([6; 8]);
    let nothing: [u8; 0] = [];
    assert_eq!(rng.pick(&nothing), None);
    assert_eq!(words_handed_out(&rng), 0);
    assert_eq!(rng.next_u64(), untouched.next_u64());
}

// ---------------------------------------------------------------------------
// `unit` and `chance`

/// The float `k * 2^-53`, for `k` below 2^53, built from its bits: without a
/// conversion and without a multiplication.
fn unit_by_bits(k: u64) -> f64 {
    assert!(k < 1 << 53);
    if k == 0 {
        return 0.0;
    }
    // Bring the highest bit of `k` to position 52. That bit is the leading
    // one of the float, and the 52 bits below it are its fraction.
    let shift = u64::from(k.leading_zeros()) - 11;
    let fraction = (k << shift) & ((1 << 52) - 1);
    // The value is 1.fraction * 2^(-1 - shift), and the exponent is stored plus 1023.
    let exponent = 1022 - shift;
    f64::from_bits((exponent << 52) | fraction)
}

// trace: REP-10
#[test]
fn a_unit_number_is_the_upper_53_bits_of_a_draw_times_2_pow_minus_53() {
    check(0x57e4_000e, CASES, &keys(), |words| {
        let mut rng = key_of(words).stream();
        let mut reference = Reference::new(&words, STREAM);
        for _ in 0..4 {
            let before = words_handed_out(&rng);
            let drawn = rng.unit();
            let expected = unit_by_bits(reference.draw() >> 11);
            proptest::prop_assert_eq!(drawn.to_bits(), expected.to_bits());
            proptest::prop_assert!((0.0..1.0).contains(&drawn));
            proptest::prop_assert_eq!(draws_between(before, &rng), 1);
        }
        Ok(())
    });
}

// trace: REP-10
#[test]
fn a_unit_number_reaches_zero_and_never_one() {
    // (the draw, the bits of the result)
    let table = [
        (0, 0.0_f64.to_bits()),
        // The lower eleven bits of a draw are not used.
        (0x7ff, 0.0_f64.to_bits()),
        (1 << 11, f64::from_bits(0x3ca0_0000_0000_0000).to_bits()),
        (TWO_POW_63, 0.5_f64.to_bits()),
        // The largest result is the float just below 1.
        (u64::MAX, 1.0_f64.to_bits() - 1),
        (u64::MAX - 0x7ff, 1.0_f64.to_bits() - 1),
    ];
    for (draw, bits) in table {
        let mut rng = stream_that_begins_with(&[draw], [2; 8]);
        assert_eq!(rng.unit().to_bits(), bits, "draw {draw:#x}");
    }
}

// trace: REP-10
#[test]
fn a_chance_is_a_unit_number_below_the_probability() {
    let cases = (keys(), 0.0..=1.0_f64);
    check(0x57e4_000f, CASES, &cases, |(words, value)| {
        let probability = Probability::new(value).unwrap();
        let (mut first, mut second) = twins(words);
        for _ in 0..4 {
            proptest::prop_assert_eq!(first.chance(probability), second.unit() < value);
        }
        proptest::prop_assert_eq!(words_handed_out(&first), words_handed_out(&second));
        Ok(())
    });
}

// trace: REP-10
#[test]
fn never_for_zero_and_always_for_one_with_one_draw_in_every_case() {
    // The two draws at the ends of the unit interval, and one in the middle.
    for draw in [0, TWO_POW_63, u64::MAX] {
        let mut rng = stream_that_begins_with(&[draw, draw, draw], [8; 8]);
        let before = words_handed_out(&rng);
        assert!(!rng.chance(Probability::ZERO), "draw {draw:#x}");
        assert_eq!(draws_between(before, &rng), 1);
        assert!(rng.chance(Probability::ONE), "draw {draw:#x}");
        assert_eq!(draws_between(before, &rng), 2);
        rng.chance(Probability::HALF);
        assert_eq!(draws_between(before, &rng), 3);
    }
    check(0x57e4_0010, 2_000, &keys(), |words| {
        let mut rng = key_of(words).stream();
        proptest::prop_assert!(!rng.chance(Probability::ZERO));
        proptest::prop_assert!(rng.chance(Probability::ONE));
        Ok(())
    });
}

#[test]
fn a_chance_of_one_half_is_decided_at_the_middle_of_the_interval() {
    // A unit number of exactly one half is not below one half.
    let mut rng = stream_that_begins_with(&[TWO_POW_63, TWO_POW_63 - (1 << 11)], [8; 8]);
    assert!(!rng.chance(Probability::HALF));
    assert!(rng.chance(Probability::HALF));
}

// trace: REP-10
#[test]
fn a_chance_is_decided_by_strictly_below_at_every_probability() {
    // A probability of `k * 2^-53` and the two unit numbers at it: the one
    // that equals it is not below it, and the one before it is.
    let decided = |k: u64| {
        let probability = Probability::new(unit_by_bits(k)).unwrap();
        let mut rng = stream_that_begins_with(&[draw_for(k), draw_for(k - 1)], [8; 8]);
        (rng.chance(probability), rng.chance(probability))
    };
    for k in [1, 2, 3, HALF - 1, HALF, HALF + 1, (1 << 53) - 1] {
        assert_eq!(decided(k), (false, true), "k = {k}");
    }
    check(0x57e4_0017, CASES, &(1..1_u64 << 53), |k| {
        proptest::prop_assert_eq!(decided(k), (false, true));
        Ok(())
    });
}

/// A probability need not be a value that `unit` can give. Between two of
/// them, the lower one is below it and the upper one is not; and for the
/// smallest probability above 0, the unit number 0 alone is below it. A
/// comparison in whole numbers, or one that is not strict, decides one of
/// these otherwise.
// trace: REP-10
#[test]
fn a_chance_between_two_unit_numbers_is_decided_at_the_lower_one() {
    // 0.3 lies between k and k + 1 times 2^-53.
    let k = 2_702_159_776_422_297;
    assert!(unit_by_bits(k) < 0.3 && 0.3 < unit_by_bits(k + 1));
    let probability = Probability::new(0.3).unwrap();
    let mut rng = stream_that_begins_with(&[draw_for(k), draw_for(k + 1)], [8; 8]);
    assert_eq!(
        (rng.chance(probability), rng.chance(probability)),
        (true, false)
    );

    let smallest = f64::from_bits(1);
    assert!(smallest > 0.0);
    let probability = Probability::new(smallest).unwrap();
    let mut rng = stream_that_begins_with(&[draw_for(0), draw_for(1)], [8; 8]);
    assert_eq!(
        (rng.chance(probability), rng.chance(probability)),
        (true, false)
    );
}

// ---------------------------------------------------------------------------
// Every routine

/// What each routine gives, one after another, with the number of words that
/// the stream has handed out at the end.
fn one_of_each(rng: &mut Rng) -> (Vec<u64>, u128) {
    let items = [10_u64, 20, 30, 40, 50];
    let mut shuffled = [1_u64, 2, 3, 4, 5, 6, 7];
    let mut results = std::vec![
        rng.next_u64(),
        rng.below(bound(1000)),
        u64::try_from(rng.index(length(77))).unwrap(),
        *rng.pick(&items).unwrap(),
        rng.unit().to_bits(),
        u64::from(rng.chance(Probability::HALF)),
        rng.normal().to_bits(),
    ];
    rng.shuffle(&mut shuffled);
    results.extend(shuffled);
    (results, words_handed_out(rng))
}

/// No routine has a source beside its stream: the same key gives the same
/// results and the same place, whatever other streams did before and
/// meanwhile.
// trace: REP-03 REP-04
#[test]
fn every_routine_takes_its_numbers_from_its_stream_and_from_nothing_else() {
    check(0x57e4_0018, 2_000, &(keys(), keys()), |(words, other)| {
        let alone = one_of_each(&mut key_of(words).stream());

        // Another stream runs before, and between any two routines.
        let mut noise = key_of(other).stream();
        one_of_each(&mut noise);
        let mut rng = key_of(words).stream();
        let mut again = Vec::new();
        again.push(rng.next_u64());
        noise.normal();
        again.push(rng.below(bound(1000)));
        noise.next_u64();
        again.push(u64::try_from(rng.index(length(77))).unwrap());
        noise.unit();
        again.push(*rng.pick(&[10_u64, 20, 30, 40, 50]).unwrap());
        noise.shuffle(&mut [1, 2, 3]);
        again.push(rng.unit().to_bits());
        again.push(u64::from(rng.chance(Probability::HALF)));
        noise.below(bound(3));
        again.push(rng.normal().to_bits());
        let mut shuffled = [1_u64, 2, 3, 4, 5, 6, 7];
        rng.shuffle(&mut shuffled);
        again.extend(shuffled);
        proptest::prop_assert_eq!(&(again, words_handed_out(&rng)), &alone);
        Ok(())
    });
}

/// A routine by its name, as a test calls it for what it does to its stream.
type Routine = (&'static str, fn(&mut Rng));

/// No routine keeps anything between two calls but the place in its stream:
/// what the routines give from a place does not depend on which routine
/// brought the stream there. A routine that kept a value for its next call,
/// as the polar method can keep the second of its pair, would show here.
// trace: REP-03
#[test]
fn what_a_routine_gives_depends_on_the_place_in_its_stream_alone() {
    let before: [Routine; 8] = [
        ("unit", |rng| {
            rng.unit();
        }),
        ("chance", |rng| {
            rng.chance(Probability::HALF);
        }),
        ("below", |rng| {
            rng.below(bound(1000));
        }),
        ("below, with a draw that is repeated often", |rng| {
            rng.below(bound(TWO_POW_63 + 1));
        }),
        ("index", |rng| {
            rng.index(length(77));
        }),
        ("pick", |rng| {
            rng.pick(&[10_u64, 20, 30]);
        }),
        ("normal", |rng| {
            rng.normal();
        }),
        ("shuffle", |rng| rng.shuffle(&mut [1_u64, 2, 3, 4, 5])),
    ];
    check(0x57e4_0019, 2_000, &keys(), |words| {
        for (name, routine) in before {
            let mut by_the_routine = key_of(words).stream();
            routine(&mut by_the_routine);
            // The same place, reached by plain draws.
            let mut by_draws = key_of(words).stream();
            for _ in 0..draws_between(0, &by_the_routine) {
                by_draws.next_u64();
            }
            proptest::prop_assert_eq!(
                one_of_each(&mut by_the_routine),
                one_of_each(&mut by_draws),
                "after {}",
                name
            );
        }
        Ok(())
    });
}

/// The stack of the thread of the test below. A thread of gefe is started
/// with a size that is written out, and never with the one of the platform.
const STACK_OF_THE_OTHER_THREAD: usize = 1 << 20;

/// No routine keeps anything for its thread. This thread has drawn from
/// other streams before, and the other thread draws from another number of
/// them: a routine with a store of its thread would give other numbers in
/// the two places.
// trace: REP-04
#[test]
fn a_stream_gives_the_same_numbers_on_another_thread() {
    let words = [0x0f1e_2d3c; 8];
    let mut noise = key_of([7; 8]).stream();
    for _ in 0..3 {
        one_of_each(&mut noise);
    }
    let here = one_of_each(&mut key_of(words).stream());
    let there = std::thread::Builder::new()
        .stack_size(STACK_OF_THE_OTHER_THREAD)
        .spawn(move || {
            let mut noise = key_of([9; 8]).stream();
            one_of_each(&mut noise);
            noise.normal();
            one_of_each(&mut key_of(words).stream())
        })
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(here, there);
}

// ---------------------------------------------------------------------------
// `normal`

/// The polar method, written from its definition on the draws of the
/// reference. Returns the value and the number of draws.
fn normal_by_definition(reference: &mut Reference) -> (f64, u32) {
    let mut draws = 0;
    loop {
        let u = 2.0 * unit_by_bits(reference.draw() >> 11) - 1.0;
        let v = 2.0 * unit_by_bits(reference.draw() >> 11) - 1.0;
        draws += 2;
        let s = u * u + v * v;
        if 0.0 < s && s < 1.0 {
            return (u * sqrt(-2.0 * ln(s) / s), draws);
        }
    }
}

// trace: REP-10
#[test]
fn a_normal_number_is_what_the_polar_method_gives_with_as_many_draws() {
    check(0x57e4_0011, CASES, &keys(), |words| {
        let mut rng = key_of(words).stream();
        let mut reference = Reference::new(&words, STREAM);
        for _ in 0..4 {
            let before = words_handed_out(&rng);
            let drawn = rng.normal();
            let (expected, draws) = normal_by_definition(&mut reference);
            proptest::prop_assert_eq!(drawn.to_bits(), expected.to_bits());
            proptest::prop_assert!(drawn.is_finite());
            proptest::prop_assert_eq!(draws_between(before, &rng), u128::from(draws));
        }
        Ok(())
    });
}

/// The draw whose unit number is `k * 2^-53`.
fn draw_for(k: u64) -> u64 {
    k << 11
}

/// 2^52: the draw `draw_for(HALF)` gives the unit number one half, and so the
/// coordinate 0.
const HALF: u64 = 1 << 52;

// trace: REP-10
#[test]
fn a_pair_outside_the_circle_or_at_its_centre_is_drawn_again() {
    let corner = draw_for((1 << 53) - 1); // a coordinate just below 1
    let centre = draw_for(HALF); // the coordinate 0
    let three_quarters = draw_for(HALF + HALF / 2); // the coordinate 0.5
    // u = 0.5, v = 0: s = 0.25.
    let expected = 0.5 * sqrt(-2.0 * ln(0.25) / 0.25);

    // (the draws, how many of them are taken)
    let table: [(&[u64], u128); 4] = [
        (&[three_quarters, centre], 2),
        // s is almost 2: outside the circle.
        (&[corner, corner, three_quarters, centre], 4),
        // s is 0: the centre, where the logarithm has no value.
        (&[centre, centre, three_quarters, centre], 4),
        // s is exactly 1: on the circle, and not inside it.
        (&[draw_for(0), centre, three_quarters, centre], 4),
    ];
    for (draws, taken) in table {
        let mut rng = stream_that_begins_with(draws, [1; 8]);
        let before = words_handed_out(&rng);
        assert_eq!(rng.normal().to_bits(), expected.to_bits(), "{draws:?}");
        assert_eq!(draws_between(before, &rng), taken, "{draws:?}");
    }
}

// trace: REP-10
#[test]
fn a_pair_just_inside_the_circle_is_taken() {
    // u is the coordinate just below 1, and v is 0: s is 1 - 2^-51, and the
    // pair is taken with two draws.
    let corner = draw_for((1 << 53) - 1);
    let centre = draw_for(HALF);
    let u = 2.0 * unit_by_bits((1 << 53) - 1) - 1.0;
    assert_eq!(u.to_bits(), (1.0 - f64::EPSILON).to_bits());
    let s = u * u;
    assert!(s < 1.0);
    let expected = u * sqrt(-2.0 * ln(s) / s);
    let mut rng = stream_that_begins_with(&[corner, centre], [1; 8]);
    let before = words_handed_out(&rng);
    let drawn = rng.normal();
    assert_eq!(drawn.to_bits(), expected.to_bits());
    assert_eq!(draws_between(before, &rng), 2);
    // The smallest size that a pair with v = 0 gives: about 3 * 10^-8.
    assert!(drawn > 2.9e-8 && drawn < 3.0e-8, "{drawn}");
    // On the other side, the coordinate -1 gives s = 1, which is not taken:
    // the table above holds that.
}

/// The limit itself: the largest sum of squares that a pair can have and
/// still be taken is the largest number below 1. A comparison with a number
/// just below 1 in the place of 1 would refuse this pair.
// trace: REP-10
#[test]
fn a_pair_with_the_largest_sum_of_squares_below_one_is_taken() {
    // u just below 1, and v about 1.8 * 10^-8.
    let corner = draw_for((1 << 53) - 1);
    let small = draw_for(4_503_599_709_561_733);
    let u = 2.0 * unit_by_bits((1 << 53) - 1) - 1.0;
    let v = 2.0 * unit_by_bits(4_503_599_709_561_733) - 1.0;
    let s = u * u + v * v;
    assert_eq!(s.to_bits(), 1.0_f64.to_bits() - 1);
    let mut rng = stream_that_begins_with(&[corner, small], [1; 8]);
    let before = words_handed_out(&rng);
    let drawn = rng.normal();
    assert_eq!(drawn.to_bits(), (u * sqrt(-2.0 * ln(s) / s)).to_bits());
    assert_eq!(draws_between(before, &rng), 2);
}

#[test]
fn the_first_coordinate_gives_the_sign_and_the_second_only_the_size() {
    let quarter = draw_for(HALF / 2); // the coordinate -0.5
    let three_quarters = draw_for(HALF + HALF / 2); // the coordinate 0.5
    let centre = draw_for(HALF);
    let size = 0.5 * sqrt(-2.0 * ln(0.25) / 0.25);

    let mut rng = stream_that_begins_with(&[quarter, centre], [1; 8]);
    assert_eq!(rng.normal().to_bits(), (-size).to_bits());
    // With u = 0 the result is zero, whatever v is.
    let mut rng = stream_that_begins_with(&[centre, three_quarters], [1; 8]);
    assert_eq!(rng.normal().to_bits(), 0.0_f64.to_bits());
    // u = 0.5 and v = -0.5: s = 0.5. The sign of v does not reach the result.
    let expected = 0.5 * sqrt(-2.0 * ln(0.5) / 0.5);
    let mut rng = stream_that_begins_with(&[three_quarters, quarter], [1; 8]);
    assert_eq!(rng.normal().to_bits(), expected.to_bits());
}

#[test]
fn the_largest_normal_number_is_finite_and_below_its_stated_size() {
    // The pair nearest to the centre that is not the centre: u = 2^-52, v = 0.
    let nearest = draw_for(HALF + 1);
    let centre = draw_for(HALF);
    let mut rng = stream_that_begins_with(&[nearest, centre], [1; 8]);
    let largest = rng.normal();
    assert!(largest.is_finite());
    assert!(largest > 12.0 && largest < 12.1, "{largest}");
    // And on the other side.
    let mut rng = stream_that_begins_with(&[draw_for(HALF - 1), centre], [1; 8]);
    let smallest = rng.normal();
    assert_eq!(smallest.to_bits(), (-largest).to_bits());
}

#[test]
#[cfg_attr(miri, ignore)]
fn normal_numbers_have_the_mean_0_and_the_deviation_1() {
    // The tests above hold the routine to its definition. This one holds the
    // definition to its purpose, loosely: the stream is fixed, so the sums
    // are, and the limits are several standard errors wide.
    const COUNT: u32 = 200_000;
    let mut rng = stream_of(2026);
    let (mut sum, mut squares, mut beyond_two) = (0.0, 0.0, 0_u32);
    for _ in 0..COUNT {
        let x = rng.normal();
        sum += x;
        squares += x * x;
        if !(-2.0..=2.0).contains(&x) {
            beyond_two += 1;
        }
    }
    let mean = sum / f64::from(COUNT);
    let variance = squares / f64::from(COUNT) - mean * mean;
    assert!(mean > -0.01 && mean < 0.01, "mean {mean}");
    assert!(variance > 0.98 && variance < 1.02, "variance {variance}");
    // 4.55 % of a normal distribution lie more than two deviations from the mean.
    let share = f64::from(beyond_two) / f64::from(COUNT);
    assert!(
        share > 0.043 && share < 0.048,
        "share beyond two deviations {share}"
    );
}

// ---------------------------------------------------------------------------
// `shuffle`

/// The shuffle, written from its definition on a second stream.
fn shuffle_by_definition(twin: &mut Rng, items: &mut [u32]) {
    let mut i = items.len();
    while i > 1 {
        i -= 1;
        let n = u64::try_from(i).unwrap() + 1;
        let j = usize::try_from(twin.below(bound(n))).unwrap();
        items.swap(i, j);
    }
}

// trace: REP-10
#[test]
fn a_shuffle_swaps_from_the_last_position_down() {
    // Short slices, and slices longer than a byte can count.
    let lengths = proptest::prelude::prop_oneof![0..=8_u32, 9..=64_u32, 65..=600_u32];
    let cases = (keys(), lengths);
    check(0x57e4_0012, 4_000, &cases, |(words, len)| {
        let original: Vec<u32> = (0..len).collect();
        let (mut first, mut second) = twins(words);
        let mut shuffled = original.clone();
        first.shuffle(&mut shuffled);
        let mut expected = original.clone();
        shuffle_by_definition(&mut second, &mut expected);
        proptest::prop_assert_eq!(&shuffled, &expected);
        proptest::prop_assert_eq!(words_handed_out(&first), words_handed_out(&second));
        // A permutation: every item once.
        let mut sorted = shuffled;
        sorted.sort_unstable();
        proptest::prop_assert_eq!(sorted, original);
        Ok(())
    });
}

#[test]
fn a_shuffle_draws_once_for_each_item_but_one() {
    // The bounds 2 to 8 are small: a draw is repeated one time in 2^61 at most.
    let mut rng = stream_of(11);
    let mut items = [0_u8; 8];
    rng.shuffle(&mut items);
    assert_eq!(draws_between(0, &rng), 7);
}

#[test]
fn nothing_is_drawn_for_fewer_than_two_items() {
    let mut rng = stream_of(11);
    let mut none: [u8; 0] = [];
    rng.shuffle(&mut none);
    let mut one = [9_u8];
    rng.shuffle(&mut one);
    assert_eq!(one, [9]);
    assert_eq!(words_handed_out(&rng), 0);
}

#[test]
fn every_order_of_three_items_is_reached() {
    let mut rng = stream_of(3);
    let mut seen = std::collections::BTreeMap::new();
    for _ in 0..600 {
        let mut items = [0_u8, 1, 2];
        rng.shuffle(&mut items);
        *seen.entry(items).or_insert(0_u32) += 1;
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
    // Each of the six about a hundred times. The stream is fixed, so the counts are.
    assert!(seen.values().all(|&count| count > 60), "{seen:?}");
}
