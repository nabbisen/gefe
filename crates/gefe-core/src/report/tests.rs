use std::format;
use std::vec;
use std::vec::Vec;

use proptest::prelude::{Just, Strategy, prop_assert, prop_assert_eq, prop_oneof};
use proptest::sample::select;
use proptest::strategy::BoxedStrategy;

use super::{
    BATCH_ANNOUNCED, BATCH_OBJECTIVES, BatchCounts, CHAMPION_EXISTS, CHAMPION_IS_BEST,
    CHAMPION_LEADS, CHAMPION_SEEN, CHAMPION_VALID, CHAMPION_WIDTH, GenerationReport,
    POPULATION_EVALUATED, POPULATION_WIDTH, SAME_OBJECTIVES, median,
};
use crate::generators::{at_least, count, evaluation, fault, objectives, ties};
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
        // The report of the generation with the largest number gives no
        // next batch.
        if generation == u32::MAX {
            moved.next_batch = 0;
        }
        moved
    }
}

/// The objectives with the given directions, the first the most important.
fn objectives_of(directions: &[Direction]) -> Objectives {
    let named = directions.iter().enumerate().map(|(at, direction)| {
        let name = format!("o{at}");
        match direction {
            Direction::Minimize => Objective::minimize(&name).unwrap(),
            Direction::Maximize => Objective::maximize(&name).unwrap(),
        }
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

/// The counts of the given evaluations, for a batch of as many candidates.
fn counted(objectives: &Objectives, evaluations: &[Evaluation]) -> BatchCounts {
    let batch = vec![(); evaluations.len()];
    BatchCounts::check(objectives, &batch, evaluations).unwrap()
}

/// The counts of a batch of `size` candidates of which none is valid.
fn all_invalid(objectives: &Objectives, size: usize) -> BatchCounts {
    counted(objectives, &vec![INVALID; size])
}

/// The counts of a batch of `size` candidates of which each is valid.
fn all_valid(objectives: &Objectives, size: usize) -> BatchCounts {
    let values = vec![1.0; objectives.len().get()];
    counted(objectives, &vec![fit(&values); size])
}

/// The size of the next batch that the reports of `first_of` give.
const NEXT: usize = 3;

/// The report of a generation 0 whose whole batch became its population, and
/// whose best valid individual is the champion. It gives a next batch of
/// `next`.
fn first_with(
    objectives: &Objectives,
    evaluations: &[Evaluation],
    next: usize,
) -> GenerationReport {
    let population = ranked(objectives, evaluations);
    let champion = population.first().filter(|best| best.evaluation().is_ok());
    let batch = counted(objectives, evaluations);
    GenerationReport::first(batch, &population, champion, next).unwrap()
}

/// As `first_with`, with a next batch of `NEXT`.
fn first_of(objectives: &Objectives, evaluations: &[Evaluation]) -> GenerationReport {
    first_with(objectives, evaluations, NEXT)
}

fn broken(check: &'static str) -> Result<GenerationReport, ProtocolError> {
    Err(ProtocolError::broken_invariant(check))
}

// ---------------------------------------------------------------------------
// The check of a batch

// trace: ENG-14 SAF-19
#[test]
fn evaluations_of_another_number_than_the_batch_are_refused_with_both_sizes() {
    let objectives = objectives_of(&[MIN]);
    let evaluations = [fit(&[1.0]), INVALID, fit(&[2.0])];
    // Too few, and too many.
    assert_eq!(
        BatchCounts::check(&objectives, &[(); 4], &evaluations),
        Err(ProtocolError::batch_size(4, 3))
    );
    assert_eq!(
        BatchCounts::check(&objectives, &[(); 2], &evaluations),
        Err(ProtocolError::batch_size(2, 3))
    );
    assert_eq!(
        BatchCounts::check(&objectives, &[()], &[]),
        Err(ProtocolError::batch_size(1, 0))
    );
    // As many as the batch has candidates are accepted. The candidates are
    // of any type, and are not read.
    assert!(BatchCounts::check(&objectives, &[(); 3], &evaluations).is_ok());
    assert_eq!(
        BatchCounts::check(&objectives, &["a", "b", "c"], &evaluations),
        BatchCounts::check(&objectives, &[7_u8, 7, 7], &evaluations)
    );
}

// trace: ENG-14 SAF-19
#[test]
fn a_batch_of_no_candidates_is_refused_because_nothing_was_asked() {
    let objectives = objectives_of(&[MIN]);
    let nothing: [(); 0] = [];
    assert_eq!(
        BatchCounts::check(&objectives, &nothing, &[]),
        Err(ProtocolError::nothing_asked())
    );
    // Before the number of the evaluations is looked at.
    assert_eq!(
        BatchCounts::check(&objectives, &nothing, &[fit(&[1.0]), INVALID]),
        Err(ProtocolError::nothing_asked())
    );
    // So the counts of a batch are of at least one candidate.
    let one = BatchCounts::check(&objectives, &[()], &[INVALID]).unwrap();
    assert_eq!(one.evaluated(), 1);
}

// trace: ENG-14 SAF-19
#[test]
fn a_fitness_of_another_width_is_refused_with_the_index_of_the_first() {
    let two = objectives_of(&[MIN, MAX]);
    // Too narrow, at the index 1. The one at 3 is not reached.
    let narrow = [fit(&[1.0, 2.0]), fit(&[1.0]), INVALID, fit(&[3.0])];
    assert_eq!(
        BatchCounts::check(&two, &[(); 4], &narrow),
        Err(ProtocolError::fitness_width(1, 2, 1))
    );
    // Too wide, at the index 2, after an invalid one, which has no width.
    let wide = [fit(&[1.0, 2.0]), INVALID, fit(&[1.0, 2.0, 3.0])];
    assert_eq!(
        BatchCounts::check(&two, &[(); 3], &wide),
        Err(ProtocolError::fitness_width(2, 2, 3))
    );
    // Of one objective.
    let one = objectives_of(&[MAX]);
    assert_eq!(
        BatchCounts::check(&one, &[()], &[fit(&[1.0, 2.0])]),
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
            BatchCounts::check(&objectives, &[(); 2], &[INVALID, none.clone()]),
            Err(ProtocolError::fitness_width(1, width, 0))
        );
    }
}

#[test]
fn the_number_of_the_evaluations_is_checked_before_their_widths() {
    let objectives = objectives_of(&[MIN]);
    let evaluations = [fit(&[1.0, 2.0]), fit(&[1.0])];
    assert_eq!(
        BatchCounts::check(&objectives, &[(); 3], &evaluations),
        Err(ProtocolError::batch_size(3, 2))
    );
    assert_eq!(
        BatchCounts::check(&objectives, &[(); 2], &evaluations),
        Err(ProtocolError::fitness_width(0, 1, 2))
    );
}

// trace: ENG-12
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
    assert_eq!(counts.best(), Some(&Fitness::new(&[1.0]).unwrap()));
}

// trace: ENG-12 ENG-14
#[test]
fn the_best_of_a_batch_is_its_best_valid_candidate_under_the_objectives() {
    let best_of = |directions: &[Direction], evaluations: &[Evaluation]| {
        let counts = counted(&objectives_of(directions), evaluations);
        counts.best().map(|best| best.values().to_vec())
    };
    // Nothing where no candidate is valid.
    assert_eq!(best_of(&[MIN], &[INVALID]), None);
    assert_eq!(
        best_of(&[MAX], &[INVALID, Err(Fault::Budget), INVALID]),
        None
    );
    // The only valid one, wherever it is.
    assert_eq!(best_of(&[MIN], &[fit(&[4.0])]), Some(vec![4.0]));
    assert_eq!(best_of(&[MIN], &[INVALID, fit(&[4.0])]), Some(vec![4.0]));
    assert_eq!(best_of(&[MIN], &[fit(&[4.0]), INVALID]), Some(vec![4.0]));
    // The smallest where the objective is minimized and the largest where
    // it is maximized, as the first, in the middle, and as the last.
    for order in [[1.0, 2.0, 3.0], [2.0, 1.0, 3.0], [3.0, 2.0, 1.0]] {
        let evaluations = order.map(|value| fit(&[value]));
        assert_eq!(best_of(&[MIN], &evaluations), Some(vec![1.0]), "{order:?}");
        assert_eq!(best_of(&[MAX], &evaluations), Some(vec![3.0]), "{order:?}");
    }
    // A later objective decides between two that are equal in the first,
    // by its own direction.
    let evaluations = [fit(&[1.0, 5.0]), fit(&[1.0, 7.0]), fit(&[2.0, 9.0])];
    assert_eq!(best_of(&[MIN, MIN], &evaluations), Some(vec![1.0, 5.0]));
    assert_eq!(best_of(&[MIN, MAX], &evaluations), Some(vec![1.0, 7.0]));
    assert_eq!(best_of(&[MAX, MIN], &evaluations), Some(vec![2.0, 9.0]));
    // A zero has no sign in a fitness.
    assert_eq!(
        best_of(&[MIN], &[fit(&[-0.0]), fit(&[0.0])]).map(|best| best[0].to_bits()),
        Some(0.0_f64.to_bits())
    );
}

/// Objectives, and the evaluations of a batch of one to twenty candidates.
fn batches() -> impl Strategy<Value = (Objectives, Vec<Evaluation>)> {
    objectives().prop_flat_map(|objectives| {
        let width = objectives.len().get();
        let batch = proptest::collection::vec(evaluation(width), 1..=20);
        (Just(objectives), batch)
    })
}

/// The values of the valid candidates of a batch, in its order.
fn valid_of(evaluations: &[Evaluation]) -> Vec<&[f64]> {
    let valid = evaluations.iter().filter_map(|e| e.as_ref().ok());
    valid.map(Fitness::values).collect()
}

/// The best of the batch, said slowly: a valid candidate that no valid
/// candidate is better than. Where several are, they have the same values.
fn slow_best<'a>(objectives: &Objectives, evaluations: &'a [Evaluation]) -> Option<&'a [f64]> {
    let valid = valid_of(evaluations);
    let unbeaten = |candidate: &&[f64]| {
        !valid
            .iter()
            .any(|other| slow_better(objectives, other, candidate))
    };
    valid.iter().copied().find(unbeaten)
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_batches_makes_the_batches_that_are_hard() {
    let strategy = batches();
    let some = |seed: u64, holds: &dyn Fn(&Objectives, &[Evaluation]) -> bool| {
        count(seed, &strategy, |(objectives, evaluations)| {
            holds(objectives, evaluations)
        })
    };
    at_least(
        some(0x0601_0030, &|_, evaluations| {
            valid_of(evaluations).is_empty()
        }),
        BATCH_CLASSES[0],
        "a batch without a valid candidate",
    );
    at_least(
        some(0x0601_0031, &|_, evaluations| {
            valid_of(evaluations).len() == evaluations.len()
        }),
        BATCH_CLASSES[1],
        "a batch of valid candidates alone",
    );
    at_least(
        some(0x0601_0032, &|objectives, evaluations| {
            let valid = valid_of(evaluations);
            valid.len() >= 2 && slow_best(objectives, evaluations) != valid.first().copied()
        }),
        BATCH_CLASSES[2],
        "a best candidate that is not the first valid one",
    );
    at_least(
        some(0x0601_0033, &|objectives, evaluations| {
            let best = slow_best(objectives, evaluations);
            let valid = valid_of(evaluations);
            valid.iter().filter(|values| Some(**values) == best).count() >= 2
        }),
        BATCH_CLASSES[3],
        "two candidates that are both the best",
    );
    at_least(
        some(0x0601_0034, &|objectives, evaluations| {
            // The best in the first objective alone is another candidate
            // than the best: a later objective decides.
            let Some(best) = slow_best(objectives, evaluations) else {
                return false;
            };
            valid_of(evaluations)
                .iter()
                .any(|values| values[0].to_bits() == best[0].to_bits() && *values != best)
        }),
        BATCH_CLASSES[4],
        "a best candidate that a later objective alone tells from another",
    );
    at_least(
        some(0x0601_0035, &|_, evaluations| evaluations.len() == 1),
        BATCH_CLASSES[5],
        "a batch of one candidate",
    );
}

