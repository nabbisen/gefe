use std::cell::RefCell;
use std::collections::BTreeMap;

use super::{
    ABOVE_ONE, BELOW_ONE, LARGEST_SUBNORMAL, SMALLEST_SUBNORMAL, SPECIAL, agrees, arguments,
    power_of_two,
};
use crate::property_config::check;

#[test]
fn a_number_agrees_with_the_same_bits_only() {
    assert!(agrees(1.5, 1.5));
    assert!(!agrees(1.5, f64::from_bits(1.5_f64.to_bits() + 1)));
    assert!(agrees(f64::INFINITY, f64::INFINITY));
    assert!(!agrees(f64::INFINITY, f64::NEG_INFINITY));
    assert!(!agrees(f64::MAX, f64::INFINITY));
}

#[test]
fn the_two_zeros_do_not_agree() {
    assert!(agrees(0.0, 0.0));
    assert!(agrees(-0.0, -0.0));
    assert!(!agrees(0.0, -0.0));
    assert!(!agrees(-0.0, 0.0));
}

#[test]
fn a_nan_agrees_with_every_nan_and_with_nothing_else() {
    let quiet = f64::NAN;
    let negative = -f64::NAN;
    let with_payload = f64::from_bits(0x7ff8_0000_0000_beef);
    for result in [quiet, negative, with_payload] {
        for reference in [quiet, negative, with_payload] {
            assert!(agrees(result, reference));
        }
    }
    for number in [0.0, -0.0, 1.0, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!agrees(number, quiet), "{number} agreed with a NaN");
        assert!(!agrees(quiet, number), "a NaN agreed with {number}");
    }
}

#[test]
fn the_table_holds_what_it_names() {
    assert!(SMALLEST_SUBNORMAL > 0.0 && SMALLEST_SUBNORMAL.is_subnormal());
    assert_eq!(SMALLEST_SUBNORMAL.to_bits() - 1, 0.0_f64.to_bits());
    assert!(LARGEST_SUBNORMAL.is_subnormal());
    assert_eq!(LARGEST_SUBNORMAL.to_bits() + 1, f64::MIN_POSITIVE.to_bits());
    assert!(BELOW_ONE < 1.0 && BELOW_ONE.to_bits() + 1 == 1.0_f64.to_bits());
    assert!(ABOVE_ONE > 1.0 && ABOVE_ONE.to_bits() - 1 == 1.0_f64.to_bits());
    let mut bits: std::vec::Vec<u64> = SPECIAL.iter().map(|x| x.to_bits()).collect();
    bits.sort_unstable();
    bits.dedup();
    assert_eq!(
        bits.len(),
        SPECIAL.len(),
        "a value stands twice in the table"
    );
}

#[test]
fn a_power_of_two_is_that_power() {
    assert_eq!(power_of_two(0).to_bits(), 1.0_f64.to_bits());
    assert_eq!(power_of_two(1).to_bits(), 2.0_f64.to_bits());
    assert_eq!(power_of_two(-1).to_bits(), 0.5_f64.to_bits());
    assert_eq!(power_of_two(1023).to_bits(), 0x7fe0_0000_0000_0000);
    assert_eq!(power_of_two(-1022).to_bits(), f64::MIN_POSITIVE.to_bits());
    assert_eq!(
        power_of_two(-1023).to_bits(),
        f64::MIN_POSITIVE.to_bits() >> 1
    );
    assert_eq!(power_of_two(-1074).to_bits(), SMALLEST_SUBNORMAL.to_bits());
    // Each is twice the one before it.
    for exponent in -1073..=1023 {
        let lower = power_of_two(exponent - 1);
        assert_eq!(
            (lower + lower).to_bits(),
            power_of_two(exponent).to_bits(),
            "2^{exponent}"
        );
    }
}

/// The number of generated arguments that the count below is taken of.
const COUNTED: u32 = 20_000;

/// A kind of argument: its name, and whether a number is of it.
type Kind = (&'static str, fn(f64) -> bool);

/// The kinds of argument that have to come out.
const KINDS: [Kind; 16] = [
    ("positive zero", |x| x.to_bits() == 0.0_f64.to_bits()),
    ("negative zero", |x| x.to_bits() == (-0.0_f64).to_bits()),
    ("the smallest magnitude, above zero", |x| {
        x.to_bits() == SMALLEST_SUBNORMAL.to_bits()
    }),
    ("the smallest magnitude, below zero", |x| {
        x.to_bits() == (-SMALLEST_SUBNORMAL).to_bits()
    }),
    ("the largest magnitude, above zero", |x| {
        x.to_bits() == f64::MAX.to_bits()
    }),
    ("the largest magnitude, below zero", |x| {
        x.to_bits() == f64::MIN.to_bits()
    }),
    ("positive infinity", |x| {
        x.to_bits() == f64::INFINITY.to_bits()
    }),
    ("negative infinity", |x| {
        x.to_bits() == f64::NEG_INFINITY.to_bits()
    }),
    ("a NaN", f64::is_nan),
    ("a subnormal number", f64::is_subnormal),
    ("the smallest normal number", |x| {
        x.to_bits() == f64::MIN_POSITIVE.to_bits()
    }),
    ("1", |x| x.to_bits() == 1.0_f64.to_bits()),
    ("the neighbor of 1 below it", |x| {
        x.to_bits() == BELOW_ONE.to_bits()
    }),
    ("the neighbor of 1 above it", |x| {
        x.to_bits() == ABOVE_ONE.to_bits()
    }),
    ("a number below zero", |x| x < 0.0),
    ("a normal number above zero", |x| x > 0.0 && x.is_normal()),
];

// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_generated_arguments_hold_every_kind_that_matters() {
    let counts = RefCell::new(BTreeMap::new());
    check(0x6e0e_0001, COUNTED, &arguments(), |x| {
        for (kind, holds) in KINDS {
            if holds(x) {
                *counts.borrow_mut().entry(kind).or_insert(0_u32) += 1;
            }
        }
        Ok(())
    });
    let counts = counts.into_inner();
    for (kind, _) in KINDS {
        assert!(
            counts.contains_key(kind),
            "of {COUNTED} generated arguments, none is {kind}"
        );
    }
}

// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_generated_arguments_spread_over_the_exponents() {
    // The stored exponent of an f64 has 2048 values.
    let seen = RefCell::new(std::collections::BTreeSet::new());
    check(0x6e0e_0002, COUNTED, &arguments(), |x| {
        seen.borrow_mut().insert((x.to_bits() >> 52) & 0x7ff);
        Ok(())
    });
    let seen = seen.into_inner().len();
    assert!(
        seen >= 1900,
        "only {seen} of 2048 exponents came out of {COUNTED} arguments"
    );
}
