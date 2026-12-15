use proptest::prelude::{Strategy, prop_assert};

use super::sqrt;
use crate::property_config::check;
use crate::reference::{SPECIAL, agrees, arguments, difference, power_of_two};

/// Fails unless `sqrt(x)` is what the reference `libm` returns.
fn assert_is_the_reference(x: f64) {
    let (result, reference) = (sqrt(x), libm::sqrt(x));
    assert!(
        agrees(result, reference),
        "{}",
        difference("sqrt", x, result, reference)
    );
}

/// How the root of a number from 1 up to 4 lies to the `f64` that is
/// returned for it. Decided with whole numbers, without a rounding.
#[derive(Debug, PartialEq, Eq)]
enum Root {
    /// The returned number is the root itself.
    Exact,
    /// The root lies above the returned number, by less than half a step.
    RoundedDown,
    /// The root lies below the returned number, by less than half a step.
    RoundedUp,
    /// The root is half a step or more away: the returned number is wrong.
    NotTheNearest,
}

/// Where the root of `x` lies to `root`, for both from 1 up to 4.
///
/// With `r` and `v` as the two numbers in steps of 2^-52, the root is nearest
/// to `r` when `(2r - 1)^2 < 4 * 2^52 * v < (2r + 1)^2`. Each side is below
/// 2^110, and is computed exactly in 128 bits. The root of a number with 53
/// bits never lies in the middle of two neighbors, so no tie has to be
/// decided.
fn where_the_root_lies(x: f64, root: f64) -> Root {
    assert!(
        (1.0..4.0).contains(&x) && (1.0..4.0).contains(&root),
        "not from 1 up to 4: {x}, {root}"
    );
    let steps = |value: f64| {
        let bits = value.to_bits();
        let significand = (bits & ((1 << 52) - 1)) | (1 << 52);
        // The stored exponent is that of 1, or that of 2.
        u128::from(if bits >> 52 == 1023 {
            significand
        } else {
            significand << 1
        })
    };
    let (r, v) = (steps(root), steps(x));
    let target = v << 54;
    if (2 * r) * (2 * r) == target {
        Root::Exact
    } else if (2 * r - 1) * (2 * r - 1) < target && target < (2 * r) * (2 * r) {
        Root::RoundedUp
    } else if (2 * r) * (2 * r) < target && target < (2 * r + 1) * (2 * r + 1) {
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

/// This test does not use the reference: a defect that the carried code
/// shares with its origin would pass every comparison with it.
// trace: REP-14 TH-43
#[test]
fn the_root_of_a_generated_number_is_the_nearest_number() {
    // Every number from 1 up to 4: the stored exponent of 1 or of 2, and any significand.
    let from_one_up_to_four = (1023_u64..=1024, 0_u64..(1 << 52))
        .prop_map(|(exponent, significand)| f64::from_bits((exponent << 52) | significand));
    check(0x5c17_0002, PROVED, &from_one_up_to_four, |x| {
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

/// Outside 1 to 4, a root is that of a number from 1 up to 4, times a power
/// of two: multiplying a number by 4 doubles its root, exactly.
// trace: REP-14 TH-43
#[test]
fn four_times_a_generated_number_has_twice_the_root() {
    let normal = (1_u64..=2044, 0_u64..(1 << 52))
        .prop_map(|(exponent, significand)| f64::from_bits((exponent << 52) | significand));
    check(0x5c17_0003, PROVED, &normal, |x| {
        let (small, large) = (sqrt(x), sqrt(4.0 * x));
        prop_assert!(
            (2.0 * small).to_bits() == large.to_bits(),
            "sqrt(4 * {x:e}) is not 2 * sqrt({x:e})"
        );
        Ok(())
    });
}
