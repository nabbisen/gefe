//! Genotypes of genetic algorithms.
//!
//! Real vectors and bit strings, each with a search space that its
//! initializers and operators never leave.
//!
//! | Item | What it is |
//! |---|---|
//! | [`RealSpace`] | The space of real vectors: a length, and bounds for each position |
//! | [`RealInit`] | Its initializer |
//! | [`RealGaussian`], [`RealReset`] | Its mutations |
//! | [`BitSpace`] | The space of bit strings of one length |
//! | [`BitInit`], [`BitFlip`] | Its initializer and its mutation |
//! | [`OnePointCrossover`], [`TwoPointCrossover`], [`UniformCrossover`] | The crossovers, for any vector |
//! | [`SpaceError`] | Why a space, or a part of one, is refused |
//! | [`MAX_GENOTYPE_LENGTH`] | The largest length of a genotype that a space accepts |
//!
//! The initializers, mutations and crossovers implement the traits of
//! [`gefe_core`]. This crate exports none of that crate's items a second
//! time. It does not know the engine, and needs no standard library.

#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod bits;
#[cfg(test)]
mod counting;
mod crossover;
mod error;
#[cfg(test)]
mod generators;
#[cfg(test)]
mod property_config;
mod real;

use core::num::NonZeroUsize;

pub use bits::{BitFlip, BitInit, BitSpace};
pub use crossover::{OnePointCrossover, TwoPointCrossover, UniformCrossover};
pub use error::SpaceError;
pub use real::{RealGaussian, RealInit, RealReset, RealSpace};

/// The largest length of a genotype that a space accepts.
///
/// A search over real vectors of this length, and every other setting small,
/// was run through its first three generations on Linux, macOS and
/// Windows, and ended within the 30 minutes and 8 GiB of memory that gefe
/// allows such a run. The table of limits in the documentation of gefe
/// records the runs. The value holds alone. A population at its ceiling whose
/// genotypes are also at this one passes every check, and needs more memory
/// than a machine has: what two sizes need together is not bounded.
pub const MAX_GENOTYPE_LENGTH: usize = 1_048_576;

/// The length of a space, where it is one that a space accepts.
pub(crate) fn checked_length(length: usize) -> Result<NonZeroUsize, SpaceError> {
    let Some(checked) = NonZeroUsize::new(length) else {
        return Err(SpaceError::Zero { field: "length" });
    };
    if length > MAX_GENOTYPE_LENGTH {
        return Err(SpaceError::AboveCeiling {
            field: "length",
            // A length has at most 64 bits on every platform that Rust
            // supports, so the conversion loses nothing.
            ceiling: MAX_GENOTYPE_LENGTH as u64,
        });
    }
    Ok(checked)
}
