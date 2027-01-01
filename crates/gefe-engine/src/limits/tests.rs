use std::boxed::Box;
use std::vec;
use std::vec::Vec;

use gefe_core::{
    BatchCounts, ConfigError, Direction, Evaluation, Fitness, GenerationReport, Id, Individual,
    Objective, Objectives, ProtocolError, Ranking, Search, Seed, StopReason, Ties,
};

use super::{Limits, Seen};

// ---------------------------------------------------------------------------
// Reports, made with the builders of `gefe-core`

fn minimized() -> Objective {
    Objective::minimize("error").unwrap()
}

fn maximized() -> Objective {
    Objective::maximize("score").unwrap()
}

/// The reports of a search of one objective that keeps every individual.
/// Each generation is given as the values of its batch, and a value that is
/// not a number stands for a candidate without a fitness. The last report
/// announces a next batch of `last_next`.
fn reports(objective: Objective, batches: &[&[f64]], last_next: usize) -> Vec<GenerationReport> {
    let objectives = Objectives::single(objective);
    let mut all: Vec<Individual<()>> = Vec::new();
    let mut reports: Vec<GenerationReport> = Vec::new();
    for (generation, values) in batches.iter().enumerate() {
        let batch = vec![(); values.len()];
        let evaluations: Vec<Evaluation> =
            values.iter().map(|value| Fitness::new(&[*value])).collect();
        let counts = BatchCounts::check(&objectives, &batch, &evaluations).unwrap();
        for evaluation in evaluations {
            let id = Id::new(all.len() as u64);
            let born = u32::try_from(generation).unwrap();
            all.push(Individual::new(id, born, &[], (), evaluation));
        }
        let ranking = Ranking::sort(&objectives, Ties::Older, all.clone());
        let champion = ranking.first().filter(|first| first.evaluation().is_ok());
        let next_batch = batches
            .get(generation + 1)
            .map_or(last_next, |next| next.len());
        let report = match reports.last() {
            None => GenerationReport::first(counts, &ranking, champion, next_batch),
            Some(last) => last.next(counts, &ranking, champion, next_batch),
        };
        reports.push(report.unwrap());
    }
    reports
}

/// The last report of [`reports`].
fn report(objective: Objective, batches: &[&[f64]], last_next: usize) -> GenerationReport {
    reports(objective, batches, last_next).pop().unwrap()
}

/// A search that asks for a batch of a fixed size, and does nothing else.
/// It counts how often it was asked.
struct Asks {
    objectives: Objectives,
    batch: Vec<u8>,
    asked: u32,
}

impl Asks {
    fn of(size: usize) -> Asks {
        Asks {
            objectives: Objectives::single(minimized()),
            batch: vec![0; size],
            asked: 0,
        }
    }
}

impl Search for Asks {
    type Genotype = u8;

    fn objectives(&self) -> &Objectives {
        &self.objectives
    }

    fn seed(&self) -> Seed {
        // It draws nothing, and every search has a seed.
        Seed(0)
    }

    fn ask(&mut self) -> &[u8] {
        self.asked += 1;
        &self.batch
    }

    fn tell(&mut self, _evaluations: Vec<Evaluation>) -> Result<GenerationReport, ProtocolError> {
        Err(ProtocolError::nothing_asked())
    }

    fn population(&self) -> &[Individual<u8>] {
        &[]
    }

    fn champion(&self) -> Option<&Individual<u8>> {
        None
    }

    fn generation(&self) -> Option<u32> {
        None
    }
}

// ---------------------------------------------------------------------------
// Building limits

#[test]
fn limits_have_the_generation_that_they_were_built_with_and_no_other_limit() {
    for last in [0, 1, 12, u32::MAX] {
        let limits = Limits::through_generation(last);
        assert_eq!(limits.generation_limit(), last);
        assert_eq!(limits.evaluation_limit(), None);
        assert_eq!(limits.stagnation_limit(), None);
        assert_eq!(limits.target_value(), None);
    }
}

