//! The standard engine.

use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt;
use core::ops::Range;

use gefe_core::{
    BatchCounts, Collect, ConfigError, Evaluation, GenerationReport, Id, Individual, Init,
    Objectives, ProtocolError, Purpose, Ranking, RootKey, Search, Seed, Select, Ties, Vary,
    rank_order,
};

use crate::scheme::{Config, Scheme, Sizes};
use crate::wide;

#[cfg(test)]
mod tests;

// The checks of the engine, as the error `BrokenInvariant` carries them.
// Each is a sentence that says what has to hold.
const SELECTION: &str = "the selection chooses each parent from a population that is not empty";
// The identifier after those of a batch has to exist, so the largest 64-bit
// number is never given: a run has one identifier fewer than there are.
const IDENTIFIERS: &str = "the identifiers of a run do not run out";
const LINEAGE: &str = "each child of a batch has the parents that the variation asked for";
const COUNTER: &str = "a report has the number of the generation that the engine counted";
const COLLECTOR: &str = "the collector returns from every offer";

/// The standard engine: a population in rank order, one batch at a time,
/// and the next population by a [scheme](Scheme).
///
/// An engine is a [`Search`]. It never calls an evaluator: whatever drives
/// it does, with [`step`](gefe_core::step) or with a driver of gefe.
///
/// | Parameter | What it is |
/// |---|---|
/// | `G` | The genotype: what the search varies |
/// | `I` | The initializer, which makes the genotypes of generation 0 |
/// | `S` | The selection, which chooses the parents of a child |
/// | `V` | The variation, which makes a child from its parents |
/// | `C` | The collector, which is offered every evaluated individual. `()` keeps nothing |
///
/// # One generation
///
/// Generation 0. [`ask`](Search::ask) lets the initializer make one
/// genotype for each of the `population` slots. [`tell`](Search::tell)
/// makes them individuals, in the order of the slots, and ranks them: they
/// are the population.
///
/// Every later generation. `ask` makes one child for each slot of the
/// offspring: the selection is asked for as many parents as the variation
/// needs, one after the other, and the variation makes the child from their
/// genotypes. `tell` makes the children individuals, in the order of the
/// slots, and forms the next population by the scheme.
///
/// In every generation, `tell` offers each new individual to the collector,
/// in the order of the identifiers, and then updates the champion: the
/// first individual of the new population becomes the champion if it is
/// valid, and there is no champion yet or it ranks before the champion.
///
/// # What is drawn
///
/// Each slot of each generation has a random stream of its own, which
/// depends on the seed, on the number of the generation and on the number
/// of the slot, and on nothing else. The initializer draws from the stream
/// of its slot. For a child, the selection draws from the stream of the
/// child's slot, once for each parent, and the variation then draws from
/// the same stream. So a run is the same whenever it is repeated with the
/// same seed, the same settings, the same parts and the same evaluations,
/// on every platform: no draw and no label of a stream depends on the width
/// of a pointer. For the streams, their conformance values hold that.
///
/// # What an engine holds
///
/// The population, one batch, the champion, and a few counters. Nothing
/// that it holds grows with the number of generations. A collector keeps
/// what it wants by its own rule.
///
/// # A `tell` that is refused
///
/// `tell` checks the whole batch before it changes anything, and before the
/// collector is offered anything. A batch of the wrong size, or with a
/// fitness of the wrong width, leaves the engine as it was, with its batch
/// still pending.
///
/// A check inside the engine that fails is
/// [`BrokenInvariant`](ProtocolError::BrokenInvariant). It means a defect
/// of gefe or of a part, and never of the call. The engine is broken from
/// then on: `ask` returns an empty batch, and every `tell` returns the same
/// error. Its population, its champion and the number of its generation
/// are those of its last completed generation. The collector may have been
/// offered the individuals of the batch that could not be completed.
///
/// A collector is code of its author, and an engine cannot go on after one
/// that panics: it would offer the same individuals a second time. If a
/// panic of the collector is caught by the caller, the engine is broken as
/// above.
///
/// # Examples
///
/// A search for eight numbers with a small sum. The engine is built from
/// the objectives that its evaluator states, and driven under limits.
///
/// ```
/// use std::num::NonZeroUsize;
///
/// use gefe_core::{Evaluate, Init, Mutate, Rng, Search, Seed, StopReason, Ties, minimize, step};
/// use gefe_engine::{Config, Engine, Limits, MutateOnly, Scheme, Tournament};
///
/// /// Eight numbers from 0 to 1.
/// struct Numbers;
///
/// impl Init<Vec<f64>> for Numbers {
///     fn init(&self, rng: &mut Rng) -> Vec<f64> {
///         (0..8).map(|_| rng.unit()).collect()
///     }
/// }
///
/// /// Draws one of the numbers again.
/// struct Redraw;
///
/// impl Mutate<Vec<f64>> for Redraw {
///     fn mutate(&self, genotype: &mut Vec<f64>, rng: &mut Rng) {
///         if let Some(len) = NonZeroUsize::new(genotype.len()) {
///             genotype[rng.index(len)] = rng.unit();
///         }
///     }
/// }
///
/// let evaluator = minimize(|numbers: &Vec<f64>| numbers.iter().sum::<f64>());
///
/// let config = Config::new(20, Scheme::Generational { elites: 1 }, Ties::Older);
/// let mut engine = Engine::new(
///     config,
///     evaluator.objectives(),
///     Seed(7),
///     Numbers,
///     Tournament::new(2)?,
///     MutateOnly::new(Redraw),
/// )?;
///
/// // The run may complete generation 30, and may evaluate 500 candidates.
/// let limits = Limits::through_generation(30).evaluations(500)?;
/// limits.check_first_batch(&mut engine)?;
/// let first = step(&mut engine, &evaluator)?;
/// let mut report = first.clone();
/// let reason = loop {
///     if let Some(reason) = limits.check(&report) {
///         break reason;
///     }
///     report = step(&mut engine, &evaluator)?;
/// };
///
/// // 20 candidates in generation 0, and 19 in each later one: after
/// // generation 25 a further batch would pass 500 evaluations.
/// assert_eq!(reason, StopReason::EvaluationLimit);
/// assert_eq!(engine.generation(), Some(25));
/// assert_eq!(report.evaluations(), 495);
/// // One elite stays, so the best of the population is never lost.
/// let (start, end) = (first.population().best(), report.population().best());
/// assert!(end <= start);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct Engine<G, I, S, V, C = ()> {
    scheme: Scheme,
    ties: Ties,
    sizes: Sizes,
    objectives: Objectives,
    /// The seed that the engine was built with.
    seed: Seed,
    root: RootKey,
    init: I,
    select: S,
    vary: V,
    collector: C,
    /// The population after the last completed generation.
    population: Ranking<G>,
    /// The pending batch. Without candidates while none is pending.
    pending: Pending<G>,
    /// The champion, where it is not the first of the population.
    kept: Option<Individual<G>>,
    /// Whether the first of the population is the champion.
    leads: bool,
    /// The report of the last completed generation.
    last: Option<GenerationReport>,
    /// The number of the last completed generation.
    generation: Option<u32>,
    /// The identifier of the next individual.
    next_id: u64,
    /// The error of a failed check, from which on the engine is broken.
    broken: Option<ProtocolError>,
}

