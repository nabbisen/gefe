# Unit 002/01 — The check first

## Purpose

The design of the drivers was read, and never run. This unit reads it against working code before anything is built on it: threads with a fixed stack, a thread that the system refuses, a panic on a thread, the check of the floating-point environment in a worker, and the second evaluation of a sample on another thread. Afterwards each of these points is confirmed by code that ran on the three platforms, or is named as a difference, and the architect has the measurements for three provisional choices of the RFC.

## Background

Rule 13 of the plan asks for this unit: M2 builds the first code of a crate of the run layer, so it starts by reading its records against working code.

The crate `gefe` does not exist yet, and the kernel has neither `Search::seed`, `Purpose::CheckSample` nor `Evaluate::fault_in_front`: unit 03 builds them, after this unit. What exists: the four crates; `gefe_math::float_environment_is_default`; the package `joint-tests`, with the loop of its tests in `joint-tests/src/driver.rs` and its problems in `joint-tests/src/problems.rs`; the package `benches`, with the benchmark of the engine's own time in `benches/src/bin/engine.rs`, and its harness in `benches/src/harness.rs`, which has the one place of the repository where a clock is read. `python3 tools/gate.py bench` runs every program of that package. `clippy.toml` forbids `std::thread::spawn`, `std::thread::Scope::spawn` and both clocks in every package.

## RFC and requirements

- RFC 002: "The drivers", from "Steps 5 and 6 on threads" to "The clock"; "Limits", for the stack of a worker; "Testing and verification", "What cannot be tested"; "Alternatives", the rows on who evaluates the sample and on the walk; "What the units are told beyond the tables", the points on unit 01, on criterion 14 and on the variables of the environment; "Dependencies and risks"; "Open questions", its two rows.
- The plan, "M2 Library", "Starts with", and rule 13 of "What holds for every milestone".
- Rule E13 of the milestone.
- Requirement rows: ENG-17, REP-06, EVL-11, SAF-25, TEL-08, for what the trials show of each.
- Records that are read: [ADR-0015](../../../docs/src/adr/0015-parallel-evaluation.md), [ADR-0022](../../../docs/src/adr/0022-limits.md), [ADR-0029](../../../docs/src/adr/0029-code-policies.md), [ADR-0037](../../../docs/src/adr/0037-evaluator-checks-and-isolation.md), [ADR-0047](../../../docs/src/adr/0047-the-check-sample.md), and [Execution](../../../docs/src/design/execution.md), section "Drivers".
- Threats: TH-25, TH-29, TH-30, TH-48.

## What changes

`joint-tests/`: the code that tries the design, as test modules of the package. `joint-tests/Cargo.toml`, by `gefe-math` among its dependencies, where a trial calls the check of the floating-point environment. `benches/`: three programs under `benches/src/bin/`, one for each measurement. `Cargo.lock` if it changes. `CHANGELOG.md`.

Reviewed before the main branch: no. The package of joint tests may use every crate, and the gate `bench` runs the programs of the package of benchmarks as it is, so the unit needs no change of a gate. Of the joint tests the interpreter runs the pinned runs alone, so no trial is a test that the interpreter runs.

## What must not change

As in the README. No code of the four crates, no record, no design page and nothing of the RFC is changed by this unit. A difference that it finds is reported, and not built around.

## Required implementation

The code that tries the design is tests of the joint tests. The three measurements, points 6 to 8, are programs of the package of benchmarks, which read the clock through its harness and nowhere else. What the kernel does not have yet, a trial carries itself: a seed, a stream for the draw of the sample, and a function that names the fault in front of a candidate. Each point below ends in a finding for the review request.

1. **Threads through the builder, with a fixed stack.** The workers of a batch are scoped threads, started through the builder of the standard library with a stack of 2 MiB, the provisional value of `WORKER_STACK`, and joined before the batch is told. The RFC starts one more thread of the same kind in a run on threads, for the stated answers, which is joined before the first batch is evaluated: the trial starts and joins such a thread before its first batch too. The unit reads, in the source of the standard library at the version of the gates' compiler, the stack size that a thread gets where none is given, for each of the three platforms, and reports it.
2. **A request that the system refuses.** For each platform, a request for a thread that returns an error and does not end the process, if there is one. The unit proposes the exact request for each platform. Where it finds none for a platform, it says so: the path is then tested by a private function that takes the result of the request.
3. **The driver's flag, and a panic that is passed on.** A worker that meets a panic raises the flag. The other workers finish the evaluation that they are in and start no further one. All are joined, and the panic is passed on to the caller with what it carried. Where two workers met one, it is that of the item which comes first in the order of the batch. The caller's stop handle is not set.
4. **The check of the floating-point environment in a worker.** Each worker checks before its first item. The trial shows that the check can be called there, and that a worker which is given the values of a changed environment raises the flag.
5. **Who evaluates the sample, in two arrangements.** The arrangement of the RFC's table under "Steps 5 and 6 on threads", and the plainer one, in which the first worker makes every first evaluation of the sample and the second worker every second one. For each: a second evaluation is an item of its batch, no step in sequence follows the batch, and with two or more workers it is made on another thread than the first, whatever the scheduler does. Every result is placed by the index of its candidate.
6. **The walk of the sample.** The choice of the sample in the driver, before the workers start, by the rule of ADR-0047, measured with a mapping that often has no phenotype. The stop request and the clock are looked at before each candidate that the walk looks at.
7. **What starting the threads of a batch costs.** The threads of a batch are started for that batch, and no pool lives as long as a run: the cost of the start is measured.
8. **A first reading of criterion 14,** as the RFC defines the measurement. The pass that builds a report is the two functions of `gefe-core` that build one, `GenerationReport::first` for generation 0 and `GenerationReport::next` for a later generation. The benchmark calls each by itself on a population of 100, of 1,000 and of 10,000, and sets its time against the engine's own time for a generation at that size, as the page of measurements has it since the first milestone. The share is the first divided by the second.
9. **The variables of the environment.** The unit reads, in the source of the standard library at the version of the gates' compiler, which variables it reads on the paths that a run takes, and names them in the review request. Unit 09 sets each of them in its test.

