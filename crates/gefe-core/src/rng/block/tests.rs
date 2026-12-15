use super::{
    CONSTANTS, DOMAIN_DERIVE, DOMAIN_DIGEST, DOMAIN_SEED, DOMAIN_STREAM, WORDS, block, halves,
    quarter_round,
};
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
        let mut reference = Reference::at_block(&key, 0, counter);
        let expected = [(); WORDS].map(|()| reference.word());
        assert_eq!(block(&key, counter, 0), expected, "block {counter}");
    }
    // The high word counts: two counters with the same low word give two blocks.
    assert_ne!(block(&key, 5, 0), block(&key, TWO_POW_32 + 5, 0));
}

// trace: REP-10
#[test]
fn the_domains_are_those_of_the_design() {
    // Written as numbers here: a constant that changes fails this test, and
    // with it every result that gefe computes changes.
    assert_eq!(
        [DOMAIN_STREAM, DOMAIN_DERIVE, DOMAIN_SEED, DOMAIN_DIGEST],
        [0, 1, 2, 3]
    );
}

// trace: REP-11
#[test]
fn every_domain_gives_other_blocks() {
    check(
        0xb10c_0002,
        2_000,
        &(keys(), numbers()),
        |(key, counter)| {
            let blocks = [0, 1, 2, 3].map(|domain| block(&key, counter, domain));
            for (first, one) in blocks.iter().enumerate() {
                for other in blocks.iter().skip(first + 1) {
                    proptest::prop_assert_ne!(one, other);
                }
            }
            Ok(())
        },
    );
}

/// The first block of the key stream of ChaCha with 8 rounds, for a key of
/// 256 zero bits and a nonce of zeros, as the published test vectors of the
/// algorithm give it ("Test Vectors for the Stream Cipher ChaCha", an
/// Internet-Draft of 2013, its first test case): 64 bytes, four to a word
/// with the low byte first.
///
/// The other tests compare this function with the reference crate. This one
/// compares it with numbers that neither gefe nor that crate wrote.
// trace: REP-10 TH-23
#[test]
fn the_block_of_a_key_of_zeros_is_the_published_one() {
    const PUBLISHED: [u8; 64] = [
        0x3e, 0x00, 0xef, 0x2f, 0x89, 0x5f, 0x40, 0xd6, 0x7f, 0x5b, 0xb8, 0xe8, 0x1f, 0x09, 0xa5,
        0xa1, 0x2c, 0x84, 0x0e, 0xc3, 0xce, 0x9a, 0x7f, 0x3b, 0x18, 0x1b, 0xe1, 0x88, 0xef, 0x71,
        0x1a, 0x1e, 0x98, 0x4c, 0xe1, 0x72, 0xb9, 0x21, 0x6f, 0x41, 0x9f, 0x44, 0x53, 0x67, 0x45,
        0x6d, 0x56, 0x19, 0x31, 0x4a, 0x42, 0xa3, 0xda, 0x86, 0xb0, 0x01, 0x38, 0x7b, 0xfd, 0xb8,
        0x0e, 0x0c, 0xfe, 0x42,
    ];
    let (groups, _) = PUBLISHED.as_chunks::<4>();
    let expected: std::vec::Vec<u32> = groups
        .iter()
        .map(|group| u32::from_le_bytes(*group))
        .collect();
    assert_eq!(block(&[0; 8], 0, 0).as_slice(), expected.as_slice());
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
