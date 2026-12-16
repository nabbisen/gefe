use core::cell::{Cell, RefCell};
use core::cmp::Ordering;
use core::num::NonZeroUsize;
use std::vec::Vec;

use proptest::prelude::{prop_assert, prop_assert_eq};

use super::{Rank, Ranking, RankingView};
use crate::generators::{entries, objectives, objectives_and_population, ties};
use crate::property_config::check;
use crate::{
    Direction, Evaluation, Fault, Fitness, Id, Individual, Objective, Objectives, Purpose, Rng,
    RootKey, Seed,
};
use crate::{Select, Ties, rank_order};

const CASES: u32 = 1_000;

fn stream_of(seed: u64) -> Rng {
    RootKey::from_seed(Seed(seed))
        .for_purpose(Purpose::Caller)
        .stream()
}

fn minimized() -> Objectives {
    Objectives::single(Objective::minimize("error").unwrap())
}

/// Individuals with the given identifiers and evaluations. The genotype of
/// each is the place at which it was given.
fn individuals(entries: &[(Id, Evaluation)]) -> Vec<Individual<usize>> {
    entries
        .iter()
        .enumerate()
        .map(|(place, (id, evaluation))| Individual::new(*id, 0, &[], place, evaluation.clone()))
        .collect()
}

/// A ranking of individuals with the given errors, with identifiers in the
/// order in which they are given.
fn ranked(errors: &[f64]) -> Ranking<usize> {
    let entries: Vec<(Id, Evaluation)> = (0..)
        .map(Id::new)
        .zip(errors.iter().map(|error| Fitness::new(&[*error])))
        .collect();
    Ranking::sort(&minimized(), Ties::Older, individuals(&entries))
}

fn in_the_order<G>(objectives: &Objectives, ties: Ties, ranking: &Ranking<G>) -> bool {
    ranking.as_slice().windows(2).all(|pair| {
        let (a, b) = (&pair[0], &pair[1]);
        rank_order(
            objectives,
            ties,
            (a.id(), a.evaluation()),
            (b.id(), b.evaluation()),
        ) != Ordering::Greater
    })
}

/// A selection that does to its view what a test gives it, and returns the
/// rank that this gives.
struct With<F>(F);

impl<F: for<'v> Fn(&RankingView<'v>, &mut Rng) -> Rank<'v>> Select for With<F> {
    fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v> {
        (self.0)(view, rng)
    }
}

/// The selection of a closure. The bound gives the closure the signature of
/// a selection: the rank that it returns has the mark of the view that it
/// was given.
fn with<F: for<'v> Fn(&RankingView<'v>, &mut Rng) -> Rank<'v>>(function: F) -> With<F> {
    With(function)
}

// ---------------------------------------------------------------------------
// The ranking

#[test]
fn an_empty_ranking_and_a_sort_of_nothing_hold_no_individual() {
    for ranking in [
        Ranking::<u8>::empty(&minimized()),
        Ranking::sort(&minimized(), Ties::Newer, Vec::new()),
    ] {
        assert_eq!(ranking.len(), 0);
        assert!(ranking.is_empty());
        assert!(ranking.as_slice().is_empty());
        assert!(ranking.first().is_none());
        assert!(ranking.into_vec().is_empty());
    }
    // A genotype needs no default of its own for that.
    struct NoDefault;
    assert!(Ranking::<NoDefault>::empty(&minimized()).is_empty());
    assert!(Ranking::sort(&minimized(), Ties::Older, Vec::<Individual<u8>>::new()).is_empty());
}