#[test]
fn each_limit_that_is_set_is_read_as_it_was_set_and_leaves_the_others() {
    let limits = Limits::through_generation(12)
        .evaluations(1_000)
        .unwrap()
        .stagnation(5)
        .unwrap()
        .target(0.25)
        .unwrap();
    assert_eq!(limits.generation_limit(), 12);
    assert_eq!(limits.evaluation_limit(), Some(1_000));
    assert_eq!(limits.stagnation_limit(), Some(5));
    assert_eq!(
        limits.target_value().map(f64::to_bits),
        Some(0.25_f64.to_bits())
    );

    // The largest numbers, and a limit that is set twice: the last holds.
    let largest = Limits::through_generation(u32::MAX)
        .evaluations(1)
        .unwrap()
        .evaluations(u64::MAX)
        .unwrap()
        .stagnation(u32::MAX)
        .unwrap()
        .target(-f64::MAX)
        .unwrap();
    assert_eq!(largest.evaluation_limit(), Some(u64::MAX));
    assert_eq!(largest.stagnation_limit(), Some(u32::MAX));
    assert_eq!(
        largest.target_value().map(f64::to_bits),
        Some((-f64::MAX).to_bits())
    );

    // In every order of the three, each leaves the two others as they are.
    type Setter = fn(Limits) -> Limits;
    let setters: [Setter; 3] = [
        |limits| limits.evaluations(1_000).unwrap(),
        |limits| limits.stagnation(5).unwrap(),
        |limits| limits.target(0.25).unwrap(),
    ];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut ordered = Limits::through_generation(12);
        for at in order {
            ordered = setters[at](ordered);
        }
        assert_eq!(ordered, limits, "{order:?}");
    }

    assert_eq!(Limits::through_generation(3), Limits::through_generation(3));
    assert_ne!(Limits::through_generation(3), Limits::through_generation(4));
    assert_ne!(
        Limits::through_generation(3),
        Limits::through_generation(3).stagnation(1).unwrap()
    );
}

// trace: ENG-15 LIM-evaluations
#[test]
fn an_evaluation_limit_of_zero_is_refused_with_the_field() {
    let refused = Limits::through_generation(12).evaluations(0);
    assert_eq!(refused, Err(ConfigError::zero("evaluations")));
}

// trace: ENG-15 LIM-stagnation
#[test]
fn a_stagnation_limit_of_zero_is_refused_with_the_field() {
    let refused = Limits::through_generation(12).stagnation(0);
    assert_eq!(refused, Err(ConfigError::zero("stagnation")));
}

// trace: ENG-15
#[test]
fn a_target_that_is_not_finite_is_refused_with_the_field() {
    for value in [f64::NAN, -f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let refused = Limits::through_generation(12).target(value);
        assert_eq!(refused, Err(ConfigError::not_finite("target")));
    }
    // Every finite number is a target, also the smallest and a zero of
    // either sign.
    for value in [0.0, -0.0, f64::MIN_POSITIVE, f64::MAX, -f64::MAX, 5e-324] {
        let limits = Limits::through_generation(12).target(value).unwrap();
        assert_eq!(
            limits.target_value().map(f64::to_bits),
            Some(value.to_bits())
        );
    }
}

// ---------------------------------------------------------------------------
// The first batch

// trace: ENG-15 ENG-07 LIM-evaluations
#[test]
fn an_evaluation_limit_below_the_first_batch_is_refused_with_both_fields() {
    let limits = Limits::through_generation(12).evaluations(9).unwrap();
    let mut search = Asks::of(10);
    assert_eq!(
        limits.check_first_batch(&mut search),
        Err(ConfigError::conflict("evaluations", "batch"))
    );
    let smallest = Limits::through_generation(12).evaluations(1).unwrap();
    assert_eq!(
        smallest.check_first_batch(&mut Asks::of(2)),
        Err(ConfigError::conflict("evaluations", "batch"))
    );
}

// trace: ENG-07 LIM-evaluations
#[test]
fn a_first_batch_that_the_evaluation_limit_allows_is_accepted() {
    let limits = Limits::through_generation(12).evaluations(10).unwrap();
    // As large as the limit, smaller, and an empty one.
    for size in [10, 9, 1, 0] {
        assert_eq!(limits.check_first_batch(&mut Asks::of(size)), Ok(()));
    }
    // Without an evaluation limit every batch is accepted.
    let open = Limits::through_generation(0).stagnation(1).unwrap();
    assert_eq!(open.check_first_batch(&mut Asks::of(1_000)), Ok(()));
}

