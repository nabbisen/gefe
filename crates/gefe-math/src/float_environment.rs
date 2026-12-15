//! The check of the floating-point environment.

use core::hint::black_box;

#[cfg(test)]
mod tests;

/// The five results in the default environment: rounding to nearest, with
/// subnormal numbers. The order is that of [`five_results`].
const DEFAULT: [u64; 5] = [
    0x3ff0_0000_0000_0001, // 1 + 2^-52
    0x3ff0_0000_0000_0000, // 1
    0xbff0_0000_0000_0001, // -(1 + 2^-52)
    0x0008_0000_0000_0000, // 2^-1023, a subnormal number
    0x0020_0000_0000_0000, // 2^-1021
];

/// Whether the floating-point environment of the calling thread is the
/// default one, as far as five computations show it.
///
/// gefe promises its results for the default environment: rounding to
/// nearest, with subnormal numbers. A program can change the environment of a
/// thread, for example through a library that it loads, and results then
/// change without a word. A driver calls this before a run, and a worker
/// before its first evaluation.
///
/// # What it can show
///
/// It computes five results whose bits depend on the environment, and returns
/// `true` when each is the one of the default environment.
///
/// | Environment of the calling thread | Returns |
/// |---|---|
/// | The default one | `true` |
/// | Rounding toward zero, upward or downward | `false` |
/// | A result that is subnormal is replaced by zero | `false` |
/// | An argument that is subnormal is taken as zero | `false` |
///
/// # What it cannot show
///
/// - **Only the moment of the call, on the thread that calls.** A change that
///   comes later, or on another thread, is not seen.
/// - **Only what five computations show.** They are additions and
///   multiplications of `f64`. A setting that leaves these five results as
///   they are is not seen.
/// - **`true` is no proof.** In Rust, running code in a changed environment is
///   outside the language: the compiler assumes the default one and may
///   compute a result when the program is built. The arguments of the five
///   computations pass through [`core::hint::black_box`], so that they are
///   computed when the program runs. That is a request to the compiler, not a
///   promise of it.
///
/// `false` is always meant: one of the five results was not the default one.
///
/// # Examples
///
/// ```
/// assert!(gefe_math::float_environment_is_default());
/// ```
#[must_use]
pub fn float_environment_is_default() -> bool {
    is_default(five_results())
}

/// Computes the five results, from arguments that the compiler does not know.
///
/// Each line names the result of the default environment, and what gives
/// another one.
fn five_results() -> [u64; 5] {
    let one = black_box(1.0_f64);
    // Three quarters, and one quarter, of the distance from 1 to the next number.
    let three_quarters = black_box(f64::from_bits(0x3ca8_0000_0000_0000));
    let one_quarter = black_box(f64::from_bits(0x3c90_0000_0000_0000));
    let smallest_normal = black_box(f64::MIN_POSITIVE);
    let half = black_box(0.5_f64);
    let subnormal = black_box(f64::from_bits(0x0008_0000_0000_0000));
    let four = black_box(4.0_f64);
    [
        // To nearest: the next number above 1. Toward zero, or downward: 1.
        (one + three_quarters).to_bits(),
        // To nearest: 1. Upward: the next number above 1.
        (one + one_quarter).to_bits(),
        // To nearest: the next number below -1. Toward zero, or upward: -1.
        (-one - three_quarters).to_bits(),
        // A subnormal result. Where such a result is replaced by zero: zero.
        (smallest_normal * half).to_bits(),
        // A normal result of a subnormal argument. Where such an argument is
        // taken as zero: zero.
        (subnormal * four).to_bits(),
    ]
}

/// Decides from five results: whether each is the one of the default
/// environment.
fn is_default(results: [u64; 5]) -> bool {
    results == DEFAULT
}