// trace: INV-01 ENG-11
#[test]
fn a_sort_of_the_individuals_of_a_run_is_in_the_one_order() {
    let cases = (objectives_and_population(), ties());
    check(
        0x0503_0001,
        CASES,
        &cases,
        |((objectives, population), ties)| {
            let ranking = Ranking::sort(&objectives, ties, individuals(&population));
            prop_assert_eq!(ranking.len(), population.len());
            prop_assert!(!ranking.is_empty());
            // Each ranks before the next, and never as its equal.
            for pair in ranking.as_slice().windows(2) {
                let (a, b) = (&pair[0], &pair[1]);
                let order = rank_order(
                    &objectives,
                    ties,
                    (a.id(), a.evaluation()),
                    (b.id(), b.evaluation()),
                );
                prop_assert_eq!(order, Ordering::Less);
            }
            // The same individuals, each once, with what it was given.
            let mut places: Vec<usize> = ranking
                .as_slice()
                .iter()
                .map(|individual| *individual.genotype())
                .collect();
            for individual in ranking.as_slice() {
                let (id, evaluation) = &population[*individual.genotype()];
                prop_assert_eq!(individual.id(), *id);
                prop_assert_eq!(individual.evaluation(), evaluation);
            }
            places.sort_unstable();
            prop_assert_eq!(places, (0..population.len()).collect::<Vec<_>>());
            // The first is the best, and the valid ones stand before the invalid ones.
            prop_assert_eq!(
                ranking.first().map(Individual::id),
                ranking.as_slice().first().map(Individual::id)
            );
            let valid = ranking
                .as_slice()
                .iter()
                .take_while(|individual| individual.evaluation().is_ok())
                .count();
            prop_assert!(
                ranking.as_slice()[valid..]
                    .iter()
                    .all(|individual| individual.evaluation().is_err())
            );
            Ok(())
        },
    );
}

// trace: INV-01 SAF-22
#[test]
fn a_sort_of_whatever_it_is_given_ends_in_the_order_and_keeps_equal_entries_as_given() {
    let cases = (
        objectives(),
        proptest::collection::vec(entries(), 1..=20),
        ties(),
    );
    check(0x0503_0002, CASES, &cases, |(objectives, lists, ties)| {
        let given: Vec<(Id, Evaluation)> = lists.into_iter().flatten().collect();
        let ranking = Ranking::sort(&objectives, ties, individuals(&given));
        prop_assert_eq!(ranking.len(), given.len());
        prop_assert!(in_the_order(&objectives, ties, &ranking));
        // Two that rank equal stand in the order in which they were given.
        for pair in ranking.as_slice().windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if rank_order(
                &objectives,
                ties,
                (a.id(), a.evaluation()),
                (b.id(), b.evaluation()),
            ) == Ordering::Equal
            {
                prop_assert!(a.genotype() < b.genotype());
            }
        }
        Ok(())
    });
}

// trace: ENG-11
#[test]
fn the_rule_for_ties_decides_the_order_of_equal_fitnesses() {
    let entries: Vec<(Id, Evaluation)> = [(4, 1.0), (2, 1.0), (9, 0.5), (7, 1.0)]
        .into_iter()
        .map(|(id, error)| (Id::new(id), Fitness::new(&[error])))
        .collect();
    let numbers = |ties| -> Vec<u64> {
        let ranking = Ranking::sort(&minimized(), ties, individuals(&entries));
        ranking
            .as_slice()
            .iter()
            .map(|individual| individual.id().get())
            .collect()
    };
    assert_eq!(numbers(Ties::Older), [9, 2, 4, 7]);
    assert_eq!(numbers(Ties::Newer), [9, 7, 4, 2]);
}

#[test]
fn truncate_keeps_the_best_and_all_of_them_where_there_are_not_more() {
    let errors = [5.0, 1.0, 4.0, 2.0, 3.0];
    for len in 0..=7 {
        let mut ranking = ranked(&errors);
        ranking.truncate(len);
        let kept: Vec<usize> = ranking
            .as_slice()
            .iter()
            .map(|individual| *individual.genotype())
            .collect();
        let best = [1, 3, 4, 2, 0];
        assert_eq!(kept, best[..len.min(5)], "{len}");
        assert_eq!(ranking.len(), len.min(5));
        assert_eq!(ranking.is_empty(), len == 0);
        assert_eq!(
            ranking.first().map(|individual| *individual.genotype()),
            best[..len.min(5)].first().copied()
        );
    }
}

#[test]
fn a_ranking_gives_its_individuals_back_in_its_order() {
    let ranking = ranked(&[3.0, 1.0, 2.0]);
    let copy = ranking.clone();
    let places: Vec<usize> = ranking
        .into_vec()
        .into_iter()
        .map(|individual| *individual.genotype())
        .collect();
    assert_eq!(places, [1, 2, 0]);
    assert_eq!(copy.as_slice().len(), 3);
    assert_eq!(*copy.first().unwrap().genotype(), 1);
}

// ---------------------------------------------------------------------------
// `choose`

