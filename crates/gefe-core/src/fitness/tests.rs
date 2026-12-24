use core::cmp::Ordering;
use std::vec::Vec;

use proptest::prelude::{Just, Strategy, prop_assert, prop_assert_eq};

use super::{Fitness, Form, Ties, better, rank_order};
use crate::generators::{entries, objectives, objectives_and_population, ties, value};
use crate::property_config::check;
use crate::{Direction, Evaluation, Fault, Id, MAX_OBJECTIVES, Objective, Objectives};

const CASES: u32 = 2_000;

/// The fitness with the given values, all finite.
fn fitness(values: &[f64]) -> Fitness {
    Fitness::new(values).unwrap()
}

/// The objectives with the given directions, the first the most important.
fn objectives_of(directions: &[Direction]) -> Objectives {
    let named = directions.iter().enumerate().map(|(at, direction)| {
        let name = std::format!("objective_{at}");
        match direction {
            Direction::Minimize => Objective::minimize(&name).unwrap(),
            Direction::Maximize => Objective::maximize(&name).unwrap(),
        }
    });
    Objectives::new(named.collect()).unwrap()
}

const MIN: Direction = Direction::Minimize;
const MAX: Direction = Direction::Maximize;

// ---------------------------------------------------------------------------
// A fitness

// trace: INV-02 ENG-11
#[test]
fn no_fitness_holds_a_value_that_is_not_finite_or_a_negative_zero() {
    let values = proptest::collection::vec(value(), 0..=4);
    check(0x0501_0001, 10_000, &values, |values| {
        let finite = values.iter().all(|value| value.is_finite());
        match Fitness::new(&values) {
            Err(fault) => {
                prop_assert!(!finite);
                prop_assert_eq!(fault, Fault::Undefined);
            }
            Ok(fitness) => {
                prop_assert!(finite);
                prop_assert_eq!(fitness.values().len(), values.len());
                for (held, given) in fitness.values().iter().zip(&values) {
                    prop_assert!(held.is_finite());
                    prop_assert!(held.to_bits() != (-0.0_f64).to_bits());
                    // The same number, and the same bits but for the sign of a zero.
                    let expected = if given.to_bits() == (-0.0_f64).to_bits() {
                        0.0_f64
                    } else {
                        *given
                    };
                    prop_assert_eq!(held.to_bits(), expected.to_bits());
                }
            }
        }
        Ok(())
    });
}

// trace: ENG-11 SAF-19
#[test]
fn a_value_that_is_not_finite_is_the_fault_undefined_wherever_it_stands() {
    let with_payload = f64::from_bits(0x7ff8_0000_0000_beef);
    for bad in [
        f64::NAN,
        -f64::NAN,
        with_payload,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(Fitness::new(&[bad]), Err(Fault::Undefined));
        assert_eq!(Fitness::new(&[bad, 1.0]), Err(Fault::Undefined));
        assert_eq!(Fitness::new(&[1.0, bad]), Err(Fault::Undefined));
        assert_eq!(Fitness::new(&[1.0, 2.0, bad, 3.0]), Err(Fault::Undefined));
    }
}

// trace: ENG-11
#[test]
fn a_negative_zero_becomes_a_positive_one() {
    for values in [&[-0.0][..], &[1.0, -0.0], &[-0.0, -0.0, 3.0]] {
        let made = fitness(values);
        for (held, given) in made.values().iter().zip(values) {
            assert!(held.is_sign_positive() || *given < 0.0, "{values:?}");
        }
    }
    assert_eq!(fitness(&[-0.0]).values()[0].to_bits(), 0.0_f64.to_bits());
    assert_eq!(fitness(&[-0.0]), fitness(&[0.0]));
    assert_eq!(fitness(&[5.0, -0.0]), fitness(&[5.0, 0.0]));
}

#[test]
fn the_ends_of_the_range_and_the_smallest_numbers_are_kept_as_they_are() {
    let values = [f64::MAX, f64::MIN, f64::MIN_POSITIVE, 5e-324, -5e-324, 0.1];
    let made = fitness(&values);
    for (held, given) in made.values().iter().zip(values) {
        assert_eq!(held.to_bits(), given.to_bits());
    }
}

