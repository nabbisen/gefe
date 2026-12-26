//! `sqrt` and `ln` of gefe beside those of the platform, on the same values.
//!
//! Every value goes through `black_box` before the function and after it, so
//! that the compiler computes each by itself, and no two at once.

use std::error::Error;
use std::hint::black_box;
use std::io;
use std::num::NonZeroU64;

use benches::harness::{Measurement, Whose, measure, report};
use benches::platform;
use gefe_core::{Purpose, RootKey, Seed};

/// The values, and the times that each run goes through them.
const VALUES: usize = 4096;
const PASSES: usize = 256;
const OPERATIONS: NonZeroU64 = NonZeroU64::new((VALUES * PASSES) as u64).unwrap();

/// A function of one value.
type Function = fn(f64) -> f64;

/// Each workload: its name, whose code it is, and the function that it runs.
const WORKLOADS: [(&str, Whose, Function); 4] = [
    ("sqrt", Whose::Gefe, gefe_math::sqrt),
    ("sqrt_of_the_platform", Whose::Platform, platform::sqrt),
    ("ln", Whose::Gefe, gefe_math::ln),
    ("ln_of_the_platform", Whose::Platform, platform::ln),
];

#[cfg(test)]
#[path = "math/tests.rs"]
mod tests;

fn main() -> Result<(), Box<dyn Error>> {
    // Positive and finite: above 0 and at most 1,000.
    let mut rng = RootKey::from_seed(Seed(1))
        .for_purpose(Purpose::Caller)
        .derive(0)
        .stream();
    let values: Vec<f64> = (0..VALUES).map(|_| (1.0 - rng.unit()) * 1000.0).collect();
    let mut measurements: Vec<Measurement> = Vec::new();
    for (name, whose, function) in WORKLOADS {
        measurements.push(measure(name, whose, || {
            for _ in 0..PASSES {
                for &value in &values {
                    black_box(function(black_box(value)));
                }
            }
            Ok::<_, Box<dyn Error>>(OPERATIONS)
        })?);
    }
    report(&mut io::stdout().lock(), "math", &measurements)?;
    Ok(())
}