/// A batch that awaits its evaluations.
struct Pending<G> {
    /// The candidates, in the order of their slots.
    batch: Vec<G>,
    /// The identifiers of the parents of each candidate, one candidate
    /// after the other.
    lineage: Vec<Id>,
    /// How many parents each candidate has: none in generation 0.
    parents: usize,
}

impl<G> Pending<G> {
    /// No batch.
    fn none() -> Pending<G> {
        Pending {
            batch: Vec::new(),
            lineage: Vec::new(),
            parents: 0,
        }
    }

    /// The candidates as individuals with the identifiers `ids`, born in
    /// the generation `born`, each with its evaluation and its parents.
    /// Nothing if the parents are not those of as many candidates.
    fn individuals(
        self,
        ids: Range<u64>,
        born: u32,
        evaluations: Vec<Evaluation>,
    ) -> Option<Vec<Individual<G>>> {
        let mut individuals = Vec::with_capacity(self.batch.len());
        let mut lineage: &[Id] = &self.lineage;
        let candidates = self.batch.into_iter().zip(evaluations).zip(ids);
        for ((genotype, evaluation), id) in candidates {
            let (parents, later) = lineage.split_at_checked(self.parents)?;
            lineage = later;
            individuals.push(Individual::new(
                Id::new(id),
                born,
                parents,
                genotype,
                evaluation,
            ));
        }
        lineage.is_empty().then_some(individuals)
    }
}

