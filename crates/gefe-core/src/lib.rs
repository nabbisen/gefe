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
//! | [`Objective`], [`Objectives`], [`Direction`] | What a search optimizes, and in which direction |
//! | [`Fitness`], [`Evaluation`] | One finite number for each objective, or the fault of a candidate |
//! | [`Fault`], [`FaultCounts`] | Why a candidate has no fitness, and how many had each kind |
//! | [`rank_order`], [`better`], [`Ties`] | The one order by which everything ranks |
//! | [`Id`], [`Individual`] | An evaluated candidate, and its identifier |
//! | [`Ranking`], [`RankingView`], [`Rank`] | A population in rank order, and what a selection sees of it |
//! | [`Init`], [`Crossover`], [`Mutate`], [`Vary`], [`Mapping`], [`Evaluate`], [`Select`], [`Collect`] | The traits of the parts of a search |
//! | [`minimize`], [`maximize`], [`OneObjective`], [`Mapped`] | Evaluators made from a function, and from a mapping |
//! | [`ProtocolError`] | A call that breaks the protocol of a search |
//! | [`Search`], [`step`] | A search that is asked and told, and one generation of it |
//! | [`BatchCounts`] | The check of a batch of evaluations, and its counts |
//! | [`GenerationReport`], [`PopulationSummary`], [`ChampionSummary`] | What one generation did, and where the search stands after it |
//! | [`StopReason`], [`Status`] | Why and how a run ended |
//! | [`MAX_OBJECTIVES`] | The largest number of objectives |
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

extern crate alloc;
#[cfg(test)]
extern crate std;

mod error;
mod fault;
mod fitness;
#[cfg(test)]
mod generators;
mod individual;
mod objective;
mod parts;
mod probability;
#[cfg(test)]
mod property_config;
mod purpose;
mod ranking;
mod report;
mod rng;
mod search;
mod stop;

pub use error::{ConfigError, ProtocolError};
pub use fault::{Fault, FaultCounts};
pub use fitness::{Evaluation, Fitness, Ties, better, rank_order};
pub use individual::{Id, Individual};
pub use objective::{Direction, MAX_OBJECTIVES, Objective, Objectives};
pub use parts::{
    Collect, Crossover, Evaluate, Init, Mapped, Mapping, Mutate, OneObjective, Select, Vary,
};
pub use parts::{maximize, minimize};
pub use probability::Probability;
pub use purpose::Purpose;
pub use ranking::{Rank, Ranking, RankingView};
pub use report::{BatchCounts, ChampionSummary, GenerationReport, PopulationSummary};
pub use rng::{Key, Rng, RootKey, Seed};
pub use search::{Search, step};
pub use stop::{Status, StopReason};
