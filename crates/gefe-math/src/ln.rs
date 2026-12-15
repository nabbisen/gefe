/* origin: FreeBSD /usr/src/lib/msun/src/e_log.c */
/*
 * ====================================================
 * Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
 *
 * Developed at SunSoft, a Sun Microsystems, Inc. business.
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */
/* log(x)
 * Return the logarithm of x
 *
 * Method :
 *   1. Argument Reduction: find k and f such that
 *                      x = 2^k * (1+f),
 *         where  sqrt(2)/2 < 1+f < sqrt(2) .
 *
 *   2. Approximation of log(1+f).
 *      Let s = f/(2+f) ; based on log(1+f) = log(1+s) - log(1-s)
 *               = 2s + 2/3 s**3 + 2/5 s**5 + .....,
 *               = 2s + s*R
 *      We use a special Remez algorithm on [0,0.1716] to generate
 *      a polynomial of degree 14 to approximate R The maximum error
 *      of this polynomial approximation is bounded by 2**-58.45. In
 *      other words,
 *                      2      4      6      8      10      12      14
 *          R(z) ~ Lg1*s +Lg2*s +Lg3*s +Lg4*s +Lg5*s  +Lg6*s  +Lg7*s
 *      (the values of Lg1 to Lg7 are listed in the program)
 *      and
 *          |      2          14          |     -58.45
 *          | Lg1*s +...+Lg7*s    -  R(z) | <= 2
 *          |                             |
 *      Note that 2s = f - s*f = f - hfsq + s*hfsq, where hfsq = f*f/2.
 *      In order to guarantee error in log below 1ulp, we compute log
 *      by
 *              log(1+f) = f - s*(f - R)        (if f is not too large)
 *              log(1+f) = f - (hfsq - s*(hfsq+R)).     (better accuracy)
 *
 *      3. Finally,  log(x) = k*ln2 + log(1+f).
 *                          = k*ln2_hi+(f-(hfsq-(s*(hfsq+R)+k*ln2_lo)))
 *         Here ln2 is split into two floating point number:
 *                      ln2_hi + ln2_lo,
 *         where n*ln2_hi is always exact for |n| < 2000.
 *
 * Special cases:
 *      log(x) is NaN with signal if x < 0 (including -INF) ;
 *      log(+INF) is +INF; log(0) is -INF with signal;
 *      log(NaN) is that NaN with no signal.
 *
 * Accuracy:
 *      according to an error analysis, the error is always less than
 *      1 ulp (unit in the last place).
 *
 * Constants:
 * The hexadecimal values are the intended ones for the following
 * constants. The decimal values may be used, provided that the
 * compiler will convert from decimal to binary accurately enough
 * to produce the hexadecimal values shown.
 */

// Carried for gefe from the `libm` crate, version 0.2.16, file
// `src/math/log.rs`. `CARRIED.md` of this crate is the record, and says what
// was changed. Each constant below is written by its hexadecimal value, which
// the origin names as the intended one, with the decimal value beside it.

#[cfg(test)]
mod tests;

const LN2_HI: f64 = f64::from_bits(0x3fe6_2e42_fee0_0000); /* 6.93147180369123816490e-01 */
const LN2_LO: f64 = f64::from_bits(0x3dea_39ef_3579_3c76); /* 1.90821492927058770002e-10 */
const LG1: f64 = f64::from_bits(0x3fe5_5555_5555_5593); /* 6.666666666666735130e-01 */
const LG2: f64 = f64::from_bits(0x3fd9_9999_9997_fa04); /* 3.999999999940941908e-01 */
const LG3: f64 = f64::from_bits(0x3fd2_4924_9422_9359); /* 2.857142874366239149e-01 */
const LG4: f64 = f64::from_bits(0x3fcc_71c5_1d8e_78af); /* 2.222219843214978396e-01 */
const LG5: f64 = f64::from_bits(0x3fc7_4664_96cb_03de); /* 1.818357216161805012e-01 */
const LG6: f64 = f64::from_bits(0x3fc3_9a09_d078_c69f); /* 1.531383769920937332e-01 */
const LG7: f64 = f64::from_bits(0x3fc2_f112_df3e_5244); /* 1.479819860511658591e-01 */

/// The natural logarithm of `x`, computed in software.
///
/// | `x` | Returns |
/// |---|---|
/// | A zero, of either sign | Negative infinity |
/// | A number above zero | The logarithm, as an `f64` next to the exact value |
/// | 1 | Positive zero |
/// | Positive infinity | Positive infinity |
/// | A number below zero, negative infinity among them | A NaN |
/// | A NaN | A NaN |
///
/// A result that is a number is the same bits on every supported platform.
/// Of a NaN, neither the sign nor the payload is promised: test it with
/// [`f64::is_nan`].
///
/// The result is not always the nearest `f64` to the exact logarithm: it can
/// be a neighbor of the nearest. The analysis of the method, which the code
/// carries from its origin, gives an error below one unit in the last place;
/// gefe has not proved that bound itself. What gefe tests is that the result
/// is the one that the code of the origin gives.
///
/// The function never panics, and allocates nothing.
///
/// # Examples
///
/// ```
/// use gefe_math::ln;
///
/// assert_eq!(ln(1.0).to_bits(), 0.0_f64.to_bits());
/// assert_eq!(ln(0.0).to_bits(), f64::NEG_INFINITY.to_bits());
/// assert!(ln(-1.0).is_nan());
/// ```
#[must_use]
pub fn ln(mut x: f64) -> f64 {
    let x1p54 = f64::from_bits(0x4350_0000_0000_0000); // 0x1p54 === 2 ^ 54

    let mut ui = x.to_bits();
    let mut hx: u32 = (ui >> 32) as u32;
    let mut k: i32 = 0;

    if (hx < 0x0010_0000) || ((hx >> 31) != 0) {
        /* x < 2**-126  */
        if ui << 1 == 0 {
            return -1. / (x * x); /* log(+-0)=-inf */
        }
        if hx >> 31 != 0 {
            return f64::NAN; /* log(-#) = NaN */
        }
        /* subnormal number, scale x up */
        k -= 54;
        x *= x1p54;
        ui = x.to_bits();
        hx = (ui >> 32) as u32;
    } else if hx >= 0x7ff0_0000 {
        return x;
    } else if hx == 0x3ff0_0000 && ui << 32 == 0 {
        return 0.;
    }

    /* reduce x into [sqrt(2)/2, sqrt(2)] */
    hx += 0x3ff0_0000 - 0x3fe6_a09e;
    // After the shift, twelve bits are left: the sign bit of the `i32` is clear.
    k += (hx >> 20).cast_signed() - 0x3ff;
    hx = (hx & 0x000f_ffff) + 0x3fe6_a09e;
    ui = (u64::from(hx) << 32) | (ui & 0xffff_ffff);
    x = f64::from_bits(ui);

    let f: f64 = x - 1.0;
    let hfsq: f64 = 0.5 * f * f;
    let s: f64 = f / (2.0 + f);
    let z: f64 = s * s;
    let w: f64 = z * z;
    let t1: f64 = w * (LG2 + w * (LG4 + w * LG6));
    let t2: f64 = z * (LG1 + w * (LG3 + w * (LG5 + w * LG7)));
    let r: f64 = t2 + t1;
    let dk: f64 = f64::from(k);
    s * (hfsq + r) + dk * LN2_LO - hfsq + f + dk * LN2_HI
}
