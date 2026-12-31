# Unit 002/10 — Measurements and limits

## Purpose

The limits of the milestone get their numbers, and its measurements are taken and recorded: the stress runs at the three new ceilings, the stress tests of the library, the one target of the milestone, and the two costs that it states. Afterwards each provisional value of the RFC's table "Limits" is held by a run on the three platforms or is reported as not held, the table of limits and the page of measurements say what was found, and the architect has what the decisions on the provisional values need.

## Background

- **The stress runs.** `joint-tests/src/bin/stress.rs` is the program of the five runs of the first milestone, each driven with `step` through generations 0, 1 and 2. `tools/gate.py` names them in `STRESS_RUNS`, gives each half an hour, and reads from each a line of a fixed form, which names three generations. `.github/workflows/long.yml` has one job `stress` for each platform, with a time limit that is written for five runs, and `tools/checks/workflows.py` with its self-tests holds that limit against what the gate allows.
- **The benchmarks.** The package `benches` has the programs `engine`, `math` and `rng`, and a harness in `benches/src/harness.rs` that reads the clock in one reviewed place: 3 runs to warm up, 11 under the clock, the median with its spread. `python3 tools/gate.py bench` runs every program of the package.
- **The pages.** `docs/src/reference/limits.md` has the limits of the first milestone and its stress runs. `docs/src/project/measurements.md` has the first measurements, among them the engine's own time at populations of 100, 1,000 and 10,000.
- The outcome of the first milestone left as its third debt: the page of measurements rounds its percentages against gefe, by a point at most, and does not say so.
- Unit 01 left three programs in the package of benchmarks: the walk of the sample, the start of the threads of a batch, and a first reading of criterion 14. The architect decided with the review of unit 01 which stay: `thread_start` and `report` stay, and `walk` is removed by this unit, because it carries a copy of the rule of its own, and the RFC has its figures under "What the check first found". Since unit 09 the package of joint tests depends on `gefe`.

## RFC and requirements

- RFC 002, sections "Limits", with its three points; "Tools and gates", the row G3; "Joint tests, examples and benchmarks", the point on the benchmarks; "The builder and the presets", the last point below the presets; "What the units are told beyond the tables": the points on criterion 14, on criteria 15 and 18, and on the rule of the sample; "Testing and verification": "Stress" and "Measurements".
- Acceptance criteria 13, 14, 15 and 18 of M2; of 18, what the check evaluations cost. Rules E6 and E7 of the milestone. The third debt of the first milestone.
- Requirement rows: TEL-08, ENG-17, and of the rows that are met again: VER-11, SAF-21, QLT-03.
- Records: [ADR-0015](../../../docs/src/adr/0015-parallel-evaluation.md), [ADR-0016](../../../docs/src/adr/0016-observation-and-telemetry.md), [ADR-0022](../../../docs/src/adr/0022-limits.md), [ADR-0032](../../../docs/src/adr/0032-measurement-and-allowances.md), [ADR-0033](../../../docs/src/adr/0033-ci-and-gates.md), [ADR-0037](../../../docs/src/adr/0037-evaluator-checks-and-isolation.md).
- Threats: TH-25, TH-26.

## What changes

- The stress runs of the three new ceilings: the program of the stress runs, `joint-tests/src/bin/stress.rs`, with its tests; `tools/gate.py` with `tools/test_gate.py`; `.github/workflows/long.yml`, and `tools/checks/workflows.py` with `tools/checks/test_workflows.py`, as far as G3 needs them.
- `crates/gefe/`: the stress tests of the library, as tests of the crate.
- `benches/`: the manifest, by `gefe`; the programs of the three measurements; of the three of unit 01, `thread_start` and `report` stay and `walk` is removed, with its row in the table of `benches/src/lib.rs`.
- `docs/src/reference/limits.md` and `docs/src/project/measurements.md`. In `docs/src/project/development.md`, what the page says today of the gate `stress` and its job, and nothing else.
- The manifest of the workspace and `Cargo.lock`, where they change. `CHANGELOG.md`.