// trace: SAF-22
#[test]
fn a_fitness_of_no_values_can_be_made_and_holds_none() {
    let none = fitness(&[]);
    assert!(none.values().is_empty());
    assert_eq!(none, fitness(&[]));
    assert_ne!(none, fitness(&[0.0]));
}

/// One value is held in place, so that the fitness of one objective needs
/// no allocation. Every other number of values is held in a slice.
#[test]
fn one_value_is_held_in_place_and_any_other_number_in_a_slice() {
    assert!(matches!(fitness(&[7.5]).0, Form::One(_)));
    assert!(matches!(fitness(&[]).0, Form::Other(_)));
    assert!(matches!(fitness(&[7.5, 1.0]).0, Form::Other(_)));
    assert!(matches!(
        fitness(&[1.0, 2.0, 3.0, 4.0, 5.0]).0,
        Form::Other(_)
    ));
    // So two fitnesses with the same values have the same form, and are equal.
    assert_eq!(fitness(&[7.5]), fitness(&[7.5]));
    assert_ne!(fitness(&[7.5]), fitness(&[7.5, 7.5]));
    assert_ne!(fitness(&[7.5]), fitness(&[7.25]));
    assert_eq!(fitness(&[1.0, 2.0]).clone(), fitness(&[1.0, 2.0]));
}

#[test]
fn a_fitness_is_printed_as_its_values_and_not_as_its_form() {
    assert_eq!(std::format!("{:?}", fitness(&[7.5])), "Fitness([7.5])");
    assert_eq!(
        std::format!("{:?}", fitness(&[1.0, -2.0])),
        "Fitness([1.0, -2.0])"
    );
    assert_eq!(std::format!("{:?}", fitness(&[])), "Fitness([])");
}

// ---------------------------------------------------------------------------
// The order

/// The order by its definition, written another way than the code: a key
/// for each entry, and the keys compared part by part. A value that is
/// maximized is negated, which the code does not do. It is the definition
/// for a fitness with one value for each objective, and for no other: a
/// list that is the beginning of another comes first here, which is not
/// the rule for a fitness of another width.
fn by_definition(
    objectives: &Objectives,
    ties: Ties,
    a: (Id, &Evaluation),
    b: (Id, &Evaluation),
) -> Ordering {
    let key = |evaluation: &Evaluation| -> (u8, Vec<f64>) {
        match evaluation {
            Err(_) => (1, Vec::new()),
            Ok(fitness) => {
                let signed = objectives
                    .iter()
                    .zip(fitness.values())
                    .map(|(objective, value)| match objective.direction() {
                        Direction::Minimize => *value,
                        Direction::Maximize => -*value,
                    });
                (0, signed.collect())
            }
        }
    };
    let (a_key, b_key) = (key(a.1), key(b.1));
    let ids = match ties {
        Ties::Older => a.0.get().cmp(&b.0.get()),
        Ties::Newer => b.0.get().cmp(&a.0.get()),
    };
    a_key
        .0
        .cmp(&b_key.0)
        .then(a_key.1.partial_cmp(&b_key.1).unwrap())
        .then(ids)
}

// trace: INV-01 ENG-11 TH-24
#[test]
fn the_order_of_the_individuals_of_a_run_is_total() {
    let cases = (objectives_and_population(), ties());
    check(
        0x0501_0011,
        CASES,
        &cases,
        |((objectives, population), ties)| {
            let order = |a: &(Id, Evaluation), b: &(Id, Evaluation)| {
                rank_order(&objectives, ties, (a.0, &a.1), (b.0, &b.1))
            };
            for a in &population {
                // An individual and itself.
                prop_assert_eq!(order(a, a), Ordering::Equal);
                for b in &population {
                    // Every two different individuals compare, and never as equal.
                    if a.0 != b.0 {
                        prop_assert!(order(a, b) != Ordering::Equal);
                    }
                    // Antisymmetric.
                    prop_assert_eq!(order(a, b), order(b, a).reverse());
                    // A valid one ranks before an invalid one.
                    if a.1.is_ok() && b.1.is_err() {
                        prop_assert_eq!(order(a, b), Ordering::Less);
                    }
                    // Transitive.
                    for c in &population {
                        if order(a, b) == Ordering::Less && order(b, c) == Ordering::Less {
                            prop_assert_eq!(order(a, c), Ordering::Less);
                        }
                    }
                }
            }
            Ok(())
        },
    );
}

