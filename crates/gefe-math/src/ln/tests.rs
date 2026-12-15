use std::collections::BTreeSet;

use proptest::prelude::{Strategy, prop_assert};

use super::{LG1, LG2, LG3, LG4, LG5, LG6, LG7, LN2_HI, LN2_LO, ln};
use crate::property_config::check;
use crate::reference::{
    ABOVE_ONE, BELOW_ONE, SPECIAL, agrees, arguments, assert_the_low_bits_vary, difference, drawn,
    power_of_two, stored_exponent,
};

/// Fails unless `ln(x)` is what the reference `libm` returns.
fn assert_is_the_reference(x: f64) {
    let (result, reference) = (ln(x), libm::log(x));
    assert!(
        agrees(result, reference),
        "{}",
        difference("ln", x, result, reference)
    );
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
        -1e300,
        f64::MIN,
        f64::NEG_INFINITY,
    ] {
        assert!(
            libm::log(x).is_nan(),
            "the reference returns a number for {x}"
        );
        assert!(ln(x).is_nan(), "ln({x}) is {}", ln(x));
        assert_is_the_reference(x);
    }
}

// trace: REP-14 TH-43
#[test]
fn a_zero_of_either_sign_gives_negative_infinity() {
    for zero in [0.0, -0.0] {
        assert_is_the_reference(zero);
        assert_eq!(ln(zero).to_bits(), f64::NEG_INFINITY.to_bits());
    }
}

// trace: REP-14 TH-43
#[test]
fn one_gives_positive_zero() {
    assert_is_the_reference(1.0);
    assert_eq!(ln(1.0).to_bits(), 0.0_f64.to_bits());
}

// trace: REP-14 TH-43
#[test]
fn every_power_of_two_gives_the_bits_of_the_reference() {
    for exponent in -1074..=1023 {
        assert_is_the_reference(power_of_two(exponent));
    }
}

// trace: REP-14 TH-43
#[test]
fn two_gives_the_constant_of_the_language() {
    // A value that does not come from the reference.
    assert_eq!(ln(2.0).to_bits(), core::f64::consts::LN_2.to_bits());
}

// trace: REP-14 TH-43
#[test]
fn the_numbers_next_to_one_give_the_bits_of_the_reference() {
    let one = 1.0_f64.to_bits();
    for steps in 1..=2000 {
        assert_is_the_reference(f64::from_bits(one + steps));
        assert_is_the_reference(f64::from_bits(one - steps));
    }
    // On each side the sign of the result is that of the side.
    assert!(ln(ABOVE_ONE) > 0.0 && ln(BELOW_ONE) < 0.0);
}

/// The upper half of the bits of the number at which the method changes the
/// power of two that it takes out, for the numbers from one half up to 1.
/// The number lies a little below the square root of one half. The lower
/// half of its bits is zero.
const THE_CHANGE: u64 = 0x3fe6_a09e;

// trace: REP-14 TH-43
#[test]
fn the_numbers_where_the_method_changes_give_the_bits_of_the_reference() {
    // The same place in the numbers from one half up to 1, and from 1 up to 2.
    for upper in [THE_CHANGE, THE_CHANGE + 0x0010_0000] {
        let at = upper << 32;
        for steps in 0..=2000 {
            assert_is_the_reference(f64::from_bits(at + steps));
            assert_is_the_reference(f64::from_bits(at - steps));
        }
    }
    // It lies below the square root, and not at it.
    assert!(f64::from_bits(THE_CHANGE << 32) < core::f64::consts::FRAC_1_SQRT_2);
    assert!(f64::from_bits((THE_CHANGE + 1) << 32) > core::f64::consts::FRAC_1_SQRT_2);
}