**Reviewed before the main branch: the whole unit.** It changes a script that a gate runs and a workflow of CI (G3). The request names a commit that the main branch does not hold yet.

## What must not change

As in the README. The five stress runs of the first milestone, their values and their lines. The harness of the benchmarks, with its one place for the clock and its numbers of runs. No code of a crate is changed to meet a target or an allowance: a miss is reported. **No value of a limit is changed by this unit.** A value that does not hold is reported, and the architect decides it: a value that fails its stress run on one platform is lowered for all three, through the RFC.

## Required implementation

1. **G3, the three stress runs:** `threads`, `history` and `answers`, in the program of the stress runs that the first milestone has, each by itself, with a line of the form that the gate reads. The gate asks each run for its own number of generations, where it asked every run for three: three for `threads` and `answers`, and for `history` as many as fill the history. The three join the job `stress` of `long.yml`, whose time limit follows its rule as before: half an hour for each run, after the build. The run `threads` holds the stack of a worker.
2. **The stress tests of the library** (criterion 13): a stop at every point of a run; a population in which every candidate is invalid; a long run in which the engine and the outcome hold no more than their configuration allows; the ceiling of the time limit, accepted at its value and refused one beyond; the comparison of elapsed time near that ceiling, on the test's clock.
3. **Criterion 14,** as the RFC defines the measurement. The pass that builds a report is the two functions of `gefe-core` that build one, `GenerationReport::first` for generation 0 and `GenerationReport::next` for a later generation. The benchmark calls each by itself on a population of 100, of 1,000 and of 10,000, and sets its time against the engine's own time for a generation at that size, as the page of measurements has it since the first milestone, on a development machine. The share is the first divided by the second.
4. **Criterion 15:** evaluation on threads beside evaluation in sequence, for evaluators of three costs: one that calls the square root of `gefe-math` 16 times for a candidate, one 1,024 times and one 65,536 times. A cost is stated as that number, and the page gives the time of one evaluation beside it, as measured.
5. **Criterion 18:** the check evaluations as a share of the time of a run, at the three sizes of population, for evaluators of the three costs, on 1, 2 and 8 threads.
6. **The presets against the default allowance:** a run with each preset, for an evaluator of each of the three costs.
7. **The size of a full history in memory:** 65,536 reports, as a number that the page of measurements states.
8. **The table of limits:** a row for each limit of the RFC's table, with its kind, how it is held, its value and what set it; the stress runs of the milestone, each with its time and its peak of memory on each platform. Beside the fixed number, the table states the rule of the sample: it is the second of the three places that the RFC names for it.
9. **The page of measurements:** a section for each measurement, with the commit, the date, the compiler, the machine and the conditions; and a sentence that says how the page rounds, and in whose favour.

## Required tests

- **Criterion 13, the stress tests of the library** (`// trace: VER-11 TH-26`), each as a test of `gefe`:
  - a stop request at every look of a run, in sequence and on threads: each leaves a whole number of generations, and the search holds what the last completed generation gave (`ENG-16`, `INV-07`);
  - a population in which every candidate is invalid: the run ends at its limit, has no champion, and counts every fault (`ENG-12`, `SAF-19`);
  - a long run in which the engine and the outcome hold no more than their configuration allows: the population, the history at its step, and nothing that grows with the generations beyond them (`INV-10`);
  - the time limit at its ceiling and one nanosecond beyond, and the comparison of elapsed time for readings of the test's clock just below the limit, at it and above it, near the ceiling: no value overflows (`LIM-time-limit`).
- **The self-tests of the gate and of the workflow** for G3, in the manner of those that hold the five runs: a run that is missing fails the gate; a run whose line names another number of generations than the gate asks of it fails; a run of the first milestone is still asked for three; the time limit of the job is what its rule gives for eight runs.
- **Each new stress run** ends within the stress allowance, 30 minutes and 8 GiB, on each of the three platforms, and writes its line, with its ceiling and the generations that it completed.
- **The benchmarks** build, run and end with status 0 through the gate. A benchmark is no test, and has no trace line.
- **The page against the output:** every figure of the two pages is in the output that the request quotes, and a figure that was computed from two others says how.