#[test]
fn the_check_of_the_first_batch_asks_the_search_and_takes_a_search_of_any_kind() {
    let limits = Limits::through_generation(12).evaluations(3).unwrap();
    let mut search = Asks::of(3);
    assert_eq!(limits.check_first_batch(&mut search), Ok(()));
    assert_eq!(limits.check_first_batch(&mut search), Ok(()));
    assert_eq!(search.asked, 2);

    // A search behind a pointer, whose type is not known here.
    let mut boxed: Box<dyn Search<Genotype = u8>> = Box::new(Asks::of(4));
    assert_eq!(
        limits.check_first_batch(boxed.as_mut()),
        Err(ConfigError::conflict("evaluations", "batch"))
    );
}

// ---------------------------------------------------------------------------
// Each row of the table "Holds when"

// trace: ENG-07
#[test]
fn the_target_holds_when_the_champion_is_at_it_or_better_in_the_direction() {
    let down = report(minimized(), &[&[3.0, 2.0]], 2);
    let at = |target: f64| Limits::through_generation(9).target(target).unwrap();
    assert_eq!(at(2.0).check(&down), Some(StopReason::TargetReached));
    assert_eq!(at(2.5).check(&down), Some(StopReason::TargetReached));
    assert_eq!(at(1.999).check(&down), None);
    assert_eq!(at(-2.0).check(&down), None);

    let up = report(maximized(), &[&[3.0, 2.0]], 2);
    assert_eq!(at(3.0).check(&up), Some(StopReason::TargetReached));
    assert_eq!(at(2.5).check(&up), Some(StopReason::TargetReached));
    assert_eq!(at(3.001).check(&up), None);
    assert_eq!(at(-3.0).check(&up), Some(StopReason::TargetReached));

    // A zero of either sign is the same target.
    let zero = report(minimized(), &[&[0.0]], 1);
    assert_eq!(at(0.0).check(&zero), Some(StopReason::TargetReached));
    assert_eq!(at(-0.0).check(&zero), Some(StopReason::TargetReached));
}

// trace: ENG-07
#[test]
fn the_target_does_not_hold_while_there_is_no_champion() {
    let none = report(minimized(), &[&[f64::NAN, f64::NAN]], 2);
    assert!(none.champion().is_none());
    for target in [f64::MAX, 0.0, -f64::MAX] {
        let limits = Limits::through_generation(9).target(target).unwrap();
        assert_eq!(limits.check(&none), None);
    }
    let up = report(maximized(), &[&[f64::NAN]], 1);
    let limits = Limits::through_generation(9).target(-f64::MAX).unwrap();
    assert_eq!(limits.check(&up), None);
}

// trace: ENG-07
#[test]
fn the_target_is_compared_with_the_champion_and_not_with_the_population() {
    // The champion of this search is of generation 0. The limits read its
    // value in the report of each later generation.
    let all = reports(minimized(), &[&[1.0], &[5.0], &[7.0]], 1);
    let limits = Limits::through_generation(9).target(1.5).unwrap();
    for report in &all {
        assert_eq!(limits.check(report), Some(StopReason::TargetReached));
    }

    // A search that does not keep its best: the champion of generation 0
    // has left the population, whose best is worse than the target.
    let objectives = Objectives::single(minimized());
    let of = |id: u64, value: f64| Individual::new(Id::new(id), 0, &[], (), Fitness::new(&[value]));
    let (champion, other) = (of(0, 1.0), of(1, 5.0));
    let counts = |evaluation: &Individual<()>| {
        BatchCounts::check(&objectives, &[()], &[evaluation.evaluation().clone()]).unwrap()
    };
    let ranked = |one: &Individual<()>| Ranking::sort(&objectives, Ties::Older, vec![one.clone()]);
    let first =
        GenerationReport::first(counts(&champion), &ranked(&champion), Some(&champion), 1).unwrap();
    let later = first
        .next(counts(&other), &ranked(&other), Some(&champion), 1)
        .unwrap();
    assert_eq!(later.population().best(), Some(5.0));
    assert_eq!(later.champion().map(|held| held.value()), Some(1.0));
    assert_eq!(limits.check(&later), Some(StopReason::TargetReached));
    // A target that the champion has not reached is not reached.
    let stricter = Limits::through_generation(9).target(0.5).unwrap();
    assert_eq!(stricter.check(&later), None);
}

