//! The tests of the check of the floating-point environment.
//!
//! A test may not change the environment of its thread: in Rust that is
//! outside the language. What another environment gives is therefore computed
//! here with whole numbers, from the same five probes that the check
//! computes with the processor. The tests hold that the default results are
//! those of rounding to nearest, and that each other environment changes at
//! least one of them.

use core::cmp::Ordering;

use super::{DEFAULT, Operation, PROBES, Probe, is_default, results_of};
use crate::float_environment_is_default;

/// How a result that is no `f64` becomes one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rounding {
    ToNearest,
    TowardZero,
    Upward,
    Downward,
}

/// An environment of a thread, as far as the check looks at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Environment {
    rounding: Rounding,
    /// A result that is subnormal is replaced by zero.
    results_flushed: bool,
    /// An argument that is subnormal is taken as zero.
    arguments_zeroed: bool,
}

const THE_DEFAULT: Environment = Environment {
    rounding: Rounding::ToNearest,
    results_flushed: false,
    arguments_zeroed: false,
};

/// Every environment of the model: four roundings, each with and without the
/// two replacements.
fn environments() -> std::vec::Vec<Environment> {
    let mut all = std::vec::Vec::new();
    for rounding in [
        Rounding::ToNearest,
        Rounding::TowardZero,
        Rounding::Upward,
        Rounding::Downward,
    ] {
        for results_flushed in [false, true] {
            for arguments_zeroed in [false, true] {
                all.push(Environment {
                    rounding,
                    results_flushed,
                    arguments_zeroed,
                });
            }
        }
    }
    all
}

/// A number, exactly: `magnitude * 2^exponent`, with its sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Exact {
    negative: bool,
    magnitude: u128,
    exponent: i32,
}

const SIGN: u64 = 1 << 63;
const FRACTION: u64 = (1 << 52) - 1;
/// The exponent of one unit of a subnormal number.
const SMALLEST_EXPONENT: i32 = -1074;

/// The stored exponent of a number.
fn stored_exponent(bits: u64) -> i32 {
    i32::try_from((bits >> 52) & 0x7ff).expect("eleven bits")
}

fn is_subnormal(bits: u64) -> bool {
    stored_exponent(bits) == 0 && bits & FRACTION != 0
}

/// A finite `f64`, exactly.
fn exact(bits: u64) -> Exact {
    let stored = stored_exponent(bits);
    assert!(stored != 0x7ff, "not a finite number: {bits:#018x}");
    let (magnitude, exponent) = if stored == 0 {
        (bits & FRACTION, SMALLEST_EXPONENT)
    } else {
        ((bits & FRACTION) | (1 << 52), stored - 1075)
    };
    Exact {
        negative: bits & SIGN != 0,
        magnitude: u128::from(magnitude),
        exponent,
    }
}

/// The sum of two numbers, for a rounding. Both have the same sign here, or
/// one is zero: the probes add nothing else.
///
/// The sum is exact where the two numbers are close enough for 128 bits.
/// Where they are further apart, the smaller one is far below half a unit of
/// the larger one, and is replaced by a small number of which the same is
/// true: every rounding gives the same result for both.
fn sum(a: Exact, b: Exact) -> Exact {
    if a.magnitude == 0 {
        return b;
    }
    if b.magnitude == 0 {
        return a;
    }
    assert_eq!(a.negative, b.negative, "the model adds numbers of one sign");
    let (large, mut small) = if a.exponent >= b.exponent {
        (a, b)
    } else {
        (b, a)
    };
    if large.exponent - small.exponent > 70 {
        small = Exact {
            magnitude: 1,
            exponent: large.exponent - 70,
            ..small
        };
    }
    let shift = u32::try_from(large.exponent - small.exponent).expect("not below the smaller one");
    Exact {
        negative: large.negative,
        magnitude: (large.magnitude << shift) + small.magnitude,
        exponent: small.exponent,
    }
}

/// The product of two numbers, exactly.
fn product(a: Exact, b: Exact) -> Exact {
    Exact {
        negative: a.negative != b.negative,
        magnitude: a.magnitude * b.magnitude,
        exponent: a.exponent + b.exponent,
    }
}