## Required tests

The code that tries the design stays in the repository as tests. Each of the three measurements stays as a benchmark of unit 10 where it fits: the request says which it proposes to keep. A benchmark is no test, and has no trace line.

- **A thread with the stack that was asked for** (`// trace: TH-25`): the workers start, run and are joined on the three platforms, and so does the one thread before the first batch.
- **A panic on a thread** (`// trace: TH-29 SAF-25`): it reaches the caller with what it carried; no worker starts an item after the flag is raised; the stop handle is as it was.
- **The second evaluation on another thread** (`// trace: EVL-11`): for each of the two arrangements, with 2, 3 and 8 workers, the identity of the thread of each first and each second evaluation. With one worker both are made by that one.
- **Results placed by index** (`// trace: REP-06 TH-30`): the evaluations of a batch are the same in sequence and on 1, 2, 3 and 8 workers, and with more workers than items.
- **The values of a changed environment in a worker** (`// trace: TH-48`): the flag is raised, and no further item starts.
- **A refused thread**, where a request was found for the platform: the error is returned, the workers that were started are joined, and nothing panics.

## Required documentation

The documentation of each trial module says which point of the design it tries, and that it is no code of gefe. Each of the three programs says at its head what it measures and what its figure contains. No page of the book changes: the findings are in the review request, and unit 07 enters what the milestone finds about threads and their stacks into the table of platform differences.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| E13. The records are read against working code. The review request holds the records that were read, the code that tried them, and each difference that was found, or the statement that none was | The review request; `python3 tools/gate.py test`; the run of `push.yml` on the three platforms |
| The three measurements run | `python3 tools/gate.py bench`, on the builder's machine |
| The workspace is whole with the trials | `python3 tools/gate.py prepush` |

## Prohibited shortcuts

As in the README, and: no trial that is run on one platform and reported for three; no difference that is closed by changing the trial until it agrees; no measurement that is reported without its machine and its conditions; no choice between the two arrangements, which is the architect's.

## Modules and boundaries

As in the README. The trials are in `joint-tests` and the measurements in `benches`, and no crate gets code of them. What a later unit builds in `gefe` is written there anew, from the RFC.

## Compatibility

As in the README. Nothing that a caller sees changes.

## Security

Threats TH-25, TH-29, TH-30 and TH-48. A request that no system grants must not end the process of the tests, or take the memory of the machine: where a request could, it is tried in a process of its own first, and the request says what happened.

## Known risks

- A request for a stack that no system grants may end the process on one platform where it returns an error on another. That was not looked at (RFC, "Dependencies and risks").
- If neither arrangement can be built as written, "on another thread" of ADR-0037 needs another one, by an ADR. Report it, and build nothing in its place.
- A first reading of criterion 14 above 5% is a finding of this unit, and the reason for which it is read first. Report it with what was found. Do not tune the benchmark, and do not change the engine.
- The measurements are from one machine that does other work beside them. A figure is compared only with one that was taken beside it. The benchmarks are a heavy run, through the guard that the gate calls.
- A difference between the platforms is a finding of this unit, and is listed in its request. This unit does not change the table of platform differences: unit 07 does, with what it builds.

## Required evidence

As in the README, and: the records that were read, each with the sections; for each point of "Required implementation", the code that tried it, what it showed on each of the three platforms, and the difference or the statement that none was found; the stack size that the standard library uses, with the place in its source for each platform; the proposed request for a refused thread, for each platform; the variables of the environment that the standard library reads, each with the place in its source; the measurements of points 6 to 8, each with the machine, the conditions, the duration and the peak temperature.

## Form of the review request

As in the README. Under "Differences from the approved design", the request has one entry for each point of "Required implementation", also where the entry says that none was found.