impl<G, I, S, V> Engine<G, I, S, V>
where
    G: Clone,
    I: Init<G>,
    S: Select,
    V: Vary<G>,
{
    /// An engine without a collector.
    ///
    /// | Parameter | Meaning |
    /// |---|---|
    /// | `config` | The size of the population, the scheme, and the rule for ties |
    /// | `objectives` | The objectives of the search. Take them from the evaluator, with [`Evaluate::objectives`](gefe_core::Evaluate::objectives): the driver compares the two, and refuses a difference |
    /// | `seed` | The seed of the run. The same seed gives the same run |
    /// | `init` | Makes the genotypes of generation 0 |
    /// | `select` | Chooses the parents of a child |
    /// | `vary` | Makes a child from its parents |
    ///
    /// Building an engine evaluates nothing and draws nothing, and makes no
    /// candidate: the first [`ask`](Search::ask) makes the first batch.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] that names the field, for a setting that cannot be
    /// used:
    ///
    /// | Setting | Refused when | Error |
    /// |---|---|---|
    /// | `population` | Zero | `Zero` |
    /// | `population` | Above [`MAX_POPULATION`](crate::MAX_POPULATION) | `AboveCeiling` |
    /// | `elites` | Not below `population` | `Conflict`, with `population` |
    /// | `offspring` | Zero | `Zero` |
    /// | `offspring` | Above [`MAX_OFFSPRING`](crate::MAX_OFFSPRING) | `AboveCeiling` |
    /// | `offspring` | For `Comma`, below `population` | `Conflict`, with `population` |
    /// | `parents`, which the variation states | Zero | `Zero` |
    /// | `parents` | Above `population` | `Conflict`, with `population` |
    ///
    /// Where several settings cannot be used, the error names the first in
    /// the order of this table.
    pub fn new(
        config: Config,
        objectives: Objectives,
        seed: Seed,
        init: I,
        select: S,
        vary: V,
    ) -> Result<Self, ConfigError> {
        Engine::with_collector(config, objectives, seed, init, select, vary, ())
    }
}

