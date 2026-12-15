use std::collections::BTreeSet;

use super::{
    ABOVE_ONE, BELOW_ONE, LARGEST_SUBNORMAL, SMALLEST_SUBNORMAL, SPECIAL, agrees, arguments,
    assert_the_low_bits_vary, drawn, power_of_two, stored_exponent,
};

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

/// The table, written a second time, by the bits of each value. A value
/// that is taken out of the table or replaced there fails here: the tests
/// that run over the table would not miss what it no longer holds.
#[test]
fn the_table_holds_every_special_value() {
    let expected: [u64; 23] = [
        0x0000_0000_0000_0000, // positive zero
        0x8000_0000_0000_0000, // negative zero
        0x7ff0_0000_0000_0000, // positive infinity
        0xfff0_0000_0000_0000, // negative infinity
        0x7ff8_0000_0000_0000, // the NaN of the language
        0x7ff0_0000_0000_0001, // the NaN next to positive infinity
        0xfff0_0000_0000_0001, // the NaN next to negative infinity
        0x7ff7_ffff_ffff_ffff, // the last signaling NaN
        0xfff7_ffff_ffff_ffff,
        0x7fff_ffff_ffff_ffff, // the last NaN
        0xffff_ffff_ffff_ffff,
        0x0000_0000_0000_0001, // the smallest subnormal number
        0x8000_0000_0000_0001,
        0x000f_ffff_ffff_ffff, // the largest subnormal number
        0x800f_ffff_ffff_ffff,
        0x0010_0000_0000_0000, // the smallest normal number
        0x8010_0000_0000_0000,
        0x7fef_ffff_ffff_ffff, // the largest number
        0xffef_ffff_ffff_ffff,
        0x3ff0_0000_0000_0000, // 1
        0xbff0_0000_0000_0000, // -1
        0x3fef_ffff_ffff_ffff, // the neighbor of 1 below it
        0x3ff0_0000_0000_0001, // the neighbor of 1 above it
    ];
    let table: std::vec::Vec<u64> = SPECIAL.iter().map(|x| x.to_bits()).collect();
    assert_eq!(table, expected);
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

/// The number of generated arguments that the counts below are taken of.
const COUNTED: u32 = 20_000;

/// How many steps `x` lies after `origin`, away from zero, in the order of
/// the bits.
fn steps_after(x: f64, origin: f64) -> u64 {
    x.to_bits().wrapping_sub(origin.to_bits())
}

/// How many steps `x` lies before `origin`, toward zero.
fn steps_before(x: f64, origin: f64) -> u64 {
    origin.to_bits().wrapping_sub(x.to_bits())
}

/// Whether `x` is one of the 4096 numbers that follow `origin` away from
/// zero, in the order of the bits.
fn follows(x: f64, origin: f64) -> bool {
    (1..=4096).contains(&steps_after(x, origin))
}

/// Whether `x` is one of the 4096 numbers before `origin`, toward zero.
fn precedes(x: f64, origin: f64) -> bool {
    (1..=4096).contains(&steps_before(x, origin))
}

/// Whether a number above zero is a power of two.
fn is_power_of_two(x: f64) -> bool {
    let fraction = x.to_bits() & ((1 << 52) - 1);
    x > 0.0
        && x.is_finite()
        && if x.is_subnormal() {
            fraction.count_ones() == 1
        } else {
            fraction == 0
        }
}

/// Whether `x` is the square of a whole number from 2^20 up to 2^27, by the
/// root that the reference returns.
fn is_a_large_square(x: f64) -> bool {
    let root = libm::sqrt(x);
    let exponent = stored_exponent(root);
    // A number from 2^20 up to 2^27 is whole when the bits below one are zero.
    (1043..1050).contains(&exponent)
        && root.to_bits() & ((1 << (1075 - exponent)) - 1) == 0
        && (root * root).to_bits() == x.to_bits()
}

/// The whole number that a large square is the square of.
fn root_of_a_large_square(x: f64) -> u64 {
    let root = libm::sqrt(x);
    let significand = (root.to_bits() & ((1 << 52) - 1)) | (1 << 52);
    significand >> (1075 - stored_exponent(root))
}

/// The place of a power of two among the 2098 of them, from the smallest on.
fn place_of_a_power_of_two(x: f64) -> u64 {
    if x.is_subnormal() {
        u64::from(x.to_bits().trailing_zeros())
    } else {
        stored_exponent(x) + 51
    }
}

/// Whether `x` has an exponent far from every number that an arm aims at,
/// and a significand that no power of two has.
fn is_of_a_middle_exponent(x: f64) -> bool {
    (100..=900).contains(&stored_exponent(x)) && x.to_bits() & ((1 << 52) - 1) != 0
}

/// Where a number lies among those of its kind: its place, counted from 0,
/// and the number of places.
type Place = (fn(f64) -> u64, u64);

/// A kind of argument: its name, whether a number is of it, how many of
/// [`COUNTED`] arguments are of it at least, and, for a kind that one arm
/// gives over a range, the place of a number in that range.
type Kind = (&'static str, fn(f64) -> bool, usize, Option<Place>);

/// The kinds of argument that have to come out, each with its share.
///
/// Each arm of the strategy has a kind that almost only that arm gives. The
/// least number is far below the share that the arm gives, so that a run
/// with another seed does not fail by chance, and far above what the other
/// arms give, so that an arm that is lost fails the test. The places are for
/// an arm that is narrowed: a test below holds that the numbers of a kind
/// lie in every quarter of its range.
const KINDS: [Kind; 15] = [
    // Every pattern of bits alike: about 1840 of each sign.
    (
        "a number above zero with a middle exponent",
        |x| x > 0.0 && is_of_a_middle_exponent(x),
        1400,
        Some((|x| stored_exponent(x) - 100, 801)),
    ),
    (
        "a number below zero with a middle exponent",
        |x| x < 0.0 && is_of_a_middle_exponent(x),
        1400,
        Some((|x| stored_exponent(x) - 100, 801)),
    ),
    // Up to 4096 steps from 1, on both sides: about 1175 on each.
    (
        "a number that follows 1",
        |x| follows(x, 1.0),
        900,
        Some((|x| steps_after(x, 1.0) - 1, 4096)),
    ),
    (
        "a number that precedes 1",
        |x| precedes(x, 1.0),
        900,
        Some((|x| steps_before(x, 1.0) - 1, 4096)),
    ),
    // Up to 4096 steps from zero: about 590 of each sign.
    (
        "a number that follows positive zero",
        |x| follows(x, 0.0),
        420,
        Some((|x| steps_after(x, 0.0) - 1, 4096)),
    ),
    (
        "a number that follows negative zero",
        |x| follows(x, -0.0),
        420,
        Some((|x| steps_after(x, -0.0) - 1, 4096)),
    ),
    // Up to 4096 steps from the smallest normal number: about 290 on each
    // side, of each sign.
    (
        "a number that follows the smallest normal number, above zero",
        |x| follows(x, f64::MIN_POSITIVE),
        180,
        Some((|x| steps_after(x, f64::MIN_POSITIVE) - 1, 4096)),
    ),
    (
        "a number that precedes the smallest normal number, above zero",
        |x| precedes(x, f64::MIN_POSITIVE),
        180,
        Some((|x| steps_before(x, f64::MIN_POSITIVE) - 1, 4096)),
    ),
    (
        "a number that follows the smallest normal number, below zero",
        |x| follows(x, -f64::MIN_POSITIVE),
        180,
        Some((|x| steps_after(x, -f64::MIN_POSITIVE) - 1, 4096)),
    ),
    (
        "a number that precedes the smallest normal number, below zero",
        |x| precedes(x, -f64::MIN_POSITIVE),
        180,
        Some((|x| steps_before(x, -f64::MIN_POSITIVE) - 1, 4096)),
    ),
    // Squares of whole numbers: about 1160, of roots from 2^20 up to the
    // largest one that the arm draws.
    (
        "the square of a large whole number",
        is_a_large_square,
        800,
        Some((
            |x| root_of_a_large_square(x) - (1 << 20),
            94_906_265 - (1 << 20) + 1,
        )),
    ),
    // Powers of two: about 1180 from their arm, and about 300 from the others.
    (
        "a power of two",
        is_power_of_two,
        1100,
        Some((place_of_a_power_of_two, 2098)),
    ),
    // The largest numbers: about 1180.
    (
        "a number that precedes the largest one",
        |x| precedes(x, f64::MAX),
        800,
        Some((|x| steps_before(x, f64::MAX) - 1, 4096)),
    ),
    // And what several arms give together.
    ("a NaN", f64::is_nan, 500, None),
    ("a subnormal number", f64::is_subnormal, 1800, None),
];

/// How often each value of the table comes out at least. The arm of the
/// table gives each about 100 times.
const OF_EACH_VALUE_OF_THE_TABLE: usize = 40;

// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_generated_arguments_hold_every_kind_with_its_share() {
    let values = drawn(0x6e0e_0001, COUNTED, &arguments());
    for (kind, holds, least, _) in KINDS {
        let count = values.iter().filter(|x| holds(**x)).count();
        assert!(
            count >= least,
            "of {COUNTED} generated arguments, {count} are {kind}, and at least {least} have to be"
        );
    }
}

/// An arm that is narrowed still gives its share, of fewer numbers. So the
/// numbers of a kind have to lie in every quarter of the range of the kind,
/// and have to be many different ones.
///
/// A quarter gets a quarter of what the arm gives, which is more than a
/// quarter of the least number. A tenth of the least number is asked for:
/// fewer would be no chance, and a range that is cut to less than about four
/// fifths leaves its last quarter below that. A cut that is smaller is not
/// seen here.
// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_generated_arguments_of_a_kind_spread_over_its_range() {
    let values = drawn(0x6e0e_0004, COUNTED, &arguments());
    for (kind, holds, least, place) in KINDS {
        let Some((place, places)) = place else {
            continue;
        };
        let of_the_kind: std::vec::Vec<f64> =
            values.iter().copied().filter(|x| holds(*x)).collect();
        for quarter in 0..4 {
            let count = of_the_kind
                .iter()
                .filter(|x| place(**x) * 4 / places == quarter)
                .count();
            assert!(
                count >= least / 10,
                "{kind}: {count} lie in quarter {quarter} of the range, and at least {} have to",
                least / 10
            );
        }
        let different: BTreeSet<u64> = of_the_kind.iter().map(|x| x.to_bits()).collect();
        assert!(
            different.len() >= least / 2,
            "{kind}: {} different numbers, and at least {} have to be",
            different.len(),
            least / 2
        );
    }
}

