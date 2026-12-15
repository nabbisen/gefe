//! What the tests of the generator share: the reference, and the generators
//! of the values that the tests draw.
//!
//! The reference is the generator with 8 rounds of the `chacha20` crate, at
//! the exact version that the manifest names. It has the layout of gefe's
//! block function: a 256-bit key, a 64-bit block counter, and a 64-bit number
//! of the stream in the place of the domain.

use chacha20::ChaCha8Rng;
use chacha20::rand_core::{Rng as _, SeedableRng as _};
use proptest::prelude::{Just, Strategy, prop_oneof};

use super::Rng;
use super::block::WORDS;

#[cfg(test)]
mod tests;

/// The four domains, as the design numbers them: of a stream, of a child key,
/// of the root key of a seed, and of the root key of a digest.
///
/// They are written here a second time, and the tests take them from here. A
/// test that took them from the code that it tests would pass with any value.
pub(crate) const STREAM: u64 = 0;
pub(crate) const DERIVE: u64 = 1;
pub(crate) const SEED: u64 = 2;
pub(crate) const DIGEST: u64 = 3;

/// 2^32: the first number that does not fit into one word.
pub(crate) const TWO_POW_32: u64 = 1 << 32;

/// 2^63: above it, a bound repeats a draw almost one time in two.
pub(crate) const TWO_POW_63: u64 = 1 << 63;

/// The reference, at a place in the stream of a key and a domain.
pub(crate) struct Reference(ChaCha8Rng);

impl Reference {
    /// The reference at the start of the block with the number `block`.
    pub(crate) fn at_block(key: &[u32; 8], domain: u64, block: u64) -> Reference {
        let mut bytes = [0; 32];
        let (groups, _) = bytes.as_chunks_mut::<4>();
        for (group, word) in groups.iter_mut().zip(key) {
            *group = word.to_le_bytes();
        }
        let mut rng = ChaCha8Rng::from_seed(bytes);
        rng.set_stream(domain);
        rng.set_word_pos(u128::from(block) * 16);
        Reference(rng)
    }

    /// The reference at the start of the stream.
    pub(crate) fn new(key: &[u32; 8], domain: u64) -> Reference {
        Reference::at_block(key, domain, 0)
    }

    /// The next word.
    pub(crate) fn word(&mut self) -> u32 {
        self.0.next_u32()
    }

    /// The next eight words: as many as a key has.
    pub(crate) fn key(&mut self) -> [u32; 8] {
        [(); 8].map(|()| self.word())
    }

    /// The next 64-bit value, by the rule of gefe: two words, the first as
    /// the low half. The reference's own routine for 64 bits is not used.
    pub(crate) fn draw(&mut self) -> u64 {
        let low = u64::from(self.word());
        let high = u64::from(self.word());
        low | (high << 32)
    }
}

/// How many words a stream has handed out, counted from the start of the
/// block with the number 0.
///
/// A test compares two of these numbers, and learns how many draws a routine
/// took.
pub(crate) fn words_handed_out(rng: &Rng) -> u128 {
    // `counter` is the number of the block that comes next, so the block in
    // use is the one before it.
    let blocks = u128::from(rng.counter);
    let unused = u128::try_from(WORDS - rng.next).unwrap();
    blocks * 16 - unused
}

/// A stream whose first draws are the given ones, and that goes on with the
/// stream of the given key afterwards.
///
/// At most eight draws: one block.
pub(crate) fn stream_that_begins_with(draws: &[u64], key: [u32; 8]) -> Rng {
    assert!(draws.len() <= WORDS / 2, "more draws than one block holds");
    let mut block = [0; WORDS];
    let first = WORDS - 2 * draws.len();
    let (pairs, _) = block[first..].as_chunks_mut::<2>();
    for (pair, draw) in pairs.iter_mut().zip(draws) {
        *pair = [
            u32::try_from(draw & 0xffff_ffff).unwrap(),
            u32::try_from(draw >> 32).unwrap(),
        ];
    }
    Rng {
        key,
        // The given block stands for the one with the number 0.
        counter: 1,
        block,
        next: first,
    }
}

/// The words of a key: every bit pattern.
pub(crate) fn keys() -> impl Strategy<Value = [u32; 8]> {
    proptest::array::uniform8(proptest::num::u32::ANY)
}

/// A seed, a label or the number of a block: a 64-bit number, with the
/// values at which a half of it changes.
pub(crate) fn numbers() -> impl Strategy<Value = u64> {
    prop_oneof![
        1 => Just(0),
        2 => 1..=16_u64,
        2 => TWO_POW_32 - 2..=TWO_POW_32 + 2,
        2 => TWO_POW_32 + 3..TWO_POW_63,
        // With the highest bit: a seed or a label is no number with a sign.
        2 => TWO_POW_63..=u64::MAX - 1,
        1 => Just(u64::MAX),
        6 => proptest::num::u64::ANY,
    ]
}

/// A bound of a draw: never zero.
///
/// It holds the bounds at which the routine changes its way: 1, a power of
/// two, a bound above 32 bits, a bound just above 2^63, where almost every
/// second draw is repeated, and the largest.
pub(crate) fn bounds() -> impl Strategy<Value = u64> {
    prop_oneof![
        1 => Just(1),
        3 => 2..=64_u64,
        2 => (1..64_u32).prop_map(|exponent| 1 << exponent),
        3 => 1..TWO_POW_32,
        4 => TWO_POW_32 + 1..TWO_POW_63,
        6 => TWO_POW_63 + 1..=TWO_POW_63 + (TWO_POW_63 >> 1),
        2 => TWO_POW_63 + (TWO_POW_63 >> 1) + 1..=u64::MAX - 1,
        1 => Just(u64::MAX),
    ]
}
