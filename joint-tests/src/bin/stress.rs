//! The stress runs: each takes one ceiling of a size (RFC 001, "Limits").
//!
//! `stress NAME` sets the limit of that name to its ceiling and every other
//! setting to the base of the RFC, and drives the search with `step` through
//! generations 0, 1 and 2. The names are `population`, `offspring`,
//! `tournament`, `genotype-length` and `objectives`. The value of a ceiling is
//! taken from its public constant.
//!
//! The base: a population of 100, generational with one elite, a tournament of
//! 2, real vectors of length 10 within -5 and 5, one-point crossover at a
//! chance of 0.9 with Gaussian mutation at a chance of 0.1 for each position
//! and a `sigma` of 0.5, on the quadratic problem. The run for the offspring
//! uses `Plus` with the ceiling as its number of offspring. The run for the
//! objectives gives the value of the quadratic problem for each objective.
//!
//! The program reads no clock: `gate.py stress` measures its time and its
//! peak of memory.

use std::error::Error;
use std::ffi::OsString;
use std::fmt;
use std::io::{self, Write};

use gefe_core::{
    Evaluate, Evaluation, Fitness, MAX_OBJECTIVES, Objective, Objectives, Probability, Search,
    Seed, Ties, step,
};
use gefe_engine::{
    Config, Cross, Engine, MAX_OFFSPRING, MAX_POPULATION, MAX_TOURNAMENT_SIZE, Scheme, Tournament,
};
use gefe_ga::{MAX_GENOTYPE_LENGTH, OnePointCrossover, RealSpace};

#[cfg(test)]
#[path = "stress/tests.rs"]
mod tests;

/// The last generation of every run: two after the first evaluation.
const LAST: u32 = 2;

/// The ceiling that a run takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ceiling {
    Population,
    Offspring,
    Tournament,
    GenotypeLength,
    Objectives,
}

impl Ceiling {
    const ALL: [Ceiling; 5] = [
        Ceiling::Population,
        Ceiling::Offspring,
        Ceiling::Tournament,
        Ceiling::GenotypeLength,
        Ceiling::Objectives,
    ];

    /// The name by which the gate asks for the run.
    fn name(self) -> &'static str {
        match self {
            Ceiling::Population => "population",
            Ceiling::Offspring => "offspring",
            Ceiling::Tournament => "tournament",
            Ceiling::GenotypeLength => "genotype-length",
            Ceiling::Objectives => "objectives",
        }
    }

    fn value(self) -> usize {
        match self {
            Ceiling::Population => MAX_POPULATION,
            Ceiling::Offspring => MAX_OFFSPRING,
            Ceiling::Tournament => MAX_TOURNAMENT_SIZE,
            Ceiling::GenotypeLength => MAX_GENOTYPE_LENGTH,
            Ceiling::Objectives => MAX_OBJECTIVES,
        }
    }
}

/// The settings of a run.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Settings {
    population: usize,
    /// The offspring of `Plus`. Without them the scheme is generational, with
    /// one elite.
    offspring: Option<usize>,
    tournament: usize,
    length: usize,
    objectives: usize,
    /// The lower and the upper bound of each value of a genotype.
    bounds: (f64, f64),
    /// The chance of a one-point crossover.
    crossover: f64,
    /// The chance of a Gaussian mutation at each position, and its `sigma`.
    mutation: f64,
    sigma: f64,
}

const BASE: Settings = Settings {
    population: 100,
    offspring: None,
    tournament: 2,
    length: 10,
    objectives: 1,
    bounds: (-5.0, 5.0),
    crossover: 0.9,
    mutation: 0.1,
    sigma: 0.5,
};

/// The base, with the one setting of `ceiling` at its ceiling.
fn settings(ceiling: Ceiling) -> Settings {
    let value = ceiling.value();
    match ceiling {
        Ceiling::Population => Settings {
            population: value,
            ..BASE
        },
        Ceiling::Offspring => Settings {
            offspring: Some(value),
            ..BASE
        },
        Ceiling::Tournament => Settings {
            tournament: value,
            ..BASE
        },
        Ceiling::GenotypeLength => Settings {
            length: value,
            ..BASE
        },
        Ceiling::Objectives => Settings {
            objectives: value,
            ..BASE
        },
    }
}

