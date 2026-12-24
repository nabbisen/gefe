//! The two problems with a known optimum, each with an evaluator that states
//! its objective.
//!
//! - Bit counting: maximize the number of set bits of a bit string of length
//!   64. The optimum is 64, where every bit is set.
//! - The quadratic problem: minimize the sum of squares of a real vector of
//!   length 10 within -5 and 5. The optimum is 0, where every value is 0.

use gefe_core::{OneObjective, maximize, minimize};
use gefe_ga::{BitSpace, RealSpace, SpaceError};

#[cfg(test)]
mod tests;

/// The length of the bit string of bit counting.
pub(crate) const BITS: usize = 64;

/// The length of the real vector of the quadratic problem.
pub(crate) const REALS: usize = 10;

/// The space of bit counting.
pub(crate) fn bit_space() -> Result<BitSpace, SpaceError> {
    BitSpace::new(BITS)
}

/// The space of the quadratic problem.
pub(crate) fn real_space() -> Result<RealSpace, SpaceError> {
    RealSpace::new(REALS, -5.0, 5.0)
}

/// The number of set bits. A sum of ones, so it is exact.
pub(crate) fn set_bits(bits: &[bool]) -> f64 {
    bits.iter()
        .fold(0.0, |count, &bit| if bit { count + 1.0 } else { count })
}

/// The sum of the squares, taken from the first value to the last.
pub(crate) fn sum_of_squares(values: &[f64]) -> f64 {
    values.iter().fold(0.0, |sum, value| sum + value * value)
}

/// The evaluator of bit counting.
pub(crate) fn bit_counting() -> OneObjective<fn(&Vec<bool>) -> f64> {
    maximize(|bits: &Vec<bool>| set_bits(bits))
}

/// The evaluator of the quadratic problem.
pub(crate) fn quadratic() -> OneObjective<fn(&Vec<f64>) -> f64> {
    minimize(|values: &Vec<f64>| sum_of_squares(values))
}
