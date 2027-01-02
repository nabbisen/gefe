# Implementation Plan

*Established in stage S4, implementation planning. Status: **authorized** by the owner on 2026-12-15, in decision D-13 of [Open Decisions](open-decisions.md). On the same day the owner confirmed the cut into eight phases ([ADR-0031](../adr/0031-milestones.md)) and the rules for the three platforms ([ADR-0036](../adr/0036-platforms-and-rust-version.md)), and decided how a user's own code is guarded (D-08, [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)) and how residual risks are kept (D-12, [ADR-0038](../adr/0038-residual-risk-ledger.md)). The owner then decided that the reports come in the release that brings review ([ADR-0039](../adr/0039-reports-with-review.md)), which makes the phases seven. No decision of the startup stages is open. No implementation exists, and none starts before the owner's word.*

This page turns the [Architecture](../design/architecture.md) and the [Safety Design](../design/safety.md) into work: what is built, in which order, and how each part is accepted. The [roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md) carries the overview and the state of each milestone. The decisions behind the plan, with the options that were compared, are in [ADR-0031](../adr/0031-milestones.md) to [ADR-0039](../adr/0039-reports-with-review.md).

The words of the plan. A **phase** is the work up to one release, defined by the same seven points each time. A **milestone** is a whole state of the project with acceptance criteria. A **unit** is a change inside a milestone that is reviewed by itself. An **allowance** is the time and memory that a measurement of gefe itself may take.

## In brief

1. **Thirteen milestones in seven phases**, in the owner's order: a GA foundation, in two phases; tree GP and symbolic regression; the other GP representations; governed execution with the reports and review; isolated evaluation; then the viewer.
2. **The whole path of an experiment first.** Phase 2 ends with a search that is defined, run, validated, recorded, summarized and repeated from the command line, for the simplest kind of candidate. Phase 3 widens each of these stages for expressions. Governed execution and review are another path. They are built in phase 5, as the owner's order has them, and each of their milestones starts with a check of its design against working code.
3. **Every milestone is whole.** It builds, it is tested and documented, and it delivers something that can be used or checked by itself. It is accepted on output, against the criteria on this page.
4. **Safety is not a phase.** Seeds, limits, checked construction and fail-closed behavior are there from the first milestone, and the checks on a fitness function of the user's own from the second. What phase 5 adds is policy and records, and phase 6 a process boundary.
5. **Numbers come from measurement.** A limit gets its value in the milestone that introduces it, against an allowance of time and memory. One class is an exception: the ceiling of a limit on an amount of work, such as a number of generations, follows from the arithmetic, because nobody runs that many. The owner authorized the allowances and the performance targets on this page with the plan, and each target is stated so that it can be missed.
6. **A release closes each phase**, on the owner's approval. Governed jobs are released together with the reports and with review, so that a job can be shown in its views and reviewed with the release that ran it. Nothing is published anywhere without the owner's authorization for that route.
7. **One RFC for each milestone**, written one milestone ahead, and one handoff for it with a file for each unit of work.
8. **No dates.** No pace has been measured yet. Milestones have an order and a relative size. The roadmap gets dates after the first milestone, if the owner wants them.
9. **Work starts on the owner's word.** Decision D-13 authorized this plan on 2026-12-15. The architect writes the RFC of M1 and its handoff, and work on M1 starts when the owner says so. That word is the authorization of implementation.
10. **Three platforms, alike.** Linux, macOS and Windows are supported alike through the 0.x versions, and no difference between them is silent (decision D-09). The same gates run on each from the first milestone ([ADR-0036](../adr/0036-platforms-and-rust-version.md)).
11. **Residual risks are kept in a ledger** (decision D-12): each with what keeps it small, where a user is told, and when it comes back to the owner ([Residual Risks](residual-risks.md)).

## What the plan assumes

The owner decided on 2026-12-15:

| Decision | Decided | Where it shows |
|---|---|---|
| The plan itself (D-13) | Authorized, with [ADR-0032](../adr/0032-measurement-and-allowances.md) and [ADR-0034](../adr/0034-releases-and-distribution.md). The owner added: "it might be a good idea to break it down into phases a little more and define the phases more specifically", and confirmed the cut into eight phases | [ADR-0031](../adr/0031-milestones.md), and the phases of this page |
| The reports with review, on a question that the architect put after reading the plan against the owner's staged tasks (TASKS) | The views of a result come in the release that brings review. The reports are built in phase 5, before review. The phases are seven, and phase 5 holds four milestones | [ADR-0039](../adr/0039-reports-with-review.md). Phase 5, M10 and M11 |
| A NaN result of a math function, on a question that the architect put when the first handoff was written | A NaN result of `sqrt` and `ln` is compared as a NaN, and every other result bit for bit | [ADR-0040](../adr/0040-nan-results.md). Criterion 1 of M1 |
| Who builds the first foundation, with the word to start M1 | The architect, in the place of the development team. A second reviewer who did not build a unit reads it, and the owner gets each review request | [ADR-0041](../adr/0041-architect-builds-the-foundation.md). The handoff of M1 |
| The names, with [ADR-0002](../adr/0002-workspace-layout.md) (D-07) | `gefe` and `gefe-*`, fifteen crates | The first manifest |
| Platforms and minimum Rust version (D-09) | Linux first. Through the 0.x versions, macOS and Windows get support that is equivalent, or as close to it as is possible. The minimum Rust version is not set for good: it is determined flexibly, and looked at again as things change. The owner confirmed how this is carried out: three platforms with the same gates, and Rust 1.89 as the minimum at the start | [ADR-0036](../adr/0036-platforms-and-rust-version.md). Every milestone, from M1 on |
| Public policies (D-11) | A policy for reporting vulnerabilities before the first release. A contribution policy when the first crate exists | M1 for the contribution policy, and the release of phase 1 |
| The review from outside (D-14) | Before a release that the owner names later, and before version 1.0 at the latest. Until then every release that brings governed jobs says that it has not taken place | The release of phase 5, and each one after it |
| Viewer technology (D-10) | The toolkit is chosen by a trial against the GUI rules, when the viewer is planned | M13 |
| Trust in a user's evaluator (D-08), on a revised request | Code that a user supplies is trusted, and guarded. gefe checks what it can see of it, inside the process, from the first release. Evaluation in a worker process is a milestone of its own, M12, and governed execution takes no such code before it | [ADR-0021](../adr/0021-trust-boundaries.md) and [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md). M2, M3, M8 and M12 |
| The residual risks (D-12), on a revised request | Eight accepted as lasting and three for a time, all kept in a ledger that the owner sees at every release | [Residual Risks](residual-risks.md) and [ADR-0038](../adr/0038-residual-risk-ledger.md). Every release review |

The owner decided on 2026-12-20, on a question of the owner's own: no gate starts by the calendar alone. The long gates start with every push to the main branch and by hand, and the advisories are checked by the calendar from the first release on ([ADR-0046](../adr/0046-what-starts-a-gate.md)). It shows in the table of the section "Testing" below, and in the workflows of M1.

The owner decided on 2026-12-30, on five points that the architect put with [ADR-0047](../adr/0047-the-check-sample.md) and with RFC 002: each as it was proposed ([ADR-0048](../adr/0048-what-the-checks-do-not-find.md)). They show in the criteria 16 and 19 of M2 and in criterion 19 of M3.

Every decision that the startup stages put to the owner is taken. The points at which the owner is asked next, as far as they are known, are in the [roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md).

**The start of work is the owner's word**, for each milestone. D-13 authorized this plan and nothing more. The architect writes the RFC of M1 and its handoff ([ADR-0035](../adr/0035-rfcs-handoffs-and-reviews.md)). When the handoff is ready, the owner says that work on M1 may start. That word is the authorization of implementation. M1 also sets up CI on the service of the repository's host, which is the first use of a service outside the project. Its authorization is asked for together with that word, and the RFC of M1 states what is known by then about the service and what it costs ([ADR-0033](../adr/0033-ci-and-gates.md)).

**How earlier records are read.** The records of stages S2 and S3 were written before this cut. Where one of them says "the first milestone", it means the milestone that first builds the thing it speaks of. The names of the library's builders are set in the RFC of M2 ([ADR-0004](../adr/0004-core-abstraction.md), [ADR-0019](../adr/0019-entry-points-and-jobs.md)). The caps of the experiment command get their values in M3 and M6 ([ADR-0019](../adr/0019-entry-points-and-jobs.md)). Trees start with one sort in M5 ([ADR-0011](../adr/0011-tree-gp.md)). The lists of lints and of forbidden methods, and the configuration of the checks of the supply chain, are written in M1 ([ADR-0029](../adr/0029-code-policies.md), [ADR-0030](../adr/0030-supply-chain.md)).

**Six points that the records leave open.** Three were found while the plan was read, two came out of the owner's question about a user's own code, and one was found when the design pages were completed for the checks. Each is answered by an ADR before the RFC that needs it is written:

| Question | What is open | Needed before the RFC of |
|---|---|---|
| Q-47 | What the second check of an evaluator needs that the design pages do not give: how a driver comes by the seed, the stream from which the sample is drawn, how a driver tells a fault of a mapping from one of the evaluator, and what a run counts that was stopped among the stated answers ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)) | M2 |
| Q-44 | What a validation record names as its producer, and in the place of a policy, when the experiment command or the library made it. [ADR-0024](../adr/0024-validation-gates.md) knows a job or a review, and the digest of a policy | M3 |
| Q-46 | What isolated evaluation needs of the formats and of the words, so that it adds to them later and does not reverse them: a stop reason, what a result says, what a policy can permit, and what a job records when code of the user's own ran ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)) | M3 |
| Q-43 | How a job names a bundled problem, how a policy permits one, and what its maxima, gates and validation are without inputs and without data. The design promises such jobs, and [ADR-0023](../adr/0023-policy.md) has no field for them | M8 |
| Q-42 | How a report is made: the command, the format, the content of each view, what a report can show for a result of an earlier version line, and what it shows of a candidate that a review added by an edit | M10 |
| Q-45 | Evaluation in a worker process: how a program offers its evaluator to a worker, the protocol between the two processes, the limits on each platform within the code policies and the dependency rules or by a stated exception, whether the runner of a job runs under the same supervisor, and what a governed job with an evaluator of the user's own promises ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)) | M12 |

Q-47 is answered since 2026-12-30, by [ADR-0047](../adr/0047-the-check-sample.md). Q-44 and Q-46 are answered since 2026-12-31, by [ADR-0049](../adr/0049-the-validation-record-outside-a-job.md) and [ADR-0050](../adr/0050-room-for-isolated-evaluation.md). The other three are open.

The owner decided on 2026-12-31, on three points that ADR-0050 listed because they bind the design of isolated evaluation: the first changed, and the other two with additions ([ADR-0051](../adr/0051-an-evaluation-that-was-ended.md)). They show in the criteria 1 and 3 of M12, and in what the record that answers question Q-45 has to say.

## Workspace

One repository, one Cargo workspace, one version for all crates ([ADR-0018](../adr/0018-dependencies-and-features.md)).

```text
Cargo.toml             the workspace: members, shared settings, lints
Cargo.lock             committed
clippy.toml            forbidden methods and macros
deny.toml              advisories, licenses, sources, bans
crates/
  gefe-math/           one directory for each crate, named as the crate,
  gefe-core/           created by the milestone that gives it its first content
  ...
joint-tests/           tests that need crates which may not depend on each
                       other: a package that is not published
benches/               the benchmark programs: a package that is not published
fuzz/                  the fuzz targets, outside the workspace
tools/                 the gate before a push, the guard for heavy runs,
                       the checks of the dependency rules and of the manifests,
                       the version of the compiler that the gates use
docs/                  the book and its tools
rfcs/                  RFCs and their handoffs
.github/workflows/     CI
```

- **Crate boundaries** are those of [ADR-0002](../adr/0002-workspace-layout.md), with its seven dependency rules. The plan adds no crate and merges none. One point is made exact with this stage: `gefe-artifact` owns every file format, with its reader, its writer, its digests, and the verification of a directory against its manifest. `gefe-job` keeps admission, the runner, the lock and the stop request. `gefe-review` keeps the rules of review, the export and the check on receipt. The review and the check on receipt can then read a job directory without depending on `gefe-job`.
- **Tests** live beside the code they test, in the layout that the owner's rules fix: `src/foo.rs` with `src/foo/tests.rs` (CON-03). Tests that run a whole command are in the `tests` directory of its crate. A test that needs two crates which may not depend on each other is in the package `joint-tests`: the dependency rules hold for every kind of dependency, also for one that only tests use ([ADR-0002](../adr/0002-workspace-layout.md)).
- **Examples** belong to the library `gefe`, and are compiled and run by CI. Until that crate exists, the one example of M1 is in `joint-tests`. An example file is a program of gefe's own, and follows the code policies: it writes to a handle and handles the error, and uses no macro that panics ([ADR-0029](../adr/0029-code-policies.md)). The example of the README is shown as a user writes it, with `println!`, as [ADR-0019](../adr/0019-entry-points-and-jobs.md) has it. The tests compile and run it.
- **Sample files** of each format belong to `gefe-artifact`.
- **Bundled problems**, which the commands offer as samples, belong to the library `gefe`.
- **The data file of the guide** is in the directory of `gefe-cli`. It holds the rows of one bundled problem as CSV, and a test of that crate generates them again and compares ([ADR-0032](../adr/0032-measurement-and-allowances.md)).
- **`joint-tests`, `benches` and `fuzz`** are tools around the code. They are not among the fifteen crates, are never published, and nothing depends on them. The first two are members of the workspace, and stand under its lints and its lists of forbidden methods. `fuzz` stands outside the workspace, because its tool needs a toolchain and a lock file of its own.

### Crates by milestone