/// The arm of every pattern of bits draws every bit alike. The numbers with
/// a middle exponent and a significand that is not zero come from that arm
/// only.
// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_generated_arguments_of_every_pattern_vary_in_every_bit_of_the_significand() {
    let values: std::vec::Vec<f64> = drawn(0x6e0e_0005, COUNTED, &arguments())
        .into_iter()
        .filter(|x| is_of_a_middle_exponent(*x))
        .collect();
    assert_the_low_bits_vary("an argument with a middle exponent", &values, 52);
}

// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_generated_arguments_hold_every_value_of_the_table() {
    let values = drawn(0x6e0e_0003, COUNTED, &arguments());
    for special in SPECIAL {
        let count = values
            .iter()
            .filter(|x| x.to_bits() == special.to_bits())
            .count();
        assert!(
            count >= OF_EACH_VALUE_OF_THE_TABLE,
            "of {COUNTED} generated arguments, {count} are the value {:#018x} of the table",
            special.to_bits()
        );
    }
}

// trace: VER-20
#[cfg_attr(miri, ignore)]
#[test]
fn the_generated_arguments_spread_over_the_exponents() {
    // The stored exponent of an f64 has 2048 values.
    let seen: BTreeSet<u64> = drawn(0x6e0e_0002, COUNTED, &arguments())
        .into_iter()
        .map(stored_exponent)
        .collect();
    // About 12 of them are expected to be missing: 48 would be no chance.
    assert!(
        seen.len() >= 2000,
        "only {} of 2048 exponents came out of {COUNTED} arguments",
        seen.len()
    );
}

