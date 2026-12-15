//! The evolutionary engine.
//!
//! One engine evolves every representation. It holds a population in rank
//! order, asks for the evaluation of one batch at a time, and forms the next
//! generation by its scheme. It contains no detail of any genotype.
//!
//! It needs no standard library.

#![no_std]