// trace: INV-01 ENG-10 ENG-11
#[test]
fn the_order_is_the_one_of_its_definition() {
    let cases = (objectives_and_population(), ties());
    check(
        0x0501_0012,
        CASES,
        &cases,
        |((objectives, population), ties)| {
            for a in &population {
                for b in &population {
                    let (a, b) = ((a.0, &a.1), (b.0, &b.1));
                    prop_assert_eq!(
                        rank_order(&objectives, ties, a, b),
                        by_definition(&objectives, ties, a, b)
                    );
                }
            }
            Ok(())
        },
    );
}

// trace: INV-01 SAF-22
#[test]
fn the_order_is_total_for_whatever_it_is_given() {
    let cases = (objectives(), entries(), ties());
    check(0x0501_0013, CASES, &cases, |(objectives, entries, ties)| {
        let order = |a: &(Id, Evaluation), b: &(Id, Evaluation)| {
            rank_order(&objectives, ties, (a.0, &a.1), (b.0, &b.1))
        };
        for a in &entries {
            prop_assert_eq!(order(a, a), Ordering::Equal);
            for b in &entries {
                prop_assert_eq!(order(a, b), order(b, a).reverse());
                // Equal only with one identifier.
                if order(a, b) == Ordering::Equal {
                    prop_assert_eq!(a.0, b.0);
                }
                for c in &entries {
                    // Transitive, with the entries that rank equal among them.
                    if order(a, b) != Ordering::Greater && order(b, c) != Ordering::Greater {
                        prop_assert!(order(a, c) != Ordering::Greater);
                        if order(a, b) == Ordering::Less || order(b, c) == Ordering::Less {
                            prop_assert_eq!(order(a, c), Ordering::Less);
                        }
                    }
                }
            }
        }
        Ok(())
    });
}

// trace: INV-01 SAF-22
#[test]
fn a_sort_by_the_order_ends_in_the_order_for_whatever_it_is_given() {
    let cases = (objectives(), entries(), ties());
    check(
        0x0501_0014,
        CASES,
        &cases,
        |(objectives, mut entries, ties)| {
            let order = |a: &(Id, Evaluation), b: &(Id, Evaluation)| {
                rank_order(&objectives, ties, (a.0, &a.1), (b.0, &b.1))
            };
            entries.sort_by(order);
            for (at, a) in entries.iter().enumerate() {
                for b in &entries[at..] {
                    prop_assert!(order(a, b) != Ordering::Greater);
                }
            }
            Ok(())
        },
    );
}

/// How many generated lists make one long list. Under the interpreter it is
/// 10: with 20 this test was the longest there, and took more than half an
/// hour on a slow machine. Ten lists are 65 entries on average.
const LISTS_IN_A_LONG_ONE: usize = if cfg!(miri) { 10 } else { 20 };

/// Many entries, of which most share an identifier and many differ in their
/// width. With an order that is not total, the sort of the standard library
/// panics on such a list, or ends out of order.
// trace: INV-01 SAF-22
#[test]
fn a_long_list_of_entries_that_no_run_makes_is_sorted_into_the_order() {
    let lists = (
        objectives(),
        proptest::collection::vec(entries(), LISTS_IN_A_LONG_ONE),
        ties(),
    );
    check(0x0501_0015, 200, &lists, |(objectives, lists, ties)| {
        let mut entries: Vec<(Id, Evaluation)> = lists.into_iter().flatten().collect();
        let order = |a: &(Id, Evaluation), b: &(Id, Evaluation)| {
            rank_order(&objectives, ties, (a.0, &a.1), (b.0, &b.1))
        };
        entries.sort_by(order);
        for pair in entries.windows(2) {
            prop_assert!(order(&pair[0], &pair[1]) != Ordering::Greater);
        }
        Ok(())
    });
}