/// The kinds are decided by small functions of this file, which are tried on
/// values whose kind is known.
#[test]
fn the_kinds_are_decided_rightly() {
    let above_one = f64::from_bits(1.0_f64.to_bits() + 4096);
    assert!(follows(ABOVE_ONE, 1.0) && follows(above_one, 1.0));
    assert!(!follows(1.0, 1.0) && !follows(f64::from_bits(above_one.to_bits() + 1), 1.0));
    assert!(!follows(BELOW_ONE, 1.0) && precedes(BELOW_ONE, 1.0) && !precedes(ABOVE_ONE, 1.0));
    assert!(follows(SMALLEST_SUBNORMAL, 0.0) && !follows(SMALLEST_SUBNORMAL, -0.0));
    assert!(follows(-SMALLEST_SUBNORMAL, -0.0) && !follows(-SMALLEST_SUBNORMAL, 0.0));
    assert!(precedes(LARGEST_SUBNORMAL, f64::MIN_POSITIVE));
    assert!(precedes(-LARGEST_SUBNORMAL, -f64::MIN_POSITIVE));
    assert!(!precedes(f64::INFINITY, f64::MAX) && !precedes(f64::MAX, f64::MAX));

    for exponent in -1074..=1023 {
        assert!(is_power_of_two(power_of_two(exponent)), "2^{exponent}");
    }
    for other in [
        0.0,
        -1.0,
        -2.0,
        3.0,
        1.5,
        f64::INFINITY,
        f64::NAN,
        f64::from_bits(3),
    ] {
        assert!(!is_power_of_two(other), "{other}");
    }

    let large = 94_906_265.0_f64;
    assert!(is_a_large_square(large * large));
    assert!(is_a_large_square(1_048_576.0 * 1_048_576.0));
    assert!(is_a_large_square(1_048_577.0 * 1_048_577.0));
    // Below 2^20, a neighbor of a square, and a number that is no square.
    assert!(!is_a_large_square(1_048_575.0 * 1_048_575.0));
    assert!(!is_a_large_square(f64::from_bits(
        (large * large).to_bits() + 1
    )));
    assert!(!is_a_large_square(1e15) && !is_a_large_square(f64::NAN) && !is_a_large_square(-4.0));

    assert!(is_of_a_middle_exponent(1e-100) && is_of_a_middle_exponent(-1e-100));
    assert!(!is_of_a_middle_exponent(1.5) && !is_of_a_middle_exponent(power_of_two(-500)));
}
