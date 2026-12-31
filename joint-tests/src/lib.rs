//! Joint tests of gefe.
//!
//! `gefe-engine` and `gefe-ga` may not depend on each other, also not for
//! tests (ADR-0002). What needs both lives here. Nothing depends on this
//! package, and it is not published.
//!
//! | Module | What it holds |
//! |---|---|
//! | `driver` | The loop with which the tests drive a search under limits |
//! | `problems` | Bit counting and the quadratic problem, whose optima are known |
//! | `known_optima` | Each scheme finds each optimum |
//! | `definitions` | The runs that are pinned |
//! | `written` | A champion and a report as text |
//! | `pinned` | Each pinned run against its file under `pinned/` |
//! | `determinism` | A run gives the same however it is driven |
//! | `fresh_pass` | The marker of the pass with fresh seeds |
//! | `trial` | Trials of the design of the drivers, which are no code of gefe |
//!
//! The example `step`, under `examples/`, drives a search by hand. The program
//! `stress`, under `src/bin/`, is the stress runs of the ceilings.

#[cfg(test)]
mod definitions;
#[cfg(test)]
mod determinism;
#[cfg(test)]
mod driver;
#[cfg(test)]
mod fresh_pass;
#[cfg(test)]
mod known_optima;
#[cfg(test)]
mod pinned;
#[cfg(test)]
mod problems;
#[cfg(test)]
mod trial;
#[cfg(test)]
mod written;
