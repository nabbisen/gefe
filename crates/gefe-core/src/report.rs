//! The counts of a batch, and the report of a generation.

use alloc::vec::Vec;
use core::fmt;

use crate::{
    Direction, Evaluation, FaultCounts, Fitness, Id, Individual, MAX_OBJECTIVES, Objectives,
    ProtocolError, Ranking, better,
};

#[cfg(test)]
mod tests;

// The names of the checks of the two functions that build a report, as the
// error `BrokenInvariant` carries them. Each says what has to hold.
const SAME_OBJECTIVES: &str = "the objectives are those of the report before";
const POPULATION_WIDTH: &str = "each fitness of the population has one value for each objective";
const POPULATION_ORDER: &str = "the population is in the order of the objectives";
const CHAMPION_VALID: &str = "the champion has a fitness";
const CHAMPION_WIDTH: &str = "the fitness of the champion has one value for each objective";
const CHAMPION_KEPT: &str = "a search that had a champion has one";
const CHAMPION_SEEN: &str = "a search whose population has a valid individual has a champion";
const CHAMPION_NOT_WORSE: &str = "the champion is not worse than the champion before";
const CHAMPION_LEADS: &str =
    "the champion is not worse than the first individual of the population";

/// A length as a 64-bit number. A length has at most 64 bits on every
/// platform that Rust supports, so nothing is lost.
fn wide(length: usize) -> u64 {
    length as u64
}

/// The value of the first objective, of a fitness that has one value for
/// each of `width` objectives. Nothing for a fitness of another width.
fn first_value(width: usize, fitness: &Fitness) -> Option<f64> {
    let values = fitness.values();
    if values.len() == width {
        values.first().copied()
    } else {
        None
    }
}

/// The counts of one batch of evaluations: how many candidates were
/// evaluated, how many of them are valid, and how many had each kind of
/// fault.
///
/// The counts are made in one place, [`check`](BatchCounts::check), which
/// first checks the size of the batch and the width of every fitness. A
/// [report](GenerationReport) needs these counts, so a search that builds a
/// report cannot leave that check out. And the counts add up by how they are
/// made: [`valid`](BatchCounts::valid) plus the faults is
/// [`evaluated`](BatchCounts::evaluated).
///
/// # Examples
///
/// ```
/// use gefe_core::{BatchCounts, Fault, Fitness, Objective, Objectives, ProtocolError};
///
/// let objectives = Objectives::single(Objective::minimize("error")?);
/// let evaluations = [Fitness::new(&[1.0]), Err(Fault::Budget), Fitness::new(&[2.0])];
///
/// let counts = BatchCounts::check(&objectives, 3, &evaluations)?;
/// assert_eq!(counts.evaluated(), 3);
/// assert_eq!(counts.valid(), 2);
/// assert_eq!(counts.faults().total(), 1);
///
/// // A batch of another size than was asked for is refused.
/// let refused = BatchCounts::check(&objectives, 4, &evaluations);
/// assert_eq!(refused, Err(ProtocolError::batch_size(4, 3)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchCounts {
    evaluated: u64,
    valid: u64,
    faults: FaultCounts,
}

impl BatchCounts {
    /// Checks the evaluations of a batch, and counts them.
    ///
    /// `expected` is the size of the batch that was asked for, and
    /// `evaluations` are what came back for it, in its order.
    ///
    /// # Errors
    ///
    /// - [`ProtocolError::BatchSize`] if the number of evaluations is not
    ///   `expected`. The size is checked first.
    /// - [`ProtocolError::FitnessWidth`] if a fitness has another number of
    ///   values than there are objectives, with the index of the first such
    ///   evaluation. A fitness of no values is refused so, whatever the
    ///   objectives are: a set of objectives has at least one.
    pub fn check(
        objectives: &Objectives,
        expected: usize,
        evaluations: &[Evaluation],
    ) -> Result<BatchCounts, ProtocolError> {
        if evaluations.len() != expected {
            return Err(ProtocolError::batch_size(
                wide(expected),
                wide(evaluations.len()),
            ));
        }
        let width = objectives.len().get();
        let mut valid = 0_u64;
        let mut faults = FaultCounts::none();
        for (index, evaluation) in evaluations.iter().enumerate() {
            match evaluation {
                Ok(fitness) => {
                    let got = fitness.values().len();
                    if got != width {
                        return Err(ProtocolError::fitness_width(
                            wide(index),
                            wide(width),
                            wide(got),
                        ));
                    }
                    // At most one for each element of a slice.
                    valid += 1;
                }
                Err(fault) => faults.count(*fault),
            }
        }
        Ok(BatchCounts {
            evaluated: wide(evaluations.len()),
            valid,
            faults,
        })
    }