/// Each constant of the method, with the decimal value that the origin
/// names for it. The carried code writes the bits; a decimal value is read
/// here as the nearest `f64`, which is how the origin's compiler reads it.
// trace: REP-14 TH-43
#[test]
fn every_constant_is_the_number_that_the_origin_names() {
    let named = [
        ("ln2_hi", LN2_HI, "6.93147180369123816490e-01"),
        ("ln2_lo", LN2_LO, "1.90821492927058770002e-10"),
        ("Lg1", LG1, "6.666666666666735130e-01"),
        ("Lg2", LG2, "3.999999999940941908e-01"),
        ("Lg3", LG3, "2.857142874366239149e-01"),
        ("Lg4", LG4, "2.222219843214978396e-01"),
        ("Lg5", LG5, "1.818357216161805012e-01"),
        ("Lg6", LG6, "1.531383769920937332e-01"),
        ("Lg7", LG7, "1.479819860511658591e-01"),
    ];
    for (name, carried, decimal) in named {
        let origin: f64 = decimal.parse().expect("a decimal number");
        assert_eq!(
            carried.to_bits(),
            origin.to_bits(),
            "{name}: {carried:e} is carried, and the origin names {decimal}"
        );
    }
}

/// Arguments at which a change to the method shows, and which generated
/// arguments seldom meet: one unit in the last place of a coefficient,
/// another order of the additions, another place for the change of the power
/// of two. Two reviewers found them by changing the code and looking for
/// the first argument that told the two apart.
///
/// The last five are there for changes that move fewer than one result in a
/// million from one half up to 2: three other orders of the additions, and
/// one unit more in `Lg3`, `Lg4` and `Lg5`. The million generated arguments
/// of the test below would not meet such a change.
const TELLING: [u64; 12] = [
    0x3fe5_6d81_e088_32cc,
    0x3ff6_ce79_89d6_c933,
    0x3ff6_a60d_eee1_4ec3,
    0x3ff6_3741_95f7_44a5,
    0x3fe6_a066_d6b6_c656,
    0x3ff6_a09d_cdeb_451d,
    0x3fe6_a09d_aeb3_ada1,
    0x3fe6_e9a3_7451_28cf,
    0x3fe7_0e4b_8fd3_4103,
    0x3fe7_3d8d_024b_ee4c,
    0x3fe6_f79e_a8eb_6ddf,
    0x3fe7_09a7_f0be_ddb8,
];

// trace: REP-14 TH-43
#[test]
fn the_arguments_that_tell_a_changed_method_apart_give_the_bits_of_the_reference() {
    for bits in TELLING {
        assert_is_the_reference(f64::from_bits(bits));
    }
}

// trace: REP-14 TH-43
#[test]
fn common_numbers_give_the_bits_of_the_reference() {
    for x in [
        0.1, 0.25, 0.5, 0.75, 1.5, 2.0, 3.0, 10.0, 100.0, 1e-10, 1e10, 1e-300, 1e300,
    ] {
        assert_is_the_reference(x);
    }
    assert_is_the_reference(core::f64::consts::E);
    assert_is_the_reference(core::f64::consts::PI);
}

/// The number of generated arguments that `ln` is compared with the
/// reference on.
const COMPARED: u32 = 200_000;

/// The number of arguments from one half up to 2.
const COMPARED_NEAR_ONE: u32 = 1_000_000;

/// The number of arguments next to the change of the method.
const COMPARED_AT_THE_CHANGE: u32 = 200_000;

/// Every number from one half up to 2: the stored exponent of one half or of
/// 1, and any significand.
///
/// This is where the last bits of the result come from the polynomial. Of a
/// number far from 1 the logarithm is large, and a change in the last bits
/// of the polynomial is rounded away: the arguments of every exponent do not
/// hold the coefficients.
fn from_one_half_up_to_two() -> impl Strategy<Value = f64> {
    (1022_u64..=1023, 0_u64..(1 << 52))
        .prop_map(|(exponent, significand)| f64::from_bits((exponent << 52) | significand))
}

