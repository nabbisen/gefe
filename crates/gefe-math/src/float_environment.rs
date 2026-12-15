//! The check of the floating-point environment.

use core::hint::black_box;

#[cfg(test)]
mod tests;

/// One computation whose result depends on the environment.
struct Probe {
    operation: Operation,
    left: f64,
    right: f64,
}

/// What a probe computes of its two numbers.
#[derive(Clone, Copy)]
enum Operation {
    Sum,
    Product,
}

impl Probe {
    /// The bits of the result, computed now, in the environment of the
    /// calling thread.
    ///
    /// Both numbers pass through [`black_box`]. Without it the compiler knows
    /// them, computes the result when the program is built, and the check
    /// answers `true` in every environment. No test can show that: a test may
    /// not change the environment. A change to these two lines is a matter
    /// for a review, and so is the one line of
    /// [`float_environment_is_default`](super::float_environment_is_default):
    /// a function that answered `true` without a computation would pass
    /// every test.
    fn result(&self) -> u64 {
        let (left, right) = (black_box(self.left), black_box(self.right));
        match self.operation {
            Operation::Sum => left + right,
            Operation::Product => left * right,
        }
        .to_bits()
    }
}

/// Three quarters of the distance from 1 to the next number.
const THREE_QUARTERS_OF_A_STEP: f64 = f64::from_bits(0x3ca8_0000_0000_0000);
/// One quarter of that distance.
const ONE_QUARTER_OF_A_STEP: f64 = f64::from_bits(0x3c90_0000_0000_0000);
/// Half of the smallest normal number: a subnormal number.
const A_SUBNORMAL_NUMBER: f64 = f64::from_bits(0x0008_0000_0000_0000);

/// The five computations. Each line names the result of the default
/// environment, and what gives another one. The tests derive both with whole
/// numbers.
const PROBES: [Probe; 5] = [
    // To nearest: the next number above 1. Toward zero, or downward: 1.
    Probe {
        operation: Operation::Sum,
        left: 1.0,
        right: THREE_QUARTERS_OF_A_STEP,
    },
    // To nearest: 1. Upward: the next number above 1.
    Probe {
        operation: Operation::Sum,
        left: 1.0,
        right: ONE_QUARTER_OF_A_STEP,
    },
    // To nearest: the next number below -1. Toward zero, or upward: -1.
    Probe {
        operation: Operation::Sum,
        left: -1.0,
        right: -THREE_QUARTERS_OF_A_STEP,
    },
    // A subnormal result. Where such a result is replaced by zero: zero.
    Probe {
        operation: Operation::Product,
        left: f64::MIN_POSITIVE,
        right: 0.5,
    },
    // A normal result of a subnormal argument. Where such an argument is
    // taken as zero: zero.
    Probe {
        operation: Operation::Product,
        left: A_SUBNORMAL_NUMBER,
        right: 4.0,
    },
];

/// The results of the five computations in the default environment: rounding
/// to nearest, with subnormal numbers. The order is that of [`PROBES`].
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
/// change without a word. The function is there for a driver to call before
/// a run, and for a worker before its first evaluation.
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
///   they are is not seen. One is known: a rounding to nearest that takes a
///   number halfway between two away from zero, which some processors
///   have and none of the supported platforms uses. No probe is halfway.
/// - **`true` is no proof.** In Rust, running code in a changed environment is
///   outside the language: the compiler assumes the default one and may
///   compute a result when the program is built. The numbers of the five
///   computations pass through [`core::hint::black_box`], so that the results
///   are computed when the program runs. That is a request to the compiler,
///   not a promise of it.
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
    is_default(results_of(&PROBES))
}

/// Computes each of five probes, now.
fn results_of(probes: &[Probe; 5]) -> [u64; 5] {
    probes.each_ref().map(Probe::result)
}

/// Decides from five results: whether each is the one of the default
/// environment.
fn is_default(results: [u64; 5]) -> bool {
    results == DEFAULT
}
