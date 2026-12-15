//! The block function of the generator: ChaCha with 8 rounds.
//!
//! The function takes sixteen 32-bit words and returns sixteen. Its input is,
//! in this order:
//!
//! | Words | Holds |
//! |---|---|
//! | 0 to 3 | The four constants of the algorithm |
//! | 4 to 11 | The key |
//! | 12 and 13 | The block counter, the low word first |
//! | 14 and 15 | The domain, the low word first |
//!
//! Eight rounds are four double rounds: one round on the four columns of the
//! words laid out as a square, and one on its four diagonals. The output is
//! the words after the rounds, each added to its input word.
//!
//! Every operation is an addition that wraps, a rotation or an exclusive or,
//! on 32-bit words. Nothing here depends on the order of bytes of a platform,
//! or on the width of its pointers.
//!
//! This layout is part of the reproducibility promise: a change to any line of
//! this file changes every result that gefe computes.

#[cfg(test)]
mod tests;

/// The number of words of a block.
pub(super) const WORDS: usize = 16;

/// The four constants of the algorithm: the text `expand 32-byte k` in ASCII,
/// four bytes to a word, the low byte first.
const CONSTANTS: [u32; 4] = [0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574];

/// The number of double rounds: eight rounds.
const DOUBLE_ROUNDS: u32 = 4;

/// The domain of the words of a stream.
pub(super) const DOMAIN_STREAM: u64 = 0;

/// The domain of the words of a child key, and of the key of a purpose.
///
/// It differs from the one of a stream, so that no child key repeats a piece
/// of a stream.
pub(super) const DOMAIN_DERIVE: u64 = 1;

/// The domain of the words of the root key of a seed.
///
/// A root key has a domain of its own, so that no child of a key is a root
/// key by construction.
pub(super) const DOMAIN_SEED: u64 = 2;

/// The domain of the words of the root key of a digest.
///
/// It differs from the one of a seed, so that no seed and no digest give the
/// same key by construction.
pub(super) const DOMAIN_DIGEST: u64 = 3;

/// The block of `key` with the number `counter`, in `domain`.
pub(super) fn block(key: &[u32; 8], counter: u64, domain: u64) -> [u32; WORDS] {
    let [c0, c1, c2, c3] = CONSTANTS;
    let [k0, k1, k2, k3, k4, k5, k6, k7] = *key;
    let (n0, n1) = halves(counter);
    let (d0, d1) = halves(domain);
    let input = [
        c0, c1, c2, c3, k0, k1, k2, k3, k4, k5, k6, k7, n0, n1, d0, d1,
    ];

    let [
        mut x0,
        mut x1,
        mut x2,
        mut x3,
        mut x4,
        mut x5,
        mut x6,
        mut x7,
        mut x8,
        mut x9,
        mut x10,
        mut x11,
        mut x12,
        mut x13,
        mut x14,
        mut x15,
    ] = input;
    for _ in 0..DOUBLE_ROUNDS {
        // The four columns.
        (x0, x4, x8, x12) = quarter_round(x0, x4, x8, x12);
        (x1, x5, x9, x13) = quarter_round(x1, x5, x9, x13);
        (x2, x6, x10, x14) = quarter_round(x2, x6, x10, x14);
        (x3, x7, x11, x15) = quarter_round(x3, x7, x11, x15);
        // The four diagonals.
        (x0, x5, x10, x15) = quarter_round(x0, x5, x10, x15);
        (x1, x6, x11, x12) = quarter_round(x1, x6, x11, x12);
        (x2, x7, x8, x13) = quarter_round(x2, x7, x8, x13);
        (x3, x4, x9, x14) = quarter_round(x3, x4, x9, x14);
    }
    let mixed = [
        x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, x11, x12, x13, x14, x15,
    ];

    let mut output = [0; WORDS];
    for ((word, mixed), input) in output.iter_mut().zip(mixed).zip(input) {
        *word = mixed.wrapping_add(input);
    }
    output
}

/// The quarter round of the algorithm, on four words.
fn quarter_round(mut a: u32, mut b: u32, mut c: u32, mut d: u32) -> (u32, u32, u32, u32) {
    a = a.wrapping_add(b);
    d = (d ^ a).rotate_left(16);
    c = c.wrapping_add(d);
    b = (b ^ c).rotate_left(12);
    a = a.wrapping_add(b);
    d = (d ^ a).rotate_left(8);
    c = c.wrapping_add(d);
    b = (b ^ c).rotate_left(7);
    (a, b, c, d)
}

/// The low and the high half of a 64-bit number, in this order.
pub(super) fn halves(value: u64) -> (u32, u32) {
    let [b0, b1, b2, b3, b4, b5, b6, b7] = value.to_le_bytes();
    (
        u32::from_le_bytes([b0, b1, b2, b3]),
        u32::from_le_bytes([b4, b5, b6, b7]),
    )
}