/// Numbers of every exponent whose significand lies next to the change of
/// the method: the 20 upper bits of the significand are those of the change
/// or one below, and the 32 lower bits are any.
fn next_to_the_change() -> impl Strategy<Value = f64> {
    let upper = THE_CHANGE & 0x000f_ffff;
    (1_u64..=2046, upper - 1..=upper, 0_u64..(1 << 32)).prop_map(|(exponent, upper, lower)| {
        f64::from_bits((exponent << 52) | (upper << 32) | lower)
    })
}

// trace: REP-14 TH-43
#[test]
fn generated_arguments_give_the_bits_of_the_reference() {
    check(0x1097_0001, COMPARED, &arguments(), |x| {
        let (result, reference) = (ln(x), libm::log(x));
        prop_assert!(
            agrees(result, reference),
            "{}",
            difference("ln", x, result, reference)
        );
        Ok(())
    });
}

// trace: REP-14 TH-43
#[test]
fn generated_arguments_from_one_half_up_to_two_give_the_bits_of_the_reference() {
    check(
        0x1097_0002,
        COMPARED_NEAR_ONE,
        &from_one_half_up_to_two(),
        |x| {
            let (result, reference) = (ln(x), libm::log(x));
            prop_assert!(
                agrees(result, reference),
                "{}",
                difference("ln", x, result, reference)
            );
            Ok(())
        },
    );
}

// trace: REP-14 TH-43
#[test]
fn generated_arguments_next_to_the_change_give_the_bits_of_the_reference() {
    check(
        0x1097_0003,
        COMPARED_AT_THE_CHANGE,
        &next_to_the_change(),
        |x| {
            let (result, reference) = (ln(x), libm::log(x));
            prop_assert!(
                agrees(result, reference),
                "{}",
                difference("ln", x, result, reference)
            );
            Ok(())
        },
    );
}

/// The number of generated arguments that the counts below are taken of.
const COUNTED: u32 = 20_000;

// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_arguments_from_one_half_up_to_two_are_of_both_halves() {
    let values = drawn(0x1097_0004, COUNTED, &from_one_half_up_to_two());
    assert!(values.iter().all(|x| (0.5..2.0).contains(x)));
    let below_one = values.iter().filter(|x| **x < 1.0).count();
    // About half of them. Fewer than 8000 of 20,000 would be no chance.
    assert!(
        (8000..=12_000).contains(&below_one),
        "{below_one} of {COUNTED} arguments are below 1"
    );
    // On both sides of the change, in each half.
    for (from, to) in [(0.5, 0.707), (0.708, 1.0), (1.0, 1.414), (1.415, 2.0)] {
        let count = values.iter().filter(|x| (from..to).contains(*x)).count();
        assert!(count >= 3000, "{count} arguments from {from} up to {to}");
    }
    // Every bit of the significand is drawn.
    assert_the_low_bits_vary("an argument from one half up to 2", &values, 52);
}

// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_arguments_next_to_the_change_lie_on_both_sides_of_it_at_almost_every_exponent() {
    let values = drawn(0x1097_0005, COUNTED, &next_to_the_change());
    let change = THE_CHANGE & 0x000f_ffff;
    let upper = |x: f64| (x.to_bits() >> 32) & 0x000f_ffff;
    assert!(values.iter().all(|x| x.is_normal() && *x > 0.0));
    assert!(
        values
            .iter()
            .all(|x| upper(*x) == change || upper(*x) == change - 1)
    );
    let from_the_change_on = values.iter().filter(|x| upper(**x) == change).count();
    assert!(
        (8000..=12_000).contains(&from_the_change_on),
        "{from_the_change_on} of {COUNTED} arguments lie from the change on"
    );
    // Of 20,000 numbers of 2046 exponents, one exponent in ten runs is
    // expected to be missing: seven would be no chance.
    let exponents: BTreeSet<u64> = values.iter().map(|x| stored_exponent(*x)).collect();
    assert!(
        exponents.len() >= 2040,
        "only {} of 2046 exponents came out",
        exponents.len()
    );
    // Every bit below the 20 that the change fixes is drawn.
    assert_the_low_bits_vary("an argument next to the change", &values, 32);
}