impl<G, I, S, V, C> Engine<G, I, S, V, C>
where
    G: Clone,
    I: Init<G>,
    S: Select,
    V: Vary<G>,
    C: Collect<G>,
{
    /// As [`new`](Engine::new), with a collector that is offered every
    /// evaluated individual, once, in the order of the identifiers.
    ///
    /// The number of parents that the variation needs is read here, once.
    ///
    /// # Errors
    ///
    /// Those of [`new`](Engine::new).
    pub fn with_collector(
        config: Config,
        objectives: Objectives,
        seed: Seed,
        init: I,
        select: S,
        vary: V,
        collector: C,
    ) -> Result<Self, ConfigError> {
        let sizes = config.sizes(vary.parents())?;
        Ok(Engine {
            scheme: config.scheme,
            ties: config.ties,
            sizes,
            population: Ranking::empty(&objectives),
            objectives,
            seed,
            root: RootKey::from_seed(seed),
            init,
            select,
            vary,
            collector,
            pending: Pending::none(),
            kept: None,
            leads: false,
            last: None,
            generation: None,
            next_id: 0,
            broken: None,
        })
    }

    /// The collector, with what it has kept so far.
    pub fn collector(&self) -> &C {
        &self.collector
    }

    /// The number of the generation that the pending batch is of, or that
    /// the next batch will be of. Nothing after the generation with the
    /// largest number.
    fn upcoming(&self) -> Option<u32> {
        match self.generation {
            None => Some(0),
            Some(completed) => completed.checked_add(1),
        }
    }

    /// The batch of the generation `generation`.
    fn prepare(&self, generation: u32) -> Result<Pending<G>, ProtocolError> {
        if self.generation.is_none() {
            let key = self
                .root
                .for_purpose(Purpose::Initialization)
                .derive(u64::from(generation));
            let slots = self.sizes.population.get();
            let mut batch = Vec::with_capacity(slots);
            for slot in 0..slots {
                let mut rng = key.derive(wide(slot)).stream();
                batch.push(self.init.init(&mut rng));
            }
            return Ok(Pending {
                batch,
                lineage: Vec::new(),
                parents: 0,
            });
        }
        let key = self
            .root
            .for_purpose(Purpose::Variation)
            .derive(u64::from(generation));
        let slots = self.sizes.offspring.get();
        let parents = self.sizes.parents.get();
        let mut batch = Vec::with_capacity(slots);
        let mut lineage = Vec::new();
        let mut others: Vec<&G> = Vec::new();
        for slot in 0..slots {
            let mut rng = key.derive(wide(slot)).stream();
            // The first parent, and then the others, one after the other.
            let Some(first) = self.population.choose(&self.select, &mut rng) else {
                return Err(ProtocolError::broken_invariant(SELECTION));
            };
            lineage.push(first.id());
            others.clear();
            for _ in 1..parents {
                let Some(other) = self.population.choose(&self.select, &mut rng) else {
                    return Err(ProtocolError::broken_invariant(SELECTION));
                };
                lineage.push(other.id());
                others.push(other.genotype());
            }
            batch.push(self.vary.vary(first.genotype(), &others, &mut rng));
        }
        Ok(Pending {
            batch,
            lineage,
            parents,
        })
    }

    /// The engine is broken from now on, by the check `check`.
    fn fail(&mut self, check: &'static str) -> ProtocolError {
        let error = ProtocolError::broken_invariant(check);
        self.pending = Pending::none();
        self.broken = Some(error.clone());
        error
    }
}

