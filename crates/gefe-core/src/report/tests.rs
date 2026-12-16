use std::format;
use std::vec;
use std::vec::Vec;

use proptest::prelude::{Just, Strategy, prop_assert, prop_assert_eq};

use super::{
    BatchCounts, CHAMPION_KEPT, CHAMPION_LEADS, CHAMPION_NOT_WORSE, CHAMPION_SEEN, CHAMPION_VALID,
    CHAMPION_WIDTH, GenerationReport, POPULATION_ORDER, POPULATION_WIDTH, SAME_OBJECTIVES,
};
use crate::generators::{evaluation, objectives, population, ties};
use crate::property_config::check;
use crate::{
    Direction, Evaluation, Fault, Fitness, Id, Individual, MAX_OBJECTIVES, Objective, Objectives,
    ProtocolError, Ranking, Ties,
};

const MIN: Direction = Direction::Minimize;
const MAX: Direction = Direction::Maximize;

impl GenerationReport {
    /// This report with other counters: what a search would report after
    /// very many generations. No search of that length is run.
    pub(crate) fn moved(&self, generation: u32, evaluations: u64, stagnant: u32) -> Self {
        let mut moved = self.clone();
        moved.generation = generation;
        moved.evaluations = evaluations;
        moved.stagnant = stagnant;
        moved
    }
}

/// The objectives with the given directions, the first the most important.
fn objectives_of(directions: &[Direction]) -> Objectives {
    let names = ["a", "b", "c", "d"];
    let named = directions
        .iter()
        .zip(names)
        .map(|(direction, name)| match direction {
            Direction::Minimize => Objective::minimize(name).unwrap(),
            Direction::Maximize => Objective::maximize(name).unwrap(),
        });
    Objectives::new(named.collect()).unwrap()
}

/// The fitness with the given values, all finite.
fn fit(values: &[f64]) -> Evaluation {
    Ok(Fitness::new(values).unwrap())
}

const INVALID: Evaluation = Err(Fault::Undefined);

fn individual(id: u64, evaluation: Evaluation) -> Individual<()> {
    Individual::new(Id::new(id), 0, &[], (), evaluation)
}

/// The individuals with the given evaluations, with the identifiers 0, 1,
/// 2 and so on, ranked under `objectives`.
fn ranked(objectives: &Objectives, evaluations: &[Evaluation]) -> Ranking<()> {
    let individuals = (0..)
        .zip(evaluations)
        .map(|(id, e)| individual(id, e.clone()));
    Ranking::sort(objectives, Ties::Older, individuals.collect())
}

/// The counts of a batch of the given evaluations, which has the size that
/// was asked for.
fn counted(objectives: &Objectives, evaluations: &[Evaluation]) -> BatchCounts {
    BatchCounts::check(objectives, evaluations.len(), evaluations).unwrap()
}

/// The report of a generation 0 of one objective with the given population,
/// whose best valid individual is the champion.
fn first_of(objectives: &Objectives, evaluations: &[Evaluation]) -> GenerationReport {
    let population = ranked(objectives, evaluations);
    let champion = population.first().filter(|best| best.evaluation().is_ok());
    let batch = counted(objectives, evaluations);
    GenerationReport::first(objectives, batch, &population, champion, 3).unwrap()
}

fn broken(check: &'static str) -> Result<GenerationReport, ProtocolError> {
    Err(ProtocolError::broken_invariant(check))
}

// ---------------------------------------------------------------------------
// The check of a batch

// trace: ENG-14 SAF-19
#[test]
fn a_batch_of_another_size_is_refused_with_both_sizes() {
    let objectives = objectives_of(&[MIN]);
    let evaluations = [fit(&[1.0]), INVALID, fit(&[2.0])];
    // Too short, and too long.
    assert_eq!(
        BatchCounts::check(&objectives, 4, &evaluations),
        Err(ProtocolError::batch_size(4, 3))
    );
    assert_eq!(
        BatchCounts::check(&objectives, 2, &evaluations),
        Err(ProtocolError::batch_size(2, 3))
    );
    assert_eq!(
        BatchCounts::check(&objectives, 1, &[]),
        Err(ProtocolError::batch_size(1, 0))
    );
    // The size that was asked for is accepted, an empty batch among them.
    assert!(BatchCounts::check(&objectives, 3, &evaluations).is_ok());
    assert!(BatchCounts::check(&objectives, 0, &[]).is_ok());
}

// trace: ENG-14 SAF-19
#[test]
fn a_fitness_of_another_width_is_refused_with_the_index_of_the_first() {
    let two = objectives_of(&[MIN, MAX]);
    // Too narrow, at the index 1. The one at 3 is not reached.
    let narrow = [fit(&[1.0, 2.0]), fit(&[1.0]), INVALID, fit(&[3.0])];
    assert_eq!(
        BatchCounts::check(&two, 4, &narrow),
        Err(ProtocolError::fitness_width(1, 2, 1))
    );
    // Too wide, at the index 2, after an invalid one, which has no width.
    let wide = [fit(&[1.0, 2.0]), INVALID, fit(&[1.0, 2.0, 3.0])];
    assert_eq!(
        BatchCounts::check(&two, 3, &wide),
        Err(ProtocolError::fitness_width(2, 2, 3))
    );
    // Of one objective.
    let one = objectives_of(&[MAX]);
    assert_eq!(
        BatchCounts::check(&one, 1, &[fit(&[1.0, 2.0])]),
        Err(ProtocolError::fitness_width(0, 1, 2))
    );
}

// trace: ENG-14
#[test]
fn a_fitness_of_no_values_is_refused_by_its_width() {
    // `Fitness::new` makes one, and no set of objectives accepts it.
    let none = fit(&[]);
    for directions in [&[MIN][..], &[MIN, MAX], &[MAX, MAX, MIN]] {
        let objectives = objectives_of(directions);
        let width = directions.len() as u64;
        assert_eq!(
            BatchCounts::check(&objectives, 2, &[INVALID, none.clone()]),
            Err(ProtocolError::fitness_width(1, width, 0))
        );
    }
}