    /// The number of candidates that were evaluated.
    #[must_use]
    pub fn evaluated(&self) -> u64 {
        self.evaluated
    }

    /// The number of them that are valid: that have a fitness.
    #[must_use]
    pub fn valid(&self) -> u64 {
        self.valid
    }

    /// The number of them that are invalid, by the kind of their fault.
    #[must_use]
    pub fn faults(&self) -> &FaultCounts {
        &self.faults
    }
}

/// The number of the objectives of a report, and their directions: all that
/// the order needs of them.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Directions {
    count: usize,
    // The first `count` are the directions of the objectives. The others
    // are never read, and are the same in every report.
    of: [Direction; MAX_OBJECTIVES],
}

impl Directions {
    fn of(objectives: &Objectives) -> Directions {
        let mut of = [Direction::Minimize; MAX_OBJECTIVES];
        // A set of objectives has at most `MAX_OBJECTIVES`: each has a place.
        for (place, objective) in of.iter_mut().zip(objectives.iter()) {
            *place = objective.direction();
        }
        Directions {
            count: objectives.len().get(),
            of,
        }
    }

    /// Whether `objectives` have this number and these directions.
    fn are_those_of(&self, objectives: &Objectives) -> bool {
        let directions = self.of.iter().zip(objectives.iter());
        self.count == objectives.len().get()
            && directions.fold(true, |same, (direction, objective)| {
                same && *direction == objective.direction()
            })
    }
}

impl fmt::Debug for Directions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.of.iter().take(self.count))
            .finish()
    }
}

/// What a population looks like after a generation: how many of its
/// individuals are valid, how many fitness values among them differ, and
/// the best, the median, the worst and the mean of the first objective.
///
/// The four numbers are taken over the valid individuals. Each is absent
/// when the population has none.
///
/// A [report](GenerationReport) holds a summary. Nothing else makes one.
#[derive(Debug, Clone, PartialEq)]
pub struct PopulationSummary {
    valid: u64,
    distinct: u64,
    best: Option<f64>,
    median: Option<f64>,
    worst: Option<f64>,
    mean: Option<f64>,
}

