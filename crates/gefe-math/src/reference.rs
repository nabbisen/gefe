//! What the tests of this crate compare with, and on which arguments.
//!
//! The reference is the `libm` crate, at the exact version that the manifest
//! pins, built without the feature that would let it use a routine of the
//! processor. The two functions of this crate are carried from it, and
//! return its bits.

use std::vec::Vec;

use proptest::prelude::{Strategy, prop_oneof};
use proptest::sample::select;

#[cfg(test)]
mod tests;

/// The values that both functions are tried on, one by one.
pub(crate) const SPECIAL: [f64; 23] = [
    0.0,
    -0.0,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    // The NaN next to an infinity, whose payload lies in the lower half of
    // the bits only; the last signaling one; and the last of all. Of both
    // signs. Code that looks at one half of the bits could take the first
    // for an infinity.
    f64::from_bits(0x7ff0_0000_0000_0001),
    f64::from_bits(0xfff0_0000_0000_0001),
    f64::from_bits(0x7ff7_ffff_ffff_ffff),
    f64::from_bits(0xfff7_ffff_ffff_ffff),
    f64::from_bits(0x7fff_ffff_ffff_ffff),
    f64::from_bits(0xffff_ffff_ffff_ffff),
    SMALLEST_SUBNORMAL,
    -SMALLEST_SUBNORMAL,
    LARGEST_SUBNORMAL,
    -LARGEST_SUBNORMAL,
    f64::MIN_POSITIVE,
    -f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
    BELOW_ONE,
    ABOVE_ONE,
];

/// The smallest number above zero.
pub(crate) const SMALLEST_SUBNORMAL: f64 = f64::from_bits(1);
/// The largest number below the normal ones.
pub(crate) const LARGEST_SUBNORMAL: f64 = f64::from_bits(0x000f_ffff_ffff_ffff);
/// The neighbor of 1 below it.
pub(crate) const BELOW_ONE: f64 = f64::from_bits(0x3fef_ffff_ffff_ffff);
/// The neighbor of 1 above it.
pub(crate) const ABOVE_ONE: f64 = f64::from_bits(0x3ff0_0000_0000_0001);

/// Whether `result` is what the reference returned.
///
/// A result that is a number is compared bit for bit, the zeros of both signs
/// and the infinities among them. Where the reference returned a NaN, the
/// result has to be a NaN: which one, by sign and payload, no platform
/// promises (ADR-0040). Nothing is compared within a tolerance.
pub(crate) fn agrees(result: f64, reference: f64) -> bool {
    if reference.is_nan() {
        result.is_nan()
    } else {
        result.to_bits() == reference.to_bits()
    }
}

/// What a failed comparison says.
pub(crate) fn difference(
    function: &str,
    x: f64,
    result: f64,
    reference: f64,
) -> std::string::String {
    std::format!(
        "{function}({x:e}), argument bits {:#018x}: returned {result:e}, bits {:#018x}. \
         The reference `libm` returns {reference:e}, bits {:#018x}",
        x.to_bits(),
        result.to_bits(),
        reference.to_bits(),
    )
}

/// The arguments that the two functions are compared on, when they are
/// generated.
///
/// Numbers that are drawn alike from all patterns of bits almost never meet
/// what matters here: a zero, an infinity, the edge of the subnormal numbers,
/// the numbers next to 1. Each kind therefore has its own share. The test of
/// this module counts what comes out.
pub(crate) fn arguments() -> impl Strategy<Value = f64> {
    prop_oneof![
        // Every pattern of bits alike: every exponent, both signs, and NaN of every payload.
        8 => proptest::num::u64::ANY.prop_map(f64::from_bits),
        // The values of the table.
        2 => select(Vec::from(SPECIAL)),
        // Up to 4096 steps from 1, on both sides.
        2 => (-4096_i64..=4096).prop_map(|steps| f64::from_bits(1.0_f64.to_bits().wrapping_add_signed(steps))),
        // Up to 4096 steps from zero, on both sides: the edge of the domain.
        1 => (0_u64..=4096, proptest::bool::ANY).prop_map(|(steps, negative)| with_sign(f64::from_bits(steps), negative)),
        // Up to 4096 steps from the smallest normal number, on both sides, and of both signs.
        1 => (-4096_i64..=4096, proptest::bool::ANY).prop_map(|(steps, negative)| {
            with_sign(f64::from_bits(f64::MIN_POSITIVE.to_bits().wrapping_add_signed(steps)), negative)
        }),
        // Squares of whole numbers, whose root is exact.
        1 => (0_u32..=94_906_265).prop_map(|n| f64::from(n) * f64::from(n)),
        // Powers of two, of every exponent that exists.
        1 => (-1074_i32..=1023).prop_map(power_of_two),
        // The largest numbers.
        1 => (0_u64..=4096).prop_map(|steps| f64::from_bits(f64::MAX.to_bits() - steps)),
    ]
}

/// The values that a strategy gives in a run, for a test that counts what
/// comes out of it.
pub(crate) fn drawn<S: Strategy<Value = f64>>(seed: u64, cases: u32, strategy: &S) -> Vec<f64> {
    let values = core::cell::RefCell::new(Vec::new());
    crate::property_config::check(seed, cases, strategy, |x| {
        values.borrow_mut().push(x);
        Ok(())
    });
    values.into_inner()
}

/// Fails unless each of the `bits` lowest bits of the values is set in about
/// half of them: in 40 to 60 of a hundred.
///
/// A generator that draws those bits alike sets each in half of its values.
/// With 2000 values or more, a share outside 40 to 60 of a hundred would be
/// no chance: it is nine standard deviations away. A generator that holds one
/// of the bits fixed fails here, and so does one that gives few values.
pub(crate) fn assert_the_low_bits_vary(what: &str, values: &[f64], bits: u32) {
    let all = values.len();
    assert!(
        all >= 2000,
        "{what}: {all} values are too few to count bits in"
    );
    for bit in 0..bits {
        let set = values
            .iter()
            .filter(|x| (x.to_bits() >> bit) & 1 == 1)
            .count();
        assert!(
            (all * 2 / 5..=all * 3 / 5).contains(&set),
            "{what}: bit {bit} is set in {set} of {all} values"
        );
    }
}

/// The stored exponent of a number: eleven bits.
pub(crate) fn stored_exponent(x: f64) -> u64 {
    (x.to_bits() >> 52) & 0x7ff
}

/// `x`, with the sign that is asked for.
fn with_sign(x: f64, negative: bool) -> f64 {
    if negative { -x } else { x }
}

/// 2 to the power of `exponent`, for an exponent from -1074 to 1023.
pub(crate) fn power_of_two(exponent: i32) -> f64 {
    assert!((-1074..=1023).contains(&exponent), "no f64 is 2^{exponent}");
    if exponent < -1022 {
        // A subnormal number: one bit of the significand.
        f64::from_bits(1 << (exponent + 1074))
    } else {
        f64::from_bits(u64::from((exponent + 1023).cast_unsigned()) << 52)
    }
}