#[test]
fn the_size_of_a_batch_is_checked_before_its_widths() {
    let objectives = objectives_of(&[MIN]);
    let evaluations = [fit(&[1.0, 2.0]), fit(&[1.0])];
    assert_eq!(
        BatchCounts::check(&objectives, 3, &evaluations),
        Err(ProtocolError::batch_size(3, 2))
    );
    assert_eq!(
        BatchCounts::check(&objectives, 2, &evaluations),
        Err(ProtocolError::fitness_width(0, 1, 2))
    );
}

#[test]
fn the_counts_of_a_batch_by_hand() {
    let objectives = objectives_of(&[MIN]);
    let evaluations = [
        fit(&[1.0]),
        Err(Fault::Budget),
        fit(&[1.0]),
        Err(Fault::Mapping),
        Err(Fault::Budget),
        Err(Fault::Infeasible),
        Err(Fault::Limit),
        Err(Fault::Undefined),
        Err(Fault::Budget),
    ];
    let counts = counted(&objectives, &evaluations);
    assert_eq!(counts.evaluated(), 9);
    assert_eq!(counts.valid(), 2);
    let faults: Vec<(Fault, u64)> = counts.faults().iter().collect();
    assert_eq!(
        faults,
        [
            (Fault::Mapping, 1),
            (Fault::Undefined, 1),
            (Fault::Budget, 3),
            (Fault::Limit, 1),
            (Fault::Infeasible, 1),
        ]
    );
    assert_eq!(counts.faults().total(), 7);

    // An empty batch counts nothing.
    let empty = counted(&objectives, &[]);
    assert_eq!((empty.evaluated(), empty.valid()), (0, 0));
    assert_eq!(empty.faults().total(), 0);
}

// trace: INV-03 TEL-01
#[test]
fn the_counts_of_a_batch_add_up_and_are_those_of_a_slow_count() {
    let batches = objectives().prop_flat_map(|objectives| {
        let width = objectives.len().get();
        let batch = proptest::collection::vec(evaluation(width), 0..=20);
        (Just(objectives), batch)
    });
    check(0x0601_0001, 5_000, &batches, |(objectives, evaluations)| {
        let counts = counted(&objectives, &evaluations);
        prop_assert_eq!(counts.evaluated(), evaluations.len() as u64);
        prop_assert_eq!(counts.valid() + counts.faults().total(), counts.evaluated());
        let valid = evaluations.iter().filter(|e| e.is_ok()).count();
        prop_assert_eq!(counts.valid(), valid as u64);
        for (fault, count) in counts.faults().iter() {
            let slow = evaluations.iter().filter(|e| **e == Err(fault)).count();
            prop_assert_eq!(count, slow as u64);
            prop_assert_eq!(counts.faults().get(fault), count);
        }
        Ok(())
    });
}

// ---------------------------------------------------------------------------
// The summary of a population, by hand

#[test]
fn the_summary_of_a_population_by_hand() {
    let objectives = objectives_of(&[MIN]);
    let report = first_of(
        &objectives,
        &[fit(&[4.0]), INVALID, fit(&[1.0]), fit(&[2.0]), fit(&[2.0])],
    );
    let summary = report.population();
    assert_eq!(summary.valid(), 4);
    assert_eq!(summary.distinct(), 3);
    assert_eq!(summary.best(), Some(1.0));
    assert_eq!(summary.median(), Some(2.0));
    assert_eq!(summary.worst(), Some(4.0));
    assert_eq!(summary.mean(), Some(2.25));
}

#[test]
fn the_best_and_the_worst_follow_the_direction() {
    let evaluations = [fit(&[4.0]), fit(&[1.0]), fit(&[2.0])];
    let minimized = first_of(&objectives_of(&[MIN]), &evaluations);
    assert_eq!(minimized.population().best(), Some(1.0));
    assert_eq!(minimized.population().worst(), Some(4.0));
    let maximized = first_of(&objectives_of(&[MAX]), &evaluations);
    assert_eq!(maximized.population().best(), Some(4.0));
    assert_eq!(maximized.population().worst(), Some(1.0));
    // Of several objectives the first is summarized.
    let two = objectives_of(&[MAX, MIN]);
    let report = first_of(&two, &[fit(&[1.0, 50.0]), fit(&[3.0, 70.0])]);
    assert_eq!(report.population().best(), Some(3.0));
    assert_eq!(report.population().worst(), Some(1.0));
    assert_eq!(report.population().mean(), Some(2.0));
}

#[test]
fn the_median_of_an_odd_count_is_the_middle_value() {
    let evaluations = [fit(&[9.0]), fit(&[1.0]), fit(&[4.0]), INVALID, INVALID];
    for direction in [MIN, MAX] {
        let report = first_of(&objectives_of(&[direction]), &evaluations);
        assert_eq!(report.population().median(), Some(4.0));
    }
    let five = [
        fit(&[5.0]),
        fit(&[1.0]),
        fit(&[4.0]),
        fit(&[2.0]),
        fit(&[3.0]),
    ];
    for direction in [MIN, MAX] {
        let report = first_of(&objectives_of(&[direction]), &five);
        assert_eq!(report.population().median(), Some(3.0));
    }
}

#[test]
fn the_median_of_an_even_count_is_the_smaller_middle_value_in_both_directions() {
    // The middle values are 2 and 7: the median is 2, and never 4.5.
    let four = [fit(&[9.0]), fit(&[2.0]), fit(&[7.0]), fit(&[1.0])];
    for direction in [MIN, MAX] {
        let report = first_of(&objectives_of(&[direction]), &four);
        assert_eq!(report.population().median(), Some(2.0));
    }
    let two = [fit(&[-3.0]), fit(&[8.0])];
    for direction in [MIN, MAX] {
        let report = first_of(&objectives_of(&[direction]), &two);
        assert_eq!(report.population().median(), Some(-3.0));
    }
    // Two equal middle values.
    let equal = [fit(&[5.0]), fit(&[5.0]), fit(&[1.0]), fit(&[6.0])];
    for direction in [MIN, MAX] {
        let report = first_of(&objectives_of(&[direction]), &equal);
        assert_eq!(report.population().median(), Some(5.0));
    }
}

