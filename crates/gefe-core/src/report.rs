//! The counts of a batch, and the report of a generation.

use alloc::vec::Vec;

use crate::fitness::better_under;
use crate::objective::Directions;
use crate::{
    Direction, Evaluation, FaultCounts, Fitness, Id, Individual, Objectives, ProtocolError, Ranking,
};

#[cfg(test)]
mod tests;

// The checks of the two functions that build a report, as the error
// `BrokenInvariant` carries them. Each is a sentence that says what has to
// hold.
const SAME_OBJECTIVES: &str = "the population is ranked under the objectives of the report before";
const BATCH_OBJECTIVES: &str =
    "the batch was checked under the objectives that the population is ranked under";
const BATCH_ANNOUNCED: &str = "the batch has the size that the report before gave as the next";
const POPULATION_WIDTH: &str = "each fitness of the population has one value for each objective";
const POPULATION_EVALUATED: &str = "the population has no more individuals than were evaluated";
const CHAMPION_VALID: &str = "the champion has a fitness";
const CHAMPION_WIDTH: &str = "the fitness of the champion has one value for each objective";
const CHAMPION_SEEN: &str = "a search whose population has a valid individual has a champion";
const CHAMPION_EXISTS: &str =
    "a search has a champion where one of its candidates so far was valid, and none before";
const CHAMPION_IS_BEST: &str = "the champion has the fitness of the best valid candidate so far";
const CHAMPION_LEADS: &str =
    "the champion is not worse than the first individual of the population";

/// A length as a 64-bit number. A length has at most 64 bits on every
/// platform that Rust supports, so nothing is lost.
pub(crate) fn wide(length: usize) -> u64 {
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
/// fault. With them, the best fitness among the valid ones.
///
/// The counts are made in one place, [`check`](BatchCounts::check), which
/// first checks the batch against its evaluations, and the width of every
/// fitness. A [report](GenerationReport) needs these counts, and nothing
/// else makes them, so a search that builds a report has to call the check.
/// The counts add up by how they are made: [`valid`](BatchCounts::valid)
/// plus the faults is [`evaluated`](BatchCounts::evaluated).
///
/// # What the check cannot hold
///
/// The check takes the batch itself, and not its size as a number, so a
/// number that is not the size of the batch cannot be passed by mistake.
/// Two mistakes still compile. The batch is a slice of any type, so the
/// evaluations can be passed in its place, and then no size is compared.
/// And counts can be cloned, so the counts of an earlier batch can be
/// handed to a later report. A report holds what it can of both: after
/// generation 0, the size of the batch to what the report before announced,
/// and in every generation the champion to the
/// [best fitness](BatchCounts::best) of the counts.
///
/// # Two counts that are equal
///
/// Counts are equal where their numbers, their best fitness and the
/// directions that they were checked under are equal. No method shows the
/// directions. The counts of one batch under objectives of another number
/// or direction are other counts, and a report refuses them.
///
/// # Examples
///
/// ```
/// use gefe_core::{BatchCounts, Fault, Fitness, Objective, Objectives, ProtocolError};
///
/// let objectives = Objectives::single(Objective::minimize("error")?);
/// // The batch that was asked for, and what came back for it.
/// let batch = ["a", "b", "c"];
/// let evaluations = [Fitness::new(&[1.0]), Err(Fault::Budget), Fitness::new(&[2.0])];
///
/// let counts = BatchCounts::check(&objectives, &batch, &evaluations)?;
/// assert_eq!(counts.evaluated(), 3);
/// assert_eq!(counts.valid(), 2);
/// assert_eq!(counts.faults().total(), 1);
/// // The best of the batch, under the objectives: the smaller error.
/// assert_eq!(counts.best(), Fitness::new(&[1.0]).ok().as_ref());
///
/// // Evaluations of another number than the batch has candidates are
/// // refused.
/// let refused = BatchCounts::check(&objectives, &batch[..2], &evaluations);
/// assert_eq!(refused, Err(ProtocolError::batch_size(2, 3)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct BatchCounts {
    evaluated: u64,
    valid: u64,
    faults: FaultCounts,
    // The best fitness among the valid candidates, under `directions`.
    best: Option<Fitness>,
    // The directions of the objectives that the batch was checked under.
    directions: Directions,
}

