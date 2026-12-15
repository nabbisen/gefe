//! Math functions computed in software.
//!
//! gefe promises the same result on every supported platform. The math
//! functions of a platform do not keep that promise: the last bit of a
//! logarithm is each library's own, and a crate without the standard library
//! has no square root at all. This crate therefore carries its functions as
//! code, and each returns the same bits on every supported platform, in the
//! default floating-point environment.
//!
//! | Item | What it gives |
//! |---|---|
//! | [`sqrt`] | The square root |
//! | [`ln`] | The natural logarithm |
//! | [`float_environment_is_default`] | Whether the floating-point environment of the calling thread is the one that these promises are made for |
//!
//! # What is promised
//!
//! A result that is a number is the same bits on every supported platform: a
//! finite number, a zero of either sign, an infinity. A result that is a NaN
//! is a NaN on each of them. Its sign and its payload are not promised:
//! compare it with [`f64::is_nan`], never by its bits.
//!
//! The supported platforms are those that gefe's tests run on. The functions
//! use nothing but the arithmetic of `f64`, so they give the same bits
//! wherever that arithmetic is the one of IEEE 754 in double precision; where
//! gefe does not test, it does not promise.
//!
//! The promise holds in the default floating-point environment: rounding to
//! nearest, with subnormal numbers. Rust itself assumes that environment.
//! [`float_environment_is_default`] is the check for it.
//!
//! # Where the code comes from
//!
//! [`sqrt`] and [`ln`] are carried from the `libm` crate, and the tests of
//! this crate compare them with it bit for bit. The file `CARRIED.md` of the
//! crate is the record.
//!
//! The crate depends on nothing, and needs neither the standard library nor
//! an allocator.

#![no_std]

#[cfg(test)]
extern crate std;

mod float_environment;
mod ln;
mod sqrt;

#[cfg(test)]
mod property_config;
#[cfg(test)]
mod reference;

pub use float_environment::float_environment_is_default;
pub use ln::ln;
pub use sqrt::sqrt;

/// Broken on purpose: a lint.
#[must_use]
pub fn broken_on_purpose(x: u32) -> u32 {
    return x;
}
