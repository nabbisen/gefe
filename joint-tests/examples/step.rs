//! A search that is driven by hand, one generation at a time, with `step`.
//!
//! The problem is bit counting: find a string of 32 bits in which as many as
//! possible are set. Run it from the root of the repository with
//!
//! ```text
//! cargo run -p joint-tests --example step
//! ```
//!
//! It writes one line for each generation, and why the run stopped.

use std::error::Error;
use std::io::{self, Write};

use gefe_core::{Evaluate, Probability, Seed, Ties, maximize, step};
use gefe_engine::{Config, Cross, Engine, Limits, Scheme, Tournament};
use gefe_ga::{BitSpace, UniformCrossover};

/// Runs the search and writes what happens to `out`.
///
/// A write that fails is returned as it is. So is anything else that goes
/// wrong, such as a setting that the library refuses.
fn search(out: &mut dyn Write) -> Result<(), Box<dyn Error>> {
    // The search space says what a candidate is: here a string of 32 bits.
    let space = BitSpace::new(32)?;

    // The evaluator says how good a candidate is, and states its objective:
    // here the number of set bits, to be maximized. The same candidate has to
    // get the same value every time.
    let evaluator =
        maximize(|bits: &Vec<bool>| bits.iter().map(|&bit| f64::from(u8::from(bit))).sum());

    // The seed fixes every random draw of the run. The same seed, with the
    // same version of gefe and the same settings, gives the same run on every
    // platform. Another seed gives another run.
    let seed = Seed(1);

    // The engine keeps a population of 40. In each generation the best two
    // stay, and 38 new candidates, the offspring, take the other places.
    let config = Config::new(40, Scheme::Generational { elites: 2 }, Ties::Older);
    let mut engine = Engine::new(
        config,
        evaluator.objectives(),
        seed,
        // Makes the candidates of the first generation: random bit strings.
        space.initializer(),
        // Chooses a parent: the best of three candidates drawn at random.
        Tournament::new(3)?,
        // Makes a child from two parents: it takes each bit from one or the
        // other, and then inverts each with a chance of 1/32.
        Cross::new(
            UniformCrossover,
            Probability::new(0.9)?,
            space.flip(Probability::new(1.0 / 32.0)?),
        ),
    )?;

    // The limits say when a run ends: as soon as all 32 bits are set, and
    // after generation 50 at the latest. The first batch is checked against
    // them before anything is evaluated.
    let limits = Limits::through_generation(50).target(32.0)?;
    limits.check_first_batch(&mut engine)?;

    loop {
        // One step: the engine asks for a batch of candidates, the evaluator
        // scores them, and the engine forms the next population from them.
        // The report says what the generation was: its number, counting from
        // 0, how many candidates have been evaluated so far, how many of the
        // batch were valid, how good the population is, from the best to the
        // worst, and the champion.
        let report = step(&mut engine, &evaluator)?;
        // The champion is the best candidate of the run so far.
        let champion = report.champion().map_or_else(
            || "none".to_owned(),
            |champion| champion.value().to_string(),
        );
        writeln!(
            out,
            "generation {}: {} evaluations so far, best {champion}",
            report.generation(),
            report.evaluations(),
        )?;
        // The limits read the report, and give the reason once one holds.
        if let Some(reason) = limits.check(&report) {
            writeln!(out, "stopped: {}", reason.as_str())?;
            out.flush()?;
            return Ok(());
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    search(&mut io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use std::io::{self, ErrorKind, Write};

    use super::search;

    // trace: VER-09 DOC-03
    #[test]
    fn the_example_writes_a_line_for_each_generation_and_why_it_stopped() {
        let mut written = Vec::new();
        search(&mut written).unwrap();
        let text = String::from_utf8(written).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let (stop, generations) = lines.split_last().unwrap();
        assert!(!generations.is_empty());
        for (generation, line) in generations.iter().enumerate() {
            // 40 candidates in generation 0, and 38 in each one after it.
            let evaluations = 40 + 38 * generation;
            let start = format!("generation {generation}: {evaluations} evaluations so far, best ");
            assert!(line.starts_with(&start), "{line}");
        }
        assert!(generations.last().unwrap().ends_with("best 32"));
        assert_eq!(*stop, "stopped: target_reached");
    }

    /// A handle that takes `room` bytes, and fails to write any more, or to
    /// flush where `flushes` is false.
    struct Failing {
        room: usize,
        flushes: bool,
    }

    impl Write for Failing {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if bytes.len() > self.room {
                return Err(ErrorKind::BrokenPipe.into());
            }
            self.room -= bytes.len();
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            if self.flushes {
                Ok(())
            } else {
                Err(ErrorKind::BrokenPipe.into())
            }
        }
    }

    /// A handle whose first write fails, and that takes every later one.
    #[derive(Default)]
    struct FailsOnce {
        failed: bool,
    }

    impl Write for FailsOnce {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.failed {
                return Ok(bytes.len());
            }
            self.failed = true;
            Err(ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    // A write that fails ends the run, also where a later one would succeed.
    // trace: VER-09
    #[test]
    fn a_write_that_fails_is_given_back_at_once() {
        let error = search(&mut FailsOnce::default()).unwrap_err();
        let error = error.downcast_ref::<io::Error>().unwrap();
        assert_eq!(error.kind(), ErrorKind::BrokenPipe);
    }

    // trace: VER-09
    #[test]
    fn a_write_that_fails_is_given_back() {
        let mut whole = Vec::new();
        search(&mut whole).unwrap();
        let text = String::from_utf8(whole).unwrap();
        let lines = text.len() - "stopped: target_reached\n".len();
        // From the first line, at the line of the stop, and at the flush.
        for (room, flushes) in [(0, true), (lines, true), (text.len(), false)] {
            let error = search(&mut Failing { room, flushes }).unwrap_err();
            let error = error.downcast_ref::<io::Error>().unwrap();
            assert_eq!(error.kind(), ErrorKind::BrokenPipe, "{room} {flushes}");
        }
    }
}
