//! The loop with which the joint tests drive a search under limits.
//!
//! **It is no driver of gefe.** M1 has none that applies limits: the drivers
//! come with M2. This loop does what the Core Model asks of one, and nothing
//! more: it makes no check evaluation, keeps no record, and reads no clock.

use gefe_core::{ConfigError, Evaluate, GenerationReport, ProtocolError, Search, StopReason, step};
use gefe_engine::Limits;

#[cfg(test)]
mod tests;

/// What a run gave: the report of each generation, in order, and why it
/// ended.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Run {
    pub(crate) reports: Vec<GenerationReport>,
    pub(crate) reason: StopReason,
}

/// Why a run could not go on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum RunError {
    /// The limits and the search do not fit, found before anything is
    /// evaluated.
    Config(ConfigError),
    /// A call of the protocol was refused.
    Protocol(ProtocolError),
}

/// Drives `search` with `evaluator` until `limits` or the search end it.
///
/// Before the first batch it calls [`Limits::check_first_batch`], and after
/// each report [`Limits::check`].
pub(crate) fn run<S, E>(search: &mut S, evaluator: &E, limits: &Limits) -> Result<Run, RunError>
where
    S: Search + ?Sized,
    E: Evaluate<S::Genotype> + ?Sized,
{
    limits.check_first_batch(search).map_err(RunError::Config)?;
    let mut reports = Vec::new();
    loop {
        let report = step(search, evaluator).map_err(RunError::Protocol)?;
        let ended = limits.check(&report);
        reports.push(report);
        if let Some(reason) = ended {
            return Ok(Run { reports, reason });
        }
    }
}
