use core::cell::Cell;

use super::{
    LARGEST, entries, evaluation, objectives, objectives_and_population, population, value,
};
use crate::Direction;
use crate::property_config::check;

/// Counts the cases of a generator for which `holds` is true.
fn count<S: proptest::prelude::Strategy>(
    seed: u64,
    strategy: &S,
    holds: impl Fn(&S::Value) -> bool,
) -> u32 {
    let counted = Cell::new(0);
    check(seed, CASES, strategy, |case| {
        if holds(&case) {
            counted.set(counted.get() + 1);
        }
        Ok(())
    });
    counted.get()
}

/// The cases of each count. The interpreter runs fewer, and a class that is
/// made in one case of some tens is then not owed.
const CASES: u32 = 2_000;

/// At least this many of the cases, where all of them are run.
fn at_least(counted: u32, least: u32, what: &str) {
    if cfg!(miri) {
        return;
    }
    assert!(
        counted >= least,
        "{what}: {counted} of {CASES}, and at least {least} are expected"
    );
}

// trace: VER-20
#[test]
fn the_generator_of_values_makes_ties_the_edges_and_what_is_no_number() {
    let strategy = value();
    at_least(
        count(0x0500_0001, &strategy, |value| {
            value.to_bits() == 1.0_f64.to_bits()
        }),
        200,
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
    at_least(
        count(0x0500_0004, &strategy, |value| value.is_infinite()),
        40,
        "an infinity",
    );
    at_least(
        count(0x0500_0005, &strategy, |value| {
            value.to_bits() == f64::MAX.to_bits()
        }),
        20,
        "the largest",
    );
    at_least(
        count(0x0500_0006, &strategy, |value| value.is_subnormal()),
        40,
        "a subnormal",
    );
    // A number that is none of the listed ones.
    at_least(
        count(0x0500_0007, &strategy, |value| {
            value.is_normal() && ![1.0, 2.0, -1.0, f64::MAX, f64::MIN].contains(value)
        }),
        100,
        "any other number",
    );
}

// trace: VER-20
#[test]
fn the_generator_of_evaluations_makes_each_kind_of_outcome() {
    let strategy = evaluation(2);
    at_least(
        count(0x0500_0011, &strategy, Result::is_ok),
        800,
        "a fitness",
    );
    at_least(
        count(0x0500_0012, &strategy, |evaluation| {
            *evaluation == Err(crate::Fault::Undefined)
        }),
        200,
        "undefined",
    );
    at_least(
        count(0x0500_0013, &strategy, |evaluation| {
            *evaluation == Err(crate::Fault::Budget)
        }),
        20,
        "a stated fault",
    );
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
fn the_generator_of_objectives_makes_one_to_three_in_both_directions() {
    let strategy = objectives();
    for len in 1..=3 {
        at_least(
            count(0x0500_0021, &strategy, |objectives| {
                objectives.len().get() == len
            }),
            300,
            "a number of objectives",
        );
    }
    at_least(
        count(0x0500_0022, &strategy, |objectives| {
            objectives.first().direction() == Direction::Maximize
        }),
        600,
        "the first is maximized",
    );
    at_least(
        count(0x0500_0023, &strategy, |objectives| {
            let mut directions = objectives.iter().map(crate::Objective::direction);
            let first = directions.next();
            directions.any(|direction| Some(direction) != first)
        }),
        300,
        "both directions in one set",
    );
}

// trace: VER-20
#[test]
fn the_generator_of_populations_makes_size_one_all_equal_and_all_invalid() {
    let strategy = population(2);
    let all_equal = |population: &std::vec::Vec<_>| {
        let (_, first) = &population[0];
        population.len() > 1 && population.iter().all(|(_, evaluation)| evaluation == first)
    };
    at_least(
        count(0x0500_0031, &strategy, |population| population.len() == 1),
        200,
        "a population of one",
    );
    at_least(count(0x0500_0032, &strategy, all_equal), 200, "all equal");
    at_least(
        count(0x0500_0033, &strategy, |population| {
            population.iter().all(|(_, evaluation)| evaluation.is_err())
        }),
        200,
        "all invalid",
    );
    at_least(
        count(0x0500_0034, &strategy, |population| {
            all_equal(population) && population[0].1.is_ok()
        }),
        100,
        "all valid and equal",
    );
    at_least(
        count(0x0500_0035, &strategy, |population| {
            population.len() == LARGEST
        }),
        80,
        "the largest",
    );
    // Valid and invalid ones together, and two valid ones with one fitness.
    at_least(
        count(0x0500_0036, &strategy, |population| {
            population.iter().any(|(_, evaluation)| evaluation.is_ok())
                && population.iter().any(|(_, evaluation)| evaluation.is_err())
        }),
        500,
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
        500,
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
        800,
        "not in the order of the identifiers",
    );
    at_least(
        count(0x0500_0043, &strategy, |population| {
            numbers(population).contains(&0)
        }),
        300,
        "the first identifier",
    );
    at_least(
        count(0x0500_0044, &strategy, |population| {
            numbers(population)
                .iter()
                .any(|number| *number > u64::MAX - 13)
        }),
        200,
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

// trace: VER-20
#[test]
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
        800,
        "one identifier with two evaluations",
    );
    at_least(
        count(0x0500_0062, &strategy, |entries| {
            entries
                .iter()
                .enumerate()
                .any(|(at, entry)| entries[..at].contains(entry))
        }),
        100,
        "one entry twice",
    );
    at_least(
        count(0x0500_0063, &strategy, |entries| {
            widths(entries).windows(2).any(|pair| pair[0] != pair[1])
        }),
        1_000,
        "mixed widths",
    );
    at_least(
        count(0x0500_0064, &strategy, |entries| {
            widths(entries).contains(&0)
        }),
        300,
        "a fitness of no values",
    );
    at_least(
        count(0x0500_0065, &strategy, |entries| {
            widths(entries).contains(&4)
        }),
        300,
        "more values than objectives",
    );
}