#[test]
fn one_valid_individual_is_the_best_the_median_the_worst_and_the_mean() {
    for direction in [MIN, MAX] {
        let report = first_of(
            &objectives_of(&[direction]),
            &[INVALID, fit(&[-2.5]), INVALID],
        );
        let summary = report.population();
        assert_eq!((summary.valid(), summary.distinct()), (1, 1));
        assert_eq!(summary.best(), Some(-2.5));
        assert_eq!(summary.median(), Some(-2.5));
        assert_eq!(summary.worst(), Some(-2.5));
        assert_eq!(summary.mean(), Some(-2.5));
    }
}

#[test]
fn a_population_without_a_valid_individual_has_no_numbers() {
    let objectives = objectives_of(&[MIN]);
    for evaluations in [&[][..], &[INVALID], &[INVALID, Err(Fault::Budget), INVALID]] {
        let report = first_of(&objectives, evaluations);
        let summary = report.population();
        assert_eq!((summary.valid(), summary.distinct()), (0, 0));
        assert_eq!(summary.best(), None);
        assert_eq!(summary.median(), None);
        assert_eq!(summary.worst(), None);
        assert_eq!(summary.mean(), None);
        assert!(report.champion().is_none());
    }
}

#[test]
fn distinct_counts_fitness_values_that_differ_in_any_objective() {
    let two = objectives_of(&[MIN, MAX]);
    // The same first value, and three different second ones, one of them
    // twice.
    let report = first_of(
        &two,
        &[
            fit(&[1.0, 5.0]),
            fit(&[1.0, 6.0]),
            fit(&[1.0, 5.0]),
            fit(&[1.0, 7.0]),
            INVALID,
        ],
    );
    assert_eq!(report.population().valid(), 4);
    assert_eq!(report.population().distinct(), 3);
    // All the same.
    let same = first_of(
        &two,
        &[fit(&[1.0, 5.0]), fit(&[1.0, 5.0]), fit(&[1.0, 5.0])],
    );
    assert_eq!(same.population().distinct(), 1);
    // All different.
    let different = first_of(
        &two,
        &[fit(&[1.0, 5.0]), fit(&[2.0, 5.0]), fit(&[0.0, 5.0])],
    );
    assert_eq!(different.population().distinct(), 3);
    // A zero of either sign is one value.
    let zeros = first_of(&objectives_of(&[MIN]), &[fit(&[0.0]), fit(&[-0.0])]);
    assert_eq!(zeros.population().distinct(), 1);
}

// trace: INV-02
#[test]
fn a_mean_whose_sum_is_not_finite_is_absent_and_the_other_numbers_stay() {
    let large = f64::MAX;
    for direction in [MIN, MAX] {
        let report = first_of(
            &objectives_of(&[direction]),
            &[fit(&[large]), fit(&[large])],
        );
        let summary = report.population();
        assert_eq!(summary.mean(), None);
        assert_eq!(summary.best(), Some(large));
        assert_eq!(summary.median(), Some(large));
        assert_eq!(summary.worst(), Some(large));
        assert_eq!(summary.valid(), 2);
    }
    let report = first_of(&objectives_of(&[MIN]), &[fit(&[-large]), fit(&[-large])]);
    assert_eq!(report.population().mean(), None);
    assert_eq!(report.population().best(), Some(-large));
}

#[test]
fn the_mean_is_the_sum_in_rank_order() {
    // Smallest first, the sum never leaves the range. Largest first, it
    // does after two values.
    let evaluations = [fit(&[1e308]), fit(&[-1e308]), fit(&[1e308])];
    let minimized = first_of(&objectives_of(&[MIN]), &evaluations);
    assert_eq!(minimized.population().mean(), Some(1e308 / 3.0));
    let maximized = first_of(&objectives_of(&[MAX]), &evaluations);
    assert_eq!(maximized.population().mean(), None);
}

// trace: INV-02
#[test]
fn a_mean_is_never_a_negative_zero() {
    // The sum is the smallest negative number, and half of it rounds to a
    // zero with its sign.
    let tiny = -5e-324_f64;
    assert_eq!((tiny / 2.0).to_bits(), (-0.0_f64).to_bits());
    for direction in [MIN, MAX] {
        let report = first_of(&objectives_of(&[direction]), &[fit(&[tiny]), fit(&[0.0])]);
        let mean = report.population().mean().unwrap();
        assert_eq!(mean.to_bits(), 0.0_f64.to_bits());
    }
    // And a mean that is not zero is not changed.
    let report = first_of(&objectives_of(&[MIN]), &[fit(&[tiny]), fit(&[tiny])]);
    assert_eq!(report.population().mean(), Some(tiny));
}

// ---------------------------------------------------------------------------
// The champion, and what follows from the report before

#[test]
fn a_generation_0_without_a_champion_is_stagnant_for_one_generation() {
    let objectives = objectives_of(&[MIN]);
    let first = first_of(&objectives, &[INVALID, INVALID]);
    assert_eq!(first.generation(), 0);
    assert!(first.champion().is_none());
    assert!(!first.improved());
    assert_eq!(first.stagnant(), 1);
    assert!(!first.is_last());

    // While there is no champion, it is one more than the generation.
    let population = ranked(&objectives, &[INVALID]);
    let batch = || counted(&objectives, &[INVALID]);
    let second = first
        .next(&objectives, batch(), &population, None, 1)
        .unwrap();
    assert_eq!((second.generation(), second.stagnant()), (1, 2));
    assert!(!second.improved());
    let third = second
        .next(&objectives, batch(), &population, None, 1)
        .unwrap();
    assert_eq!((third.generation(), third.stagnant()), (2, 3));
}

