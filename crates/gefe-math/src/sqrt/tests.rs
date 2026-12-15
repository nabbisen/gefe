use std::collections::BTreeSet;

use proptest::prelude::{Strategy, prop_assert, prop_oneof};

use super::sqrt;
use crate::property_config::check;
use crate::reference::{
    BELOW_ONE, SMALLEST_SUBNORMAL, SPECIAL, agrees, arguments, assert_the_low_bits_vary,
    difference, drawn, power_of_two, stored_exponent,
};

/// Fails unless `sqrt(x)` is what the reference `libm` returns.
fn assert_is_the_reference(x: f64) {
    let (result, reference) = (sqrt(x), libm::sqrt(x));
    assert!(
        agrees(result, reference),
        "{}",
        difference("sqrt", x, result, reference)
    );
}

/// How the root of a number lies to the `f64` that is returned for it.
/// Decided with whole numbers, without a rounding.
#[derive(Debug, PartialEq, Eq)]
enum Root {
    /// The returned number is the root itself.
    Exact,
    /// The root lies above the returned number, and nearer to it than to the
    /// next number.
    RoundedDown,
    /// The root lies below the returned number, and nearer to it than to the
    /// number before.
    RoundedUp,
    /// Another number is as near to the root or nearer: the returned number
    /// is wrong.
    NotTheNearest,
}

/// A finite number above zero as `significand * 2^exponent`, in whole
/// numbers.
fn parts(x: f64) -> (u128, i32) {
    assert!(
        x > 0.0 && x.is_finite(),
        "not a finite number above zero: {x}"
    );
    let bits = x.to_bits();
    let fraction = bits & ((1 << 52) - 1);
    let stored = i32::try_from(bits >> 52).expect("eleven bits, and the sign is clear");
    if stored == 0 {
        (u128::from(fraction), -1074)
    } else {
        (u128::from(fraction | (1 << 52)), stored - 1075)
    }
}

/// Where the root of `x` lies to `root`, for any two finite numbers above
/// zero.
///
/// Let `x = m * 2^e` and `root = r * 2^f`, with `r` of 53 bits. A step of
/// `root` is `2^f`. Counted in quarters of that step, `root` is `4r`, and the
/// root of `x` is the root of `t = m * 2^(e - 2f + 4)`.
///
/// `root` is the nearest `f64` when the root of `x` lies between the two
/// middles to its neighbors. The middle above is `4r + 2` quarters. The
/// middle below is `4r - 2`, or `4r - 1` where `root` is a power of two: its
/// neighbor below is half a step away. So `root` is the nearest when
/// `(4r - 2)^2 < t < (4r + 2)^2`. Each square is below 2^112 and is computed
/// exactly in 128 bits. The root of a number with 53 bits never lies in the
/// middle of two neighbors, so no tie has to be decided.
fn where_the_root_lies(x: f64, root: f64) -> Root {
    let (m, e) = parts(x);
    let (r, f) = parts(root);
    // A root is never subnormal: that of the smallest number is 2^-537.
    if r < 1 << 52 {
        return Root::NotTheNearest;
    }
    // `t` is a whole number of fewer than 128 bits wherever `root` is near
    // the root. Where it is not, `root` is far too large, or far too small.
    let Ok(shift) = u32::try_from(e - 2 * f + 4) else {
        return Root::NotTheNearest;
    };
    if shift >= m.leading_zeros() {
        return Root::NotTheNearest;
    }
    let t = m << shift;
    let at = 4 * r;
    let middle_below = if r == 1 << 52 { at - 1 } else { at - 2 };
    let middle_above = at + 2;
    if at * at == t {
        Root::Exact
    } else if middle_below * middle_below < t && t < at * at {
        Root::RoundedUp
    } else if at * at < t && t < middle_above * middle_above {
        Root::RoundedDown
    } else {
        Root::NotTheNearest
    }
}

// trace: REP-14 TH-43
#[test]
fn the_special_values_give_the_bits_of_the_reference() {
    for x in SPECIAL {
        assert_is_the_reference(x);
    }
}

// trace: REP-14 TH-43
#[test]
fn numbers_below_zero_give_a_nan_as_the_reference_does() {
    for x in [
        -f64::from_bits(1),
        -1e-300,
        -0.5,
        -1.0,
        -2.0,
        -4.0,
        -1e300,
        f64::MIN,
        f64::NEG_INFINITY,
    ] {
        assert!(
            libm::sqrt(x).is_nan(),
            "the reference returns a number for {x}"
        );
        assert!(sqrt(x).is_nan(), "sqrt({x}) is {}", sqrt(x));
        assert_is_the_reference(x);
    }
}

