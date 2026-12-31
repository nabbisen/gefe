//! What the walk of the sample costs, where the driver makes it, with a
//! mapping that often has no phenotype (RFC 002, unit 002/01; ADR-0047,
//! point 2).
//!
//! **No code of gefe.** The kernel has neither the seed of a search, nor the
//! purpose of the sample, nor the fault in front of an evaluator yet, so the
//! program carries each itself: the seed 1, a stream of the purpose `Caller`
//! in the place of the one of the sample, and a function that names the fault
//! in front.
//!
//! A candidate has a phenotype where its first value is below the share of the
//! workload: one candidate in 2, in 10, in 100, or none. The mapping is that
//! comparison, so **the figure holds the walk itself and the two looks, and
//! no mapping of a user's.** Before each candidate the walk looks at, it looks
//! at a stop request and reads the clock.
//!
//! One operation is one candidate that was looked at. A timed run makes 1,000
//! walks, so the operations of a run divided by 1,000 are the candidates that
//! one walk looked at on average. The walk of a later batch holds in addition
//! the derivation of the stream of its generation and the draw of the index.
//! The workload `the_two_looks` is the two looks alone, one operation each
//! time both are made.

use std::error::Error;
use std::hint::black_box;
use std::io;
use std::num::{NonZeroU64, NonZeroUsize};
use std::sync::atomic::{AtomicBool, Ordering};

use benches::harness::{Measurement, Watch, Whose, measure, report};
use gefe_core::{Fault, Purpose, Rng, RootKey, Seed};

#[cfg(test)]
#[path = "walk/tests.rs"]
mod tests;

/// The candidates of the first batch that are evaluated a second time: the
/// provisional value of `FIRST_BATCH_CHECKS`.
const FIRST_BATCH_CHECKS: usize = 8;

/// The walks of a timed run.
const WALKS: u32 = 1_000;

/// The values of a genotype.
const VALUES: usize = 10;

/// A time limit that no run reaches, in nanoseconds: an hour.
const LIMIT: u128 = 3_600 * 1_000_000_000;

/// What one walk chose.
#[derive(Debug, PartialEq)]
struct Walked {
    /// The places in the batch of the candidates that were taken.
    chosen: Vec<usize>,
    /// The candidates that were looked at.
    looked: u64,
    /// A stop was seen before the walk ended.
    stopped: bool,
}

/// The walk of the first batch: in its order, the first candidates for which
/// the evaluator is reached, up to [`FIRST_BATCH_CHECKS`].
fn first_batch<G>(
    batch: &[G],
    front: impl Fn(&G) -> Option<Fault>,
    mut may_go_on: impl FnMut() -> bool,
) -> Walked {
    let mut walked = Walked {
        chosen: Vec::new(),
        looked: 0,
        stopped: false,
    };
    for (place, candidate) in batch.iter().enumerate() {
        if walked.chosen.len() == FIRST_BATCH_CHECKS {
            break;
        }
        if !may_go_on() {
            walked.stopped = true;
            break;
        }
        walked.looked += 1;
        if front(candidate).is_none() {
            walked.chosen.push(place);
        }
    }
    walked
}

/// The walk of a later batch: one index is drawn, and the candidate there is
/// taken, or the first after it for which the evaluator is reached, the first
/// of the batch following its last.
fn later_batch<G>(
    batch: &[G],
    stream: &mut Rng,
    front: impl Fn(&G) -> Option<Fault>,
    mut may_go_on: impl FnMut() -> bool,
) -> Walked {
    let mut walked = Walked {
        chosen: Vec::new(),
        looked: 0,
        stopped: false,
    };
    // An empty batch has no draw.
    let Some(length) = NonZeroUsize::new(batch.len()) else {
        return walked;
    };
    let drawn = stream.index(length);
    let from_the_drawn = (drawn..batch.len()).chain(0..drawn);
    for place in from_the_drawn {
        if !may_go_on() {
            walked.stopped = true;
            break;
        }
        walked.looked += 1;
        if batch.get(place).is_some_and(|one| front(one).is_none()) {
            walked.chosen.push(place);
            break;
        }
    }
    walked
}

