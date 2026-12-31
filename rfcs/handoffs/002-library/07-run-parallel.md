# Unit 002/07 — `gefe`: `run_parallel`

## Purpose

The driver that evaluates each batch on several threads, with the same loop as `run` and the same outcome. Afterwards a run gives the same reports and the same outcome on any number of threads, a second evaluation is made on another thread than the first, the stated answers are checked on a thread of the kind that does the work, and a panic, a refused thread or a changed floating-point environment in a worker ends the run as the design has it. The table of platform differences holds what the milestone found about threads and their stacks.

## Background

`run` of unit 06 has the loop, the two checks, the clock and the outcome, with a batch that is evaluated in sequence. The types of unit 05 have `RunError::ThreadRefused` and `FloatEnvironment`, and the constants `MAX_THREADS` and `WORKER_STACK`. `clippy.toml` forbids the two calls of the standard library that start a thread and panic when the system refuses.

Unit 01 tried what this unit builds: threads through the builder with a fixed stack, the request that a system refuses, the driver's flag, the check of the floating-point environment in a worker, and who evaluates the sample, in two arrangements. The architect decided between the two on 2026-12-31: the arrangement of the RFC's table stays. **The arrangement that the RFC has under "Steps 5 and 6 on threads" is the one that is built.** The RFC has what unit 01 found under "What the check first found", and its trials are in `joint-tests/src/trial/`: they are no code of gefe, and what this unit builds is written anew, from the RFC.

The first milestone tested invariant 8 by evaluating a batch in a changed order, and left the test on threads to this milestone.

## RFC and requirements

- RFC 002, section "The drivers": the signature of `run_parallel`, "Steps 5 and 6 on threads" with its table, and "Step 7, when a batch does not end as usual"; the point A5; "Options, the stop handle and stated answers", the row "The thread" of the table of rules; "What a second read at the acceptance changed"; "Limits", the rows of the threads and of the stack, and the point "The stack of a worker is said where a caller meets it"; "Testing and verification", "What cannot be tested"; "What the units are told beyond the tables", the point on the table of platform differences. [Execution](../../../docs/src/design/execution.md), section "Drivers": steps 5 to 7, and what a driver guarantees.
- Acceptance criteria 6, 7, 8 and 17 of M2 on threads; criteria 3, 4, 5 and 19 on threads, for one genotype; invariant 8 of the Core Model on threads. Of criterion 8, the sentence on a variable of the environment is unit 09. Of rule E1, the table of platform differences.
- Requirement rows: ENG-17, REP-06, EVL-11, SAF-25, and of the rows that are met again: ENG-16, REP-15, VER-19.
- Records: [ADR-0015](../../../docs/src/adr/0015-parallel-evaluation.md), [ADR-0022](../../../docs/src/adr/0022-limits.md), [ADR-0029](../../../docs/src/adr/0029-code-policies.md), [ADR-0037](../../../docs/src/adr/0037-evaluator-checks-and-isolation.md), [ADR-0047](../../../docs/src/adr/0047-the-check-sample.md).
- Threats: TH-25, TH-26, TH-29, TH-30, TH-48.

## What changes

`crates/gefe/`: below the module `run`, the private module for a batch on threads, with its tests; the function `run_parallel`; the tests of `run` that are run again on threads. `docs/src/reference/platforms.md`: in the table of platform differences, what the milestone finds about threads and their stacks. `CHANGELOG.md`.

Reviewed before the main branch: no.

## What must not change

As in the README. Nothing that `run` returns changes: its tests pass as they are. The loop is not written a second time. The four crates of the core layer are not changed, and get no thread.

## Required implementation

