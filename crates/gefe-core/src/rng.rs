//! Seeds, keys and streams of random numbers, and the routines that turn the
//! words of a stream into values.
//!
//! Everything in this module is part of the reproducibility promise. The
//! generator, the derivation of a key and each routine are defined by the
//! tables of the design, and built as those tables have them: a change to any
//! of them changes every result that gefe computes.

use core::num::{NonZeroU64, NonZeroUsize};

use gefe_math::{ln, sqrt};

use crate::{Probability, Purpose};

mod block;

#[cfg(test)]
mod reference;
#[cfg(test)]
mod tests;

use block::{DOMAIN_DERIVE, DOMAIN_DIGEST, DOMAIN_SEED, DOMAIN_STREAM, WORDS, block, halves};

// An index is computed in 64 bits on every platform. That is the same number
// everywhere only where an index fits into 64 bits.
const _: () = assert!(usize::BITS <= u64::BITS);

/// The number of the block from which a root key is taken.
const ROOT_BLOCK: u64 = 0;

/// 2^-53, the distance between two neighbours of [`Rng::unit`].
const TWO_POW_MINUS_53: f64 = f64::from_bits(0x3ca0_0000_0000_0000);

/// The seed of a run: a 64-bit number, written `Seed(42)`.
///
/// Every seed is as good as any other, so a seed has nothing to check. A seed
/// is no secret: it is written into every result, so that the run can be
/// repeated.
///
/// # Examples
///
/// ```
/// use gefe_core::{Purpose, RootKey, Seed};
///
/// let mut first = RootKey::from_seed(Seed(42)).for_purpose(Purpose::Caller).stream();
/// let mut again = RootKey::from_seed(Seed(42)).for_purpose(Purpose::Caller).stream();
/// assert_eq!(first.next_u64(), again.next_u64());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Seed(pub u64);

/// The root key of a run, or of the identity of a candidate: 256 bits from
/// which the key of each purpose is made.
///
/// **A root key has no stream, and no child by a number.** It gives one
/// thing: the key of a [`Purpose`], by [`RootKey::for_purpose`]. So every
/// stream of random numbers has a purpose, and the purpose stands by its
/// name in the code that makes the stream. Code of a caller that needs
/// random numbers of its own takes [`Purpose::Caller`].
///
/// **A seed and a digest give different root keys**, also where the bytes of
/// the digest are those of the seed: each kind is made in a domain of its
/// own. And no [`Key`] that is derived anywhere is a root key by
/// construction: a derived key comes from another domain.
///
/// Like a [`Key`], a root key can be neither copied nor cloned.
///
/// # Examples
///
/// ```
/// use gefe_core::{Purpose, RootKey, Seed};
///
/// let root = RootKey::from_seed(Seed(42));
/// let mut mine = root.for_purpose(Purpose::Caller).stream();
/// let _ = mine.next_u64();
/// ```
#[derive(Debug)]
pub struct RootKey {
    words: [u32; 8],
}

impl RootKey {
    /// The root key of a seed.
    ///
    /// With the key whose first two words are the low and the high half of
    /// the seed, and whose other words are zero: the first eight words of the
    /// block with the number 0, in the domain of the root key of a seed.
    #[must_use]
    pub fn from_seed(seed: Seed) -> RootKey {
        let (low, high) = halves(seed.0);
        let plain = [low, high, 0, 0, 0, 0, 0, 0];
        RootKey {
            words: first_eight(block(&plain, ROOT_BLOCK, DOMAIN_SEED)),
        }
    }

    /// The root key of a digest: of the identity of a candidate.
    ///
    /// With the key whose eight words are the 32 bytes of the digest in their
    /// order, four bytes to a word with the low byte first: the first eight
    /// words of the block with the number 0, in the domain of the root key of
    /// a digest.
    ///
    /// A digest is the output of a hash. Two digests that differ in one bit
    /// give root keys that have nothing to do with each other, and so do a
    /// digest and a seed.
    #[must_use]
    pub fn from_digest(digest: &[u8; 32]) -> RootKey {
        let mut plain = [0; 8];
        // 32 bytes are eight groups of four, and nothing is left over.
        let (groups, _) = digest.as_chunks::<4>();
        for (word, group) in plain.iter_mut().zip(groups) {
            *word = u32::from_le_bytes(*group);
        }
        RootKey {
            words: first_eight(block(&plain, ROOT_BLOCK, DOMAIN_DIGEST)),
        }
    }

