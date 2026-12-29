# Architecture

*Established in stage S2, architecture and technical design. Status: **proposed**, and reviewed by the owner on 2026-12-15, who took every decision that the design put to the owner. The owner authorizes the architecture as a whole at the startup gate, which is the owner's word that work on the first milestone may start. No implementation exists.*

This page describes the architecture as a whole. The decisions behind it, with the options that were compared, are in the [Architecture Decision Records](../adr/README.md). Three further pages give the detail:

- [Core Model](core-model.md): the data structures and traits that everything else is built on.
- [Representations and Evaluation](representations.md): GA, the expression language, the four GP forms, symbolic regression.
- [Execution](execution.md): drivers, observation, artifacts, entry points, jobs, data input.

Stage S3 reviewed this architecture for safety and built on it: [Safety Design](safety.md), [Threat Model](threat-model.md), [Testing Strategy](testing.md), and the [Security and Reliability Review](security-review.md), which lists what it changed here.

What is left out on purpose is in [Deferred Functionality](deferred.md). The words used here are defined in the [Glossary](../reference/glossary.md), which is normative.

## In brief

1. **Four layers.** A core layer that computes, a run layer that executes and records, a review layer that reads records, and adapters. Dependencies point downwards only.
2. **The core layer is pure.** It builds without the standard library, without `unsafe`, and without any third-party crate. It cannot read a clock, a file or an environment variable.
3. **The vocabulary is apart from the engine.** `gefe-core` holds types and traits. The engine is one crate that uses them, beside the representations, and neither side depends on the other.
4. **A search proposes, and is told.** The engine never calls an evaluator. Whoever drives it decides how candidates are evaluated: in sequence, on threads, or elsewhere.
5. **Every built-in candidate is evaluated in one small language** that cannot loop, whose cost is known before it runs, and whose every intermediate value is checked.
6. **What is shown is what was computed.** No operation is quietly redefined, an invalid candidate has no fitness instead of a penalty, and only simplifications that are exact are applied silently.
7. **A run is determined by four things**: the gefe version, the configuration, the data and the seed. The generator, the sampling routines and the math functions are gefe's own code for that reason.
8. **Records are the boundary.** The side that searches writes artifacts. The sides that show, check and hand over read them, and contain no search code.
9. **Three entry points, structurally separate**: the Rust API, an experiment command that is bounded by fixed caps, and governed execution under a policy. No switch turns one into another.
10. **Few dependencies.** The library has none by default. Writing result files brings five packages, and the commands five more.

## Layers and crates

```text
              adapters (not scheduled)
                       |
   gefe-cli        gefe-job               gefe-viewer
      |               |                        |
      +-------+-------+                   gefe-review
              |                                |
            gefe ------------+                 |
              |              |                 |
              |          gefe-gate       gefe-report
              |              |                 |
              |              +--------+--------+
              |                       |
              |                 gefe-artifact
              |                       |
   +----------+-----------------------+-----------+
   |  gefe-engine   gefe-ga   gefe-gp   gefe-sr   |   core layer:
   |          gefe-core            gefe-expr      |   no standard library,
   |                   gefe-math                  |   no unsafe, no third-party crate
   +----------------------------------------------+
```

The picture is simplified. The exact dependencies of each crate, the six rules that a tool checks, and the one that waits for the first adapter, are in [ADR-0002](../adr/0002-workspace-layout.md).

| Layer | Crate | Responsibility |
|---|---|---|
| Core | `gefe-math` | Math functions computed in software |
| | `gefe-core` | The vocabulary: random streams, objectives and fitness, faults, the traits of a search |
| | `gefe-engine` | The evolutionary engine: population, selection, replacement, stop rules |
| | `gefe-ga` | GA genotypes and operators |
| | `gefe-expr` | The expression language: programs, interpreter, text, exact simplification |
| | `gefe-gp` | GP in tree, grammar, linear and graph form |
| | `gefe-sr` | Symbolic regression: data, error measures, the archive and the front |
| Run | `gefe-artifact` | Every file format: reading, writing, digests, and the verification of a directory |
| | `gefe-gate` | Validation by gates |
| | `gefe-report` | Everything rendered for people |
| | `gefe` | The library users depend on: facade, presets, run drivers and the bundled problems |
| | `gefe-cli` | The experiment command, `gefe` |
| | `gefe-job` | Governed execution, and the command `gefe-job` |
| Review | `gefe-review` | Review, the export of a bundle and the check on receipt, with the commands `gefe-review` and `gefe-check` |
| | `gefe-viewer` | The interactive viewer |

