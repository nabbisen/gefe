use proptest::prelude::prop_assert;

use super::ln;
use crate::property_config::check;
use crate::reference::{
    ABOVE_ONE, BELOW_ONE, SPECIAL, agrees, arguments, difference, power_of_two,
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
    // And where the method changes: at the square root of one half, and of two.
    for near in [core::f64::consts::FRAC_1_SQRT_2, core::f64::consts::SQRT_2] {
        for steps in 0..=200 {
            assert_is_the_reference(f64::from_bits(near.to_bits() + steps));
            assert_is_the_reference(f64::from_bits(near.to_bits() - steps));
        }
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
