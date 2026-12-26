//! The generator: 64-bit draws, and bounded draws below 1,000.

use std::error::Error;
use std::hint::black_box;
use std::io;
use std::num::NonZeroU64;

use benches::harness::{Whose, measure, report};
use gefe_core::{Purpose, RootKey, Seed};

/// The draws of one run.
const DRAWS: NonZeroU64 = NonZeroU64::new(10_000_000).unwrap();
/// The bound of the bounded draws.
const BOUND: NonZeroU64 = NonZeroU64::new(1_000).unwrap();

fn main() -> Result<(), Box<dyn Error>> {
    let key = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller);
    let mut rng = key.derive(0).stream();
    let draws = measure("next_u64", Whose::Gefe, || {
        let mut sum = 0_u64;
        for _ in 0..DRAWS.get() {
            sum = sum.wrapping_add(rng.next_u64());
        }
        black_box(sum);
        Ok::<_, Box<dyn Error>>(DRAWS)
    })?;
    let mut rng = key.derive(1).stream();
    let bounded = measure("below_1000", Whose::Gefe, || {
        let mut sum = 0_u64;
        for _ in 0..DRAWS.get() {
            sum = sum.wrapping_add(rng.below(black_box(BOUND)));
        }
        black_box(sum);
        Ok::<_, Box<dyn Error>>(DRAWS)
    })?;
    report(&mut io::stdout().lock(), "rng", &[draws, bounded])?;
    Ok(())
}
