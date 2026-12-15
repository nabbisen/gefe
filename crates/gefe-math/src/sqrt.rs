/* SPDX-License-Identifier: MIT */
/* origin: musl src/math/sqrt.c. Ported to generic Rust algorithm in 2025, TG. */

// Carried for gefe from the `libm` crate, version 0.2.16, file
// `src/math/generic/sqrt.rs`, and written out for `f64`. `CARRIED.md` of this
// crate is the record, and says what was changed. The explanation below is
// that of the origin.

//! Generic square root algorithm.
//!
//! This routine operates around `m_u2`, a U.2 (fixed point with two integral bits) mantissa
//! within the range [1, 4). A table lookup provides an initial estimate, then goldschmidt
//! iterations at various widths are used to approach the real values.
//!
//! For the iterations, `r` is a U0 number that approaches `1/sqrt(m_u2)`, and `s` is a U2 number
//! that approaches `sqrt(m_u2)`. Recall that m_u2 ∈ [1, 4).
//!
//! With Newton-Raphson iterations, this would be:
//!
//! - `w = r * r           w ~ 1 / m`
//! - `u = 3 - m * w       u ~ 3 - m * w = 3 - m / m = 2`
//! - `r = r * u / 2       r ~ r`
//!
//! (Note that the righthand column does not show anything analytically meaningful (i.e. r ~ r),
//! since the value of performing one iteration is in reducing the error representable by `~`).
//!
//! Instead of Newton-Raphson iterations, Goldschmidt iterations are used to calculate
//! `s = m * r`:
//!
//! - `s = m * r           s ~ m / sqrt(m)`
//! - `u = 3 - s * r       u ~ 3 - (m / sqrt(m)) * (1 / sqrt(m)) = 3 - m / m = 2`
//! - `r = r * u / 2       r ~ r`
//! - `s = s * u / 2       s ~ s`
//!
//! The above is precise because it uses the original value `m`. There is also a faster version
//! that performs fewer steps but does not use `m`:
//!
//! - `u = 3 - s * r       u ~ 3 - 1`
//! - `r = r * u / 2       r ~ r`
//! - `s = s * u / 2       s ~ s`
//!
//! Rounding errors accumulate faster with the second version, so it is only used for subsequent
//! iterations within the same width integer. The first version is always used for the first
//! iteration at a new width in order to avoid this accumulation.
//!
//! Goldschmidt has the advantage over Newton-Raphson that `sqrt(x)` and `1/sqrt(x)` are
//! computed at the same time, i.e. there is no need to calculate `1/sqrt(x)` and invert it.

#[cfg(test)]
mod tests;

// What the origin reads from its trait of float types, for `f64`.

/// The width of the type, in bits.
const BITS: u32 = 64;
/// The width of the significand that is stored, in bits.
const SIG_BITS: u32 = 52;
/// The width of the exponent, in bits.
const EXP_BITS: u32 = 11;
/// The largest value of the stored exponent: that of the infinities and of NaN.
const EXP_SAT: u32 = 0x7ff;
/// The stored exponent of 1.
const EXP_BIAS: u32 = EXP_SAT >> 1;
/// The bit of the sign.
const SIGN_MASK: u64 = 1 << (BITS - 1);
/// The bits of the significand.
const SIG_MASK: u64 = (1 << SIG_BITS) - 1;
/// The bits of the exponent.
const EXP_MASK: u64 = !(SIGN_MASK | SIG_MASK);
/// The bit above the significand, which a normal number does not store.
const IMPLICIT_BIT: u64 = 1 << SIG_BITS;

// What the origin reads from its trait of constants of the routine, for `f64`.

/// Number of rounds at half width.
const SET2_ROUNDS: u32 = 2;
/// Number of rounds at full width.
const FINAL_ROUNDS: u32 = 2;

