//! A trial: one batch on several threads (RFC 002, "The drivers", "Steps 5
//! and 6 on threads" and "Step 7, when a batch does not end as usual").
//!
//! **No code of gefe.** The sample is given to the trial as the places of
//! its candidates in the batch: the walk that chooses it is measured in the
//! package of benchmarks. The trial compares no second answer with its
//! first, and reads no clock.

use std::any::Any;
use std::io;
use std::iter;
use std::num::NonZeroUsize;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, ScopedJoinHandle, ThreadId};

use gefe_core::{Evaluate, Evaluation};

use super::spawn::WORKER_STACK;

#[cfg(test)]
mod tests;

/// Who makes the two evaluations of a candidate of the sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arrangement {
    /// The table of the RFC: with `w` workers, the first evaluation of the
    /// candidate at place `j` of the sample belongs to worker `j mod w`, and
    /// its second to worker `(j + 1) mod w`.
    Turns,
    /// The plainer one: the first worker makes every first evaluation of the
    /// sample, and the second worker every second one. With one worker, that
    /// one makes both.
    TwoWorkers,
}

/// Which evaluation of which candidate an item of a batch is. The order is
/// that by which a panic is chosen: the first evaluations in the order of
/// the batch, and then the second ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Item {
    pub(crate) second: bool,
    pub(crate) index: usize,
}

/// One evaluation, with who made it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Made {
    pub(crate) evaluation: Evaluation,
    pub(crate) worker: usize,
    pub(crate) thread: ThreadId,
}

/// What a batch ended as, where no panic was met.
#[derive(Debug)]
pub(crate) enum Ended {
    /// Every item was evaluated: the first evaluations in the order of the
    /// batch, and the second ones in the order of the sample.
    Whole { first: Vec<Made>, second: Vec<Made> },
    /// The system refused a thread.
    Refused(io::Error),
    /// A worker saw a changed floating-point environment.
    Environment,
    /// The stop request cut the batch short.
    CutShort,
}

/// What the driver gives its workers beside the batch. A test changes what
/// it has to see.
#[derive(Clone, Copy)]
pub(crate) struct Setup<'a> {
    /// The stop request of the caller. A driver reads it, and never sets it.
    pub(crate) stop: &'a AtomicBool,
    /// The flag of the driver's own.
    pub(crate) raised: &'a AtomicBool,
    /// The stack that is asked for, for the worker of a number.
    pub(crate) stack: &'a (dyn Fn(usize) -> usize + Sync),
    /// The check of the floating-point environment, on the worker of a
    /// number.
    pub(crate) environment: &'a (dyn Fn(usize) -> bool + Sync),
}

/// The stack of every worker.
pub(crate) fn worker_stack(_worker: usize) -> usize {
    WORKER_STACK
}

/// The real check of the environment, on every worker.
pub(crate) fn real_check(_worker: usize) -> bool {
    gefe_math::float_environment_is_default()
}

/// What one worker did.
struct Worked {
    made: Vec<(Item, Made)>,
    changed: bool,
    panicked: Option<(Item, Box<dyn Any + Send>)>,
}

/// What every worker of a batch reads.
struct Shared<'a, G, E: ?Sized> {
    batch: &'a [G],
    evaluator: &'a E,
    /// The candidates that are not in the sample.
    others: &'a [usize],
    /// The next of them that no worker has taken.
    next: &'a AtomicUsize,
    setup: Setup<'a>,
}

