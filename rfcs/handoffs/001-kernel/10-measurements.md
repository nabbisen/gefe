# Unit 001/10 — Measurements and limits

## Purpose

The first benchmarks, the stress run of each ceiling of a size, and with them the values of the limits. Afterwards every limit of M1 has a number that a measurement or the arithmetic set, and the table of limits says which.

## Background

The four crates and the joint tests are complete. The ceilings of sizes are constants at the provisional values of the RFC. `benches` is an empty package. `gate.py stress` and `gate.py bench` exist, and have nothing to run yet. The workflow of the long gates, `long.yml`, has no job of `stress`, because such a job could not pass.

## RFC and requirements

- RFC 001, sections "Limits", "Benchmarks", "Joint tests, and the example" for the program `stress`, and "CI" for the memory of the runners.
- Acceptance criteria 12 and 13 of M1. Rules E6 and E7.
- Requirement rows: ENG-20, SAF-21, VER-11, QLT-02, QLT-03.
- Records: ADR-0022, ADR-0032, ADR-0033.
- Threat: TH-26.

## What changes

New: the harness and the workloads of `benches/`; the program `stress` of `joint-tests`; `docs/src/reference/limits.md`; `docs/src/project/measurements.md`.

Changed: the values of the five public constants of the ceilings in `gefe-core`, `gefe-engine` and `gefe-ga`, where a provisional value did not hold; `.github/workflows/long.yml`, by the job of `stress` on the three platforms with the comment at its head, and nothing else; `tools/checks/workflows.py` and `tools/checks/test_workflows.py`, by the gate `stress` and nothing else; `docs/src/project/development.md`, by its sentences on the job of `stress`; `docs/src/SUMMARY.md`; `CHANGELOG.md`.

**Reviewed before the main branch: the job of `stress` in the workflow of the long gates, with the gate `stress` in the check of the workflows.** It is a commit of its own, and the request names it.

## What must not change

As in the README. Apart from the constants of the ceilings, the four crates are not changed. No script under `tools/` is changed, but for the check of the workflows as item 5 says.

## Required implementation

1. **The harness of `benches`**: it runs a workload a fixed number of times after a warm-up, and reports the median and the spread, as a table and as one line of JSON. It reads the monotonic clock in one place, which is one of the two reviewed exemptions.
2. **The workloads**: the generator, for 64-bit draws and for bounded draws; `sqrt` and `ln` beside the platform's functions, in the one module that may call them; the engine's own time for each individual and generation, with an evaluator that costs nothing, at populations of 100, 1,000 and 10,000. Each benchmark program is a binary target of `benches`: `gate.py bench` builds and runs every one of them, and fails where there is none.
3. **The program `stress`**, with the name of one ceiling as its argument: `population`, `offspring`, `tournament`, `genotype-length`, `objectives`. Each run sets that limit to its ceiling and every other setting to the base of the RFC, and is driven with `step` through generations 0, 1 and 2. A name that it does not know ends it with an error and a status that is not 0. It takes the value of a ceiling from its public constant. It prints the ceiling that it ran and the generations that it completed. It reads no clock: the gate measures its time. It is the binary target `stress` of `joint-tests`, in `joint-tests/src/bin/stress.rs`.
4. **The values of the ceilings.** A value that does not end within the stress allowance on each of the three platforms is lowered until it does. The value that held becomes the constant. One relation is kept: `MAX_OFFSPRING` is never set below `MAX_POPULATION` (RFC 001, beside the five ceilings), and the build refuses it.
5. **The job of `stress` in `long.yml`**: on each of the three platforms, as a job of its own, named `stress on` and its runner, with a time limit that outlasts what the gate allows its runs and half an hour more for the copy, the toolchain and the build. The workflow held such a job until 2026-12-20, when it could not pass and was taken out ([ADR-0046](../../../docs/src/adr/0046-what-starts-a-gate.md)). It comes back with this change: the gate `stress` in the list `GATES` of the check; the row of `long.yml` in the table of the workflows that a self-test holds; the self-test that the time limit of the job outlasts what the gate allows, and the gate in the self-test that compares the lists of the check with those of the gate script. The job and these tests are those of the history of the repository, before the change that took them out. These say today that there is no such job, and change with it: the comment at the head of `long.yml`; the comment above `GATES` in the check; in the page for contributors, the row of `long.yml` in the table of what runs in CI, the row of `stress` in the table of the gates, and the sentence on the job of `stress`.

