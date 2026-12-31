use std::cell::RefCell;
use std::marker::PhantomData;
use std::num::NonZeroUsize;
use std::panic::{AssertUnwindSafe, catch_unwind, panic_any};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use gefe_core::{Evaluate, Evaluation, minimize};

use super::{Arrangement, Ended, Made, Setup, on_threads, real_check, worker_stack};
use crate::trial::spawn::{NO_SYSTEM_GRANTS, Stated, stated_answers};

const BOTH: [Arrangement; 2] = [Arrangement::Turns, Arrangement::TwoWorkers];

/// What a panic of these tests carries.
#[derive(Debug, PartialEq)]
struct Carried(u32);

fn count(threads: usize) -> NonZeroUsize {
    NonZeroUsize::new(threads).unwrap()
}

fn candidates(length: u32) -> Vec<u32> {
    (0..length).collect()
}

/// An evaluator with a fault for every seventh candidate.
fn evaluator() -> impl Evaluate<u32> + Sync {
    minimize(|candidate: &u32| {
        if *candidate % 7 == 6 {
            f64::NAN
        } else {
            f64::from(*candidate)
        }
    })
}

fn setup<'a>(stop: &'a AtomicBool, raised: &'a AtomicBool) -> Setup<'a> {
    Setup {
        stop,
        raised,
        stack: &worker_stack,
        environment: &real_check,
    }
}

fn whole(ended: Ended) -> (Vec<Made>, Vec<Made>) {
    match ended {
        Ended::Whole { first, second } => (first, second),
        other => panic!("the batch is not whole: {other:?}"),
    }
}

fn evaluations(made: &[Made]) -> Vec<Evaluation> {
    made.iter().map(|made| made.evaluation.clone()).collect()
}

/// Waits for another thread of the test, without a time: the threads are
/// ordered by what they share.
fn until(met: impl Fn() -> bool) {
    while !met() {
        thread::yield_now();
    }
}

/// Counts a thread when its thread-local values are destroyed, which is when
/// it ends.
struct Exit(Arc<AtomicUsize>);