1. **`run_parallel`,** with the arguments of `run` and `threads: NonZeroUsize` before the observer. The genotype and the evaluator are `Sync` in addition. A number of threads above `MAX_THREADS` is refused in step 1, at its place in the RFC's table.
2. **The workers of a batch** are scoped threads, started through the builder of the standard library with the stack size `WORKER_STACK` and the name `gefe-worker`, and joined before the batch is told. **Each handle is joined,** and no thread is left to the end of its scope: a scope does not wait for the destructors of the thread-local values of its threads, and the join of a handle does. The thread of the stated answers has the name `gefe-answers`, and its handle is joined too. The driver's own thread evaluates nothing: the stated answers were evaluated before, in step 2, on a thread of the same kind.
   - **The thread of the stated answers.** In `run_parallel`, step 2 is made on one thread that is started for the stated answers as a worker of a batch is, with the same stack, and joined before the first batch is evaluated. The answers are evaluated one after another on it, in the order of the slice and outside any batch, by the rules of unit 06. With no stated answer, no such thread is started. The driver looks at the stop request and the clock before it starts the thread, and a run that is stopped there starts none. A thread that the system refuses is `ThreadRefused`. On the thread: the check of the floating-point environment before anything else, then a look at the stop request and the clock before each evaluation; a panic is passed on. The thread compares each answer as its evaluation comes back, and gives back the place of the first answer that differs or whose fitness has another number of values, which candidate of a pair it was, and what came back. The driver's own thread makes the error from it, `AnswerDiffers`, `OrderDiffers` or `AnswerFitnessWidth`, with the candidate from the slice: the genotype is not asked to be `Send`, and no bound is added to the signature of the RFC. `run_parallel` makes no call of `evaluate` on the caller's thread. `objectives` and `fault_in_front` are called there. In `run` the stated answers stay on the caller's thread.
   - **Why.** An evaluator can depend on its thread without its author knowing: a value that was set up on the thread of `main`, a context of a foreign library. On the caller's thread such an evaluator would give the stated answers, and other values on every worker, which agree among themselves: the run would pass both checks and be wrong without a sign. So the answers are checked where the work is done.
3. **The items and the workers,** by the RFC's table: one item for each candidate, and one more for each candidate of the sample; `n` workers, or as many as the batch has items where that is fewer; the first evaluation of the candidate at place `j` of the sample belongs to worker `j mod w`, and its second to worker `(j + 1) mod w`; every other candidate is taken by whichever worker asks next, from a shared counter. A worker makes the first evaluations that belong to it, then the second ones, then takes from the counter.
4. **The sample is chosen by the driver before the workers start,** by the rule of ADR-0047.
5. **Every result is placed by the index of its candidate.** The evaluation that is told to the search, and that an error names as the first, is the one of the first list, whichever was made earlier in time.
6. **Before each item,** a worker looks at the stop request, at the clock, and at the driver's flag, and it looks before it takes an index from the counter. A worker that meets a panic raises the flag. It catches the panic around the one evaluation, so that the item is known, and keeps what the panic carried; the driver passes on that of the item which comes first with `resume_unwind`, after every handle is joined, and turns it into nothing else. A thread that the system refuses raises it too, and the workers that were started are joined. Each worker checks the floating-point environment before its first item, and raises the flag where the check sees a change. The flag is not the caller's stop handle, which the driver never sets.
7. **Step 7:** the driver decides after every worker is joined, by the six points of the RFC in their order: a panic, passed on with what it carried, that of the item which comes first; `ThreadRefused`; `FloatEnvironment`; an answer that differs, for the candidate with the lowest index; a batch that was cut short; a batch that is whole, which is told, with whatever `tell` refuses. The number of values of a second evaluation has no check of its own, as in unit 06.
8. **The table of platform differences** gets what the milestone finds about threads and their stacks: what unit 01 gave in its review request, and what this unit finds as it builds them.

## Required tests

Each test of threads orders its threads by what they share, and none sleeps. Nothing of an outcome depends on the scheduler, and a test holds nothing that does.