## Required tests

- **The stress runs**, one for each of the five ceilings, each as a process of its own, through `gate.py stress`: on the developer's machine through the guard, and on the three platforms through `long.yml`, started by hand on the branch of the unit.
- **`stress` with a name that it does not know** ends with an error. `gate.py stress` fails when one of the five runs did not run, and when a run is above the stress allowance.
- **The harness**: its median and its spread, on given numbers.
- **The benchmarks** through `gate.py bench`, through the guard. A run in which the temperature passed the threshold is void, and is repeated after cooling.
- **Each ceiling again, at its final value** (`// trace: LIM-population` and the others): the tests of units 05, 07 and 08 that accept the ceiling and refuse one beyond pass with the constants as they now are.

## Required documentation

- **`docs/src/reference/limits.md`, the table of limits**: for each of the eight limits its kind, its mechanism, its value, and what set it: the stress run with its time and its peak of memory on each platform, or the arithmetic. It says that each ceiling holds alone, and that a run at two ceilings is not thereby supported. It names entry 2 of the [Residual Risks](../../../docs/src/project/residual-risks.md).
- **`docs/src/project/measurements.md`, the page of measurements**: each benchmark with its result, the commit, the date, and the machine it was taken on, described without a name that identifies it. The comparison with the measurements of stage S2 for the generator and the square root ([Architecture](../../../docs/src/design/architecture.md#evidence)).
- In the page for contributors: how the benchmarks and the stress runs are started.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 12. The first measurements are recorded: the generator, the two math functions beside the platform's, and the engine's own time for each individual and generation at three sizes of population | The page of measurements, with the output of `python3 tools/gate.py bench` and the machine |
| 13. Each ceiling of a size is run by itself as a stress run, with `step`, for at least two generations after the first evaluation, on a problem whose evaluation is cheap. Each run stays within the stress allowance, and its peak of memory is recorded. Running two ceilings together is not thereby supported, and the table of limits says so | The run of `long.yml` on the three platforms, with the last line of `gate.py stress` from each; the table of limits |
| E6. Each limit has its value, set as the record has it, and is in the table of limits. Each is tested where the setting is made | The table of limits; `python3 tools/gate.py test` |
| E7. The benchmarks are in the repository, and their first results are recorded with the machine. The stress allowance holds on each platform | The page of measurements; the runs of `long.yml` |

## Prohibited shortcuts

As in the README, and: no ceiling that is raised above its provisional value; no stress run that sets two limits to their ceilings, or fewer generations than three; no measurement that is taken while another heavy run is at work; no result that is rounded in favor of gefe; no claim about speed without the benchmark that shows it.

## Modules and boundaries

As in the README. The benchmarks and the program `stress` use the four crates as a caller does: through their public items only.

## Compatibility

As in the README. A ceiling that is lowered here changes what a constructor refuses. Nothing is released, so no caller is broken.

## Security

Threat TH-26. The macOS runner has less memory than the stress allowance names, so a ceiling of a size is in effect bounded by what that runner has.

## Known risks

- A first result that is worse than the measurement of stage S2 by more than half is examined before the milestone is accepted. Report it, with what you found, and do not tune the benchmark.
- A stress run on a shared runner varies in time. A run above its allowance is run once more, and one that is above it twice is a finding.
- If a ceiling has to be lowered far below its provisional value, stop and ask before lowering it: the design of that limit may be wrong, and not its number.

## Required evidence

As in the README, and: for each stress run on each platform, its time and its peak of memory; for each heavy run on the developer's machine, its duration and its peak temperature; each value that was lowered, with the runs that led to it.

## Form of the review request

As in the README. The request names the commit with the job of `stress`, which the main branch does not hold yet.
