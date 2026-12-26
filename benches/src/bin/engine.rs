//! The engine's own time for each individual and generation, with an
//! evaluator that costs nothing, at three sizes of population.
//!
//! The settings are the base of the stress runs (RFC 001, "Limits"), with the
//! population at one of the three sizes. One timed run builds the engine and
//! drives it with `step` through generations 0 to 10, so the building of the
//! engine and of the first population is in its time. The time is divided by
//! the number of evaluations that the last report counts.

use std::error::Error;
use std::hint::black_box;
use std::io;
use std::num::NonZeroU64;

use benches::harness::{Measurement, Whose, measure, report};
use gefe_core::{Evaluate, Probability, Seed, Ties, minimize, step};
use gefe_engine::{Config, Cross, Engine, Scheme, Tournament};
use gefe_ga::{OnePointCrossover, RealSpace};

#[cfg(test)]
#[path = "engine/tests.rs"]
mod tests;

/// The last generation of a run.
const LAST: u32 = 10;

fn main() -> Result<(), Box<dyn Error>> {
    let sizes = [
        ("population_100", 100),
        ("population_1000", 1_000),
        ("population_10000", 10_000),
    ];
    let mut measurements: Vec<Measurement> = Vec::new();
    for (name, population) in sizes {
        measurements.push(measure(name, Whose::Gefe, || run(black_box(population)))?);
    }
    report(&mut io::stdout().lock(), "engine", &measurements)?;
    Ok(())
}

/// The evaluator of the workload: the first value of a genotype, to be
/// minimized. It is one read and no arithmetic, so the fitness values differ
/// and the ranking sorts as it does in a search.
fn evaluator() -> impl Evaluate<Vec<f64>> {
    minimize(|values: &Vec<f64>| values[0])
}

/// Builds the engine and drives it, and returns the evaluations that it made.
fn run(population: usize) -> Result<NonZeroU64, Box<dyn Error>> {
    let space = RealSpace::new(10, -5.0, 5.0)?;
    let evaluator = evaluator();
    let mutate = space.gaussian(Probability::new(0.1)?, 0.5)?;
    let mut engine = Engine::new(
        Config::new(population, Scheme::Generational { elites: 1 }, Ties::Older),
        evaluator.objectives(),
        Seed(1),
        space.initializer(),
        Tournament::new(2)?,
        Cross::new(OnePointCrossover, Probability::new(0.9)?, mutate),
    )?;
    let mut evaluations = 0;
    for _ in 0..=LAST {
        evaluations = step(&mut engine, &evaluator)?.evaluations();
    }
    NonZeroU64::new(evaluations).ok_or_else(|| "no evaluation was made".into())
}