// trace: SAF-22
#[test]
fn choose_of_an_empty_ranking_gives_nothing_asks_nothing_and_draws_nothing() {
    let asked = Cell::new(0_u32);
    let selection = with(|view, rng| {
        asked.set(asked.get() + 1);
        view.draw(rng)
    });
    let (mut rng, mut untouched) = (stream_of(9), stream_of(9));
    let empty = Ranking::<usize>::empty(&minimized());
    assert!(empty.choose(&selection, &mut rng).is_none());
    let mut emptied = ranked(&[1.0, 2.0]);
    emptied.truncate(0);
    assert!(emptied.choose(&selection, &mut rng).is_none());
    assert_eq!(asked.get(), 0);
    assert_eq!(rng.next_u64(), untouched.next_u64());
}

// trace: ENG-11
#[test]
fn choose_returns_the_individual_at_the_position_of_the_rank() {
    let cases = (objectives_and_population(), ties(), proptest::num::u64::ANY);
    check(
        0x0503_0011,
        CASES,
        &cases,
        |((objectives, population), ties, seed)| {
            let ranking = Ranking::sort(&objectives, ties, individuals(&population));
            // Each position, by a selection that asks for it.
            for position in 0..ranking.len() {
                let at = with(|view, _rng| view.rank(position).unwrap());
                let chosen = ranking.choose(&at, &mut stream_of(seed)).unwrap();
                prop_assert_eq!(chosen.id(), ranking.as_slice()[position].id());
                prop_assert_eq!(chosen.genotype(), ranking.as_slice()[position].genotype());
            }
            // The best one, and a drawn one.
            let best = with(|view, _rng| view.best());
            prop_assert_eq!(
                ranking
                    .choose(&best, &mut stream_of(seed))
                    .map(Individual::id),
                ranking.first().map(Individual::id)
            );
            let position = Cell::new(usize::MAX);
            let drawn = with(|view, rng| {
                let rank = view.draw(rng);
                position.set(rank.position());
                rank
            });
            let chosen = ranking.choose(&drawn, &mut stream_of(seed)).unwrap();
            prop_assert_eq!(chosen.id(), ranking.as_slice()[position.get()].id());
            Ok(())
        },
    );
}

// ---------------------------------------------------------------------------
// The view and its ranks

// trace: SAF-22
#[test]
fn a_view_has_the_length_and_the_directions_of_its_ranking_and_no_rank_beyond_the_last() {
    let cases = (objectives_and_population(), ties());
    check(
        0x0503_0021,
        CASES,
        &cases,
        |((objectives, population), ties)| {
            let ranking = Ranking::sort(&objectives, ties, individuals(&population));
            let seen = RefCell::new(Vec::new());
            let looks = with(|view, _rng| {
                let mut seen = seen.borrow_mut();
                seen.push(view.len().get() == ranking.len());
                let directions: Vec<Direction> = view.directions().collect();
                let sorted_under: Vec<Direction> =
                    objectives.iter().map(Objective::direction).collect();
                seen.push(directions == sorted_under);
                seen.push(view.best().position() == 0);
                seen.push(view.best().evaluation() == ranking.as_slice()[0].evaluation());
                // Each rank is at its position, with the evaluation of its individual.
                for (position, individual) in ranking.as_slice().iter().enumerate() {
                    let rank = view.rank(position);
                    seen.push(rank.is_some_and(|rank| {
                        rank.position() == position && rank.evaluation() == individual.evaluation()
                    }));
                }
                for beyond in [ranking.len(), ranking.len() + 1, usize::MAX] {
                    seen.push(view.rank(beyond).is_none());
                }
                view.best()
            });
            prop_assert!(ranking.choose(&looks, &mut stream_of(1)).is_some());
            prop_assert!(seen.borrow().len() >= 7);
            prop_assert!(seen.borrow().iter().all(|held| *held));
            Ok(())
        },
    );
}