#[test]
fn a_first_champion_counts_as_an_improvement() {
    let objectives = objectives_of(&[MAX]);
    // In generation 0.
    let first = first_of(&objectives, &[fit(&[1.0]), INVALID]);
    assert!(first.improved());
    assert_eq!(first.stagnant(), 0);
    let champion = first.champion().unwrap();
    assert_eq!(champion.id(), Id::new(0));
    assert_eq!(champion.value(), 1.0);
    assert_eq!(champion.fitness().values(), [1.0]);

    // In a later generation, after two without one.
    let none = first_of(&objectives, &[INVALID]);
    let invalid = ranked(&objectives, &[INVALID]);
    let batch = || counted(&objectives, &[INVALID]);
    let still_none = none.next(&objectives, batch(), &invalid, None, 1).unwrap();
    assert_eq!(still_none.stagnant(), 2);
    let valid = ranked(&objectives, &[fit(&[7.0])]);
    let found = still_none
        .next(&objectives, batch(), &valid, valid.first(), 1)
        .unwrap();
    assert!(found.improved());
    assert_eq!(found.stagnant(), 0);
    assert_eq!(found.champion().map(|c| c.value()), Some(7.0));
}

#[test]
fn improved_and_stagnant_follow_the_fitness_of_the_champion() {
    let objectives = objectives_of(&[MIN, MAX]);
    let batch = || counted(&objectives, &[INVALID, INVALID]);
    let report = first_of(&objectives, &[fit(&[5.0, 1.0])]);
    assert!(report.improved());

    // The same champion: no improvement.
    let same = ranked(&objectives, &[fit(&[5.0, 1.0])]);
    let report = report
        .next(&objectives, batch(), &same, same.first(), 2)
        .unwrap();
    assert!(!report.improved());
    assert_eq!(report.stagnant(), 1);

    // Another individual with an equal fitness: no improvement.
    let equal = individual(40, fit(&[5.0, 1.0]));
    let report = report
        .next(&objectives, batch(), &same, Some(&equal), 2)
        .unwrap();
    assert!(!report.improved());
    assert_eq!(report.stagnant(), 2);
    assert_eq!(report.champion().map(|c| c.id()), Some(Id::new(40)));

    // Better in the second objective alone: an improvement.
    let better = ranked(&objectives, &[fit(&[5.0, 2.0])]);
    let report = report
        .next(&objectives, batch(), &better, better.first(), 2)
        .unwrap();
    assert!(report.improved());
    assert_eq!(report.stagnant(), 0);
    assert_eq!(report.champion().map(|c| c.value()), Some(5.0));
    assert_eq!(
        report.champion().map(|c| c.fitness().values().to_vec()),
        Some(vec![5.0, 2.0])
    );

    // The champion is kept while the population is worse, or has no valid
    // individual at all.
    let champion = individual(0, fit(&[5.0, 2.0]));
    let worse = ranked(&objectives, &[fit(&[6.0, 9.0]), INVALID]);
    let report = report
        .next(&objectives, batch(), &worse, Some(&champion), 2)
        .unwrap();
    assert!(!report.improved());
    assert_eq!(report.stagnant(), 1);
    let invalid = ranked(&objectives, &[INVALID]);
    let report = report
        .next(&objectives, batch(), &invalid, Some(&champion), 2)
        .unwrap();
    assert_eq!(report.stagnant(), 2);
    assert_eq!(report.generation(), 5);
}

#[test]
fn the_evaluations_are_the_sum_of_the_batches() {
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let champion = population.first();
    let batch = |size: usize| counted(&objectives, &vec![fit(&[1.0]); size]);
    let first = GenerationReport::first(&objectives, batch(5), &population, champion, 3).unwrap();
    assert_eq!(first.evaluations(), 5);
    assert_eq!(first.batch().evaluated(), 5);
    assert_eq!(first.next_batch(), 3);
    let second = first
        .next(&objectives, batch(3), &population, champion, 0)
        .unwrap();
    assert_eq!(second.evaluations(), 8);
    assert_eq!(second.next_batch(), 0);
    let third = second
        .next(&objectives, batch(0), &population, champion, 7)
        .unwrap();
    assert_eq!(third.evaluations(), 8);
    assert_eq!(third.batch().evaluated(), 0);
    assert_eq!(third.next_batch(), 7);
}

#[test]
fn a_report_is_cloned_and_compared_and_shows_its_objectives_by_their_directions() {
    let objectives = objectives_of(&[MIN, MAX]);
    let report = first_of(&objectives, &[fit(&[1.0, 2.0])]);
    assert_eq!(report.clone(), report);
    let other = first_of(&objectives, &[fit(&[1.0, 3.0])]);
    assert!(other != report);
    // The same numbers under other directions are another report.
    let turned = first_of(&objectives_of(&[MIN, MIN]), &[fit(&[1.0, 2.0])]);
    assert!(turned != report);

    let shown = format!("{report:?}");
    assert!(
        shown.contains("directions: [Minimize, Maximize]"),
        "{shown}"
    );
    assert!(shown.contains("generation: 0"), "{shown}");
    // As many directions as objectives, and not as many as there is room for.
    assert_eq!(shown.matches("imize").count(), 2, "{shown}");
}

#[test]
fn a_report_holds_the_directions_of_as_many_objectives_as_the_ceiling() {
    let directions: Vec<Direction> = (0..MAX_OBJECTIVES)
        .map(|index| if index % 3 == 0 { MAX } else { MIN })
        .collect();
    let names: Vec<std::string::String> = (0..MAX_OBJECTIVES).map(|i| format!("o{i}")).collect();
    let named = |turn: usize| {
        let objectives = directions
            .iter()
            .zip(&names)
            .enumerate()
            .map(|(i, (d, name))| {
                let maximized = (*d == MAX) != (i == turn);
                if maximized {
                    Objective::maximize(name).unwrap()
                } else {
                    Objective::minimize(name).unwrap()
                }
            });
        Objectives::new(objectives.collect()).unwrap()
    };
    // No objective is turned with an index that does not exist.
    let objectives = named(MAX_OBJECTIVES);
    let values = vec![1.0; MAX_OBJECTIVES];
    let evaluations = [fit(&values)];
    let population = ranked(&objectives, &evaluations);
    let first = first_of(&objectives, &evaluations);
    let again = first.next(
        &objectives,
        counted(&objectives, &[]),
        &population,
        population.first(),
        0,
    );
    assert!(again.is_ok());
    // Each single direction is remembered, the last one too.
    for turn in 0..MAX_OBJECTIVES {
        let turned = named(turn);
        let refused = first.next(
            &turned,
            counted(&turned, &[]),
            &population,
            population.first(),
            0,
        );
        assert_eq!(refused, broken(SAME_OBJECTIVES), "the objective {turn}");
    }
}