A crate is created by the milestone that gives it its first content. Phases 1 and 2 of the [Implementation Plan](../project/implementation-plan.md#crates-by-milestone) create nine of the fifteen.

## The nine areas

The owner asked for responsibilities and boundaries in nine areas. Each has a home.

| Area | Home | Decided in |
|---|---|---|
| Shared evolutionary engine | `gefe-core` for the protocol and the vocabulary; `gefe-engine` for the engine | [ADR-0004](../adr/0004-core-abstraction.md), [ADR-0005](../adr/0005-engine-control.md) |
| GA algorithms and representations | `gefe-ga` | [ADR-0013](../adr/0013-ga-genotypes-and-operators.md) |
| GP in tree, linear, grammar and graph form | `gefe-gp`, one module for each form | [ADR-0011](../adr/0011-tree-gp.md), [ADR-0012](../adr/0012-linear-grammar-graph-gp.md) |
| Evaluators and symbolic regression | The evaluator trait in `gefe-core`; the interpreter in `gefe-expr`; the application in `gefe-sr` | [ADR-0009](../adr/0009-numerics.md), [ADR-0010](../adr/0010-expression-language.md), [ADR-0014](../adr/0014-symbolic-regression.md) |
| Guardrails and validation | Limits and budgets where they are enforced: `gefe-expr`, `gefe-gp`, `gefe-engine`. The gate vocabulary in `gefe-core`, the gates for expressions in `gefe-sr`, their running in `gefe-gate` | [ADR-0010](../adr/0010-expression-language.md); stage S3 |
| Job execution, cancellation and resource governance | Stop rules in `gefe-engine`; time, threads and stopping in the drivers of `gefe`; admission and the runner in `gefe-job`, with the formats of policy and records in `gefe-artifact` | [ADR-0005](../adr/0005-engine-control.md), [ADR-0015](../adr/0015-parallel-evaluation.md), [ADR-0019](../adr/0019-entry-points-and-jobs.md); stage S3 |
| Telemetry and reproducibility | Random streams and generation reports in `gefe-core`; math in `gefe-math`; time in the drivers; digests in `gefe-artifact` | [ADR-0006](../adr/0006-random-numbers.md), [ADR-0016](../adr/0016-observation-and-telemetry.md), [ADR-0017](../adr/0017-artifacts-and-persistence.md) |
| Artifacts, CLI, visualization and GUI | `gefe-artifact`, `gefe-report`, `gefe-cli`; `gefe-review` and `gefe-viewer` | [ADR-0017](../adr/0017-artifacts-and-persistence.md), [ADR-0019](../adr/0019-entry-points-and-jobs.md); the viewer follows decision D-10 |
| Production integrations and external interfaces | Adapters: a crate and a binary each, over `gefe-job` only. None is scheduled | [ADR-0002](../adr/0002-workspace-layout.md); decision D-04 |

## Properties that are checked

The boundaries are worth what checks them. Each property below is checked by a tool, not by review.

| Property | Checked by |
|---|---|
| The core layer has no third-party dependency | `cargo tree` in CI |
| The core layer uses no standard library | A CI job builds it for a target that has none |
| The core layer has no `unsafe` | `forbid(unsafe_code)` in each crate |
| The engine and the representations do not know each other; GA and GP do not know each other | `cargo tree` |
| The expression language depends on the math functions only | `cargo tree` |
| The artifact, gate, report and review crates contain no search code | `cargo tree` |
| The experiment command and governed execution do not contain each other | `gefe-cli` has no library target; `cargo tree` |
| An operator cannot be paired with a genotype it would break | The compiler; a test that expects the error |
| A selection cannot name an individual that does not exist | The compiler: a rank carries the mark of the view it was made from, and only the ranking makes a view |
| No trait bound depends on a feature | The workspace has one feature, and it adds crates only |

## Dependencies and features

Decided in [ADR-0018](../adr/0018-dependencies-and-features.md).

| Where | Third-party crates at run time |
|---|---|
| The core layer | None |
| The library `gefe`, by default | None |
| The library `gefe` with its feature `artifact` | `serde_json` and what it is built on: five packages |
| The commands `gefe` and `gefe-job` | The above, and `clap` without default features: ten packages |

The workspace has one Cargo feature: `artifact`, on the library `gefe`, off by default. It adds result files, summaries and validation records. No feature removes anything, changes a bound, or relaxes a check.

Four small, fully specified pieces of code are carried instead of taken from crates: the random generator, the math functions, SHA-256 and the CSV reader. The first three are held to a reference implementation by tests, and the reader to its written rules.

## How a run flows

```text
definition + seed
      |
      v
   engine.ask() ----------> genotypes (a batch)
      ^                          |
      |                          v
      |                  driver: map and evaluate each
      |                  (sequence or threads; results by index)
      |                          |
   engine.tell(evaluations) <----+
      |
      v
   generation report ---> observer; stop rules; clock and stop request
      |
      v  (when a stop rule holds)
   result: definition, outcome, history, candidates
      |
      v
   gates (gefe-gate) ---> validation record for each candidate
      |
      v
   artifact (gefe-artifact) ---> summary (gefe-report)
```

1. A run starts from a definition and a seed. Every random choice in it draws from a stream that is derived from the seed, the generation and the slot of the individual concerned; the choice of the candidate that a driver evaluates a second time, from the seed and the generation ([ADR-0047](../adr/0047-the-check-sample.md)).
2. The engine proposes a batch of genotypes. The driver maps and evaluates them; a candidate that fails is invalid and counted, and the run goes on.
3. The engine is told the evaluations, offers every evaluated individual to its collector, forms the next population by its scheme, and returns a report.
4. The driver checks the stop rules that the run counts itself, and the two that come from outside: the clock and a stop request.
5. The result records everything that determines the computation, apart from everything that does not. One digest over the first part is the value to compare between two runs.
6. Candidates are validated by gates, the result is written once, and the summary for people is rendered from the written result.

## Evidence

The checks below were run while the architecture was designed: on one machine, x86-64 Linux, with rustc 1.100.1, without network access, on 2026-12-14. Their sources are exploratory and are not in the repository. Each check becomes a test when the code it concerns is written.

Timings were taken on a machine under other load, and are indications.

| # | Check | Result |
|---:|---|---|
| 1 | Float functions without the standard library: test programs compiled for a target that has none | `sqrt`, `floor`, `trunc`, `powi` and fused multiply-add are not available on stable Rust. `abs`, `copysign`, `is_finite`, `total_cmp` and `to_bits` are |
| 2 | The processor's square root without `unsafe` | Not reachable: the intrinsic needs `unsafe`, or a build setting for the whole crate |
| 3 | The generator against a published implementation | 100,000 output words equal to those of `rand_chacha` 0.10.0 from the same key |
| 4 | Speed of the generator | 4.2 ns for a 64-bit value; 4.0 ns for a bounded draw; 73 ns to derive a stream and draw once. Each is the time of one loop that ran once, without a warm-up: 20 million draws, the bounded ones after the others and below a bound of 1,000 that the compiler saw. The figure for a bounded draw is below that for the 64-bit value which every bounded draw takes first, so it is no figure to compare a later one with |
| 5 | The search protocol on threads: a prototype engine without the standard library, driven in sequence and on 1, 2, 3 and 8 threads | Identical results every time: the run ended at generation 60 after 24,280 evaluations, with one invalid candidate contained. The prototype also builds for an embedded target and for WebAssembly |
| 6 | Cost of math in software over whole evaluations: 300 random expressions on 1,000 rows | Arithmetic only: no difference from the platform's functions. With `sin`, `cos`, `exp`, `ln`, `sqrt`: 1.13 to 1.23 times. With `tanh` and `pow` as well: 1.35 to 1.44 times |
| 7 | Cost of checking every intermediate value for finiteness | 1.5 times for arithmetic alone; 1.05 times with function calls |
| 8 | Square root in software | 7.1 ns against 1.4 ns for the processor's. Identical results on every input of the test |
| 9 | How often a random expression is undefined: the expressions of check 6 | With `ln` and `sqrt` in the set, 204 of 300 were undefined on at least one of 1,000 rows |
| 10 | SHA-256 in safe Rust, written for the check | Equal to four published values, computed with a system tool, and to `sha2` 0.11.3 on 20,301 inputs. 429 MiB per second against 2,631 |
| 11 | A sketch of the core layer: one engine with two GA genotypes (real vector, permutation) and four GP forms (tree, grammar, linear, Cartesian) | Every search ran and reached its target or its limit. Every result was identical in sequence and on 3 threads, and in three separate processes. The best individual never got worse under the schemes that keep it. All invariants of the final populations held |
| 12 | The sketch without the standard library | Its six library crates build for an embedded target |
| 13 | The sketch: an invalid pairing | One-point crossover on a permutation does not compile; the error names the missing implementation. Every trait of the sketch also works behind a pointer |
| 14 | The sketch: dependency direction | The engine depends on the vocabulary only. The GP and regression crates depend on the vocabulary and the expression language, and not on each other |
| 15 | Third-party crates as they are: manifests in the local registry cache | Licenses, dependencies, build scripts and minimum Rust versions as listed in [ADR-0018](../adr/0018-dependencies-and-features.md) |
| 16 | Tools on the development machine | Present: an advisory checker, a license and source checker, a fuzzer, a mutation tester, a feature-combination runner, an interpreter that detects undefined behavior. Not present: a coverage tool and a tool that checks API compatibility |
| 17 | The shapes that the review changed: selection by rank, collectors, the engine with and without a collector, limits checked against one report, an archive that is generic over the genotype. A sketch without the standard library | It compiles with `unsafe` forbidden. Selection and collectors also work behind a pointer |

One defect was found by sketching: a constructor that skipped the check of an unused argument, which the interpreter then read. It became a rule of the design ([ADR-0010](../adr/0010-expression-language.md)). One mistake was the architect's own: an expected hash value was typed from memory, wrongly. Reference values are now taken from a reference tool, and the testing strategy says so.

### Review

Before these pages were first committed, a second reviewer who had not written them read every page and record of this stage against the others, and compiled the traits to test what the text claims. The review reported 30 findings: 6 that would have blocked an implementer, 12 major and 12 minor. All 30 are corrected on these pages. Those that changed the design:

| Finding | Correction |
|---|---|
| The archive of symbolic regression had no way into a run, and its entries could not carry their provenance | Collectors: the engine offers every evaluated individual ([ADR-0005](../adr/0005-engine-control.md)) |
| The front was described by two procedures that differ | One definition, with its tie rules ([Representations and Evaluation](representations.md#the-front)) |
| The canonical form was not canonical: the order of arguments depended on the numbering that it was meant to produce | An order on values, a procedure from the inputs to the output, and a stated promise with its limit ([ADR-0010](../adr/0010-expression-language.md)) |
| A report could hold an infinite mean, and a gene that is not finite could reach a result | An absent mean; search spaces as checks, and the fault `infeasible` ([ADR-0013](../adr/0013-ga-genotypes-and-operators.md)) |
| An unknown identifier was accepted in one record and refused in another | Refused in files; the Rust type is marked as open ([ADR-0008](../adr/0008-faults-and-errors.md)) |
| The rules for writing files excluded the files that grow | Exclusive creation, no rename, a rule for appended lines ([ADR-0017](../adr/0017-artifacts-and-persistence.md)) |
| The result digest covered validation records, which the definition does not determine | Validation is a part of its own, and is not compared |
| "Generations" was a number in one place and a count in another | The number of the last completed generation, everywhere ([ADR-0005](../adr/0005-engine-control.md)) |
| The objectives were given twice and never compared; a selection could return a rank that does not exist | Drivers compare; a rank that only the view of the call can make ([Core Model](core-model.md#the-parts-of-a-search)) |
| A result could not say that a part was the caller's own code, and a repeat could not know | Custom parts, which the repeat command refuses ([ADR-0017](../adr/0017-artifacts-and-persistence.md)) |
| A column name could change how a formula reads | Names are identifiers ([ADR-0020](../adr/0020-data-input.md)) |
| One seed fixed both the search and the split of the data | A split seed ([ADR-0014](../adr/0014-symbolic-regression.md)) |
| `produced_by` read as evidence; `rejected` had two meanings; a command shared its name with another program | A stated claim; the fault `infeasible`; the command `preview` ([ADR-0019](../adr/0019-entry-points-and-jobs.md)) |

A review of this kind finds what contradicts and what is missing. It does not show that the design is right, and the pages that follow in stage S3 review it again for safety.

### Not verified

- Results on any architecture other than x86-64. The promise is published for a platform only when tests on it show the same results (D-03).
- The speed-up of parallel evaluation, the cost of observation, and the speed of the flat tree. No claim is made on any of them.
- The run layer and the review layer. They were designed, not sketched.
- Whether the versions in the registry cache are the current ones.
- The claims about third-party tools and the academic references in the starting materials, as before ([Source Materials Review](../project/source-materials.md)).

## Decisions

| Topic | Record | Status |
|---|---|---|
| Workspace layout and dependency direction | [ADR-0002](../adr/0002-workspace-layout.md) | Accepted by the owner on 2026-12-15, with the names (D-07) |
| One vocabulary | [ADR-0003](../adr/0003-vocabulary.md) | Accepted |
| Core abstraction | [ADR-0004](../adr/0004-core-abstraction.md) | Accepted |
| Engine control, strategies, stop reasons | [ADR-0005](../adr/0005-engine-control.md) | Accepted |
| Random numbers | [ADR-0006](../adr/0006-random-numbers.md) | Accepted |
| Fitness and ordering | [ADR-0007](../adr/0007-fitness-and-ordering.md) | Accepted |
| Faults and errors | [ADR-0008](../adr/0008-faults-and-errors.md) | Accepted |
| Numerics | [ADR-0009](../adr/0009-numerics.md) | Accepted |
| Expression language, evaluation, simplification | [ADR-0010](../adr/0010-expression-language.md) | Accepted |
| Tree GP | [ADR-0011](../adr/0011-tree-gp.md) | Accepted |
| Linear, grammar and graph GP | [ADR-0012](../adr/0012-linear-grammar-graph-gp.md) | Accepted |
| GA genotypes and operators | [ADR-0013](../adr/0013-ga-genotypes-and-operators.md) | Accepted |
| Symbolic regression | [ADR-0014](../adr/0014-symbolic-regression.md) | Accepted |
| Parallel evaluation | [ADR-0015](../adr/0015-parallel-evaluation.md) | Accepted |
| Observation and telemetry | [ADR-0016](../adr/0016-observation-and-telemetry.md) | Accepted |
| Artifacts and persistence | [ADR-0017](../adr/0017-artifacts-and-persistence.md) | Accepted |
| Dependencies and Cargo features | [ADR-0018](../adr/0018-dependencies-and-features.md) | Accepted |
| Entry points and the job layer | [ADR-0019](../adr/0019-entry-points-and-jobs.md) | Accepted |
| Data input | [ADR-0020](../adr/0020-data-input.md) | Accepted |

"Accepted" is the architect's decision within the owner's direction. The owner sees every record and can reopen any of them. The architecture as a whole is authorized by the owner at the startup gate.

## Where the architecture departs from the sources

The starting materials were evaluated, not followed (PRN-09). Their objectives are kept; these are the places where the means differ.

| The sources | The architecture | Why |
|---|---|---|
| The engine below the representations, or above them | Beside them | Neither side then depends on the other, and the review layer needs no engine |
| An individual that varies and scores itself; or genes in a slice | Separate values for creating, varying, mapping and evaluating | One operator serves many problems, and invariants cannot be broken by generic code |
| Lifecycle hooks; logging in the core | Reports returned by the protocol, and one observer | The engine calls no foreign code |
| Standard generators, streams by thread | An own generator, streams by logical unit | The sources' generators are documented as non-portable, and streams by thread tie results to the thread count |
| A work-stealing thread pool in the core | Scoped threads in the run layer | The core has no threads, and the pool is a dependency |
| Protected operators; a penalty for failures | Undefined is undefined; invalid means no fitness | The formula shown is the function computed |
| An interpreter for each representation | One straight-line language | One place to bound and review |
| Simplification by algebra | Exact rules only; other forms are derived candidates | Algebra does not hold for floats |
| About fifteen named crates | Two at run time, outside the library's default build | Each dependency needs a recorded reason |
| One command with modes | Separate crates for experiments and governed execution | The owner excludes switches |
| TOML or JSON for configuration; CSV or JSON for data | JSON for everything gefe reads and writes, and CSV for data | One strict reader for every governed input |

## Requirements moved by this stage

Answering the design questions of this stage settled the rows that waited on them. The [Requirements](../project/requirements.md) page and the [Traceability Matrix](../project/traceability.md) carry the new status and, from this stage on, the record that designs each row.

| Row | Was | Is | By |
|---|---|---|---|
| ARC-11 Facade crate | Decide | Keep | [ADR-0002](../adr/0002-workspace-layout.md), [ADR-0018](../adr/0018-dependencies-and-features.md) |
| ENG-06 Generational and steady-state | Decide | Keep: steady state is the scheme "parents plus offspring" with few offspring | [ADR-0005](../adr/0005-engine-control.md) |
| GA-04 Domain mapping | Decide | Keep: it is the mapping of the core model, and it can fail | [ADR-0004](../adr/0004-core-abstraction.md), [ADR-0013](../adr/0013-ga-genotypes-and-operators.md) |
| GP-12 Flat trees | Decide | Keep | [ADR-0011](../adr/0011-tree-gp.md) |
| GP-16 Grammar input | Decide | Keep | [ADR-0012](../adr/0012-linear-grammar-graph-gp.md) |
| GP-20 Graph library and neural architectures | Decide | Decline | [ADR-0012](../adr/0012-linear-grammar-graph-gp.md) |
| API-06 Composable traits | Decide | Keep: generic, and usable behind a pointer | [ADR-0004](../adr/0004-core-abstraction.md) |
| QLT-06 Named dependencies | Decide | Change, into QLT-08 | [ADR-0018](../adr/0018-dependencies-and-features.md) |
| TEL-03 Hooks | Keep | Change: the objective is kept, the means is reports and one observer | [ADR-0016](../adr/0016-observation-and-telemetry.md) |

Four rows are met more narrowly than their text, and say so in their notes:

- **TEL-02 Run metrics.** Memory use is not measured in the first design ([ADR-0016](../adr/0016-observation-and-telemetry.md)).
- **SR-02 Data input.** Files are read as CSV; JSON input is deferred ([ADR-0020](../adr/0020-data-input.md)).
- **API-04 Limits in every configuration.** Limits have safe defaults. The seed has none in the Rust API: it is a required argument ([ADR-0019](../adr/0019-entry-points-and-jobs.md)).
- **ART-05 Data for views.** An artifact carries the front, the history and the results of checks, but no row of the user's data. A view that needs data points reads the data file again, and checks its digest first ([ADR-0017](../adr/0017-artifacts-and-persistence.md)).

One row of the architect's own was reworded. **SR-10 Reproducible split** said that the split is fixed by the seed. The split now has a seed of its own, so that runs with different seeds work on the same rows ([ADR-0014](../adr/0014-symbolic-regression.md)).

## What stays open

| Item | Who | When |
|---|---|---|
| The workspace layout, [ADR-0002](../adr/0002-workspace-layout.md), with the names (D-07) | The owner | Decided on 2026-12-15 |
| Trust in user-supplied evaluators (D-08), with the trust boundaries of [ADR-0021](../adr/0021-trust-boundaries.md) and the checks and the isolation of [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md) | The owner | Decided on 2026-12-15, on a revised request: trusted and guarded, with isolation as a milestone of its own |
| Supported platforms and minimum Rust version (D-09) | The owner | Decided on 2026-12-15: Linux first, macOS and Windows equivalent or as close as is possible through the 0.x versions, and a minimum Rust version that is looked at again as things change. How it is carried out is [ADR-0036](../adr/0036-platforms-and-rust-version.md), which the owner confirmed |
| Viewer technology (D-10) | The owner | Decided on 2026-12-15: the toolkit is chosen by a trial, when the viewer is planned |
| Trust boundaries, limits, policy, gates, review, audit, handoff, testing, code policies, supply chain | The architect, and the owner for the trust boundaries | Decided in stage S3: [ADR-0022](../adr/0022-limits.md) to [ADR-0030](../adr/0030-supply-chain.md). [ADR-0021](../adr/0021-trust-boundaries.md) by the owner on 2026-12-15, with D-08 |
| The residual risks that no design removes (D-12) | The owner | Decided on 2026-12-15, on a revised request: accepted, eight as lasting and three for a time, in a ledger ([Residual Risks](../project/residual-risks.md), [ADR-0038](../adr/0038-residual-risk-ledger.md)) |
| Milestones, first sets, allowances, CI, releases | The architect, for the owner's authorization (D-13) | Authorized on 2026-12-15, with a cut into eight phases that the owner confirmed, and that the owner's decision on the reports made seven ([ADR-0039](../adr/0039-reports-with-review.md)). Planned in stage S4: [Implementation Plan](../project/implementation-plan.md), [ADR-0031](../adr/0031-milestones.md) to [ADR-0035](../adr/0035-rfcs-handoffs-and-reviews.md). Each limit gets its value in the milestone that introduces it: its RFC names what sets the value and a provisional one, and its outcome records the result. A measurement sets it. The ceiling of a limit on an amount of work is the exception: it follows from the arithmetic |
