//! Math functions computed in software.
//!
//! gefe promises the same result on every supported platform. The math
//! functions of a platform do not keep that promise: two builds on one machine
//! can differ in the last bit. This crate therefore carries its functions as
//! code, and each returns the same bits everywhere.
//!
//! The crate depends on nothing, and needs neither the standard library nor
//! an allocator.

#![no_std]