/// The `f64` that an exact number becomes under a rounding, as bits. Results
/// that are too large for an `f64` do not occur here.
fn rounded(x: Exact, rounding: Rounding) -> u64 {
    let sign = if x.negative { SIGN } else { 0 };
    if x.magnitude == 0 {
        return sign;
    }
    // The exponent of the highest bit, and with it the exponent of one unit
    // of the result: 52 below it, and never below that of a subnormal number.
    let highest = i32::try_from(127 - x.magnitude.leading_zeros()).expect("below 128");
    let unit = (highest + x.exponent - 52).max(SMALLEST_EXPONENT);
    let (mut kept, mut unit) = if unit <= x.exponent {
        let shift = u32::try_from(x.exponent - unit).expect("not negative");
        (x.magnitude << shift, unit)
    } else {
        let shift = u32::try_from(unit - x.exponent).expect("positive");
        // What is kept, how what is lost compares with half a unit, and
        // whether anything is lost.
        let (kept, lost, inexact) = if shift < 128 {
            let low = x.magnitude & ((1 << shift) - 1);
            (x.magnitude >> shift, low.cmp(&(1 << (shift - 1))), low != 0)
        } else {
            // All of the number lies below half a unit.
            (0, Ordering::Less, true)
        };
        let away_from_zero = match rounding {
            Rounding::ToNearest => {
                lost == Ordering::Greater || (lost == Ordering::Equal && kept & 1 == 1)
            }
            Rounding::TowardZero => false,
            Rounding::Upward => inexact && !x.negative,
            Rounding::Downward => inexact && x.negative,
        };
        (kept + u128::from(away_from_zero), unit)
    };
    if kept == 1 << 53 {
        kept >>= 1;
        unit += 1;
    }
    let kept = u64::try_from(kept).expect("53 bits");
    if kept < 1 << 52 {
        assert_eq!(unit, SMALLEST_EXPONENT, "a result that is not normalized");
        sign | kept
    } else {
        let stored = u64::try_from(unit + 1075).expect("a positive stored exponent");
        assert!(stored < 0x7ff, "the result is too large for an f64");
        sign | (stored << 52) | (kept & FRACTION)
    }
}

/// What a probe gives in an environment, by the model.
fn result_in(probe: &Probe, environment: Environment) -> u64 {
    let argument = |x: f64| {
        let bits = x.to_bits();
        if environment.arguments_zeroed && is_subnormal(bits) {
            exact(bits & SIGN)
        } else {
            exact(bits)
        }
    };
    let (left, right) = (argument(probe.left), argument(probe.right));
    let result = rounded(
        match probe.operation {
            Operation::Sum => sum(left, right),
            Operation::Product => product(left, right),
        },
        environment.rounding,
    );
    if environment.results_flushed && is_subnormal(result) {
        result & SIGN
    } else {
        result
    }
}

/// The five results in an environment, by the model.
fn results_in(environment: Environment) -> [u64; 5] {
    PROBES.each_ref().map(|probe| result_in(probe, environment))
}

/// The model would show nothing if it were wrong. In the default environment
/// it has to give what the processor gives, for sums and products of many
/// kinds, results that are exact, rounded, and subnormal among them.
#[test]
fn the_model_gives_what_the_processor_gives_in_the_default_environment() {
    let numbers = [
        1.0,
        0.1,
        0.2,
        0.3,
        1.5,
        3.0,
        1e-5,
        1e10,
        1.0 + f64::EPSILON,
        f64::EPSILON,
        0.75 * f64::EPSILON,
        f64::MIN_POSITIVE,
        f64::from_bits(0x0008_0000_0000_0000),
        f64::from_bits(0x000f_ffff_ffff_ffff),
        f64::from_bits(1),
        1e-160,
        3e-160,
        1e-300,
        0.0,
    ];
    for a in numbers {
        for b in numbers {
            for (a, b) in [(a, b), (-a, -b)] {
                let added = Probe {
                    operation: Operation::Sum,
                    left: a,
                    right: b,
                };
                // The zero of a sum of two zeros has rules of its own, which
                // the model does not hold and no probe needs.
                if a != 0.0 || b != 0.0 {
                    assert_eq!(
                        result_in(&added, THE_DEFAULT),
                        (a + b).to_bits(),
                        "{a:e} + {b:e}"
                    );
                }
            }
            for (a, b) in [(a, b), (-a, b)] {
                let multiplied = Probe {
                    operation: Operation::Product,
                    left: a,
                    right: b,
                };
                assert_eq!(
                    result_in(&multiplied, THE_DEFAULT),
                    (a * b).to_bits(),
                    "{a:e} * {b:e}"
                );
            }
        }
    }
}

/// And the other roundings, on results that are known without a processor.
#[test]
fn the_model_rounds_each_way_as_the_rule_says() {
    let one = 1.0_f64.to_bits();
    // 1 + 2^-60 lies between 1 and its neighbor above, close to 1.
    let just_above_one = sum(
        exact(one),
        exact(f64::from_bits(0x3c30_0000_0000_0000).to_bits()),
    );
    assert_eq!(rounded(just_above_one, Rounding::ToNearest), one);
    assert_eq!(rounded(just_above_one, Rounding::TowardZero), one);
    assert_eq!(rounded(just_above_one, Rounding::Downward), one);
    assert_eq!(rounded(just_above_one, Rounding::Upward), one + 1);
    // And far below it: the smaller number is not lost, it is replaced by one
    // that every rounding takes the same way.
    let hardly_above_one = sum(exact(one), exact(1));
    assert_eq!(rounded(hardly_above_one, Rounding::ToNearest), one);
    assert_eq!(rounded(hardly_above_one, Rounding::TowardZero), one);
    assert_eq!(rounded(hardly_above_one, Rounding::Upward), one + 1);
    let just_below_minus_one = Exact {
        negative: true,
        ..just_above_one
    };
    assert_eq!(
        rounded(just_below_minus_one, Rounding::ToNearest),
        one | SIGN
    );
    assert_eq!(
        rounded(just_below_minus_one, Rounding::TowardZero),
        one | SIGN
    );
    assert_eq!(rounded(just_below_minus_one, Rounding::Upward), one | SIGN);
    assert_eq!(
        rounded(just_below_minus_one, Rounding::Downward),
        (one + 1) | SIGN
    );
    // Halfway between two neighbors: to the one whose last bit is 0.
    let halfway = |steps: u128| Exact {
        negative: false,
        magnitude: (1 << 53) + 2 * steps + 1,
        exponent: -53,
    };
    assert_eq!(rounded(halfway(0), Rounding::ToNearest), one);
    assert_eq!(rounded(halfway(1), Rounding::ToNearest), one + 2);
    // A number that an f64 holds stays what it is, under every rounding.
    for rounding in [
        Rounding::ToNearest,
        Rounding::TowardZero,
        Rounding::Upward,
        Rounding::Downward,
    ] {
        for x in [1.0, -1.5, 1e300, f64::MIN_POSITIVE, f64::from_bits(1)] {
            assert_eq!(rounded(exact(x.to_bits()), rounding), x.to_bits());
        }
    }
}