// trace: ENG-07 LIM-generations
#[test]
fn the_generation_limit_holds_when_the_number_of_the_generation_has_reached_it() {
    let all = reports(minimized(), &[&[1.0], &[2.0], &[3.0], &[4.0]], 1);
    let limits = Limits::through_generation(2);
    let reasons: Vec<Option<StopReason>> = all.iter().map(|report| limits.check(report)).collect();
    assert_eq!(
        reasons,
        [
            None,
            None,
            Some(StopReason::GenerationLimit),
            Some(StopReason::GenerationLimit),
        ]
    );
    // With a limit of 0 the run ends after the initial population.
    let none = Limits::through_generation(0);
    assert_eq!(none.check(&all[0]), Some(StopReason::GenerationLimit));
}

// trace: ENG-07 ENG-08
#[test]
fn a_search_that_ended_gives_its_reason_under_limits_that_do_not_hold() {
    // A search that ends by its plan after generation 2: its last report
    // gives a next batch of 0.
    let all = reports(minimized(), &[&[5.0], &[4.0, 6.0], &[3.0, 7.0]], 0);
    assert_eq!(all[2].next_batch(), 0);
    // No limit of these holds, in any of the three generations.
    let far = Limits::through_generation(9)
        .evaluations(1_000)
        .unwrap()
        .stagnation(9)
        .unwrap()
        .target(0.0)
        .unwrap();
    for limits in [Limits::through_generation(9), far] {
        let reasons: Vec<Option<StopReason>> =
            all.iter().map(|report| limits.check(report)).collect();
        assert_eq!(reasons, [None, None, Some(StopReason::SearchEnded)]);
    }
    // A search of one generation that ends with it.
    let only = report(maximized(), &[&[1.0, 2.0]], 0);
    assert_eq!(
        Limits::through_generation(u32::MAX).check(&only),
        Some(StopReason::SearchEnded)
    );
}

// trace: ENG-07 LIM-evaluations
#[test]
fn the_evaluation_limit_holds_when_the_next_batch_would_exceed_it() {
    // 3 evaluations so far, and a next batch of 2.
    let report = report(minimized(), &[&[1.0, 2.0, 3.0]], 2);
    assert_eq!(report.evaluations(), 3);
    let with = |limit: u64| Limits::through_generation(9).evaluations(limit).unwrap();
    assert_eq!(with(4).check(&report), Some(StopReason::EvaluationLimit));
    assert_eq!(with(3).check(&report), Some(StopReason::EvaluationLimit));
    // The next batch fills the limit, and does not exceed it.
    assert_eq!(with(5).check(&report), None);
    assert_eq!(with(6).check(&report), None);

    // The evaluations of all generations count.
    let later = reports(minimized(), &[&[1.0, 2.0], &[3.0, 4.0], &[5.0, 6.0]], 2);
    let limits = with(7);
    let reasons: Vec<Option<StopReason>> =
        later.iter().map(|report| limits.check(report)).collect();
    assert_eq!(reasons, [None, None, Some(StopReason::EvaluationLimit)]);
}

// trace: ENG-07 LIM-stagnation
#[test]
fn the_stagnation_limit_holds_when_the_champion_has_not_improved_for_as_many_generations() {
    // The champion improves in the generations 0 and 2.
    let all = reports(
        minimized(),
        &[&[5.0], &[6.0], &[4.0], &[4.0], &[9.0], &[4.5]],
        1,
    );
    let stagnant: Vec<u32> = all.iter().map(GenerationReport::stagnant).collect();
    assert_eq!(stagnant, [0, 1, 0, 1, 2, 3]);
    let with = |generations: u32| {
        Limits::through_generation(99)
            .stagnation(generations)
            .unwrap()
    };
    let reasons = |limits: &Limits| -> Vec<bool> {
        all.iter()
            .map(|report| limits.check(report).is_some())
            .collect()
    };
    assert_eq!(reasons(&with(1)), [false, true, false, true, true, true]);
    assert_eq!(reasons(&with(2)), [false, false, false, false, true, true]);
    assert_eq!(reasons(&with(3)), [false, false, false, false, false, true]);
    assert_eq!(reasons(&with(4)), [false; 6]);
    assert_eq!(with(3).check(&all[5]), Some(StopReason::Stagnation));
}