impl PopulationSummary {
    /// The summary of a population, with the checks of it, and the fitness
    /// of its best valid individual.
    fn of<'p, G>(
        objectives: &Objectives,
        population: &'p Ranking<G>,
    ) -> Result<(PopulationSummary, Option<&'p Fitness>), ProtocolError> {
        let width = objectives.len().get();
        // The values of the first objective of the valid individuals, in
        // rank order.
        let mut values: Vec<f64> = Vec::with_capacity(population.len());
        let mut distinct = 0_u64;
        let mut leader: Option<&Fitness> = None;
        let mut before: Option<&Fitness> = None;
        for individual in population.as_slice() {
            let Ok(fitness) = individual.evaluation() else {
                continue;
            };
            let Some(value) = first_value(width, fitness) else {
                return Err(ProtocolError::broken_invariant(POPULATION_WIDTH));
            };
            match before {
                None => {
                    leader = Some(fitness);
                    distinct += 1;
                }
                Some(earlier) => {
                    if better(objectives, fitness, earlier) {
                        return Err(ProtocolError::broken_invariant(POPULATION_ORDER));
                    }
                    // In the order of the objectives, equal fitness values
                    // stand side by side. At most one is counted for each
                    // individual.
                    if fitness != earlier {
                        distinct += 1;
                    }
                }
            }
            values.push(value);
            before = Some(fitness);
        }

        // The sum in rank order, so that it is the same wherever it is
        // computed. The count is exact as a float: it grows by one, and a
        // population has far fewer than 2^53 individuals.
        let mut sum = 0.0_f64;
        let mut count = 0.0_f64;
        for value in &values {
            sum += value;
            count += 1.0;
        }
        let mean = if values.is_empty() || !sum.is_finite() {
            None
        } else {
            // A finite sum divided by a count of at least one is finite.
            // Adding zero turns a negative zero into a positive one and
            // changes no other number.
            Some(sum / count + 0.0)
        };

        let summary = PopulationSummary {
            valid: wide(values.len()),
            distinct,
            best: values.first().copied(),
            median: median(&values),
            worst: values.last().copied(),
            mean,
        };
        Ok((summary, leader))
    }

    /// The number of valid individuals in the population.
    #[must_use]
    pub fn valid(&self) -> u64 {
        self.valid
    }

    /// The number of different fitness values among the valid individuals.
    /// Two fitness values differ if they differ in any objective.
    ///
    /// A population in which this number falls towards one has lost its
    /// variety.
    #[must_use]
    pub fn distinct(&self) -> u64 {
        self.distinct
    }

    /// The best value of the first objective: the smallest where it is
    /// minimized, the largest where it is maximized.
    #[must_use]
    pub fn best(&self) -> Option<f64> {
        self.best
    }

    /// The median of the first objective. For an even number of valid
    /// individuals it is the numerically smaller of the two middle values,
    /// whatever the direction of the objective: a median is always a value
    /// that occurs.
    #[must_use]
    pub fn median(&self) -> Option<f64> {
        self.median
    }

    /// The worst value of the first objective.
    #[must_use]
    pub fn worst(&self) -> Option<f64> {
        self.worst
    }

    /// The mean of the first objective: the sum of the values, added in
    /// rank order, divided by their number.
    ///
    /// Absent also where that sum is not a finite number, which very large
    /// values can bring about: then [`best`](PopulationSummary::best) is
    /// present and the mean is not.
    #[must_use]
    pub fn mean(&self) -> Option<f64> {
        self.mean
    }
}

/// The median of values that are in ascending or in descending order: the
/// middle one, or the smaller of the two middle ones. Nothing for no values.
fn median(values: &[f64]) -> Option<f64> {
    let (lower, upper) = values.split_at(values.len() / 2);
    // The middle value of an odd count, and the upper middle of an even one.
    let middle = *upper.first()?;
    if values.len().is_multiple_of(2) {
        // An even count that is not zero: the lower half has a last value.
        // Both are finite numbers, so `<` orders them.
        match lower.last() {
            Some(other) if *other < middle => Some(*other),
            _ => Some(middle),
        }
    } else {
        Some(middle)
    }
}

/// The champion of a search, as a report holds it: the best valid
/// individual that the search has seen so far.
///
/// A [report](GenerationReport) holds it. Nothing else makes one.
#[derive(Debug, Clone, PartialEq)]
pub struct ChampionSummary {
    id: Id,
    fitness: Fitness,
    value: f64,
}

impl ChampionSummary {
    /// The champion as a report holds it, with the checks that need no
    /// report before. `leader` is the fitness of the best valid individual
    /// of the population, which has passed its checks.
    fn of<G>(
        objectives: &Objectives,
        leader: Option<&Fitness>,
        champion: Option<&Individual<G>>,
    ) -> Result<Option<ChampionSummary>, ProtocolError> {
        let Some(champion) = champion else {
            return match leader {
                Some(_) => Err(ProtocolError::broken_invariant(CHAMPION_SEEN)),
                None => Ok(None),
            };
        };
        let Ok(fitness) = champion.evaluation() else {
            return Err(ProtocolError::broken_invariant(CHAMPION_VALID));
        };
        let Some(value) = first_value(objectives.len().get(), fitness) else {
            return Err(ProtocolError::broken_invariant(CHAMPION_WIDTH));
        };
        if let Some(leader) = leader
            && better(objectives, leader, fitness)
        {
            return Err(ProtocolError::broken_invariant(CHAMPION_LEADS));
        }
        Ok(Some(ChampionSummary {
            id: champion.id(),
            fitness: fitness.clone(),
            value,
        }))
    }

    /// The identifier of the champion.
    #[must_use]
    pub fn id(&self) -> Id {
        self.id
    }

    /// Its whole fitness: one value for each objective.
    #[must_use]
    pub fn fitness(&self) -> &Fitness {
        &self.fitness
    }