// trace: REP-14 TH-43
#[test]
fn squares_of_whole_numbers_give_the_whole_number() {
    // Up to the largest whole number whose square an f64 holds exactly.
    let whole = (0_u32..=2000).chain([65_535, 65_536, 1 << 20, (1 << 26) - 1, 1 << 26, 94_906_265]);
    for n in whole {
        let n = f64::from(n);
        assert_is_the_reference(n * n);
        assert_eq!(sqrt(n * n).to_bits(), n.to_bits(), "sqrt({n}^2)");
    }
}

// trace: REP-14 TH-43
#[test]
fn even_powers_of_two_give_the_power_of_half_the_exponent() {
    for exponent in -537..=511 {
        let x = power_of_two(2 * exponent);
        assert_is_the_reference(x);
        assert_eq!(
            sqrt(x).to_bits(),
            power_of_two(exponent).to_bits(),
            "sqrt(2^{})",
            2 * exponent
        );
    }
}

// trace: REP-14 TH-43
#[test]
fn every_power_of_two_gives_the_bits_of_the_reference() {
    for exponent in -1074..=1023 {
        assert_is_the_reference(power_of_two(exponent));
    }
}

/// Numbers whose root is no f64, with the side that the returned number
/// lies on. The side is not taken from this table on trust: the test decides
/// it with whole numbers.
const ROUNDED: [(f64, Root); 8] = [
    (2.0, Root::RoundedUp),
    (3.0, Root::RoundedDown),
    (1.5, Root::RoundedDown),
    (2.5, Root::RoundedUp),
    (3.5, Root::RoundedDown),
    (1.75, Root::RoundedUp),
    // Two steps above 1: the root lies just below the first number above 1.
    (1.000_000_000_000_000_4, Root::RoundedUp),
    // One step below 4: the root lies just above the first number below 2.
    (3.999_999_999_999_999_6, Root::RoundedDown),
];

// trace: REP-14 TH-43
#[test]
fn roots_that_are_rounded_up_and_down_give_the_bits_of_the_reference() {
    for (x, side) in ROUNDED {
        assert_is_the_reference(x);
        assert_eq!(
            where_the_root_lies(x, sqrt(x)),
            side,
            "sqrt({x}) = {}",
            sqrt(x)
        );
    }
    assert_eq!(where_the_root_lies(2.25, sqrt(2.25)), Root::Exact);
}

/// The test above would show nothing if the decision called every answer
/// right. A neighbor of the root is refused.
#[test]
fn the_decision_with_whole_numbers_refuses_a_neighbor() {
    for (x, _) in ROUNDED {
        let root = sqrt(x).to_bits();
        assert_eq!(
            where_the_root_lies(x, f64::from_bits(root + 1)),
            Root::NotTheNearest,
            "above sqrt({x})"
        );
        assert_eq!(
            where_the_root_lies(x, f64::from_bits(root - 1)),
            Root::NotTheNearest,
            "below sqrt({x})"
        );
    }
    assert_eq!(where_the_root_lies(2.25, 1.5), Root::Exact);
    assert_eq!(
        where_the_root_lies(2.25, f64::from_bits(1.5_f64.to_bits() + 1)),
        Root::NotTheNearest
    );
}