impl BatchCounts {
    /// Checks the evaluations of a batch, and counts them.
    ///
    /// `batch` is the pending batch, the candidates that were asked for, and
    /// `evaluations` are what came back for it, in its order. The candidates
    /// themselves are not read.
    ///
    /// The counts are of at least one candidate.
    ///
    /// # Errors
    ///
    /// In this order:
    ///
    /// - [`ProtocolError::NothingAsked`] if the batch has no candidate:
    ///   nothing was asked for.
    /// - [`ProtocolError::BatchSize`] if the number of evaluations is not
    ///   the size of the batch.
    /// - [`ProtocolError::FitnessWidth`] if a fitness has another number of
    ///   values than there are objectives, with the index of the first such
    ///   evaluation. A fitness of no values is refused so, whatever the
    ///   objectives are: a set of objectives has at least one.
    pub fn check<G>(
        objectives: &Objectives,
        batch: &[G],
        evaluations: &[Evaluation],
    ) -> Result<BatchCounts, ProtocolError> {
        if batch.is_empty() {
            return Err(ProtocolError::nothing_asked());
        }
        if evaluations.len() != batch.len() {
            return Err(ProtocolError::batch_size(
                wide(batch.len()),
                wide(evaluations.len()),
            ));
        }
        let directions = Directions::of(objectives);
        let width = directions.count();
        let mut valid = 0_u64;
        let mut faults = FaultCounts::none();
        let mut best: Option<&Fitness> = None;
        for (index, evaluation) in evaluations.iter().enumerate() {
            match evaluation {
                Ok(fitness) => {
                    let got = fitness.values().len();
                    if got != width.get() {
                        return Err(ProtocolError::fitness_width(
                            wide(index),
                            wide(width.get()),
                            wide(got),
                        ));
                    }
                    // At most one for each element of a slice.
                    valid += 1;
                    // The first of those that no other is better than.
                    if best.is_none_or(|so_far| better_under(&directions, fitness, so_far)) {
                        best = Some(fitness);
                    }
                }
                Err(fault) => faults.count(*fault),
            }
        }
        Ok(BatchCounts {
            evaluated: wide(evaluations.len()),
            valid,
            faults,
            best: best.cloned(),
            directions,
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

    /// The best fitness among the valid candidates, under the objectives
    /// that the batch was checked under. Nothing where none is valid.
    ///
    /// A report holds the champion to it: the fitness of the champion is
    /// the better of this and the fitness of the champion before.
    #[must_use]
    pub fn best(&self) -> Option<&Fitness> {
        self.best.as_ref()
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
    /// The summary of a population, with the check of its widths, and the
    /// fitness of its best valid individual.
    fn of<G>(
        population: &Ranking<G>,
    ) -> Result<(PopulationSummary, Option<&Fitness>), ProtocolError> {
        let width = population.directions().count().get();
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
            // A ranking is in the order of its objectives: its first valid
            // individual is its best, and equal fitness values stand side
            // by side. At most one is counted for each individual.
            if before != Some(fitness) {
                distinct += 1;
            }
            leader = leader.or(Some(fitness));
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
    ///
    /// A mean is a sum that was divided, and every addition of the sum
    /// rounds. So it can lie outside the range from
    /// [`worst`](PopulationSummary::worst) to `best`, by more the more
    /// valid individuals there are: three individuals of 0.1 have a mean
    /// one unit in the last place above 0.1, and a million of them a mean
    /// that differs from 0.1 in the twelfth decimal place. Do not test that
    /// a mean lies inside the range.
    #[must_use]
    pub fn mean(&self) -> Option<f64> {
        self.mean
    }
}

/// The median of values that are in ascending or in descending order: the
/// middle one, or the smaller of the two middle ones. Nothing for no values.
fn median(values: &[f64]) -> Option<f64> {
    // Each value with the one that is as far from the other end. At the
    // place of half the length these are the two middle values, or the one
    // middle value twice. Both are finite numbers, so `<` orders them.
    let mut pairs = values.iter().zip(values.iter().rev());
    let middle = pairs.nth(values.len() / 2);
    middle.map(|(one, other)| if other < one { *other } else { *one })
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
    /// The champion as a report holds it, with its checks. `best` is the
    /// fitness of the best valid candidate so far, and `leader` that of the
    /// first valid individual of the population, which has passed its
    /// checks.
    fn of<G>(
        directions: &Directions,
        best: Option<&Fitness>,
        leader: Option<&Fitness>,
        champion: Option<&Individual<G>>,
    ) -> Result<Option<ChampionSummary>, ProtocolError> {
        let Some(champion) = champion else {
            if leader.is_some() {
                return Err(ProtocolError::broken_invariant(CHAMPION_SEEN));
            }
            if best.is_some() {
                return Err(ProtocolError::broken_invariant(CHAMPION_EXISTS));
            }
            return Ok(None);
        };
        let Ok(fitness) = champion.evaluation() else {
            return Err(ProtocolError::broken_invariant(CHAMPION_VALID));
        };
        let Some(value) = first_value(directions.count().get(), fitness) else {
            return Err(ProtocolError::broken_invariant(CHAMPION_WIDTH));
        };
        let Some(best) = best else {
            return Err(ProtocolError::broken_invariant(CHAMPION_EXISTS));
        };
        // A fitness holds no NaN and no negative zero, so two that are
        // equal have the same values, and two that differ are not equally
        // good in every objective.
        if fitness != best {
            return Err(ProtocolError::broken_invariant(CHAMPION_IS_BEST));
        }
        if let Some(leader) = leader
            && better_under(directions, leader, fitness)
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
/// | [`next_batch`](GenerationReport::next_batch) | The search | The size of the batch that the search asks next, and 0 after its last generation |
/// | [`direction`](GenerationReport::direction) | The search | The direction of the first objective, which the numbers of the population and the value of the champion are of |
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
/// how long it has not, and the summary of the population. A search states
/// none of these numbers, so it cannot state one that disagrees with
/// another. The counts of the batch come from [`BatchCounts::check`], which
/// is the only thing that makes them. And the objectives are not stated a
/// second time: a [`Ranking`] remembers the directions that it was sorted
/// under, and the report reads them there.
///
/// What a search does state is the batch, the population, the champion and
/// the size of the next batch. The two functions compare these with each
/// other and with the report before, and refuse what cannot be true, with
/// the error [`BrokenInvariant`](ProtocolError::BrokenInvariant). It carries
/// the check, as a sentence that says what has to hold, and it means that
/// the search has a defect:
///
/// | The check, as the error has it | Refused |
/// |---|---|
/// | `the population is ranked under the objectives of the report before` | In `next`: a population that was sorted under another number of objectives, or under another direction of one |
/// | `the batch has the size that the report before gave as the next` | In `next`: a batch of another size than the report before gave as its [`next_batch`](GenerationReport::next_batch) |
/// | `the batch was checked under the objectives that the population is ranked under` | Counts of a batch that were checked under another number of objectives, or under another direction of one |
/// | `each fitness of the population has one value for each objective` | A fitness in the population with fewer or more values |
/// | `the champion has a fitness` | A champion that is an invalid individual |
/// | `the fitness of the champion has one value for each objective` | A champion whose fitness has fewer or more values |
/// | `a search whose population has a valid individual has a champion` | No champion, where the population has a valid individual |
/// | `a search has a champion where one of its candidates so far was valid, and none before` | No champion, where a candidate of the batch is valid or the report before had a champion. A champion, where no candidate was valid so far |
/// | `the champion has the fitness of the best valid candidate so far` | A champion whose fitness is not the better of the fitness of the champion before and the [best of the batch](BatchCounts::best): one that is worse than the champion before, one that stays where a candidate of the batch is better, and one with a fitness that no candidate had |
/// | `the champion is not worse than the first individual of the population` | A champion whose fitness is worse than that of the best individual of the population |
/// | `the population has no more individuals than were evaluated` | A population with more individuals than the search has evaluated so far |
///
/// Where several of them fail, the error has one of them.
///
/// The functions do not compare everything. Left to the search are: that
/// its identifiers differ; that a champion with the identifier of the
/// champion before has its fitness; that its first report is built once,
/// and that a report is continued once and not twice; which individual the
/// champion is, beyond its fitness: a champion that was no candidate, with
/// the fitness of the best one, is accepted; that each individual of the
/// population was a candidate of a batch, beyond their number; and that
/// the counts are those of the batch of this generation, beyond its best
/// fitness and, from generation 1 on, its size.
///
/// # Two reports that are equal
///
/// Two reports are equal where every method gives the same, and the
/// objectives of their searches have the same number and the same
/// directions. The methods show the direction of the first objective alone,
/// so two reports that read the same can be unequal. When a report is
/// printed for debugging, it shows every direction.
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
/// // Generation 0: two candidates were asked for and evaluated. This
/// // search varies nothing, so its candidates are of the empty type.
/// let asked = [(), ()];
/// let evaluations = [Fitness::new(&[3.0]), Fitness::new(&[5.0])];
/// let batch = BatchCounts::check(&objectives, &asked, &evaluations)?;
/// let population = Ranking::sort(
///     &objectives,
///     Ties::Older,
///     vec![individual(0, 0, 3.0), individual(1, 0, 5.0)],
/// );
/// let champion = population.first().cloned();
/// // The last argument: the search asks for two candidates next.
/// let first = GenerationReport::first(batch, &population, champion.as_ref(), 2)?;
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
/// let batch = BatchCounts::check(&objectives, &asked, &evaluations)?;
/// let population = Ranking::sort(
///     &objectives,
///     Ties::Older,
///     vec![individual(0, 0, 3.0), individual(2, 1, 4.0)],
/// );
/// let second = first.next(batch, &population, champion.as_ref(), 2)?;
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
/// # use gefe_core::{BatchCounts, Fault, GenerationReport, Objective, Objectives, Ranking};
/// # let objectives = Objectives::single(Objective::minimize("error")?);
/// # let batch = BatchCounts::check(&objectives, &[()], &[Err(Fault::Budget)])?;
/// # let population = Ranking::<()>::empty(&objectives);
/// # let report = GenerationReport::first(batch, &population, None, 1)?;
/// let evaluations = report.evaluations();
/// # assert_eq!(evaluations, 1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// It has no field that other code can read or write, so this does not
/// compile:
///
/// ```compile_fail
/// # use gefe_core::{BatchCounts, Fault, GenerationReport, Objective, Objectives, Ranking};
/// # let objectives = Objectives::single(Objective::minimize("error")?);
/// # let batch = BatchCounts::check(&objectives, &[()], &[Err(Fault::Budget)])?;
/// # let population = Ranking::<()>::empty(&objectives);
/// # let report = GenerationReport::first(batch, &population, None, 1)?;
/// let evaluations = report.evaluations;
/// # assert_eq!(evaluations, 1);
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
    /// - `batch` are the counts of the batch that was evaluated.
    /// - `population` is the population after the generation, as a ranking
    ///   that was sorted under the objectives of the search.
    /// - `champion` is the best valid individual that the search has seen,
    ///   and nothing while it has seen none.
    /// - `next_batch` is the size of the batch that the search asks next,
    ///   and 0 if this generation is its last.
    ///
    /// A champion counts as an improvement, and
    /// [`stagnant`](GenerationReport::stagnant) is then 0. Without a
    /// champion it is 1.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::BrokenInvariant`], with the check, for what cannot
    /// be true: the table of [`GenerationReport`] has the checks.
    pub fn first<G>(
        batch: BatchCounts,
        population: &Ranking<G>,
        champion: Option<&Individual<G>>,
        next_batch: usize,
    ) -> Result<GenerationReport, ProtocolError> {
        let (summary, champion) = Self::summaries(&batch, None, population, champion)?;
        let improved = champion.is_some();
        let report = GenerationReport {
            generation: 0,
            evaluations: batch.evaluated,
            batch,
            population: summary,
            champion,
            improved,
            stagnant: if improved { 0 } else { 1 },
            next_batch: wide(next_batch),
            directions: population.directions(),
        };
        report.agreeing(population.len())
    }

    /// The report of the generation after this one.
    ///
    /// The arguments are those of [`first`](GenerationReport::first), as
    /// they are after the generation that follows the one of this report.
    ///
    /// From this report it takes the number of the generation, which grows
    /// by one; the evaluations, to which the batch is added; and the fitness
    /// of the champion, against which the new one is compared. The champion
    /// improved if there is one now and there was none, or if its fitness is
    /// better than before.
    ///
    /// In the report of the generation with the largest number,
    /// 4,294,967,295, [`next_batch`](GenerationReport::next_batch) is 0,
    /// whatever `next_batch` is: there is no further generation to ask for.
    ///
    /// # Errors
    ///
    /// - [`ProtocolError::NoFurtherGeneration`] if this report has a
    ///   [`next_batch`](GenerationReport::next_batch) of 0: it is the report
    ///   of the last generation of its search. This is checked first.
    /// - [`ProtocolError::BrokenInvariant`], with the check, for what cannot
    ///   be true: the table of [`GenerationReport`] has the checks.
    pub fn next<G>(
        &self,
        batch: BatchCounts,
        population: &Ranking<G>,
        champion: Option<&Individual<G>>,
        next_batch: usize,
    ) -> Result<GenerationReport, ProtocolError> {
        // The report of the generation with the largest number has a next
        // batch of 0, so the number that follows is in the range.
        let following = self.generation.checked_add(1);
        let Some(generation) = following.filter(|_| self.next_batch > 0) else {
            return Err(ProtocolError::no_further_generation());
        };
        if population.directions() != self.directions {
            return Err(ProtocolError::broken_invariant(SAME_OBJECTIVES));
        }
        if batch.evaluated != self.next_batch {
            return Err(ProtocolError::broken_invariant(BATCH_ANNOUNCED));
        }
        let before = self.champion.as_ref().map(|champion| &champion.fitness);
        let (summary, champion) = Self::summaries(&batch, before, population, champion)?;
        // The champion is new, or better than the one before.
        let improved = champion.as_ref().is_some_and(|now| {
            before.is_none_or(|before| better_under(&self.directions, &now.fitness, before))
        });
        let report = GenerationReport {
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
        };
        report.agreeing(population.len())
    }

    /// The summary of the population and that of the champion, with the
    /// checks of both. `before` is the fitness of the champion of the
    /// report before, under the objectives of the population.
    fn summaries<G>(
        batch: &BatchCounts,
        before: Option<&Fitness>,
        population: &Ranking<G>,
        champion: Option<&Individual<G>>,
    ) -> Result<(PopulationSummary, Option<ChampionSummary>), ProtocolError> {
        let directions = population.directions();
        if batch.directions != directions {
            return Err(ProtocolError::broken_invariant(BATCH_OBJECTIVES));
        }
        // The best valid candidate so far: the better of the champion
        // before and the best of this batch, which was found under the
        // same objectives.
        let best = match (before, batch.best.as_ref()) {
            (Some(before), Some(of_batch)) => {
                if better_under(&directions, of_batch, before) {
                    Some(of_batch)
                } else {
                    Some(before)
                }
            }
            (before, of_batch) => before.or(of_batch),
        };
        let (summary, leader) = PopulationSummary::of(population)?;
        let champion = ChampionSummary::of(&directions, best, leader, champion)?;
        Ok((summary, champion))
    }

    /// This report, if its numbers agree with each other. `individuals` is
    /// the size of the population that it is of.
    fn agreeing(self, individuals: usize) -> Result<GenerationReport, ProtocolError> {
        if wide(individuals) > self.evaluations {
            return Err(ProtocolError::broken_invariant(POPULATION_EVALUATED));
        }
        Ok(self)
    }

    /// The direction of the first objective of the search.
    ///
    /// The numbers of a report that are of one objective are of this one:
    /// the best, the median, the worst and the mean of the population, and
    /// the [`value`](ChampionSummary::value) of the champion. Whether a
    /// smaller or a larger one is better is read here.
    #[must_use]
    pub fn direction(&self) -> Direction {
        self.directions.first()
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
    /// further generation: then this is the report of its last one.
    ///
    /// The report of the next generation is built only with a batch of this
    /// size. The limits of a run read the number, to see whether a further
    /// generation would pass the evaluations that the run allows.
    #[must_use]
    pub fn next_batch(&self) -> u64 {
        self.next_batch
    }
}
