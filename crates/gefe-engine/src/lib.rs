//! The evolutionary engine.
//!
//! One engine evolves every representation. It holds a population in rank
//! order, asks for the evaluation of one batch at a time, and forms the next
//! generation by its scheme. It contains no detail of any genotype.
//!
//! | Item | What it is |
//! |---|---|
//! | [`Engine`] | The standard engine: a [search](gefe_core::Search) that is built from an initializer, a selection and a variation |
//! | [`Config`], [`Scheme`] | Its settings: the size of the population, how the next population is formed, and the rule for ties |
//! | [`Tournament`] | The standard selection |
//! | [`Cross`], [`MutateOnly`] | The standard variations: crossover with mutation, and mutation alone |
//! | [`Limits`] | The limits that a run counts: generations, evaluations, stagnation, and a target |
//! | [`MAX_POPULATION`], [`MAX_OFFSPRING`], [`MAX_TOURNAMENT_SIZE`] | The ceilings of the sizes that this crate checks |
//!
//! The vocabulary of a search is [`gefe_core`]: objectives, fitness, random
//! streams, and the traits of the parts. This crate exports none of it a
//! second time.
//!
//! The example of [`Engine`] builds an engine and drives it under limits.
//!
//! It needs no standard library.

#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

#[cfg(test)]
mod counting;
mod engine;
mod limits;
#[cfg(test)]
mod property_config;
mod scheme;
mod tournament;
mod variation;

/// A length as a 64-bit number. A length has at most 64 bits on every
/// platform that Rust supports, so nothing is lost.
pub(crate) fn wide(length: usize) -> u64 {
    length as u64
}

pub use engine::Engine;
pub use limits::Limits;
pub use scheme::{Config, MAX_OFFSPRING, MAX_POPULATION, Scheme};
pub use tournament::{MAX_TOURNAMENT_SIZE, Tournament};
pub use variation::{Cross, MutateOnly};