// trace: ENG-10 ENG-11
#[test]
fn the_first_objective_decides_and_a_later_one_only_breaks_an_exact_tie() {
    let ids = (Id::new(1), Id::new(2));
    // (directions, a, b, how a ranks against b)
    type Case<'a> = (&'a [Direction], &'a [f64], &'a [f64], Ordering);
    let cases: &[Case<'_>] = &[
        (&[MIN], &[1.0], &[2.0], Ordering::Less),
        (&[MIN], &[2.0], &[1.0], Ordering::Greater),
        (&[MAX], &[1.0], &[2.0], Ordering::Greater),
        (&[MAX], &[2.0], &[1.0], Ordering::Less),
        // The first objective decides whatever the second says.
        (&[MIN, MIN], &[1.0, 9.0], &[2.0, 0.0], Ordering::Less),
        (&[MIN, MAX], &[1.0, 0.0], &[2.0, 9.0], Ordering::Less),
        (&[MAX, MIN], &[1.0, 0.0], &[2.0, 9.0], Ordering::Greater),
        // An exact tie in the first: the second decides, in its own direction.
        (&[MIN, MIN], &[1.0, 3.0], &[1.0, 4.0], Ordering::Less),
        (&[MIN, MAX], &[1.0, 3.0], &[1.0, 4.0], Ordering::Greater),
        (
            &[MAX, MAX, MIN],
            &[1.0, 3.0, 5.0],
            &[1.0, 3.0, 6.0],
            Ordering::Less,
        ),
        (
            &[MAX, MAX, MAX],
            &[1.0, 3.0, 5.0],
            &[1.0, 3.0, 6.0],
            Ordering::Greater,
        ),
        // No tolerance: the smallest difference decides.
        (
            &[MIN],
            &[1.0],
            &[f64::from_bits(1.0_f64.to_bits() + 1)],
            Ordering::Less,
        ),
        (&[MIN], &[0.0], &[5e-324], Ordering::Less),
        (&[MIN], &[-5e-324], &[0.0], Ordering::Less),
        (&[MAX], &[f64::MAX], &[f64::MIN], Ordering::Less),
    ];
    for (directions, a, b, expected) in cases {
        let objectives = objectives_of(directions);
        let (a, b) = (Ok(fitness(a)), Ok(fitness(b)));
        for ties in [Ties::Older, Ties::Newer] {
            let ranked = rank_order(&objectives, ties, (ids.0, &a), (ids.1, &b));
            assert_eq!(ranked, *expected, "{directions:?} {a:?} {b:?}");
            // The identifiers do not matter where the fitness decides.
            let swapped = rank_order(&objectives, ties, (ids.1, &a), (ids.0, &b));
            assert_eq!(swapped, *expected, "{directions:?} {a:?} {b:?}");
        }
        let (a, b) = (a.unwrap(), b.unwrap());
        assert_eq!(better(&objectives, &a, &b), *expected == Ordering::Less);
        assert_eq!(better(&objectives, &b, &a), *expected == Ordering::Greater);
    }
}

// trace: ENG-11 ENG-12
#[test]
fn a_valid_individual_ranks_before_an_invalid_one_whatever_its_fitness() {
    let objectives = objectives_of(&[MIN]);
    let worst: Evaluation = Ok(fitness(&[f64::MAX]));
    for fault in [
        Fault::Mapping,
        Fault::Undefined,
        Fault::Budget,
        Fault::Limit,
        Fault::Infeasible,
    ] {
        let invalid: Evaluation = Err(fault);
        for ties in [Ties::Older, Ties::Newer] {
            for (valid_id, invalid_id) in [(1, 2), (2, 1)] {
                let (valid_id, invalid_id) = (Id::new(valid_id), Id::new(invalid_id));
                assert_eq!(
                    rank_order(
                        &objectives,
                        ties,
                        (valid_id, &worst),
                        (invalid_id, &invalid)
                    ),
                    Ordering::Less
                );
                assert_eq!(
                    rank_order(
                        &objectives,
                        ties,
                        (invalid_id, &invalid),
                        (valid_id, &worst)
                    ),
                    Ordering::Greater
                );
            }
        }
    }
}

