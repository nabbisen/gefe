use super::Probability;
use crate::ConfigError;
use crate::property_config::check;

// trace: ENG-15
#[test]
fn a_chance_from_zero_to_one_is_accepted() {
    for value in [0.0, f64::MIN_POSITIVE, 5e-324, 0.25, 0.5, 0.999_999, 1.0] {
        let made = Probability::new(value).unwrap();
        assert_eq!(made.get().to_bits(), value.to_bits(), "{value}");
    }
}

// trace: ENG-15
#[test]
fn zero_and_one_are_chances() {
    assert_eq!(Probability::new(0.0), Ok(Probability::ZERO));
    assert_eq!(Probability::new(0.5), Ok(Probability::HALF));
    assert_eq!(Probability::new(1.0), Ok(Probability::ONE));
    assert_eq!(Probability::ZERO.get().to_bits(), 0.0_f64.to_bits());
    assert_eq!(Probability::HALF.get().to_bits(), 0.5_f64.to_bits());
    assert_eq!(Probability::ONE.get().to_bits(), 1.0_f64.to_bits());
}

// trace: ENG-15 SAF-22
#[test]
fn a_nan_and_an_infinity_are_refused_as_not_finite() {
    let with_payload = f64::from_bits(0x7ff8_0000_0000_beef);
    for value in [
        f64::NAN,
        -f64::NAN,
        with_payload,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(
            Probability::new(value),
            Err(ConfigError::not_finite("value")),
            "{value}"
        );
    }
}

// trace: ENG-15 SAF-22
#[test]
fn a_number_below_zero_or_above_one_is_refused_as_out_of_range() {
    let just_above_one = f64::from_bits(1.0_f64.to_bits() + 1);
    for value in [
        -5e-324,
        -0.25,
        -1.0,
        f64::MIN,
        just_above_one,
        1.5,
        25.0,
        f64::MAX,
    ] {
        assert_eq!(
            Probability::new(value),
            Err(ConfigError::out_of_range("value")),
            "{value}"
        );
    }
}

#[test]
fn a_zero_with_a_sign_is_the_chance_zero() {
    let made = Probability::new(-0.0).unwrap();
    assert_eq!(made.get().to_bits(), 0.0_f64.to_bits());
    assert_eq!(made, Probability::ZERO);
}

// trace: ENG-15
#[test]
fn every_number_is_accepted_as_it_is_or_refused() {
    check(0x9b0b_0001, 20_000, &proptest::num::f64::ANY, |value| {
        match Probability::new(value) {
            Ok(made) => {
                proptest::prop_assert!((0.0..=1.0).contains(&value));
                proptest::prop_assert!((0.0..=1.0).contains(&made.get()));
                // The value itself, but for the sign of a zero.
                proptest::prop_assert_eq!(made.get().to_bits(), (value + 0.0).to_bits());
            }
            Err(error) => {
                let expected = if value.is_finite() {
                    ConfigError::out_of_range("value")
                } else {
                    ConfigError::not_finite("value")
                };
                proptest::prop_assert_eq!(error, expected);
                proptest::prop_assert!(!(0.0..=1.0).contains(&value));
            }
        }
        Ok(())
    });
}

#[test]
fn a_chance_is_compared_like_its_number() {
    assert!(Probability::ZERO < Probability::HALF);
    assert!(Probability::HALF < Probability::ONE);
    assert_eq!(Probability::new(0.5).unwrap(), Probability::HALF);
    assert_ne!(Probability::ZERO, Probability::ONE);
}