// trace: REP-10
#[test]
fn a_draw_is_the_rank_at_the_index_of_the_length_and_one_bounded_draw() {
    for len in [1, 2, 3, 7, 64, 1_000] {
        let errors: Vec<f64> = (0..len).map(f64::from).collect();
        let ranking = ranked(&errors);
        let length = NonZeroUsize::new(ranking.len()).unwrap();
        for seed in 0..20 {
            let (mut rng, mut twin) = (stream_of(seed), stream_of(seed));
            let drawn = RefCell::new(Vec::new());
            let three = with(|view, rng| {
                let ranks = [view.draw(rng), view.draw(rng), view.draw(rng)];
                drawn.borrow_mut().extend(
                    ranks
                        .iter()
                        .map(|rank| (rank.position(), rank.evaluation().clone())),
                );
                ranks[0]
            });
            let chosen = ranking.choose(&three, &mut rng).unwrap();
            // The same three indices from a stream of the same seed, in their order.
            let expected: Vec<usize> = (0..3).map(|_| twin.index(length)).collect();
            let positions: Vec<usize> = drawn
                .borrow()
                .iter()
                .map(|(position, _)| *position)
                .collect();
            assert_eq!(positions, expected, "{len} {seed}");
            for (position, evaluation) in drawn.borrow().iter() {
                assert_eq!(evaluation, ranking.as_slice()[*position].evaluation());
            }
            assert_eq!(chosen.id(), ranking.as_slice()[expected[0]].id());
            // Nothing more was drawn: the two streams go on alike.
            assert_eq!(rng.next_u64(), twin.next_u64(), "{len} {seed}");
        }
    }
}

#[test]
fn every_rank_of_a_small_view_is_drawn() {
    let ranking = ranked(&[1.0, 2.0, 3.0, 4.0, 5.0]);
    let seen = RefCell::new([0_u32; 5]);
    let draws = with(|view, rng| {
        for _ in 0..500 {
            seen.borrow_mut()[view.draw(rng).position()] += 1;
        }
        view.best()
    });
    assert!(ranking.choose(&draws, &mut stream_of(11)).is_some());
    // Each of the five about a hundred times. The stream is fixed, so the counts are.
    assert!(
        seen.borrow().iter().all(|count| *count > 60),
        "{:?}",
        seen.borrow()
    );
}

// trace: ENG-11
#[test]
fn ranks_before_and_better_of_agree_with_the_positions() {
    let ranking = ranked(&[4.0, 1.0, 3.0, 2.0]);
    let held = Cell::new(0_u32);
    let compares = with(|view, _rng| {
        for a in 0..4 {
            for b in 0..4 {
                let (first, second) = (view.rank(a).unwrap(), view.rank(b).unwrap());
                let agrees = first.ranks_before(&second) == (a < b)
                    && Rank::better_of(first, second).position() == a.min(b)
                    && Rank::better_of(second, first).position() == a.min(b);
                held.set(held.get() + u32::from(agrees));
            }
        }
        // A rank is not before itself, and a copy of it is the same rank.
        let rank = view.rank(2).unwrap();
        let copy = rank;
        held.set(held.get() + u32::from(!rank.ranks_before(&copy) && copy.position() == 2));
        Rank::better_of(view.rank(3).unwrap(), view.rank(1).unwrap())
    });
    let chosen = ranking.choose(&compares, &mut stream_of(1)).unwrap();
    assert_eq!(held.get(), 17);
    assert_eq!(*chosen.genotype(), 3);
}

// trace: ENG-12
#[test]
fn a_rank_shows_the_evaluation_of_its_individual_also_where_it_is_a_fault() {
    let entries = [
        (Id::new(0), Err(Fault::Budget)),
        (Id::new(1), Fitness::new(&[2.0])),
        (Id::new(2), Err(Fault::Undefined)),
    ];
    let ranking = Ranking::sort(&minimized(), Ties::Older, individuals(&entries));
    let seen = RefCell::new(Vec::new());
    let reads = with(|view, _rng| {
        seen.borrow_mut()
            .extend((0..3).map(|position| view.rank(position).unwrap().evaluation().clone()));
        view.rank(2).unwrap()
    });
    let chosen = ranking.choose(&reads, &mut stream_of(1)).unwrap();
    assert_eq!(
        *seen.borrow(),
        [
            Fitness::new(&[2.0]),
            Err(Fault::Budget),
            Err(Fault::Undefined)
        ]
    );
    assert_eq!(chosen.id(), Id::new(2));
}

