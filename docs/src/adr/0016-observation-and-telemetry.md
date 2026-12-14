# ADR-0016: Observation and telemetry

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-17. Settles conflict X-24
- **Requirements:** TEL-01, TEL-02, TEL-03, TEL-04, TEL-05, TEL-07, TEL-08, ENG-20
- **Related:** [ADR-0005](0005-engine-control.md), [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0018](0018-dependencies-and-features.md); [Execution](../design/execution.md#observation)

## Context

The sources observe a run in two ways (conflict X-24): through hooks and observers in SRC-A and SRC-C, where SRC-C lists eleven hooks, and through logging and metrics crates inside the core in SRC-B.

The owner asks for fitness progression and diversity in the output (TEL-01). No source defines a diversity measure. The core layer has no clock and no output (D-06).

## Decision

### The library is silent

No crate of gefe's libraries writes to a terminal, a log or a file on its own. There is no logging crate, no metrics crate and no global state (TEL-04).

### Observation is data that is returned

1. **Every generation returns a report** ([ADR-0005](0005-engine-control.md)), in four groups. Of the run: the number of the generation, and the evaluations so far. Of the batch: how many individuals were evaluated, how many of them are valid, and the faults by kind. Of the population: the number of valid individuals, the number of distinct fitness values among them, and the best, median, worst and mean value of the first objective. Of the champion: its identifier and its value, whether its fitness improved in this generation, and for how many generations it has not. The fields are listed in [Core Model](../design/core-model.md#the-generation-report).
2. **Between two generations, the caller can read everything**: the population, best first, and the champion.
3. **The run driver takes one observer**, a function that is called with each report. A caller who needs more control writes the loop of the protocol directly, which is a few lines.
4. **A collector keeps individuals that the population loses.** It belongs to the engine, which offers it every evaluated individual ([ADR-0005](0005-engine-control.md)).

This replaces lifecycle hooks. The moments that SRC-C's hooks mark are the lines of the caller's own loop. TEL-03 is changed accordingly: its objective, that a caller can observe a run, is kept.

### Diversity

The measure of the first design is the number of distinct fitness values among valid individuals, shown with the number of valid individuals. It needs no knowledge of the representation and costs one pass over a sorted population. A measure on genotypes is a later addition for each representation ([Deferred Functionality](../design/deferred.md)).

### Time and memory

- The driver measures time, since the core layer has no clock: for the run and for each generation. Times are recorded in the environment part of a result, never in the part that is compared ([ADR-0017](0017-artifacts-and-persistence.md)).
- Memory use is not measured in the first design. The standard library offers no portable way to ask for it, and the alternatives need platform calls or `unsafe` code. What bounds memory is stated instead ([ADR-0022](0022-limits.md)). This defers one item of TEL-02.

### Provenance

An individual carries its identifier, the generation it was born in, and the identifiers of its parents. A candidate in a result carries these, and the result carries the fault counts of the run (TEL-07). An individual is evaluated in the generation of its birth, and it can become champion or enter an archive only then, so no second generation number is recorded. A full ancestry would need every individual of every generation to be kept, which has no bound in the size of the population, so it is not kept (ENG-20).

### What the commands write

- Progress goes to the standard error stream: one line for each generation, or less often.
- The result goes to the standard output stream or to a file ([ADR-0019](0019-entry-points-and-jobs.md)).
- A command can write a progress file: one JSON line, with a timestamp, for each report that the history keeps ([ADR-0005](0005-engine-control.md)). Other tools can follow it (VIS-19).
- No line of progress or of a record contains a data row, the content of a file, an environment variable, or a path beyond a file name (TEL-05).

## Options considered

1. **Lifecycle hooks with defaults that do nothing (SRC-C).** Familiar from other frameworks. A hook is a call into foreign code from inside the engine: it needs rules for what it may touch, for errors and for panics, and each of eleven hooks would need them.
2. **A logging facade in the libraries (SRC-B).** Standard in applications. Global state, a dependency in the core, and text where a caller needs data.
3. **Reports returned by the protocol, and one observer in the driver.** Chosen. The engine calls nothing.
4. **A stream of events over a channel.** Decouples the observer. Needs threads or a queue, and an order that has to be specified.

For diversity: a genotypic distance needs a metric for each representation and is quadratic in the population unless sampled. The distinct count is defined for every representation today.

## Consequences

- Observation costs one pass over the population in each generation, whether or not anyone looks. It was not measured. A benchmark is defined with the performance targets (Q-35), and TEL-08 is verified by it.
- An observer cannot change the run. A caller who wants to intervene writes the loop.
- Telemetry backends stay in the backlog (TEL-06). The progress file is the point where other tools connect.

## How it could be misread

- **"Distinct fitness values" as diversity of solutions.** Two different candidates can have the same fitness. The output uses the literal name, and the glossary says what it does and does not show.
- **Mean and median "of the population".** They are taken over valid individuals. Every table shows the count of valid ones in the same row.
- **`improved` as "the champion changed".** Where ties go to the newer individual, the champion can change without a better fitness. `improved` speaks of the fitness alone, and the identifier of the champion is a field of its own.
- **Elapsed time as part of the result to compare.** Time is in a part of the result that the result digest does not cover, and the summary sets it apart.
