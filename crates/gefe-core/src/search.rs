//! The protocol between a search and the code that drives it.

use alloc::vec::Vec;

use crate::report::wide;
use crate::{Evaluate, Evaluation, GenerationReport, Individual, Objectives, ProtocolError, Seed};

#[cfg(test)]
mod tests;

/// A search that is driven one generation at a time: it is asked for the
/// candidates that it wants evaluated, and told their evaluations.
///
/// The search never calls an evaluator itself. Whatever drives it does: a
/// loop of your own with [`step`], or a driver of gefe that evaluates on
/// several threads, stops at a limit, or records what happens. The search is
/// the same under each of them.
///
/// The engine of gefe implements this trait, and so can a search of your
/// own.
///
/// # The rules of the protocol
///
/// An implementor keeps these rules, and a driver relies on them.
///
/// 1. **`ask` returns the pending batch.** If none is pending, it prepares
///    one. Calling it again returns the same batch, and changes nothing that
///    can be observed.
/// 2. **`tell` completes one generation.** It takes the evaluations of the
///    pending batch, in the order of the batch, and clears the batch. A
///    `tell` that returns an error leaves the search as it was, with the
///    one exception of rule 8. It looks first at whether the search is
///    broken, then at whether it has a further generation, then at whether
///    anything was asked, and then at the batch.
/// 3. **Nothing but a successful `tell` changes** what `population`,
///    `champion` and `generation` return.
/// 4. **Generations are numbered from 0,** and generation 0 is the initial
///    population. How far a search has come is the number of its last
///    completed generation, and never a count of generations. The number has
///    32 bits. When the generation with the largest number, 4,294,967,295,
///    is completed, the search has no further one. A search can also end
///    earlier, by a plan of its own. Either way the report of its last
///    generation has a [`next_batch`](GenerationReport::next_batch) of 0,
///    and from then on `ask` returns an empty batch, and `tell` is refused
///    with [`NoFurtherGeneration`](ProtocolError::NoFurtherGeneration) and
///    changes nothing. A run ends at that report: with the stop reason
///    [`SearchEnded`](crate::StopReason::SearchEnded), or with
///    [`TargetReached`](crate::StopReason::TargetReached) where the target
///    was reached in that generation.
/// 5. **A search has its objectives from the start,** and they do not
///    change. An evaluator states its own. The safe way to build a search is
///    from the objectives that its evaluator states. [`step`], and every
///    driver of gefe, compares the two before anything is evaluated, and
///    refuses a difference.
/// 6. **The evaluator is called once for each candidate** of a batch by
///    [`step`]. Drivers of gefe can call it more often, to check it, and
///    say so.
/// 7. **Every individual of a search is a candidate of one of its
///    batches,** with the evaluation that the search was told for it: each
///    individual of the population, and the champion. The champion has the
///    fitness of the best valid candidate so far. A search that takes in
///    individuals which were evaluated elsewhere is outside this protocol.
///    A report refuses it where it shows in the fitness of the champion or
///    in the number of individuals, and does not see it otherwise.
/// 8. **A check inside the search that fails** is the error
///    [`BrokenInvariant`](ProtocolError::BrokenInvariant), and never a value
///    that looks right. `tell` returns it. `ask` has no error: a search that
///    meets a failed check there returns an empty batch, and its next `tell`
///    returns the error. From then on the search is broken: `ask` returns an
///    empty batch, and every `tell` returns the same error.
/// 9. **A search names the seed that it was built with,** and the same one
///    for as long as it lives: [`seed`](Search::seed) returns it. Every
///    search has one, also a search that draws nothing. A driver of gefe
///    draws from it what it draws for a run, and takes no seed from its
///    caller.
///
/// So an empty batch means that the search asks for nothing more: it has
/// completed its last generation, or it is broken. Its `tell` says which.
///
/// # Writing a search
///
/// Build the reports with [`GenerationReport::first`] and
/// [`GenerationReport::next`], and the counts of each batch with
/// [`BatchCounts::check`](crate::BatchCounts::check). They refuse what
/// cannot be true, so most mistakes of a new search end in an error and not
/// in a report that looks right. Four things are worth knowing beforehand:
///
/// - **The order of the refusals,** as rule 2 has it. After the last
///   generation nothing is pending either, so a `tell` that looked at the
///   batch first would answer
///   [`NothingAsked`](ProtocolError::NothingAsked) where rule 4 says
///   `NoFurtherGeneration`.
/// - **The new state beside the old one.** Build the population and the
///   report of a generation first, and replace the state of the search when
///   the report exists. Then a refused `tell` leaves the search as it was.
/// - **The size of the next batch** is what the search says its next `ask`
///   returns. The report after it is refused if the batch has another size.
///   The limits of a run read that number, so it has to be true.
/// - **The champion is the best valid individual that the search has
///   seen,** and a population can lose it: where a whole population is
///   replaced, for one. Such a search keeps its champion in a field of its
///   own. The search of the example keeps its best individual in its
///   population, and needs none. A report holds the champion to the
///   batches: its fitness is the better of the fitness of the champion
///   before and the [best of the batch](crate::BatchCounts::best).
///
/// # Examples
///
/// A search of one's own. It walks down from a number: it keeps the best
/// number that it has seen, and asks for the two neighbours of it.
///
/// ```
/// use gefe_core::{
///     BatchCounts, Evaluate, Evaluation, GenerationReport, Id, Individual, Objectives,
///     ProtocolError, Ranking, Search, Seed, Ties, minimize, step,
/// };
///
/// struct Walk {
///     objectives: Objectives,
///     seed: Seed,
///     population: Ranking<i32>,
///     pending: Vec<i32>,
///     last: Option<GenerationReport>,
///     broken: Option<ProtocolError>,
///     identifiers: u64,
/// }
///
/// impl Walk {
///     fn new(objectives: Objectives, seed: Seed) -> Walk {
///         Walk {
///             seed,
///             population: Ranking::empty(&objectives),
///             pending: Vec::new(),
///             last: None,
///             broken: None,
///             identifiers: 0,
///             objectives,
///         }
///     }
///
///     /// Whether the last generation is completed: its report says that
///     /// the next batch has no candidate.
///     fn at_the_end(&self) -> bool {
///         self.last.as_ref().is_some_and(|report| report.next_batch() == 0)
///     }
/// }
///
/// impl Search for Walk {
///     type Genotype = i32;
///
///     fn objectives(&self) -> &Objectives {
///         &self.objectives
///     }
///
///     fn seed(&self) -> Seed {
///         self.seed
///     }
///
///     fn ask(&mut self) -> &[i32] {
///         if self.pending.is_empty() && self.broken.is_none() && !self.at_the_end() {
///             self.pending = match self.population.first() {
///                 None => vec![7],
///                 Some(best) => vec![best.genotype() - 1, best.genotype() + 1],
///             };
///         }
///         &self.pending
///     }
///
///     fn tell(&mut self, evaluations: Vec<Evaluation>) -> Result<GenerationReport, ProtocolError> {
///         if let Some(error) = &self.broken {
///             return Err(error.clone());
///         }
///         if self.at_the_end() {
///             return Err(ProtocolError::no_further_generation());
///         }
///         // Refused here: a `tell` for which nothing was asked, evaluations
///         // of another number than the batch, and a fitness of another
///         // width than the objectives.
///         let batch = BatchCounts::check(&self.objectives, &self.pending, &evaluations)?;
///
///         // The new population, beside the old one: nothing of the search
///         // has changed yet.
///         let born = self.last.as_ref().map_or(0, |last| last.generation() + 1);
///         let mut individuals = self.population.as_slice().to_vec();
///         let mut identifiers = self.identifiers;
///         for (genotype, evaluation) in self.pending.iter().zip(evaluations) {
///             let id = Id::new(identifiers);
///             individuals.push(Individual::new(id, born, &[], *genotype, evaluation));
///             identifiers += 1;
///         }
///         let mut population = Ranking::sort(&self.objectives, Ties::Older, individuals);
///         population.truncate(1);
///
///         // This search keeps its best individual, so that one is its
///         // champion as soon as it is valid.
///         let champion = population.first().filter(|best| best.evaluation().is_ok());
///         // After every generation this search asks for two candidates.
///         let next_batch = 2;
///         let report = match &self.last {
///             None => GenerationReport::first(batch, &population, champion, next_batch),
///             Some(last) => last.next(batch, &population, champion, next_batch),
///         };
///         match report {
///             Ok(report) => {
///                 self.population = population;
///                 self.identifiers = identifiers;
///                 self.pending.clear();
///                 self.last = Some(report.clone());
///                 Ok(report)
///             }
///             Err(error) => {
///                 // A failed check: the search is broken from now on.
///                 self.pending.clear();
///                 self.broken = Some(error.clone());
///                 Err(error)
///             }
///         }
///     }
///
///     fn population(&self) -> &[Individual<i32>] {
///         self.population.as_slice()
///     }
///
///     fn champion(&self) -> Option<&Individual<i32>> {
///         self.population.first().filter(|best| best.evaluation().is_ok())
///     }
///
///     fn generation(&self) -> Option<u32> {
///         self.last.as_ref().map(GenerationReport::generation)
///     }
/// }
///
/// // The square of a number, to be minimized. The search is built from the
/// // objectives that the evaluator states. It draws nothing, and has a seed
/// // all the same.
/// let evaluator = minimize(|number: &i32| f64::from(number * number));
/// let mut search = Walk::new(evaluator.objectives(), Seed(1));
///
/// let mut report = step(&mut search, &evaluator)?;
/// assert_eq!(report.generation(), 0);
/// assert_eq!(report.champion().map(|champion| champion.value()), Some(49.0));
///
/// // One generation after the other, until one does not improve.
/// while report.improved() {
///     report = step(&mut search, &evaluator)?;
/// }
/// assert_eq!(search.champion().map(|best| *best.genotype()), Some(0));
/// assert_eq!(report.generation(), 8);
/// assert_eq!(report.evaluations(), 17);
/// assert_eq!(report.stagnant(), 1);
/// # Ok::<(), ProtocolError>(())
/// ```
pub trait Search {
    /// What the search varies: the type of its candidates.
    type Genotype;

