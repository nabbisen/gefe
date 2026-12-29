# ADR-0005: Engine control, strategies and stop reasons

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-06. Settles conflicts X-07, X-09, X-30 and X-33
- **Requirements:** ENG-02, ENG-03, ENG-05, ENG-06, ENG-07, ENG-08, ENG-09, ENG-15, ENG-16, ENG-20, REP-12
- **Related:** D-03, D-06; [ADR-0004](0004-core-abstraction.md), [ADR-0007](0007-fitness-and-ordering.md), [ADR-0015](0015-parallel-evaluation.md), [ADR-0016](0016-observation-and-telemetry.md)
- **Superseded in part by:** [ADR-0037](0037-evaluator-checks-and-isolation.md): what the evaluation limit bounds. It bounds the evaluations of the search, and a run also makes check evaluations, which are counted and stated by themselves. [ADR-0044](0044-a-search-that-ends.md): a seventh stop reason, `search_ended`, for a search that has no further generation, and the meaning of the status `completed`. [ADR-0047](0047-the-check-sample.md): `Search` gets a method that names the seed of its run

## Context

The sources control the engine in three ways (conflict X-30): a job that reports progress, a call that runs to completion, and an iterator that the caller pulls. They disagree on whether cancellation is an error or an ordinary end (X-07), they promise both "same seed, same result" and runs that the clock stops (X-09), and SRC-A alone names stop reasons in three ways (X-33).

The engine lives in the core layer, which has no threads and no clock (D-06). Evaluation has to run in parallel (ENG-17) and has to be stopped by a time limit and by cancellation (ENG-07, ENG-16), and none of these may change a result (D-03).