fn work<G, E>(number: usize, own: Vec<Item>, shared: &Shared<'_, G, E>) -> Worked
where
    E: Evaluate<G> + ?Sized,
{
    let mut worked = Worked {
        made: Vec::new(),
        changed: false,
        panicked: None,
    };
    let setup = shared.setup;
    if !(setup.environment)(number) {
        // Nothing is published through the flag, so no ordering is asked of
        // it: what the workers made reaches the driver with their join.
        setup.raised.store(true, Ordering::Relaxed);
        worked.changed = true;
        // No item is started: the flag is looked at before the first.
    }
    let taken = iter::from_fn(|| {
        let at = shared.next.fetch_add(1, Ordering::Relaxed);
        shared.others.get(at).map(|&index| Item {
            second: false,
            index,
        })
    });
    for item in own.into_iter().chain(taken) {
        if setup.stop.load(Ordering::Relaxed) || setup.raised.load(Ordering::Relaxed) {
            break;
        }
        let Some(candidate) = shared.batch.get(item.index) else {
            break;
        };
        // Caught here, and not by the join, so that the item of a panic is
        // known.
        match catch_unwind(AssertUnwindSafe(|| shared.evaluator.evaluate(candidate))) {
            Ok(evaluation) => worked.made.push((
                item,
                Made {
                    evaluation,
                    worker: number,
                    thread: thread::current().id(),
                },
            )),
            Err(payload) => {
                setup.raised.store(true, Ordering::Relaxed);
                worked.panicked = Some((item, payload));
                break;
            }
        }
    }
    worked
}

/// The items that belong to a worker: the first evaluations of the sample
/// that are its own, and then the second ones.
fn own_items(
    sample: &[usize],
    arrangement: Arrangement,
    worker: usize,
    workers: usize,
) -> Vec<Item> {
    let belongs = |place: usize, second: bool| match arrangement {
        Arrangement::Turns => (place + usize::from(second)) % workers == worker,
        Arrangement::TwoWorkers => usize::from(second) % workers == worker,
    };
    [false, true]
        .into_iter()
        .flat_map(|second| {
            sample
                .iter()
                .enumerate()
                .filter(move |&(place, _)| belongs(place, second))
                .map(move |(_, &index)| Item { second, index })
        })
        .collect()
}

/// Evaluates a batch, and the sample of it a second time, on `threads`
/// threads, or on as many as the batch has items where that is fewer.
///
/// # Panics
///
/// With the panic of the evaluator, after every worker is joined: that of
/// the item which comes first, where several workers met one.
pub(crate) fn on_threads<G, E>(
    batch: &[G],
    sample: &[usize],
    evaluator: &E,
    threads: NonZeroUsize,
    arrangement: Arrangement,
    setup: Setup<'_>,
) -> Ended
where
    G: Sync,
    E: Evaluate<G> + Sync + ?Sized,
{
    let items = batch.len() + sample.len();
    let workers = threads.get().min(items);
    let others: Vec<usize> = (0..batch.len())
        .filter(|index| !sample.contains(index))
        .collect();
    let next = AtomicUsize::new(0);
    let shared = Shared {
        batch,
        evaluator,
        others: &others,
        next: &next,
        setup,
    };
    let shared = &shared;
    let (worked, refused) = thread::scope(|scope| {
        let mut handles: Vec<ScopedJoinHandle<'_, Worked>> = Vec::new();
        let mut refused = None;
        for number in 0..workers {
            let own = own_items(sample, arrangement, number, workers);
            let started = thread::Builder::new()
                .stack_size((setup.stack)(number))
                .spawn_scoped(scope, move || work(number, own, shared));
            match started {
                Ok(handle) => handles.push(handle),
                Err(error) => {
                    setup.raised.store(true, Ordering::Relaxed);
                    refused = Some(error);
                    break;
                }
            }
        }
        let worked: Vec<Worked> = handles
            .into_iter()
            .map(|handle| match handle.join() {
                Ok(worked) => worked,
                Err(payload) => resume_unwind(payload),
            })
            .collect();
        (worked, refused)
    });

    let mut changed = false;
    let mut panicked: Option<(Item, Box<dyn Any + Send>)> = None;
    let mut made: Vec<(Item, Made)> = Vec::new();
    for one in worked {
        changed |= one.changed;
        made.extend(one.made);
        if let Some((item, payload)) = one.panicked
            && panicked.as_ref().is_none_or(|(first, _)| item < *first)
        {
            panicked = Some((item, payload));
        }
    }
    if let Some((_, payload)) = panicked {
        resume_unwind(payload);
    }
    if let Some(error) = refused {
        return Ended::Refused(error);
    }
    if changed {
        return Ended::Environment;
    }
    // Placed by index, whatever the order in which they arrived.
    made.sort_by_key(|(item, _)| *item);
    let find = |item: Item| {
        made.binary_search_by_key(&item, |(item, _)| *item)
            .ok()
            .and_then(|at| made.get(at))
            .map(|(_, made)| made.clone())
    };
    let first: Option<Vec<Made>> = (0..batch.len())
        .map(|index| {
            find(Item {
                second: false,
                index,
            })
        })
        .collect();
    let second: Option<Vec<Made>> = sample
        .iter()
        .map(|&index| {
            find(Item {
                second: true,
                index,
            })
        })
        .collect();
    match (first, second) {
        (Some(first), Some(second)) => Ended::Whole { first, second },
        _ => Ended::CutShort,
    }
}