    /// Its value of the first objective.
    #[must_use]
    pub fn value(&self) -> f64 {
        self.value
    }
}

/// What one generation of a search did, and where the search stands after
/// it.
///
/// [`tell`](crate::Search::tell) returns a report for each generation that it
/// completes. A report is read through its methods, and nothing changes one:
///
/// | Method | Of | Meaning |
/// |---|---|---|
/// | [`generation`](GenerationReport::generation) | The run | The number of the generation that was completed. The first is 0 |
/// | [`evaluations`](GenerationReport::evaluations) | The run | Evaluations since the start, this generation included |
/// | [`batch`](GenerationReport::batch) | The batch | How many candidates were evaluated in this generation, how many of them are valid, and the others by the kind of their fault |
/// | [`population`](GenerationReport::population) | The population | Its valid individuals, its distinct fitness values, and the best, median, worst and mean of the first objective |
/// | [`champion`](GenerationReport::champion) | The champion | The best valid individual seen so far. Absent until there is one |
/// | [`improved`](GenerationReport::improved) | The champion | Whether its fitness is better than before this generation |
/// | [`stagnant`](GenerationReport::stagnant) | The champion | Generations completed since its fitness last improved |
/// | [`next_batch`](GenerationReport::next_batch) | The search | The size of the batch that the search asks next |
///
/// # A report agrees with itself, and with the report before it
///
/// A report is built by two functions, and by nothing else:
/// [`first`](GenerationReport::first) for generation 0, and
/// [`next`](GenerationReport::next) for the generation after a given report.
/// A search of your own uses them as the engine of gefe does.
///
/// They compute what follows from what they are given: the number of the
/// generation, the evaluations so far, whether the champion improved, for
/// how long it has not, and the summary of the population. No search passes
/// these in, so no search can get them wrong. The counts of the batch come
/// from [`BatchCounts::check`], which is the only thing that makes them.
///
/// And they refuse what cannot be true, with the error
/// [`BrokenInvariant`](ProtocolError::BrokenInvariant), which names the
/// check. It means that the search has a defect:
///
/// | The check, as the error names it | Refused |
/// |---|---|
/// | `the objectives are those of the report before` | In `next`: objectives of another number, or with another direction, than the report before was built with |
/// | `each fitness of the population has one value for each objective` | A fitness in the population with fewer or more values |
/// | `the population is in the order of the objectives` | A ranking that was sorted under other objectives |
/// | `the champion has a fitness` | A champion that is an invalid individual |
/// | `the fitness of the champion has one value for each objective` | A champion whose fitness has fewer or more values |
/// | `a search that had a champion has one` | In `next`: no champion, where the report before had one |
/// | `a search whose population has a valid individual has a champion` | No champion, where the population has a valid individual |
/// | `the champion is not worse than the champion before` | In `next`: a champion whose fitness is worse than that of the champion before |
/// | `the champion is not worse than the first individual of the population` | A champion whose fitness is worse than that of the best individual of the population |
///
/// Where several of them fail, the error names one of them.
///
/// # Examples
///
/// The first two reports of a search that keeps its two best individuals:
///
/// ```
/// use gefe_core::{
///     BatchCounts, Fitness, GenerationReport, Id, Individual, Objective, Objectives, Ranking,
///     Ties,
/// };
///
/// let objectives = Objectives::single(Objective::minimize("error")?);
/// let individual = |id, born, value| {
///     Individual::new(Id::new(id), born, &[], (), Fitness::new(&[value]))
/// };
///
/// // Generation 0: two candidates were asked for and evaluated.
/// let evaluations = [Fitness::new(&[3.0]), Fitness::new(&[5.0])];
/// let batch = BatchCounts::check(&objectives, 2, &evaluations)?;
/// let population = Ranking::sort(
///     &objectives,
///     Ties::Older,
///     vec![individual(0, 0, 3.0), individual(1, 0, 5.0)],
/// );
/// let champion = population.first().cloned();
/// let first = GenerationReport::first(&objectives, batch, &population, champion.as_ref(), 2)?;
///
/// assert_eq!(first.generation(), 0);
/// assert_eq!(first.evaluations(), 2);
/// assert_eq!(first.population().best(), Some(3.0));
/// assert_eq!(first.population().median(), Some(3.0));
/// assert_eq!(first.population().mean(), Some(4.0));
/// assert!(first.improved());
/// assert_eq!(first.stagnant(), 0);
///
/// // Generation 1: two more, neither better than the champion.
/// let evaluations = [Fitness::new(&[4.0]), Fitness::new(&[f64::NAN])];
/// let batch = BatchCounts::check(&objectives, 2, &evaluations)?;
/// let population = Ranking::sort(
///     &objectives,
///     Ties::Older,
///     vec![individual(0, 0, 3.0), individual(2, 1, 4.0)],
/// );
/// let second = first.next(&objectives, batch, &population, champion.as_ref(), 2)?;
///
/// assert_eq!(second.generation(), 1);
/// assert_eq!(second.evaluations(), 4);
/// assert_eq!(second.batch().valid(), 1);
/// assert_eq!(second.batch().faults().total(), 1);
/// assert_eq!(second.champion().map(|champion| champion.value()), Some(3.0));
/// assert!(!second.improved());
/// assert_eq!(second.stagnant(), 1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// A report is read through its methods:
///
/// ```
/// # use gefe_core::{BatchCounts, GenerationReport, Objective, Objectives, Ranking};
/// # let objectives = Objectives::single(Objective::minimize("error")?);
/// # let batch = BatchCounts::check(&objectives, 0, &[])?;
/// # let population = Ranking::<()>::empty(&objectives);
/// # let report = GenerationReport::first(&objectives, batch, &population, None, 1)?;
/// let evaluations = report.evaluations();
/// # assert_eq!(evaluations, 0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// It has no field that other code can read or write, so this does not
/// compile:
///
/// ```compile_fail
/// # use gefe_core::{BatchCounts, GenerationReport, Objective, Objectives, Ranking};
/// # let objectives = Objectives::single(Objective::minimize("error")?);
/// # let batch = BatchCounts::check(&objectives, 0, &[])?;
/// # let population = Ranking::<()>::empty(&objectives);
/// # let report = GenerationReport::first(&objectives, batch, &population, None, 1)?;
/// let evaluations = report.evaluations;
/// # assert_eq!(evaluations, 0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct GenerationReport {
    generation: u32,
    evaluations: u64,
    batch: BatchCounts,
    population: PopulationSummary,
    champion: Option<ChampionSummary>,
    improved: bool,
    stagnant: u32,
    next_batch: u64,
    directions: Directions,
}

