# ADR-0015: Parallel evaluation

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-16. Settles conflict X-23
- **Requirements:** ENG-17, REP-06, REP-11, ARC-07, ARC-08
- **Related:** D-03, D-06; [ADR-0005](0005-engine-control.md), [ADR-0006](0006-random-numbers.md), [ADR-0022](0022-limits.md), [ADR-0029](0029-code-policies.md); [Execution](../design/execution.md#drivers)

## Context

The sources place parallelism in three places (conflict X-23): in the job runner as an option, in the core, and in the engine layer, on by default. SRC-C adds `Send` and `Sync` bounds to its public traits when a feature is on, which breaks crates that were written without it (ARC-08).

The owner's promise is that a result does not depend on the number of threads (REP-09), and the core layer has no threads at all (D-06).

**Verified.** A driver built as described below ran the same search on 1, 2, 3 and 8 threads and in sequence, and every result was identical ([Architecture](../design/architecture.md#evidence), check 5). In a second sketch, six representations each gave identical results in sequence and on 3 threads (check 11). No speed-up was measured.

## Decision

1. **Only evaluation runs in parallel.** Creating, selecting and varying individuals stay in the engine, in sequence. Evaluation is expected to be where the time goes for the problems gefe targets first, such as symbolic regression over many rows. This is an assumption, and the benchmarks of stage S4 test it (Q-35).
2. **Parallel evaluation lives in the run layer**, in the library `gefe`, as one of the drivers of the search protocol ([ADR-0005](0005-engine-control.md)). The core layer provides the sequential form.
3. **The mechanism is the standard library's scoped threads.** Each worker takes the next index of the batch from an atomic counter and keeps its result together with that index. When the workers have finished, the driver puts every result in the place of its index. The order of results is the order of the batch, whatever the scheduler does.
4. **Nothing random happens during evaluation** ([ADR-0006](0006-random-numbers.md)), and no value is combined across threads: every sum runs on one thread ([ADR-0009](0009-numerics.md)).
5. **The number of threads is given explicitly.** The library has two drivers: one evaluates in sequence, and the parallel one takes the number of threads as an argument. Both commands use one thread unless told otherwise. The number is recorded in the environment part of a result, which is not part of what is compared ([ADR-0017](0017-artifacts-and-persistence.md)).
6. **A stop request is seen between two evaluations.** Workers check a flag before they take an index. The batch is then abandoned ([ADR-0005](0005-engine-control.md)).
7. **Bounds are on the function, not on the traits.** The parallel driver requires an evaluator and genotypes that can be shared between threads. The sequential driver requires neither, so an evaluator that cannot be shared still runs. The traits themselves carry no such bound, and no bound anywhere depends on a Cargo feature.
8. **A panic in an evaluator ends the run.** The worker that meets it raises a flag of the driver's own, the other workers take no further work, all are joined, and the panic is passed on ([ADR-0008](0008-faults-and-errors.md)). The flag is apart from the caller's stop request, which the driver never sets.

There is no Cargo feature for parallelism. It costs nothing until it is asked for, and it brings no dependency.

## Options considered

1. **A work-stealing pool from a crate (SRC-B, SRC-C).** The best throughput for small tasks, and a familiar API. A dependency with its own dependencies in every build, a global pool as hidden state, and a default that uses every core.
2. **Scoped threads with an atomic index.** Chosen. Less than fifty lines over the standard library, and enough for evaluations that cost far more than taking an index.
3. **Parallel variation as well.** More speed-up where evaluation is cheap. The per-child streams of [ADR-0006](0006-random-numbers.md) would allow it without changing results; it is left out until a measurement shows the need.
4. **Parallelism inside the engine, behind a feature.** One call for the user. The engine would need threads, the core layer could not hold it, and the feature would change bounds.

For the default: using all cores by default is faster for the first run, and it surprises a user on a shared machine. Since results do not depend on the count, the default can be the cautious one.

## Consequences

- For a cheap evaluation, taking each index separately costs more than it gains. Handing out indices in blocks is an optimization inside the driver that does not change results.
- A user's evaluator has to be shareable between threads to be used with the parallel driver. A closure that only reads its data is.
- A test compares the result digest of the same run on several thread counts, on every platform of CI ([ADR-0028](0028-testing-strategy.md)).

## How it could be misread

- **More threads as a different search.** The result is the same for any count. The documentation of the option says so, and the summary shows the thread count beside the timing, not beside the configuration.
- **One thread by default as "gefe is single-threaded".** The first lines of the option's documentation say how to use more.