// ---------------------------------------------------------------------------
// The end of the range

// trace: LIM-generations TH-31
#[test]
fn after_the_generation_with_the_largest_number_there_is_no_further_one() {
    // No search of that length is run: a report is moved near the end.
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let champion = population.first();
    let batch = || counted(&objectives, &[fit(&[1.0])]);
    let near = first_of(&objectives, &[fit(&[1.0])]).moved(u32::MAX - 2, 100, 5);
    assert!(!near.is_last());

    let before_last = near
        .next(&objectives, batch(), &population, champion, 9)
        .unwrap();
    assert_eq!(before_last.generation(), u32::MAX - 1);
    assert!(!before_last.is_last());
    assert_eq!(before_last.next_batch(), 9);

    // The last one: it asks for nothing more, whatever it is given.
    let last = before_last
        .next(&objectives, batch(), &population, champion, 9)
        .unwrap();
    assert_eq!(last.generation(), u32::MAX);
    assert!(last.is_last());
    assert_eq!(last.next_batch(), 0);
    assert_eq!(last.evaluations(), 102);
    assert_eq!(last.stagnant(), 7);

    // And no report follows it. Nothing is computed: also what would be a
    // failed check otherwise is not looked at.
    let refused = last.next(&objectives, batch(), &population, champion, 9);
    assert_eq!(refused, Err(ProtocolError::no_further_generation()));
    let refused = last.next(&objectives, batch(), &population, None, 9);
    assert_eq!(refused, Err(ProtocolError::no_further_generation()));
    let others = objectives_of(&[MAX, MAX]);
    let refused = last.next(&others, counted(&others, &[]), &population, champion, 0);
    assert_eq!(refused, Err(ProtocolError::no_further_generation()));
}

// trace: LIM-stagnation TH-31
#[test]
fn stagnant_stays_at_its_largest_value() {
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let champion = population.first();
    let batch = || counted(&objectives, &[]);
    let near = first_of(&objectives, &[fit(&[1.0])]).moved(10, 100, u32::MAX - 1);
    let at = near
        .next(&objectives, batch(), &population, champion, 1)
        .unwrap();
    assert_eq!(at.stagnant(), u32::MAX);
    let still = at
        .next(&objectives, batch(), &population, champion, 1)
        .unwrap();
    assert_eq!(still.stagnant(), u32::MAX);
    assert!(!still.improved());
    // An improvement sets it to 0 from there too.
    let better = ranked(&objectives, &[fit(&[0.5])]);
    let improved = still
        .next(&objectives, batch(), &better, better.first(), 1)
        .unwrap();
    assert_eq!(improved.stagnant(), 0);
}

// trace: LIM-evaluations TH-31
#[test]
fn the_evaluations_stay_at_their_largest_value() {
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let champion = population.first();
    let batch = |size: usize| counted(&objectives, &vec![fit(&[1.0]); size]);
    let near = first_of(&objectives, &[fit(&[1.0])]).moved(10, u64::MAX - 5, 0);
    // Up to the largest value exactly.
    let exact = near
        .next(&objectives, batch(5), &population, champion, 1)
        .unwrap();
    assert_eq!(exact.evaluations(), u64::MAX);
    // Past it: it stays, and does not start again from 0.
    let past = near
        .next(&objectives, batch(6), &population, champion, 1)
        .unwrap();
    assert_eq!(past.evaluations(), u64::MAX);
    let still = past
        .next(&objectives, batch(3), &population, champion, 1)
        .unwrap();
    assert_eq!(still.evaluations(), u64::MAX);
    assert_eq!(still.batch().evaluated(), 3);
    // One below it is not yet there.
    let below = near
        .next(&objectives, batch(4), &population, champion, 1)
        .unwrap();
    assert_eq!(below.evaluations(), u64::MAX - 1);
}

// ---------------------------------------------------------------------------
// What cannot be true. Each case alone: every other check holds.

// trace: ENG-14 SAF-19
#[test]
fn objectives_of_another_number_than_before_are_refused() {
    let one = objectives_of(&[MIN]);
    let two = objectives_of(&[MIN, MIN]);
    let first = first_of(&one, &[fit(&[5.0])]);
    // What is handed over fits the two objectives, and its champion is
    // not worse than the one before in the value that both have.
    let evaluations = [fit(&[1.0, 0.0])];
    let population = ranked(&two, &evaluations);
    let refused = first.next(
        &two,
        counted(&two, &evaluations),
        &population,
        population.first(),
        1,
    );
    assert_eq!(refused, broken(SAME_OBJECTIVES));
    // The other way round.
    let first = first_of(&two, &[fit(&[5.0, 0.0])]);
    let evaluations = [fit(&[1.0])];
    let population = ranked(&one, &evaluations);
    let refused = first.next(
        &one,
        counted(&one, &evaluations),
        &population,
        population.first(),
        1,
    );
    assert_eq!(refused, broken(SAME_OBJECTIVES));
}

// trace: ENG-14 SAF-19
#[test]
fn objectives_with_another_direction_than_before_are_refused() {
    let evaluations = [fit(&[5.0, 5.0])];
    for (before, after) in [
        ([MIN, MIN], [MAX, MIN]),
        ([MIN, MIN], [MIN, MAX]),
        ([MAX, MIN], [MIN, MIN]),
        ([MIN, MAX], [MAX, MIN]),
    ] {
        let (before, after) = (objectives_of(&before), objectives_of(&after));
        let first = first_of(&before, &evaluations);
        // The same population and the same champion: in every direction
        // the champion is as good as before, and as the population.
        let population = ranked(&after, &evaluations);
        let refused = first.next(
            &after,
            counted(&after, &evaluations),
            &population,
            population.first(),
            1,
        );
        assert_eq!(refused, broken(SAME_OBJECTIVES));
        // The same directions under other names are accepted: a name
        // changes nothing that a report computes.
        let renamed = Objectives::new(
            before
                .iter()
                .zip(["x", "y"])
                .map(|(objective, name)| match objective.direction() {
                    Direction::Minimize => Objective::minimize(name).unwrap(),
                    Direction::Maximize => Objective::maximize(name).unwrap(),
                })
                .collect(),
        )
        .unwrap();
        let accepted = first.next(
            &renamed,
            counted(&renamed, &evaluations),
            &population,
            population.first(),
            1,
        );
        assert!(accepted.is_ok());
    }
}