// trace: ENG-07 LIM-stagnation
#[test]
fn a_search_without_a_champion_stagnates_from_its_first_generation() {
    let all = reports(minimized(), &[&[f64::NAN], &[f64::NAN], &[f64::NAN]], 1);
    let stagnant: Vec<u32> = all.iter().map(GenerationReport::stagnant).collect();
    assert_eq!(stagnant, [1, 2, 3]);
    let limits = Limits::through_generation(99).stagnation(2).unwrap();
    let reasons: Vec<Option<StopReason>> = all.iter().map(|report| limits.check(report)).collect();
    assert_eq!(
        reasons,
        [
            None,
            Some(StopReason::Stagnation),
            Some(StopReason::Stagnation)
        ]
    );
}

#[test]
fn limits_that_do_not_hold_let_the_run_go_on() {
    let report = report(minimized(), &[&[5.0, 6.0], &[4.0, 7.0]], 2);
    let limits = Limits::through_generation(2)
        .evaluations(6)
        .unwrap()
        .stagnation(1)
        .unwrap()
        .target(3.9)
        .unwrap();
    assert_eq!(limits.check(&report), None);
}

// ---------------------------------------------------------------------------
// The order, and that nothing is remembered

// trace: ENG-07
#[test]
fn where_several_limits_hold_the_reason_is_the_first_in_the_order_of_the_table() {
    // Generation 1, 4 evaluations, a next batch of 2, a champion of 4 that
    // has not improved for 1 generation.
    let report = report(minimized(), &[&[4.0, 6.0], &[5.0, 7.0]], 2);
    assert_eq!(
        (report.generation(), report.evaluations(), report.stagnant()),
        (1, 4, 1)
    );

    let limits = |generation: u32, evaluations: u64, stagnation: u32, target: f64| {
        Limits::through_generation(generation)
            .evaluations(evaluations)
            .unwrap()
            .stagnation(stagnation)
            .unwrap()
            .target(target)
            .unwrap()
    };
    // All four hold.
    assert_eq!(
        limits(1, 5, 1, 4.0).check(&report),
        Some(StopReason::TargetReached)
    );
    // All but the target.
    assert_eq!(
        limits(1, 5, 1, 3.0).check(&report),
        Some(StopReason::GenerationLimit)
    );
    // The evaluations and the stagnation.
    assert_eq!(
        limits(2, 5, 1, 3.0).check(&report),
        Some(StopReason::EvaluationLimit)
    );
    // The stagnation alone.
    assert_eq!(
        limits(2, 6, 1, 3.0).check(&report),
        Some(StopReason::Stagnation)
    );
    // None.
    assert_eq!(limits(2, 6, 2, 3.0).check(&report), None);
    // Each pair, in the order of the table.
    assert_eq!(
        limits(9, 5, 9, 4.0).check(&report),
        Some(StopReason::TargetReached)
    );
    assert_eq!(
        limits(9, 9, 1, 4.0).check(&report),
        Some(StopReason::TargetReached)
    );
    assert_eq!(
        limits(1, 9, 1, 3.0).check(&report),
        Some(StopReason::GenerationLimit)
    );

    // The same numbers in the last report of a search that ended: its
    // reason comes after the target, and before every limit.
    let ended = self::report(minimized(), &[&[4.0, 6.0], &[5.0, 7.0]], 0);
    assert_eq!(
        (ended.generation(), ended.evaluations(), ended.stagnant()),
        (1, 4, 1)
    );
    assert_eq!(ended.next_batch(), 0);
    // All hold. A next batch of 0 exceeds no limit of evaluations, so that
    // one is set below what was evaluated.
    assert_eq!(
        limits(1, 3, 1, 4.0).check(&ended),
        Some(StopReason::TargetReached)
    );
    // All but the target, and then each limit alone beside the end.
    assert_eq!(
        limits(1, 3, 1, 3.0).check(&ended),
        Some(StopReason::SearchEnded)
    );
    assert_eq!(
        limits(1, 9, 9, 3.0).check(&ended),
        Some(StopReason::SearchEnded)
    );
    assert_eq!(
        limits(9, 3, 9, 3.0).check(&ended),
        Some(StopReason::SearchEnded)
    );
    assert_eq!(
        limits(9, 9, 1, 3.0).check(&ended),
        Some(StopReason::SearchEnded)
    );
    // The target and the end.
    assert_eq!(
        limits(9, 9, 9, 4.0).check(&ended),
        Some(StopReason::TargetReached)
    );
}

