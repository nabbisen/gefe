//! The limits that a run counts.

use core::num::{NonZeroU32, NonZeroU64};

use gefe_core::{ChampionSummary, ConfigError, Direction, GenerationReport, Search, StopReason};

use crate::wide;

#[cfg(test)]
mod tests;

/// The limits of a run that are counted: a last generation, and optionally
/// a number of evaluations, a number of generations without improvement,
/// and a target value.
///
/// The limits are checked against one report: [`check`](Limits::check)
/// gives the reason for which a run ends after the generation of that
/// report, if a limit holds, or if the search has no further generation.
///
/// | Limit | Set by | Holds when |
/// |---|---|---|
/// | Target | [`target`](Limits::target) | The value of the champion in the first objective is at the target, or better in the direction of that objective |
/// | The search ended | Nothing: it is no limit of the caller's | The report gives a [next batch](GenerationReport::next_batch) of 0: the search completed the generation with the largest number, or ended by a plan of its own |
/// | Generations | [`through_generation`](Limits::through_generation) | The number of the generation has reached the limit |
/// | Evaluations | [`evaluations`](Limits::evaluations) | The evaluations so far plus the next batch would exceed the limit |
/// | Stagnation | [`stagnation`](Limits::stagnation) | The champion has not improved for the set number of generations |
///
/// Where several hold, the reason is the first in this order.
///
/// # The generation limit is the number of a generation
///
/// It is not a count of generations. Generation 0 is the initial
/// population, so `through_generation(12)` lets a run complete the
/// generations 0 to 12, which are thirteen. It is also the number of rounds
/// of variation that the run may complete: twelve.
///
/// # Examples
///
/// ```
/// use gefe_engine::Limits;
///
/// // The run may complete generation 12, and may evaluate 1,000 candidates.
/// let limits = Limits::through_generation(12).evaluations(1_000)?;
/// assert_eq!(limits.generation_limit(), 12);
/// assert_eq!(limits.evaluation_limit(), Some(1_000));
/// assert_eq!(limits.stagnation_limit(), None);
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
///
/// A loop that drives a search under limits is the example of
/// [`Engine`](crate::Engine).
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct Limits {
    generation: u32,
    evaluations: Option<NonZeroU64>,
    stagnation: Option<NonZeroU32>,
    target: Option<f64>,
}

impl Limits {
    /// Limits with the number of the last generation that the run may
    /// complete, and no other limit.
    ///
    /// The number of a generation, and not a count: with 0, the run
    /// completes the initial population and ends. Every number can be
    /// stated: the largest, 4,294,967,295, is the number of the last
    /// generation that a search has. A run that completes that one ends
    /// with [`StopReason::SearchEnded`], which comes before this limit in
    /// the order of the reasons.
    pub fn through_generation(last: u32) -> Limits {
        Limits {
            generation: last,
            evaluations: None,
            stagnation: None,
            target: None,
        }
    }

    /// With a limit on the number of evaluations of the run. A run ends
    /// before a batch that would pass it. So the evaluations of a run never
    /// exceed it, in a run that calls
    /// [`check_first_batch`](Limits::check_first_batch) before its first
    /// batch is evaluated, calls [`check`](Limits::check) after each report,
    /// and evaluates the batch that its search asked for, with a search
    /// that asks for the batch that its report announced, as the engine
    /// does. A loop that leaves the first of these out evaluates the whole
    /// first batch, whatever the limit is.
    ///
    /// # Errors
    ///
    /// [`ConfigError::Zero`] with the field `evaluations` for a limit of
    /// zero.
    pub fn evaluations(self, limit: u64) -> Result<Limits, ConfigError> {
        let Some(limit) = NonZeroU64::new(limit) else {
            return Err(ConfigError::zero("evaluations"));
        };
        Ok(Limits {
            evaluations: Some(limit),
            ..self
        })
    }

    /// With a limit on stagnation: the run ends when the fitness of the
    /// champion has not improved for `generations` generations. Generations
    /// without a champion count: a run in which no candidate was valid yet
    /// stagnates from its first generation.
    ///
    /// # Errors
    ///
    /// [`ConfigError::Zero`] with the field `stagnation` for zero
    /// generations.
    pub fn stagnation(self, generations: u32) -> Result<Limits, ConfigError> {
        let Some(generations) = NonZeroU32::new(generations) else {
            return Err(ConfigError::zero("stagnation"));
        };
        Ok(Limits {
            stagnation: Some(generations),
            ..self
        })
    }