// trace: ENG-14 SAF-19 SAF-22
#[test]
fn a_fitness_of_another_width_in_the_population_is_refused() {
    let one = objectives_of(&[MIN]);
    let two = objectives_of(&[MIN, MIN]);
    let batch = counted(&one, &[]);
    // A champion that is not worse than anyone, by the value that all have.
    let champion = individual(9, fit(&[0.0]));
    for evaluations in [
        // Too wide, as the only one, as the first, and as the last.
        vec![fit(&[1.0, 2.0])],
        vec![fit(&[1.0, 2.0]), fit(&[3.0])],
        vec![fit(&[1.0]), fit(&[3.0, 2.0])],
        // Of no values.
        vec![fit(&[1.0]), fit(&[])],
        vec![fit(&[])],
    ] {
        // Sorted under the objectives of one value: the order holds.
        let population = ranked(&one, &evaluations);
        let refused = GenerationReport::first(&one, batch.clone(), &population, Some(&champion), 1);
        assert_eq!(refused, broken(POPULATION_WIDTH), "{evaluations:?}");
    }
    // Too narrow.
    let champion = individual(9, fit(&[0.0, 0.0]));
    let population = ranked(&two, &[fit(&[1.0, 2.0]), fit(&[3.0])]);
    let refused =
        GenerationReport::first(&two, counted(&two, &[]), &population, Some(&champion), 1);
    assert_eq!(refused, broken(POPULATION_WIDTH));
    // An invalid individual has no width, and is none of these.
    let population = ranked(&one, &[fit(&[1.0]), INVALID]);
    assert!(GenerationReport::first(&one, batch, &population, Some(&champion_of(&one)), 1).is_ok());
}

/// A champion of one value that no individual of these tests is better than.
fn champion_of(objectives: &Objectives) -> Individual<()> {
    let value = match objectives.first().direction() {
        Direction::Minimize => f64::MIN,
        Direction::Maximize => f64::MAX,
    };
    individual(99, fit(&[value]))
}

// trace: ENG-14 SAF-19 SAF-22
#[test]
fn a_population_in_the_order_of_other_objectives_is_refused() {
    let evaluations = [fit(&[1.0]), fit(&[2.0]), INVALID];
    for (sorted_under, given) in [(MIN, MAX), (MAX, MIN)] {
        let sorted_under = objectives_of(&[sorted_under]);
        let given = objectives_of(&[given]);
        let population = ranked(&sorted_under, &evaluations);
        let champion = champion_of(&given);
        let batch = counted(&given, &[]);
        let refused =
            GenerationReport::first(&given, batch.clone(), &population, Some(&champion), 1);
        assert_eq!(refused, broken(POPULATION_ORDER));
        // Under the objectives that sorted it, it is accepted.
        let population = ranked(&given, &evaluations);
        assert!(GenerationReport::first(&given, batch, &population, Some(&champion), 1).is_ok());
    }
    // Out of order in the second objective alone.
    let sorted_under = objectives_of(&[MIN, MIN]);
    let given = objectives_of(&[MIN, MAX]);
    let population = ranked(&sorted_under, &[fit(&[1.0, 1.0]), fit(&[1.0, 2.0])]);
    let champion = individual(9, fit(&[0.0, 0.0]));
    let refused = GenerationReport::first(
        &given,
        counted(&given, &[]),
        &population,
        Some(&champion),
        1,
    );
    assert_eq!(refused, broken(POPULATION_ORDER));
    // Individuals that rank equal under the objectives are in order either
    // way: the rule for ties is not a matter of the report.
    let one = objectives_of(&[MIN]);
    let tied = [fit(&[1.0]), fit(&[1.0])];
    for ties in [Ties::Older, Ties::Newer] {
        let individuals = vec![
            individual(0, tied[0].clone()),
            individual(1, tied[1].clone()),
        ];
        let population = Ranking::sort(&one, ties, individuals);
        let report =
            GenerationReport::first(&one, counted(&one, &[]), &population, population.first(), 1);
        assert!(report.is_ok());
    }
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_without_a_fitness_is_refused() {
    let objectives = objectives_of(&[MIN]);
    let champion = individual(9, INVALID);
    for evaluations in [&[][..], &[INVALID], &[fit(&[1.0])]] {
        let population = ranked(&objectives, evaluations);
        let batch = counted(&objectives, &[]);
        let refused = GenerationReport::first(&objectives, batch, &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_VALID));
    }
    // In a later generation too.
    let first = first_of(&objectives, &[INVALID]);
    let population = ranked(&objectives, &[INVALID]);
    let batch = counted(&objectives, &[]);
    let refused = first.next(&objectives, batch, &population, population.first(), 1);
    assert_eq!(refused, broken(CHAMPION_VALID));
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_with_a_fitness_of_another_width_is_refused() {
    let one = objectives_of(&[MIN]);
    let population = ranked(&one, &[INVALID]);
    for values in [&[][..], &[1.0, 2.0]] {
        let champion = individual(9, fit(values));
        let refused =
            GenerationReport::first(&one, counted(&one, &[]), &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_WIDTH), "{values:?}");
    }
    let two = objectives_of(&[MIN, MAX]);
    let population = ranked(&two, &[]);
    for values in [&[1.0][..], &[1.0, 2.0, 3.0]] {
        let champion = individual(9, fit(values));
        let refused =
            GenerationReport::first(&two, counted(&two, &[]), &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_WIDTH), "{values:?}");
    }
}

// trace: ENG-14 SAF-19
#[test]
fn no_champion_where_the_report_before_had_one_is_refused() {
    let objectives = objectives_of(&[MIN]);
    let first = first_of(&objectives, &[fit(&[1.0])]);
    assert!(first.champion().is_some());
    // The population has no valid individual, so nothing else is amiss.
    for evaluations in [&[][..], &[INVALID]] {
        let population = ranked(&objectives, evaluations);
        let batch = counted(&objectives, &[]);
        let refused = first.next(&objectives, batch, &population, None, 1);
        assert_eq!(refused, broken(CHAMPION_KEPT));
    }
}