/// The square root of `x`, computed in software.
///
/// | `x` | Returns |
/// |---|---|
/// | A zero, of either sign | `x` itself, with its sign |
/// | A number above zero | The square root, rounded to the nearest `f64` |
/// | Positive infinity | Positive infinity |
/// | A number below zero, negative infinity among them | A NaN |
/// | A NaN | A NaN |
///
/// A result that is a number is the same bits on every supported platform.
/// Of a NaN, neither the sign nor the payload is promised: test it with
/// [`f64::is_nan`].
///
/// The function never panics, and allocates nothing.
///
/// # Examples
///
/// ```
/// use gefe_math::sqrt;
///
/// assert_eq!(sqrt(9.0).to_bits(), 3.0_f64.to_bits());
/// assert_eq!(sqrt(-0.0).to_bits(), (-0.0_f64).to_bits());
/// assert!(sqrt(-1.0).is_nan());
/// ```
#[must_use]
pub fn sqrt(x: f64) -> f64 {
    let mut ix = x.to_bits();

    // Top is the exponent and sign, shifted down.
    let mut top = (ix >> SIG_BITS) as u32;
    let special_case = top.wrapping_sub(1) >= EXP_SAT - 1;

    // Handle NaN, zero, and out of domain (<= 0)
    if special_case {
        // +/-0
        if ix << 1 == 0 {
            return x;
        }

        // Positive infinity
        if ix == EXP_MASK {
            return x;
        }

        // NaN or negative
        if ix > EXP_MASK {
            return f64::NAN;
        }

        // Normalize subnormals by multiplying by 1.0 << SIG_BITS (e.g. 0x1p52 for doubles).
        let scaled = x * f64::from_bits(u64::from(SIG_BITS + EXP_BIAS) << SIG_BITS);
        ix = scaled.to_bits();
        top = ((ix >> SIG_BITS) as u32) & EXP_SAT;
        top = top.wrapping_sub(SIG_BITS);
    }

    // Reduce arguments such that `x = 4^e * m`:
    //
    // - m_u2 ∈ [1, 4), a fixed point U2.BITS number
    // - 2^e is the exponent part of the result
    //
    // We now know `x` is positive, so `top` is just its (biased) exponent
    let mut e = top;
    // Construct a fixed point representation of the mantissa.
    let mut m_u2 = (ix | IMPLICIT_BIT) << EXP_BITS;
    let even = (e & 1) != 0;
    if even {
        m_u2 >>= 1;
    }
    e = (e.wrapping_add(EXP_SAT >> 1)) >> 1;

    // Extract the top 6 bits of the significand with the lowest bit of the exponent.
    let i = ((ix >> (SIG_BITS - 6)) & 0b111_1111) as usize;

    // Start with an initial guess for `r = 1 / sqrt(m)` from the table, and shift `m` as an
    // initial value for `s = sqrt(m)`. See the module documentation for details.
    let r1_u0: u32 = u32::from(RSQRT_TAB[i]) << (u32::BITS - 16);

    // The origin performs iterations at quarter width here, for `f128`. `f64` has none.

    // Perform iterations at half width.
    let r2_u0: u32 = r1_u0;
    let s2_u2: u32 = (m_u2 >> (BITS - u32::BITS)) as u32;
    let (r2_u0, _s2_u2) = goldschmidt::<u32>(r2_u0, s2_u2, SET2_ROUNDS, false);

    // Perform final iterations at full width.
    let r_u0: u64 = u64::from(r2_u0) << (BITS - u32::BITS);
    let s_u2: u64 = m_u2;
    let (_r_u0, s_u2) = goldschmidt::<u64>(r_u0, s_u2, FINAL_ROUNDS, true);

    // Shift back to mantissa position.
    let mut m = s_u2 >> (EXP_BITS - 2);

    // The musl source includes the following comment (with literals replaced):
    //
    // > s < sqrt(m) < s + 0x1.09p-SIG_BITS
    // > compute nearest rounded result: the nearest result to SIG_BITS bits is either s or
    // > s+0x1p-SIG_BITS, we can decide by comparing (2^SIG_BITS s + 0.5)^2 to 2^(2*SIG_BITS) m.
    //
    // Expanding this with , with `SIG_BITS = p` and adjusting based on the operations done to
    // `d0` and `d1`:
    //
    // - `2^(2p)m ≟ ((2^p)m + 0.5)^2`
    // - `2^(2p)m ≟ 2^(2p)m^2 + (2^p)m + 0.25`
    // - `2^(2p)m - m^2 ≟ (2^(2p) - 1)m^2 + (2^p)m + 0.25`
    // - `(1 - 2^(2p))m + m^2 ≟ (1 - 2^(2p))m^2 + (1 - 2^p)m + 0.25` (?)
    //
    // I do not follow how the rounding bit is extracted from this comparison with the below
    // operations. In any case, the algorithm is well tested.

    // The value needed to shift `m_u2` by to create `m*2^(2p)`. `2p = 2 * F::SIG_BITS`,
    // `F::BITS - 2` accounts for the offset that `m_u2` already has.
    let shift = 2 * SIG_BITS - (BITS - 2);

    // `2^(2p)m - m^2`
    let d0 = (m_u2 << shift).wrapping_sub(m.wrapping_mul(m));
    // `m - 2^(2p)m + m^2`
    let d1 = m.wrapping_sub(d0);
    m += d1 >> (BITS - 1);
    m &= SIG_MASK;
    m |= u64::from(e) << SIG_BITS;

    let y = f64::from_bits(m);

    // Handle rounding and inexact. `(m + 1)^2 == 2^shift m` is exact; for all other cases, add
    // a tiny value to cause fenv effects.
    let d2 = d1.wrapping_add(m).wrapping_add(1);
    let mut tiny = if d2 == 0 { 0 } else { IMPLICIT_BIT };

    tiny |= (d1 ^ d2) & SIGN_MASK;
    let t = f64::from_bits(tiny);
    y + t
}

/// An unsigned integer that the iterations run at: the half width, and the
/// full width. It holds what the origin takes from its traits of integers.
trait Width: Copy + core::ops::Shl<u32, Output = Self> + core::ops::ShlAssign<u32> {
    /// The width, in bits.
    const BITS: u32;
    /// The number 3.
    const THREE: Self;
    /// Multiply at the wider integer size, returning the high half.
    fn wmulh(self, other: Self) -> Self;
    /// The difference, modulo the width.
    fn wrapping_sub(self, other: Self) -> Self;
}

