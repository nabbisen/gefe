//! The vocabulary of a search.
//!
//! This crate holds what every part of gefe speaks in: seeds and random
//! streams, objectives and fitness with their one order, the faults of a
//! candidate, the errors of a setting and of the protocol, the traits that the
//! parts of a search implement, and the protocol between a search and the code
//! that drives it.
//!
//! It knows no engine and no representation. It needs no standard library.

#![no_std]
