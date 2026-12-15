use super::{DEFAULT, five_results, is_default};
use crate::float_environment_is_default;

/// For each of the five results, what another environment gives in its
/// place, and the name of that environment.
const OTHERS: [(usize, u64, &str); 6] = [
    (0, 0x3ff0_0000_0000_0000, "rounding toward zero or downward"),
    (1, 0x3ff0_0000_0000_0001, "rounding upward"),
    (2, 0xbff0_0000_0000_0000, "rounding toward zero or upward"),
    (
        3,
        0x0000_0000_0000_0000,
        "a subnormal result replaced by zero",
    ),
    (
        4,
        0x0000_0000_0000_0000,
        "a subnormal argument taken as zero",
    ),
    (
        4,
        0x8000_0000_0000_0000,
        "a subnormal argument taken as zero, with a sign",
    ),
];

// trace: REP-15 TH-48
#[test]
fn the_default_results_are_accepted() {
    assert!(is_default(DEFAULT));
}

// trace: REP-15 TH-48
#[test]
fn one_other_result_is_refused_at_each_place() {
    for (place, other, environment) in OTHERS {
        let mut results = DEFAULT;
        assert_ne!(
            results[place], other,
            "{environment}: the table repeats the default"
        );
        results[place] = other;
        assert!(!is_default(results), "accepted, with {environment}");
    }
}

// trace: REP-15 TH-48
#[test]
fn any_single_changed_bit_is_refused() {
    for place in 0..DEFAULT.len() {
        for bit in 0..u64::BITS {
            let mut results = DEFAULT;
            results[place] ^= 1 << bit;
            assert!(
                !is_default(results),
                "accepted, with bit {bit} of result {place} changed"
            );
        }
    }
}

/// The table above says what the other environments give. This test holds
/// that it is true of each computation, with integers in the place of the
/// processor: the exact sum or product is known, and each rounding of it.
#[test]
fn the_default_results_are_those_of_rounding_to_nearest() {
    // 1 + 3/4 of a step lies between 1 and 1 + step, nearer to the upper one.
    let one = 1.0_f64.to_bits();
    assert_eq!(DEFAULT[0], one + 1);
    // 1 + 1/4 of a step lies nearer to 1.
    assert_eq!(DEFAULT[1], one);
    // The mirror image of the first.
    assert_eq!(DEFAULT[2], (one + 1) | (1 << 63));
    // Half of the smallest normal number: exact, and subnormal.
    assert_eq!(DEFAULT[3], f64::MIN_POSITIVE.to_bits() >> 1);
    assert!(f64::from_bits(DEFAULT[3]).is_subnormal());
    // Four times that: exact, and normal.
    assert_eq!(DEFAULT[4], (f64::MIN_POSITIVE * 2.0).to_bits());
    assert!(f64::from_bits(DEFAULT[4]).is_normal());
}

#[test]
fn the_five_results_are_the_default_ones_here() {
    let results = five_results();
    for (place, (result, default)) in results.into_iter().zip(DEFAULT).enumerate() {
        assert_eq!(
            result, default,
            "result {place}: {result:#018x}, and not {default:#018x}"
        );
    }
}

// The gates run every test in a debug and in a release build.
// trace: REP-15 TH-48
#[test]
fn the_check_passes_here() {
    assert!(float_environment_is_default());
}
