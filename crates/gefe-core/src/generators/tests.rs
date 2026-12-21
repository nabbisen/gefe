use core::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use super::{
    CASES, LARGEST, at_least, count, entries, evaluation, least_count, least_of, objectives,
    objectives_and_population, population, value,
};
use crate::{Direction, Fault, MAX_OBJECTIVES};

/// The least count of a value, or of a kind of fault, that is made in one
/// case of thirty: about 67 of the cases, and five standard deviations less.
const EDGE: u32 = 20;

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_values_makes_ties_the_edges_and_what_is_no_number() {
    let strategy = value();
    at_least(
        count(0x0500_0001, &strategy, |value| {
            value.to_bits() == 1.0_f64.to_bits()
        }),
        240,
        "the value 1",
    );
    at_least(
        count(0x0500_0002, &strategy, |value| {
            value.to_bits() == (-0.0_f64).to_bits()
        }),
        20,
        "a negative zero",
    );
    at_least(
        count(0x0500_0003, &strategy, |value| value.is_nan()),
        20,
        "a NaN",
    );
    // Each sign of infinity, and each of the smallest and the most negative
    // numbers, by itself: a count of "one of them" would not notice the
    // loss of another.
    let edges = [
        (0x0500_0004, f64::INFINITY, "the positive infinity"),
        (0x0500_0008, f64::NEG_INFINITY, "the negative infinity"),
        (0x0500_0009, 5e-324, "the smallest positive number"),
        (0x0500_000a, -5e-324, "the smallest negative number"),
        (0x0500_000b, f64::MIN, "the most negative number"),
        (0x0500_000c, -1.0, "the value -1"),
    ];
    for (seed, edge, what) in edges {
        at_least(
            count(seed, &strategy, |value| value.to_bits() == edge.to_bits()),
            EDGE,
            what,
        );
    }
    at_least(
        count(0x0500_0005, &strategy, |value| {
            value.to_bits() == f64::MAX.to_bits()
        }),
        20,
        "the largest",
    );
    at_least(
        count(0x0500_0006, &strategy, |value| value.is_subnormal()),
        110,
        "a subnormal",
    );
    // A number that is none of the listed ones.
    at_least(
        count(0x0500_0007, &strategy, |value| {
            value.is_normal() && ![1.0, 2.0, -1.0, f64::MAX, f64::MIN].contains(value)
        }),
        210,
        "any other number",
    );
}

// trace: VER-20
#[test]
fn the_generator_of_evaluations_makes_each_kind_of_outcome() {
    let strategy = evaluation(2);
    at_least(
        count(0x0500_0011, &strategy, Result::is_ok),
        1_230,
        "a fitness",
    );
    at_least(
        count(0x0500_0012, &strategy, |evaluation| {
            *evaluation == Err(crate::Fault::Undefined)
        }),
        290,
        "undefined",
    );
    // Of the generator of faults, and not of a value that is not finite:
    // an evaluation of no values has none.
    at_least(
        count(0x0500_0018, &evaluation(0), |evaluation| {
            *evaluation == Err(Fault::Undefined)
        }),
        EDGE,
        Fault::Undefined.as_str(),
    );
    // Each kind of fault by itself.
    let kinds = [
        (0x0500_0013, Fault::Budget),
        (0x0500_0015, Fault::Mapping),
        (0x0500_0016, Fault::Limit),
        (0x0500_0017, Fault::Infeasible),
    ];
    for (seed, kind) in kinds {
        at_least(
            count(seed, &strategy, |evaluation| *evaluation == Err(kind)),
            EDGE,
            kind.as_str(),
        );
    }
    // The width is the one that was asked for, also for none and for one.
    for width in [0, 1, 3] {
        let other = count(0x0500_0014, &evaluation(width), |evaluation| {
            evaluation
                .as_ref()
                .is_ok_and(|fitness| fitness.values().len() != width)
        });
        assert_eq!(other, 0, "{width}");
    }
}