    /// The key of a purpose.
    ///
    /// It is the first eight words of the block of this key whose number is
    /// the label of the purpose, in the domain of derivation. The same
    /// purpose gives the same key, however often it is asked for.
    #[must_use]
    pub fn for_purpose(&self, purpose: Purpose) -> Key {
        Key {
            words: first_eight(block(&self.words, purpose.label(), DOMAIN_DERIVE)),
        }
    }
}

/// A key: 256 bits from which one stream of random numbers is made, and any
/// number of child keys.
///
/// The first key comes from a [`RootKey`], for a [`Purpose`].
///
/// **A key makes one stream.** [`Key::stream`] takes its key, and a key can be
/// neither copied nor cloned, so that one stream is not used in two places by
/// accident.
///
/// **A key has children.** [`Key::derive`] gives the child key for a label.
/// Children of different labels are outputs of the generator for different
/// inputs: gefe treats them as independent of each other and of the stream
/// of their parent, and that rests on the generator.
///
/// **The same derivation gives the same numbers.** That is how a run is
/// repeated: from the same seed, the same purpose and labels give the same
/// keys, and each key gives the same stream, on every supported platform and
/// with any number of threads.
///
/// It also holds within one run, and there it is to be kept in mind. A key
/// that is kept gives each of its children again, as often as it is asked:
/// code that derives in a loop, or in a function that is called more than
/// once, gets the same stream each time, unless the label differs. Derive by
/// something that differs, such as the number of the pass.
///
/// # Examples
///
/// A stream for each of two slots of a generation, which do not depend on
/// each other:
///
/// ```
/// use gefe_core::{Purpose, RootKey, Seed};
///
/// let root = RootKey::from_seed(Seed(42));
/// let generation = root.for_purpose(Purpose::Caller).derive(7);
/// let mut first = generation.derive(0).stream();
/// let mut second = generation.derive(1).stream();
/// assert_ne!(first.next_u64(), second.next_u64());
/// ```
///
/// In a loop, the label is the number of the pass. With one label for every
/// pass, each pass would draw the same numbers:
///
/// ```
/// use gefe_core::{Purpose, RootKey, Seed};
///
/// let mine = RootKey::from_seed(Seed(42)).for_purpose(Purpose::Caller);
/// let mut drawn = Vec::new();
/// for pass in 0..3 {
///     let mut rng = mine.derive(pass).stream();
///     drawn.push(rng.next_u64());
/// }
/// assert!(drawn[0] != drawn[1] && drawn[1] != drawn[2] && drawn[0] != drawn[2]);
///
/// let same = |_pass: u64| mine.derive(0).stream().next_u64();
/// assert_eq!(same(0), same(1));
/// ```
#[derive(Debug)]
pub struct Key {
    words: [u32; 8],
}

impl Key {
    /// The child key for a label.
    ///
    /// It is the first eight words of the block of this key whose number is
    /// the label, in the domain of derivation. The same label gives the same
    /// child, however often it is asked for and whatever else was derived.
    #[must_use]
    pub fn derive(&self, label: u64) -> Key {
        Key {
            words: first_eight(block(&self.words, label, DOMAIN_DERIVE)),
        }
    }

    /// The stream of this key. It takes the key.
    ///
    /// The stream is the words of the blocks of the key with the numbers 0, 1,
    /// 2 and so on, in the domain of a stream, in their order.
    ///
    /// # The key is gone
    ///
    /// A key that made its stream cannot be used again. This does not compile:
    ///
    /// ```compile_fail
    /// use gefe_core::{Purpose, RootKey, Seed};
    ///
    /// let key = RootKey::from_seed(Seed(42)).for_purpose(Purpose::Caller);
    /// let first = key.stream();
    /// let again = key.stream();
    /// ```
    ///
    /// A child for the first stream leaves the key for the second:
    ///
    /// ```
    /// use gefe_core::{Purpose, RootKey, Seed};
    ///
    /// let key = RootKey::from_seed(Seed(42)).for_purpose(Purpose::Caller);
    /// let first = key.derive(0).stream();
    /// let again = key.stream();
    /// ```
    #[must_use]
    pub fn stream(self) -> Rng {
        Rng {
            key: self.words,
            counter: 0,
            block: [0; WORDS],
            next: WORDS,
        }
    }
}

