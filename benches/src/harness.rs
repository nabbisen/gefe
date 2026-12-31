//! The harness: a workload is run a fixed number of times after a warm-up,
//! and the median and the spread of the timed runs are reported, as a table
//! and as one line of JSON for each workload.
//!
//! Times are whole nanoseconds. The number of timed runs is odd, so the median
//! is a time that was measured. The spread is the lowest and the highest time.

use std::io::{self, Write};
use std::num::NonZeroU64;
use std::time::Instant;

#[cfg(test)]
mod tests;

/// The runs before the timed ones, which are not measured.
pub const WARM_UP: usize = 3;

/// The timed runs of a workload.
pub const RUNS: usize = 11;

const _: () = assert!(RUNS % 2 == 1);

/// The median and the spread of some times, in nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spread {
    /// The middle time, and of an even number of times the larger of the two
    /// middle ones: no result is rounded in favor of gefe.
    pub median: u128,
    /// The lowest time.
    pub lowest: u128,
    /// The highest time.
    pub highest: u128,
}

/// The median and the spread of `times`, of which there is at least one.
#[must_use]
pub fn spread<const COUNT: usize>(mut times: [u128; COUNT]) -> Spread {
    const { assert!(COUNT > 0) };
    times.sort_unstable();
    Spread {
        median: times[COUNT / 2],
        lowest: times[0],
        highest: times[COUNT - 1],
    }
}

/// Whose code a workload measures. It says which way the time of one
/// operation is rounded, so that no comparison is rounded in favor of gefe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    /// Code of gefe: rounded up.
    Gefe,
    /// Code of the platform, which gefe is compared with: rounded down.
    Platform,
}

/// What the timed runs of one workload gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measurement {
    /// The name of the workload, of ASCII letters, digits, `_` and `-`.
    pub workload: &'static str,
    /// Whose code it measures.
    pub whose: Whose,
    /// The operations of one run.
    pub operations: NonZeroU64,
    /// The median and the spread of the times of a whole run.
    pub spread: Spread,
}

impl Measurement {
    /// The time of one operation in the median run, in picoseconds.
    #[must_use]
    pub fn picoseconds_per_operation(&self) -> u128 {
        let picoseconds = self.spread.median * 1000;
        let operations = u128::from(self.operations.get());
        match self.whose {
            Whose::Gefe => picoseconds.div_ceil(operations),
            Whose::Platform => picoseconds / operations,
        }
    }
}

/// Runs `work` [`WARM_UP`] times, and then [`RUNS`] times under the clock.
///
/// `work` does the whole workload once, and returns the number of operations
/// that it did.
///
/// # Errors
///
/// The first error of `work`, which ends the measurement.
pub fn measure<E>(
    workload: &'static str,
    whose: Whose,
    mut work: impl FnMut() -> Result<NonZeroU64, E>,
) -> Result<Measurement, E> {
    let mut operations = work()?;
    for _ in 1..WARM_UP {
        operations = work()?;
    }
    let mut times = [0; RUNS];
    for time in &mut times {
        let (nanoseconds, done) = timed(&mut work);
        operations = done?;
        *time = nanoseconds;
    }
    Ok(Measurement {
        workload,
        whose,
        operations,
        spread: spread(times),
    })
}

/// A watch on the monotonic clock, for a workload that looks at the clock
/// while it is at work, as a driver does before each evaluation.
#[derive(Debug, Clone, Copy)]
pub struct Watch(Instant);

impl Watch {
    /// A watch that starts now.
    #[must_use]
    pub fn start() -> Watch {
        Watch(now())
    }

    /// The nanoseconds since the watch started. Each call reads the clock.
    #[must_use]
    pub fn nanoseconds(&self) -> u128 {
        now().duration_since(self.0).as_nanos()
    }
}

/// The monotonic clock.
#[expect(
    clippy::disallowed_methods,
    reason = "the one place of the benchmarks that reads the monotonic clock (RFC 001, \"The workspace\")"
)]
fn now() -> Instant {
    Instant::now()
}

/// How long one call of `work` took, in nanoseconds, and what it returned.
fn timed<T>(work: &mut impl FnMut() -> T) -> (u128, T) {
    let watch = Watch::start();
    let done = work();
    (watch.nanoseconds(), done)
}

/// Writes the measurements of one benchmark: a table, and then one line of
/// JSON for each workload.
///
/// # Errors
///
/// The error of a write.
pub fn report(
    out: &mut dyn Write,
    benchmark: &str,
    measurements: &[Measurement],
) -> io::Result<()> {
    writeln!(
        out,
        "benchmark {benchmark}: {WARM_UP} runs to warm up, {RUNS} timed"
    )?;
    writeln!(
        out,
        "{:<24} {:>10} {:>12} {:>12} {:>12} {:>16}",
        "workload", "operations", "median ns", "lowest ns", "highest ns", "ns per operation"
    )?;
    for one in measurements {
        writeln!(
            out,
            "{:<24} {:>10} {:>12} {:>12} {:>12} {:>16}",
            one.workload,
            one.operations,
            one.spread.median,
            one.spread.lowest,
            one.spread.highest,
            decimal(one.picoseconds_per_operation()),
        )?;
    }
    for one in measurements {
        writeln!(
            out,
            "{{\"benchmark\":\"{benchmark}\",\"workload\":\"{}\",\"operations\":{},\
             \"runs\":{RUNS},\"median_ns\":{},\"lowest_ns\":{},\"highest_ns\":{},\
             \"ns_per_operation\":{}}}",
            one.workload,
            one.operations,
            one.spread.median,
            one.spread.lowest,
            one.spread.highest,
            decimal(one.picoseconds_per_operation()),
        )?;
    }
    out.flush()
}

/// Picoseconds as nanoseconds with three decimals.
fn decimal(picoseconds: u128) -> String {
    format!("{}.{:03}", picoseconds / 1000, picoseconds % 1000)
}