// trace: ENG-07 REP-02
#[test]
fn the_answer_for_a_report_is_the_same_whatever_was_checked_before() {
    let all = reports(
        minimized(),
        &[&[5.0, 6.0], &[4.0, 7.0], &[8.0, 9.0], &[3.0, 9.5]],
        2,
    );
    let limits = Limits::through_generation(3)
        .evaluations(7)
        .unwrap()
        .stagnation(1)
        .unwrap()
        .target(3.5)
        .unwrap();
    let forwards: Vec<Option<StopReason>> = all.iter().map(|report| limits.check(report)).collect();
    assert_eq!(
        forwards,
        [
            None,
            None,
            Some(StopReason::EvaluationLimit),
            Some(StopReason::TargetReached),
        ]
    );
    // In another order, each twice, and with other limits in between.
    let others = Limits::through_generation(0);
    for report in all.iter().rev().chain(&all) {
        let before = limits.clone();
        let first = limits.check(report);
        let _other = others.check(report);
        assert_eq!(limits.check(report), first);
        assert_eq!(
            first,
            forwards[usize::try_from(report.generation()).unwrap()]
        );
        assert_eq!(limits, before);
    }
}

// ---------------------------------------------------------------------------
// Numbers near the ceilings. No search of such a length is run: the function
// that decides is given the numbers that `check` reads of a report.

/// Numbers that no limit ends, of a search that goes on.
fn seen() -> Seen {
    Seen {
        direction: Direction::Minimize,
        champion: None,
        generation: 0,
        evaluations: 0,
        next_batch: 1,
        stagnant: 0,
    }
}

/// The slow statement of what the limits decide, in numbers that are wide
/// enough for every sum. It has the conditions in the order of the code, so
/// it notices a sum that overflows and a comparison that is changed, and
/// not an order that is wrong in both: the test of the order holds that.
fn slow_decision(limits: &Limits, seen: &Seen) -> Option<StopReason> {
    let target_holds = match (limits.target_value(), seen.champion) {
        (Some(target), Some(value)) => match seen.direction {
            Direction::Minimize => value <= target,
            Direction::Maximize => value >= target,
        },
        _ => false,
    };
    let search_ended = seen.next_batch == 0;
    let generations_hold = u64::from(seen.generation) >= u64::from(limits.generation_limit());
    let evaluations_hold = limits.evaluation_limit().is_some_and(|limit| {
        u128::from(seen.evaluations) + u128::from(seen.next_batch) > u128::from(limit)
    });
    let stagnation_holds = limits
        .stagnation_limit()
        .is_some_and(|limit| seen.stagnant >= limit);
    if target_holds {
        Some(StopReason::TargetReached)
    } else if search_ended {
        Some(StopReason::SearchEnded)
    } else if generations_hold {
        Some(StopReason::GenerationLimit)
    } else if evaluations_hold {
        Some(StopReason::EvaluationLimit)
    } else if stagnation_holds {
        Some(StopReason::Stagnation)
    } else {
        None
    }
}

// trace: ENG-07 LIM-generations
#[test]
fn the_generation_limit_is_compared_near_the_end_of_its_range() {
    let at = |generation: u32| Seen {
        generation,
        ..seen()
    };
    let last = Limits::through_generation(u32::MAX);
    assert_eq!(
        last.decide(&at(u32::MAX)),
        Some(StopReason::GenerationLimit)
    );
    assert_eq!(last.decide(&at(u32::MAX - 1)), None);
    assert_eq!(last.decide(&at(0)), None);
    let before = Limits::through_generation(u32::MAX - 1);
    assert_eq!(
        before.decide(&at(u32::MAX)),
        Some(StopReason::GenerationLimit)
    );
    assert_eq!(
        before.decide(&at(u32::MAX - 1)),
        Some(StopReason::GenerationLimit)
    );
    assert_eq!(before.decide(&at(u32::MAX - 2)), None);

    // The report of the generation with the largest number gives a next
    // batch of 0, so a run that gets there ends because its search ended,
    // under every limit of generations.
    let ended = Seen {
        generation: u32::MAX,
        next_batch: 0,
        ..seen()
    };
    for limits in [last, before, Limits::through_generation(0)] {
        assert_eq!(limits.decide(&ended), Some(StopReason::SearchEnded));
    }
}