/// A stream of random numbers: the one source of every random choice.
///
/// A stream comes from a key, by [`Key::stream`]. It can be neither copied
/// nor cloned, so that the same numbers are not drawn twice by accident.
///
/// Each routine below is defined in one sentence, and takes the number of
/// draws that its documentation states. A *draw* is one 64-bit value: two
/// words of the stream. No routine panics, and none allocates.
///
/// The stream of a key ends after 2^64 blocks of sixteen words, and would
/// then begin again. No run comes near that number.
///
/// # Examples
///
/// ```
/// use core::num::NonZeroU64;
/// use gefe_core::{Probability, Purpose, RootKey, Seed};
///
/// let mut rng = RootKey::from_seed(Seed(42)).for_purpose(Purpose::Caller).stream();
/// let six = NonZeroU64::new(6).ok_or("six is not zero")?;
/// let die = rng.below(six) + 1;
/// assert!((1..=6).contains(&die));
///
/// let heads = rng.chance(Probability::HALF);
/// let step = rng.normal();
/// assert!(step.is_finite());
/// # let _ = heads;
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Debug)]
pub struct Rng {
    key: [u32; 8],
    /// The number of the block that is computed next.
    counter: u64,
    /// The block that is handed out word by word.
    block: [u32; WORDS],
    /// The position in `block` of the word that is handed out next. With the
    /// number of words of a block, the block is used up.
    next: usize,
}

impl Rng {
    /// The next word of the stream.
    fn next_word(&mut self) -> u32 {
        if let Some(&word) = self.block.get(self.next) {
            self.next += 1;
            return word;
        }
        self.block = block(&self.key, self.counter, DOMAIN_STREAM);
        self.counter = self.counter.wrapping_add(1);
        let [first, ..] = self.block;
        self.next = 1;
        first
    }

    /// A 64-bit value: two words of the stream, the first as the low half.
    ///
    /// One draw.
    pub fn next_u64(&mut self) -> u64 {
        let low = self.next_word();
        let high = self.next_word();
        u64::from(low) | (u64::from(high) << 32)
    }

    /// A whole number from 0 to below `bound`, each with the same chance.
    ///
    /// With `x` a 64-bit draw, take the 128-bit product `x * bound`. If its
    /// low half is below `bound`, compute `t = (2^64 - bound) mod bound`, and
    /// draw again while the low half is below `t`. The result is the high
    /// half.
    ///
    /// One draw in most cases. A draw is repeated with a chance below one in
    /// two, and for a bound below 2^32 with a chance below one in 2^32. No
    /// value is more likely than another: the draws that would make some
    /// values more likely are the ones that are drawn again.
    ///
    /// A bound of zero cannot be written: its type excludes it.
    pub fn below(&mut self, bound: NonZeroU64) -> u64 {
        let n = bound.get();
        let mut product = u128::from(self.next_u64()) * u128::from(n);
        if low_half(product) < n {
            let threshold = n.wrapping_neg() % bound;
            while low_half(product) < threshold {
                product = u128::from(self.next_u64()) * u128::from(n);
            }
        }
        high_half(product)
    }

