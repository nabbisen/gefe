//! What starting the threads of a batch costs (RFC 002, unit 002/01).
//!
//! **No code of gefe.** A driver starts the threads of a batch for that
//! batch, through the builder of the standard library with the stack of a
//! worker, 2 MiB, and joins them before the batch is told. The program does
//! that with threads that have no work: each checks the floating-point
//! environment, as a worker does before its first item, and returns. Each
//! handle is joined.
//!
//! **One operation is one batch:** the start and the join of all its threads,
//! in a scope of its own. The name of a workload says how many threads a
//! batch starts. A workload of many threads makes fewer batches, so that a
//! run stays short. The thread of the stated answers costs what `threads_1`
//! measures.

use std::error::Error;
use std::hint::black_box;
use std::io;
use std::num::NonZeroU64;
use std::thread;

use benches::harness::{Measurement, Whose, measure, report};

#[cfg(test)]
#[path = "thread_start/tests.rs"]
mod tests;

/// The stack of a worker: the provisional value of `WORKER_STACK`.
const WORKER_STACK: usize = 2 * 1024 * 1024;

/// Starts `threads` threads, joins them, and returns how many of them saw the
/// default environment.
fn one_batch(threads: usize) -> io::Result<usize> {
    thread::scope(|scope| {
        let mut handles = Vec::with_capacity(threads);
        for _ in 0..threads {
            handles.push(
                thread::Builder::new()
                    .stack_size(WORKER_STACK)
                    .spawn_scoped(scope, gefe_math::float_environment_is_default)?,
            );
        }
        let mut default = 0;
        for handle in handles {
            let saw = handle
                .join()
                .map_err(|_| io::Error::other("a thread panicked"))?;
            default += usize::from(saw);
        }
        Ok(default)
    })
}

/// Makes `batches` batches of `threads` threads, and returns their number.
fn batches(threads: usize, batches: u64) -> Result<NonZeroU64, Box<dyn Error>> {
    for _ in 0..batches {
        if one_batch(black_box(threads))? != threads {
            return Err("a thread saw another floating-point environment".into());
        }
    }
    NonZeroU64::new(batches).ok_or_else(|| "no batch was made".into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let workloads = [
        ("threads_1", 1, 500),
        ("threads_2", 2, 500),
        ("threads_4", 4, 250),
        ("threads_8", 8, 125),
        ("threads_16", 16, 60),
        ("threads_32", 32, 30),
        ("threads_128", 128, 8),
        ("threads_1024", 1024, 1),
    ];
    let mut measurements: Vec<Measurement> = Vec::new();
    for (name, threads, count) in workloads {
        measurements.push(measure(name, Whose::Gefe, || batches(threads, count))?);
    }
    report(&mut io::stdout().lock(), "thread_start", &measurements)?;
    Ok(())
}