/// The decision holds for every finite number above zero, and not only from
/// 1 up to 4.
#[test]
fn the_decision_with_whole_numbers_holds_at_every_size() {
    // Exact roots: of powers of four, of the smallest number, of a large square.
    assert_eq!(where_the_root_lies(4.0, 2.0), Root::Exact);
    assert_eq!(where_the_root_lies(0.25, 0.5), Root::Exact);
    assert_eq!(
        where_the_root_lies(power_of_two(-1074), power_of_two(-537)),
        Root::Exact
    );
    assert_eq!(
        where_the_root_lies(power_of_two(1022), power_of_two(511)),
        Root::Exact
    );
    assert_eq!(where_the_root_lies(1e20, 1e10), Root::Exact);
    // The sides do not depend on a power of four.
    assert_eq!(where_the_root_lies(2.0, sqrt(2.0)), Root::RoundedUp);
    assert_eq!(where_the_root_lies(8.0, 2.0 * sqrt(2.0)), Root::RoundedUp);
    assert_eq!(where_the_root_lies(0.5, 0.5 * sqrt(2.0)), Root::RoundedUp);
    assert_eq!(
        where_the_root_lies(power_of_two(-1073), power_of_two(-537) * sqrt(2.0)),
        Root::RoundedUp
    );
    // A root that is far off, on either side, and one that is subnormal.
    assert_eq!(where_the_root_lies(2.0, 1e-200), Root::NotTheNearest);
    assert_eq!(where_the_root_lies(2.0, 1e200), Root::NotTheNearest);
    assert_eq!(where_the_root_lies(2.0, 3.0), Root::NotTheNearest);
    assert_eq!(
        where_the_root_lies(SMALLEST_SUBNORMAL, SMALLEST_SUBNORMAL),
        Root::NotTheNearest
    );
    // Below a power of two the numbers lie twice as close. The root of the
    // number before 1 is nearer to that number than to 1, by very little: a
    // decision that took the neighbor below 1 as a whole step away would
    // call 1 right.
    assert_eq!(where_the_root_lies(BELOW_ONE, 1.0), Root::NotTheNearest);
    assert_eq!(where_the_root_lies(BELOW_ONE, BELOW_ONE), Root::RoundedDown);
    let before_four = f64::from_bits(4.0_f64.to_bits() - 1);
    let before_two = f64::from_bits(2.0_f64.to_bits() - 1);
    assert_eq!(where_the_root_lies(before_four, 2.0), Root::NotTheNearest);
    assert_eq!(
        where_the_root_lies(before_four, before_two),
        Root::RoundedDown
    );
}

/// The number of generated arguments that `sqrt` is compared with the
/// reference on.
const COMPARED: u32 = 200_000;

// trace: REP-14 TH-43
#[test]
fn generated_arguments_give_the_bits_of_the_reference() {
    check(0x5c17_0001, COMPARED, &arguments(), |x| {
        let (result, reference) = (sqrt(x), libm::sqrt(x));
        prop_assert!(
            agrees(result, reference),
            "{}",
            difference("sqrt", x, result, reference)
        );
        Ok(())
    });
}

/// The number of generated arguments whose root is proved to be the nearest
/// number.
const PROVED: u32 = 100_000;

/// Every number from 1 up to 4: the stored exponent of 1 or of 2, and any
/// significand. The root of every other number is that of one of these,
/// times a power of two.
fn from_one_up_to_four() -> impl Strategy<Value = f64> {
    (1023_u64..=1024, 0_u64..(1 << 52))
        .prop_map(|(exponent, significand)| f64::from_bits((exponent << 52) | significand))
}

/// Every finite number above zero: the normal numbers of every exponent,
/// and the subnormal numbers, with a significand of every length.
fn numbers_above_zero() -> impl Strategy<Value = f64> {
    prop_oneof![
        3 => (1_u64..=2046, 0_u64..(1 << 52))
            .prop_map(|(exponent, significand)| f64::from_bits((exponent << 52) | significand)),
        // A significand of 52 bits whose highest bit is set, moved down by
        // up to 51 places: every length from 52 bits down to one.
        1 => (0_u32..52, (1_u64 << 51)..(1 << 52))
            .prop_map(|(places, significand)| f64::from_bits(significand >> places)),
    ]
}

/// The normal numbers above zero whose fourfold is finite.
fn numbers_with_a_finite_fourfold() -> impl Strategy<Value = f64> {
    (1_u64..=2044, 0_u64..(1 << 52))
        .prop_map(|(exponent, significand)| f64::from_bits((exponent << 52) | significand))
}

/// This test does not use the reference: a defect that the carried code
/// shares with its origin would pass every comparison with it.
// trace: REP-14 TH-43
#[test]
fn the_root_of_a_generated_number_from_one_up_to_four_is_the_nearest_number() {
    check(0x5c17_0002, PROVED, &from_one_up_to_four(), |x| {
        let root = sqrt(x);
        prop_assert!(
            (1.0..2.0).contains(&root),
            "sqrt({x:e}) = {root:e} is not from 1 up to 2"
        );
        let side = where_the_root_lies(x, root);
        prop_assert!(
            side != Root::NotTheNearest,
            "sqrt({x:e}) = {root:e} is not the nearest number"
        );
        Ok(())
    });
}