// trace: ENG-07 LIM-evaluations
#[test]
fn the_evaluation_limit_is_compared_near_the_end_of_its_range() {
    let at = |evaluations: u64, next_batch: u64| Seen {
        evaluations,
        next_batch,
        ..seen()
    };
    let largest = Limits::through_generation(9).evaluations(u64::MAX).unwrap();
    // The sum is the limit: the batch fills it.
    assert_eq!(largest.decide(&at(u64::MAX - 1, 1)), None);
    assert_eq!(largest.decide(&at(0, u64::MAX)), None);
    // A next batch of 0 exceeds no limit: the run ends because its search
    // ended, also where more was evaluated than the limit allows.
    assert_eq!(
        largest.decide(&at(u64::MAX, 0)),
        Some(StopReason::SearchEnded)
    );
    let one = Limits::through_generation(9).evaluations(1).unwrap();
    assert_eq!(one.decide(&at(2, 0)), Some(StopReason::SearchEnded));
    // A sum that leaves the range of 64 bits is above every limit.
    assert_eq!(
        largest.decide(&at(u64::MAX, 1)),
        Some(StopReason::EvaluationLimit)
    );
    assert_eq!(
        largest.decide(&at(1, u64::MAX)),
        Some(StopReason::EvaluationLimit)
    );
    assert_eq!(
        largest.decide(&at(u64::MAX, u64::MAX)),
        Some(StopReason::EvaluationLimit)
    );
    let half = 1_u64 << 63;
    assert_eq!(
        largest.decide(&at(half, half)),
        Some(StopReason::EvaluationLimit)
    );
    assert_eq!(largest.decide(&at(half, half - 1)), None);

    let below = Limits::through_generation(9)
        .evaluations(u64::MAX - 1)
        .unwrap();
    assert_eq!(below.decide(&at(u64::MAX - 2, 1)), None);
    assert_eq!(
        below.decide(&at(u64::MAX - 1, 1)),
        Some(StopReason::EvaluationLimit)
    );
    assert_eq!(
        below.decide(&at(u64::MAX, 1)),
        Some(StopReason::EvaluationLimit)
    );
}

// trace: ENG-07 LIM-stagnation
#[test]
fn the_stagnation_limit_is_compared_near_the_end_of_its_range() {
    let at = |stagnant: u32| Seen { stagnant, ..seen() };
    let largest = Limits::through_generation(u32::MAX)
        .stagnation(u32::MAX)
        .unwrap();
    assert_eq!(largest.decide(&at(u32::MAX)), Some(StopReason::Stagnation));
    assert_eq!(largest.decide(&at(u32::MAX - 1)), None);
    let below = Limits::through_generation(u32::MAX)
        .stagnation(u32::MAX - 1)
        .unwrap();
    assert_eq!(
        below.decide(&at(u32::MAX - 1)),
        Some(StopReason::Stagnation)
    );
    assert_eq!(below.decide(&at(u32::MAX - 2)), None);
}