// trace: VER-20
#[test]
fn the_generator_of_objectives_makes_few_as_a_rule_and_as_many_as_the_ceiling_allows() {
    let strategy = objectives();
    for len in 1..=3 {
        at_least(
            count(0x0500_0021, &strategy, |objectives| {
                objectives.len().get() == len
            }),
            420,
            "a number of objectives",
        );
    }
    at_least(
        count(0x0500_0024, &strategy, |objectives| {
            (4..MAX_OBJECTIVES).contains(&objectives.len().get())
        }),
        130,
        "more than three objectives, and fewer than the ceiling",
    );
    at_least(
        count(0x0500_0025, &strategy, |objectives| {
            objectives.len().get() == MAX_OBJECTIVES
        }),
        130,
        "as many objectives as the ceiling allows",
    );
    let above = count(0x0500_0026, &strategy, |objectives| {
        objectives.len().get() > MAX_OBJECTIVES
    });
    assert_eq!(above, 0);
    at_least(
        count(0x0500_0022, &strategy, |objectives| {
            objectives.first().direction() == Direction::Maximize
        }),
        880,
        "the first is maximized",
    );
    at_least(
        count(0x0500_0023, &strategy, |objectives| {
            let mut directions = objectives.iter().map(crate::Objective::direction);
            let first = directions.next();
            directions.any(|direction| Some(direction) != first)
        }),
        940,
        "both directions in one set",
    );
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_populations_makes_size_one_all_equal_and_all_invalid() {
    let strategy = population(2);
    let all_equal = |population: &std::vec::Vec<_>| {
        let (_, first) = &population[0];
        population.len() > 1 && population.iter().all(|(_, evaluation)| evaluation == first)
    };
    at_least(
        count(0x0500_0031, &strategy, |population| population.len() == 1),
        270,
        "a population of one",
    );
    // The thresholds of the classes that a branch of the generator makes on
    // purpose are near what that branch adds: the other branches make each
    // class too, and less often. A second reviewer counted, with and
    // without the branch.
    let all_invalid = |population: &std::vec::Vec<(crate::Id, crate::Evaluation)>| {
        population.iter().all(|(_, evaluation)| evaluation.is_err())
    };
    at_least(count(0x0500_0032, &strategy, all_equal), 370, "all equal");
    at_least(
        count(0x0500_0033, &strategy, all_invalid),
        410,
        "all invalid",
    );
    at_least(
        count(0x0500_0034, &strategy, |population| {
            all_equal(population) && population[0].1.is_ok()
        }),
        240,
        "all valid and equal",
    );
    at_least(
        count(0x0500_0038, &strategy, |population| {
            population.len() > 1 && all_invalid(population)
        }),
        300,
        "all invalid, and more than one individual",
    );
    // The case in which it matters that the kind of a fault ranks nothing.
    at_least(
        count(0x0500_0039, &strategy, |population| {
            let (_, first) = &population[0];
            all_invalid(population) && population.iter().any(|(_, other)| other != first)
        }),
        160,
        "all invalid, with more than one kind of fault",
    );
    at_least(
        count(0x0500_0035, &strategy, |population| {
            population.len() == LARGEST
        }),
        90,
        "the largest",
    );
    // Valid and invalid ones together, and two valid ones with one fitness.
    at_least(
        count(0x0500_0036, &strategy, |population| {
            population.iter().any(|(_, evaluation)| evaluation.is_ok())
                && population.iter().any(|(_, evaluation)| evaluation.is_err())
        }),
        600,
        "valid and invalid",
    );
    at_least(
        count(0x0500_0037, &strategy, |population| {
            population.iter().enumerate().any(|(at, (_, evaluation))| {
                evaluation.is_ok()
                    && population[..at]
                        .iter()
                        .any(|(_, earlier)| earlier == evaluation)
            })
        }),
        600,
        "two with one fitness",
    );
}

// trace: VER-20
#[test]
fn a_generated_population_has_identifiers_of_its_own_in_no_order() {
    let strategy = population(1);
    let numbers = |population: &std::vec::Vec<(crate::Id, _)>| -> std::vec::Vec<u64> {
        population
            .iter()
            .map(|(id, _): &(crate::Id, crate::Evaluation)| id.get())
            .collect()
    };
    let shared = count(0x0500_0041, &strategy, |population| {
        let mut sorted = numbers(population);
        sorted.sort_unstable();
        sorted.windows(2).any(|pair| pair[0] == pair[1])
    });
    assert_eq!(shared, 0);
    at_least(
        count(0x0500_0042, &strategy, |population| {
            !numbers(population).is_sorted()
        }),
        1_440,
        "not in the order of the identifiers",
    );
    at_least(
        count(0x0500_0043, &strategy, |population| {
            numbers(population).contains(&0)
        }),
        690,
        "the first identifier",
    );
    at_least(
        count(0x0500_0044, &strategy, |population| {
            numbers(population)
                .iter()
                .any(|number| *number > u64::MAX - 13)
        }),
        290,
        "near the last identifier",
    );
}

// trace: VER-20
#[test]
fn the_generator_of_objectives_with_a_population_gives_every_fitness_their_width() {
    let other = count(
        0x0500_0051,
        &objectives_and_population(),
        |(objectives, population)| {
            population.iter().any(|(_, evaluation)| {
                evaluation
                    .as_ref()
                    .is_ok_and(|fitness| fitness.values().len() != objectives.len().get())
            })
        },
    );
    assert_eq!(other, 0);
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_entries_makes_shared_identifiers_and_mixed_widths() {
    let strategy = entries();
    let widths = |entries: &std::vec::Vec<(crate::Id, crate::Evaluation)>| -> std::vec::Vec<usize> {
        entries
            .iter()
            .filter_map(|(_, evaluation)| {
                evaluation
                    .as_ref()
                    .ok()
                    .map(|fitness| fitness.values().len())
            })
            .collect()
    };
    at_least(
        count(0x0500_0061, &strategy, |entries| {
            entries.iter().enumerate().any(|(at, (id, evaluation))| {
                entries[..at]
                    .iter()
                    .any(|(earlier, other)| earlier == id && other != evaluation)
            })
        }),
        1_500,
        "one identifier with two evaluations",
    );
    at_least(
        count(0x0500_0062, &strategy, |entries| {
            entries
                .iter()
                .enumerate()
                .any(|(at, entry)| entries[..at].contains(entry))
        }),
        460,
        "one entry twice",
    );
    at_least(
        count(0x0500_0063, &strategy, |entries| {
            widths(entries).windows(2).any(|pair| pair[0] != pair[1])
        }),
        1_510,
        "mixed widths",
    );
    at_least(
        count(0x0500_0064, &strategy, |entries| {
            widths(entries).contains(&0)
        }),
        1_150,
        "a fitness of no values",
    );
    at_least(
        count(0x0500_0065, &strategy, |entries| {
            widths(entries).contains(&4)
        }),
        870,
        "more values than objectives",
    );
}

// trace: VER-20
#[test]
fn a_least_count_is_five_standard_deviations_below_the_mean_of_eight_counts() {
    // A quarter of 2,000 cases: 500, with a standard deviation of 19.4.
    assert_eq!(least_of([500; 8]), 400);
    // The mean counts, and no single count.
    assert_eq!(least_of([460, 540, 480, 520, 500, 500, 490, 510]), 400);
    assert_eq!(least_of([460; 8]), 360);
    // A kind that is never made, and one that every case is.
    assert_eq!(least_of([0; 8]), 0);
    assert_eq!(least_of([CASES; 8]), CASES);
    // Rounded down to tens: 55 less 36.6, and 25 less 24.8. A kind as rare
    // as the last has no least number, and is to be made more often.
    assert_eq!(least_of([55; 8]), 10);
    assert_eq!(least_of([25; 8]), 0);
}

// The interpreter runs 32 cases of each count, which measures nothing.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_least_count_of_a_kind_is_measured_with_eight_seeds() {
    let seen = RefCell::new(BTreeSet::new());
    let least = least_count(0x0500_0f01, &proptest::num::u64::ANY, |number| {
        seen.borrow_mut().insert(*number);
        number % 4 == 0
    });
    // One of four: 500 of the cases, and so 400. The mean of eight counts
    // lies within six of its standard deviations of 6.8, also in a pass
    // with fresh seeds.
    assert!((360..=440).contains(&least), "{least}");
    // Eight seeds, and not one seed eight times: nearly all of the 16,000
    // numbers differ, where one seed would make 2,000.
    let different = seen.borrow().len();
    assert!(different >= 15_000, "{different}");
    // Every one of the eight counts enters. A kind that the first count
    // alone makes, in each of its cases, has a mean of 250, and so 170.
    let calls = Cell::new(0_u32);
    let least = least_count(0x0500_0f02, &proptest::num::u64::ANY, |_| {
        calls.set(calls.get() + 1);
        calls.get() <= CASES
    });
    assert_eq!(least, 170);
}