/// The same for every finite number above zero, the subnormal ones among
/// them. Without the reference as well.
// trace: REP-14 TH-43
#[test]
fn the_root_of_a_generated_number_above_zero_is_the_nearest_number() {
    check(0x5c17_0004, PROVED, &numbers_above_zero(), |x| {
        let root = sqrt(x);
        prop_assert!(
            root > 0.0 && root.is_finite(),
            "sqrt({x:e}) = {root:e} is no finite number above zero"
        );
        let side = where_the_root_lies(x, root);
        prop_assert!(
            side != Root::NotTheNearest,
            "sqrt({x:e}) = {root:e} is not the nearest number"
        );
        Ok(())
    });
}

/// Multiplying a number by 4 doubles its root, exactly.
// trace: REP-14 TH-43
#[test]
fn four_times_a_generated_number_has_twice_the_root() {
    check(
        0x5c17_0003,
        PROVED,
        &numbers_with_a_finite_fourfold(),
        |x| {
            let (small, large) = (sqrt(x), sqrt(4.0 * x));
            prop_assert!(
                (2.0 * small).to_bits() == large.to_bits(),
                "sqrt(4 * {x:e}) is not 2 * sqrt({x:e})"
            );
            Ok(())
        },
    );
}

/// The table of first estimates, written a second time, from the file of the
/// origin. The iterations after the table correct much: an entry that is off
/// by a little gives the same root for almost every number, and a comparison
/// of roots does not see it. A second reviewer moved an entry by 128, and of
/// 4,000,000,000 roots 97 changed.
#[rustfmt::skip]
#[test]
fn the_table_of_first_estimates_is_that_of_the_origin() {
    let origin: [u16; 128] = [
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
    assert_eq!(super::RSQRT_TAB, origin);
}

/// The number of generated arguments that the counts below are taken of.
const COUNTED: u32 = 20_000;

// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_numbers_from_one_up_to_four_are_of_both_exponents() {
    let values = drawn(0x5c17_0005, COUNTED, &from_one_up_to_four());
    assert!(values.iter().all(|x| (1.0..4.0).contains(x)));
    // The two exponents are the two cases of the method: an even and an odd one.
    let below_two = values.iter().filter(|x| **x < 2.0).count();
    assert!(
        (8000..=12_000).contains(&below_two),
        "{below_two} of {COUNTED} numbers are below 2"
    );
    // Every bit of the significand is drawn.
    assert_the_low_bits_vary("a number from 1 up to 4", &values, 52);
}

// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_numbers_above_zero_are_of_almost_every_size() {
    let values = drawn(0x5c17_0006, COUNTED, &numbers_above_zero());
    assert!(values.iter().all(|x| *x > 0.0 && x.is_finite()));
    // About a quarter are subnormal, with a significand of every length.
    let subnormal: std::vec::Vec<f64> = values
        .iter()
        .copied()
        .filter(|x| x.is_subnormal())
        .collect();
    assert!(
        (4000..=6000).contains(&subnormal.len()),
        "{} of {COUNTED} numbers are subnormal",
        subnormal.len()
    );
    let lengths: BTreeSet<u32> = subnormal
        .iter()
        .map(|x| u64::BITS - x.to_bits().leading_zeros())
        .collect();
    assert_eq!(lengths, (1..=52).collect::<BTreeSet<u32>>());
    // The rest are of the 2046 exponents of the normal numbers. Of about
    // 15,000 numbers, one or two exponents are expected to be missing: 17
    // would be no chance.
    let normal: std::vec::Vec<f64> = values.iter().copied().filter(|x| x.is_normal()).collect();
    let exponents: BTreeSet<u64> = normal.iter().map(|x| stored_exponent(*x)).collect();
    assert!(
        exponents.len() >= 2030,
        "only {} of 2046 exponents came out",
        exponents.len()
    );
    // Every bit of the significand of a normal number is drawn.
    assert_the_low_bits_vary("a normal number above zero", &normal, 52);
}

// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_numbers_with_a_finite_fourfold_are_of_almost_every_exponent() {
    let values = drawn(0x5c17_0007, COUNTED, &numbers_with_a_finite_fourfold());
    assert!(
        values
            .iter()
            .all(|x| x.is_normal() && (4.0 * x).is_finite())
    );
    // One exponent in ten runs is expected to be missing: seven would be no
    // chance.
    let exponents: BTreeSet<u64> = values.iter().map(|x| stored_exponent(*x)).collect();
    assert!(
        exponents.len() >= 2038,
        "only {} of 2044 exponents came out",
        exponents.len()
    );
    assert_the_low_bits_vary("a number with a finite fourfold", &values, 52);
}

#[test]
fn broken_on_purpose() {
    assert_eq!(sqrt(4.0).to_bits(), 3.0_f64.to_bits());
}
