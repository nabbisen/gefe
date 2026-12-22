//! Bit strings: their search space, the initializer and the mutation.
//!
//! What each part draws, and in which order, is part of the reproducibility
//! promise: a change to it changes the results of a search.

use alloc::vec::Vec;
use core::num::NonZeroUsize;

use gefe_core::{Init, Mutate, Probability, Rng};

use crate::{SpaceError, checked_length};

#[cfg(test)]
mod tests;

/// The search space of bit strings of one length.
///
/// A space says once what the genotypes of a problem look like. It makes the
/// parts that have to agree on it, and each of them names it.
///
/// # Examples
///
/// ```
/// use gefe_core::{Init, Purpose, RootKey, Seed};
/// use gefe_ga::BitSpace;
///
/// let space = BitSpace::new(64)?;
/// let mut rng = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller).stream();
/// let bits = space.initializer().init(&mut rng);
/// assert!(space.contains(&bits));
/// # Ok::<(), gefe_ga::SpaceError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct BitSpace {
    length: NonZeroUsize,
}

impl BitSpace {
    /// The space of bit strings of `length` bits.
    ///
    /// # Errors
    ///
    /// | Refused | Error | What to do |
    /// |---|---|---|
    /// | A length of zero | [`SpaceError::Zero`], with the field `length` | Give at least one bit |
    /// | A length above [`MAX_GENOTYPE_LENGTH`](crate::MAX_GENOTYPE_LENGTH) | [`SpaceError::AboveCeiling`], with the field `length` and the ceiling | Describe the candidate in fewer bits |
    pub fn new(length: usize) -> Result<BitSpace, SpaceError> {
        Ok(BitSpace {
            length: checked_length(length)?,
        })
    }

    /// The number of bits of a genotype.
    #[must_use]
    pub fn len(&self) -> NonZeroUsize {
        self.length
    }

    /// Whether `genotype` belongs to the space: whether it has its length.
    #[must_use]
    pub fn contains(&self, genotype: &[bool]) -> bool {
        genotype.len() == self.length.get()
    }

    /// The initializer of this space.
    #[must_use]
    pub fn initializer(&self) -> BitInit {
        BitInit {
            space: self.clone(),
        }
    }

    /// The bit flip of this space, which inverts each bit with the chance
    /// `per_position`.
    ///
    /// The chance is for each position of a genotype, and not for the
    /// genotype: with a chance of 0.1 and 64 bits, 6 or 7 bits are inverted
    /// on average.
    #[must_use]
    pub fn flip(&self, per_position: Probability) -> BitFlip {
        BitFlip {
            space: self.clone(),
            per_position,
        }
    }
}

/// Draws a new bit string of a [`BitSpace`], each bit by an even chance.
///
/// It is made by [`BitSpace::initializer`].
///
/// # What is drawn
///
/// For each position in order, one [chance](Rng::chance) of one half: yes is
/// a set bit.
#[derive(Debug, Clone)]
pub struct BitInit {
    space: BitSpace,
}

impl BitInit {
    /// The space that the initializer was made from.
    #[must_use]
    pub fn space(&self) -> &BitSpace {
        &self.space
    }
}

impl Init<Vec<bool>> for BitInit {
    fn init(&self, rng: &mut Rng) -> Vec<bool> {
        (0..self.space.length.get())
            .map(|_| rng.chance(Probability::HALF))
            .collect()
    }
}

/// Bit flip: inverts each bit of a genotype with a chance of its own.
///
/// It is made by [`BitSpace::flip`].
///
/// # What is drawn
///
/// For each position in order, one [chance](Rng::chance) of `per_position`:
/// yes inverts the bit. The draw is made for every position, also with a
/// chance of 0 or of 1.
///
/// # A genotype of another length
///
/// A genotype whose length is not that of the space is left unchanged, and
/// nothing is drawn. An operator has no error that it could return. This
/// happens only where the parts of one search come from two spaces: the
/// builders of the library, which come with a later version, refuse such
/// parts.
///
/// # Examples
///
/// ```
/// use gefe_core::{Mutate, Probability, Purpose, RootKey, Seed};
/// use gefe_ga::BitSpace;
///
/// let flip = BitSpace::new(4)?.flip(Probability::ONE);
/// let mut rng = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller).stream();
/// let mut bits = vec![true, false, false, true];
/// flip.mutate(&mut bits, &mut rng);
/// assert_eq!(bits, [false, true, true, false]);
///
/// let mut other = vec![true; 5];
/// flip.mutate(&mut other, &mut rng);
/// assert_eq!(other, [true; 5]);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct BitFlip {
    space: BitSpace,
    per_position: Probability,
}

impl BitFlip {
    /// The space that the mutation was made from.
    #[must_use]
    pub fn space(&self) -> &BitSpace {
        &self.space
    }
}

impl Mutate<Vec<bool>> for BitFlip {
    fn mutate(&self, genotype: &mut Vec<bool>, rng: &mut Rng) {
        if !self.space.contains(genotype) {
            return;
        }
        for bit in genotype {
            if rng.chance(self.per_position) {
                *bit = !*bit;
            }
        }
    }
}
