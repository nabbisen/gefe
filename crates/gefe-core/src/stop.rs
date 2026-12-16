//! How a run ends.

#[cfg(test)]
mod tests;

/// Why a run ended.
///
/// A limit of the run was met, or the code that drives the search ended it.
/// The reason is part of every result.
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
    /// `target_reached`, `generation_limit`, `evaluation_limit`,
    /// `stagnation`, `cancelled` or `time_limit`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            StopReason::TargetReached => "target_reached",
            StopReason::GenerationLimit => "generation_limit",
            StopReason::EvaluationLimit => "evaluation_limit",
            StopReason::Stagnation => "stagnation",
            StopReason::Cancelled => "cancelled",
            StopReason::TimeLimit => "time_limit",
        }
    }
}

/// Whether a run came to an end of its own, or was ended.
///
/// A run that ends with an error has neither status: it has no result.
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
    /// The run met a limit that is part of its definition: a target, a
    /// number of generations or of evaluations, or stagnation. A run with
    /// the same definition ends at the same generation.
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
