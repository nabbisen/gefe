//! How a run ends.

#[cfg(test)]
mod tests;

/// Why a run ended.
///
/// A limit of the run was met, the search had no further generation, or the
/// code that drives the search ended it. The reason is part of every result.
///
/// A later version of gefe can add a reason, so code that reads one has an
/// arm for the reasons that it does not know.
///
/// # Examples
///
/// ```
/// use gefe_core::StopReason;
///
/// assert_eq!(StopReason::GenerationLimit.as_str(), "generation_limit");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StopReason {
    /// The champion reached the target value of the first objective.
    TargetReached,
    /// The search had no further generation: it ended by a plan of its
    /// own, or completed the generation with the largest number. No larger
    /// limit lets such a run go on.
    SearchEnded,
    /// The last generation that the run allows was completed.
    GenerationLimit,
    /// A further generation would pass the number of evaluations that the
    /// run allows.
    EvaluationLimit,
    /// The champion has not improved for as many generations as the run
    /// allows.
    Stagnation,
    /// The run was cancelled from outside.
    Cancelled,
    /// The time that the run allows has passed.
    TimeLimit,
}

impl StopReason {
    /// The identifier of the reason, as files and summaries write it:
    /// `target_reached`, `search_ended`, `generation_limit`,
    /// `evaluation_limit`, `stagnation`, `cancelled` or `time_limit`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            StopReason::TargetReached => "target_reached",
            StopReason::SearchEnded => "search_ended",
            StopReason::GenerationLimit => "generation_limit",
            StopReason::EvaluationLimit => "evaluation_limit",
            StopReason::Stagnation => "stagnation",
            StopReason::Cancelled => "cancelled",
            StopReason::TimeLimit => "time_limit",
        }
    }

    /// The status of a run that ended for this reason.
    ///
    /// A run that ended by itself is completed: it met a limit of its
    /// definition, which is a target, a number of generations or of
    /// evaluations, or stagnation, or its search had no further generation.
    /// A run that was cancelled, or whose time ran out, is stopped. The
    /// status follows from the reason, so take it from here and never state
    /// the two apart.
    ///
    /// # Examples
    ///
    /// ```
    /// use gefe_core::{Status, StopReason};
    ///
    /// assert_eq!(StopReason::TargetReached.status(), Status::Completed);
    /// assert_eq!(StopReason::TimeLimit.status(), Status::Stopped);
    /// ```
    #[must_use]
    pub fn status(self) -> Status {
        match self {
            StopReason::TargetReached
            | StopReason::SearchEnded
            | StopReason::GenerationLimit
            | StopReason::EvaluationLimit
            | StopReason::Stagnation => Status::Completed,
            StopReason::Cancelled | StopReason::TimeLimit => Status::Stopped,
        }
    }
}

/// Whether a run came to an end of its own, or was ended.
///
/// A run that ends with an error has neither status: it has no result.
/// The status of a run follows from the reason for which it ended:
/// [`StopReason::status`] gives it.
///
/// # Examples
///
/// ```
/// use gefe_core::Status;
///
/// assert_eq!(Status::Completed.as_str(), "completed");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    /// The run ended by itself: it met a limit that is part of its
    /// definition, which is a target, a number of generations or of
    /// evaluations, or stagnation, or its search had no further generation.
    /// A run with the same definition ends at the same generation.
    Completed,
    /// The run was ended from outside: it was cancelled, or its time ran
    /// out. A run with the same definition can get further.
    Stopped,
}

impl Status {
    /// The identifier of the status, as files and summaries write it:
    /// `completed` or `stopped`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Completed => "completed",
            Status::Stopped => "stopped",
        }
    }
}