/// The stream of the sample of a generation.
fn stream_of(generation: u32) -> Rng {
    RootKey::from_seed(Seed(1))
        .for_purpose(Purpose::Caller)
        .derive(u64::from(generation))
        .stream()
}

/// The fault in front of a candidate under a mapping that has a phenotype
/// where the first value is below `share`.
fn front(share: f64) -> impl Fn(&Vec<f64>) -> Option<Fault> {
    move |genotype: &Vec<f64>| {
        let reached = genotype.first().is_some_and(|value| *value < share);
        (!reached).then_some(Fault::Mapping)
    }
}

/// A batch of `size` genotypes with values from 0 up to 1.
fn batch(size: usize) -> Vec<Vec<f64>> {
    let mut rng = RootKey::from_seed(Seed(2))
        .for_purpose(Purpose::Caller)
        .derive(0)
        .stream();
    (0..size)
        .map(|_| (0..VALUES).map(|_| rng.unit()).collect())
        .collect()
}

/// Which walk a workload makes.
#[derive(Debug, Clone, Copy)]
enum Which {
    First,
    Later,
}

/// Makes [`WALKS`] walks, and returns the candidates that they looked at.
fn walks(which: Which, batch: &[Vec<f64>], share: f64) -> Result<NonZeroU64, Box<dyn Error>> {
    let stop = AtomicBool::new(false);
    let watch = Watch::start();
    let may_go_on =
        || !black_box(&stop).load(Ordering::Relaxed) && watch.nanoseconds() < black_box(LIMIT);
    let mut looked = 0;
    for generation in 0..WALKS {
        let walked = match which {
            Which::First => first_batch(black_box(batch), front(share), may_go_on),
            Which::Later => later_batch(
                black_box(batch),
                &mut stream_of(generation),
                front(share),
                may_go_on,
            ),
        };
        looked += black_box(&walked).looked;
    }
    NonZeroU64::new(looked).ok_or_else(|| "no candidate was looked at".into())
}

/// The two looks alone, `WALKS` times `WALKS` times.
fn looks() -> Result<NonZeroU64, Box<dyn Error>> {
    let stop = AtomicBool::new(false);
    let watch = Watch::start();
    let times = u64::from(WALKS) * u64::from(WALKS);
    let mut went_on = 0_u64;
    for _ in 0..times {
        let go =
            !black_box(&stop).load(Ordering::Relaxed) && watch.nanoseconds() < black_box(LIMIT);
        went_on += u64::from(go);
    }
    NonZeroU64::new(black_box(went_on)).ok_or_else(|| "the limit was reached".into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let thousand = batch(1_000);
    let ten_thousand = batch(10_000);
    let workloads = [
        ("first_1000_half", Which::First, &thousand, 0.5),
        ("first_1000_tenth", Which::First, &thousand, 0.1),
        ("first_1000_hundredth", Which::First, &thousand, 0.01),
        ("first_1000_none", Which::First, &thousand, 0.0),
        ("later_1000_half", Which::Later, &thousand, 0.5),
        ("later_1000_tenth", Which::Later, &thousand, 0.1),
        ("later_1000_hundredth", Which::Later, &thousand, 0.01),
        ("later_1000_none", Which::Later, &thousand, 0.0),
        ("later_10000_none", Which::Later, &ten_thousand, 0.0),
    ];
    let mut measurements: Vec<Measurement> = Vec::new();
    measurements.push(measure("the_two_looks", Whose::Gefe, looks)?);
    for (name, which, batch, share) in workloads {
        measurements.push(measure(name, Whose::Gefe, || walks(which, batch, share))?);
    }
    report(&mut io::stdout().lock(), "walk", &measurements)?;
    Ok(())
}