- **Criterion 3, for one genotype** (`// trace: REP-06 VER-19 TH-30`): the reports and the outcome, but for its times, are the same in sequence and on 1, 2, 3 and 8 threads, and with more threads than a batch has items.
- **Invariant 8 on threads** (`// trace: INV-08`): as a property test over generated definitions and numbers of threads, the sequence of reports is that of `run`.
- **Criteria 4 and 5 on threads** (`// trace: ENG-16`): the tests of unit 06 for a stop request, a time limit and a count limit at the same check, on two or more threads. A batch that a stop cut short is abandoned and never told.
- **Criterion 6 on threads** (`// trace: TH-29 SAF-25`): a panic in a worker reaches the caller with what it carried. The evaluations in progress finish, and no further one starts. Where two workers met one, the caller gets that of the item which comes first. The caller's stop handle is not set.
- **Criterion 7 in a worker** (`// trace: REP-15 TH-48`): a worker that is given the values of a changed environment evaluates nothing; the run ends with `FloatEnvironment` and gives no outcome.
- **Criterion 8** (`// trace: LIM-threads SAF-19 TH-25`): `MAX_THREADS` is accepted, and one more is refused with the field `threads`, before anything is evaluated. A thread that the system refuses is `ThreadRefused`, and no panic: by the private function that takes the result of the request, in tests that run everywhere. The workers that were started are joined. **These tests carry the line.**
- **The request that a system refuses,** a test of its own, **without a trace line:** a request for a stack of `1 << (usize::BITS - 2)` bytes, which the architect decided for the three platforms on the proposal of unit 01, ends as `ThreadRefused`, and no panic. The test holds that the error is `ThreadRefused`, and not the kind of the error that it holds, which differs between the platforms. It has `#[cfg(target_pointer_width = "64")]` and `#[cfg_attr(miri, ignore)]`, as the RFC has it under "What cannot be tested": with the second, the gate of the interpreter lists it by its name as left out, where a `cfg` would let it vanish. A flag can leave the test out, so the generator of the documentation refuses a trace line above it, and it has none: a comment above it says so, and why. Where it stands in a group with a line above the group, the generator does not count it for that line, which is right.
- **Each thread has ended when its batch is told** (`// trace: TH-25`): a value of a thread that counts when it is destroyed has counted for every worker when the batch is told, and for the thread of the stated answers before the first worker starts. The test orders nothing by a time. Every thread that the driver starts has its name, which the test reads on the thread.
- **The stack of a worker** (`// trace: LIM-worker-stack TH-25`): the request for each worker of a batch asks for `WORKER_STACK`, and no setting and no variable of the environment changes it.
- **The thread of the stated answers** (`// trace: EVL-10 TH-25`): in `run_parallel`, each stated answer is evaluated on one thread that is not the caller's, which the test reads from the identity of the threads, in the order of the slice. The thread is asked for with `WORKER_STACK`, and is joined before the first worker of a batch is started. With no stated answer no thread is started for them, and none where a stop was requested or the time limit had passed before step 2, which ends as `stopped` as in `run`: the test reads both from the requests for a thread. An answer that differs, a pair that differs, and a fitness of another width for an answer with values and for either candidate of a pair are each the same error, with the same candidate in its field, as `run` gives for it.
- **No evaluation on the caller's thread** (`// trace: EVL-10 EVL-11`): in a run with stated answers and several batches, on 1, 2 and 3 threads, no call of `evaluate` is made on the thread that called `run_parallel`: no stated answer, no first and no second evaluation. `objectives` and `fault_in_front` are called there.
- **An evaluator that depends on its thread is found by a stated answer** (`// trace: EVL-10`): an evaluator that reads a value of its thread which only the caller's thread has gives the stated value there and another on every other thread. With `run_parallel` the run does not start, with `AnswerDiffers`. The test says what it shows: on the caller's thread the same answers would have been met.
- **What holds for a worker holds for that thread** (`// trace: TH-29 TH-48 SAF-19`): a panic of the evaluator in a stated answer reaches the caller with what it carried, and the caller's stop handle is not set; a thread for the stated answers that the system refuses, by the private function that takes the result of the request, is `ThreadRefused`, and no panic; with the values of a changed environment the thread evaluates nothing, and the run ends with `FloatEnvironment`. In each case no candidate of a batch is evaluated and no worker of a batch is started. The first batch was asked for in step 1, and is pending.
- **Criterion 17 on threads** (`// trace: EVL-11 EVL-05`): an evaluator that keeps a value in its thread is found in the first batch, and so are the two others of the criterion. With two or more threads, each second evaluation is made on another thread than the first, which the test reads from the identity of the threads, for 2, 3 and 8 threads and for a sample smaller than the fixed number. Each case of the record, as in unit 06, on threads.
- **Criterion 19 on threads** (`// trace: EVL-11`): both counts are the same on every number of threads, and are those of `run`.
- **The table of the items and the workers:** the number of workers for a batch that has fewer items than threads; who makes which evaluation of the sample; a batch with a second evaluation on two or more threads has two workers at least.
- **Each point of step 7,** each of the first five alone, and each pair of neighbours with the earlier one winning, where a test can bring both about without the scheduler: a refused thread before a changed environment, a changed environment before a difference, a difference before a stop. A panic beside a refused thread only where the test fixes that the worker met the panic. **A batch that is whole:** two evaluations of a candidate of the sample with two numbers of values are `SecondAnswerDiffers`, and two with the same wrong number are what `tell` refuses for the first evaluation, on threads as in unit 06.
- **A difference in a batch that was cut short** is the error, where the candidate has both of its answers.
- **Under the interpreter:** the tests of the driver on threads run there on two threads and with short runs. A test on more threads, a property test and a stress test is made smaller there by a stated number, or left out, and the review request names each.
- **`Send` and `Sync`:** nothing new is public but the function. The bounds of `run_parallel` are what the RFC states, which an example of the documentation holds that must not compile for an evaluator that is not `Sync`, beside its twin.