/// The least number of batches of each class, of 2,000: the mean of the
/// counts of eight seeds, less five standard deviations.
const BATCH_CLASSES: [u32; 6] = [60, 120, 1_190, 100, 210, 50];

// trace: INV-03 TEL-01
#[test]
fn the_counts_of_a_batch_add_up_and_are_those_of_a_slow_count() {
    check(
        0x0601_0001,
        5_000,
        &batches(),
        |(objectives, evaluations)| {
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
            // The best of the batch.
            let best = counts.best().map(Fitness::values);
            prop_assert_eq!(best, slow_best(&objectives, &evaluations));
            Ok(())
        },
    );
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
fn the_direction_of_a_report_is_that_of_the_first_objective() {
    for directions in [&[MIN][..], &[MAX], &[MAX, MIN], &[MIN, MAX, MAX]] {
        let objectives = objectives_of(directions);
        let values = vec![1.0; directions.len()];
        let first = first_of(&objectives, &[fit(&values)]);
        assert_eq!(first.direction(), directions[0]);
        // And of every report after it.
        let population = ranked(&objectives, &[fit(&values)]);
        let batch = all_invalid(&objectives, NEXT);
        let second = first.next(batch, &population, population.first(), 1);
        assert_eq!(second.unwrap().direction(), directions[0]);
    }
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
fn the_median_of_every_small_count_is_that_of_a_slow_statement() {
    assert_eq!(median(&[]), None);
    for count in 1..=9_u32 {
        // Different values, and then pairs of equal ones.
        for step in [1, 2] {
            let ascending: Vec<f64> = (0..count).map(|at| f64::from(at / step) - 3.0).collect();
            let descending: Vec<f64> = ascending.iter().rev().copied().collect();
            // The middle one, or the lower of the two middle ones, counted
            // from the smallest.
            let slow = ascending[(ascending.len() - 1) / 2];
            // By its bits: one of the values is a zero, and a negative
            // zero would compare as equal to it.
            let slow = Some(slow.to_bits());
            assert_eq!(median(&ascending).map(f64::to_bits), slow, "{ascending:?}");
            assert_eq!(
                median(&descending).map(f64::to_bits),
                slow,
                "{descending:?}"
            );
        }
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

// trace: ENG-12
#[test]
fn a_population_without_a_valid_individual_has_no_numbers() {
    let objectives = objectives_of(&[MIN]);
    let mut reports = vec![
        first_of(&objectives, &[INVALID]),
        first_of(&objectives, &[INVALID, Err(Fault::Budget), INVALID]),
    ];
    // A population of no individuals at all.
    let nobody = ranked(&objectives, &[]);
    let batch = all_invalid(&objectives, 2);
    reports.push(GenerationReport::first(batch, &nobody, None, 1).unwrap());
    for report in reports {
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

#[test]
fn a_mean_can_lie_outside_the_range_from_the_worst_to_the_best_by_more_with_more_individuals() {
    // The documentation of `mean` says so, with the first of these numbers.
    // How far the mean of individuals of 0.1 is from 0.1, in units in the
    // last place: one above for three of them, and 102 below for a thousand.
    for (individuals, above, below) in [(3_usize, 1_u64, 0_u64), (1_000, 0, 102)] {
        let report = first_of(&objectives_of(&[MIN]), &vec![fit(&[0.1]); individuals]);
        let summary = report.population();
        assert_eq!(summary.best(), Some(0.1));
        assert_eq!(summary.worst(), Some(0.1));
        let mean = summary.mean().unwrap();
        let exact = 0.1_f64.to_bits();
        assert_eq!(
            mean.to_bits(),
            exact + above - below,
            "{individuals}: {mean}"
        );
    }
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

    // While there is no champion, it is one more than the generation.
    let population = ranked(&objectives, &[INVALID]);
    let batch = all_invalid(&objectives, NEXT);
    let second = first.next(batch, &population, None, 1).unwrap();
    assert_eq!((second.generation(), second.stagnant()), (1, 2));
    assert!(!second.improved());
    let batch = all_invalid(&objectives, 1);
    let third = second.next(batch, &population, None, 1).unwrap();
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
    let batch = all_invalid(&objectives, NEXT);
    let still_none = none.next(batch, &invalid, None, 1).unwrap();
    assert_eq!(still_none.stagnant(), 2);
    let valid = ranked(&objectives, &[fit(&[7.0])]);
    let batch = counted(&objectives, &[fit(&[7.0])]);
    let found = still_none.next(batch, &valid, valid.first(), 1).unwrap();
    assert!(found.improved());
    assert_eq!(found.stagnant(), 0);
    assert_eq!(found.champion().map(|c| c.value()), Some(7.0));
}

#[test]
fn improved_and_stagnant_follow_the_fitness_of_the_champion() {
    let objectives = objectives_of(&[MIN, MAX]);
    let nothing_valid = |size: usize| all_invalid(&objectives, size);
    let one_valid = |values: &[f64]| counted(&objectives, &[fit(values), INVALID]);
    let report = first_of(&objectives, &[fit(&[5.0, 1.0])]);
    assert!(report.improved());

    // The same champion: no improvement.
    let same = ranked(&objectives, &[fit(&[5.0, 1.0])]);
    let report = report
        .next(nothing_valid(NEXT), &same, same.first(), 2)
        .unwrap();
    assert!(!report.improved());
    assert_eq!(report.stagnant(), 1);

    // Another individual with an equal fitness: no improvement.
    let equal = individual(40, fit(&[5.0, 1.0]));
    let report = report
        .next(one_valid(&[5.0, 1.0]), &same, Some(&equal), 2)
        .unwrap();
    assert!(!report.improved());
    assert_eq!(report.stagnant(), 2);
    assert_eq!(report.champion().map(|c| c.id()), Some(Id::new(40)));

    // Better in the second objective alone: an improvement.
    let better = ranked(&objectives, &[fit(&[5.0, 2.0])]);
    let report = report
        .next(one_valid(&[5.0, 2.0]), &better, better.first(), 2)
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
        .next(one_valid(&[6.0, 9.0]), &worse, Some(&champion), 2)
        .unwrap();
    assert!(!report.improved());
    assert_eq!(report.stagnant(), 1);
    let invalid = ranked(&objectives, &[INVALID]);
    let report = report
        .next(nothing_valid(2), &invalid, Some(&champion), 2)
        .unwrap();
    assert_eq!(report.stagnant(), 2);
    assert_eq!(report.generation(), 5);
}

#[test]
fn the_evaluations_are_the_sum_of_the_batches() {
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let champion = population.first();
    let batch = |size: usize| all_valid(&objectives, size);
    let first = GenerationReport::first(batch(5), &population, champion, 3).unwrap();
    assert_eq!(first.evaluations(), 5);
    assert_eq!(first.batch().evaluated(), 5);
    assert_eq!(first.next_batch(), 3);
    let second = first.next(batch(3), &population, champion, 4).unwrap();
    assert_eq!(second.evaluations(), 8);
    assert_eq!(second.next_batch(), 4);
    let third = second.next(batch(4), &population, champion, 0).unwrap();
    assert_eq!(third.evaluations(), 12);
    assert_eq!(third.batch().evaluated(), 4);
    assert_eq!(third.next_batch(), 0);
}

#[test]
fn a_report_is_cloned_and_compared_and_shows_its_objectives_by_their_directions() {
    let objectives = objectives_of(&[MIN, MAX]);
    let report = first_of(&objectives, &[fit(&[1.0, 2.0])]);
    assert_eq!(report.clone(), report);
    let other = first_of(&objectives, &[fit(&[1.0, 3.0])]);
    assert!(other != report);
    // The same numbers under another direction of the second objective are
    // another report, though every method gives the same.
    let turned = first_of(&objectives_of(&[MIN, MIN]), &[fit(&[1.0, 2.0])]);
    assert!(turned != report);
    assert_eq!(turned.direction(), report.direction());
    assert_eq!(turned.population(), report.population());
    assert_eq!(turned.champion(), report.champion());

    let shown = format!("{report:?}");
    assert!(
        shown.contains("directions: [Minimize, Maximize]"),
        "{shown}"
    );
    assert!(shown.contains("generation: 0"), "{shown}");
    // As many directions as objectives, and not as many as there is room
    // for: once for the report, and once for the counts of its batch.
    assert_eq!(shown.matches("imize").count(), 4, "{shown}");
    assert_eq!(shown.matches("[Minimize, Maximize]").count(), 2, "{shown}");
}

// trace: TH-26
#[test]
fn a_report_holds_the_directions_of_as_many_objectives_as_the_ceiling() {
    // The objectives of the ceiling, and the same with the one at `turn`
    // in the other direction.
    let directions = |turn: usize| -> Vec<Direction> {
        (0..MAX_OBJECTIVES)
            .map(|index| {
                if (index % 3 == 0) != (index == turn) {
                    MAX
                } else {
                    MIN
                }
            })
            .collect()
    };
    // No objective is turned with an index that does not exist.
    let objectives = objectives_of(&directions(MAX_OBJECTIVES));
    let values = vec![1.0; MAX_OBJECTIVES];
    let evaluations = [fit(&values)];
    let first = first_of(&objectives, &evaluations);
    let population = ranked(&objectives, &evaluations);
    let again = first.next(
        all_invalid(&objectives, NEXT),
        &population,
        population.first(),
        0,
    );
    assert!(again.is_ok());
    // Each single direction is remembered, the last one too.
    for turn in 0..MAX_OBJECTIVES {
        let turned = objectives_of(&directions(turn));
        let population = ranked(&turned, &evaluations);
        let refused = first.next(
            all_invalid(&turned, NEXT),
            &population,
            population.first(),
            0,
        );
        assert_eq!(refused, broken(SAME_OBJECTIVES), "the objective {turn}");
    }
}

// ---------------------------------------------------------------------------
// The last generation, and the counters at the end of their range

// trace: LIM-generations TH-31 SAF-26
#[test]
fn after_the_generation_with_the_largest_number_there_is_no_further_one() {
    // No search of that length is run: a report is moved near the end.
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let champion = population.first();
    let batch = |size: usize| all_invalid(&objectives, size);
    let near = first_of(&objectives, &[fit(&[1.0])]).moved(u32::MAX - 2, 100, 5);

    let before_last = near.next(batch(NEXT), &population, champion, 9).unwrap();
    assert_eq!(before_last.generation(), u32::MAX - 1);
    assert_eq!(before_last.next_batch(), 9);

    // The last one: it asks for nothing more, whatever it is given.
    let last = before_last
        .next(batch(9), &population, champion, 9)
        .unwrap();
    assert_eq!(last.generation(), u32::MAX);
    assert_eq!(last.next_batch(), 0);
    assert_eq!(last.evaluations(), 112);
    assert_eq!(last.stagnant(), 7);

    // And no report follows it. Nothing is computed: also what would be a
    // failed check otherwise is not looked at.
    let refused = last.next(batch(9), &population, champion, 9);
    assert_eq!(refused, Err(ProtocolError::no_further_generation()));
    let refused = last.next(batch(1), &population, None, 9);
    assert_eq!(refused, Err(ProtocolError::no_further_generation()));
    let others = objectives_of(&[MAX, MAX]);
    let other_population = ranked(&others, &[fit(&[1.0, 1.0])]);
    let refused = last.next(all_invalid(&others, 1), &other_population, None, 0);
    assert_eq!(refused, Err(ProtocolError::no_further_generation()));
}

// trace: ENG-14
#[test]
fn after_a_report_with_a_next_batch_of_0_there_is_no_further_one() {
    // A search that ends by its own plan, in generation 0 and later.
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let champion = population.first();
    let batch = |size: usize| all_invalid(&objectives, size);

    let only = first_with(&objectives, &[fit(&[1.0])], 0);
    assert_eq!(only.next_batch(), 0);
    for size in [1, 2] {
        let refused = only.next(batch(size), &population, champion, 1);
        assert_eq!(refused, Err(ProtocolError::no_further_generation()));
    }
    // Also what would be a failed check otherwise is not looked at.
    let refused = only.next(batch(1), &population, None, 1);
    assert_eq!(refused, Err(ProtocolError::no_further_generation()));

    let first = first_with(&objectives, &[fit(&[1.0])], 2);
    let last = first.next(batch(2), &population, champion, 0).unwrap();
    assert_eq!((last.generation(), last.next_batch()), (1, 0));
    let refused = last.next(batch(2), &population, champion, 2);
    assert_eq!(refused, Err(ProtocolError::no_further_generation()));
    // The report before it can still be continued: a report does not change.
    assert!(first.next(batch(2), &population, champion, 5).is_ok());
}

// trace: LIM-stagnation TH-31 SAF-26
#[test]
fn stagnant_stays_at_its_largest_value() {
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let champion = population.first();
    let near = first_of(&objectives, &[fit(&[1.0])]).moved(10, 100, u32::MAX - 1);
    let at = near
        .next(all_invalid(&objectives, NEXT), &population, champion, 1)
        .unwrap();
    assert_eq!(at.stagnant(), u32::MAX);
    let still = at
        .next(all_invalid(&objectives, 1), &population, champion, 1)
        .unwrap();
    assert_eq!(still.stagnant(), u32::MAX);
    assert!(!still.improved());
    // An improvement sets it to 0 from there too.
    let better = ranked(&objectives, &[fit(&[0.5])]);
    let batch = counted(&objectives, &[fit(&[0.5])]);
    let improved = still.next(batch, &better, better.first(), 1).unwrap();
    assert_eq!(improved.stagnant(), 0);
}

// trace: LIM-evaluations TH-31 SAF-26
#[test]
fn the_evaluations_stay_at_their_largest_value() {
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let champion = population.first();
    let batch = |size: usize| all_invalid(&objectives, size);
    // A report near the end that gives a next batch of `size`.
    let near =
        |size: usize| first_with(&objectives, &[fit(&[1.0])], size).moved(10, u64::MAX - 5, 0);
    // Up to the largest value exactly.
    let exact = near(5).next(batch(5), &population, champion, 1).unwrap();
    assert_eq!(exact.evaluations(), u64::MAX);
    // Past it: it stays, and does not start again from 0.
    let past = near(6).next(batch(6), &population, champion, 3).unwrap();
    assert_eq!(past.evaluations(), u64::MAX);
    let still = past.next(batch(3), &population, champion, 1).unwrap();
    assert_eq!(still.evaluations(), u64::MAX);
    assert_eq!(still.batch().evaluated(), 3);
    // One below it is not yet there.
    let below = near(4).next(batch(4), &population, champion, 1).unwrap();
    assert_eq!(below.evaluations(), u64::MAX - 1);
}

// ---------------------------------------------------------------------------
// What cannot be true. Each case alone: every other check holds.

// trace: ENG-14 SAF-19
#[test]
fn a_population_ranked_under_another_number_of_objectives_than_before_is_refused() {
    let one = objectives_of(&[MIN]);
    let two = objectives_of(&[MIN, MIN]);
    let first = first_of(&one, &[fit(&[5.0])]);
    // What is handed over fits the two objectives, and its champion is
    // not worse than the one before in the value that both have.
    let evaluations = [fit(&[1.0, 0.0]), INVALID, INVALID];
    let population = ranked(&two, &evaluations);
    let refused = first.next(
        counted(&two, &evaluations),
        &population,
        population.first(),
        1,
    );
    assert_eq!(refused, broken(SAME_OBJECTIVES));
    // The other way round.
    let first = first_of(&two, &[fit(&[5.0, 0.0])]);
    let evaluations = [fit(&[1.0]), INVALID, INVALID];
    let population = ranked(&one, &evaluations);
    let refused = first.next(
        counted(&one, &evaluations),
        &population,
        population.first(),
        1,
    );
    assert_eq!(refused, broken(SAME_OBJECTIVES));
}

// trace: ENG-14 SAF-19
#[test]
fn a_population_ranked_under_another_direction_than_before_is_refused() {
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
            all_invalid(&after, NEXT),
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
        let population = ranked(&renamed, &evaluations);
        let accepted = first.next(
            all_invalid(&renamed, NEXT),
            &population,
            population.first(),
            1,
        );
        assert!(accepted.is_ok());
    }
}

// trace: ENG-14 SAF-19 LIM-evaluations
#[test]
fn a_batch_of_another_size_than_the_report_before_gave_is_refused() {
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let champion = population.first();
    let batch = |size: usize| all_invalid(&objectives, size);
    let first = first_of(&objectives, &[fit(&[1.0])]);
    assert_eq!(first.next_batch(), 3);
    // Smaller, and larger.
    for size in [1, 2, 4, 50] {
        let refused = first.next(batch(size), &population, champion, 1);
        assert_eq!(refused, broken(BATCH_ANNOUNCED), "a batch of {size}");
    }
    // The size that was given is accepted, and the next report holds the
    // search to what that one gives.
    let second = first.next(batch(3), &population, champion, 5).unwrap();
    assert_eq!(
        second.next(batch(3), &population, champion, 5),
        broken(BATCH_ANNOUNCED)
    );
    assert!(second.next(batch(5), &population, champion, 5).is_ok());
}

// trace: ENG-14 SAF-19
#[test]
fn counts_of_a_batch_under_other_objectives_are_refused() {
    let one = objectives_of(&[MIN]);
    let two = objectives_of(&[MIN, MIN]);
    // In generation 0: the batch was checked under two objectives, and the
    // population is ranked under one.
    let population = ranked(&one, &[fit(&[1.0])]);
    let batch = counted(&two, &[fit(&[1.0, 1.0])]);
    let refused = GenerationReport::first(batch, &population, population.first(), 1);
    assert_eq!(refused, broken(BATCH_OBJECTIVES));
    // The other way round.
    let population = ranked(&two, &[fit(&[1.0, 1.0])]);
    let batch = counted(&one, &[fit(&[1.0])]);
    let refused = GenerationReport::first(batch, &population, population.first(), 1);
    assert_eq!(refused, broken(BATCH_OBJECTIVES));
    // In a later generation.
    let first = first_of(&one, &[fit(&[1.0])]);
    let population = ranked(&one, &[fit(&[1.0])]);
    let refused = first.next(all_invalid(&two, NEXT), &population, population.first(), 1);
    assert_eq!(refused, broken(BATCH_OBJECTIVES));

    // As many objectives, and another direction of one: the best of the
    // batch was found under it, and would be the wrong one.
    let turned = objectives_of(&[MAX]);
    let batch = counted(&turned, &[fit(&[1.0])]);
    let refused = GenerationReport::first(batch, &population, population.first(), 1);
    assert_eq!(refused, broken(BATCH_OBJECTIVES));
    let refused = first.next(
        all_invalid(&turned, NEXT),
        &population,
        population.first(),
        1,
    );
    assert_eq!(refused, broken(BATCH_OBJECTIVES));
    for (population, batch) in [(&[MIN, MAX], &[MIN, MIN]), (&[MAX, MIN], &[MIN, MIN])] {
        let ranked_under = objectives_of(population);
        let checked_under = objectives_of(batch);
        let population = ranked(&ranked_under, &[fit(&[1.0, 1.0])]);
        let batch = counted(&checked_under, &[fit(&[1.0, 1.0])]);
        let refused = GenerationReport::first(batch, &population, population.first(), 1);
        assert_eq!(refused, broken(BATCH_OBJECTIVES));
    }

    // The counts hold the number and the directions of the objectives, and
    // nothing else of them: other names are the same counts.
    let named = Objectives::single(Objective::minimize("another").unwrap());
    assert_eq!(all_invalid(&named, 2), all_invalid(&one, 2));
    assert!(all_invalid(&turned, 2) != all_invalid(&one, 2));
    assert!(all_invalid(&two, 2) != all_invalid(&one, 2));
    let population = ranked(&one, &[fit(&[1.0])]);
    let batch = counted(&named, &[fit(&[1.0])]);
    assert!(GenerationReport::first(batch, &population, population.first(), 1).is_ok());
}

// trace: ENG-14 SAF-19 SAF-22
#[test]
fn a_fitness_of_another_width_in_the_population_is_refused() {
    let one = objectives_of(&[MIN]);
    let two = objectives_of(&[MIN, MIN]);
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
        let population = ranked(&one, &evaluations);
        let refused = GenerationReport::first(all_valid(&one, 3), &population, Some(&champion), 1);
        assert_eq!(refused, broken(POPULATION_WIDTH), "{evaluations:?}");
    }
    // Too narrow.
    let champion = individual(9, fit(&[0.0, 0.0]));
    let population = ranked(&two, &[fit(&[1.0, 2.0]), fit(&[3.0])]);
    let refused = GenerationReport::first(all_valid(&two, 3), &population, Some(&champion), 1);
    assert_eq!(refused, broken(POPULATION_WIDTH));
    // An invalid individual has no width, and is none of these.
    let population = ranked(&one, &[fit(&[1.0]), INVALID]);
    let champion = individual(9, fit(&[1.0]));
    assert!(GenerationReport::first(all_valid(&one, 3), &population, Some(&champion), 1).is_ok());
}

// trace: ENG-14 SAF-19
#[test]
fn a_population_of_more_individuals_than_were_evaluated_is_refused() {
    let objectives = objectives_of(&[MIN]);
    // In generation 0: one candidate was evaluated, and two individuals
    // are handed over.
    let two = ranked(&objectives, &[fit(&[1.0]), fit(&[2.0])]);
    let refused = GenerationReport::first(all_valid(&objectives, 1), &two, two.first(), 1);
    assert_eq!(refused, broken(POPULATION_EVALUATED));
    // Invalid individuals were evaluated too, and count.
    let invalid = ranked(&objectives, &[INVALID, INVALID]);
    let refused = GenerationReport::first(all_invalid(&objectives, 1), &invalid, None, 1);
    assert_eq!(refused, broken(POPULATION_EVALUATED));
    // As many individuals as evaluations are accepted.
    assert!(GenerationReport::first(all_valid(&objectives, 2), &two, two.first(), 1).is_ok());
    assert!(GenerationReport::first(all_invalid(&objectives, 2), &invalid, None, 1).is_ok());

    // In a later generation, against the evaluations so far: 1 and 3.
    let first = first_of(&objectives, &[fit(&[1.0])]);
    let values = [1.0, 2.0, 3.0, 4.0, 5.0].map(|value| fit(&[value]));
    let five = ranked(&objectives, &values);
    let refused = first.next(all_valid(&objectives, NEXT), &five, five.first(), 1);
    assert_eq!(refused, broken(POPULATION_EVALUATED));
    let four = ranked(&objectives, &values[..4]);
    assert!(
        first
            .next(all_valid(&objectives, NEXT), &four, four.first(), 1)
            .is_ok()
    );
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_without_a_fitness_is_refused() {
    let objectives = objectives_of(&[MIN]);
    let champion = individual(9, INVALID);
    for evaluations in [&[][..], &[INVALID], &[fit(&[1.0])]] {
        let population = ranked(&objectives, evaluations);
        let batch = all_valid(&objectives, 1);
        let refused = GenerationReport::first(batch, &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_VALID));
    }
    // In a later generation too.
    let first = first_of(&objectives, &[INVALID]);
    let population = ranked(&objectives, &[INVALID]);
    let batch = all_invalid(&objectives, NEXT);
    let refused = first.next(batch, &population, population.first(), 1);
    assert_eq!(refused, broken(CHAMPION_VALID));
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_with_a_fitness_of_another_width_is_refused() {
    let one = objectives_of(&[MIN]);
    let population = ranked(&one, &[INVALID]);
    for values in [&[][..], &[1.0, 2.0]] {
        let champion = individual(9, fit(values));
        let refused = GenerationReport::first(all_valid(&one, 1), &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_WIDTH), "{values:?}");
    }
    let two = objectives_of(&[MIN, MAX]);
    let population = ranked(&two, &[]);
    for values in [&[1.0][..], &[1.0, 2.0, 3.0]] {
        let champion = individual(9, fit(values));
        let refused = GenerationReport::first(all_valid(&two, 1), &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_WIDTH), "{values:?}");
    }
}

// trace: ENG-14 SAF-19
#[test]
fn no_champion_where_the_report_before_had_one_is_refused() {
    let objectives = objectives_of(&[MIN]);
    let first = first_of(&objectives, &[fit(&[1.0])]);
    assert!(first.champion().is_some());
    // The population and the batch have nothing valid, so nothing else is
    // amiss.
    for evaluations in [&[][..], &[INVALID]] {
        let population = ranked(&objectives, evaluations);
        let batch = all_invalid(&objectives, NEXT);
        let refused = first.next(batch, &population, None, 1);
        assert_eq!(refused, broken(CHAMPION_EXISTS));
    }
}

// trace: ENG-14 SAF-19
#[test]
fn no_champion_where_the_population_has_a_valid_individual_is_refused() {
    let objectives = objectives_of(&[MIN]);
    let population = ranked(&objectives, &[INVALID, fit(&[1.0])]);
    // The batch has nothing valid, so the check of the batch holds.
    let refused = GenerationReport::first(all_invalid(&objectives, 2), &population, None, 1);
    assert_eq!(refused, broken(CHAMPION_SEEN));
    // In a later generation, after one without a champion.
    let first = first_of(&objectives, &[INVALID]);
    let refused = first.next(all_invalid(&objectives, NEXT), &population, None, 1);
    assert_eq!(refused, broken(CHAMPION_SEEN));
}

// trace: ENG-14 SAF-19
#[test]
fn no_champion_where_the_batch_has_a_valid_candidate_is_refused() {
    let objectives = objectives_of(&[MIN]);
    // The search dropped its valid candidates: its population has none.
    // The batch has two of them, or just one.
    let two = [fit(&[3.0]), INVALID, fit(&[1.0])];
    let one = [INVALID, INVALID, fit(&[1.0])];
    for evaluations in [two, one] {
        for kept in [&[][..], &[INVALID]] {
            let population = ranked(&objectives, kept);
            let batch = counted(&objectives, &evaluations);
            let refused = GenerationReport::first(batch, &population, None, 1);
            assert_eq!(refused, broken(CHAMPION_EXISTS), "{kept:?}");
            // In a later generation, after one without a champion.
            let first = first_of(&objectives, &[INVALID]);
            let batch = counted(&objectives, &evaluations);
            let refused = first.next(batch, &population, None, 1);
            assert_eq!(refused, broken(CHAMPION_EXISTS), "{kept:?}");
            // With a champion it is accepted: the best of the batch, which
            // the population no longer holds.
            let champion = individual(2, fit(&[1.0]));
            let batch = counted(&objectives, &evaluations);
            assert!(first.next(batch, &population, Some(&champion), 1).is_ok());
        }
    }
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_where_no_candidate_was_valid_so_far_is_refused() {
    let objectives = objectives_of(&[MIN]);
    let champion = individual(9, fit(&[1.0]));
    // The population has nothing valid, so nothing else is amiss.
    for kept in [&[][..], &[INVALID]] {
        let population = ranked(&objectives, kept);
        // In generation 0.
        let batch = all_invalid(&objectives, 2);
        let refused = GenerationReport::first(batch, &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_EXISTS), "{kept:?}");
        // In a later generation, after one without a champion.
        let none = first_of(&objectives, &[INVALID, INVALID]);
        let batch = all_invalid(&objectives, NEXT);
        let refused = none.next(batch, &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_EXISTS), "{kept:?}");
    }
    // A first champion that the population holds, beside such a batch.
    let population = ranked(&objectives, &[fit(&[1.0]), fit(&[2.0])]);
    let batch = all_invalid(&objectives, 3);
    let refused = GenerationReport::first(batch, &population, population.first(), 2);
    assert_eq!(refused, broken(CHAMPION_EXISTS));
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_that_is_worse_than_the_champion_before_is_refused() {
    for (direction, before, after) in [(MIN, 1.0, 2.0), (MAX, 2.0, 1.0)] {
        let objectives = objectives_of(&[direction]);
        let first = first_of(&objectives, &[fit(&[before])]);
        // The population has no valid individual, so nothing else is amiss.
        let population = ranked(&objectives, &[INVALID]);
        let champion = individual(9, fit(&[after]));
        // Beside a batch of nothing valid, and beside one whose best is
        // that worse fitness.
        for batch in [
            all_invalid(&objectives, NEXT),
            counted(&objectives, &[fit(&[after]), INVALID, INVALID]),
        ] {
            let refused = first.next(batch, &population, Some(&champion), 1);
            assert_eq!(refused, broken(CHAMPION_IS_BEST));
        }
    }
    // Worse in the second objective alone.
    let objectives = objectives_of(&[MIN, MIN]);
    let first = first_of(&objectives, &[fit(&[1.0, 1.0])]);
    let champion = individual(9, fit(&[1.0, 2.0]));
    let population = ranked(&objectives, &[]);
    let batch = all_invalid(&objectives, NEXT);
    let refused = first.next(batch, &population, Some(&champion), 1);
    assert_eq!(refused, broken(CHAMPION_IS_BEST));
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_that_stays_where_a_candidate_of_the_batch_is_better_is_refused() {
    // The second read gave these to the second form, which accepted both.
    for (direction, kept, better, worse) in [(MIN, 3.0, 0.5, 9.0), (MAX, 3.0, 9.0, 0.5)] {
        let objectives = objectives_of(&[direction]);
        // After a champion of `kept`: the batch has a better candidate, the
        // population dropped it, and the champion is the one before.
        let first = first_of(&objectives, &[fit(&[kept])]);
        let population = ranked(&objectives, &[fit(&[kept]), fit(&[worse])]);
        let batch = || counted(&objectives, &[fit(&[better]), fit(&[worse]), INVALID]);
        let stays = individual(0, fit(&[kept]));
        let refused = first.next(batch(), &population, Some(&stays), 1);
        assert_eq!(refused, broken(CHAMPION_IS_BEST), "{direction:?}");
        // The candidate as the champion is accepted, and has improved.
        let taken = individual(1, fit(&[better]));
        let report = first.next(batch(), &population, Some(&taken), 1).unwrap();
        assert!(report.improved(), "{direction:?}");

        // In generation 0: the population keeps the worse of two
        // candidates, and has it as its champion.
        let population = ranked(&objectives, &[fit(&[worse])]);
        let batch = counted(&objectives, &[fit(&[better]), fit(&[worse])]);
        let refused = GenerationReport::first(batch, &population, population.first(), 1);
        assert_eq!(refused, broken(CHAMPION_IS_BEST), "{direction:?}");
    }
    // Better in the second objective alone.
    let objectives = objectives_of(&[MIN, MAX]);
    let first = first_of(&objectives, &[fit(&[1.0, 1.0])]);
    let population = ranked(&objectives, &[fit(&[1.0, 1.0])]);
    let batch = counted(&objectives, &[fit(&[1.0, 2.0]), INVALID, INVALID]);
    let refused = first.next(batch, &population, population.first(), 1);
    assert_eq!(refused, broken(CHAMPION_IS_BEST));
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_with_a_fitness_that_no_candidate_had_is_refused() {
    let objectives = objectives_of(&[MIN]);
    // In generation 0: the batch gave 3 and 5, and the champion has 1. The
    // population is the batch, so the champion is not worse than its first.
    let evaluations = [fit(&[3.0]), fit(&[5.0])];
    let population = ranked(&objectives, &evaluations);
    let batch = || counted(&objectives, &evaluations);
    let champion = individual(99, fit(&[1.0]));
    let refused = GenerationReport::first(batch(), &population, Some(&champion), 2);
    assert_eq!(refused, broken(CHAMPION_IS_BEST));
    // The best of the batch is accepted.
    let first = GenerationReport::first(batch(), &population, population.first(), 2).unwrap();

    // In a later generation: the batch gave 4 and a fault, and the champion
    // has improved to 0.5.
    let batch = || counted(&objectives, &[fit(&[4.0]), INVALID]);
    let champion = individual(77, fit(&[0.5]));
    let refused = first.next(batch(), &population, Some(&champion), 2);
    assert_eq!(refused, broken(CHAMPION_IS_BEST));
    // The champion before is accepted, and has not improved.
    let report = first
        .next(batch(), &population, population.first(), 2)
        .unwrap();
    assert!(!report.improved());
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_beside_a_batch_without_a_valid_candidate_is_the_one_before() {
    let objectives = objectives_of(&[MIN]);
    let nothing_valid = || all_invalid(&objectives, NEXT);
    let first = first_of(&objectives, &[fit(&[1.0])]);
    let population = ranked(&objectives, &[INVALID]);
    // A better champion than before.
    let better = individual(77, fit(&[0.5]));
    let refused = first.next(nothing_valid(), &population, Some(&better), 2);
    assert_eq!(refused, broken(CHAMPION_IS_BEST));
    // The same champion beside such a batch is accepted, and so is another
    // individual of the same fitness: neither has improved.
    for id in [0, 5] {
        let same = individual(id, fit(&[1.0]));
        let kept = first.next(nothing_valid(), &population, Some(&same), 2);
        assert!(!kept.unwrap().improved());
    }
    // A better one is accepted beside a batch whose best it is.
    let batch = counted(&objectives, &[INVALID, fit(&[0.5]), INVALID]);
    let improved = first.next(batch, &population, Some(&better), 2);
    assert!(improved.unwrap().improved());
}

// trace: ENG-14 SAF-19
#[test]
fn a_champion_that_is_worse_than_the_first_of_the_population_is_refused() {
    // The champion has the fitness of the best candidate, and the
    // population holds an individual that is better than every candidate.
    for (direction, leader, champion) in [(MIN, 1.0, 2.0), (MAX, 2.0, 1.0)] {
        let objectives = objectives_of(&[direction]);
        let population = ranked(&objectives, &[fit(&[leader]), INVALID]);
        let batch = counted(&objectives, &[fit(&[champion]), INVALID]);
        let champion = individual(9, fit(&[champion]));
        let refused = GenerationReport::first(batch, &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_LEADS));
    }
    // In a later generation: the champion is the one before, and the
    // batch has nothing valid.
    let objectives = objectives_of(&[MIN]);
    let first = first_of(&objectives, &[fit(&[2.0])]);
    let champion = individual(0, fit(&[2.0]));
    let population = ranked(&objectives, &[fit(&[1.0])]);
    let batch = all_invalid(&objectives, NEXT);
    let refused = first.next(batch, &population, Some(&champion), 1);
    assert_eq!(refused, broken(CHAMPION_LEADS));
    // A champion that is as good as the first of the population is
    // accepted, and so is a better one, each as the best of the batch.
    for value in [1.0, 0.5] {
        let champion = individual(9, fit(&[value]));
        let batch = counted(&objectives, &[fit(&[value]), INVALID, INVALID]);
        assert!(first.next(batch, &population, Some(&champion), 1).is_ok());
    }
    // A champion that is worse than the first of the population, and has
    // not the fitness of the best candidate either: its fitness is looked
    // at first.
    let champion = individual(0, fit(&[2.0]));
    let batch = counted(&objectives, &[fit(&[1.0]), INVALID, INVALID]);
    let refused = first.next(batch, &population, Some(&champion), 1);
    assert_eq!(refused, broken(CHAMPION_IS_BEST));
}

// trace: ENG-14 SAF-19
#[test]
fn the_champion_is_compared_with_the_best_of_a_population_of_several() {
    // The first of the population is its best valid individual, and not
    // any other of them: a champion between the best and the worst is
    // refused, in either direction and wherever the best was born.
    for direction in [MIN, MAX] {
        let objectives = objectives_of(&[direction]);
        let (best, worst) = match direction {
            Direction::Minimize => (1.0, 3.0),
            Direction::Maximize => (3.0, 1.0),
        };
        for order in [[best, 2.0, worst], [worst, 2.0, best], [2.0, best, worst]] {
            let evaluations = [
                fit(&[order[0]]),
                INVALID,
                fit(&[order[1]]),
                fit(&[order[2]]),
            ];
            let population = ranked(&objectives, &evaluations);
            // A batch of as many candidates, whose best is the champion.
            let best_of_batch =
                |value: f64| counted(&objectives, &[INVALID, fit(&[value]), INVALID, INVALID]);
            for value in [2.0, worst] {
                let champion = individual(9, fit(&[value]));
                let batch = best_of_batch(value);
                let refused = GenerationReport::first(batch, &population, Some(&champion), 1);
                assert_eq!(refused, broken(CHAMPION_LEADS), "{order:?} and {value}");
            }
            let champion = individual(9, fit(&[best]));
            let batch = best_of_batch(best);
            assert!(GenerationReport::first(batch, &population, Some(&champion), 1).is_ok());
        }
    }
}

// trace: ENG-14 SAF-19
#[test]
fn the_champion_is_compared_with_the_population_in_every_objective() {
    // As good as the first of the population in the first objective, and
    // worse in a later one.
    for (directions, leader, worse) in [
        (&[MIN, MIN][..], &[1.0, 1.0][..], &[1.0, 2.0][..]),
        (&[MIN, MAX], &[1.0, 2.0], &[1.0, 1.0]),
        (&[MAX, MIN, MIN], &[5.0, 5.0, 1.0], &[5.0, 5.0, 2.0]),
    ] {
        let objectives = objectives_of(directions);
        let population = ranked(&objectives, &[fit(worse), fit(leader)]);
        // A batch whose best is the champion.
        let best_of_batch = |values: &[f64]| counted(&objectives, &[INVALID, fit(values)]);
        let champion = individual(9, fit(worse));
        let batch = best_of_batch(worse);
        let refused = GenerationReport::first(batch, &population, Some(&champion), 1);
        assert_eq!(refused, broken(CHAMPION_LEADS), "{directions:?}");
        let champion = individual(9, fit(leader));
        let batch = best_of_batch(leader);
        assert!(GenerationReport::first(batch, &population, Some(&champion), 1).is_ok());
    }
}

/// Every check of the two functions.
const CHECKS: [&str; 11] = [
    SAME_OBJECTIVES,
    BATCH_OBJECTIVES,
    BATCH_ANNOUNCED,
    POPULATION_WIDTH,
    POPULATION_EVALUATED,
    CHAMPION_VALID,
    CHAMPION_WIDTH,
    CHAMPION_SEEN,
    CHAMPION_EXISTS,
    CHAMPION_IS_BEST,
    CHAMPION_LEADS,
];

#[test]
fn the_checks_say_what_has_to_hold_and_differ() {
    for (index, check) in CHECKS.iter().enumerate() {
        assert!(!CHECKS[..index].contains(check), "{check}");
        // A statement in lower case, without a full stop: the message of
        // the error puts it into a sentence.
        assert!(
            check.starts_with(|first: char| first.is_ascii_lowercase()),
            "{check}"
        );
        assert!(!check.ends_with('.'), "{check}");
        let message = format!("{}", ProtocolError::broken_invariant(check));
        let sentence = format!("This has to hold inside a search, and did not: {check}. ");
        assert!(message.starts_with(&sentence), "{message}");
    }
}

/// The list of these tests is the list of the code, and the table of the
/// documentation has each sentence as the error carries it. Read from the
/// text of the module: a check that is added there, and not here or not in
/// the table, fails this test.
#[test]
fn the_list_of_the_checks_is_that_of_the_code_and_of_its_documentation() {
    let module = include_str!("../report.rs");
    let stated = module
        .lines()
        .filter(|line| line.starts_with("const ") && line.contains(": &str ="))
        .count();
    assert_eq!(stated, CHECKS.len());
    let rows = module
        .lines()
        .filter(|line| line.starts_with("/// | `"))
        .count();
    for check in CHECKS {
        let row = format!("/// | `{check}` | ");
        let found = module.lines().filter(|line| line.starts_with(&row)).count();
        assert_eq!(found, 1, "{check}");
    }
    assert_eq!(rows, CHECKS.len());
    // No check is written out where it is made, beside the list.
    assert!(!module.contains("broken_invariant(\""));
}

// ---------------------------------------------------------------------------
// The two functions against a slow statement of each rule

/// Whether the fitness `a` is better than `b`. Each value is turned into a
/// cost, which is the value where its objective is minimized and its
/// negative where it is maximized. The fitness with the smaller costs, read
/// as a word is read in a dictionary, is the better one.
fn slow_better(objectives: &Objectives, a: &[f64], b: &[f64]) -> bool {
    let costs = |values: &[f64]| -> Vec<f64> {
        let directions = objectives.iter().map(Objective::direction);
        let cost = |(value, direction): (&f64, Direction)| match direction {
            Direction::Minimize => *value,
            Direction::Maximize => -*value,
        };
        values.iter().zip(directions).map(cost).collect()
    };
    costs(a) < costs(b)
}

/// What the summary of a population has to say, stated slowly: (valid,
/// distinct, best, median, worst, mean).
type Summary = (u64, u64, Option<f64>, Option<f64>, Option<f64>, Option<f64>);

/// The sum of the values of the first objective, from the best to the
/// worst, and their number.
fn slow_sum(objectives: &Objectives, population: &[Individual<()>]) -> (f64, usize) {
    let mut ascending: Vec<f64> = population
        .iter()
        .filter_map(|individual| individual.evaluation().as_ref().ok())
        .map(|fitness| fitness.values()[0])
        .collect();
    ascending.sort_by(f64::total_cmp);
    if objectives.first().direction() == Direction::Maximize {
        ascending.reverse();
    }
    let sum = ascending.iter().fold(0.0, |sum, value| sum + value);
    (sum, ascending.len())
}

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
    let minimized = objectives.first().direction() == Direction::Minimize;
    let (best, worst) = if minimized {
        (ascending.first(), ascending.last())
    } else {
        (ascending.last(), ascending.first())
    };
    let (sum, _) = slow_sum(objectives, population);
    let mean = (count > 0 && f64::is_finite(sum)).then(|| {
        let mean = sum / f64::from(u32::try_from(count).unwrap());
        if mean == 0.0 { 0.0 } else { mean }
    });
    (
        fitnesses.len() as u64,
        distinct as u64,
        best.copied(),
        median,
        worst.copied(),
        mean,
    )
}

/// One generation of a run, as the generator makes it: the evaluations of
/// its batch; a mark for each candidate that says whether it stays; and the
/// size of the next batch. The candidates are the population before, in the
/// order of its ranks, and then the batch. The marks are read in a circle.
type Step = (Vec<Evaluation>, Vec<bool>, usize);

/// A run of a search that keeps the rules: its objectives, its rule for
/// ties, and its generations.
type Run = (Objectives, Ties, Vec<Step>);

/// Very large values, of which two have a sum that is not finite.
const LARGE: [f64; 3] = [f64::MAX, -f64::MAX, 1e308];

/// Values around zero, of which some have a mean that rounds to a zero with
/// a sign.
const TINY: [f64; 4] = [-5e-324, 0.0, -0.0, 5e-324];

/// The evaluations of a run: as an evaluator may return them, or with
/// values of one of the two sets above alone.
fn evaluations_of_a_run(width: usize) -> impl Strategy<Value = BoxedStrategy<Evaluation>> {
    let of = move |values: &'static [f64]| {
        proptest::collection::vec(select(values), width)
            .prop_map(|values| Fitness::new(&values))
            .boxed()
    };
    prop_oneof![
        6 => Just(evaluation(width).boxed()),
        1 => Just(of(&LARGE)),
        1 => Just(of(&TINY)),
    ]
}

/// Runs of one to six generations, with batches of one to six candidates.
///
/// Made on purpose: generations at the start in which no candidate is
/// valid, so that a first champion comes late or never; candidates that
/// leave the population, the champion among them, so that a population can
/// be empty or without a valid individual; values that are very large and
/// values around zero; and a last generation after which the search ends by
/// its own plan, with a next batch of 0. The search behind a run takes the
/// newer of two equally good candidates as its champion where its rule for
/// ties says so, so a champion is also replaced by one of the same fitness.
fn runs() -> impl Strategy<Value = Run> {
    let sizes = (
        1..=6_usize,
        proptest::collection::vec(1..=6_usize, 0..=5),
        0..=6_usize,
    );
    let barren = prop_oneof![3 => Just(0_usize), 1 => 1..=3_usize];
    (objectives(), ties(), sizes, barren).prop_flat_map(
        |(objectives, ties, (first, between, last), barren)| {
            let width = objectives.len().get();
            evaluations_of_a_run(width).prop_flat_map(move |evaluations| {
                // The size of each batch is the size that the generation
                // before gave as the next.
                let batches = core::iter::once(first).chain(between.iter().copied());
                let nexts = between.iter().copied().chain([last]);
                let steps: Vec<_> = batches
                    .zip(nexts)
                    .enumerate()
                    .map(|(number, (size, next))| {
                        let evaluation = if number < barren {
                            fault().prop_map(Err).boxed()
                        } else {
                            evaluations.clone()
                        };
                        (
                            proptest::collection::vec(evaluation, size),
                            proptest::collection::vec(proptest::bool::weighted(0.7), 12),
                            Just(next),
                        )
                    })
                    .collect();
                (Just(objectives.clone()), Just(ties), steps)
            })
        },
    )
}

/// What a search hands to the functions that build a report, after one
/// generation.
struct Generation {
    batch: Vec<Evaluation>,
    population: Ranking<()>,
    champion: Option<Individual<()>>,
    next: usize,
}

/// The values of a valid individual.
fn values_of(individual: &Individual<()>) -> &[f64] {
    individual.evaluation().as_ref().unwrap().values()
}

/// The generations of a run. The search behind it keeps the rules: its
/// population is made of candidates that it evaluated, and its champion is
/// one of the best valid candidates that it has seen: the first of them, or
/// the last where its rule for ties prefers the newer.
fn generations_of(run: &Run) -> Vec<Generation> {
    let (objectives, ties, steps) = run;
    let mut population: Vec<Individual<()>> = Vec::new();
    let mut champion: Option<Individual<()>> = None;
    let mut made = 0_u64;
    let mut generations = Vec::new();
    for (batch, marks, next) in steps {
        let mut candidates = population;
        for evaluation in batch {
            let born = individual(made, evaluation.clone());
            made += 1;
            if let Ok(fitness) = evaluation {
                let takes_over = champion.as_ref().is_none_or(|champion| {
                    let held = values_of(champion);
                    match ties {
                        Ties::Older => slow_better(objectives, fitness.values(), held),
                        Ties::Newer => !slow_better(objectives, held, fitness.values()),
                    }
                });
                if takes_over {
                    champion = Some(born.clone());
                }
            }
            candidates.push(born);
        }
        let staying = candidates
            .into_iter()
            .zip(marks.iter().cycle())
            .filter(|(_, stays)| **stays)
            .map(|(candidate, _)| candidate);
        let ranking = Ranking::sort(objectives, *ties, staying.collect());
        population = ranking.as_slice().to_vec();
        generations.push(Generation {
            batch: batch.clone(),
            population: ranking,
            champion: champion.clone(),
            next: *next,
        });
    }
    generations
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_runs_makes_the_populations_and_champions_that_are_hard() {
    let strategy = runs();
    // Whether a generation of the run is as `holds` says. It is given the
    // objectives, the number of the generation, and all generations.
    let some = |seed: u64, holds: &dyn Fn(&Objectives, usize, &[Generation]) -> bool| {
        count(seed, &strategy, |run| {
            let generations = generations_of(run);
            (0..generations.len()).any(|number| holds(&run.0, number, &generations))
        })
    };
    let summary = |objectives: &Objectives, generation: &Generation| {
        slow_summary(objectives, generation.population.as_slice())
    };

    at_least(
        some(0x0601_0010, &|_, number, all| {
            all[number].population.is_empty()
        }),
        100,
        "a population of no individuals",
    );
    at_least(
        some(0x0601_0011, &|objectives, number, all| {
            !all[number].population.is_empty() && summary(objectives, &all[number]).0 == 0
        }),
        650,
        "a population of individuals of which none is valid",
    );
    at_least(
        some(0x0601_0012, &|_, number, all| {
            number > 0 && all[number].champion.is_none()
        }),
        250,
        "no champion after generation 0",
    );
    at_least(
        some(0x0601_0013, &|_, number, all| {
            number > 0 && all[number].champion.is_some() && all[number - 1].champion.is_none()
        }),
        350,
        "a first champion after generation 0",
    );
    at_least(
        some(0x0601_0014, &|_, number, all| {
            let generation = &all[number];
            generation.champion.as_ref().is_some_and(|champion| {
                let ids = generation.population.as_slice().iter().map(Individual::id);
                !ids.into_iter().any(|id| id == champion.id())
            })
        }),
        1_000,
        "a champion that is no longer in the population",
    );
    // The champion of a generation and the one before, where both exist.
    let champions = |number: usize, all: &'_ [Generation]| {
        let before = number.checked_sub(1)?;
        let before = all[before].champion.clone()?;
        Some((before, all[number].champion.clone()?))
    };
    at_least(
        some(0x0601_0015, &|objectives, number, all| {
            champions(number, all).is_some_and(|(before, now)| {
                slow_better(objectives, values_of(&now), values_of(&before))
            })
        }),
        RUN_CLASSES[0],
        "a champion that is better than the champion before",
    );
    at_least(
        some(0x0601_0020, &|_, number, all| {
            champions(number, all).is_some_and(|(before, now)| {
                before.id() != now.id() && values_of(&before) == values_of(&now)
            })
        }),
        RUN_CLASSES[1],
        "a champion that is replaced by one of the same fitness",
    );
    at_least(
        some(0x0601_0025, &|_, number, all| {
            let evaluated: usize = all[..=number].iter().map(|one| one.batch.len()).sum();
            number > 0 && all[number].population.len() == evaluated
        }),
        RUN_CLASSES[5],
        "after generation 0, a population of as many individuals as were evaluated",
    );
    at_least(
        some(0x0601_0021, &|_, number, all| {
            champions(number, all).is_some() && valid_of(&all[number].batch).is_empty()
        }),
        RUN_CLASSES[2],
        "a batch without a valid candidate after there is a champion",
    );
    at_least(
        some(0x0601_0022, &|objectives, number, all| {
            // The champion stays, and the batch has valid candidates: its
            // best is worse than the champion, or as good.
            champions(number, all).is_some_and(|(before, now)| {
                before.id() == now.id() && slow_best(objectives, &all[number].batch).is_some()
            })
        }),
        RUN_CLASSES[3],
        "a champion that stays beside a batch with a valid candidate",
    );
    at_least(
        some(0x0601_0023, &|_, number, all| {
            number > 0 && all[number].batch.len() != all[number - 1].batch.len()
        }),
        RUN_CLASSES[4],
        "two batches of different sizes, one after the other",
    );
    at_least(
        some(0x0601_0016, &|objectives, number, all| {
            let (valid, _, _, _, _, mean) = summary(objectives, &all[number]);
            valid > 0 && mean.is_none()
        }),
        170,
        "a mean that is absent beside valid individuals",
    );
    at_least(
        some(0x0601_0017, &|objectives, number, all| {
            let (sum, count) = slow_sum(objectives, all[number].population.as_slice());
            let count = f64::from(u32::try_from(count).unwrap());
            count > 0.0 && (sum / count).to_bits() == (-0.0_f64).to_bits()
        }),
        80,
        "a mean that would be a negative zero",
    );
    at_least(
        some(0x0601_0018, &|objectives, number, all| {
            let (valid, distinct, ..) = summary(objectives, &all[number]);
            1 < distinct && distinct < valid
        }),
        440,
        "fitness values of which some are equal and some are not",
    );
    at_least(
        some(0x0601_0019, &|_, number, all| {
            // The two best valid individuals: equal in the first objective,
            // and not in all.
            let valid: Vec<&[f64]> = all[number]
                .population
                .as_slice()
                .iter()
                .filter(|individual| individual.evaluation().is_ok())
                .map(values_of)
                .collect();
            valid.len() >= 2
                && valid[0][0].to_bits() == valid[1][0].to_bits()
                && valid[0] != valid[1]
        }),
        370,
        "a best individual that a later objective alone tells from the next",
    );
    at_least(
        some(0x0601_001a, &|objectives, number, all| {
            let (valid, _, _, median, ..) = summary(objectives, &all[number]);
            // An even number of valid individuals whose two middle values
            // differ: the values above the median are fewer than half.
            let above = all[number]
                .population
                .as_slice()
                .iter()
                .filter(|individual| individual.evaluation().is_ok())
                .filter(|individual| Some(values_of(individual)[0]) > median)
                .count() as u64;
            valid > 0 && valid % 2 == 0 && above == valid / 2
        }),
        910,
        "an even count with two different middle values",
    );
    at_least(
        count(0x0601_001b, &strategy, |run| {
            run.2.last().is_some_and(|(_, _, next)| *next == 0)
        }),
        210,
        "a run that ends with a next batch of 0",
    );
    at_least(
        count(0x0601_001c, &strategy, |run| run.2.len() == 1),
        240,
        "a run of one generation",
    );
    at_least(
        count(0x0601_001d, &strategy, |run| run.2.len() == 6),
        250,
        "a run of six generations",
    );
}

/// The least number of runs of each class above that has a place here, of
/// 2,000: the mean of the counts of eight seeds, less five standard
/// deviations.
const RUN_CLASSES: [u32; 6] = [740, 70, 210, 1_010, 1_510, 40];

// trace: INV-02 INV-03 TEL-01 ENG-12
#[test]
fn the_reports_of_a_run_are_those_of_a_slow_statement_of_each_rule() {
    check(0x0601_0002, 3_000, &runs(), |run| {
        let objectives = &run.0;
        let mut last: Option<GenerationReport> = None;
        // The fitness of the champion after each generation so far.
        let mut history: Vec<Option<Vec<f64>>> = Vec::new();
        let mut evaluations = 0_u64;
        // Every evaluation of the run so far, in its order.
        let mut told: Vec<Evaluation> = Vec::new();
        for (number, generation) in generations_of(&run).into_iter().enumerate() {
            let Generation {
                batch,
                population,
                champion,
                next,
            } = generation;
            let counts = counted(objectives, &batch);
            let report = match &last {
                None => {
                    GenerationReport::first(counts.clone(), &population, champion.as_ref(), next)
                }
                Some(last) => last.next(counts.clone(), &population, champion.as_ref(), next),
            };
            // A search that keeps the rules is not refused.
            let report = match report {
                Ok(report) => report,
                Err(error) => {
                    return Err(proptest::test_runner::TestCaseError::fail(format!(
                        "generation {number}: {error}"
                    )));
                }
            };

            // The same generation with a champion that is not the one of
            // the rules is refused, with the check that names it.
            let with = |wrong: Option<&Individual<()>>| match &last {
                None => GenerationReport::first(counts.clone(), &population, wrong, next),
                Some(last) => last.next(counts.clone(), &population, wrong, next),
            };
            match champion.as_ref() {
                None => {
                    // No candidate was valid so far.
                    let made_up = individual(u64::MAX, fit(&vec![1.0; objectives.len().get()]));
                    prop_assert_eq!(with(Some(&made_up)), broken(CHAMPION_EXISTS));
                }
                Some(champion) => {
                    let individuals = population.as_slice().iter();
                    let check = if individuals.map(Individual::evaluation).any(Result::is_ok) {
                        CHAMPION_SEEN
                    } else {
                        CHAMPION_EXISTS
                    };
                    prop_assert_eq!(with(None), broken(check));
                    // Its identifier, with another fitness than that of the
                    // best valid candidate.
                    let mut values = values_of(champion).to_vec();
                    values[0] = if values[0].to_bits() == 1.0_f64.to_bits() {
                        2.0
                    } else {
                        1.0
                    };
                    let other = individual(champion.id().get(), fit(&values));
                    prop_assert_eq!(with(Some(&other)), broken(CHAMPION_IS_BEST));
                }
            }

            // The run.
            prop_assert_eq!(report.generation() as usize, number);
            evaluations += batch.len() as u64;
            prop_assert_eq!(report.evaluations(), evaluations);
            prop_assert_eq!(report.next_batch(), next as u64);
            prop_assert_eq!(report.direction(), objectives.first().direction());

            // The batch, and that its counts add up.
            prop_assert_eq!(report.batch(), &counts);
            let batch_counts = report.batch();
            prop_assert_eq!(
                batch_counts.valid() + batch_counts.faults().total(),
                batch_counts.evaluated()
            );
            prop_assert_eq!(batch_counts.evaluated(), batch.len() as u64);
            let best = batch_counts.best().map(Fitness::values);
            prop_assert_eq!(best, slow_best(objectives, &batch));

            // The population.
            let summary = report.population();
            let slow = slow_summary(objectives, population.as_slice());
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

            // The champion: it has the fitness of the best valid candidate
            // of all batches so far.
            told.extend(batch.iter().cloned());
            let held = report.champion().map(|held| held.fitness().values());
            prop_assert_eq!(held, slow_best(objectives, &told));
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
                (Some(Some(before)), Some(now)) => slow_better(objectives, now, before),
            };
            prop_assert_eq!(report.improved(), improved);
            history.push(now);
            // Generations since the fitness of the champion last improved,
            // counted back through all of them.
            let last_improvement = (0..history.len()).rev().find(|&at| match &history[at] {
                None => false,
                Some(fitness) => match at.checked_sub(1).map(|before| &history[before]) {
                    None | Some(None) => true,
                    Some(Some(before)) => slow_better(objectives, fitness, before),
                },
            });
            let stagnant = match last_improvement {
                Some(at) => history.len() - 1 - at,
                None => history.len(),
            };
            prop_assert_eq!(report.stagnant() as usize, stagnant);

            // A search that gave a next batch of 0 has no further report.
            if next == 0 {
                let refused = report.next(counts, &population, champion.as_ref(), 1);
                prop_assert_eq!(refused, Err(ProtocolError::no_further_generation()));
            }
            last = Some(report);
        }
        Ok(())
    });
}