impl GenerationReport {
    /// The report of generation 0, the initial population.
    ///
    /// - `objectives` are those of the search.
    /// - `batch` are the counts of the batch that was evaluated.
    /// - `population` is the population after the generation, as a ranking
    ///   that was sorted under `objectives`.
    /// - `champion` is the best valid individual that the search has seen,
    ///   and nothing while it has seen none.
    /// - `next_batch` is the size of the batch that the search asks next.
    ///
    /// A champion counts as an improvement, and
    /// [`stagnant`](GenerationReport::stagnant) is then 0. Without a
    /// champion it is 1.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::BrokenInvariant`], with the name of the check, for
    /// what cannot be true: the table of [`GenerationReport`] has the checks.
    pub fn first<G>(
        objectives: &Objectives,
        batch: BatchCounts,
        population: &Ranking<G>,
        champion: Option<&Individual<G>>,
        next_batch: usize,
    ) -> Result<GenerationReport, ProtocolError> {
        let (summary, leader) = PopulationSummary::of(objectives, population)?;
        let champion = ChampionSummary::of(objectives, leader, champion)?;
        let improved = champion.is_some();
        Ok(GenerationReport {
            generation: 0,
            evaluations: batch.evaluated,
            batch,
            population: summary,
            champion,
            improved,
            stagnant: if improved { 0 } else { 1 },
            next_batch: wide(next_batch),
            directions: Directions::of(objectives),
        })
    }