impl Width for u32 {
    const BITS: u32 = u32::BITS;
    const THREE: u32 = 0b11;

    fn wmulh(self, other: u32) -> u32 {
        ((u64::from(self) * u64::from(other)) >> u32::BITS) as u32
    }

    fn wrapping_sub(self, other: u32) -> u32 {
        u32::wrapping_sub(self, other)
    }
}

impl Width for u64 {
    const BITS: u32 = u64::BITS;
    const THREE: u64 = 0b11;

    fn wmulh(self, other: u64) -> u64 {
        ((u128::from(self) * u128::from(other)) >> u64::BITS) as u64
    }

    fn wrapping_sub(self, other: u64) -> u64 {
        u64::wrapping_sub(self, other)
    }
}

/// Perform `count` goldschmidt iterations, returning `(r_u0, s_u?)`.
///
/// - `r_u0` is the reciprocal `r ~ 1 / sqrt(m)`, as U0.
/// - `s_u2` is the square root, `s ~ sqrt(m)`, as U2.
/// - `count` is the number of iterations to perform.
/// - `final_set` should be true if this is the last round (same-sized integer). If so, the
///   returned `s` will be U3, for later shifting. Otherwise, the returned `s` is U2.
///
/// Note that performance relies on the optimizer being able to unroll these loops (reasonably
/// trivial, `count` is a constant when called).
#[inline]
fn goldschmidt<I: Width>(mut r_u0: I, mut s_u2: I, count: u32, final_set: bool) -> (I, I) {
    let three_u2 = I::THREE << (I::BITS - 2);
    let mut u_u0 = r_u0;

    for i in 0..count {
        // First iteration: `s = m*r` (`u_u0 = r_u0` set above)
        // Subsequent iterations: `s=s*u/2`
        s_u2 = s_u2.wmulh(u_u0);

        // Perform `s /= 2` if:
        //
        // 1. This is not the first iteration (the first iteration is `s = m*r`)...
        // 2. ... and this is not the last set of iterations
        // 3. ... or, if this is the last set, it is not the last iteration
        //
        // This step is not performed for the final iteration because the shift is combined with
        // a later shift (moving `s` into the mantissa).
        if i > 0 && (!final_set || i + 1 < count) {
            s_u2 <<= 1;
        }

        // u = 3 - s*r
        let d_u2 = s_u2.wmulh(r_u0);
        u_u0 = three_u2.wrapping_sub(d_u2);

        // r = r*u/2
        r_u0 = r_u0.wmulh(u_u0) << 1;
    }

    (r_u0, s_u2)
}

/// A U0.16 representation of `1/sqrt(x)`.
///
/// The index is a 7-bit number consisting of a single exponent bit and 6 bits of significand.
#[rustfmt::skip]
static RSQRT_TAB: [u16; 128] = [
    0xb451, 0xb2f0, 0xb196, 0xb044, 0xaef9, 0xadb6, 0xac79, 0xab43,
    0xaa14, 0xa8eb, 0xa7c8, 0xa6aa, 0xa592, 0xa480, 0xa373, 0xa26b,
    0xa168, 0xa06a, 0x9f70, 0x9e7b, 0x9d8a, 0x9c9d, 0x9bb5, 0x9ad1,
    0x99f0, 0x9913, 0x983a, 0x9765, 0x9693, 0x95c4, 0x94f8, 0x9430,
    0x936b, 0x92a9, 0x91ea, 0x912e, 0x9075, 0x8fbe, 0x8f0a, 0x8e59,
    0x8daa, 0x8cfe, 0x8c54, 0x8bac, 0x8b07, 0x8a64, 0x89c4, 0x8925,
    0x8889, 0x87ee, 0x8756, 0x86c0, 0x862b, 0x8599, 0x8508, 0x8479,
    0x83ec, 0x8361, 0x82d8, 0x8250, 0x81c9, 0x8145, 0x80c2, 0x8040,
    0xff02, 0xfd0e, 0xfb25, 0xf947, 0xf773, 0xf5aa, 0xf3ea, 0xf234,
    0xf087, 0xeee3, 0xed47, 0xebb3, 0xea27, 0xe8a3, 0xe727, 0xe5b2,
    0xe443, 0xe2dc, 0xe17a, 0xe020, 0xdecb, 0xdd7d, 0xdc34, 0xdaf1,
    0xd9b3, 0xd87b, 0xd748, 0xd61a, 0xd4f1, 0xd3cd, 0xd2ad, 0xd192,
    0xd07b, 0xcf69, 0xce5b, 0xcd51, 0xcc4a, 0xcb48, 0xca4a, 0xc94f,
    0xc858, 0xc764, 0xc674, 0xc587, 0xc49d, 0xc3b7, 0xc2d4, 0xc1f4,
    0xc116, 0xc03c, 0xbf65, 0xbe90, 0xbdbe, 0xbcef, 0xbc23, 0xbb59,
    0xba91, 0xb9cc, 0xb90a, 0xb84a, 0xb78c, 0xb6d0, 0xb617, 0xb560,
];