// trace: ENG-14 SAF-19
#[test]
fn no_champion_where_the_population_has_a_valid_individual_is_refused() {
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[INVALID, fit(&[1.0])]);
    let batch = || counted(&objectives, &[]);
    let refused = GenerationReport::first(&objectives, batch(), &population, None, 1);
    assert_eq!(refused, broken(CHAMPION_SEEN));
    // In a later generation, after one without a champion.
    let first = first_of(&objectives, &[INVALID]);
    let refused = first.next(&objectives, batch(), &population, None, 1);
    assert_eq!(refused, broken(CHAMPION_SEEN));
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_that_is_worse_than_the_champion_before_is_refused() {
    for (direction, before, after) in [(MIN, 1.0, 2.0), (MAX, 2.0, 1.0)] {
        let objectives = objectives_of(&[direction]);
        let first = first_of(&objectives, &[fit(&[before])]);
        // The population has no valid individual, so nothing else is amiss.
        let population = ranked(&objectives, &[INVALID]);
        let batch = counted(&objectives, &[]);
        let champion = individual(9, fit(&[after]));
        let refused = first.next(&objectives, batch, &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_NOT_WORSE));
    }
    // Worse in the second objective alone.
    let objectives = objectives_of(&[MIN, MIN]);
    let first = first_of(&objectives, &[fit(&[1.0, 1.0])]);
    let champion = individual(9, fit(&[1.0, 2.0]));
    let population = ranked(&objectives, &[]);
    let refused = first.next(
        &objectives,
        counted(&objectives, &[]),
        &population,
        Some(&champion),
        1,
    );
    assert_eq!(refused, broken(CHAMPION_NOT_WORSE));
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_that_is_worse_than_the_first_of_the_population_is_refused() {
    for (direction, leader, champion) in [(MIN, 1.0, 2.0), (MAX, 2.0, 1.0)] {
        let objectives = objectives_of(&[direction]);
        let population = ranked(&objectives, &[fit(&[leader]), INVALID]);
        let champion = individual(9, fit(&[champion]));
        let batch = counted(&objectives, &[]);
        let refused = GenerationReport::first(&objectives, batch, &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_LEADS));
    }
    // In a later generation: the champion before was that same one, so it
    // is not worse than before.
    let objectives = objectives_of(&[MIN]);
    let first = first_of(&objectives, &[fit(&[2.0])]);
    let champion = individual(0, fit(&[2.0]));
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let refused = first.next(
        &objectives,
        counted(&objectives, &[]),
        &population,
        Some(&champion),
        1,
    );
    assert_eq!(refused, broken(CHAMPION_LEADS));
    // A champion that is as good as the first of the population is
    // accepted, and so is a better one.
    for value in [1.0, 0.5] {
        let champion = individual(9, fit(&[value]));
        let batch = counted(&objectives, &[]);
        assert!(
            first
                .next(&objectives, batch, &population, Some(&champion), 1)
                .is_ok()
        );
    }
}

#[test]
fn the_names_of_the_checks_say_what_has_to_hold_and_differ() {
    let names = [
        SAME_OBJECTIVES,
        POPULATION_WIDTH,
        POPULATION_ORDER,
        CHAMPION_VALID,
        CHAMPION_WIDTH,
        CHAMPION_KEPT,
        CHAMPION_SEEN,
        CHAMPION_NOT_WORSE,
        CHAMPION_LEADS,
    ];
    for (index, name) in names.iter().enumerate() {
        assert!(!names[..index].contains(name), "{name}");
        // A statement in lower case, without a full stop: the message of
        // the error puts it into a sentence.
        assert!(
            name.starts_with(|first: char| first.is_ascii_lowercase()),
            "{name}"
        );
        assert!(!name.ends_with('.'), "{name}");
        let message = format!("{}", ProtocolError::broken_invariant(name));
        assert!(message.contains(name), "{message}");
    }
}

// ---------------------------------------------------------------------------
// The two functions against a slow statement of each rule

/// Whether `a` is better than `b`: the first objective in which they
/// differ decides, by its direction.
fn slow_better(objectives: &Objectives, a: &[f64], b: &[f64]) -> bool {
    for (objective, (a, b)) in objectives.iter().zip(a.iter().zip(b)) {
        let (a, b) = match objective.direction() {
            Direction::Minimize => (a, b),
            Direction::Maximize => (b, a),
        };
        if a < b {
            return true;
        }
        if a > b {
            return false;
        }
    }
    false
}

/// What the summary of a population has to say, stated slowly: (valid,
/// distinct, best, median, worst, mean).
type Summary = (u64, u64, Option<f64>, Option<f64>, Option<f64>, Option<f64>);

fn slow_summary(objectives: &Objectives, population: &[Individual<()>]) -> Summary {
    let fitnesses: Vec<&[f64]> = population
        .iter()
        .filter_map(|individual| individual.evaluation().as_ref().ok())
        .map(Fitness::values)
        .collect();
    let bits = |values: &[f64]| values.iter().map(|v| v.to_bits()).collect::<Vec<u64>>();
    let distinct = (0..fitnesses.len())
        .filter(|&i| (0..i).all(|j| bits(fitnesses[j]) != bits(fitnesses[i])))
        .count();
    // The values of the first objective, from the smallest to the largest.
    let mut ascending: Vec<f64> = fitnesses.iter().map(|values| values[0]).collect();
    ascending.sort_by(f64::total_cmp);
    let count = ascending.len();
    let median = (count > 0).then(|| ascending[(count - 1) / 2]);
    // From the best to the worst, which is the order of their ranks.
    let minimized = objectives.first().direction() == Direction::Minimize;
    let ranked: Vec<f64> = if minimized {
        ascending.clone()
    } else {
        ascending.iter().rev().copied().collect()
    };
    let sum = ranked.iter().fold(0.0, |sum, value| sum + value);
    let mean = (count > 0 && f64::is_finite(sum)).then(|| {
        let mean = sum / f64::from(u32::try_from(count).unwrap());
        if mean == 0.0 { 0.0 } else { mean }
    });
    (
        fitnesses.len() as u64,
        distinct as u64,
        ranked.first().copied(),
        median,
        ranked.last().copied(),
        mean,
    )
}