    /// The report of the generation after this one.
    ///
    /// The arguments are those of [`first`](GenerationReport::first), after
    /// the generation that this report is of. `objectives` are the same as
    /// before: a search has one set of them.
    ///
    /// From this report it takes the number of the generation, which grows
    /// by one; the evaluations, to which the batch is added; and the fitness
    /// of the champion, against which the new one is compared. The champion
    /// improved if there is one now and there was none, or if its fitness is
    /// better than before.
    ///
    /// In the report of the generation with the largest number,
    /// [`next_batch`](GenerationReport::next_batch) is 0, whatever
    /// `next_batch` is: there is no further generation to ask for.
    ///
    /// # Errors
    ///
    /// - [`ProtocolError::NoFurtherGeneration`] if this is the report of the
    ///   generation with the largest number,
    ///   [`is_last`](GenerationReport::is_last). This is checked first.
    /// - [`ProtocolError::BrokenInvariant`], with the name of the check, for
    ///   what cannot be true: the table of [`GenerationReport`] has the
    ///   checks.
    pub fn next<G>(
        &self,
        objectives: &Objectives,
        batch: BatchCounts,
        population: &Ranking<G>,
        champion: Option<&Individual<G>>,
        next_batch: usize,
    ) -> Result<GenerationReport, ProtocolError> {
        let Some(generation) = self.generation.checked_add(1) else {
            return Err(ProtocolError::no_further_generation());
        };
        if !self.directions.are_those_of(objectives) {
            return Err(ProtocolError::broken_invariant(SAME_OBJECTIVES));
        }
        let (summary, leader) = PopulationSummary::of(objectives, population)?;
        let champion = ChampionSummary::of(objectives, leader, champion)?;
        let improved = match (&self.champion, &champion) {
            (None, None) => false,
            (None, Some(_)) => true,
            (Some(_), None) => return Err(ProtocolError::broken_invariant(CHAMPION_KEPT)),
            (Some(before), Some(now)) => {
                if better(objectives, &before.fitness, &now.fitness) {
                    return Err(ProtocolError::broken_invariant(CHAMPION_NOT_WORSE));
                }
                better(objectives, &now.fitness, &before.fitness)
            }
        };
        Ok(GenerationReport {
            generation,
            // The sum stays at the largest number where it would pass it.
            evaluations: self.evaluations.saturating_add(batch.evaluated),
            batch,
            population: summary,
            champion,
            improved,
            // The count stays at the largest number where it would pass it.
            stagnant: if improved {
                0
            } else {
                self.stagnant.saturating_add(1)
            },
            next_batch: if generation == u32::MAX {
                0
            } else {
                wide(next_batch)
            },
            directions: self.directions,
        })
    }

    /// Whether this is the report of the generation with the largest number,
    /// 4,294,967,295. A search has no generation after it:
    /// [`next`](GenerationReport::next) is refused.
    #[must_use]
    pub fn is_last(&self) -> bool {
        self.generation == u32::MAX
    }

    /// The number of the generation that was completed. Generation 0 is the
    /// initial population.
    #[must_use]
    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// The number of evaluations since the start of the search, those of
    /// this generation included.
    ///
    /// It stays at the largest 64-bit number where the sum would pass it.
    #[must_use]
    pub fn evaluations(&self) -> u64 {
        self.evaluations
    }

    /// The counts of the batch of this generation.
    #[must_use]
    pub fn batch(&self) -> &BatchCounts {
        &self.batch
    }

    /// The summary of the population after this generation.
    #[must_use]
    pub fn population(&self) -> &PopulationSummary {
        &self.population
    }

    /// The best valid individual that the search has seen so far. Absent
    /// until it has seen one.
    #[must_use]
    pub fn champion(&self) -> Option<&ChampionSummary> {
        self.champion.as_ref()
    }

    /// Whether the fitness of the champion is better than it was before
    /// this generation. A first champion counts as an improvement.
    #[must_use]
    pub fn improved(&self) -> bool {
        self.improved
    }

    /// How many generations have been completed since the fitness of the
    /// champion last improved: 0 in a generation that improved it.
    ///
    /// While there is no champion, it is one more than
    /// [`generation`](GenerationReport::generation): the number of
    /// generations that were completed without one. It stays at the largest
    /// 32-bit number where it would pass it.
    #[must_use]
    pub fn stagnant(&self) -> u32 {
        self.stagnant
    }

    /// The size of the batch that the search asks next, and 0 when it has no
    /// further generation.
    #[must_use]
    pub fn next_batch(&self) -> u64 {
        self.next_batch
    }
}
