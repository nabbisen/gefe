use std::hint::black_box;
use std::io::{self, Write};
use std::marker::PhantomData;
use std::panic::{catch_unwind, panic_any};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread;

use gefe_core::{Fitness, minimize};

use super::{NO_SYSTEM_GRANTS, Stated, WORKER_STACK, on_a_thread, stated_answers};

/// The size of one frame of [`use_the_stack`].
const FRAME: usize = 16 * 1024;

/// Uses `frames` frames of [`FRAME`] bytes of the stack, and returns their
/// number. A thread whose stack is too small for them ends the process.
fn use_the_stack(frames: u32) -> u32 {
    let mut frame = [0_u8; FRAME];
    black_box(&mut frame);
    let below = if frames > 1 {
        use_the_stack(frames - 1)
    } else {
        0
    };
    // Read after the call, so that the frame stays while those below run.
    black_box(&frame);
    below + 1
}

/// A candidate that can be shared between threads and not sent to one.
struct NotSend(f64, PhantomData<MutexGuard<'static, ()>>);

fn not_send(value: f64) -> NotSend {
    NotSend(value, PhantomData)
}

fn fitness(value: f64) -> Fitness {
    Fitness::new(&[value]).unwrap()
}

// trace: TH-25
#[test]
fn a_thread_gets_the_stack_that_was_asked_for() {
    // 1.5 MiB under the stack of a worker.
    assert_eq!(on_a_thread(WORKER_STACK, || use_the_stack(96)).unwrap(), 96);
    // 6 MiB under 8 MiB: more than the 2 MiB that a thread gets where no
    // size is given, so the size that was asked for is what holds it.
    assert_eq!(
        on_a_thread(8 * 1024 * 1024, || use_the_stack(384)).unwrap(),
        384
    );
}

// trace: TH-25
#[test]
fn a_request_that_no_system_grants_is_an_error_and_nothing_runs() {
    let ran = AtomicBool::new(false);
    let refused = on_a_thread(NO_SYSTEM_GRANTS, || ran.store(true, Ordering::Relaxed));
    let error = refused.expect_err("no system grants this stack");
    assert!(!ran.load(Ordering::Relaxed));
    // What a platform answers is a finding of the unit, and is read from the
    // log of its run.
    writeln!(
        io::stdout(),
        "trial: a refused thread is {:?}, system code {:?}: {error}",
        error.kind(),
        error.raw_os_error()
    )
    .unwrap();
}

// trace: TH-25
#[test]
fn the_stated_answers_are_evaluated_in_order_on_one_thread_that_is_not_the_callers() {
    let seen = Mutex::new(Vec::new());
    let evaluator = minimize(|candidate: &NotSend| {
        seen.lock()
            .unwrap()
            .push((candidate.0.to_bits(), thread::current().id()));
        candidate.0
    });
    let answers = [1.0, 2.0, 3.0].map(|value| (not_send(value), Ok(fitness(value))));
    let stated = stated_answers(&answers, &evaluator, &|| true).unwrap();
    assert_eq!(stated, Stated::Met);
    let seen = seen.into_inner().unwrap();
    let values: Vec<u64> = seen.iter().map(|(value, _)| *value).collect();
    assert_eq!(values, [1.0, 2.0, 3.0].map(f64::to_bits));
    let (_, first) = seen[0];
    assert_ne!(first, thread::current().id());
    assert!(seen.iter().all(|(_, id)| *id == first));
}

#[test]
fn the_first_stated_answer_that_differs_ends_the_checking() {
    let calls = Mutex::new(0_u32);
    let evaluator = minimize(|candidate: &NotSend| {
        *calls.lock().unwrap() += 1;
        candidate.0
    });
    let answers = [
        (not_send(1.0), Ok(fitness(1.0))),
        (not_send(2.0), Ok(fitness(5.0))),
        (not_send(3.0), Ok(fitness(3.0))),
    ];
    let stated = stated_answers(&answers, &evaluator, &|| true).unwrap();
    assert_eq!(stated, Stated::Differs(1, Ok(fitness(2.0))));
    assert_eq!(calls.into_inner().unwrap(), 2);
}

// trace: TH-48
#[test]
fn the_thread_of_the_stated_answers_evaluates_nothing_in_a_changed_environment() {
    let evaluator = minimize(|_: &NotSend| panic!("nothing is evaluated"));
    let answers = [(not_send(1.0), Ok(fitness(1.0)))];
    let stated = stated_answers(&answers, &evaluator, &|| false).unwrap();
    assert_eq!(stated, Stated::Environment);
    // The real check, on that thread.
    let real = on_a_thread(WORKER_STACK, gefe_math::float_environment_is_default);
    assert!(real.unwrap());
}

// trace: TH-29 SAF-25
#[test]
fn a_panic_on_the_one_thread_reaches_the_caller_with_what_it_carried() {
    #[derive(Debug, PartialEq)]
    struct Carried(u32);
    let carried = catch_unwind(|| on_a_thread(WORKER_STACK, || panic_any(Carried(7))));
    let payload = carried.map(|_: io::Result<()>| ()).unwrap_err();
    assert_eq!(payload.downcast_ref::<Carried>(), Some(&Carried(7)));
}