/// One generation as a search could hand it over: its population in no
/// order, the evaluations of its batch, and the size of the next batch.
type Generation = (Vec<(Id, Evaluation)>, Vec<Evaluation>, usize);

fn generations() -> impl Strategy<Value = (Objectives, Ties, Vec<Generation>)> {
    (objectives(), ties()).prop_flat_map(|(objectives, ties)| {
        let width = objectives.len().get();
        let generation = (
            population(width),
            proptest::collection::vec(evaluation(width), 0..=6),
            0..5_usize,
        );
        let generations = proptest::collection::vec(generation, 1..=6);
        (Just(objectives), Just(ties), generations)
    })
}

/// The values of a valid individual.
fn values_of(individual: &Individual<()>) -> &[f64] {
    individual.evaluation().as_ref().unwrap().values()
}

// trace: INV-02 INV-03 TEL-01
#[test]
fn the_reports_of_a_sequence_are_those_of_a_slow_statement_of_each_rule() {
    check(
        0x0601_0002,
        3_000,
        &generations(),
        |(objectives, ties, generations)| {
            let mut last: Option<GenerationReport> = None;
            let mut champion: Option<Individual<()>> = None;
            // The fitness of the champion after each generation so far.
            let mut history: Vec<Option<Vec<f64>>> = Vec::new();
            let mut evaluations = 0_u64;
            for (number, (entries, batch, next_batch)) in generations.into_iter().enumerate() {
                let individuals: Vec<Individual<()>> = entries
                    .into_iter()
                    .map(|(id, evaluation)| Individual::new(id, 0, &[], (), evaluation))
                    .collect();
                let population = Ranking::sort(&objectives, ties, individuals);

                // The champion: the one before, unless the best of the
                // population is better.
                let leader = population.first().filter(|best| best.evaluation().is_ok());
                champion = match (champion, leader) {
                    (None, leader) => leader.cloned(),
                    (Some(before), None) => Some(before),
                    (Some(before), Some(leader)) => {
                        if slow_better(&objectives, values_of(leader), values_of(&before)) {
                            Some(leader.clone())
                        } else {
                            Some(before)
                        }
                    }
                };

                let counts = counted(&objectives, &batch);
                let report = match &last {
                    None => GenerationReport::first(
                        &objectives,
                        counts.clone(),
                        &population,
                        champion.as_ref(),
                        next_batch,
                    ),
                    Some(last) => last.next(
                        &objectives,
                        counts.clone(),
                        &population,
                        champion.as_ref(),
                        next_batch,
                    ),
                };
                let report = match report {
                    Ok(report) => report,
                    Err(error) => {
                        return Err(proptest::test_runner::TestCaseError::fail(format!(
                            "{error}"
                        )));
                    }
                };

                // The run.
                prop_assert_eq!(report.generation() as usize, number);
                evaluations += batch.len() as u64;
                prop_assert_eq!(report.evaluations(), evaluations);
                prop_assert_eq!(report.next_batch(), next_batch as u64);
                prop_assert!(!report.is_last());

                // The batch, and that its counts add up.
                prop_assert_eq!(report.batch(), &counts);
                let batch_counts = report.batch();
                prop_assert_eq!(
                    batch_counts.valid() + batch_counts.faults().total(),
                    batch_counts.evaluated()
                );
                prop_assert_eq!(batch_counts.evaluated(), batch.len() as u64);

                // The population.
                let summary = report.population();
                let slow = slow_summary(&objectives, population.as_slice());
                let got = (
                    summary.valid(),
                    summary.distinct(),
                    summary.best(),
                    summary.median(),
                    summary.worst(),
                    summary.mean(),
                );
                let bits = |number: Option<f64>| number.map(f64::to_bits);
                prop_assert_eq!((got.0, got.1), (slow.0, slow.1));
                prop_assert_eq!(bits(got.2), bits(slow.2), "best: {:?} and {:?}", got, slow);
                prop_assert_eq!(
                    bits(got.3),
                    bits(slow.3),
                    "median: {:?} and {:?}",
                    got,
                    slow
                );
                prop_assert_eq!(bits(got.4), bits(slow.4), "worst: {:?} and {:?}", got, slow);
                prop_assert_eq!(bits(got.5), bits(slow.5), "mean: {:?} and {:?}", got, slow);
                // No number of a report is anything but finite.
                for number in [got.2, got.3, got.4, got.5].into_iter().flatten() {
                    prop_assert!(number.is_finite());
                }

                // The champion.
                let now = champion.as_ref().map(|c| values_of(c).to_vec());
                match (report.champion(), champion.as_ref()) {
                    (None, None) => {}
                    (Some(held), Some(given)) => {
                        prop_assert_eq!(held.id(), given.id());
                        prop_assert_eq!(held.fitness().values(), values_of(given));
                        prop_assert_eq!(held.value().to_bits(), values_of(given)[0].to_bits());
                        prop_assert!(held.value().is_finite());
                    }
                    (held, given) => prop_assert!(false, "{:?} and {:?}", held, given),
                }
                let improved = match (history.last(), &now) {
                    (_, None) => false,
                    (None | Some(None), Some(_)) => true,
                    (Some(Some(before)), Some(now)) => slow_better(&objectives, now, before),
                };
                prop_assert_eq!(report.improved(), improved);
                history.push(now);
                // Generations since the fitness of the champion last improved,
                // counted back through all of them.
                let last_improvement = (0..history.len()).rev().find(|&at| match &history[at] {
                    None => false,
                    Some(fitness) => match at.checked_sub(1).map(|before| &history[before]) {
                        None | Some(None) => true,
                        Some(Some(before)) => slow_better(&objectives, fitness, before),
                    },
                });
                let stagnant = match last_improvement {
                    Some(at) => history.len() - 1 - at,
                    None => history.len(),
                };
                prop_assert_eq!(report.stagnant() as usize, stagnant);

                last = Some(report);
            }
            Ok(())
        },
    );
}
