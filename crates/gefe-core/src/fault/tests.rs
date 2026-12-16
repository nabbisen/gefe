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