    /// An index into a collection of `len` elements, each with the same
    /// chance.
    ///
    /// It is [`below`](Rng::below) of `len`, computed in 64 bits on every
    /// platform: a platform with 32-bit indices draws the same index as one
    /// with 64-bit indices. The draws are those of `below`.
    pub fn index(&mut self, len: NonZeroUsize) -> usize {
        let drawn = self.below(as_u64(len));
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the value is below a bound that came from a `usize`"
        )]
        let index = drawn as usize;
        index
    }

    /// One of the items, each with the same chance: the item at
    /// [`index`](Rng::index) of the length.
    ///
    /// Nothing for an empty slice, and then nothing is drawn.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        let len = NonZeroUsize::new(items.len())?;
        items.get(self.index(len))
    }

    /// A number in the half-open interval from 0 to 1: 0 can be returned, and
    /// 1 cannot.
    ///
    /// It is the upper 53 bits of a 64-bit draw, times 2^-53. Every result is
    /// a multiple of 2^-53, and each of the 2^53 results has the same chance.
    ///
    /// One draw.
    pub fn unit(&mut self) -> f64 {
        let upper = self.next_u64() >> 11;
        #[expect(
            clippy::cast_precision_loss,
            reason = "the value has 53 bits, which a float holds exactly"
        )]
        let exact = upper as f64;
        exact * TWO_POW_MINUS_53
    }

    /// Yes with the given chance: [`unit`](Rng::unit) is below the
    /// probability.
    ///
    /// Never for [`Probability::ZERO`], always for [`Probability::ONE`]. One
    /// draw in every case, also for those two: what is drawn after this call
    /// does not depend on the chance that was asked for.
    pub fn chance(&mut self, probability: Probability) -> bool {
        self.unit() < probability.get()
    }

    /// A number from the standard normal distribution: with mean 0 and
    /// standard deviation 1.
    ///
    /// The polar method: draw `u` and `v`, each as `2 * unit() - 1`, until
    /// `s = u * u + v * v` lies strictly between 0 and 1. The result is
    /// `u * sqrt(-2 * ln(s) / s)`, with the functions of `gefe-math`. One
    /// value for each call: the second value that the method could give is
    /// not kept, so that a stream has no hidden state.
    ///
    /// Two draws for each attempt. About four attempts in five succeed.
    ///
    /// The result is finite, and its magnitude is below 12.1: `u` and `v` are
    /// multiples of 2^-52, so `s` is never below 2^-104.
    pub fn normal(&mut self) -> f64 {
        loop {
            let u = 2.0 * self.unit() - 1.0;
            let v = 2.0 * self.unit() - 1.0;
            let s = u * u + v * v;
            if s > 0.0 && s < 1.0 {
                return u * sqrt(-2.0 * ln(s) / s);
            }
        }
    }

    /// Brings the items into a random order, each order with the same chance.
    ///
    /// For `i` from the last position down to 1: swap position `i` with
    /// position [`index`](Rng::index) of `i + 1`.
    ///
    /// One call of `index` for each item but one. Nothing is drawn for a
    /// slice with fewer than two items.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.index(successor(i));
            items.swap(i, j);
        }
    }
}

/// The first eight words of a block: a key.
fn first_eight(block: [u32; WORDS]) -> [u32; 8] {
    let [w0, w1, w2, w3, w4, w5, w6, w7, ..] = block;
    [w0, w1, w2, w3, w4, w5, w6, w7]
}

/// The low half of a 128-bit number.
fn low_half(product: u128) -> u64 {
    let (low, _) = two_halves(product);
    low
}

/// The high half of a 128-bit number.
fn high_half(product: u128) -> u64 {
    let (_, high) = two_halves(product);
    high
}

/// The low and the high half of a 128-bit number, in this order.
fn two_halves(product: u128) -> (u64, u64) {
    let [
        b0,
        b1,
        b2,
        b3,
        b4,
        b5,
        b6,
        b7,
        b8,
        b9,
        b10,
        b11,
        b12,
        b13,
        b14,
        b15,
    ] = product.to_le_bytes();
    (
        u64::from_le_bytes([b0, b1, b2, b3, b4, b5, b6, b7]),
        u64::from_le_bytes([b8, b9, b10, b11, b12, b13, b14, b15]),
    )
}

/// A length as a 64-bit number.
///
/// The standard library converts a `usize` that is not zero into a `u64` that
/// is not zero only by a function that can fail, because it does not rule out
/// a platform with wider indices. gefe does: the assertion at the top of this
/// file refuses to compile for one. So the conversion below loses nothing,
/// and one plus what is below the length is the length.
fn as_u64(len: NonZeroUsize) -> NonZeroU64 {
    let below = (len.get() as u64).saturating_sub(1);
    NonZeroU64::MIN.saturating_add(below)
}

/// `i + 1`, which is never zero.
///
/// The caller passes a position of a slice, which is below the length of the
/// slice, so nothing saturates.
fn successor(i: usize) -> NonZeroUsize {
    NonZeroUsize::MIN.saturating_add(i)
}