#[test]
fn a_view_is_printed_without_its_evaluations_and_a_rank_without_its_mark() {
    let ranking = ranked(&[1.0, 2.0]);
    let printed = RefCell::new(Vec::new());
    let prints = with(|view, _rng| {
        printed.borrow_mut().push(std::format!("{view:?}"));
        printed.borrow_mut().push(std::format!("{:?}", view.best()));
        view.best()
    });
    assert!(ranking.choose(&prints, &mut stream_of(1)).is_some());
    let printed = printed.borrow();
    assert!(
        printed[0].starts_with("RankingView { len: 2, directions: [Minimize], .."),
        "{}",
        printed[0]
    );
    assert!(printed[0].ends_with(".. }"), "{}", printed[0]);
    assert_eq!(
        printed[1],
        "Rank { position: 0, evaluation: Ok(Fitness([1.0])) }"
    );
}

// trace: SAF-22
#[test]
fn a_ranking_remembers_the_directions_that_it_was_sorted_under() {
    let largest_first = Objectives::new(std::vec![
        Objective::maximize("score").unwrap(),
        Objective::minimize("size").unwrap(),
    ])
    .unwrap();
    let entries: Vec<(Id, Evaluation)> = [[1.0, 5.0], [3.0, 5.0], [3.0, 4.0]]
        .iter()
        .zip(0..)
        .map(|(values, number)| (Id::new(number), Fitness::new(values)))
        .collect();
    let ranking = Ranking::sort(&largest_first, Ties::Older, individuals(&entries));
    let order: Vec<usize> = ranking.as_slice().iter().map(|i| *i.genotype()).collect();
    assert_eq!(order, [2, 1, 0]);

    // The view has the directions of the sort. `choose` takes no
    // objectives, so no call can give the view others.
    let seen = RefCell::new(Vec::new());
    let reads = with(|view, _rng| {
        seen.borrow_mut()
            .push(view.directions().collect::<Vec<_>>());
        view.best()
    });
    assert!(ranking.choose(&reads, &mut stream_of(1)).is_some());
    // They stay what they were, whatever becomes of the ranking.
    let mut shorter = ranking.clone();
    shorter.truncate(1);
    assert!(shorter.choose(&reads, &mut stream_of(1)).is_some());
    let expected = std::vec![Direction::Maximize, Direction::Minimize];
    assert_eq!(*seen.borrow(), [expected.clone(), expected]);

    // A ranking of no individuals has its objectives too, and is printed
    // with their directions.
    let empty = Ranking::<usize>::empty(&largest_first);
    assert!(empty.is_empty());
    assert_eq!(
        std::format!("{empty:?}"),
        "Ranking { individuals: [], directions: [Maximize, Minimize] }"
    );
}

// trace: SAF-22
#[test]
fn a_fitness_that_lacks_values_is_not_the_first_of_a_ranking() {
    // What an evaluator that is broken could return, sorted by hand: no
    // search accepts such a batch.
    let entries: Vec<(Id, Evaluation)> = std::vec![
        (Id::new(0), Fitness::new(&[])),
        (Id::new(1), Fitness::new(&[9.0])),
        (Id::new(2), Err(Fault::Undefined)),
        (Id::new(3), Fitness::new(&[0.0])),
    ];
    for ties in [Ties::Older, Ties::Newer] {
        let ranking = Ranking::sort(&minimized(), ties, individuals(&entries));
        let order: Vec<u64> = ranking.as_slice().iter().map(|i| i.id().get()).collect();
        // The error 0, the error 9, the fitness of no values, the fault.
        assert_eq!(order, [3, 1, 0, 2]);
    }
}

// trace: SAF-22
#[test]
fn choose_gives_the_individual_at_the_position_of_its_own_ranking_or_none_for_any_rank() {
    // No selection that the compiler checks soundly returns a rank that is
    // not of its view. This test writes one out, which only code inside
    // this crate can do, to hold what `choose` then does.
    let ranking = ranked(&[3.0, 1.0, 2.0]);
    let places = |position: usize| {
        let rogue = with(move |view, _rng| Rank {
            position,
            evaluation: view.best().evaluation(),
            mark: core::marker::PhantomData,
        });
        let chosen = ranking.choose(&rogue, &mut stream_of(1));
        chosen.map(|individual| *individual.genotype())
    };
    // In the order of the errors: the second, the third, the first.
    assert_eq!(places(0), Some(1));
    assert_eq!(places(1), Some(2));
    assert_eq!(places(2), Some(0));
    // Beyond the last: nothing, and never the first or any other.
    assert_eq!(places(3), None);
    assert_eq!(places(4), None);
    assert_eq!(places(usize::MAX), None);
}