    /// The objectives of the search, the most important first. They are
    /// the same for as long as the search exists.
    fn objectives(&self) -> &Objectives;

    /// The seed of the run: the one that this search was built with. The same
    /// for as long as the search lives.
    ///
    /// A caller states a seed in one place, where the search is built. No
    /// driver of gefe takes one: what a driver draws for a run, it draws from
    /// this seed. So every search has a seed, also one that draws nothing.
    ///
    /// Nothing holds a search of a caller's own to the seed that it returns.
    /// One that draws from another seed runs as any other, and what a driver
    /// draws for it then follows the seed that it names, and not the seed of
    /// its own draws. No result of the search changes by that.
    fn seed(&self) -> Seed;

    /// The candidates that await evaluation: the pending batch.
    ///
    /// Prepares a batch if none is pending. An empty batch means that the
    /// search asks for nothing more.
    fn ask(&mut self) -> &[Self::Genotype];

    /// Takes the evaluations of the pending batch, in its order, and
    /// completes one generation.
    ///
    /// A driver of gefe also tells an empty list to a search that gave an
    /// empty batch where one was due, to learn whether the search is broken.
    ///
    /// # Errors
    ///
    /// In the order in which a search looks for them. Each leaves the search
    /// as it was, but for a check that fails in this call:
    ///
    /// - [`ProtocolError::BrokenInvariant`] if a check inside the search
    ///   failed, in this call or in an earlier one. The search is broken
    ///   from then on, and every `tell` returns the same error.
    /// - [`ProtocolError::NoFurtherGeneration`] if the last generation of
    ///   the search is completed.
    /// - [`ProtocolError::NothingAsked`] if no batch is pending.
    /// - [`ProtocolError::BatchSize`] if the number of evaluations is not
    ///   the size of the batch.
    /// - [`ProtocolError::FitnessWidth`] if a fitness has another number of
    ///   values than the search has objectives.
    fn tell(&mut self, evaluations: Vec<Evaluation>) -> Result<GenerationReport, ProtocolError>;