// trace: ENG-11
#[test]
fn the_identifiers_decide_between_equal_fitnesses_and_between_invalid_ones() {
    let objectives = objectives_of(&[MAX, MIN]);
    let same: (Evaluation, Evaluation) = (Ok(fitness(&[1.0, 2.0])), Ok(fitness(&[1.0, 2.0])));
    // The kind of a fault ranks nothing.
    let invalid: (Evaluation, Evaluation) = (Err(Fault::Limit), Err(Fault::Mapping));
    let zeros: (Evaluation, Evaluation) = (Ok(fitness(&[0.0, -0.0])), Ok(fitness(&[-0.0, 0.0])));
    for (a, b) in [same, invalid, zeros] {
        let (older, newer) = (Id::new(10), Id::new(11));
        assert_eq!(
            rank_order(&objectives, Ties::Older, (older, &a), (newer, &b)),
            Ordering::Less
        );
        assert_eq!(
            rank_order(&objectives, Ties::Older, (newer, &a), (older, &b)),
            Ordering::Greater
        );
        assert_eq!(
            rank_order(&objectives, Ties::Newer, (older, &a), (newer, &b)),
            Ordering::Greater
        );
        assert_eq!(
            rank_order(&objectives, Ties::Newer, (newer, &a), (older, &b)),
            Ordering::Less
        );
    }
    // The first and the last identifier.
    let (a, b) = (Ok(fitness(&[1.0, 2.0])), Ok(fitness(&[1.0, 2.0])));
    let (first, last) = (Id::new(0), Id::new(u64::MAX));
    assert_eq!(
        rank_order(&objectives, Ties::Older, (first, &a), (last, &b)),
        Ordering::Less
    );
    assert_eq!(
        rank_order(&objectives, Ties::Newer, (first, &a), (last, &b)),
        Ordering::Greater
    );
}

// trace: INV-01
#[test]
fn two_entries_with_one_identifier_are_equal_only_where_neither_evaluation_ranks_first() {
    let objectives = objectives_of(&[MIN]);
    let id = Id::new(5);
    let (small, large): (Evaluation, Evaluation) = (Ok(fitness(&[1.0])), Ok(fitness(&[2.0])));
    let (limit, mapping): (Evaluation, Evaluation) = (Err(Fault::Limit), Err(Fault::Mapping));
    for ties in [Ties::Older, Ties::Newer] {
        // An entry and itself, and one with the same evaluation.
        assert_eq!(
            rank_order(&objectives, ties, (id, &small), (id, &small)),
            Ordering::Equal
        );
        assert_eq!(
            rank_order(&objectives, ties, (id, &small), (id, &small.clone())),
            Ordering::Equal
        );
        assert_eq!(
            rank_order(&objectives, ties, (id, &limit), (id, &limit)),
            Ordering::Equal
        );
        // Two faults rank neither first.
        assert_eq!(
            rank_order(&objectives, ties, (id, &limit), (id, &mapping)),
            Ordering::Equal
        );
        // Otherwise the evaluations rank them.
        assert_eq!(
            rank_order(&objectives, ties, (id, &small), (id, &large)),
            Ordering::Less
        );
        assert_eq!(
            rank_order(&objectives, ties, (id, &large), (id, &small)),
            Ordering::Greater
        );
        assert_eq!(
            rank_order(&objectives, ties, (id, &large), (id, &limit)),
            Ordering::Less
        );
        assert_eq!(
            rank_order(&objectives, ties, (id, &limit), (id, &large)),
            Ordering::Greater
        );
    }
}

