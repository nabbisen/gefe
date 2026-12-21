use core::num::NonZeroUsize;
use std::vec::Vec;

use gefe_core::{
    ConfigError, Evaluation, Fault, Fitness, Id, Individual, Objective, Objectives, Purpose,
    Ranking, Rng, RootKey, Seed, Ties,
};
use proptest::prelude::{Strategy, prop_assert_eq};

use super::{MAX_TOURNAMENT_SIZE, Tournament};
use crate::counting::{at_least, count};
use crate::property_config::check;

fn stream_of(seed: u64) -> Rng {
    RootKey::from_seed(Seed(seed))
        .for_purpose(Purpose::Caller)
        .stream()
}

/// A ranking of `len` individuals. The individual with the identifier `n`
/// has the error `n`, and those from `valid` on have a fault, so the
/// individual at each position has that position as its identifier.
fn ranked(len: usize, valid: usize) -> Ranking<()> {
    let objectives = Objectives::single(Objective::minimize("error").unwrap());
    let individuals: Vec<Individual<()>> = (0..len)
        .map(|at| {
            let evaluation: Evaluation = if at < valid {
                Fitness::new(&[f64::from(u32::try_from(at).unwrap())])
            } else {
                Err(Fault::Infeasible)
            };
            Individual::new(Id::new(at as u64), 0, &[], (), evaluation)
        })
        .collect();
    Ranking::sort(&objectives, Ties::Older, individuals)
}

// trace: ENG-15 LIM-tournament
#[test]
fn a_tournament_of_no_rank_is_refused_with_the_field() {
    assert_eq!(Tournament::new(0), Err(ConfigError::zero("size")));
}

// trace: ENG-15 LIM-tournament
#[test]
fn a_tournament_is_accepted_at_its_ceiling_and_refused_one_beyond() {
    assert_eq!(MAX_TOURNAMENT_SIZE, 65_536);
    let largest = Tournament::new(MAX_TOURNAMENT_SIZE).unwrap();
    assert_eq!(largest.size(), MAX_TOURNAMENT_SIZE);
    assert_eq!(
        Tournament::new(MAX_TOURNAMENT_SIZE + 1),
        Err(ConfigError::above_ceiling("size", 65_536))
    );
    assert_eq!(
        Tournament::new(usize::MAX),
        Err(ConfigError::above_ceiling("size", 65_536))
    );
}

#[test]
fn a_tournament_has_the_size_that_it_was_built_with() {
    for size in [1, 2, 3, 7, 1_000] {
        assert_eq!(Tournament::new(size).unwrap().size(), size);
    }
    assert_eq!(Tournament::new(4), Tournament::new(4));
    assert_ne!(Tournament::new(4), Tournament::new(5));
}

/// The slow statement of a tournament: `size` positions, each one bounded
/// draw of the number of ranks, and the smallest of them.
fn slow_tournament(size: usize, len: NonZeroUsize, rng: &mut Rng) -> usize {
    let mut drawn = Vec::new();
    for _ in 0..size {
        drawn.push(rng.index(len));
    }
    drawn.into_iter().min().unwrap()
}

/// The cases of the property test of a tournament: a seed, the number of
/// ranks, the size of the tournament, and how many of the individuals are
/// valid, where they are that many.
fn tournaments() -> impl Strategy<Value = (u64, usize, usize, usize)> {
    (0..u64::MAX, 1..=12_usize, 1..=9_usize, 0..=12_usize)
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_tournaments_makes_each_kind_of_tournament() {
    let cases = tournaments();
    let of = |seed: u64, holds: &dyn Fn(usize, usize, usize) -> bool| {
        count(seed, &cases, |(_, len, size, valid)| {
            holds(*len, *size, *valid)
        })
    };
    at_least(
        of(0x0701_0003, &|_, size, _| size == 1),
        150,
        "a size of one",
    );
    at_least(
        of(0x0701_0004, &|len, size, _| size > len),
        550,
        "more draws than ranks",
    );
    at_least(of(0x0701_0005, &|len, _, _| len == 1), 100, "one rank");
    at_least(
        of(0x0701_0006, &|len, _, valid| valid < len),
        880,
        "an invalid individual",
    );
    at_least(
        of(0x0701_0007, &|_, _, valid| valid == 0),
        80,
        "none is valid",
    );
    at_least(
        of(0x0701_0008, &|len, _, valid| valid >= len),
        880,
        "all are valid",
    );
}

// trace: ENG-03 GA-06
#[test]
fn a_tournament_draws_as_many_ranks_as_its_size_and_returns_the_best_of_them() {
    let cases = tournaments();
    check(0x0701_0001, 2_000, &cases, |(seed, len, size, valid)| {
        let ranking = ranked(len, valid.min(len));
        let tournament = Tournament::new(size).unwrap();
        let mut rng = stream_of(seed);
        let mut slow = stream_of(seed);
        // Several selections from one stream: each goes on where the one
        // before ended.
        for _ in 0..3 {
            let chosen = ranking.choose(&tournament, &mut rng).unwrap();
            let position = slow_tournament(size, NonZeroUsize::new(len).unwrap(), &mut slow);
            prop_assert_eq!(chosen.id(), Id::new(position as u64));
        }
        // Nothing else was drawn: both streams are at the same place.
        prop_assert_eq!(rng.next_u64(), slow.next_u64());
        Ok(())
    });
}

#[test]
fn a_tournament_of_one_chooses_the_rank_that_it_drew() {
    let ranking = ranked(5, 5);
    let tournament = Tournament::new(1).unwrap();
    let mut rng = stream_of(11);
    let mut slow = stream_of(11);
    let mut seen = [false; 5];
    for _ in 0..200 {
        let chosen = ranking.choose(&tournament, &mut rng).unwrap();
        let position = slow.index(NonZeroUsize::new(5).unwrap());
        assert_eq!(chosen.id(), Id::new(position as u64));
        seen[position] = true;
    }
    // Every rank is chosen, also the last.
    assert_eq!(seen, [true; 5]);
}

#[test]
fn a_larger_tournament_chooses_the_best_more_often() {
    let ranking = ranked(10, 10);
    let firsts = |size: usize| {
        let tournament = Tournament::new(size).unwrap();
        let mut rng = stream_of(5);
        let chosen = (0..2_000)
            .filter(|_| ranking.choose(&tournament, &mut rng).unwrap().id() == Id::new(0));
        chosen.count()
    };
    // The chance of the first of ten: 0.1 with one draw, 0.19 with two, and
    // about 0.41 with five.
    let (one, two, five) = (firsts(1), firsts(2), firsts(5));
    assert!((140..=260).contains(&one), "{one}");
    assert!((310..=450).contains(&two), "{two}");
    assert!((740..=900).contains(&five), "{five}");
}

#[test]
fn a_tournament_over_one_individual_chooses_it() {
    let ranking = ranked(1, 0);
    let mut rng = stream_of(3);
    for size in [1, 2, 9] {
        let tournament = Tournament::new(size).unwrap();
        let chosen = ranking.choose(&tournament, &mut rng).unwrap();
        assert_eq!(chosen.id(), Id::new(0));
    }
}
