//! A trial: threads that are started through the builder of the standard
//! library, with a stack of a stated size (RFC 002, "The drivers", "Steps 5
//! and 6 on threads"; "Options, the stop handle and stated answers", the row
//! "The thread"; "Limits", the stack of a worker).
//!
//! **No code of gefe.**

use std::io;
use std::panic::resume_unwind;
use std::thread;

use gefe_core::{Evaluate, Evaluation};

#[cfg(test)]
mod tests;

/// The stack of a worker: the provisional value of `WORKER_STACK`.
pub(crate) const WORKER_STACK: usize = 2 * 1024 * 1024;

/// A stack that no system grants: a quarter of the address space, which is
/// 4 EiB on the three platforms.
pub(crate) const NO_SYSTEM_GRANTS: usize = 1 << (usize::BITS - 2);

/// Runs `work` on one scoped thread with a stack of `stack` bytes, and joins
/// it.
///
/// The handle is joined, and not left to the end of the scope: the end of a
/// scope waits for the closures of its threads, and `join` also waits for
/// the threads to end, with the destructors of their thread-local values.
///
/// A thread that the system refuses is the error. A panic of `work` is passed
/// on with what it carried.
pub(crate) fn on_a_thread<T: Send>(stack: usize, work: impl FnOnce() -> T + Send) -> io::Result<T> {
    thread::scope(|scope| {
        let handle = thread::Builder::new()
            .stack_size(stack)
            .spawn_scoped(scope, work)?;
        match handle.join() {
            Ok(value) => Ok(value),
            Err(payload) => resume_unwind(payload),
        }
    })
}

/// What the thread of the stated answers gives back.
#[derive(Debug, PartialEq)]
pub(crate) enum Stated {
    /// Every answer was met.
    Met,
    /// The first answer that differs: its place, and what came back.
    Differs(usize, Evaluation),
    /// The thread saw a changed floating-point environment, and evaluated
    /// nothing.
    Environment,
}

/// Evaluates the stated answers one after another on one thread, as the
/// driver on threads has to, and compares each as its evaluation comes back.
///
/// The thread gives back a place and an evaluation, and no genotype, so a
/// genotype is asked to be `Sync` and not `Send`: the bounds are those of the
/// signature of `run_parallel` in the RFC.
pub(crate) fn stated_answers<G, E>(
    answers: &[(G, Evaluation)],
    evaluator: &E,
    environment: &(dyn Fn() -> bool + Sync),
) -> io::Result<Stated>
where
    G: Sync,
    E: Evaluate<G> + Sync + ?Sized,
{
    on_a_thread(WORKER_STACK, || {
        if !environment() {
            return Stated::Environment;
        }
        for (place, (candidate, expected)) in answers.iter().enumerate() {
            let returned = evaluator.evaluate(candidate);
            if returned != *expected {
                return Stated::Differs(place, returned);
            }
        }
        Stated::Met
    })
}