## Required documentation

The API documentation of `run_parallel`. In its first lines: the size of the stack of a worker, and what follows: an evaluator that needs more stack than a worker has ends the process, without a message of gefe's, although the same evaluator may work in `run` on the caller's thread. At the same place: that this holds for the stated answers too, which are evaluated on a thread of the same kind, so an evaluator that needs a deeper stack than a worker has ends the process at the first evaluation that needs it, a stated answer or a candidate of a batch. After them: that it gives the outcome of `run`; that it makes no call of `evaluate` on the caller's thread, that `objectives` and `fault_in_front` are called there, which for a `Mapped` evaluator runs the mapping of the caller, and that with stated answers it starts one thread for them before the first batch is evaluated; what `threads` means, and that a small batch starts fewer workers; that the threads of a batch are started for that batch; that no setting changes the stack, and that an evaluator which needs a deeper stack runs with `run` on a thread of the caller's own making; what a panic, a refused thread and a changed environment do. The page of the platforms: each difference between the three in how a thread is started, what stack it gets and how a refusal shows, under "In gefe" of its section "Differences between the platforms", as a row that says what the page asks of a row, or the statement that none was found.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 6, 7, 8 and 17 on threads; 3, 4, 5 and 19 on threads, for one genotype, with the text that the plan has for each | `python3 tools/gate.py test`: the tests of the module `run` of `gefe` |
| Invariant 8 on threads | `python3 tools/gate.py test`: the test traced as `INV-08` |
| E1, in part. A difference between the platforms in threads and their stacks is in the table of platform differences | `python3 tools/gate.py docs`; the page of the platforms, against the review request of unit 01 |
| The tests with threads pass under the interpreter, within its marks | `python3 tools/gate.py miri`, in the run of `long.yml` for the commit that the request names |
| The workspace is whole, on the three platforms | `python3 tools/gate.py prepush`, and the run of `push.yml` |

## Prohibited shortcuts

As in the README, and: no thread that is started otherwise than through the builder; no pool of threads; no worker that is left behind, and none that is not joined; no call of `evaluate` on the caller's thread, of a batch or of a stated answer; no thread for the stated answers where none was stated, and none that is not joined before the first batch; no result that is placed by the order in which it arrived; no flag that is the caller's stop handle; no run on fewer threads than was asked because the system refused one; no test that passes by the timing of its machine.

## Modules and boundaries

As in the README. Threads are in `gefe`, and in no crate of the core layer (decision D-06).

## Compatibility

As in the README. Which worker evaluates what, and how many threads a batch starts, is no part of what a version line promises: it changes no result, and a later driver may do it otherwise. No test outside this unit holds it, and the documentation promises none of it. One thing about threads is promised, as the RFC has it under "Compatibility", because a check rests on it: `run_parallel` makes no call of `evaluate` on the caller's thread. The documentation says so, and the test of this unit holds it.

## Security

Threats TH-25, TH-26, TH-29, TH-30 and TH-48. No variable of the environment reaches a run: a thread gets its stack size from gefe, and not from the standard library's reading of the environment.

## Known risks

- The request that no system grants was tried by unit 01 on the three platforms, and ended no process. The test of a refused thread uses that request and no other. It was not tried under the interpreter by a test of the repository, and is left out there: the review request says so, and that the private function is the test of the path there.
- The arrangement of the sample is decided: that of the RFC's table. Nothing of the other arrangement is built.
- Step 2 is made on the caller's thread in `run` and on a thread of its own in `run_parallel`, and the loop is written once. The request says how the shared loop is given the place where step 2 runs, and that the rules of the stated answers are not written a second time.
- Three things of an error can depend on the scheduler: which of two panics was met before the flag stopped the other, whether a worker met a panic before a refused thread stopped it, and whether a batch that a stop cut short had already met a difference. A test that holds one of them is a test that fails on another machine.
- The threads of this unit are the first that the interpreter runs. A job has about half an hour to its mark on the slowest machine that was seen, and the mark fails the job since unit 02. Keep the runs short there, by a stated number, and name each test that the interpreter leaves out.

## Required evidence

As in the README, and: the run of `push.yml` on the three platforms, with the tests of the threads on each; the times of the two jobs of the interpreter; for the test of a refused thread, what was run on each platform; each entry of the table of platform differences, with the finding that it comes from; among the lines changed on purpose, the rule of who makes which evaluation, the order of the points of step 7, and each look at the flag.

## Form of the review request

As in the README.