| Milestone | Creates | Extends |
|---|---|---|
| M1 | `gefe-math`, `gefe-core`, `gefe-engine`, `gefe-ga` | — |
| M2 | `gefe` | `gefe-ga` |
| M3 | `gefe-artifact`, `gefe-gate`, `gefe-report`, `gefe-cli` | `gefe-core`, `gefe` |
| M4 | `gefe-expr` | `gefe-math` |
| M5 | `gefe-gp`, `gefe-sr` | `gefe-core`, `gefe` |
| M6 | — | `gefe-artifact`, `gefe-sr`, `gefe-gate`, `gefe-report`, `gefe`, `gefe-cli` |
| M7 | — | `gefe-gp`, `gefe-artifact`, `gefe`, `gefe-cli` |
| M8 | `gefe-job` | `gefe-artifact`, `gefe-sr`, `gefe-gate`, `gefe-report`, `gefe` |
| M9 | — | `gefe-artifact`, `gefe-job`, `gefe-report` |
| M10 | — | `gefe-report`, and the command that makes a report (question Q-42) |
| M11 | `gefe-review` | `gefe-artifact`, `gefe-report` |
| M12 | What the answer to question Q-45 names. A crate beyond the fifteen of [ADR-0002](../adr/0002-workspace-layout.md) needs a record of its own | `gefe`, `gefe-job` |
| M13 | `gefe-viewer` | — |

`gefe-gate` is created in phase 2, earlier than the architecture first proposed. The experiment command runs the built-in gates that apply to the form of a candidate, for every candidate that it reports ([ADR-0024](../adr/0024-validation-gates.md)). Its first result file therefore already carries a validation record.

M1 also creates the two packages that are not crates of gefe: the joint tests and the benchmarks.

## The phases

A phase is the work up to one release. The rules that cut the phases, and the options that were compared, are in [ADR-0031](../adr/0031-milestones.md). The place of the reports, and with it the number of phases, is decided in [ADR-0039](../adr/0039-reports-with-review.md).

1. **A phase is cut so that what is costly to change gets its first users early:** an API, a file format, a command, a boundary between processes. What a phase shows of that kind is released before a later phase builds on it.
2. **What a phase releases is whole.** Nothing in it needs a later phase in order to be used as it is described. Where two things are of no use without each other, they are one phase.
3. **A phase holds at most three milestones.** Phase 5 is the one exception: it holds four, by the owner's decision ([ADR-0039](../adr/0039-reports-with-review.md)).
4. **A phase is defined by seven points:** its purpose; what it first shows; what it needs before it starts; its milestones; what one can do at its end; its release; what it leaves out. Each phase below opens with them.
5. **A phase ends with a review of the plan.** The owner approves the release or does not, and decides what the next phase needs. The owner also sees the state of every residual risk there ([Residual Risks](residual-risks.md)).

| Phase | Milestones | First shows | Release |
|---|---|---|---|
| 1. GA from Rust | M1, M2 | The Rust API | 0.1.0 |
| 2. Experiments from the command line | M3 | The result format, and a command | 0.2.0 |
| 3. Tree GP and symbolic regression | M4, M5, M6 | The text form of an expression, and the reading of a data file | 0.3.0 |
| 4. More GP representations | M7 | The format of a grammar | 0.4.0 |
| 5. Governed execution and review | M8, M9, M10, M11 | The policy file and the job file; the job directory and its records; the report; the bundle | 0.5.0 |
| 6. Isolated evaluation | M12 | The boundary between two processes | 0.6.0 |
| 7. Viewer | M13 | The interface | Later |

Against the first cut, which had five phases: its first phase is two, so that the first release comes after the second milestone; isolated evaluation is new; the reports moved from visualization into phase 5, so that the views come with review; and the viewer is a phase of its own. Phases 3 and 4 are as they were.

Phase 6 follows from decision D-08. Phase 7 is planned in detail when its toolkit has been chosen (decision D-10).

## The milestones

| Phase | Milestone | Afterwards, one can | Size |
|---|---|---|---|
| 1. GA from Rust | **M1 Kernel** | Run a genetic algorithm from Rust, one generation at a time, and get the same run from the same seed on every platform | Large |
| | **M2 Library** | Start a search in a few lines, run it to a stop on one thread or several, limit its time and stop it from outside | Medium |
| 2. Experiments from the command line | **M3 Results and the experiment command** | Run a bundled GA sample with one command, read its summary, keep its result file, and repeat it | Large |
| 3. Tree GP and symbolic regression | **M4 Expression language** | Build, evaluate, print, read and normalize expressions, with a cost that is known beforehand | Large |
| | **M5 Tree GP and symbolic regression** | Fit a formula to data in memory from Rust, and get a front of candidates | Large |
| | **M6 Fitting from the command line** | Fit a formula to a data file with one command, and see which checks each candidate passed | Medium |
| 4. More GP representations | **M7 Linear, grammar and graph GP** | Search with each of the four GP forms, from Rust and from the command line | Large |
| 5. Governed execution and review | **M8 Policy, gates and admission** | Write a policy, and learn whether a request would be admitted under it, and why not | Large |
| | **M9 Jobs and records** | Run a governed job, stop it, read its state, and verify its directory | Large |
| | **M10 Reports without a display** | Produce the seven views of a result as a file, in a batch | Medium |
| | **M11 Review and handoff** | Review a job, record a verdict, export a bundle, and check the bundle where it is received | Large |
| 6. Isolated evaluation | **M12 Isolated evaluation** | Run a search in worker processes, where an evaluator that does not return is ended | Large |
| 7. Viewer | **M13 Interactive viewer** | Explore and review a result in a graphical interface | Not estimated |

Sizes are the architect's estimate of relative effort. They are not durations.

### Order and dependencies

| Milestone | Needs |
|---|---|
| M2 | M1, and the answer to question Q-47 for its checks on an evaluator |
| M3 | M2, and the answer to question Q-44 |
| M4 | M1 |
| M5 | M2 and M4 |
| M6 | M3 and M5 |
| M7 | M6 |
| M8 | M7, the owner's decision on [ADR-0021](../adr/0021-trust-boundaries.md), and the answer to question Q-43 |
| M9 | M8 |
| M10 | M9, and the design of reports (question Q-42) |
| M11 | M9 |
| M12 | M11, and the design of isolated evaluation (questions Q-45 and Q-46) |
| M13 | M10 and M11, the trial of toolkits that decision D-10 asks for, and the design of the viewer (question Q-40) |

- The milestones are worked on one at a time, in the order of their numbers.
- M4 needs only M1, and M11 needs M9 and not M10. The order of the numbers is the owner's order, and not everywhere a need of the code.
- M10 stands before M11 by the owner's decision ([ADR-0039](../adr/0039-reports-with-review.md)): the views come with the release that brings review, and review is built, tested and documented with them at hand.
- The order of M7, M8 and M9 is fixed. A policy says which representations a job may use, and M9 runs a job with each of them.
- The way to governed jobs leads through every milestone from M1 to M9, and their release follows M11.
- M12 follows M11 because its main use is a governed job on a problem of the user's own, if the answer to question Q-45 allows such a job. A search through the Rust API could use it earlier, and the owner can ask for that.

### What holds for every milestone

A milestone is complete when its own criteria hold and all of these do.

1. **Whole.** The main branch builds. Every test of the workspace passes on each of the three supported platforms, in a debug and in a release build. Formatting is clean, and no lint and no warning remains on any of them (VER-04, CON-13). A difference between the platforms that the milestone brings is in the table of platform differences, with its reason ([ADR-0036](../adr/0036-platforms-and-rust-version.md)).
2. **Rules.** The dependency rules, the checks of the manifests and of the built tree, and the checks of advisories, licenses and sources pass. The core layer builds for a target without the standard library.
3. **Tests from the design.** Every invariant, limit and fail-closed row that the milestone builds has a test that names it. Every answer of the [Threat Model](../design/threat-model.md) that the milestone builds has a test that names the threat. The tests are those of the [Testing Strategy](../design/testing.md) for the crates concerned, of all five kinds where the kind applies.
4. **Generators and references.** Each generator of a property test is measured. Each expected value names its reference, or is labeled as pinned (VER-20, VER-22).
5. **Mutation testing** has run on the code that the milestone built or changed, in the crates of the core layer and in the code that enforces: limits, ordering, checks, admission, gates, verification, and the check on receipt ([ADR-0028](../adr/0028-testing-strategy.md)). A surviving mutant has a test, or a written reason why it changes nothing. Before a release it runs on the whole of that code again.
6. **Limits.** Each limit that the milestone introduces has its default, its ceiling, and its cap where the experiment command offers the setting, each set as [ADR-0032](../adr/0032-measurement-and-allowances.md) has it: a default, a cap and the ceiling of a size from a measurement, and the ceiling of a limit on an amount of work from the arithmetic. It is in the table of limits of the reference documentation, with its kind, its mechanism, and the measurement or the reason that set it. With every change it is tested where the setting is made: accepted at its value, and refused one beyond where a value beyond can be stated. Each ceiling of a size is also run by itself, as a stress run, on each supported platform.
7. **Measurements.** The benchmarks of the milestone are in the repository. Their first results are recorded with the machine they were taken on. The allowances hold, as measured on the reference platform. A stress run also ends within the stress allowance on each of the two other platforms. Each target that the milestone measures is met: a milestone with a missed target is not accepted until the target is met, or the owner has changed it ([ADR-0032](../adr/0032-measurement-and-allowances.md)).
8. **Documentation.** Every public item is documented, and the API documentation builds without a warning. The guide and the reference cover what the milestone adds. The changelog says what changed.
9. **Design and code agree.** Where the code would have to differ from a design page or a record, the work on that point stops, and an ADR decides before the unit is approved. Nothing differs silently (CON-14).
10. **Traceability.** The [Traceability Matrix](traceability.md) names the tests for the rows that the milestone meets (CON-16).
11. **Evidence.** The review request gives the commands that were run and their output. A check that was not run is listed as not run (CON-12).
12. **Review.** The architect has reviewed the milestone against these criteria, and has recorded in its RFC the outcome, the deviations, the debt, the risks that remain and the next steps (CON-13). A risk that remains and is not in the ledger is put to the owner ([Residual Risks](residual-risks.md)).
13. **A check first.** A milestone that builds a format, or the first code of a crate of the run or review layer, starts by reading its records against working code: M2, M3, M6, M7, M8, M9, M10, M11 and M12, and M13 when it is planned. The reading is the first unit of the handoff. It returns the records that were read, the code that tried them, which stays as tests where it can, and each difference that was found, or the statement that none was. A difference changes the record through an ADR. No other unit of the milestone starts before this one is approved ([ADR-0035](../adr/0035-rfcs-handoffs-and-reviews.md)).

### Phase 1: GA from Rust

| | |
|---|---|
| Purpose | The base on which everything else rests: random numbers, limits, the engine, the GA genotypes, and the library that users call |
| First shows | The Rust API: the traits of the core, the builders and the drivers |
| Needs before it starts | The decisions of the startup stages, which are all taken. The owner's word that work may start, and with it the use of hosted CI. The answer to question Q-47, before the RFC of M2 |
| At its end, one can | Run a seeded, bounded genetic algorithm from Rust in a few lines, on one thread or several, with the same result on Linux, macOS and Windows, and with gefe's checks on a fitness function of one's own |
| Release | 0.1.0, the first. It exercises the release procedure while little depends on it. The policy for reporting vulnerabilities is in the repository before it (D-11) |
| Leaves out | Result files, commands, GP |

#### M1 Kernel

The part on which reproducibility and every invariant rest: random streams, the first math functions, the search protocol, the standard engine, and two GA genotypes.

**Delivers.**

- The workspace: manifests, lints, the lists of forbidden methods and macros, the version of the compiler that the gates use, CI, the checks of the dependency rules and of the manifests, the gate before a push, the guard for heavy runs, the package of joint tests, the benchmark package.
- `gefe-math`: the square root, the natural logarithm, and the check of the floating-point environment. The record of carried code.
- `gefe-core`: seeds, keys, streams and sampling; objectives, fitness and the order; faults and errors; the traits of a search; individuals; the protocol with `step`; the generation report; stop reasons.
- `gefe-engine`: the engine with its three schemes, tournament selection, the two standard variations, collectors, and the limits that a run counts.
- `gefe-ga`: real vectors and bit strings, with their spaces, initializers and operators.

**Not included.** Time limits, stopping and threads (M2). Files and commands (M3). Integer vectors and permutations (M2). The gate vocabulary (M3). The non-dominated set (M5).

**Accepted when.**

