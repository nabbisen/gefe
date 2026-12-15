use super::{CONSTANTS, DOMAIN_DERIVE, DOMAIN_STREAM, WORDS, block, halves, quarter_round};
use crate::property_config::check;
use crate::rng::reference::{Reference, TWO_POW_32, keys, numbers};

/// How many blocks are compared with the reference.
const BLOCKS: u32 = 20_000;

// trace: REP-10 TH-23
#[test]
fn a_block_is_the_sixteen_words_of_the_reference() {
    let strategy = (keys(), numbers(), numbers());
    check(0xb10c_0001, BLOCKS, &strategy, |(key, counter, domain)| {
        let mut reference = Reference::at_block(&key, domain, counter);
        let expected = [(); WORDS].map(|()| reference.word());
        proptest::prop_assert_eq!(block(&key, counter, domain), expected);
        Ok(())
    });
}

// trace: REP-10
#[test]
fn the_quarter_round_gives_the_published_example() {
    // The test vector of the quarter round in the published description of the
    // algorithm (RFC 7539, section 2.1.1).
    let (a, b, c, d) = quarter_round(0x1111_1111, 0x0102_0304, 0x9b8d_6f43, 0x0123_4567);
    assert_eq!(
        [a, b, c, d],
        [0xea2a_92f4, 0xcb1c_f8ce, 0x4581_472e, 0x5881_c4bb]
    );
}

#[test]
fn the_constants_are_the_text_of_the_algorithm() {
    let text = b"expand 32-byte k";
    let (groups, rest) = text.as_chunks::<4>();
    assert!(rest.is_empty());
    let words: std::vec::Vec<u32> = groups.iter().map(|g| u32::from_le_bytes(*g)).collect();
    assert_eq!(words, CONSTANTS);
}

#[test]
fn a_number_is_split_into_its_low_and_its_high_half() {
    assert_eq!(halves(0), (0, 0));
    assert_eq!(halves(1), (1, 0));
    assert_eq!(halves(TWO_POW_32), (0, 1));
    assert_eq!(halves(0x0123_4567_89ab_cdef), (0x89ab_cdef, 0x0123_4567));
    assert_eq!(halves(u64::MAX), (u32::MAX, u32::MAX));
}

// trace: REP-10
#[test]
fn the_counter_carries_into_its_second_word() {
    // A stream cannot be run past its first 2^32 blocks in a test. The block
    // function is asked for the blocks around that place instead.
    let key = [0x0bad_cafe; 8];
    for counter in [TWO_POW_32 - 1, TWO_POW_32, TWO_POW_32 + 1, u64::MAX] {
        let mut reference = Reference::at_block(&key, DOMAIN_STREAM, counter);
        let expected = [(); WORDS].map(|()| reference.word());
        assert_eq!(
            block(&key, counter, DOMAIN_STREAM),
            expected,
            "block {counter}"
        );
    }
    // The high word counts: two counters with the same low word give two blocks.
    assert_ne!(
        block(&key, 5, DOMAIN_STREAM),
        block(&key, TWO_POW_32 + 5, DOMAIN_STREAM)
    );
}

// trace: REP-11
#[test]
fn the_two_domains_give_different_blocks() {
    assert_ne!(DOMAIN_STREAM, DOMAIN_DERIVE);
    check(
        0xb10c_0002,
        2_000,
        &(keys(), numbers()),
        |(key, counter)| {
            proptest::prop_assert_ne!(
                block(&key, counter, DOMAIN_STREAM),
                block(&key, counter, DOMAIN_DERIVE)
            );
            Ok(())
        },
    );
}

#[test]
fn every_word_of_the_input_changes_the_block() {
    let key = [1, 2, 3, 4, 5, 6, 7, 8];
    let base = block(&key, 9, 10);
    for position in 0..8 {
        let mut other = key;
        other[position] ^= 1;
        assert_ne!(block(&other, 9, 10), base, "word {position} of the key");
    }
    assert_ne!(block(&key, 9 ^ 1, 10), base);
    assert_ne!(block(&key, 9 ^ TWO_POW_32, 10), base);
    assert_ne!(block(&key, 9, 10 ^ 1), base);
    assert_ne!(block(&key, 9, 10 ^ TWO_POW_32), base);
}