    /// The population after the last completed generation, the best first.
    /// Empty before the first.
    fn population(&self) -> &[Individual<Self::Genotype>];

    /// The best valid individual that the search has seen so far, if it has
    /// seen one.
    fn champion(&self) -> Option<&Individual<Self::Genotype>>;

    /// The number of the last completed generation. Nothing before the
    /// first is completed.
    fn generation(&self) -> Option<u32>;
}

/// One generation of a search, with its batch evaluated in sequence: asks,
/// evaluates each candidate once, in the order of the batch, and tells.
///
/// This is the plain way to drive a search, and the one to compare every
/// other against. The example of [`Search`] uses it.
///
/// # What `step` does not do
///
/// - **It makes no check evaluation,** and asks no evaluator for a
///   [fault in front](Evaluate::fault_in_front). The drivers of gefe evaluate
///   some candidates a second time, to see whether the evaluator gives the same
///   answer twice, as its [contract](Evaluate) demands. `step` calls the
///   evaluator once for each candidate and trusts the answer. Whoever drives
///   a search with `step` has those checks to make, or to do without.
/// - **It knows no limit.** A loop around `step` ends when its author ends
///   it. The limits of a run refuse a first batch that is larger than the
///   evaluations that the run allows; a search driven by hand has no such
///   check of its first batch.
/// - **It catches nothing.** A panic of the evaluator passes through `step`
///   to its caller. A candidate that cannot be evaluated is a
///   [fault](crate::Fault), which the evaluator returns; a panic is a defect
///   of the evaluator, and is not counted as a property of a candidate.
///
/// # Errors
///
/// - [`ProtocolError::ObjectiveCount`] if the evaluator states another
///   number of objectives than the search has, and
///   [`ProtocolError::ObjectiveMismatch`] if an objective has another name
///   or another direction, with the index of the first such objective. Both
///   are found before the search is asked and before anything is evaluated.
/// - What [`tell`](Search::tell) returns. For a search that has completed
///   its last generation that is
///   [`ProtocolError::NoFurtherGeneration`]: the search asks for nothing,
///   nothing is evaluated, and `tell` refuses. For an evaluator that
///   returns a fitness of another number of values than it states
///   objectives, it is [`ProtocolError::FitnessWidth`]. `step` tells as
///   many evaluations as it was given candidates, so a search that keeps
///   the rules does not answer it with
///   [`ProtocolError::BatchSize`] or [`ProtocolError::NothingAsked`].
pub fn step<S, E>(search: &mut S, evaluator: &E) -> Result<GenerationReport, ProtocolError>
where
    S: Search + ?Sized,
    E: Evaluate<S::Genotype> + ?Sized,
{
    same_objectives(search.objectives(), &evaluator.objectives())?;
    let batch = search.ask();
    let mut evaluations = Vec::with_capacity(batch.len());
    for candidate in batch {
        evaluations.push(evaluator.evaluate(candidate));
    }
    search.tell(evaluations)
}

/// Refuses objectives of an evaluator that are not those of the search.
fn same_objectives(search: &Objectives, evaluator: &Objectives) -> Result<(), ProtocolError> {
    let (ours, theirs) = (search.len().get(), evaluator.len().get());
    if ours != theirs {
        return Err(ProtocolError::objective_count(wide(ours), wide(theirs)));
    }
    let pairs = search.iter().zip(evaluator.iter());
    for (index, (ours, theirs)) in pairs.enumerate() {
        if ours.name() != theirs.name() || ours.direction() != theirs.direction() {
            return Err(ProtocolError::objective_mismatch(wide(index)));
        }
    }
    Ok(())
}