**Verified.** A prototype of the protocol below ran the same search with sequential evaluation and on 1, 2, 3 and 8 threads, and gave identical results each time ([Architecture](../design/architecture.md#evidence), check 5).

## Decision

### The protocol

A search proposes genotypes, and is told their evaluations. It never calls an evaluator.

```rust
pub trait Search {
    type Genotype;
    fn objectives(&self) -> &Objectives;
    /// The genotypes that await evaluation. Asking again without telling returns the same batch.
    fn ask(&mut self) -> &[Self::Genotype];
    /// The evaluations of the batch last asked for, in the same order. Completes one generation.
    fn tell(&mut self, evaluations: Vec<Evaluation>) -> Result<GenerationReport, ProtocolError>;
    /// The current population, best first.
    fn population(&self) -> &[Individual<Self::Genotype>];
    /// The best valid individual seen so far, whatever became of it.
    fn champion(&self) -> Option<&Individual<Self::Genotype>>;
    /// The number of the last completed generation, if any.
    fn generation(&self) -> Option<u32>;
}
```

1. **State changes only in `tell`.** `ask` can be repeated without effect. A batch that is asked for and never told leaves the search exactly as it was after the last completed generation.
2. **One generation is one `ask` and one `tell`.** Generation 0 is the initial population. How far a run has come is given as the number of its last completed generation, never as a count of generations: "generation 12" is the twelfth round of variation after the initial population.
3. **Who evaluates is the caller's choice**: in sequence, on threads, or elsewhere. The core layer provides the sequential form, `step`. The run layer provides threads ([ADR-0015](0015-parallel-evaluation.md)).
4. **The objectives are compared.** A search is built with its objectives, and an evaluator declares its own. Every driver compares the two before it evaluates anything, and refuses a difference.

### One engine, three schemes

`gefe-engine` holds one engine, generic over the genotype. A scheme says how the next population is formed.

| Scheme | Next population | The best never gets worse |
|---|---|---|
| `Generational { elites }` | The best `elites` individuals, and offspring for the rest | When `elites` is at least 1 |
| `Plus { offspring }` | The best of parents and offspring together | Always |
| `Comma { offspring }` | The best of the offspring alone | No |

Steady-state replacement is `Plus` with few offspring. It needs no mode of its own (ENG-06).

Parents are chosen by rank through a `Select` value; tournament selection is the first. A selection returns a rank that only the engine's view of the population can make, so it cannot name an individual that does not exist. A tie between equally good individuals is broken by a stated rule: the older one ranks first, or the newer one ([ADR-0007](0007-fitness-and-ordering.md)).

The engine keeps the champion, the best valid individual it has ever seen. There is none until a valid individual has been seen. Under `Comma`, and under `Generational` without elites, the champion can leave the population. It is still the result.

The engine checks its configuration when it is built, and an error names the field and the reason (ENG-15).

### Collectors

Inside `tell`, the engine offers every individual it has evaluated to a collector, in the order of identifiers. A collector keeps what it wants, within a bound that it states. The unit type is the collector that keeps nothing, and it is the default. The archive of symbolic regression is a collector ([ADR-0014](0014-symbolic-regression.md)).

A collector belongs to the engine and not to a driver. What it holds therefore does not depend on who drives the search, and a batch that was abandoned never reaches it.

### Stopping

| Stop reason | Counted by | Checked |
|---|---|---|
| `target_reached` | The run | After each generation |
| `generation_limit` | The run | After each generation |
| `evaluation_limit` | The run | After each generation, before the next batch |
| `stagnation` | The run | After each generation |
| `cancelled` | Outside | After each generation, and between two evaluations |
| `time_limit` | Outside | After each generation, and between two evaluations |

1. **A generation limit is always present.** A set of limits cannot be built without one, so every run is bounded.
2. **Limits that the run counts are checked by a pure function of the last generation report**, in `gefe-engine`. The report carries what the function needs, so no limit asks for earlier reports to be kept. Limits from outside are checked by the driver.
3. **When several conditions hold at once, the first in the table is the reason.** A reason that the run counts is preferred, because such a run can be repeated from its seed alone.
4. **The evaluation limit is never exceeded.** A run stops before a batch that would pass it.
5. **A stop from outside abandons the batch in progress.** The result is the state after the last completed generation.
6. **Cancellation is a stop reason. It is not an error**, and it returns results like any other stop (X-07).

### Status and replay

| Status | Meaning |
|---|---|
| `completed` | The run ended by a limit that it counts itself |
| `stopped` | The run was ended from outside: `time_limit` or `cancelled` |

A system fault ends a run with an error ([ADR-0008](0008-faults-and-errors.md)). Such a run has no status, no stop reason and no result. A job records it as its state `failed` ([ADR-0019](0019-entry-points-and-jobs.md)).

Every result states the number of the last completed generation, and the evaluations that were completed. A run that was `stopped` is repeated exactly by running it again with its generation limit set to that number (REP-12). This settles X-09: the seed fixes what is computed, and the generation number fixes how far.

### Growth

The population has a fixed size. The pending batch has the size of the offspring. A collector states its own bound. The engine keeps no history.

The driver keeps a history of reports: of generation 0, of every generation whose number is a multiple of the history step, and of the last completed generation. The step is a setting of the run, and it is 1 unless set. A history has a maximum number of reports, and a run whose generation limit and step would exceed it is refused before it starts (ENG-20). A run of very many generations, such as one with steady-state replacement, sets a larger step.

## Options considered

1. **Run to completion, with hooks (SRC-B).** The simplest call. Parallel evaluation, the clock and cancellation would all have to enter the engine, as dependencies or as callbacks, and the core could not stay free of them.
2. **A pull-based iterator (SRC-C).** Stepwise, and idiomatic. The engine still calls the evaluator itself, so parallel evaluation again sits inside it or behind a feature.
3. **Ask and tell.** Chosen. The engine is a pure state machine. Threads, clock and cancellation live in the caller, and the same engine serves a microcontroller and a thread pool.
4. **A type for each strategy.** Clear names. Three copies of the same loop, differing in one step.

For keeping individuals that the population loses:

1. **The driver feeds an archive.** No change to the engine. A driver sees genotypes and evaluations, not individuals, so an entry would have no identifier and no parents, and a caller who drives the protocol by hand would have to remember the archive.
2. **The protocol shows the batch last evaluated.** No new part. The engine would hold a second batch for a reader that may not exist, and feeding would still be the caller's duty.
3. **A collector inside the engine.** Chosen. Every individual passes it once, with all that the engine knows of it.

For the history:

1. **Every report.** Simple. A run with steady-state replacement completes a generation for each evaluation or two, so its history has no practical bound, and its result could be larger than a reader accepts.
2. **Thinning as the run goes.** No setting. Which reports are kept would change while the run is going, and a tool that follows the run could not know it in advance.
3. **A fixed step, checked against a maximum before the run.** Chosen. The kept reports follow from two numbers that the definition states.

## Consequences

- The engine can be tested without any evaluator: a test tells it whatever evaluations it wants.
- A caller can do wrong things between `ask` and `tell`: tell a batch of the wrong size, or tell twice. Both are refused with a typed error.
- Other search methods fit the protocol and need no change to drivers, commands or artifacts.
- A time limit is exceeded by at most the evaluations that were running when it passed. What bounds one evaluation is [ADR-0010](0010-expression-language.md) for built-in evaluation, and the owner's decision D-08 for a user's code.

## How it could be misread

- **`completed` as "found the answer".** It means "ended by its own count". The summary prints the stop reason beside the status, and `target_reached` is the only reason that says a goal was met.
- **`stopped` as "failed".** A stopped run has valid results. The summary says so, and gives the generation number to repeat it with.
- **The generation limit as a count that includes the initial population.** Generation 0 is the initial population. A limit of 12 lets a run complete generation 12: twelve rounds of variation, thirteen populations. Results state the number of the last generation and the evaluations, and never a count of generations.
- **The evaluation limit as an exact count.** It is an upper bound. The result states the evaluations that were run.