impl Drop for Exit {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

thread_local! {
    static EXIT: RefCell<Option<Exit>> = const { RefCell::new(None) };
}

/// Has the thread that calls counted in `ended` when it ends.
fn count_at_its_end(ended: &Arc<AtomicUsize>) {
    EXIT.with(|exit| {
        exit.borrow_mut()
            .get_or_insert_with(|| Exit(Arc::clone(ended)));
    });
}

// trace: TH-25
#[test]
fn the_workers_and_the_thread_before_them_run_and_are_joined() {
    let ended = Arc::new(AtomicUsize::new(0));
    let stated_thread = Mutex::new(None);
    let answering = minimize(|candidate: &u32| {
        count_at_its_end(&ended);
        *stated_thread.lock().unwrap() = Some(thread::current().id());
        f64::from(*candidate)
    });
    let answers = [(1, answering.evaluate(&1))];
    // The line above was on the caller's thread, which does not end here.
    EXIT.with(RefCell::take);
    ended.store(0, Ordering::SeqCst);
    let stated = stated_answers(&answers, &answering, &|| true).unwrap();
    assert_eq!(stated, Stated::Met);
    // It is joined before the first batch: it has ended.
    assert_eq!(ended.load(Ordering::SeqCst), 1);
    let stated_thread = stated_thread.into_inner().unwrap().unwrap();

    ended.store(0, Ordering::SeqCst);
    let (stop, raised) = (AtomicBool::new(false), AtomicBool::new(false));
    let marking = |worker: usize| {
        count_at_its_end(&ended);
        real_check(worker)
    };
    let mut set = setup(&stop, &raised);
    set.environment = &marking;
    let sample = [0, 1, 2, 3];
    let (first, second) = whole(on_threads(
        &candidates(40),
        &sample,
        &evaluator(),
        count(8),
        Arrangement::Turns,
        set,
    ));
    // Each of the eight workers has ended, and not only returned.
    assert_eq!(ended.load(Ordering::SeqCst), 8);
    for made in first.iter().chain(&second) {
        assert_ne!(made.thread, stated_thread);
        assert_ne!(made.thread, thread::current().id());
    }
}

// trace: EVL-11
#[test]
fn a_second_evaluation_is_made_on_another_thread_than_the_first() {
    let samples: [(u32, &[usize]); 5] = [
        (20, &[0, 1, 2, 3, 4, 5, 6, 7]),
        (20, &[5]),
        (20, &[0, 7, 13]),
        (8, &[0, 1, 2, 3, 4, 5, 6, 7]),
        (1, &[0]),
    ];
    for arrangement in BOTH {
        for (length, sample) in samples {
            for threads in [1, 2, 3, 8] {
                let (stop, raised) = (AtomicBool::new(false), AtomicBool::new(false));
                let batch = candidates(length);
                let started = AtomicUsize::new(0);
                let counting = |worker: usize| {
                    started.fetch_add(1, Ordering::SeqCst);
                    real_check(worker)
                };
                let mut set = setup(&stop, &raised);
                set.environment = &counting;
                let (first, second) = whole(on_threads(
                    &batch,
                    sample,
                    &evaluator(),
                    count(threads),
                    arrangement,
                    set,
                ));
                // As many as were asked for, or as there are items.
                let workers = threads.min(batch.len() + sample.len());
                assert_eq!(started.load(Ordering::SeqCst), workers);
                assert_eq!(second.len(), sample.len());
                for (place, (&index, again)) in sample.iter().zip(&second).enumerate() {
                    let made = &first[index];
                    let owners = match arrangement {
                        Arrangement::Turns => (place % workers, (place + 1) % workers),
                        Arrangement::TwoWorkers => (0, 1 % workers),
                    };
                    assert_eq!((made.worker, again.worker), owners, "place {place}");
                    assert_eq!(made.thread == again.thread, workers == 1, "place {place}");
                }
            }
        }
    }
}

// trace: REP-06 TH-30
#[test]
fn the_evaluations_are_those_of_sequence_on_every_number_of_threads() {
    let sample = [0, 1, 2, 3];
    for arrangement in BOTH {
        // The last is more workers than there are items.
        for (length, threads) in [(50, 1), (50, 2), (50, 3), (50, 8), (5, 64)] {
            let (stop, raised) = (AtomicBool::new(false), AtomicBool::new(false));
            let batch = candidates(length);
            let in_sequence: Vec<Evaluation> = batch
                .iter()
                .map(|candidate| evaluator().evaluate(candidate))
                .collect();
            let (first, second) = whole(on_threads(
                &batch,
                &sample,
                &evaluator(),
                count(threads),
                arrangement,
                setup(&stop, &raised),
            ));
            assert_eq!(evaluations(&first), in_sequence);
            let of_sample = sample.map(|index| in_sequence[index].clone());
            assert_eq!(evaluations(&second), of_sample);
        }
    }
}

#[test]
fn a_genotype_need_not_be_sent_to_a_worker() {
    struct NotSend(u32, PhantomData<MutexGuard<'static, ()>>);
    let (stop, raised) = (AtomicBool::new(false), AtomicBool::new(false));
    let batch: Vec<NotSend> = (0..9).map(|value| NotSend(value, PhantomData)).collect();
    let by_value = minimize(|candidate: &NotSend| f64::from(candidate.0));
    let (first, _) = whole(on_threads(
        &batch,
        &[0],
        &by_value,
        count(3),
        Arrangement::Turns,
        setup(&stop, &raised),
    ));
    assert_eq!(first.len(), 9);
}

// The tests below that order two workers by the end of one of them do so, and
// not by the driver's flag: with a driver that did not raise it, a wait for
// the flag would never end, where a wait for the end of a thread does, and
// the test then fails.

// trace: TH-29 SAF-25
#[test]
fn a_panic_reaches_the_caller_and_no_worker_starts_an_item_after_it() {
    let (stop, raised) = (AtomicBool::new(false), AtomicBool::new(false));
    let second_runs = AtomicBool::new(false);
    let ended = Arc::new(AtomicUsize::new(0));
    let started = Mutex::new(Vec::new());
    let panicking = minimize(|candidate: &u32| {
        started.lock().unwrap().push(*candidate);
        if *candidate == 0 {
            count_at_its_end(&ended);
            until(|| second_runs.load(Ordering::SeqCst));
            panic_any(Carried(0));
        }
        if *candidate == 1 {
            second_runs.store(true, Ordering::SeqCst);
            until(|| ended.load(Ordering::SeqCst) == 1);
        }
        0.0
    });
    let caught = catch_unwind(AssertUnwindSafe(|| {
        on_threads(
            &candidates(10),
            &[],
            &panicking,
            count(2),
            Arrangement::Turns,
            setup(&stop, &raised),
        )
    }));
    assert_eq!(
        caught.unwrap_err().downcast_ref::<Carried>(),
        Some(&Carried(0))
    );
    let mut started = started.into_inner().unwrap();
    started.sort_unstable();
    assert_eq!(started, [0, 1]);
    assert!(!stop.load(Ordering::SeqCst));
}

// trace: TH-29 SAF-25
#[test]
fn of_two_panics_that_of_the_item_which_comes_first_is_passed_on() {
    let (stop, raised) = (AtomicBool::new(false), AtomicBool::new(false));
    let first_runs = AtomicBool::new(false);
    let ended = Arc::new(AtomicUsize::new(0));
    let panicking = minimize(|candidate: &u32| {
        if *candidate == 0 {
            first_runs.store(true, Ordering::SeqCst);
            // The later item panics first in time.
            until(|| ended.load(Ordering::SeqCst) == 1);
        } else {
            count_at_its_end(&ended);
            until(|| first_runs.load(Ordering::SeqCst));
        }
        panic_any(Carried(*candidate))
    });
    let caught = catch_unwind(AssertUnwindSafe(|| {
        on_threads(
            &candidates(2),
            &[],
            &panicking,
            count(2),
            Arrangement::Turns,
            setup(&stop, &raised),
        )
    }));
    assert_eq!(
        caught.unwrap_err().downcast_ref::<Carried>(),
        Some(&Carried(0))
    );
}

// trace: TH-48
#[test]
fn a_worker_in_a_changed_environment_raises_the_flag_and_nothing_more_starts() {
    let (stop, raised) = (AtomicBool::new(false), AtomicBool::new(false));
    let calls = AtomicUsize::new(0);
    let counting = minimize(|_: &u32| {
        calls.fetch_add(1, Ordering::SeqCst);
        0.0
    });
    // The second worker sees a change. The first begins when the second has
    // ended.
    let ended_threads = Arc::new(AtomicUsize::new(0));
    let changed_in_the_second = |worker: usize| {
        if worker == 1 {
            count_at_its_end(&ended_threads);
            return false;
        }
        until(|| ended_threads.load(Ordering::SeqCst) == 1);
        real_check(worker)
    };
    let mut set = setup(&stop, &raised);
    set.environment = &changed_in_the_second;
    let ended = on_threads(
        &candidates(20),
        &[0, 1],
        &counting,
        count(2),
        Arrangement::Turns,
        set,
    );
    assert!(matches!(ended, Ended::Environment), "{ended:?}");
    assert!(raised.load(Ordering::SeqCst));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

// trace: TH-25
#[test]
fn a_refused_worker_is_an_error_after_those_that_were_started_are_joined() {
    let (stop, raised) = (AtomicBool::new(false), AtomicBool::new(false));
    let ended_threads = Arc::new(AtomicUsize::new(0));
    let marking = |worker: usize| {
        count_at_its_end(&ended_threads);
        real_check(worker)
    };
    let third_is_refused = |worker: usize| {
        if worker == 2 {
            NO_SYSTEM_GRANTS
        } else {
            worker_stack(worker)
        }
    };
    let mut set = setup(&stop, &raised);
    set.environment = &marking;
    set.stack = &third_is_refused;
    let ended = on_threads(
        &candidates(20),
        &[0, 1],
        &evaluator(),
        count(4),
        Arrangement::Turns,
        set,
    );
    let Ended::Refused(error) = ended else {
        panic!("no thread was refused: {ended:?}");
    };
    assert!(error.raw_os_error().is_some(), "{error}");
    assert!(raised.load(Ordering::SeqCst));
    assert_eq!(ended_threads.load(Ordering::SeqCst), 2);
    assert!(!stop.load(Ordering::SeqCst));
}

#[test]
fn a_stop_request_cuts_a_batch_short() {
    let (stop, raised) = (AtomicBool::new(true), AtomicBool::new(false));
    let ended = on_threads(
        &candidates(20),
        &[0],
        &evaluator(),
        count(3),
        Arrangement::Turns,
        setup(&stop, &raised),
    );
    assert!(matches!(ended, Ended::CutShort), "{ended:?}");
}