// trace: SAF-22
#[test]
fn a_fitness_of_another_width_is_compared_by_the_values_that_both_have() {
    let two = objectives_of(&[MIN, MAX]);
    let (older, newer) = (Id::new(1), Id::new(2));
    // (a, b, whether a is better, whether b is better, how a ranks against b with the older identifier)
    type Case = (&'static [f64], &'static [f64], bool, bool, Ordering);
    let cases: &[Case] = &[
        // A value that both have decides.
        (&[1.0], &[2.0, 0.0], true, false, Ordering::Less),
        (&[2.0], &[1.0, 9.0], false, true, Ordering::Greater),
        (&[1.0, 5.0, 0.0], &[1.0, 4.0], true, false, Ordering::Less),
        // The values that both have are equal: neither is better, and the
        // one with more values that have an objective ranks first, so one
        // that lacks a value loses its tie.
        (&[1.0], &[1.0, 9.0], false, false, Ordering::Greater),
        (&[1.0, 9.0], &[1.0], false, false, Ordering::Less),
        (&[], &[1.0], false, false, Ordering::Greater),
        (&[], &[1.0, 2.0, 3.0], false, false, Ordering::Greater),
        // A value without an objective is not looked at: the identifiers decide.
        (&[1.0, 2.0, 7.0], &[1.0, 2.0], false, false, Ordering::Less),
        (&[1.0, 2.0], &[1.0, 2.0, 7.0], false, false, Ordering::Less),
        (
            &[1.0, 2.0, 7.0],
            &[1.0, 2.0, 8.0, 9.0],
            false,
            false,
            Ordering::Less,
        ),
        (&[], &[], false, false, Ordering::Less),
    ];
    for (a, b, a_better, b_better, expected) in cases {
        let (a, b) = (fitness(a), fitness(b));
        assert_eq!(better(&two, &a, &b), *a_better, "{a:?} {b:?}");
        assert_eq!(better(&two, &b, &a), *b_better, "{a:?} {b:?}");
        let (a, b) = (Ok(a), Ok(b));
        assert_eq!(
            rank_order(&two, Ties::Older, (older, &a), (newer, &b)),
            *expected,
            "{a:?} {b:?}"
        );
        assert_eq!(
            rank_order(&two, Ties::Older, (newer, &b), (older, &a)),
            expected.reverse(),
            "{a:?} {b:?}"
        );
    }
}

// trace: SAF-22
#[test]
fn a_fitness_of_no_values_ranks_after_every_other_fitness_and_before_every_fault() {
    let none = Ok(fitness(&[]));
    let fault: Evaluation = Err(Fault::Undefined);
    for directions in [&[MIN][..], &[MAX], &[MIN, MAX], &[MAX, MAX, MIN]] {
        let objectives = objectives_of(directions);
        let others = [
            &[0.0][..],
            &[f64::MAX],
            &[f64::MIN],
            &[5e-324, 1.0],
            &[-1.0, 2.0, 3.0],
            &[1.0, 2.0, 3.0, 4.0],
        ];
        for ties in [Ties::Older, Ties::Newer] {
            // Whichever of the two has the older identifier.
            for (id_of_none, id_of_other) in [(1, 2), (2, 1)] {
                let (a, b) = (Id::new(id_of_none), Id::new(id_of_other));
                for other in others {
                    let other = Ok(fitness(other));
                    assert_eq!(
                        rank_order(&objectives, ties, (a, &none), (b, &other)),
                        Ordering::Greater,
                        "{directions:?} {other:?}"
                    );
                    assert_eq!(
                        rank_order(&objectives, ties, (b, &other), (a, &none)),
                        Ordering::Less,
                        "{directions:?} {other:?}"
                    );
                }
                assert_eq!(
                    rank_order(&objectives, ties, (a, &none), (b, &fault)),
                    Ordering::Less
                );
            }
        }
    }
}