1. Each function of `gefe-math` returns the bits of its pinned reference, on a table of special values and on generated arguments whose number the test states. A result that is a NaN is compared as a NaN: the reference returns a NaN for the same argument ([ADR-0040](../adr/0040-nan-results.md)).
2. The check of the floating-point environment passes on every platform of CI, in a debug and in a release build. Its decision is tested with given values, because gefe's tests do not change the environment ([ADR-0028](../adr/0028-testing-strategy.md)).
3. The generator returns the words of its pinned reference, for many keys and over long streams. Each sampling routine is tested against its definition, with bounds above 32 bits and with bounds that force a draw to be repeated.
4. Each of the twelve invariants of the [Core Model](../design/core-model.md#invariants) has a property test that names it. Invariant 8 is tested here by evaluating a batch in a changed order, and in M2 on threads.
5. Every initializer and operator of `gefe-ga` returns a genotype in its space, for generated spaces, parents and streams.
6. Every wrong call of the protocol is refused with its typed error, and changes nothing that can be observed.
7. Every setting that the Core Model lists as refused is refused, with an error that names the field. Each ceiling is accepted at its value, and refused one beyond where a value beyond can be stated: where a ceiling is the range of its type, the test says so. The limits on generations, on evaluations and on stagnation are compared with numbers near their ceilings, in a test that runs no search of that length.
8. From pinned seeds, the engine finds the optimum of a bit-counting problem and reaches a stated target on a quadratic problem, under each of the three schemes.
9. For a fixed set of definitions, the champion and the last generation report are pinned bit for bit. They are the same on every platform of CI, in a debug and in a release build, and under the interpreter for a big-endian and for a 32-bit target.
10. The four crates build for a target without the standard library, have no third-party dependency at run time, forbid `unsafe`, and have no build script and no procedural macro.
11. An example drives a search with `step` and writes its reports. CI compiles and runs it. It is in the package of joint tests until `gefe` exists, and moves there in M2.
12. The first measurements are recorded: the generator, the two math functions beside the platform's, and the engine's own time for each individual and generation at three sizes of population.
13. Each ceiling of a size is run by itself as a stress run, with `step`, for at least two generations after the first evaluation, on a problem whose evaluation is cheap: the largest population, the largest number of offspring, the largest tournament and the longest genotype. Each run stays within the stress allowance, and its peak of memory is recorded. Running two ceilings together is not thereby supported, and the table of limits says so.

**Limits that get their numbers.** The ceilings of population, offspring, tournament size and genotype length, each by a stress run. The ceilings of the limits on generations, evaluations and stagnation, from the arithmetic.

**Documentation.** The API documentation of the four crates. A page for contributors: how to build, test and run the gates, and the tools with their versions ([ADR-0030](../adr/0030-supply-chain.md)). A page that records the measurements. The contribution policy of the repository (D-11). Reference: the minimum Rust version with its reason, and the table of platform differences, with whatever this milestone found ([ADR-0036](../adr/0036-platforms-and-rust-version.md)).

#### M2 Library

The library that users depend on: a search in a few lines, run to a stop, bounded in time and threads, and stoppable from outside. The GA set is completed.

**Rests on** the owner's decision D-08, for criteria 16 to 19 ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)). **Depends on** the answer to question Q-47, which is given before the RFC of this milestone is written. The RFC itself names the fixed number of the second check and the form in which a caller states an answer.

**Starts with** a check of the design of the drivers against working code: threads started through the builder with a fixed stack size, the driver's flag for a panic, the check of the floating-point environment in each worker, and the second evaluation of a sample on another thread ([ADR-0015](../adr/0015-parallel-evaluation.md), [ADR-0022](../adr/0022-limits.md), [ADR-0029](../adr/0029-code-policies.md), [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)).

**Delivers.**

- `gefe`: the prelude; the drivers `run` and `run_parallel`; run options, the stop handle and the outcome with its history; presets and builders for GA; evaluation of a GA genotype through its space.
- `gefe-ga`: integer vectors and permutations, with their spaces and operators; the arithmetic crossover.
- Examples: one for each genotype, one with a mapping from a permutation to a domain type, and one that drives the protocol by hand.

**Not included.** Result files and summaries (M3).

**Accepted when.**

1. The example of the README runs a search over a real vector with a closure as its fitness function, in at most fifteen lines. The tests compile and run it.
2. A run cannot be built without a seed and without limits: an example that leaves out the seed does not compile, and every preset carries a generation limit.
3. The reports and the outcome are identical in sequence and on 1, 2, 3 and 8 threads, and with more threads than items, for every genotype.
4. A stop request at every check of a short run, and a time limit on a clock that the test controls, leave a whole number of generations and the status `stopped`, unless a count limit held at the same check. A run stopped at generation n equals a run limited to n. A second request has no effect.
5. A count limit that holds at the same check as a stop request or a time limit ends the run as `completed`.
6. A panic in an evaluator is passed on to the caller, in sequence and on threads: it becomes neither an error nor an outcome. On threads, the evaluations in progress finish, and no further one starts. The caller's stop handle is not set by it.
7. Where the check of the floating-point environment sees a change, in the driver or in a worker, the run ends with a system fault and gives no outcome. The test uses the values that a changed environment gives.
8. A number of threads above its ceiling is refused. A thread that the system refuses is an error and not a panic. No environment variable of the process changes a report or an outcome.
9. A run that would keep more reports than the history may hold is refused before it starts.
10. A genotype outside its space is not evaluated: it has the fault `infeasible`, and the fault is counted.
11. A permutation stays a permutation under every operator. One-point crossover on a permutation does not compile.
12. From pinned seeds, the engine finds the optimum of a problem with a known answer over integer vectors, and of one over permutations.
13. The stress tests that need only the library pass: the stress runs at the ceilings of threads and of the history, each by itself, the history with as many generations as fill it; a stop at every point; a population in which every candidate is invalid; a long run in which the engine and the outcome hold no more than their configuration allows. The ceiling of the time limit is accepted at its value and refused one beyond, and the comparison of elapsed time is tested near it, on a clock that the test controls.
14. The pass that builds a generation report is measured as a share of the engine's own time for a generation, at the three sizes of population of M1, on a development machine. It meets its target: at most 5% at each size (TEL-08).
15. Parallel evaluation is measured against evaluation in sequence, for evaluators of three stated costs. The guide says from which cost of a batch it pays, as measured.
16. A caller states answers, and the run evaluates them before its first generation. With an evaluator that gives another value than the one stated, beyond the tolerance that was stated with it, or that ranks two stated candidates the other way round, the run does not start, and the error shows the candidate, what was stated and what came back. Each example states an answer of its problem. The bundled problems come with M3, and state theirs by its criterion 19 (EVL-10, [ADR-0048](../adr/0048-what-the-checks-do-not-find.md)).
17. An evaluator that gives another answer the second time is found in the first batch: one that counts its calls, one that draws random numbers of its own, and one that keeps a value in its thread. The run ends as a broken contract and gives no outcome. With two or more threads, the second call is made on another thread than the first. Each case that the record defines has a test: a candidate whose answer is a fault, which has to be the same fault; a batch in which nothing is evaluated; a candidate outside its space, which is not chosen; a panic in a second evaluation; and a stop request and a time limit that are seen before one (EVL-11).
18. The check evaluations change nothing that the search computes. But for the two counts of criterion 19, the reports and the outcome of a run are those of the same search driven by hand with `step`, which makes none. This shows that the drivers leave the engine's counts and random streams alone, and nothing more. What the check evaluations cost is measured as a share of the time of a run, at the three sizes of population of M1, for evaluators of the three costs of criterion 15, on 1, 2 and 8 threads, and the guide states it.
19. The outcome states the number of check evaluations and the number of answers that were stated, also when either is zero. Both are the same on every number of threads, and are those that the definition and the completed generations give. An evaluation limit bounds the evaluations of the search. For a run that completed a generation and was not stopped inside a batch, a test holds the number of calls to the evaluator against the evaluations of the search plus the check evaluations. A run that completed no generation states zero check evaluations, whatever it had evaluated by then ([ADR-0047](../adr/0047-the-check-sample.md), [ADR-0048](../adr/0048-what-the-checks-do-not-find.md)).

**Limits that get their numbers.** The defaults of the presets, within the default allowance. The ceilings of threads and of the history, each by a stress run. The ceiling of the time limit, from the arithmetic. The stack size of a worker. The number of candidates that a run evaluates a second time at its start, which the RFC names.

**Documentation.** The Quick Start of the README, in Rust. Guide: a first search; genotypes and operators; limits and stopping; what reproducibility promises. The first page about a fitness function of one's own: what gefe checks in it, the list of what those checks do not find, how to state an answer, and what to do when a run does not end. It says that such code is trusted, and what that means for time and memory.

**Release.** Phase 1 ends with the candidate for release 0.1.0. The policy for reporting vulnerabilities is in the repository before it (D-11).

### Phase 2: Experiments from the command line

| | |
|---|---|
| Purpose | The whole path of an experiment, for the simplest kind of candidate: defined, run, validated, recorded, summarized and repeated |
| First shows | The result format, and the experiment command with its options, its caps and its exit statuses |
| Needs before it starts | The answers to questions Q-44 and Q-46: given on 2026-12-31 ([ADR-0049](../adr/0049-the-validation-record-outside-a-job.md), [ADR-0050](../adr/0050-room-for-isolated-evaluation.md)) |
| At its end, one can | Run a bundled GA sample with one command, read its summary, keep its result file, and repeat it |
| Release | 0.2.0 |
| Leaves out | Data files, expressions, anything governed |

#### M3 Results and the experiment command

The rest of the path of an experiment: a result as a file, its validation record, its summary, and the command that a newcomer runs.

**Depends on** the answer to question Q-44: what a validation record names as its producer, and in the place of a policy, when the experiment command or the library made it. [ADR-0049](../adr/0049-the-validation-record-outside-a-job.md) answers it since 2026-12-31. [ADR-0050](../adr/0050-room-for-isolated-evaluation.md) answers question Q-46 since the same day, and the result format takes its rules.

**Starts with** a check of the formats and of reading and writing against working code, on all three operating systems: the reader that refuses a repeated key and counts what it builds, creation that fails if a name exists, the test for a regular file, and the canonical encoding ([ADR-0017](../adr/0017-artifacts-and-persistence.md), [ADR-0018](../adr/0018-dependencies-and-features.md)). The check also covers the running of a gate with its validation record ([ADR-0024](../adr/0024-validation-gates.md)), and the surface of the command: its exit statuses and its panic hook ([ADR-0019](../adr/0019-entry-points-and-jobs.md), [ADR-0029](../adr/0029-code-policies.md)). Stage S3 tried the file facilities on Linux only.

**Delivers.**

- `gefe-artifact`: the canonical encoding, SHA-256, the bounded reader and the writer, and the result format in its first version, for the four GA forms.
- `gefe-core` and `gefe-gate`: the gate vocabulary, the validation record, and the gate `structure` for GA candidates, as a check on the recorded form and the recorded space ([ADR-0024](../adr/0024-validation-gates.md)).
- `gefe-report`: the summary for a terminal, with escaping.
- `gefe`: the feature `artifact`; the bundled GA problems; validation of the candidates that a run reports, with their fitness computed again.
- `gefe-cli`: the command `gefe`, which runs a bundled GA sample, shows a result file, and repeats a result. Its options: a seed, as a shown default, as a given value, or random on request; the size of the population; the limits on generations, on evaluations and on time; the number of threads; a result file; output as JSON; progress on standard error; and Enter to stop. Each option has a preset, and each number has a cap. It installs its own panic hook ([ADR-0029](../adr/0029-code-policies.md)).

**Not included.** Data files and expressions (M6). A progress file (M9). Reports (M10). A choice of operators from the command line, and levels of verbosity: the command is for trying, and the Rust API offers every operator (CLI-09).

**Accepted when.**

1. SHA-256 equals the published values, and the pinned reference on generated inputs.
2. A result that is written and read back is the same value and has the same result digest. A run with every option of the command at its cap writes a result file that the reader accepts (ART-13).
3. The reader refuses each case that [Execution](../design/execution.md#reading) lists. For each there is a sample file with the reason that is expected. The message names the place and the rule, and does not repeat the content.
4. The reader does not panic and does not allocate beyond its limits, whatever the bytes: as a property test with every change, and as a fuzz target for the stated time.
5. An existing file is never replaced. A result file that is cut short at any length is refused.
6. The result digest of a fixed set of definitions is pinned, taken with a fixed text in the place of the gefe version ([Testing Strategy](../design/testing.md#regression-tests)). It is the same on every platform of CI, in a debug and in a release build, on 1 and on 8 threads, and after the file was read back.
7. The canonical encoding gives the same bytes under the interpreter for a big-endian and for a 32-bit target.
8. A test holds the fields of the result format against a reviewed list, and another goes through every closed list of identifiers.
9. A GA candidate outside its space fails the gate `structure`, and the check of `gefe-gate` agrees with the check of the space itself for every space. The fitness of each reported candidate is computed again before its gate runs: a difference is a system fault, and a test brings one about. A result that the library wrote without validation is shown with the words that no gate was run. No output uses the word "validated" without a policy.
10. The summary has its six parts on one screen of 24 lines and 80 columns. A name with control characters, or with characters that change the direction of text, is shown in a harmless form.
11. Each bundled sample states what counts as solved, and reaches it from its shown seed with its presets: a test holds this with every change. Each ends with status 0 within the default allowance, as measured on the reference platform. For each cell of the table of exit statuses in [Execution](../design/execution.md#exit-status) that belongs to the command `gefe`, a test brings the case about: in this milestone, and in M6 for the cells of a fit. A body that panics ends with status 1, and with the same line whatever the variable `RUST_BACKTRACE` holds.
12. `repeat` ends with status 0 for a result file as it was written. It refuses with status 2: a file in which a byte was changed in a part that the result digest covers, because the stored digest no longer agrees; a file that says `job`; a result of another version line, with a message that names both versions ([ADR-0034](../adr/0034-releases-and-distribution.md)); and a definition with a custom part, or with a setting above a cap. It ends with status 4 for a file in which a value was changed and the digests were computed again: the run then gives another result digest. The reference says what a result file by itself does not protect: whoever can write the file can write its digests.
13. An option above its cap is refused. The message names the cap, and the two other ways to run more: the Rust API, and a job. The help lists every cap, and a test holds that list against the table of limits of the reference.
14. The first-use path of the guide is a script. CI runs it with every change, to show that its commands work. From a fresh copy of the repository it reaches the summary of the first sample within its allowance, as measured on the reference platform. A fresh copy is a new clone in which nothing was built and no package was cached.
15. The built tree of the command holds the admitted packages with the admitted features, and no other. The library without its feature has no third-party package ([ADR-0030](../adr/0030-supply-chain.md)).
16. Each option does what the reference says. A run without a seed option uses the shown default, and prints it. A random seed is printed, so that the run can be repeated. A time limit ends a run as `stopped`, with the reason `time_limit`. Enter ends it as `stopped`, with the reason `cancelled`. Enter is read only while the input is a terminal: the part that reads it is tested with a given input, and a line on a pipe stops nothing. Output as JSON agrees with its description in the reference, and progress goes to standard error alone.
17. Each bundled sample, run with every option but the time at its cap, ends as `completed` within the cap allowance, as measured on the reference platform. The cap on time is at most that allowance.
18. A result names the version line in its definition, and the full version in its environment part. One function derives the line from the version text, and a test holds it: `0.1.0` and `0.1.7` give `0.1`, and `0.2.0-dev` gives `0.2.0-dev`. Between two releases the version of the workspace ends in `-dev`. The summary shows the full version (REP-16).
19. A result states the number of check evaluations and the number of stated answers, beside the evaluations of the search. The summary of a result with an evaluator of the caller's own says, in one sentence, how many check evaluations gefe made, how many answers were stated, also when it was none, and that gefe did not check whether the values are right beyond those answers. The result digest is the same with and without stated answers. A test holds the sentence for a result that the library wrote ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)). Each bundled problem states answers of its own (EVL-10). Where a run that completed no generation has a summary, the sentence does not read as if the evaluator had not been called: the RFC of M3 words it, and a test holds both ([ADR-0048](../adr/0048-what-the-checks-do-not-find.md)).

**Limits that get their numbers.** Every limit of the reader. The caps of the experiment command and the settings of its samples.

**Documentation.** Guide: getting started, from installation to reading a summary. Reference: the result format and what a result file by itself does not protect, the command with its options and caps, the exit statuses, the table of limits with the mechanism of each.

**Release.** Phase 2 ends with the candidate for release 0.2.0.

### Phase 3: Tree GP and symbolic regression

| | |
|---|---|
| Purpose | The first GP form and the main application: formulas that are fitted to data |
| First shows | The text form of an expression and its canonical form; the reading of a data file; the gates on a fit |
| Needs before it starts | Nothing beyond phase 2 |
| At its end, one can | Fit a formula to data from Rust and from the command line, get a front of candidates, and see which checks each of them passed. Search with trees on a problem that is not a regression |
| Release | 0.3.0 |
| Leaves out | The other GP forms, anything governed |

#### M4 Expression language

The one language in which every built-in candidate is evaluated, and so the boundary that holds candidates.

**Delivers.**

- `gefe-math`: the remaining functions of the first operations: exponential, sine, cosine, hyperbolic tangent and power.
- `gefe-expr`: programs and their checked constructor; the first set of operations; evaluation in blocks, with a budget and a check of every intermediate value; complexity; the text form and its reader; the canonical form.

**Not included.** A search (M5). The identity of a candidate, which is a digest, and expressions in result files (M6).

**Accepted when.**

1. Each new function of `gefe-math` returns the bits of its pinned reference, on tables and on generated arguments, with the boundaries of its domain.
2. The constructor refuses a program that breaks any of its four rules. A program that it accepts evaluates without a panic on any input: as a property test, and as a fuzz target over arbitrary programs.
3. Each operation is defined and undefined exactly where its row in [Representations and Evaluation](../design/representations.md#operations) says, at the boundaries and for zeros of both signs.
4. The cost that is charged is the cost computed beforehand. A program over its budget is not evaluated, and with a budget of zero nothing is.
5. No evaluation returns a value that is not finite. A value that is not finite at any instruction gives the fault `undefined`.
6. The result does not depend on the size of a block.
7. A program that is written as text and read back is the same program. The reader refuses a text that is too long or too deeply nested, and does not panic on any text: as a property test and as a fuzz target.
8. The canonical form keeps each of its four promises on generated programs and inputs, special values included. Applying the procedure again changes nothing.
9. The largest and the deepest program that the limits allow goes through every operation on a thread with a small stack (GP-21).
10. `gefe-expr` builds for a target without the standard library, and depends on `gefe-math` only.
11. Evaluation is measured: with arithmetic alone and with functions, with and without the check of intermediate values, and with the platform's functions beside gefe's. The two targets are met: math in software takes at most 1.5 times the platform's functions over a whole evaluation, and the check of intermediate values at most 1.6 times the unchecked evaluation for arithmetic alone and 1.1 times with function calls. The results are compared with the measurements of stage S2 ([Architecture](../design/architecture.md#evidence), checks 6 to 8).

**Limits that get their numbers.** The maximum number of instructions, the size of a block, the length and the nesting of a text.

**Documentation.** Reference: the expression language, with its operations, its text form, and the promises of the canonical form with their limits.

#### M5 Tree GP and symbolic regression

The first GP form, and the first application: a search for formulas, through the Rust API.

**Delivers.**

- `gefe-gp`: trees with their symbol sets and limits; the initializers grow, full and ramp; subtree crossover; subtree, point, hoist and constant mutation; the mapping to a program.
- `gefe-sr`: the data set, the split with its own seed, the regression problem, the metrics, the archive as a collector, and the front with its recommended entry.
- `gefe-core`: the non-dominated set.
- `gefe`: a builder for tree GP with a fitness function of the caller's own; presets for symbolic regression on data in memory. Examples: a fit, and a search with trees that is not a regression.

Hoist mutation is in the first set because requirement GP-09 names it. The architecture's table of tree operators did not list it.

**Not included.** Data files, gates for expressions, and the command (M6).

**Accepted when.**

1. Every tree that an initializer or an operator returns is well formed, agrees in its sorts, and is within its limits, for generated symbol sets and limits.
2. A configuration is refused exactly when its smallest tree does not fit, compared with a slow computation of that tree.
3. The mapping of any valid tree gives a program that the constructor accepts. It does not panic.
4. Where the limits prevent a valid child, the operator returns a copy of the first parent after its fixed number of tries.
5. The deepest tree that the limits allow goes through every operation on a thread with a small stack.
6. A split is a partition of the rows, and depends on the split seed only. Two runs that differ in the seed of the search alone use the same rows.
7. Each metric equals its definition computed the slow way, and is absent where its definition says so.
8. The archive holds at most one entry for each complexity: of two candidates with equal errors, the one that was offered first stays. The front holds no entry that another dominates. Offered in another order, the candidates give a front with the same objectives. The front marks as recommended the entry with the least validation error, among equals the least complex, and none where no entry has a validation error.
9. The training error of a candidate in canonical form equals that of the program it was made from, bit for bit, for every candidate that is brought to canonical form. A difference is a system fault, and a test brings one about.
10. From pinned seeds, a search recovers the formula behind each problem of a fixed set, exactly or to a stated error on rows that it did not see. The outcomes are pinned, and are the same on every platform and number of threads.
11. GP needs no change to the public items of `gefe-engine`: a test holds those items against a reviewed list, and the list is unchanged. `gefe-gp` depends neither on `gefe-ga` nor on `gefe-sr`.
12. An example fits data in memory in a few lines. The tests compile and run it.
13. The measurements are recorded: children made per second by size of tree, evaluations per second over whole runs, and for each problem of the set, how many of thirty seeds recover its formula.
14. The data set refuses a column name that is not an identifier, or that is the name of an operation, `true` or `false`.
15. From pinned seeds, a search with trees solves a problem that is not a regression, through the Rust API, with a fitness function that the test itself gives. The problem is one that each of the four GP forms can state, and its answer is known: the RFC names it. The outcome is pinned, and an example shows the same in a few lines. Tree GP is not only shown as symbolic regression (PRN-10).

**Limits that get their numbers.** The nodes and the depth of a tree, the tries of an operator, the maximum complexity, the budget of one evaluation, the rows and columns of a data set.

**Documentation.** Guide: a first fit in Rust; training, validation and test rows; reading a front.

#### M6 Fitting from the command line

Symbolic regression for someone who has a data file and no program. The quick start is complete here.

**Starts with** a check of the rules of the CSV reader and of the running of gates against working code ([ADR-0020](../adr/0020-data-input.md), [ADR-0024](../adr/0024-validation-gates.md)).

**Delivers.**

- `gefe-artifact`: data tables, read from CSV; expressions in results, with the identity of a candidate.
- `gefe-sr` and `gefe-gate`: the checks of the gates `structure`, `defined` and `holdout` for expressions; the declared domain and the domain points; gates run in order, with their dependencies; validation records for expressions.
- `gefe-report`: the summary of a front.
- `gefe`: validation through the Rust API, with gefe's gates under the parameters that the caller gives, and with gates of the caller's own; the bundled problems of symbolic regression.
- `gefe-cli`: the command that fits a data file, with tree GP, and samples for symbolic regression. The options of a fit are those of [Execution](../design/execution.md#the-experiment-command): the target column, the feature columns, the limits, the seed, the threads and the output. The limits are the sizes of the population and of a candidate, and the numbers of generations and evaluations, and the time. Each option has a preset, and each number has a cap. The data file of the guide.

**Not included.** The gates `range`, `rules`, `outliers` and `extrapolation`. In governed execution they take their parameters from a policy, and they come with it, for a job and for the Rust API alike (M8). A choice between the GP forms (M7).

**Accepted when.**

1. The CSV reader accepts its dialect, and refuses everything else with the line, the column and the rule. For each rule there is a sample file. It counts against its limits while it reads, opens regular files only, and does not panic on any bytes: as a property test and as a fuzz target.
2. A column name that the data set of M5 refuses is refused in a file by the same rule, with the line and the column.
3. An expression in a result is read from its structured form, and its text is checked against it. Equal programs have equal identities. A result with expressions that is written and read back has the same result digest.
4. Each gate agrees with a direct statement of its rule on small cases, and reads the rows that the table of gates names for it ([ADR-0024](../adr/0024-validation-gates.md)). The gates run in their order. `not_run` appears only for a gate whose dependency did not pass. In the Rust API, the call that validates returns an error when a gate cannot be run, and leaves no record. A gate of the caller's own is recorded as `custom`, under the name that the caller gave it, and no output counts it among gefe's gates. A validation record is whole or absent.
5. The domain points of a candidate depend on its identity and on the domain only, hold both ends of every interval, and are the same on every platform.
6. The metrics of each reported candidate are computed again before the gates. A difference is a system fault, and a test brings one about.
7. A fit on the data file of the guide ends with status 0 and a summary of the front, with the metrics for each set and the outcome of each gate. A candidate that passed every preset gate carries the words "passed the preset gates". One that did not carries the name of each gate that it failed, and never those words. Data on which every candidate is undefined gives status 3. A fit always sets a test set aside, and refuses with status 2 a data file with too few rows for its split, before anything runs.
8. `repeat` on the result of a fit gives the same result digest, and refuses to run when the data file has changed.
9. No row of the data appears in a result, a summary or a progress line. The test uses data with values that are easy to find.
10. Each sample states what counts as solved, and reaches it from its shown seed with its presets: a test holds this with every change. Each sample, and a fit on the data file of the guide, ends within the default allowance, as measured on the reference platform. A fit with every option but the time at its cap ends as `completed` within the cap allowance, measured in the same way.
11. The first-use path for symbolic regression is a script. CI runs it with every change, to show that its commands work. From a fresh copy it reaches the summary of a fit within its allowance, as measured on the reference platform. For each cell of the table of exit statuses that belongs to a fit, a test brings the case about.
12. The result digest of a fixed set of fits is pinned as in M3, and is the same on every platform, build and number of threads.

**Limits that get their numbers.** The limits of the CSV reader. The caps of a fit: rows, columns, the size of a file, the sizes of the population and of a candidate, generations, evaluations, time. The number of domain points and of examples in a gate's report.

**Documentation.** The Quick Start of the README, with the command. Guide: fit your own data; reading a result; what "passed the preset gates" says and what it does not. Reference: the CSV dialect, the gates.

**Release.** Phase 3 ends with the candidate for release 0.3.0.

### Phase 4: More GP representations

| | |
|---|---|
| Purpose | Linear, grammar and graph GP, with the same standing as trees |
| First shows | The format of a grammar, and three further forms of a candidate in a result |
| Needs before it starts | Nothing beyond phase 3 |
| At its end, one can | Search with each of the four GP forms, from Rust and from the command line, on a regression and on a problem that is not one |
| Release | 0.4.0 |
| Leaves out | Anything governed |

#### M7 Linear, grammar and graph GP

The three other GP forms, each with the same standing as trees: the same kinds of test, the same problems, a sample of its own.

**Delivers.**

- `gefe-artifact`: the three forms in a definition and in a result. A grammar is part of a definition, as text within the limits of its reader.
- `gefe-gp`: the linear form, the grammar form with the text format of a grammar and its reader, and the graph form.
- `gefe`: presets for each form. `gefe-cli`: a sample for each form, and a fit with each of the four forms.

**Not included.** Further operators of the Cartesian form (GP-18), which stay in the backlog.

**Starts with** a check of a grammar as a part of a definition against working code: a definition that holds a grammar is written, read back and repeated ([ADR-0012](../adr/0012-linear-grammar-graph-gp.md), [ADR-0017](../adr/0017-artifacts-and-persistence.md)).

**Accepted when,** for each of the three forms:

1. Every genotype that an initializer or an operator returns satisfies the invariants of its form and is within its limits.
2. The mapping of any valid genotype gives a program that the constructor accepts, and does not panic.
3. The largest genotype that the limits allow goes through every operation on a thread with a small stack.
4. From pinned seeds, a search with the form recovers the formula behind each problem of the fixed set of M5, exactly or to a stated error on rows that it did not see. From pinned seeds it also solves the problem of M5 that is not a regression, with the fitness function that the test gives. The outcomes are pinned, and are the same on every platform and number of threads.
5. Its sample states what counts as solved, and reaches it from its shown seed with its presets: a test holds this with every change. The sample ends with status 0 within the default allowance, as measured on the reference platform. A fit on the data file of the guide runs with the form, and its result is written, read back and repeated with the same result digest.

For single forms:

6. **Linear.** The result of a program equals a direct interpretation of the instruction sequence, written in the test. No register outside the registers can be named.
7. **Grammar.** Every individual is a sentence of its grammar, checked by a derivation in the test. Each case in which [Representations and Evaluation](../design/representations.md#grammar-gp) refuses a grammar has a sample. The reader of grammars does not panic on any text: as a property test and as a fuzz target.
8. **Graph.** The nodes in use equal those that a slow marking finds. No genotype holds a cycle.

And for the three together:

9. The three forms need no change to the public items of `gefe-engine` and of `gefe-expr`: a test holds those items against a reviewed list, and the list is unchanged.
10. The measurements of M5 are recorded for all four forms, side by side.
11. The crate `gefe-gp` is reviewed as a whole when the second form is in it: what the forms share is in one place. The tree, the linear and the Cartesian module do not use each other. The grammar module uses the tree module, by design ([ADR-0012](../adr/0012-linear-grammar-graph-gp.md)). A check that reads the `use` declarations of each module holds this with every change.

**Limits that get their numbers.** The length of an instruction sequence and the number of registers; the nodes of a graph; the size and the nesting of a grammar.

**Documentation.** Guide: one chapter for each form, with what it suits. Reference: the format of a grammar.

**Release.** Phase 4 ends with the candidate for release 0.4.0.

### Phase 5: Governed execution and review

| | |
|---|---|
| Purpose | The governed path, whole: what a job is allowed and required to do, jobs with their records, the views of a result, review, and handoff to a receiving system |
| First shows | The policy file and the job file; the job directory and its records; the report; the records of a review; the bundle and the check on receipt |
| Needs before it starts | The answer to question Q-43. The answer to question Q-42, before the RFC of M10 |
| At its end, one can | Write a policy, run a governed job under it, stop it, verify its directory, produce the seven views of its result as a file, review it, record a verdict, export a bundle, and check the bundle where it is received |
| Release | 0.5.0, the first with governed jobs. It says that the review from outside has not taken place, until it has (D-14) |
| Leaves out | A job with code of the user's own; exploring a result in an interface |

The phase holds four milestones, as the one exception to the rule of three. The owner decided that the views come in the release that brings review: a reviewer then never adopts a rule from numbers and text alone ([ADR-0039](../adr/0039-reports-with-review.md)).

#### M8 Policy, gates and admission

What governed execution is allowed and required to do, before anything runs.

**Depends on** the owner's decision on [ADR-0021](../adr/0021-trust-boundaries.md), and on the answer to question Q-43: how a job names a bundled problem, how a policy permits one, and what its maxima, its gates and its validation are without inputs and without data. An ADR answers it before the RFC of M8 is written.

**Starts with** a check of the two formats and of admission against working code ([ADR-0023](../adr/0023-policy.md)). Stage S3 built no prototype of them.

**Delivers.**

- `gefe-artifact`: the policy file and the job file in their first versions, with their readers.
- `gefe-job`, as a library: a policy named together with its digest; admission, with the estimate of memory and the cost of validation.
- `gefe-sr` and `gefe-gate`: the gates `range`, `rules`, `outliers` and `extrapolation`; the domain that a policy declares; held-out rows from the file that a policy names.
- `gefe`: the four further gates through the Rust API, under the parameters that the caller gives.
- `gefe-report`: what `preview` prints, with escaping.
- The command `gefe-job`, with `preview` and `draft`.

**Not included.** Running a job (M9).

**Accepted when.**

1. A test holds the fields of each of the two formats against a reviewed list. The job file has no field about gates, about the domain or about held-out rows. Neither file accepts a default, an absent field, an unknown field, or a value that means "unlimited". For each refusal there is a sample file.
2. A request is admitted exactly when every value is within the policy. Lowering any maximum of a policy never admits a request that was rejected before. A rejection lists every violation.
3. A policy whose digest is not the one stated is refused with status 2, and nothing runs. `preview` prints the digest of the policy in full, with the name labeled as what the policy calls itself. That name is text from outside, and is shown in a harmless form.
4. A data file and a held-out file are read once, and refused when the digest differs. A row outside the declared domain is found at admission.
5. Each of the four gates agrees with a direct statement of its rule on small cases. A parameter that a gate does not accept, and a gate that does not apply to the problem, are refused at admission.
6. The estimate of memory and the cost of validation follow their documented formulas, with checked arithmetic: an overflow counts as above the maximum. The estimate is an upper one: a search and its validation, run through the library with the settings of a request whose estimate reaches the ceiling, end within the stress allowance, and the peak that the operating system reports stays below the estimate.
7. No public function of `gefe-job` takes code: a test holds its public signatures against a reviewed list.
8. `preview` prints the maxima of the policy beside the values of the request. It ends with status 0 for a request that would be admitted, and with status 2 for one that would be rejected, and it lists every violation.
9. `draft` writes a job file from the definition of a result, and refuses a definition with a custom part. The drafted file is admitted under a policy that allows its values.
10. The readers of the two formats do not panic on any bytes: as property tests and as fuzz targets.
11. The options of the experiment command have no field for a policy, and the two commands do not depend on each other.
12. A policy says which representations, operations and bundled problems a job may use. A request is admitted for a bundled GA problem, and for symbolic regression with each of the four GP forms, and is rejected for whatever the policy does not name. For a bundled problem, the fields and the rules are those that the answer to question Q-43 gives.
13. A sample policy and a sample request ship with the documentation, and the request is admitted under the policy. A test holds what `preview` prints for them against the table of limits of the reference.
14. Through the Rust API, each of the four gates runs under parameters that the caller gives. Its record is as criterion 4 of M6 has it, and no output of the library uses the words of a policy.

**Limits that get their numbers.** The ceiling of the cost of validation, from the arithmetic. The largest estimate of memory that a policy may allow, by the run of criterion 6. Every other maximum of a policy lies within the ceiling of its limit, which the milestone that introduced the limit has set.

**Documentation.** Guide: writing a policy; writing a request. Reference: the two formats; the formula of the estimate of memory. The governed guarantee with its exclusions (SAF-20).

**Release.** None. The policy and admission are released with the jobs that run under them, after M11. A release with a policy and no job would ship a command for jobs that runs none.

#### M9 Jobs and records

A governed job from admission to a directory that can be verified.

**Starts with** a check of the records, the lock and the stop request against working code on all three operating systems ([ADR-0026](../adr/0026-audit-integrity.md)). The probes of stage S3 ran on Linux only. If the lock does not behave as the design needs on one of the platforms, the design changes through an ADR before the bulk of the work.

**Delivers.**

- `gefe-artifact`: the records, the progress file and the manifest, with their readers, and the verification of a job directory.
- `gefe-job`: the runner with its states; the lock; the stop request; validation in its fixed order; the commands `run`, `cancel`, `status`, `verify`, `show` and `compare`.

**Not included.** Reports (M10). Review and export (M11). A signal handler, a daemon and several jobs in one process, which are deferred.

**Accepted when.**

1. A job runs from admission to its manifest, for a bundled GA problem and for symbolic regression with each of the four GP forms. `run` ends with status 0 when at least one candidate is validated, and with status 3 when the job is `completed` or `stopped` and none is. A rejected job ends with status 2, and a failed one with status 1.
2. For each of the four terminal states, a test brings the state about. The directory then holds the files that [ADR-0026](../adr/0026-audit-integrity.md) lists for the state, and verifies. The output of `verify` names the state.
3. The state of a job and the status of its run are recorded apart, for each row of the table in [Execution](../design/execution.md#states): a search that a count limit ended, one that the time limit ended, a stop request that is seen during the search, and one that is seen during validation. A request that is set after the last read changes nothing, and the records hold none.
4. `verify` goes through the seven steps of [ADR-0026](../adr/0026-audit-integrity.md), and for each step a test makes that step alone fail. Among the cases: a file more and a file fewer than the manifest names, a name that is not a plain file name, a link in the place of a file, a changed byte, a removed event, a changed order, a file that has its digest and is not valid in its format, a lock file that is not empty, and a last event that names another state than the files show. A change to the manifest itself is found by whoever kept its digest: `verify` prints that digest, and the documentation says so. Verification ends with status 4 for a mismatch, also for a manifest that is not a valid document. It ends with status 2 for a directory without a manifest, for one that holds neither a manifest nor a lock file, which is not a job directory, and for a format version that the build does not list. The lock file is not read: verification asks only that it is a regular file of no length.
5. With a failure brought about at each write, every job ends with a manifest, or with a directory without one that `status` reads as interrupted. `status` passes over a last line that is not whole, and says so.
6. A stop request that is seen during the search ends the job as `stopped` by `cancelled`, with nothing validated. So does one that is set when validation begins. One that is seen before a later candidate leaves whole validation records for the candidates before it, and none after it. The request is read before each candidate, the first included. These properties are tested on the request in memory, because the file is looked for at an interval.
7. A request that exists before the start keeps the job from starting: status 2, and nothing is created. `cancel` places a request only where a job is at work, and ends with status 2 elsewhere. A request after the end changes nothing.
8. A time limit ends the search, and validation then runs in full. The job is `stopped` by `time_limit`, and its exit status follows from validation.
9. A process that is ended at random moments leaves a directory that verifies, or one without a manifest, every time. An interrupted job is never continued.
10. Of two processes that start a job in one directory, one succeeds. The lock tells a job at work from an interrupted one on every platform of CI, also for two readers that ask at the same moment: the runner holds an exclusive lock, and a reader tries a shared one.
11. One thread of the runner asks at a fixed interval whether the request name exists, and the search and the validation read the request from memory alone, never from the file system. A link, a directory or a pipe under that name has the same effect as a file, and is never opened.
12. The same search under two policies gives the same result digest and two validation parts.
13. `compare` ends with status 0 for equal result digests and 4 for different ones, and with status 2 for a job without a result and for two jobs of different version lines. `show` verifies before it prints. The experiment command refuses to show and to repeat the result file of a job. For each cell of the table of exit statuses that belongs to `gefe-job`, a test brings the case about.
14. A job whose estimate of memory reaches the largest value that a policy may allow runs to its end within the stress allowance, as the same settings did through the library in M8. The peak that the operating system reports stays below the estimate.
15. The time that a job adds to the same search through the library is measured.
16. The readers of the records, of the progress file and of the manifest do not panic on any bytes: as property tests and as fuzz targets.
17. The summary of a job prints the digest of its policy in full, with the name labeled as what the policy calls itself. The words "validated under policy" stand only with a candidate that passed every gate of the policy ([ADR-0024](../adr/0024-validation-gates.md)).

**Limits that get their numbers.** The size of the records and of the progress file. The interval at which the request is looked for.

**Documentation.** An operations guide: running a job; ending one by a stop request, and what a signal does; the limits that only the operating system can hold; keeping the digest of a manifest elsewhere; file systems on which a lock does not work. Reference: the job directory and its records; the table of exit statuses. Everything in the list "What users are told" of the [Safety Design](../design/safety.md#what-users-are-told) that concerns jobs. The list is complete with M11.

**Release.** None. Governed jobs are released together with their review, after M11: review computes again, and computing again stays within a version line ([ADR-0034](../adr/0034-releases-and-distribution.md)). A release with jobs alone would leave them without a release that can review them.

#### M10 Reports without a display

The views that the owner asks for, as a file that a batch can produce and a browser can open. They are built before review, so that a reviewer has them at hand from the first release with governed jobs.

**Depends on** the design of reports (question Q-42): the command and its arguments, the format, the exit statuses, the content of each view, and what a report shows for a result without expressions. It also says what a report shows of a candidate that a review added by an edit: such a candidate is in the records of the review, and not in the job directory. One point of it bears on releases. Three views evaluate a candidate: prediction curves, residuals, and behavior outside the range of the data. If that counts as computing again, such a view is made only by a release of the version line that made the result or the job ([ADR-0034](../adr/0034-releases-and-distribution.md)). The reports come with the release that first brings jobs, so every job has a release of its own line that makes every view. The point remains for a result file of an earlier line. An ADR answers the question before the RFC of M10 is written.

**Starts with** a check of that design against working code.

**Delivers.**

The list below is what the requirements fix. The design of reports is not written yet (question Q-42).

- `gefe-report`: a report from a result file or from a verified job directory. Its views are the front, the progression of fitness, diversity, the expression as a tree, prediction curves, residuals, and behavior outside the range of the data. It also compares candidates and summarizes validation.
- The command that makes a report, as the answer to question Q-42 names it.

**Not included.** Exploring a result in an interface (M13).

**Accepted when.**

1. Each of the seven views is produced without a display, from the sample job of the tests.
2. The same input gives the same bytes. The report of a fixed job is pinned.
3. No text from outside reaches the report unescaped, in any view. The report refers to nothing outside itself.
4. A view of data points is made only when the data file is given and its digest matches. The report then says that it shows data. Without the file, the report says which views are missing, and shows the others.
5. The report of a job is made only from a directory that verifies and holds a result.
6. The crate still contains no search code.
7. Two candidates of one result are compared in one view, and the validation of each candidate is summarized gate by gate (VIS-04).

**Documentation.** Guide: making and reading a report.

**Release.** None. The reports are released with the jobs that they show and with review, after M11 ([ADR-0039](../adr/0039-reports-with-review.md)).

#### M11 Review and handoff

From a verified job to a decision by a person, and from there to a bundle that another system can check. Review and handoff are for expressions ([ADR-0025](../adr/0025-review-model.md)). The reports of M10 exist when review is built. A report is not a condition of a verdict: the rules of review are those of the record, and this milestone adds none ([ADR-0039](../adr/0039-reports-with-review.md)).

**Starts with** a check of the review records and of the bundle against working code ([ADR-0025](../adr/0025-review-model.md), [ADR-0026](../adr/0026-audit-integrity.md), [ADR-0027](../adr/0027-handoff.md)): the lock of a review on all three operating systems, an event that is cut short, and two commands that record at one moment.

**Delivers.**

- `gefe-artifact`: the events of a review and the documents of a bundle, with their readers, and the verification of a review and of a bundle.
- `gefe-review`: the rules of review, the export and the check on receipt, as a library; the command `gefe-review`, and the command `gefe-check`.

**Accepted when.**

1. A review is opened only when the five conditions of [ADR-0025](../adr/0025-review-model.md) hold. A job directory that does not agree with its manifest, and a policy other than the one stated, end with status 4. A job directory without a manifest, a directory of the review that exists already, a job without a result, candidates that are not expressions, and a job of another version line end with status 2. Every later command of `gefe-review` ends with status 2 for a directory that holds no review and for a job of another version line, and with status 4 for a review that does not verify.
2. A verdict of adoption is recorded only for a candidate with a validation record for exactly the domain in which the rule applies, in which every gate passed. The library refuses anything else, not only the command.
3. A test holds the parts of the review sheet against a reviewed list. The sheet shows the digest of the policy in full, the state of the job with the status of its run, the fault counts, and the gates that the policy does not set.
4. An edited candidate has a new identity, the origin `edited` and no validation record. A text that gives the same canonical form gives the same identity, and an edit that changes nothing, or that equals a candidate which the job or the review already holds, is refused with status 2. The gates run again under the same policy before the candidate can be adopted. In a review, a gate that cannot be run is refused with status 2 and leaves no record. A gate that fails ends the command with status 3, and its record is kept.
5. A conditional adoption needs where the rule applies, what it gives elsewhere, and the date to review by. What it gives elsewhere is no answer, or a finite fixed value, which lies within the range where the policy sets the gate `range`. A verdict `adopted` carries no condition: one that names a fixed value or a date is refused.
6. The review state of a candidate is read from the events: `unreviewed` without a verdict, otherwise its last verdict, and `expired` for a conditional adoption whose date has passed. No event is ever replaced. A command that records holds the lock of the review: of two commands that record at the same moment, the second ends with status 2. After a command was ended in the middle of an event, the next one passes over the file and names it, also where several writes failed in a row. A review at its maximum takes no further event. A review directory verifies by the four rules of [ADR-0026](../adr/0026-audit-integrity.md).
7. Only a candidate whose last verdict is an adoption, and whose date has not passed on the given date, is exported. A bundle is written in the order of [ADR-0027](../adr/0027-handoff.md): its files, then the event `exported`, then its manifest. The export holds the lock of the review from its first step to its last, and refuses a directory of the bundle that exists. A process that is ended between the event and the manifest leaves an event that names no bundle, and never a bundle without its event.
8. A bundle cannot be written without its rule, its decision, its evidence, its policy, its test vectors and the events of its review.
9. A rule answers for every input: with the value of its expression where it applies, and with what it gives elsewhere otherwise.
10. `gefe-check` takes four arguments, and has no default for any of them. It ends with status 0 for an unchanged bundle with the expected digest of its manifest, the expected digest of its policy, and a date up to and including the date to review by. For each of its seven checks, a test makes that check alone fail, and the command ends with status 4. It ends with status 2 for wrong arguments, for a directory without a manifest, for a format version that the build does not list and, after its first check, for a bundle of another version line. Its output says which gates it ran again and which it only read.
11. The test vectors of a bundle are computed again on receipt, and compared as exact bits.
12. The readers of a review and of a bundle do not panic on any bytes, and the check on receipt does not on any bundle: as property tests and as fuzz targets.
13. The crate `gefe-review` contains no search code, and the built tree of `gefe-check` holds none.
14. For each cell of the table of exit statuses that belongs to `gefe-review` and `gefe-check`, a test brings the case about.

**Limits that get their numbers.** The events of a review. The test vectors of a bundle. The sizes of a bundle's files.

**Documentation.** A guide for the reviewer, which leads through the report of a job beside the review sheet, with what a review can and cannot show about held-out rows. A guide for the receiving side: the check on receipt with its four arguments, what a passed check does not show, what a bundle discloses, and what another implementation of a rule has to reproduce. Reference: the review records and the bundle. With this milestone the list "What users are told" of the [Safety Design](../design/safety.md#what-users-are-told) is complete in the guide.

**Release.** Phase 5 ends with the candidate for release 0.5.0. It is the first release with governed jobs, and it brings the whole governed path: a job can be run, shown in its views, reviewed and handed over with one release. Until someone outside the project has reviewed that path, the README and the notes of every release that brings governed jobs say that it has not had that review. The owner names the release before which it is needed, and it is version 1.0 at the latest (decision D-14).

### Phase 6: Isolated evaluation

| | |
|---|---|
| Purpose | An evaluator that does not return is ended, and the run ends in order and says why. Governed jobs on a problem of the user's own become possible, if the answer to question Q-45 allows them |
| First shows | The boundary between two processes: a worker, and the protocol that it speaks |
| Needs before it starts | The answers to questions Q-45 and Q-46. The owner decides the record that answers Q-45 |
| At its end, one can | Run a search in worker processes, where an evaluator that does not return is ended, on each of the three platforms. Run a governed job on a problem of one's own, as far as the design allows it |
| Release | 0.6.0 |
| Leaves out | Evaluators in other languages; a listener (question Q-41). A run inside the process, which stays as it is |

#### M12 Isolated evaluation

Evaluation in a worker process, as a driver that a caller chooses. Decided with decision D-08 ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)).

**Depends on** two answers. Question Q-46 is answered before the result format is built: what the formats and the words have to leave room for, so that this milestone adds to them and reverses nothing. Question Q-45 is the mechanism: how a program offers its evaluator to a worker; the protocol between the two processes; the limits on each platform; whether the runner of a governed job runs under the same supervisor; and what a governed job with an evaluator of the user's own promises. An ADR answers it before the RFC of M12 is written, and the owner decides that record, because it changes what [ADR-0021](../adr/0021-trust-boundaries.md) says governed execution takes.

**What is certain, and what is not.** Ending a process needs only the standard library, on all three platforms. A limit on the memory of a process needs `unsafe` code or a dependency at run time, and gefe's rules exclude both today ([ADR-0029](../adr/0029-code-policies.md), [ADR-0018](../adr/0018-dependencies-and-features.md)). The answer to question Q-45 says how memory is limited: from outside, by an exception that the owner decides, or not at all on a platform. Criterion 2 is written so that each of these outcomes can be stated.

**Starts with** a check of that design against working code, on each of the three platforms: starting a worker, ending one that does not return, and what the platform offers to limit memory.

**Delivers.**

The list below is what the requirements and [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md) fix. The design is not written yet (question Q-45), and the criteria are completed when it is.

- A driver that evaluates in worker processes, for a search through the Rust API.
- Governed jobs on a problem of the user's own, as far as the answer to question Q-45 allows them.
- The crates that the answer names.

**Accepted when.**

1. An evaluator that never returns is ended after its time for one evaluation, on each supported platform. The run ends in order: with the status `stopped` and a stop reason of its own, a whole number of generations, and nothing that reads as a completed result. The outcome names the candidate whose evaluation was ended, and the limit ([ADR-0051](../adr/0051-an-evaluation-that-was-ended.md)).
2. Memory: on each supported platform, the reference says what limits the memory of a worker, as the answer to question Q-45 has it, and a test shows it where gefe sets the limit. Where gefe sets none, the table of platform differences says so, and says what a user can set from outside ([ADR-0036](../adr/0036-platforms-and-rust-version.md)).
3. A worker that crashes, or that is ended from outside, does not take the run's records with it. The run ends with an error that names the reason, and gives no result. No job directory is left in the state `completed`, or with a result.
4. The same definition gives the same result digest with workers as without, for every genotype and every GP form, and with any number of workers.
5. The checks inside the process hold across the boundary: the stated answers, and the sample that is evaluated twice.
6. Whatever a worker sends is read by a bounded, strict reader, which does not panic on any bytes: as property tests and as a fuzz target. Nothing that a worker sends can widen a limit.
7. The cost of the boundary is measured: the time of an evaluation with and without it, for evaluators of three stated costs. The guide says from which cost it pays.
8. Where the answer to question Q-45 allows a governed job with an evaluator of the user's own: its directory says that code of the user's own ran, and under which limits, and no summary says more about its candidates than the gates showed.
9. A run inside the process behaves as before this milestone, and its documentation still says that an evaluator which does not return cannot be ended there.
10. The [Threat Model](../design/threat-model.md) has the rows of the new boundary, and each has a test that names it.

**Limits that get their numbers.** The time for one evaluation. The memory of a worker, where gefe sets it. The number of workers. The size of a message.

**Documentation.** Guide: when to use workers, and what they cost. The first page about a fitness function of one's own is changed: a run that does not end is ended where workers are used, and only there. Reference: the limits on each platform, in the table of platform differences.

**Release.** Phase 6 ends with the candidate for release 0.6.0. Two of the residual risks change with it ([Residual Risks](residual-risks.md), entries 1 and 2).

### Phase 7: Viewer

| | |
|---|---|
| Purpose | Exploring and reviewing a result in a graphical interface |
| First shows | The interface |
| Needs before it starts | The trial of toolkits that decision D-10 asks for. The answer to question Q-40 |
| At its end, one can | Explore a result, and review a job, in an interface that enforces every rule of review through the library |
| Release | Later. Its number is given when the phase is planned |
| Leaves out | Nothing that the requirements name |

#### M13 Interactive viewer

**Depends on** the trial of toolkits that decision D-10 asks for, and on the design of the viewer (question Q-40), which follows it. The milestone is planned in detail then, and it starts with a check of that design against working code, as rule 13 of "What holds for every milestone" has it. Its criteria as far as the requirements fix them today:

1. The viewer reads artifacts only, contains no search code, and changes no file outside a review (VIS-02, VIS-09, REV-04).
2. Every rule of review is enforced by the library `gefe-review`, which the viewer calls. The viewer adds no rule and relaxes none.
3. Every text of the interface comes from a table of languages, and at least two languages are shipped (VIS-05).
4. Behavior is tested at three levels: state logic without an interface, the interface without a display, and the real one. The window size is set at launch, every directory that the application reads can be redirected, the theme and the language are fixed by its own configuration file, and its actions are reachable through the accessibility interface (VIS-06, VIS-07).
5. Layout is checked for every text size, language, theme and window size that the application offers.

## First sets

The architecture names genotypes, operators and operations as suggestions. This is what the plan schedules. The RFC of a milestone can add to its list. It takes nothing from it without the owner's decision.

| Milestone | First set |
|---|---|
| M1 | Real vectors and bit strings. One-point, two-point and uniform crossover; Gaussian mutation and uniform reset for real vectors; bit flip. Tournament selection. The schemes `Generational`, `Plus` and `Comma` |
| M2 | Integer vectors and permutations. Arithmetic crossover; uniform reset and step for integer vectors; order crossover, swap and inversion for permutations |
| M3 | The gate `structure` for GA candidates. The bundled GA problems |
| M4 | The operations of the table in [Representations and Evaluation](../design/representations.md#operations) |
| M5 | Trees: grow, full and ramp; subtree crossover; subtree, point, hoist and constant mutation. The four metrics of [Representations and Evaluation](../design/representations.md#metrics), with the mean squared error as the training error |
| M6 | The gates `structure`, `defined` and `holdout` |
| M7 | The operators that the architecture lists for the linear, the grammar and the graph form. A fit with each of the four forms |
| M8 | The gates `range`, `rules`, `outliers` and `extrapolation` |

Sample and test problems are defined by a formula or generated from a seed, by code in the repository. gefe bundles no data from a third party ([ADR-0032](../adr/0032-measurement-and-allowances.md)).

Two rows of the baseline are scheduled in part, and the owner decides that with the plan ([ADR-0031](../adr/0031-milestones.md#the-first-sets)). For CLI-09, the command line gets every algorithm through samples and fits, and no choice of operators and no levels of verbosity. For CLI-12, distribution is the repository at a tag, and the package registry on an authorization of its own; prebuilt programs and container images are not scheduled.

## Testing

What each milestone has to test is fixed by three things together: the criteria above, the catalog of the [Testing Strategy](../design/testing.md) for its crates, and "what holds for every milestone". This table says when each means of testing starts.

| Means | From | Runs |
|---|---|---|
| Unit, property and regression tests | M1 | With every change |
| Comparison of whole runs across platforms, builds and, from M2, numbers of threads | M1 | With every change |
| The tests of the core layer, and from M3 of the canonical encoding, under the interpreter, for a big-endian and a 32-bit target | M1 | With every push to the main branch, and before a release ([ADR-0046](../adr/0046-what-starts-a-gate.md)) |
| Mutation testing | M1 | At the end of each milestone, on what it built or changed. Before a release, on the whole |
| Stress tests, among them the stress runs, each ceiling of a size by itself | M1 | With every push to the main branch, and before a release, on each supported platform |
| Smoke tests of each command, with its exit statuses | M3 | With every change |
| Fuzz targets: results (M3), programs and their text (M4), data tables (M6), grammars (M7), policies and job files (M8), records, progress files and manifests (M9), reviews and bundles (M11), the messages of a worker (M12) | M3 | With every push to the main branch, and before a release. Each target also runs as a property test with every change |
| The first-use path, as a script | M3 | With every change, without a bound on its time |
| Measurements against the allowances: each sample, each first-use path, a run at the caps | M3 | With every push to the main branch, and before a release, on the reference platform. Also when a milestone is accepted. They are also taken on the two other platforms before a release, where they decide nothing and are recorded ([ADR-0036](../adr/0036-platforms-and-rust-version.md)) |

Where each of these runs is decided in [ADR-0033](../adr/0033-ci-and-gates.md).

## Documentation

| Part of the book | Grows with |
|---|---|
| Guide, for new users | M2: a first search. M3: getting started with the command. M5 and M6: fitting formulas. M7: the GP forms. M8 and M9: policies, requests, operations. M10: reports. M11: review and receipt. M12: workers |
| Reference, for intermediate users | M3: result format, command, exit statuses, limits. M4: expression language. M6: data files, gates. M7: grammars. M8: policy and job files. M9: job directory and records. M11: review records and bundle. M12: the limits of a worker on each platform |
| Design, for maintainers | Kept in step with the code by ADRs, at every milestone |
| Project, for maintainers | M1: a page for contributors and a page of measurements. Requirements, matrix, risks and this plan at every milestone |
| API documentation | Every public item, from M1 |
| README | M2 and M3: the Quick Start. M6: the Quick Start for a data file |

The statements of "What users are told" in the [Safety Design](../design/safety.md#what-users-are-told) enter the guide with the milestone that builds what they describe, and are complete with M11. Documents are verified against requirements and design at every release (CON-15, DOC-02).

## Targets

Decided in [ADR-0032](../adr/0032-measurement-and-allowances.md), which the owner accepted with the plan.

### Performance

No source gives a number. The numbers below were proposed by the architect, and the owner authorized them with the plan (D-13). The plan sets allowances, which limits and defaults have to fit, and targets that a measurement can miss. **No run is ended by an allowance.** The allowances decide the defaults, the caps of the experiment command and the ceilings of sizes, and through them the largest settings that gefe accepts.

| Allowance | Time | Memory | Applies to |
|---|---|---|---|
| Default | 10 seconds on one thread | 256 MiB | A run with default settings: every bundled sample, and a fit on the data file of the guide |
| Cap | 10 minutes | 1 GiB | A run of the experiment command with every option but the time at its cap. It ends as `completed`, and the cap on time is at most this allowance |
| First use | 5 minutes | — | Each first-use path, from a fresh copy of the repository to its first summary, the build included. A fresh copy is a new clone in which nothing was built and no package was cached |
| Stress | 30 minutes | 8 GiB | One stress run at the ceiling of one size: that limit at its ceiling and every other setting at its default, for at least two generations after the first evaluation. The figures assume the machine of the hosted service, which was not verified |

Allowances are measured on the reference platform, on the machine of CI, with the release build that CI makes, where everyone can see the result. The stress allowance is held on each supported platform, and the other measurements are also taken on the two other platforms before a release, where they decide nothing. Memory is the peak that the operating system reports for the process. A check of an allowance is a measurement, and not a gate of a push: it depends on the speed of a machine. It runs with every push to the main branch, before a release, and when a milestone is accepted. A run above its allowance is run once more, and a run that is above it twice is a finding.

A ceiling is of one of two kinds. The ceiling of a size, such as a population or a file, is a value at which a stress run has ended within the stress allowance. The ceiling of a limit on an amount of work, such as a number of generations, follows from the arithmetic: nobody runs the largest number of generations, and the plan claims no run of that length.

Four targets, each of which a measurement can miss:

| Target | Value | Checked |
|---|---|---|
| A sample solves its problem | Each bundled sample states what counts as solved, and reaches it from its shown seed with its presets | With every change, as a test, from the milestone that ships the sample. That the run fits the default allowance is measured |
| Math in software | At most 1.5 times the platform's functions over a whole evaluation. Stage S2 measured 1.13 to 1.44 ([Architecture](../design/architecture.md#evidence)) | M4, and at each release review |
| The check of intermediate values | At most 1.6 times the unchecked evaluation for arithmetic alone, and 1.1 times with function calls. Stage S2 measured 1.5 and 1.05 | M4, and at each release review |
| Building a generation report | At most 5% of the engine's own time for a generation, at each of three sizes of population (TEL-08). Nothing was measured yet | M2, and at each release review |

A milestone with a missed target is not accepted until the target is met, or the owner has changed it. At a release review, a missed target is a finding: it is met before the release, or the owner changes it. A ratio is measured on a development machine, both sides in one run, and one that misses is measured once more before it counts as missed. At the release review of each phase, the owner sets a target for each benchmark of the phase from its recorded baseline. Until then the rules below hold.

| Rule | Content |
|---|---|
| A baseline for each benchmark | The first measurement is recorded with the machine it was taken on. It is compared with the exploratory measurement of stage S2 where one exists, and a result that is worse by more than half is examined before the milestone is accepted |
| No silent slowdown | At a release review, each benchmark is run for the release and for the one before, on one machine, one after the other. A slowdown above 10% is fixed, or is in the changelog with its reason |
| Overhead | The time that the engine and the driver take for each individual and generation is measured and published. The guide says for which cost of an evaluation it stays below 5% of a run |
| No claim without a benchmark | A sentence about speed in the documentation names the benchmark behind it (QLT-03) |

### Benchmarks

Each milestone adds the benchmarks of what it builds, as programs in the repository ([ADR-0032](../adr/0032-measurement-and-allowances.md)).

| Milestone | Measures |
|---|---|
| M1 | The generator; the first math functions beside the platform's; the engine's own time for each individual and generation, at three sizes of population |
| M2 | Parallel evaluation against evaluation in sequence, for evaluators of three stated costs; the pass that builds a generation report, as a share of the engine's own time |
| M3 | Writing and reading a result; SHA-256; the first-use path |
| M4 | Evaluation of expressions over a table: arithmetic alone and with functions, with and without the check of intermediate values; gefe's math functions beside the platform's; bringing a program to canonical form |
| M5 | Making children, by size of tree; evaluations per second over whole runs; how many of thirty seeds recover each formula of the problem set |
| M6 | Reading a data file; running the gates for one candidate |
| M7 | The same as M5 for the three other forms, side by side with trees |
| M8 | Admission; the gates of a policy against the cost that admission computed |
| M9 | A job beside the same search through the library |
| M11 | Verifying a job directory and a bundle |
| M12 | An evaluation in a worker beside the same evaluation in the process, for evaluators of three costs |

### Security

| Target | Value | Checked |
|---|---|---|
| `unsafe` code in gefe's crates | None | By the compiler, in every build |
| A panic that an input can cause | None known. Lints as errors; a property test for each reader; each fuzz target for 10 minutes with every push to the main branch, and for an hour before a release, without a finding | With every change; with every push to the main branch; at a release review |
| Known vulnerabilities in the dependency tree | None at a release. An advisory that appears later is handled as a defect of the highest priority | With every change; at a release review. From the first release on also by the calendar, for the releases that are supported ([ADR-0046](../adr/0046-what-starts-a-gate.md)) |
| Licenses outside the allow-list | None | With every change |
| Third-party packages at run time | None for the library; 5 with its feature; 10 for the commands `gefe` and `gefe-job`; 5 for `gefe-review` and `gefe-check`. A change needs an ADR | A test of the built tree, with every change |
| Mutants that survive in the core layer and in enforcing code | None without a test or a written reason | At each milestone review, for what the milestone built or changed; before a release, for the whole |
| Result digests | The same on every platform, build and number of threads of CI | With every change |
| Limits | Each is tested where the setting is made: accepted at its value, and refused one beyond where a value beyond can be stated. Each ceiling of a size is run by itself | With every change; with every push to the main branch |
| Threats | Each answer of the Threat Model that is built has a test that names the threat | At a milestone review |
| Review from outside | The governed path is reviewed by someone outside the project before a release on which others rely for governed results. By the owner's decision D-14, the owner names that release later, and it is version 1.0 at the latest. Until that review, every release that brings governed jobs says that it has not taken place | The owner, at the release review of phase 5, and at each one after it until the release is named |
| Release duties | A security audit; the Threat Model brought up to date; documents verified | At a release review |

## RFCs, handoffs and reviews

Decided in [ADR-0035](../adr/0035-rfcs-handoffs-and-reviews.md).

- **One RFC for each milestone**, with the milestone's title. It fixes what this plan leaves open: the names of the public items and the lists of samples. For each limit it names what sets the value, a measurement or for the ceiling of an amount of work the arithmetic, and a provisional value to build with. The value that results enters the table of limits, and the outcome of the RFC records it. An RFC cannot drop a criterion of this page.
- **Written one milestone ahead.** The RFC of M1 is written when the plan is authorized. The RFC of each later milestone is written while the milestone before it is under review, so that it uses what was learned. An RFC is accepted by the architect when the development team has read it and the owner has decided what is reserved to the owner.
- **One handoff for each accepted RFC**, with a file for each unit of work. It tells the development team what to read, what to build, what not to touch, and what evidence to return. Work on a milestone starts on the owner's word, when its handoff is ready.
- **A check first**, where the cut asks for one: it is the first unit of the handoff, and no other unit starts before it is approved (rule 13 of "What holds for every milestone").
- **A review request** comes back for each unit, with its evidence. The architect reviews it and records the outcome in the handoff at once, with any condition. The RFC gets the outcome of the whole milestone when it ends.

The numbers of RFCs are given when they are written ([RFC 000](https://github.com/nabbisen/gefe/blob/main/rfcs/done/000-rfc-lifecycle-policy.md)), so the portfolio is listed here by milestone, and in the [RFC index](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md) by number once an RFC exists.

## Releases

Decided in [ADR-0034](../adr/0034-releases-and-distribution.md), which the owner accepted with the plan. A release closes each phase. The phases are those of [ADR-0031](../adr/0031-milestones.md). The place of the reports is that of [ADR-0039](../adr/0039-reports-with-review.md). Where the release rules speak of a second release in the last phase, for the viewer, they describe the first cut. Here the reports are released with phase 5, and the viewer is the last phase, with a release of its own.

| Release | After | Brings |
|---|---|---|
| 0.1.0 | M2 | GA from Rust: the kernel and the library |
| 0.2.0 | M3 | Results and the experiment command |
| 0.3.0 | M6 | Tree GP and symbolic regression, from Rust and from the command line |
| 0.4.0 | M7 | The four GP forms, from Rust and from the command line |
| 0.5.0 | M11 | Governed execution, whole: policy, jobs and their records, the reports, review and handoff |
| 0.6.0 | M12 | Isolated evaluation |
| Later | M13 | The interactive viewer |

Each is a candidate that the architect prepares and the owner approves. A release is a tag in the repository. Publishing to the package registry, or anywhere else, is a separate authorization of the owner's for each route. A fix for a released version is cut from a branch that starts at its tag, and only the latest line gets fixes ([ADR-0034](../adr/0034-releases-and-distribution.md)).

Six releases before the viewer mean six release reviews. The first cut had five. What the finer cut buys: the first release comes after two milestones, so the release procedure is tried while little depends on it, and a pace is known early; and the result format gets its first users before expressions are built on it. What it costs: one more review, and one more version line. Computing again stays within a version line, so a user who moves to a newer line keeps the older release for what the older line made (risk R-36).

Governed execution is released whole, and on purpose. A job is reviewed only by a release of the version line that ran it, so a release with jobs alone would leave every one of them without review for good. And a policy is of no use before a job can run under it.

The reports come with governed execution, in release 0.5.0, by the owner's decision ([ADR-0039](../adr/0039-reports-with-review.md)). The plan first had them two releases later, after isolated evaluation. A reviewer would then have adopted rules from numbers and text alone for two version lines, and the jobs of those lines might never have got the three views that evaluate a candidate. What the decision costs: release 0.5.0 waits for one more milestone, M10, and for the design of reports, and phase 5 is the longest stretch between two releases. A report reads a result file of an earlier line, and shows the views that only read. Whether it can show the three views that evaluate a candidate for such a file is part of question Q-42.

## What is not planned

- **The backlog.** Rows with the status Backlog in the [Requirements](requirements.md) are in no milestone: among them checkpoints, further search methods and selection schemes, engines that select by dominance, telemetry backends, and a daemon.
- **Deferred functionality.** The items of [Deferred Functionality](../design/deferred.md) keep their place there, with what keeps each possible.
- **Prebuilt programs and container images.** They wait for a decision on how they are built and verified ([ADR-0034](../adr/0034-releases-and-distribution.md)).
- **The viewer in detail.** It waits for the trial of toolkits that decision D-10 asks for.

When the milestones of the plan are done, or when no substantial theme remains, the architect reports that to the owner, and the two plan the next stretch together.

**Proposed on 2027-01-02,** after the owner asked for a schedule that reaches further: a stretch of seven phases after the viewer, each with its theme, what it needs, and the rows of the requirements and the deferred items that it draws on. None of it is in this plan. A phase of it enters the plan by the owner's decision, and gets its milestones and criteria then ([ADR-0052](../adr/0052-the-schedule-past-the-viewer.md), and the [roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md)). The same record holds the owner's word on version 1: the step from version 0 to version 1 is not determined mechanically, and requires the owner's clear confirmation and decision.

## Risks of the plan

| Risk | Answer |
|---|---|
| No pace is known, so the plan cannot say when anything is ready (R-35) | Sizes instead of dates. The first milestone gives a pace, and the plan is reviewed at the end of each phase |
| Formats are used from M3 on and extended in later milestones; an early mistake is carried (R-19) | Every format has a version, readers refuse what they do not know, and formats are marked unstable before 1.0. A change of format is a minor release |
| Results, jobs and bundles of one version line are not computed again by the next (R-36) | A result and a job directory are read and verified by every later release ([ADR-0034](../adr/0034-releases-and-distribution.md)). A review and a bundle are read only by a release of their own line, because none of their commands reads without computing. Releases of one line compute the same. Each release says what it does to results, and stays available as its tag. Jobs and their review come in one release |
| The first searches are weaker than users expect (R-32) | The recovery rates of M5 and M7 are measured and published as they are. Deferred improvements, such as fitted coefficients, are then decided on evidence |
| The full set of tests exists only in a hosted service, whose properties were not verified (R-37) | Every gate is a script in the repository that runs anywhere, and the workflows only call them. The release review runs the gates again on the reference platform, on a machine of the project. For macOS and Windows the evidence is the service's |
| The run and review layers were designed without a prototype (R-31) | M2, M3, M6, M7, M8, M9, M10, M11 and M12 each start with a check of the design against working code, and so does M13 when it is planned |
| Governed execution and review are tried in code last, in phase 5. A fault of their design is found late | Each of their milestones starts with a check against working code, and a change goes through an ADR first. Building a governed path in the first phases would have put it around GA candidates, which have one gate, and it would have been built again for expressions |
| A fitness function of the user's own that does not return cannot be ended from inside the process, and its memory is not bounded | By decision D-08: from the first release, gefe checks what it can see, and the first page about a fitness function lists what the checks do not find. Phase 6 adds a driver with worker processes, which ends such an evaluator. A run inside the process stays as it is ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md), [Residual Risks](residual-risks.md)) |
| Isolated evaluation is designed after the formats that it touches are released. A limit on memory may need an exception to gefe's own rules, or may not be possible on a platform | What the formats leave room for is answered before the first of them is built (Q-46). The memory half is stated as uncertain, and its design is the owner's to decide (Q-45) |
| Seven phases mean one more release and version line than the first cut (R-36) | Each release but the fifth is smaller. Every release stays available as its tag, and each says what it does to results |
| Phase 5 holds four milestones, three of them large. It is the longest stretch between two releases, and it shows the most at once (R-17) | Each of its milestones is accepted by itself, and starts with a check of its design against working code. The owner sees the state at the end of each. The four are one release by two decisions: a job is never released without its review, and review never without the views ([ADR-0039](../adr/0039-reports-with-review.md)) |
| Three platforms with the same gates cost more machine time, and the hosted service was not looked at (R-37) | The properties and the cost are found out before the workflows are written. A gate that examines the code and not a platform runs once ([ADR-0036](../adr/0036-platforms-and-rust-version.md)) |
| An open decision is taken differently from what the plan assumes | The table of assumptions names the milestones that change |
| Six points of the design are open (Q-42 to Q-47). Two were found only by a reading of the plan, two by the owner's question about a user's own code, and one by a reading after the owner's decision | Each has the RFC before which it is answered by an ADR. The check that starts a milestone is where a further gap of this kind is met. Q-47 is answered since 2026-12-30 ([ADR-0047](../adr/0047-the-check-sample.md)), and Q-44 and Q-46 since 2026-12-31 ([ADR-0049](../adr/0049-the-validation-record-outside-a-job.md), [ADR-0050](../adr/0050-room-for-isolated-evaluation.md)) |
| Governed execution reaches users only with the fifth release, which also waits for the reports | The four GP forms are released before it, and a job is never released without its review. The owner can ask for an earlier release of jobs alone, and decides then that those jobs stay without review |

## Changing the plan

- The order of work inside a milestone, and the content of its RFC within these criteria, are the architect's.
- A criterion is dropped or weakened, a milestone is added or removed, or content moves from one phase to another, only by the owner's decision. The roadmap then changes with it.
- The plan is reviewed at the end of every phase, with the release.

## How this plan was reviewed

Three readers who had taken no part in the design read the drafts, one after the other. Each was given this page, the roadmap, the five records and the templates, with the pages of stages S2 and S3 to hold them against, and changed nothing. The first two read the plan, and reported 54 findings. The third read only the answers to the second, and reported 24 more. Every finding has an answer in the pages as they stand. The last paragraph says who has read which answers.

**The first reader** reported 28 findings: 4 blockers, 16 major and 8 minor. What they changed:

- **Where the formats live.** The draft put the formats of a job into `gefe-job`, on which the review and the check on receipt may not depend. `gefe-artifact` now owns every format and its verification, and [ADR-0002](../adr/0002-workspace-layout.md) says so.
- **Limits and stress.** The draft set ceilings in M1 and began stress tests in M2, and had an RFC fix the value of a limit before any code could measure it. Stress runs start in M1, each ceiling by itself. An RFC names what sets the value, and a provisional one.
- **What the first phase proves.** "A thin line through every layer" claimed more than the first phase did. It built the whole path of an experiment, which is phases 1 and 2 today. Governed execution and review are tried last, and the plan now names that as a risk with its reason.
- **Two things that were not designed or not decided.** Reports have no design yet: question Q-42, with an ADR before M12. Who reviews the governed path from outside, and before which release, is the owner's: decision D-14.
- **The start of work.** The draft named three different moments. It is one: the owner's word on the handoff of a milestone.
- **Targets.** The draft had allowances and no target that could be missed.
- **Criteria.** Many were narrowed to what a test can show, and nine were added.

One of the four blockers was already answered by stage S3 when it was reported: a fit always sets a test set aside.

**The second reader** read the corrected drafts, and reported 26 findings: 1 blocker, 13 major and 12 minor, with 5 open questions. What they changed:

- **Ceilings.** One rule gave every ceiling by a stress run. That fits a size, and not a number of generations, which nobody runs to its largest value. A ceiling is now of one of two kinds, and [ADR-0032](../adr/0032-measurement-and-allowances.md) says what a stress run is.
- **Who decides the numbers.** The record with the allowances and the targets was the architect's, though its numbers are the owner's. It was then proposed, and the owner has since decided it with the plan.
- **Jobs and their review in one release.** The draft released jobs one phase before review. Review computes again, and computing again stays within a version line: no job of that release could ever have been reviewed. There were then five phases, and governed jobs were released with their review, as they still are.
- **Two more gaps in the records.** How a job names a bundled problem (Q-43), and what a validation record names when no job made it (Q-44). Each has the RFC before which it is answered.
- **GP beyond regression.** Every GP form was shown only by fitting formulas. Each now also solves a problem that is not a regression, with a fitness function of the test's own.
- **Targets and allowances.** The targets were in no criterion. There are four now, each in the criteria of the milestone that measures it. A check of an allowance is a measurement and not a gate, and the sentence that an allowance bounds nothing a user runs is gone: the allowances decide the largest settings that gefe accepts.
- **The check that starts a milestone** has a form: it is the first unit of the handoff, with a stated return, and nothing else starts before it is approved.
- **What a gate keeps out.** A gate after a push finds a fault and does not keep it out. Only the end of a milestone and a release claim that the gates have passed and that the work in them was reviewed.
- **Records stay readable.** The plan promised that an earlier line's files can be read, and no rule kept it. [ADR-0034](../adr/0034-releases-and-distribution.md) now has that rule.
- **The command line.** The options of the experiment command carry its caps. What CLI-09 and CLI-12 lose in the first sets is said, and put to the owner.
- **A home for joint tests.** Tests that need two crates which may not depend on each other had no place. They have a package of their own.

**The third reader** was given the report of the second and the pages before and after its answers, and was asked whether each finding was answered, and what the answers had broken. Of the 26 findings, 19 were answered and 7 in part, and the 5 open questions were answered. The reader reported 24 points: 4 major and 20 minor, among them what was left of the 7. No fault of design was found. What they changed:

- **What stays readable.** The new rule let every later release read whatever an earlier one wrote. That holds for a result and a job directory. A review and a bundle have no command that reads without computing, so only a release of their own line reads them. The rule, the decision request and the risk now say so.
- **What a stress run is.** The definition did not fit every limit that the plan runs: the history fills only with as many generations, and a program or a grammar is built and not searched. The rule has a form for each.
- **Reports and the version line.** Reports come one release after governed execution, and three of their views evaluate a candidate. Whether such a view is computing again, which stays within a line, was decided nowhere. It is part of question Q-42 now, and the decision request names it.
- **The estimate of memory.** One milestone would have been accepted with a ceiling that nothing had set. The ceiling is now set where admission is built, by a run through the library, and run again as a job.
- **Targets.** A target that is missed at a release review had lost its rule. It has one again, and a ratio has a rule for how it is measured.
- **The two records that are accepted here.** [ADR-0033](../adr/0033-ci-and-gates.md) and [ADR-0035](../adr/0035-rfcs-handoffs-and-reviews.md) leaned on rules of records that the owner has yet to decide, and gave two accounts of what a commit claims. Both now follow the owner's decision where they refer to it, and give one account.
- **What is proposed is called proposed.** Notes on requirements gave the proposed numbers as defined, and six places said that every number is measured. Each now names the proposal and the one exception.

One point was left as it is. [ADR-0035](../adr/0035-rfcs-handoffs-and-reviews.md) still speaks of "the first RFC": that is an order of writing, and names no milestone.

**The answers to the third reading were read by nobody but the architect who made them**, as were the last answers of stage S3. The answers to the second reading were read once, by the third reader, who did not read every page: the report names what was read in full, in part and not at all. The cut into five phases was read by the third reader. The owner's review has since replaced it by eight, as the next section says, and a later decision of the owner's by seven. The first check of each milestone, and the review of the plan at the end of each phase, are where a fault in these answers is met.

### After the owner's review

The owner read the plan on 2026-12-15 and authorized it. The owner added that it might be a good idea to break it down into phases a little more and to define the phases more specifically; asked, of the guards for a user's own code, whether they are safe enough; asked for the residual risks to be reviewed again, and for the architect to consider a schedule or a ledger for those that are accepted; and decided the platforms in the owner's own terms. What this changed:

- **Phases.** Five became eight: the first phase is two, visualization is two, and isolated evaluation is new. A phase has rules that cut it and seven points that define it. The milestones kept their content. Two of them changed their number: the reports are M12 and the viewer is M13, and the paragraphs above use these numbers.
- **A user's own code.** The guards were not enough. Two checks inside the process were added to M2, with their count in every result, and evaluation in a worker process became milestone M11 ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)).
- **Platforms.** macOS and Windows get the same gates as Linux, from M1 on, and the minimum Rust version is looked at again at every release ([ADR-0036](../adr/0036-platforms-and-rust-version.md)).
- **Residual risks.** They are in a ledger, each with a point at which it comes back to the owner ([Residual Risks](residual-risks.md), [ADR-0038](../adr/0038-residual-risk-ledger.md)).

All four were proposals when the reading below was made. **The owner accepted them on 2026-12-15:** the cut into eight phases, the rules for the platforms, decision D-08 and decision D-12, each as it was put after that reading. The records were marked as accepted without a change to their text. The change that recorded the acceptance, and that completed the design pages for the checks, was read by an independent reader as well. That reading found four major points and about twenty small ones, and all were taken: a count that was defined otherwise than the record defines it, a bound on memory that the record does not promise, two rows that still waited for a decision that was taken, and what is now question Q-47. The corrections after it were read by the architect alone.

**The reading of this revision.** One reader who took no part in it read the revision on a frozen copy, and found no fault in its direction and eleven points, four of them major. All were accepted, in whole or in part:

- **Two records were changed in the step that marked them accepted.** The allowances and the release rules now stand as the owner accepted them. What decision D-09 and the ledger change in them is carried by records of their own, which are proposed ([ADR-0036](../adr/0036-platforms-and-rust-version.md), [ADR-0038](../adr/0038-residual-risk-ledger.md)).
- **The second evaluations were hidden.** The first draft counted them nowhere, against the rule that the evaluation limit is never exceeded. They are check evaluations now, with a count of their own in every outcome and result, and the record says that it changes that rule.
- **What a summary says had no milestone.** M2 and M3 each have a criterion for it.
- **Isolated evaluation came after the formats that it touches, and half of it may collide with gefe's own rules.** Question Q-46 is answered before the first format is built. The limit on memory is stated as uncertain.
- **The owner's "a little more" had been dropped, and no option stood between five phases and nine.** The reader also found the phase with the policy alone weak. The architect then chose eight: the policy, jobs and review are one phase again, because a release with a policy and no job would have shipped a command for jobs that runs none.
- **The ledger overstated what isolation ends, missed one risk, and had no place for the date of an acceptance.** Entry 1 changes with isolation and does not end. Entry 12 is the risk of governed jobs before the review from outside. Each entry says when it was accepted, or that it is not.
- **Proposals read as settled in several places,** and the owner's words were given as stronger than they were. The pages now quote them.
- **The cases that the second check did not define** are defined, and a list of what the checks do not find is part of the record.
- **"Known answer" had two meanings.** The answers that a caller states are "stated answers".
- **Platforms.** Times are now also measured on macOS and Windows, a stress run has to end within its allowance on each platform, and code for one platform is fuzzed and mutated there.
- **Leftovers of the old numbering and of the first cut** were corrected in ten places.

The same reader then read the answers on a second frozen copy, and found all eleven points answered, two of them in part, with no new fault of design. That reading added seven small points: two leftovers of the nine phases, a rule on admission that named no comparison, a criterion that summed the wrong counts, three gaps in the ledger, and four places that promised governed jobs with a user's own code without the condition that the design allows them. All were taken. **Those last corrections were read by nobody but the architect who made them.**

### After the owner's decision on the reports

On 2026-12-15 the architect read the plan and the roadmap against the four later stages of the owner's staged tasks (TASKS). They agree, with one difference: the tasks name visualization and human review together, and the plan released review two releases before the views. The architect put that to the owner and recommended to release them together. The owner decided so ([ADR-0039](../adr/0039-reports-with-review.md)). What this changed:

- **Phases.** Eight became seven. The reports are part of phase 5 and are built before review, and the viewer is the last phase. Phase 5 holds four milestones, as the one exception to the rule of three.
- **Numbers.** The milestones are numbered in the order of work, so three changed their number: the reports are M10, review and handoff is M11, and isolated evaluation is M12. The sections of "How this plan was reviewed" above this one name the milestones as they were numbered when each was written: there the reports are M12, review and handoff is M10, and isolated evaluation is M11.
- **Releases.** Release 0.5.0 brings the reports with governed execution and review. There is no release for the reports alone, and so one release and one version line fewer.
- **Open questions.** The answer to question Q-42 is needed earlier, before the RFC of M10. The question has one more point: what a report shows of a candidate that a review added by an edit.
- **The matrix.** The rows on visualization are first met by M10. Four of them were first met by review before, and are now first met by the reports: VIS-02, VIS-04, VIS-08 and VIS-15. The rows on review are first met by M11, and the two rows on isolation by M12.
- **Content.** No milestone lost or gained a criterion. The guide for the reviewer now leads through the report beside the review sheet.

**This change was made and read by the architect alone.** The checks of the pages passed on it: the plan, the roadmap and the matrix name the same milestones and releases.

### After the owner's decision on a NaN result

When the handoff of M1 was written, the architect found that criterion 1 of M1 could not be held for one kind of result. Neither Rust nor the processors fix the bits of a NaN that an operation makes, so a test that compares them can fail where the function is right. A criterion is narrowed only by the owner's decision, so the architect put the question, with a recommendation. On 2026-12-15 the owner decided as recommended ([ADR-0040](../adr/0040-nan-results.md)).

- **Criterion 1 of M1** carries the exception in its text: a result that is a NaN is compared as a NaN, and every other result bit for bit.
- **Nothing else changed.** No tolerance enters any test. Criterion 1 of M5, on the functions that are added there, stands as it is written: the same facts hold for those functions, and the question comes back to the owner with the RFC of that milestone, with the same recommendation.

**This change was made and read by the architect alone.** The checks of the pages passed on it.
