//! The vocabulary of a search.
//!
//! This crate holds what every part of gefe speaks in: seeds and random
//! streams, objectives and fitness with their one order, the faults of a
//! candidate, the errors of a setting and of the protocol, the traits that the
//! parts of a search implement, and the protocol between a search and the code
//! that drives it.
//!
//! It knows no engine and no representation. It needs no standard library.
//!
//! # What is here now
//!
//! | Item | What it is |
//! |---|---|
//! | [`Seed`] | The seed of a run: a 64-bit number |
//! | [`RootKey`] | The 256 bits of a seed or of a digest, which give the key of each purpose |
//! | [`Purpose`] | What a key below a root key is for |
//! | [`Key`] | 256 bits that make one stream, and child keys by label |
//! | [`Rng`] | A stream of random numbers, with the routines that draw a value from it |
//! | [`Probability`] | A chance: a finite number from 0 to 1 |
//! | [`ConfigError`] | A setting that is refused, with its name and the reason |
//!
//! # Random numbers
//!
//! Every random choice of gefe has one explicit source: a [`Rng`], which comes
//! from a [`Key`], which comes from the [`RootKey`] of a [`Seed`], for a
//! [`Purpose`]. There is no global generator, none that belongs to a thread,
//! and no seed from a clock.
//!
//! The generator is ChaCha with 8 rounds, used as a keyed generator with a
//! counter. gefe carries its own implementation, and owns every routine that
//! turns the generator's words into a value. So the same seed gives the same
//! numbers on every supported platform, with every version of every library,
//! and with any number of threads. Tests hold the generator word for word to
//! a published implementation.
//!
//! The supported platforms are those that gefe's tests run on. The draws of
//! whole numbers use the arithmetic of whole numbers alone. The draws of
//! [`f64`] use the arithmetic of `f64` and the functions of `gefe-math`, and
//! hold in the floating-point environment that `gefe-math` names.
//!
//! The generator is chosen for streams that can be repeated and that do not
//! depend on each other. gefe does not use it to keep a secret, and a seed is
//! none.

#![no_std]

#[cfg(test)]
extern crate std;

mod error;
mod probability;
#[cfg(test)]
mod property_config;
mod purpose;
mod rng;

pub use error::ConfigError;
pub use probability::Probability;
pub use purpose::Purpose;
pub use rng::{Key, Rng, RootKey, Seed};