// trace: ENG-10 ENG-11 LIM-objectives
#[test]
fn each_of_as_many_objectives_as_the_ceiling_allows_decides_where_all_before_it_tie() {
    let ids = (Id::new(1), Id::new(2));
    for decides in 0..MAX_OBJECTIVES {
        for direction in [MIN, MAX] {
            // The objectives before the one that decides are in both
            // directions, and those after it would decide the other way,
            // whichever of the two fitnesses the deciding one prefers.
            let mut directions = [MIN; MAX_OBJECTIVES];
            for (at, place) in directions.iter_mut().enumerate() {
                *place = if at % 2 == 0 { MAX } else { MIN };
            }
            directions[decides] = direction;
            let objectives = objectives_of(&directions);
            assert_eq!(objectives.len().get(), MAX_OBJECTIVES);

            let mut smaller = [7.0; MAX_OBJECTIVES];
            let mut larger = [7.0; MAX_OBJECTIVES];
            larger[decides] = 8.0;
            for at in decides + 1..MAX_OBJECTIVES {
                // After the one that decides, each value favours the loser
                // of that one, in the direction of its own objective. The
                // loser has the larger value where the deciding objective
                // is minimized, and the smaller where it is maximized.
                let (for_loser, for_winner) = match directions[at] {
                    Direction::Minimize => (1.0, 9.0),
                    Direction::Maximize => (9.0, 1.0),
                };
                (smaller[at], larger[at]) = match direction {
                    Direction::Minimize => (for_winner, for_loser),
                    Direction::Maximize => (for_loser, for_winner),
                };
            }
            let expected = match direction {
                Direction::Minimize => Ordering::Less,
                Direction::Maximize => Ordering::Greater,
            };
            let (a, b) = (fitness(&smaller), fitness(&larger));
            assert_eq!(
                better(&objectives, &a, &b),
                expected == Ordering::Less,
                "{decides}"
            );
            assert_eq!(
                better(&objectives, &b, &a),
                expected == Ordering::Greater,
                "{decides}"
            );
            let (a, b) = (Ok(a), Ok(b));
            for ties in [Ties::Older, Ties::Newer] {
                assert_eq!(
                    rank_order(&objectives, ties, (ids.0, &a), (ids.1, &b)),
                    expected,
                    "{decides} {direction:?}"
                );
                assert_eq!(
                    rank_order(&objectives, ties, (ids.1, &a), (ids.0, &b)),
                    expected,
                    "{decides} {direction:?}"
                );
            }
        }
    }
}

// trace: ENG-11
#[test]
fn a_fitness_is_better_exactly_where_it_ranks_first_whatever_the_identifiers() {
    let pairs = objectives().prop_flat_map(|objectives| {
        let width = objectives.len().get();
        let values = || {
            proptest::collection::vec(
                value().prop_filter("finite", |value| value.is_finite()),
                width,
            )
        };
        (
            Just(objectives),
            values(),
            values(),
            ties(),
            proptest::bool::ANY,
        )
    });
    check(
        0x0501_0021,
        CASES,
        &pairs,
        |(objectives, a, b, ties, a_is_older)| {
            let (a, b) = (fitness(&a), fitness(&b));
            let (a_id, b_id) = if a_is_older {
                (Id::new(1), Id::new(2))
            } else {
                (Id::new(2), Id::new(1))
            };
            let (a_better, b_better) = (better(&objectives, &a, &b), better(&objectives, &b, &a));
            prop_assert!(!(a_better && b_better));
            prop_assert!(!better(&objectives, &a, &a));
            let ranked = rank_order(&objectives, ties, (a_id, &Ok(a)), (b_id, &Ok(b)));
            if a_better {
                prop_assert_eq!(ranked, Ordering::Less);
            }
            if b_better {
                prop_assert_eq!(ranked, Ordering::Greater);
            }
            if !a_better && !b_better {
                // The identifiers decided.
                let older_first = (ties == Ties::Older) == a_is_older;
                prop_assert_eq!(
                    ranked,
                    if older_first {
                        Ordering::Less
                    } else {
                        Ordering::Greater
                    }
                );
            }
            Ok(())
        },
    );
}

#[test]
fn the_rules_for_ties_have_their_identifiers() {
    assert_eq!(Ties::Older.as_str(), "older");
    assert_eq!(Ties::Newer.as_str(), "newer");
    let rule = Ties::Older;
    let copy = rule;
    assert_eq!(rule, copy);
    assert_ne!(Ties::Older, Ties::Newer);
}
