//! Each of the three schemes finds each of the two known optima, from fixed
//! seeds. What the tests expect follows from the problems: every bit set, and
//! a sum of squares at most the target.
//!
//! The settings were found once, outside the tests, and are fixed here. Both
//! problems use a population of 50, a tournament of 3 and one-point crossover
//! at a chance of 0.9. Bit counting flips each bit with a chance of 1/64. The
//! quadratic problem moves each value with a chance of 0.1 by a normal number
//! times 0.01.
//!
//! The six tests are left out under the interpreter: each runs a search for
//! many generations, which takes too long there.

use gefe_core::{Evaluate, Individual, Probability, Search, Seed, StopReason, Ties};
use gefe_engine::{Config, Cross, Engine, Limits, Scheme, Tournament};
use gefe_ga::OnePointCrossover;

use crate::driver::run;
use crate::problems::{
    BITS, REALS, bit_counting, bit_space, quadratic, real_space, sum_of_squares,
};

const POPULATION: usize = 50;
const SEEDS: [u64; 3] = [1, 2, 3];
/// The target of the quadratic problem, which the RFC names.
const TARGET: f64 = 0.000_001;

const GENERATIONAL: Scheme = Scheme::Generational { elites: 1 };
const PLUS: Scheme = Scheme::Plus {
    offspring: POPULATION,
};
const COMMA: Scheme = Scheme::Comma {
    offspring: 4 * POPULATION,
};

/// Runs a search until its champion reaches `target`, or through generation
/// `last`, and gives the champion, which a run that reached its target has.
fn champion_at_the_target<S, E>(
    mut search: S,
    evaluator: &E,
    target: f64,
    last: u32,
) -> Individual<S::Genotype>
where
    S: Search,
    S::Genotype: Clone,
    E: Evaluate<S::Genotype>,
{
    let limits = Limits::through_generation(last).target(target).unwrap();
    let outcome = run(&mut search, evaluator, &limits).unwrap();
    assert_eq!(outcome.reason, StopReason::TargetReached);
    search.champion().unwrap().clone()
}

fn every_bit_is_found(scheme: Scheme) {
    for seed in SEEDS {
        let space = bit_space().unwrap();
        let evaluator = bit_counting();
        let engine = Engine::new(
            Config::new(POPULATION, scheme.clone(), Ties::Older),
            evaluator.objectives(),
            Seed(seed),
            space.initializer(),
            Tournament::new(3).unwrap(),
            Cross::new(
                OnePointCrossover,
                Probability::new(0.9).unwrap(),
                space.flip(Probability::new(1.0 / 64.0).unwrap()),
            ),
        )
        .unwrap();
        let champion = champion_at_the_target(engine, &evaluator, 64.0, 200);
        assert_eq!(*champion.genotype(), vec![true; BITS], "seed {seed}");
    }
}

fn the_quadratic_target_is_reached(scheme: Scheme) {
    for seed in SEEDS {
        let space = real_space().unwrap();
        let evaluator = quadratic();
        let engine = Engine::new(
            Config::new(POPULATION, scheme.clone(), Ties::Older),
            evaluator.objectives(),
            Seed(seed),
            space.initializer(),
            Tournament::new(3).unwrap(),
            Cross::new(
                OnePointCrossover,
                Probability::new(0.9).unwrap(),
                space
                    .gaussian(Probability::new(0.1).unwrap(), 0.01)
                    .unwrap(),
            ),
        )
        .unwrap();
        let champion = champion_at_the_target(engine, &evaluator, TARGET, 2_000);
        let values = champion.genotype();
        assert_eq!(values.len(), REALS);
        assert!(sum_of_squares(values) <= TARGET, "seed {seed}: {values:?}");
    }
}

// trace: GA-01 VER-17 VER-08
#[test]
#[cfg_attr(miri, ignore)]
fn bit_counting_reaches_64_under_the_generational_scheme() {
    every_bit_is_found(GENERATIONAL);
}

// trace: GA-01 VER-17 VER-08
#[test]
#[cfg_attr(miri, ignore)]
fn bit_counting_reaches_64_under_the_plus_scheme() {
    every_bit_is_found(PLUS);
}

// trace: GA-01 VER-17 VER-08
#[test]
#[cfg_attr(miri, ignore)]
fn bit_counting_reaches_64_under_the_comma_scheme() {
    every_bit_is_found(COMMA);
}

// trace: GA-01 GA-02 VER-17 VER-08
#[test]
#[cfg_attr(miri, ignore)]
fn the_quadratic_problem_reaches_its_target_under_the_generational_scheme() {
    the_quadratic_target_is_reached(GENERATIONAL);
}

// trace: GA-01 GA-02 VER-17 VER-08
#[test]
#[cfg_attr(miri, ignore)]
fn the_quadratic_problem_reaches_its_target_under_the_plus_scheme() {
    the_quadratic_target_is_reached(PLUS);
}

// trace: GA-01 GA-02 VER-17 VER-08
#[test]
#[cfg_attr(miri, ignore)]
fn the_quadratic_problem_reaches_its_target_under_the_comma_scheme() {
    the_quadratic_target_is_reached(COMMA);
}