## Required documentation

The table of limits and the page of measurements, as points 8 and 9 have them. The page for contributors: the runs of the gate `stress`, where it lists them. For criterion 14: the share at each size, against 5%. For criterion 15: from which cost of a batch evaluation on threads pays, as measured, in a form that the guide of unit 11 can quote. For criterion 18: the share for each size, cost and number of threads. Each program says at its head what it measures and what its figure contains.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 13. The stress tests that need only the library pass, with the text that the plan has | `python3 tools/gate.py stress --ci`, in the run of `long.yml` on the three platforms that is started by hand on the branch of the unit; `python3 tools/gate.py stress` on the builder's machine; `python3 tools/gate.py test`, for the stress tests of `gefe` |
| 14. The pass that builds a generation report is at most 5% of the engine's own time for a generation, at each of the three sizes (TEL-08) | `python3 tools/gate.py bench`, and the page of measurements |
| 15. Parallel evaluation is measured against evaluation in sequence, for evaluators of three stated costs | The same |
| 18, second part. What the check evaluations cost is measured | The same |
| E6. Every limit that the milestone builds is in the table of limits, with its value and what set it | `python3 tools/gate.py docs`; the table; the tests of units 05 to 07 that name each limit by its trace name |
| E7. The measurements are recorded, each against its target or allowance | The page of measurements |
| The third debt of the first milestone: the page says how it rounds | The page of measurements |
| The scripts and the workflow hold | `python3 tools/gate.py rules`; `python3 tools/gate.py prepush` |

## Prohibited shortcuts

As in the README, and: no workload that is chosen because it meets the target; no run that is repeated until it passes, without every run in the request; no figure from another machine or another commit than the page names; no figure that is rounded in gefe's favour; no ceiling that is tested below its value; no stress run of two ceilings at once; no stress test that waits for a time; no clock in a benchmark outside the harness.

## Modules and boundaries

As in the README. The benchmarks are in `benches`, and nothing depends on that package. A stress test that needs the test's clock is a test of the crate `gefe`, because the clock is private to it. The workflow calls the gate, and checks nothing itself.

## Compatibility

As in the README. The values of the limits are fixed with release 0.1.0. The ceilings of the history and of the stated answers can be raised later, and never lowered: the RFC of the next milestone is held to them.

## Security

Threats TH-25 and TH-26. The run at the ceiling of the threads is what holds the stack of a worker on each platform. Each ceiling holds alone, and the table of limits says that a run at two ceilings is not thereby supported. No page records a host name, an account name or a path of the machine.

## Known risks

- **The number of generations of each run is the RFC's** (G3): three for `threads` and `answers`, as for the runs of the first milestone, and for `history` as many as fill the history. A run that does not end within the stress allowance lowers its ceiling for all three platforms, and is no reason to change a number of generations.
- The run `history` completes 65,535 generations after generation 0 where the step is 1, on a problem whose evaluation is cheap, within half an hour on each platform. Where it does not, that is a finding for the value, and the run is not made shorter.
- A share above 5% for criterion 14 is a finding. Report it with the figures, and change neither the engine nor the workload. The engine's own time on the page of measurements includes the building of the engine and of the first population, as that page says: the share is taken against the figure as it stands there, and the page says so.
- A thousand threads with a stack of 2 MiB each are 2 GiB of addresses, and a hosted machine may refuse a thread below the ceiling. A refusal is a finding for the value, and no reason to lower the run.
- The development machine does other work beside a run. The page names the conditions, and a figure is compared only with one that was taken beside it.
- Machines for macOS are scarce on the service. One run of `long.yml` for the review, and none in a burst.

## Required evidence

As in the README, and: the output of each benchmark and of each stress run, with the machine and the conditions; the run of `long.yml` with its number, and the time and the peak of memory of each stress run on each platform; for each provisional value of the RFC's table "Limits", whether it held, and what was measured; the duration and the peak temperature of each heavy run.

## Form of the review request

As in the README. The request names a commit that the main branch does not hold yet.
