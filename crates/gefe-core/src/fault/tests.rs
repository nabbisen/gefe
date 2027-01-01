use std::vec::Vec;

use super::{Fault, FaultCounts};

/// The kinds in the order in which they are declared.
const KINDS: [Fault; 5] = [
    Fault::Mapping,
    Fault::Undefined,
    Fault::Budget,
    Fault::Limit,
    Fault::Infeasible,
];

fn counts(mapping: u64, undefined: u64, budget: u64, limit: u64, infeasible: u64) -> FaultCounts {
    FaultCounts {
        mapping,
        undefined,
        budget,
        limit,
        infeasible,
    }
}

// trace: SAF-19
#[test]
fn each_kind_has_its_identifier_in_lower_case() {
    let identifiers: Vec<&str> = KINDS.iter().map(|fault| fault.as_str()).collect();
    assert_eq!(
        identifiers,
        ["mapping", "undefined", "budget", "limit", "infeasible"]
    );
    for identifier in identifiers {
        assert!(
            identifier
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'_'),
            "{identifier}"
        );
    }
}

#[test]
fn the_list_of_the_kinds_is_in_the_order_of_their_declaration() {
    let places: Vec<usize> = KINDS.iter().map(|fault| *fault as usize).collect();
    assert_eq!(places, [0, 1, 2, 3, 4]);
}

// trace: ENG-12 SAF-19
#[test]
fn each_kind_has_its_own_count() {
    let counted = counts(1, 20, 300, 4_000, 50_000);
    assert_eq!(counted.get(Fault::Mapping), 1);
    assert_eq!(counted.get(Fault::Undefined), 20);
    assert_eq!(counted.get(Fault::Budget), 300);
    assert_eq!(counted.get(Fault::Limit), 4_000);
    assert_eq!(counted.get(Fault::Infeasible), 50_000);
}

// trace: ENG-12
#[test]
fn the_total_is_the_sum_of_the_kinds() {
    assert_eq!(counts(0, 0, 0, 0, 0).total(), 0);
    assert_eq!(counts(1, 20, 300, 4_000, 50_000).total(), 54_321);
    assert_eq!(counts(0, 0, 7, 0, 0).total(), 7);
    // As large as the sum of a batch can be.
    assert_eq!(counts(u64::MAX - 4, 1, 1, 1, 1).total(), u64::MAX);
}

// trace: ENG-12
#[test]
fn the_kinds_are_iterated_in_the_order_of_their_declaration_with_the_empty_ones() {
    let counted = counts(1, 0, 300, 0, 50_000);
    let listed: Vec<(Fault, u64)> = counted.iter().collect();
    assert_eq!(listed.len(), KINDS.len());
    for ((fault, count), kind) in listed.iter().zip(KINDS) {
        assert_eq!(*fault, kind);
        assert_eq!(*count, counted.get(kind));
    }
    assert_eq!(
        counted.iter().map(|(_, count)| count).sum::<u64>(),
        counted.total()
    );
}

#[test]
fn two_counts_are_equal_when_every_kind_is() {
    assert_eq!(counts(1, 2, 3, 4, 5), counts(1, 2, 3, 4, 5).clone());
    assert_ne!(counts(1, 2, 3, 4, 5), counts(1, 2, 3, 4, 6));
    assert_ne!(counts(1, 2, 3, 4, 5), counts(2, 1, 3, 4, 5));
}

/// The counts with `number` candidates of `kind`, and none of another.
fn only(kind: Fault, number: u64) -> FaultCounts {
    let of = |fault: Fault| if fault == kind { number } else { 0 };
    counts(
        of(Fault::Mapping),
        of(Fault::Undefined),
        of(Fault::Budget),
        of(Fault::Limit),
        of(Fault::Infeasible),
    )
}

// trace: ENG-12
#[test]
fn a_sum_has_for_each_kind_the_sum_of_the_two_counts() {
    let one = counts(1, 20, 300, 4_000, 50_000);
    let other = counts(600_000, 7_000_000, 80_000_000, 900_000_000, 3);
    let sum = counts(600_001, 7_000_020, 80_000_300, 900_004_000, 50_003);
    assert_eq!(one.checked_add(&other), Some(sum.clone()));
    assert_eq!(other.checked_add(&one), Some(sum));
    // Neither value is changed by the call.
    assert_eq!(one, counts(1, 20, 300, 4_000, 50_000));
    assert_eq!(
        other,
        counts(600_000, 7_000_000, 80_000_000, 900_000_000, 3)
    );
}

// trace: ENG-12
#[test]
fn zero_is_every_kind_at_zero_and_adds_nothing_on_either_side() {
    let zero = FaultCounts::zero();
    assert_eq!(zero, counts(0, 0, 0, 0, 0));
    for value in [
        counts(0, 0, 0, 0, 0),
        counts(1, 20, 300, 4_000, 50_000),
        counts(u64::MAX, 0, 0, 0, 0),
    ] {
        assert_eq!(value.checked_add(&zero), Some(value.clone()));
        assert_eq!(zero.checked_add(&value), Some(value.clone()));
    }
}

// trace: ENG-12
#[test]
fn a_count_at_the_largest_number_takes_a_zero_and_not_a_one_for_each_kind() {
    for kind in KINDS {
        let full = only(kind, u64::MAX);
        let sum = full.checked_add(&only(kind, 0));
        assert_eq!(sum, Some(only(kind, u64::MAX)), "{kind:?}");
        assert_eq!(sum.map(|sum| sum.total()), Some(u64::MAX), "{kind:?}");
        assert_eq!(full.checked_add(&only(kind, 1)), None, "{kind:?}");
        assert_eq!(only(kind, 1).checked_add(&full), None, "{kind:?}");
    }
}

// trace: ENG-12
#[test]
fn a_sum_whose_kinds_fit_and_whose_total_does_not_is_none() {
    // The total of this sum is the largest number, which fits.
    let nearly = counts(u64::MAX - 4, 0, 0, 0, 0);
    let sum = nearly.checked_add(&counts(0, 1, 1, 1, 1));
    assert_eq!(sum, Some(counts(u64::MAX - 4, 1, 1, 1, 1)));
    assert_eq!(sum.map(|sum| sum.total()), Some(u64::MAX));
    // One more of any kind is one too many, though that kind fits by itself.
    let full = counts(u64::MAX - 4, 1, 1, 1, 1);
    for kind in KINDS {
        assert_eq!(full.checked_add(&only(kind, 1)), None, "{kind:?}");
    }
    // Two kinds, each of more than half of the range.
    let half = u64::MAX / 2 + 1;
    let two = only(Fault::Budget, half).checked_add(&only(Fault::Limit, half));
    assert_eq!(two, None);
}