impl<G, I, S, V, C> Search for Engine<G, I, S, V, C>
where
    G: Clone,
    I: Init<G>,
    S: Select,
    V: Vary<G>,
    C: Collect<G>,
{
    type Genotype = G;

    fn objectives(&self) -> &Objectives {
        &self.objectives
    }

    fn seed(&self) -> Seed {
        self.seed
    }

    fn ask(&mut self) -> &[G] {
        if self.pending.batch.is_empty()
            && self.broken.is_none()
            && let Some(generation) = self.upcoming()
        {
            // The batch is put in place when all of it exists: a part that
            // panics leaves no half of a batch behind.
            match self.prepare(generation) {
                Ok(pending) => self.pending = pending,
                Err(error) => self.broken = Some(error),
            }
        }
        &self.pending.batch
    }

    fn tell(&mut self, evaluations: Vec<Evaluation>) -> Result<GenerationReport, ProtocolError> {
        if let Some(error) = &self.broken {
            return Err(error.clone());
        }
        let Some(generation) = self.upcoming() else {
            return Err(ProtocolError::no_further_generation());
        };
        // Refused here, with nothing changed: a `tell` for which nothing was
        // asked, evaluations of another number than the batch, and a
        // fitness of another width than the objectives.
        let counts = BatchCounts::check(&self.objectives, &self.pending.batch, &evaluations)?;

        let first_id = self.next_id;
        let Some(next_id) = first_id.checked_add(counts.evaluated()) else {
            return Err(self.fail(IDENTIFIERS));
        };

        // From here to the end of this call the engine counts as broken. A
        // collector is code of its author: if it panics, and the caller
        // catches that, no later call offers it these individuals again.
        self.broken = Some(ProtocolError::broken_invariant(COLLECTOR));
        let pending = core::mem::replace(&mut self.pending, Pending::none());
        let Some(born) = pending.individuals(first_id..next_id, generation, evaluations) else {
            return Err(self.fail(LINEAGE));
        };
        for individual in &born {
            self.collector.offer(individual);
        }

        // The next population. The current one is taken apart for it, and
        // nothing of it is dropped before the report exists.
        let current = core::mem::replace(&mut self.population, Ranking::empty(&self.objectives));
        let led = current.first().filter(|_| self.leads).map(Individual::id);
        let (next, mut leaving) = self.scheme.form(
            self.sizes.population,
            &self.objectives,
            self.ties,
            current.into_vec(),
            born,
        );

        // The champion so far, where it is outside the new population: kept
        // apart, or, where it led the population, among those that leave.
        // A champion that stays in the new population is not looked for. It
        // is valid, so the first of the new population is valid, and is the
        // champion itself or ranks before it: the rule below gives that
        // first one either way.
        let left_at = led.and_then(|id| leaving.iter().position(|one| one.id() == id));
        let outside = match led {
            None => self.kept.as_ref(),
            Some(_) => left_at.and_then(|at| leaving.get(at)),
        };
        // The rule of the champion: the first of the new population, if it
        // is valid, and there is no champion yet or it ranks before it.
        let leader = next.first().filter(|first| first.evaluation().is_ok());
        let takes_over = leader.is_some_and(|leader| {
            outside.is_none_or(|champion| {
                let leader = (leader.id(), leader.evaluation());
                let champion = (champion.id(), champion.evaluation());
                rank_order(&self.objectives, self.ties, leader, champion) == Ordering::Less
            })
        });
        let champion = if takes_over { leader } else { outside };
        // Whether the first of the new population is the champion.
        let leads = champion
            .zip(next.first())
            .is_some_and(|(champion, first)| champion.id() == first.id());

        let next_batch = self.sizes.offspring.get();
        let report = match &self.last {
            None => GenerationReport::first(counts, &next, champion, next_batch),
            Some(last) => last.next(counts, &next, champion, next_batch),
        };
        let report = report.and_then(|report| {
            if report.generation() == generation {
                Ok(report)
            } else {
                Err(ProtocolError::broken_invariant(COUNTER))
            }
        });

        match report {
            Ok(report) => {
                if leads {
                    self.kept = None;
                } else if let Some(at) = left_at {
                    self.kept = Some(leaving.swap_remove(at));
                }
                self.leads = leads;
                self.population = next;
                self.last = Some(report.clone());
                self.generation = Some(generation);
                self.next_id = next_id;
                self.broken = None;
                Ok(report)
            }
            Err(error) => {
                // The population of before: every individual that was not
                // born in this call, ranked as it was.
                let mut all = next.into_vec();
                all.append(&mut leaving);
                all.retain(|one| one.id().get() < first_id);
                self.population = Ranking::sort(&self.objectives, self.ties, all);
                self.broken = Some(error.clone());
                Err(error)
            }
        }
    }

    fn population(&self) -> &[Individual<G>] {
        self.population.as_slice()
    }

    fn champion(&self) -> Option<&Individual<G>> {
        if self.leads {
            self.population.first()
        } else {
            self.kept.as_ref()
        }
    }

    fn generation(&self) -> Option<u32> {
        self.generation
    }
}

impl<G, I, S, V, C> fmt::Debug for Engine<G, I, S, V, C> {
    /// The settings and the counters. The parts and the individuals are not
    /// shown: they need not be printable.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Engine")
            .field("scheme", &self.scheme)
            .field("ties", &self.ties)
            .field("sizes", &self.sizes)
            .field("objectives", &self.objectives)
            .field("generation", &self.generation)
            .field("population", &self.population.len())
            .field("pending", &self.pending.batch.len())
            .field("next_id", &self.next_id)
            .field("broken", &self.broken)
            .finish_non_exhaustive()
    }
}