/// The ceiling that the arguments name: one argument, which is one of the
/// names.
fn named(arguments: &[OsString]) -> Result<Ceiling, String> {
    let names = Ceiling::ALL.map(Ceiling::name).join(", ");
    let [name] = arguments else {
        return Err(format!(
            "one argument is needed, the name of a ceiling: {names}"
        ));
    };
    Ceiling::ALL
        .into_iter()
        .find(|ceiling| name == ceiling.name())
        .ok_or_else(|| format!("no ceiling is named {name:?}. The names are {names}"))
}

/// The quadratic problem, with its value for each of the objectives.
#[derive(Debug)]
struct Quadratic {
    objectives: Objectives,
    number: usize,
}

impl Quadratic {
    fn new(number: usize) -> Result<Quadratic, Box<dyn Error>> {
        let objectives = (0..number)
            .map(|index| Objective::minimize(&format!("sum_{index}")))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Quadratic {
            objectives: Objectives::new(objectives)?,
            number,
        })
    }
}

impl Evaluate<Vec<f64>> for Quadratic {
    fn objectives(&self) -> Objectives {
        self.objectives.clone()
    }

    fn evaluate(&self, candidate: &Vec<f64>) -> Evaluation {
        let sum = candidate.iter().fold(0.0, |sum, value| sum + value * value);
        Fitness::new(&vec![sum; self.number])
    }
}

/// What a run did, and what its champion shows of the settings.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Done {
    /// The generations that were completed, generation 0 among them.
    generations: u32,
    /// The evaluations of the run.
    evaluations: u64,
    /// The length of the champion's genotype.
    length: usize,
    /// The number of values of the champion's fitness.
    objectives: usize,
    /// The first of those values.
    best: f64,
}

/// Builds the engine and drives it through generation [`LAST`].
fn run(settings: Settings) -> Result<Done, Box<dyn Error>> {
    let (lower, upper) = settings.bounds;
    let space = RealSpace::new(settings.length, lower, upper)?;
    let evaluator = Quadratic::new(settings.objectives)?;
    let mutate = space.gaussian(Probability::new(settings.mutation)?, settings.sigma)?;
    let scheme = match settings.offspring {
        Some(offspring) => Scheme::Plus { offspring },
        None => Scheme::Generational { elites: 1 },
    };
    let mut engine = Engine::new(
        Config::new(settings.population, scheme, Ties::Older),
        evaluator.objectives(),
        Seed(1),
        space.initializer(),
        Tournament::new(settings.tournament)?,
        Cross::new(
            OnePointCrossover,
            Probability::new(settings.crossover)?,
            mutate,
        ),
    )?;
    let mut generations = 0;
    let mut evaluations = 0;
    for _ in 0..=LAST {
        let report = step(&mut engine, &evaluator)?;
        generations = report.generation() + 1;
        evaluations = report.evaluations();
    }
    let champion = engine.champion().ok_or("the run has no champion")?;
    let values = champion
        .evaluation()
        .as_ref()
        .map_err(|fault| fault.as_str())?;
    Ok(Done {
        generations,
        evaluations,
        length: champion.genotype().len(),
        objectives: values.values().len(),
        best: values.values()[0],
    })
}

/// Why the program did not go through. `main` returns it, so the status is
/// not 0, and Rust prints it with `Debug`: here that is the message alone, and
/// not a string as it is written in code.
struct Refusal(Box<dyn Error>);

impl fmt::Debug for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

fn main() -> Result<(), Refusal> {
    stress().map_err(Refusal)
}

/// Runs the ceiling that the arguments name, and prints what it did.
fn stress() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let ceiling = named(&arguments)?;
    let done = run(settings(ceiling))?;
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "stress {}: the ceiling {}, {} generations completed, {} evaluations, genotype length {}, objectives {}",
        ceiling.name(),
        ceiling.value(),
        done.generations,
        done.evaluations,
        done.length,
        done.objectives
    )?;
    out.flush()?;
    Ok(())
}