    /// With a target: the run ends when the value of the champion in the
    /// first objective is at `value`, or better in the direction of that
    /// objective.
    ///
    /// # Errors
    ///
    /// [`ConfigError::NotFinite`] with the field `target` for a value that
    /// is not a finite number.
    pub fn target(self, value: f64) -> Result<Limits, ConfigError> {
        if !value.is_finite() {
            return Err(ConfigError::not_finite("target"));
        }
        Ok(Limits {
            target: Some(value),
            ..self
        })
    }

    /// The number of the last generation that the run may complete.
    #[must_use]
    pub fn generation_limit(&self) -> u32 {
        self.generation
    }

    /// The limit on the number of evaluations, if one is set.
    #[must_use]
    pub fn evaluation_limit(&self) -> Option<u64> {
        self.evaluations.map(NonZeroU64::get)
    }

    /// The limit on stagnation, in generations, if one is set.
    #[must_use]
    pub fn stagnation_limit(&self) -> Option<u32> {
        self.stagnation.map(NonZeroU32::get)
    }

    /// The target value of the first objective, if one is set.
    #[must_use]
    pub fn target_value(&self) -> Option<f64> {
        self.target
    }

    /// Refuses a search whose first batch is larger than the evaluation
    /// limit.
    ///
    /// Call it before the first batch is evaluated: before there is a
    /// report, [`check`](Limits::check) has nothing to read. It asks the
    /// search for its pending batch, which changes nothing that can be
    /// observed, because a search returns the same batch when it is asked
    /// again.
    ///
    /// It compares the pending batch with the whole limit, and knows nothing
    /// of evaluations before it. So it is the check of the first batch
    /// alone: for a later one, `check` is what counts the evaluations so
    /// far.
    ///
    /// # Errors
    ///
    /// [`ConfigError::Conflict`] with the field `evaluations`, with
    /// `batch`, if the batch has more candidates than the evaluation limit
    /// allows.
    pub fn check_first_batch<S: Search + ?Sized>(&self, search: &mut S) -> Result<(), ConfigError> {
        let batch = wide(search.ask().len());
        match self.evaluations {
            Some(limit) if batch > limit.get() => {
                Err(ConfigError::conflict("evaluations", "batch"))
            }
            _ => Ok(()),
        }
    }

    /// The reason for which the run ends after the generation of `last`, if
    /// a limit holds or the search has no further generation, and nothing
    /// if the run goes on.
    ///
    /// After a report with a [next batch](GenerationReport::next_batch) of
    /// 0 it always gives a reason: [`StopReason::SearchEnded`], or
    /// [`StopReason::TargetReached`] where the target holds too. A loop
    /// that ends when `check` gives a reason never asks a search that has
    /// nothing more to ask for.
    ///
    /// It reads one report and nothing else: the size of the next batch and
    /// the direction of the first objective are in the report. So the same
    /// report gives the same answer, whatever was called before, and a run
    /// that is repeated under the same limits ends at the same generation.
    #[must_use]
    pub fn check(&self, last: &GenerationReport) -> Option<StopReason> {
        self.decide(&Seen {
            direction: last.direction(),
            champion: last.champion().map(ChampionSummary::value),
            generation: last.generation(),
            evaluations: last.evaluations(),
            next_batch: last.next_batch(),
            stagnant: last.stagnant(),
        })
    }

    /// What `check` decides, from the numbers of a report.
    fn decide(&self, seen: &Seen) -> Option<StopReason> {
        if let (Some(target), Some(value)) = (self.target, seen.champion)
            && reached(seen.direction, value, target)
        {
            return Some(StopReason::TargetReached);
        }
        if seen.next_batch == 0 {
            return Some(StopReason::SearchEnded);
        }
        if seen.generation >= self.generation {
            return Some(StopReason::GenerationLimit);
        }
        if let Some(limit) = self.evaluations {
            // A sum that leaves the range of 64 bits is above every limit.
            let with_the_next = seen.evaluations.checked_add(seen.next_batch);
            if with_the_next.is_none_or(|sum| sum > limit.get()) {
                return Some(StopReason::EvaluationLimit);
            }
        }
        if let Some(limit) = self.stagnation
            && seen.stagnant >= limit.get()
        {
            return Some(StopReason::Stagnation);
        }
        None
    }
}

/// What the limits read of a report.
#[derive(Debug, Clone, Copy)]
struct Seen {
    /// The direction of the first objective.
    direction: Direction,
    /// The value of the champion in the first objective, if there is one.
    champion: Option<f64>,
    generation: u32,
    evaluations: u64,
    next_batch: u64,
    stagnant: u32,
}

/// Whether `value` is at the target, or better in the direction. Both are
/// finite numbers.
fn reached(direction: Direction, value: f64, target: f64) -> bool {
    match direction {
        Direction::Minimize => value <= target,
        Direction::Maximize => value >= target,
    }
}