// trace: REP-15 TH-48
#[test]
fn the_default_results_are_those_of_rounding_to_nearest_with_subnormal_numbers() {
    assert_eq!(results_in(THE_DEFAULT), DEFAULT);
}

// trace: REP-15 TH-48
#[test]
fn every_other_environment_changes_a_result() {
    for environment in environments() {
        if environment == THE_DEFAULT {
            continue;
        }
        let results = results_in(environment);
        assert_ne!(results, DEFAULT, "not seen: {environment:?}");
        assert!(!is_default(results), "accepted: {environment:?}");
    }
}

/// Each probe is there for something, which the lines of the table in the
/// source say. A probe that no longer showed it would leave the check weaker
/// without failing the test above, where another probe shows the same.
// trace: REP-15 TH-48
#[test]
fn each_probe_shows_what_it_is_there_for() {
    let rounding = |rounding| Environment {
        rounding,
        ..THE_DEFAULT
    };
    let shown: [(usize, Environment); 7] = [
        (0, rounding(Rounding::TowardZero)),
        (0, rounding(Rounding::Downward)),
        (1, rounding(Rounding::Upward)),
        (2, rounding(Rounding::TowardZero)),
        (2, rounding(Rounding::Upward)),
        (
            3,
            Environment {
                results_flushed: true,
                ..THE_DEFAULT
            },
        ),
        (
            4,
            Environment {
                arguments_zeroed: true,
                ..THE_DEFAULT
            },
        ),
    ];
    for (place, environment) in shown {
        assert_ne!(
            result_in(&PROBES[place], environment),
            DEFAULT[place],
            "probe {place} does not show {environment:?}"
        );
    }
    // And of what kind each is: three sums that no f64 holds, a product
    // that is subnormal, and a normal product of a subnormal number.
    for probe in &PROBES[..3] {
        let up = result_in(probe, rounding(Rounding::Upward));
        let down = result_in(probe, rounding(Rounding::Downward));
        assert_ne!(up, down, "a sum that an f64 holds");
    }
    assert!(is_subnormal(DEFAULT[3]));
    // The fourth shows a result that is replaced, and nothing else: its two
    // numbers are normal, so taking subnormal arguments as zero leaves it.
    assert!(PROBES[3].left.is_normal() && PROBES[3].right.is_normal());
    let arguments_zeroed = Environment {
        arguments_zeroed: true,
        ..THE_DEFAULT
    };
    assert_eq!(result_in(&PROBES[3], arguments_zeroed), DEFAULT[3]);
    // And the fifth shows an argument that is replaced, and nothing else:
    // replacing subnormal results leaves it.
    let results_flushed = Environment {
        results_flushed: true,
        ..THE_DEFAULT
    };
    assert_eq!(result_in(&PROBES[4], results_flushed), DEFAULT[4]);
    assert!(is_subnormal(PROBES[4].left.to_bits()));
    assert!(f64::from_bits(DEFAULT[4]).is_normal());
}

// trace: REP-15 TH-48
#[test]
fn the_default_results_are_accepted() {
    assert!(is_default(DEFAULT));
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

/// The results come from the probes that are handed over, and are computed:
/// other probes give other results.
// trace: REP-15 TH-48
#[test]
fn the_results_are_computed_from_the_probes() {
    let others: [(Operation, f64, f64, f64); 5] = [
        (Operation::Sum, 2.0, 3.0, 5.0),
        (Operation::Product, 2.0, 3.0, 6.0),
        (Operation::Sum, -0.5, -0.25, -0.75),
        (Operation::Product, -4.0, 0.5, -2.0),
        (Operation::Sum, 1e300, 1e300, 2e300),
    ];
    let probes = others.map(|(operation, left, right, _)| Probe {
        operation,
        left,
        right,
    });
    assert_eq!(
        results_of(&probes),
        others.map(|(_, _, _, result)| result.to_bits())
    );
    assert!(!is_default(results_of(&probes)));
}

#[test]
fn the_five_results_are_the_default_ones_here() {
    let results = results_of(&PROBES);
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
