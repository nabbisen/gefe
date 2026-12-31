//! A first reading of criterion 14 of M2: what the pass that builds a report
//! costs (RFC 002, unit 002/01).
//!
//! The pass is the two functions of `gefe-core` that build a report:
//! `GenerationReport::first` for generation 0, and `GenerationReport::next`
//! for a later one. Each is called by itself on a population of 100, of 1,000
//! and of 10,000. The population, its ranking, the champion and the counts of
//! the batch are built once, before the timed runs: the counts are not part
//! of the pass.
//!
//! **One operation is one report.** The counts of the batch are cloned for
//! each call, which the figure holds. The batch of generation 0 is the whole
//! population, and that of a later generation has one candidate less, as
//! under the settings of the benchmark `engine`, which has one elite.
//!
//! The share of criterion 14 is the time of one report divided by the
//! engine's own time for a generation at that size: the time for each
//! individual of the benchmark `engine`, times the size, from the same call
//! of the gate.

use std::error::Error;
use std::hint::black_box;
use std::io;
use std::num::NonZeroU64;

use benches::harness::{Measurement, Whose, measure, report};
use gefe_core::{
    BatchCounts, Evaluation, Fitness, GenerationReport, Id, Individual, Objective, Objectives,
    Purpose, Ranking, RootKey, Seed, Ties,
};

#[cfg(test)]
#[path = "report/tests.rs"]
mod tests;

/// The values of a genotype, as in the benchmark `engine`.
const VALUES: usize = 10;

/// What one size of population gives the two functions.
struct Inputs {
    population: Ranking<Vec<f64>>,
    champion: Individual<Vec<f64>>,
    first_batch: BatchCounts,
    next_batch: BatchCounts,
    /// The size of every later batch.
    later: usize,
}

impl Inputs {
    /// The inputs for a population of `size` individuals, at least 2, with
    /// fitness values that differ.
    fn of(size: usize) -> Result<Inputs, Box<dyn Error>> {
        let objectives = Objectives::single(Objective::minimize("value")?);
        let mut rng = RootKey::from_seed(Seed(1))
            .for_purpose(Purpose::Caller)
            .derive(0)
            .stream();
        let mut individuals = Vec::with_capacity(size);
        let mut evaluations: Vec<Evaluation> = Vec::with_capacity(size);
        for number in 0..size {
            let number = u64::try_from(number)?;
            let genotype: Vec<f64> = (0..VALUES).map(|_| rng.unit()).collect();
            let evaluation = Fitness::new(&genotype[..1]);
            evaluations.push(evaluation.clone());
            individuals.push(Individual::new(
                Id::new(number),
                0,
                &[Id::new(number), Id::new(number)],
                genotype,
                evaluation,
            ));
        }
        let later = size - 1;
        let batch = vec![(); size];
        let first_batch = BatchCounts::check(&objectives, &batch, &evaluations)?;
        let next_batch = BatchCounts::check(&objectives, &batch[..later], &evaluations[..later])?;
        let population = Ranking::sort(&objectives, Ties::Older, individuals);
        let champion = population
            .as_slice()
            .first()
            .cloned()
            .ok_or("the population is empty")?;
        Ok(Inputs {
            population,
            champion,
            first_batch,
            next_batch,
            later,
        })
    }

    /// The report of generation 0.
    fn first(&self) -> Result<GenerationReport, Box<dyn Error>> {
        Ok(GenerationReport::first(
            self.first_batch.clone(),
            &self.population,
            Some(&self.champion),
            self.later,
        )?)
    }

    /// The report of the generation after `before`.
    fn next(&self, before: &GenerationReport) -> Result<GenerationReport, Box<dyn Error>> {
        Ok(before.next(
            self.next_batch.clone(),
            &self.population,
            Some(&self.champion),
            self.later,
        )?)
    }
}

/// Makes `times` reports with `build`, and returns their number.
fn reports(
    times: u64,
    build: impl Fn() -> Result<GenerationReport, Box<dyn Error>>,
) -> Result<NonZeroU64, Box<dyn Error>> {
    for _ in 0..times {
        black_box(build()?);
    }
    NonZeroU64::new(times).ok_or_else(|| "no report was made".into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let sizes = [
        ("first_100", "next_100", 100, 10_000),
        ("first_1000", "next_1000", 1_000, 1_000),
        ("first_10000", "next_10000", 10_000, 100),
    ];
    let mut measurements: Vec<Measurement> = Vec::new();
    for (first, next, size, times) in sizes {
        let inputs = Inputs::of(size)?;
        measurements.push(measure(first, Whose::Gefe, || {
            reports(times, || black_box(&inputs).first())
        })?);
        let before = inputs.first()?;
        measurements.push(measure(next, Whose::Gefe, || {
            reports(times, || black_box(&inputs).next(black_box(&before)))
        })?);
    }
    report(&mut io::stdout().lock(), "report", &measurements)?;
    Ok(())
}