/// Every combination of a few numbers at the ends of each range and next
/// to each limit, against the slow statement.
// trace: ENG-07 LIM-generations LIM-evaluations LIM-stagnation
#[test]
fn what_the_limits_decide_is_the_slow_statement_for_numbers_at_the_ends_of_each_range() {
    let small = [0, 1, u32::MAX - 1, u32::MAX];
    let wide = [0, 1, (1 << 63) - 1, 1 << 63, u64::MAX - 1, u64::MAX];
    let champions = [None, Some(-1.0), Some(1.0)];
    let directions = [Direction::Minimize, Direction::Maximize];

    let mut all_limits = Vec::new();
    for generation in small {
        for evaluations in [None, Some(1), Some(1 << 63), Some(u64::MAX)] {
            for stagnation in [None, Some(1), Some(u32::MAX)] {
                for target in [None, Some(0.0)] {
                    let mut limits = Limits::through_generation(generation);
                    if let Some(limit) = evaluations {
                        limits = limits.evaluations(limit).unwrap();
                    }
                    if let Some(limit) = stagnation {
                        limits = limits.stagnation(limit).unwrap();
                    }
                    if let Some(value) = target {
                        limits = limits.target(value).unwrap();
                    }
                    all_limits.push(limits);
                }
            }
        }
    }

    assert_eq!(all_limits.len(), 96);
    // The interpreter is slow: it takes one of every eleven limits. The nine
    // that it takes have each kind of each limit among them, which is what
    // eleven was chosen for; one of every twelve had no limit on stagnation
    // and no target among them, and the count below shows that. A run without
    // the interpreter takes all of them, and then those nine alone, so that
    // it holds what the interpreter is asked.
    let under_the_interpreter = 11;
    let strides: &[usize] = if cfg!(miri) {
        &[under_the_interpreter]
    } else {
        &[1, under_the_interpreter]
    };
    for &stride in strides {
        let mut compared = 0_usize;
        let mut reasons = [0_u32; 6];
        for limits in all_limits.iter().step_by(stride) {
            for generation in small {
                for evaluations in wide {
                    for next_batch in wide {
                        for stagnant in small {
                            for champion in champions {
                                for direction in directions {
                                    let seen = Seen {
                                        direction,
                                        champion,
                                        generation,
                                        evaluations,
                                        next_batch,
                                        stagnant,
                                    };
                                    let decided = limits.decide(&seen);
                                    assert_eq!(
                                        decided,
                                        slow_decision(limits, &seen),
                                        "{limits:?} {seen:?}"
                                    );
                                    compared += 1;
                                    let at = match decided {
                                        None => 0,
                                        Some(StopReason::TargetReached) => 1,
                                        Some(StopReason::SearchEnded) => 2,
                                        Some(StopReason::GenerationLimit) => 3,
                                        Some(StopReason::EvaluationLimit) => 4,
                                        Some(StopReason::Stagnation) => 5,
                                        Some(other) => panic!("{other:?} is no reason of a limit"),
                                    };
                                    reasons[at] += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(
            compared,
            all_limits.len().div_ceil(stride) * 4 * 6 * 6 * 4 * 3 * 2
        );
        // Each answer is given often.
        assert!(
            reasons.iter().all(|count| *count > 500),
            "of every {stride}: {reasons:?}"
        );
    }
}

// trace: ENG-07
#[test]
fn check_reads_of_a_report_what_the_function_that_decides_is_given() {
    // A report with numbers that can be told apart, in each direction.
    for (objective, direction) in [
        (minimized(), Direction::Minimize),
        (maximized(), Direction::Maximize),
    ] {
        let report = report(objective, &[&[5.0, 6.0, 7.0], &[8.0, 9.0], &[4.0, 9.5]], 4);
        assert_eq!(report.direction(), direction);
        assert_eq!((report.generation(), report.evaluations()), (2, 7));
        assert_eq!((report.next_batch(), report.stagnant()), (4, 0));

        // Each limit one below and at the number of the report.
        assert_eq!(Limits::through_generation(3).check(&report), None);
        assert_eq!(
            Limits::through_generation(2).check(&report),
            Some(StopReason::GenerationLimit)
        );
        let evaluations = |limit: u64| Limits::through_generation(9).evaluations(limit).unwrap();
        assert_eq!(evaluations(11).check(&report), None);
        assert_eq!(
            evaluations(10).check(&report),
            Some(StopReason::EvaluationLimit)
        );
    }
    // The stagnation, in a report in which it is not 0.
    let report = report(minimized(), &[&[5.0], &[6.0], &[7.0]], 1);
    assert_eq!(report.stagnant(), 2);
    let stagnation = |limit: u32| Limits::through_generation(9).stagnation(limit).unwrap();
    assert_eq!(stagnation(3).check(&report), None);
    assert_eq!(stagnation(2).check(&report), Some(StopReason::Stagnation));
}
