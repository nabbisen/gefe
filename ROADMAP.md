# Roadmap

This is gefe's development plan: where the project stands, what comes next, and in what order. The architect maintains it and the owner authorizes it. An item marked **Proposed** does not yet have the owner's authorization.

Last updated: 2027-01-02.

## Current position

gefe has left its startup phase, and its first milestone is built. No release exists. The four stages of design and planning are documented: the requirements, the architecture, the security and quality foundations, and the implementation plan. On 2026-12-14 the owner approved the requirements baseline and took the six decisions that the architecture needed. On 2026-12-15 the owner reviewed the design and the plan, authorized the plan, and took the remaining eight decisions, two of them on a revised request: how gefe guards a user's own code, and how accepted risks are kept. The owner also confirmed the cut into eight phases and the rules for the three platforms, and then decided that the reports come in the release that brings review, which makes the phases seven ([ADR-0039](docs/src/adr/0039-reports-with-review.md)). No decision of the startup stages is open.

**Now:** M2, Library, is in work since 2026-12-31, on the owner's word. **M1, Kernel, ended on 2026-12-29.** [RFC 001](rfcs/done/001-kernel.md), its program design, is implemented and has the outcome of the milestone: what was delivered, the deviations, the debt, the limits, the evidence and the reviews. Every criterion is met, the outcome names the commits that show it, and nothing is released by it. Its [handoff](rfcs/handoffs/001-kernel/README.md) holds the outcome of each review. On 2026-12-15 the owner gave the word to start, and decided that the architect builds this first foundation in the place of the development team. Units 01 to 07 were built so, each read by a second reviewer who did not build it ([ADR-0041](docs/src/adr/0041-architect-builds-the-foundation.md)), and are on the main branch: the workspace with its gates, hosted CI, and the crates `gefe-math`, `gefe-core` and `gefe-engine`. On 2026-12-22 the owner handed the remaining units, 08 to 11, to the development team, and the architect reviews each. Unit 08, the crate `gefe-ga`, is on the main branch since 2026-12-24, unit 09, the joint tests with the pinned runs and the example, since 2026-12-26, and unit 10, the first measurements and the stress runs of the five ceilings, since 2026-12-27: no ceiling was lowered. Unit 11, mutation testing of the four crates, is on the main branch since 2026-12-29: no mutant is left that a test misses, 69 are named with the reason why no test is asked for them, and no code of the crates changed. So every unit is on the main branch. The five changes that the architect owed before the outcome, to three gates and to one page, are on the main branch since 2026-12-29, and the handoff lists them. The owner authorized the use of hosted CI on 2026-12-15; it runs on Linux, macOS and Windows, and since the owner's decision of 2026-12-20 no gate starts by the calendar ([ADR-0046](docs/src/adr/0046-what-starts-a-gate.md)).

Question Q-47, on what the second check of an evaluator needs, is answered since 2026-12-30 ([ADR-0047](docs/src/adr/0047-the-check-sample.md)); four points of that record touched what the owner decided. [RFC 002](rfcs/accepted/002-library.md), the program design of M2, Library, was proposed on 2026-12-30, with its [handoff](rfcs/handoffs/002-library/README.md) in twelve units. The owner decided those four points and a fifth of the RFC on 2026-12-30, each as it was proposed ([ADR-0048](docs/src/adr/0048-what-the-checks-do-not-find.md)), and asked that each be held once more against what a user can misread; the RFC says what that reading changed in it. The development team read the RFC and its handoff before acceptance and named nine points, three of which would have stopped a unit; the RFC decides each since 2026-12-30. The team read the changed RFC a second time and confirmed that nothing stops a unit, and **the RFC is accepted since 2026-12-30**; the design pages say what it added to them. The team read what a second read at the acceptance had changed, and found nothing that stops a unit. **On 2026-12-31 the owner gave the word to start M2.** Units 01 to 03 of its twelve are approved, the third, the kernel, since 2027-01-02. **Next:** unit 04, the two new genotypes of `gefe-ga`. The review at the end of M1 is under "Development plan" below, and the steps of phase 1 with their state under "Schedule".

**On 2027-01-02 the owner asked for a more detailed schedule,** which also looks at release 0.10.0 and later, and said that the step from version 0 to version 1 is not determined mechanically, and requires the owner's clear confirmation and decision. The section "Schedule" below is the answer. What it adds to the authorized plan is **Proposed** ([ADR-0052](docs/src/adr/0052-the-schedule-past-the-viewer.md)).

## Startup phase

Implementation does not begin until stages S1 to S4 are documented and the owner has authorized the result.

| Stage | Purpose | Main outputs | Status |
|---|---|---|---|
| S0 Project initialization | Establish mission, governance and working structure. Review all starting material | [Charter](docs/src/project/charter.md), [source materials review](docs/src/project/source-materials.md), [ADR log](docs/src/adr/README.md), [RFC lifecycle](rfcs/README.md), this roadmap | Done |
| S1 Initial investigation | Extract and organize the requirements. Keep source-derived requirements apart from recommendations | [Investigation report](docs/src/project/investigation.md), [requirements](docs/src/project/requirements.md) with their [traceability matrix](docs/src/project/traceability.md), [risk register](docs/src/project/risk-register.md), [open decisions](docs/src/project/open-decisions.md), [project inventory](docs/src/project/inventory.md) | Done; baseline approved 2026-12-14 |
| S2 Architecture and technical design | Define the architecture: crate responsibilities, dependency direction, core traits, data structures, Cargo features | [Architecture](docs/src/design/architecture.md) with its detail pages, ADR-0002 to ADR-0020 in the [ADR log](docs/src/adr/README.md), [deferred functionality](docs/src/design/deferred.md), [glossary](docs/src/reference/glossary.md) | Documented 2026-12-14. Reviewed by the owner on 2026-12-15; ADR-0002 is accepted with the names (D-07) |
| S3 Security and quality foundations | Review security and reliability. Define fail-closed behavior, validation gates, audit trails and the testing strategy | [Safety design](docs/src/design/safety.md), [threat model](docs/src/design/threat-model.md), [testing strategy](docs/src/design/testing.md) with its stated limits, [security and reliability review](docs/src/design/security-review.md), ADR-0021 to ADR-0030 | Documented 2026-12-14. Reviewed by the owner on 2026-12-15, who asked for more on two points and decided both on revised requests: ADR-0021 and ADR-0037 with decision D-08, and the ledger of residual risks with decision D-12 |
| S4 Implementation planning | Turn the architecture into milestones | [Implementation plan](docs/src/project/implementation-plan.md), ADR-0031 to ADR-0035, the templates for RFCs and handoffs in the [RFC directory](rfcs/README.md) | Documented 2026-12-15, and authorized by the owner on the same day (D-13), with ADR-0032 and ADR-0034. The owner suggested a somewhat finer cut into phases, and confirmed the cut into eight, ADR-0031, on the same day. With ADR-0039 the owner moved the reports into the phase of review, and the phases are seven |

## After the startup phase

The owner's staged tasks (TASKS) go on after the startup stages with four more. They are no further phases of the plan: each of them recurs, and this is where each one is found.

| Stage | When | Where it is in the plan | What the owner gets |
|---|---|---|---|
| Implementation | For every milestone | The RFC of the milestone, its handoff, the units of work, and the architect's review of each unit. What the stage asks of every milestone is in the rules that hold for every milestone, and in the form of a review: the functionality; unit, property-based and regression tests; a review of safety, determinism and error handling; formatting, lints, tests and the checks of the documentation; the documentation brought up to date; deviations and debt on record. The first milestone is large, and its first units are the smallest foundation that can be tested by itself: the workspace with its gates, the math functions, the random streams | At the end of each milestone, a whole state of the main branch at a named commit, and the outcome in the RFC: what changed, what was verified and how, the risks that remain, and the next steps |
| Quality assurance and release review | At the end of every phase | The release review of the nine areas, with the gates run again on a machine of the project. A defect that it finds is resolved before the candidate is put to the owner ([ADR-0034](docs/src/adr/0034-releases-and-distribution.md)) | A release candidate with its release report: the documentation, the evidence of the tests, the known limitations, and the instructions by which anyone repeats the verification. The owner approves it or does not |
| Visualization and governance | Phases 5 and 7 | The seven views, the comparison of candidates and the summaries of validation are milestone M10. Review, adoption and handoff are milestone M11: notes and verdicts on record, a new identity and a fresh validation for a candidate that a person changed, conditional adoption with where it applies, what holds elsewhere and a date to review by, records that are only added to, and a bundle that the receiving side checks. The viewer is milestone M13: it reads artifacts only, and changes nothing outside a review | The release 0.5.0, which brings the views together with review, and the viewer after it |
| Ongoing development | At the end of every milestone, and when the plan is done | The architect looks at the roadmap, the requirements that are not yet met, the open debt, the results of the tests, the security risks and the decisions on record, and names the next step. Inside the plan the next milestone is the one that follows. Where the review speaks for another order, that is put to the owner, who alone changes it | A short report with the outcome, and a recommendation for the next step |

One point of this staging was cut differently in the plan. The staged tasks name visualization and human review together, and the plan released review two releases before the views. On 2026-12-15 the owner decided that the views come in the release that brings review: the reports are built in phase 5, before review ([ADR-0039](docs/src/adr/0039-reports-with-review.md)). From the first release with governed jobs on, a reviewer has the views of a candidate at hand, and does not adopt a rule from numbers and text alone.

## Development plan

**Authorized by the owner on 2026-12-15** (decision D-13). The cut is seven phases: the owner confirmed eight on the same day, and then moved the reports into the phase of review ([ADR-0039](docs/src/adr/0039-reports-with-review.md)). Thirteen milestones, in the owner's order. What each milestone delivers, and the criteria by which it is accepted, are in the [Implementation Plan](docs/src/project/implementation-plan.md). The plan has an order and relative sizes. It has no dates. The first milestone gave the first measure of pace, and the review at its end, below, says what follows from one point.

### The phases

A phase is the work up to one release. It is cut so that what is costly to change afterwards gets its first users early: an API, a file format, a command, a boundary between processes. What a phase releases is whole, and things that are of no use without each other are one phase. Each phase is defined by the same seven points in the plan: its purpose, what it first shows, what it needs before it starts, its milestones, what one can do at its end, its release, and what it leaves out ([ADR-0031](docs/src/adr/0031-milestones.md)). A phase holds at most three milestones, and phase 5 is the one exception ([ADR-0039](docs/src/adr/0039-reports-with-review.md)).

| Phase | First shows | At its end, one can | Needs before it starts | Release |
|---|---|---|---|---|
| 1. GA from Rust | The Rust API | Run a seeded, bounded genetic algorithm from Rust, alike on Linux, macOS and Windows, with gefe's checks on one's own fitness function | The owner's word that work may start. The answer to Q-47, before its second milestone: given on 2026-12-30 | 0.1.0 |
| 2. Experiments from the command line | The result format, and a command | Run a bundled sample with one command, read its summary, keep its result, and repeat it | The answers to Q-44 and Q-46: given on 2026-12-31 | 0.2.0 |
| 3. Tree GP and symbolic regression | The text form of an expression, and the reading of a data file | Fit a formula to data, from Rust and from the command line, and see which checks each candidate passed | — | 0.3.0 |
| 4. More GP representations | The format of a grammar | Search with each of the four GP forms | — | 0.4.0 |
| 5. Governed execution and review | The policy file and the job file; the job directory and its records; the report; the bundle | Write a policy, run a governed job under it, produce the seven views of its result as a file, review it, and hand its result over with a bundle that the receiving side checks | The answer to Q-43. The answer to Q-42, before its third milestone | 0.5.0 |
| 6. Isolated evaluation | The boundary between two processes | Run a search in worker processes, where an evaluator that does not return is ended | The answers to Q-45 and Q-46. The owner decides the record that answers Q-45 | 0.6.0 |
| 7. Viewer | The interface | Explore and review a result in a graphical interface | A trial of toolkits (D-10), and the answer to Q-40 | Later |

The first cut had five phases. Its first phase is now two, so that the first release comes after the second milestone. Isolated evaluation is new. The reports moved into phase 5, so that the views come with review, and the viewer is a phase of its own. A phase ends with a review of the plan: the owner approves the release or does not, and decides what the next phase needs.

### The milestones

| Phase | Milestone | Afterwards, one can | Size | State |
|---|---|---|---|---|
| 1. GA from Rust | M1 Kernel | Run a genetic algorithm from Rust, one generation at a time, and get the same run from the same seed on every platform | Large | Done on 2026-12-29, and unreleased. [RFC 001](rfcs/done/001-kernel.md) has the outcome |
| | M2 Library | Start a search in a few lines, run it to a stop on one thread or several, limit its time and stop it from outside | Medium | In work since 2026-12-31. [RFC 002](rfcs/accepted/002-library.md) is its program design. Unit 01 of twelve, the check of the design against working code, is approved since 2026-12-31, and unit 02, the gates, since 2027-01-01: the crate `gefe` exists as an empty library and is in the checks, and a job or a test of the interpreter that passes its mark fails. Unit 03, the kernel, is approved since 2027-01-02: a search names its seed, an evaluator in front of another names the fault that it gives by itself, the sample has a purpose of its own, fault counts can be added, and `Debug` of an error shows its message |
| 2. Experiments from the command line | M3 Results and the experiment command | Run a bundled GA sample with one command, read its summary, keep its result file, and repeat it | Large | Planned |
| 3. Tree GP and symbolic regression | M4 Expression language | Build, evaluate, print, read and normalize expressions, with a cost that is known beforehand | Large | Planned |
| | M5 Tree GP and symbolic regression | Fit a formula to data in memory from Rust, and get a front of candidates | Large | Planned |
| | M6 Fitting from the command line | Fit a formula to a data file with one command, and see which checks each candidate passed | Medium | Planned |
| 4. More GP representations | M7 Linear, grammar and graph GP | Search with each of the four GP forms, from Rust and from the command line | Large | Planned |
| 5. Governed execution and review | M8 Policy, gates and admission | Write a policy, and learn whether a request would be admitted under it, and why not | Large | Planned |
| | M9 Jobs and records | Run a governed job, stop it, read its state, and verify its directory | Large | Planned |
| | M10 Reports without a display | Produce the seven views of a result as a file, in a batch | Medium | Planned |
| | M11 Review and handoff | Review a job, record a verdict, export a bundle, and check the bundle where it is received | Large | Planned |
| 6. Isolated evaluation | M12 Isolated evaluation | Run a search in worker processes, where an evaluator that does not return is ended | Large | Planned |
| 7. Viewer | M13 Interactive viewer | Explore and review a result in a graphical interface | Not estimated | Planned in detail after the trial of toolkits (D-10) |

Sizes compare the milestones with each other. They are not durations. "Planned" means authorized with the plan, and not started.

Five things hold from the first milestone on, and are not added later: seeded reproducibility, limits that are checked, fail-closed errors, property-based tests of the invariants, and the same support for Linux, macOS and Windows (decision D-09, [ADR-0036](docs/src/adr/0036-platforms-and-rust-version.md)).

The review of stage S3 attached three conditions to the plan, and the plan carries them ([Security and Reliability Review](docs/src/design/security-review.md#recommendation)):

1. Each milestone that builds a format, or the first code of a crate of the run or review layer, begins by reading its design records against working code: M2, M3, M6, M7, M8, M9, M10, M11 and M12, and M13 when it is planned.
2. Every limit gets its number by measurement, in the milestone that introduces it. One class is an exception, which the owner accepted with the plan: the ceiling of a limit on an amount of work, such as a number of generations, follows from the arithmetic, because nobody runs that many ([ADR-0032](docs/src/adr/0032-measurement-and-allowances.md)).
3. Before a release on which other people rely for governed results, someone outside the project reviews the governed path. The owner names that release later, and it is version 1.0 at the latest (decision D-14). Until that review, every release that brings governed jobs says that it has not taken place.

### The review at the end of M1

Made by the architect on 2026-12-29, of the six things that the review at the end of a milestone looks at. The outcome of [RFC 001](rfcs/done/001-kernel.md) has the facts, and this is what they mean for the plan. What is marked **Proposed** waits for the owner.

- **Pace.** The work of M1, of the size Large, took fifteen days, from the owner's word on 2026-12-15 to its last change on the main branch on 2026-12-29. The reviews set the pace, and not the building: a unit went through one to eight rounds, and the gates took more of them than any crate. One milestone is one point, and a date that is derived from it has little basis. **Proposed:** the roadmap stays without dates until M2 has ended, and gets a first range for release 0.1.0 then, if the owner wants dates.
- **Requirements that are not yet met.** Each of the 72 requirement rows that RFC 001 names has its tests or its other verification in the matrix, as far as M1 builds the row. What a row leaves to a later milestone, and the rows of the later milestones, are open as planned.
- **Open debt.** Nine items, listed under "RFCs" below. Four are resolved with M2, one of them before its first unit adds tests under the interpreter: on the slowest machine that was seen a job of the interpreter takes about an hour, and its mark is 90 minutes. **Proposed:** the RFC of M2 takes these four into its units. RFC 002 does, in its units 02, 06, 09 and 10.
- **Results of the tests.** The gates of a push and the long gates pass on the commit `f6e7b75`, on each of the three platforms. Mutation testing misses none of the 852 mutants that it tests there, and 69 are left out, each with its reason. The measurements are those of the commit `f88c399`. No defect is known in the four crates.
- **Security risks.** M1 builds no reader, no file and no command. The twelve entries of the ledger stand as the owner accepted them, and none changed its state. The policy for reporting vulnerabilities is not in the repository yet, and is due before release 0.1.0 (D-11).
- **Decisions on record.** M1 added six records, ADR-0041 to ADR-0046, and no accepted record was rewritten after it had reached the main branch. Question Q-47 was the next to be answered, before the RFC of M2, and [ADR-0047](docs/src/adr/0047-the-check-sample.md) answers it since 2026-12-30.
- **The milestones ahead.** Nothing that M1 showed speaks for another order: M2 follows. Three things are carried into it. M2 brings threads and time limits, which meet the interpreter and the guard for heavy runs, so the gates are expected to change again, each change read by a second reviewer before the main branch. The service has few machines for macOS, and a push to the main branch asks for 25 jobs: few pushes, and none in a burst. One machine does the heavy runs beside other work, and a whole run of mutation testing took eight hours there and then three, half of that time or more paused: the release review of phase 1, which runs it on the whole code again, is planned with that time.

What the plan leaves out, and where each part would go, is in [Deferred Functionality](docs/src/design/deferred.md) and in the backlog rows of the [Requirements](docs/src/project/requirements.md).

## Schedule

On 2027-01-02 the owner asked for a more detailed schedule, which also considers release 0.10.0 and later, and said that the step from version 0 to version 1 is not determined mechanically: it requires the owner's clear confirmation and decision. This section is that schedule. What it adds to the authorized plan is **Proposed**, in [ADR-0052](docs/src/adr/0052-the-schedule-past-the-viewer.md), and waits for the owner.

How to read it:

- **Authorized** is what the plan holds: the seven phases and their thirteen milestones. Nothing of it changes here.
- **Proposed** is the stretch after the viewer: seven more phases, each with a theme and with what it needs. It has no milestones, no criteria and no sizes, and nothing is built for it. A phase of it enters the plan by the owner's decision. A row of it schedules nothing.
- **A release is named by its phase first.** A number beside it is the lowest that can come: a release that has to change a result between two phases takes the next number, and the later ones move up.
- **After 0.9.0 comes 0.10.0.** The second number has no ceiling, and no row of this schedule is version 1, or the release before it: see "Version 1" below.
- **No dates, and no durations.** "What is measured" below says why.

### The releases, one by one

Authorized. The plan calls the release of the viewer "later"; 0.7.0 is the lowest number that it can have.

| Phase | Lowest number | Milestones, with their size | At its end, one can | Waits for |
|---|---|---|---|---|
| 1. GA from Rust | 0.1.0 | M1 Kernel (Large, done), M2 Library (Medium, in work) | Run a seeded, bounded genetic algorithm from Rust, alike on the three platforms, with gefe's checks on one's own fitness function | The policy for reporting vulnerabilities, in the repository before the release (D-11) |
| 2. Experiments from the command line | 0.2.0 | M3 Results and the experiment command (Large) | Run a bundled sample with one command, read its summary, keep its result, and repeat it | Nothing open: Q-44 and Q-46 are answered |
| 3. Tree GP and symbolic regression | 0.3.0 | M4 Expression language (Large), M5 Tree GP and symbolic regression (Large), M6 Fitting from the command line (Medium) | Fit a formula to data, from Rust and from the command line, and see which checks each candidate passed | — |
| 4. More GP representations | 0.4.0 | M7 Linear, grammar and graph GP (Large) | Search with each of the four GP forms | — |
| 5. Governed execution and review | 0.5.0 | M8 Policy, gates and admission (Large), M9 Jobs and records (Large), M10 Reports without a display (Medium), M11 Review and handoff (Large) | Write a policy, run a governed job under it, produce the seven views of its result, review it, and hand it over with a bundle that the receiving side checks | The answer to Q-43 before M8, and to Q-42 before M10 |
| 6. Isolated evaluation | 0.6.0 | M12 Isolated evaluation (Large) | Run a search in worker processes, where an evaluator that does not return is ended | The record that answers Q-45, which the owner decides before the RFC of M12. Entry 2 of the ledger comes back with it |
| 7. Viewer | 0.7.0 | M13 Interactive viewer (not estimated) | Explore and review a result in a graphical interface | A trial of toolkits (D-10), and the answer to Q-40 |

What comes to the owner at the review of each release, beside its approval and the state of every residual risk:

| Release of phase | What the owner is asked, or sees for the first time |
|---|---|
| 1 | The release procedure, run for the first time. Whether gefe is published on a package registry, asked by itself. The measurements taken again, and compared with those of M1. Whether the roadmap gets dates |
| 2 | The first file format that a user keeps. From here on, the notes of each release say which numbers of each format it writes and reads |
| 3 | The rates at which the first searches find a known formula, as they are measured |
| 4 | The same rates for the other three GP forms |
| 5 | The release before which a review from outside is needed (D-14), asked here for the first time and at every release after it. Entry 12 of the ledger. Proposed: whether phase 8 of the stretch, version lines in use, comes before the phases that are still ahead |
| 6 | Entry 8 of the ledger: this is the release review that follows the first release with governed jobs, and the owner decides again on a job that is lost when it is interrupted. Entry 1 of the ledger, which changes with this phase |
| 7 | The first review of the plan after its last milestone. Proposed: which phase of the stretch comes next |

### The steps of a phase

Every phase goes through the same steps, in this order. The plan and the records decide each of them; this is where they stand in sequence.

| # | Step | Who |
|---|---|---|
| 1 | The RFC of the milestone and its handoff are ready, and the owner gives the word to start | Architect, then owner |
| 2 | The first unit reads the design against working code, where the milestone builds a format or the first code of a crate. No other unit starts before it is approved | Development team, reviewed by the architect |
| 3 | The units, one at a time. Each is reviewed on evidence. A change of the gates, or of how keys are derived, is reviewed before it reaches the main branch | Development team, reviewed by the architect |
| 4 | The RFC of the next milestone is written while this one is under review | Architect |
| 5 | The outcome of the milestone is written into its RFC, and the review at its end looks at six things: this roadmap, the requirements not yet met, the open debt, the results of the tests, the security risks, and the decisions on record | Architect, reported to the owner |
| 6 | Steps 1 to 5 again for each further milestone of the phase | |
| 7 | The release review of the nine areas: the gates run again on a machine of the project, mutation testing on the whole of the code that enforces, the benchmarks compared with the release before, a security audit of what changed, the threat model brought up to date, the documents verified | Architect |
| 8 | The release report, with the state of every residual risk, the known limitations, and the instructions by which anyone repeats the verification | Architect |
| 9 | The owner approves the release, or does not. Only then is anything tagged | Owner |
| 10 | The review of the plan: what the next phase needs. Proposed: and whether a phase of the stretch enters the plan | Owner, with the architect |

### Phase 1, step by step

Where the work stands, on 2027-01-02:

| Step | State |
|---|---|
| M1 Kernel, eleven units | Done on 2026-12-29 |
| M2, unit 01: the check of the design of the drivers against working code | Approved on 2026-12-31 |
| M2, unit 02: the gates | Approved on 2027-01-01 |
| M2, unit 03: the kernel | Approved on 2027-01-02 |
| M2, units 04 to 08: the two new genotypes; the types of the library; the driver on one thread; the driver on several threads; the builder and the presets | To come, in this order |
| M2, units 09 to 12: the joint tests with their pinned runs; the measurements; the guide; mutation testing | To come, in this order |
| The RFC of M3, written while M2 is under review | Not due yet |
| The outcome of M2, and the review at its end | After unit 12 |
| The policy for reporting vulnerabilities (D-11) | Due before the release |
| The release review of phase 1, and its report | After the outcome of M2 |
| The owner's approval, and the tag | After the report |

The [handoff of RFC 002](rfcs/handoffs/002-library/README.md) has each unit with its state.

### The stretch after the viewer

**Proposed.** Seven phases, in the order that the architect recommends, with the reasons in [ADR-0052](docs/src/adr/0052-the-schedule-past-the-viewer.md). They take up what the charter names and the plan does not build: further ways to search, and integrations with other systems; and what using gefe over a long row of releases needs. Each draws on rows of the [Requirements](docs/src/project/requirements.md), some in the backlog and some kept with a narrower first content, and on items of [Deferred Functionality](docs/src/design/deferred.md), where the design says what keeps each possible.

| Phase | Brings | First shows | Draws on | Needs before it starts |
|---|---|---|---|---|
| 8. Version lines in use | A line that keeps getting fixes. A way to take a review or a bundle from the line that made it to a newer one, or the stated reason why there is none. A comparison of results across lines. What is promised to stay from one line to the next while the first number is 0, for each format and for the API, and when a reader of an old format number is retired. A check of API compatibility between releases. A schema of each format | What gefe promises to someone who stays on an older line | ART-04, REP-09; the rules of a version line ([ADR-0034](docs/src/adr/0034-releases-and-distribution.md)) | The owner's decision on what a maintained line is, on what stays from line to line, and on which lines the policy for reporting vulnerabilities covers |
| 9. Runs that survive an interruption | A run and a job are saved at a generation and go on from there. A job that a signal ends is stopped in order where the platform allows it. Past runs are listed | The format of a saved state | ENG-18, CLI-14, GP-06; entry 8 of the ledger | A record on how a signal is handled within the code policies, or by a stated exception |
| 10. Search by dominance | A second engine, which selects by non-dominated sets, with problems of several objectives that have a known front | The search protocol with two engines of gefe, and how a definition and a result name an engine | GA-09 in its first part, VER-17 | A record on how a definition and a result name an engine |
| 11. Stronger formulas | Fitted coefficients, further measures of error, sorts of a user's own in trees, more of the graph form, a rewriting step that makes a derived candidate, more ways to read data, and data sets of third parties, each with its license | What a candidate is, where a part of it was fitted | GP-11, GP-18, GP-19, SR-02, SR-06, SR-09, EVL-08 | The rates measured with the releases of phases 3 and 4, and a record on what a fitted candidate is in a result and in a review |
| 12. Further search methods | Evolution strategies, differential evolution, hill climbing and exhaustive search, and a search of several islands. Further schemes of selection and survival. Adaptive rates and resets of a population, each only with a measurement that shows its gain | What a generation of the protocol is for a search that has no population of one size | GA-06, GA-07, GA-08, GA-09, GA-10 | A record on what a generation, a limit on work, the key of a stream and a saved state are for each such method |
| 13. Observation | Measured memory, diversity, a bounded lineage, a ledger across jobs, live progress in the viewer, and backends for telemetry that write a file or send, and do not listen | The ledger, and the fields of telemetry | TEL-01, TEL-02, TEL-06, TEL-07, REV-24, VIS-17 | A record on which backends, on their dependencies, and on a backend that sends: it would be the first connection that gefe opens to another system. The owner's decision on entry 4 of the ledger, which a ledger across jobs reopens |
| 14. Service interfaces | A daemon with a queue of jobs, and thin adapters over the job layer for HTTP and MCP. No client can relax a limit | A listener on a network | INT-01 to INT-08 | The owner's word that a daemon and a listener are built (D-04). The answer to Q-41, which has to say how access control stands beside the non-goal that gefe manages no identities. A threat model of the listener. The review from outside |

If every phase were taken, in this order, and no other release came between, the lowest numbers of their releases would be 0.8.0 to 0.14.0. None of these is an expected release.

What the record also proposes, each for the owner:

- **The place of phase 8 is the first thing to look at.** From the first release with governed jobs on, people hold reviews and bundles that only a release of their own line reads, and only the latest line gets fixes. The architect recommends that the owner decides at the review of that release whether phase 8 comes before the phases that are still ahead.
- **The review from outside keeps its bound, and gets a second one:** before a release that the owner names, before version 1.0 at the latest, and before the first release with a listener on a network, whichever comes first.
- **Entry 8 of the ledger keeps its bound, and gets no second one.** Phase 9 is named at its review as what would end it.
- **The order of phases 11 and 12 is a judgement,** and the weakest point of the order.
- **None of the phases 8 to 12 needs the viewer.** The owner can put one of them before phase 7, which waits for a trial of toolkits.

The stretch is not everything. Items of the backlog and of the page of deferred functionality that no phase names stay there, without an order: among them the review and handoff of a candidate that is not an expression, signatures, and further GA genotypes. Its end is no statement that gefe is complete. The three rows that the requirements decline and the twelve non-goals have no place in the schedule.

**Routes of distribution are no phase.** Programs that are built beforehand, container images and a hosted copy of the book each come by a record on how it is made and checked, and by an authorization of the owner's for that route, at whichever release the owner wants it ([ADR-0034](docs/src/adr/0034-releases-and-distribution.md)). A publication on a package registry is asked by itself, at the review of the first release.

### Version 1

**The owner's word of 2027-01-02:** the step from version 0 to version 1 is not determined mechanically. It requires the owner's clear confirmation and decision.

So no release becomes 1.0.0 because of its number, because a plan is done, or because a list is met. After 0.9.0 comes 0.10.0: the owner's request names that release, and by the rules of a version that stand, the second number has no ceiling.

**Proposed** with it, in [ADR-0052](docs/src/adr/0052-the-schedule-past-the-viewer.md): no page of the project names a release as version 1 or as the one before it; and what the records make due before a version 1, or with it, stays due. That list is kept here, so that it is at hand when the owner looks at the question. Each of the six is necessary by its record. That all are settled decides nothing, and the table keeps no state: where each stands is in the ledger and in the records.

| Due | When, by the record |
|---|---|
| The review from outside of the governed path has taken place, and its findings are answered (D-14; entry 12 of the ledger) | Before a release that the owner names, and before version 1.0 at the latest |
| The owner decides again on a job that is lost when it is interrupted (entry 8 of the ledger) | At the release review that follows the first release with governed jobs, and before version 1.0 at the latest |
| Records that can be rewritten consistently are looked at again, with the question of signed records (entry 5 of the ledger) | Before version 1.0 |
| A check of API compatibility between releases is decided ([ADR-0033](docs/src/adr/0033-ci-and-gates.md)) | Before version 1.0 |
| The owner decides which platforms and which version policy hold from version 1.0 on ([ADR-0036](docs/src/adr/0036-platforms-and-rust-version.md)) | Before that version |
| What a version line is from version 1.0 on ([ADR-0034](docs/src/adr/0034-releases-and-distribution.md)) | With that version |

Two sentences hold only for as long as the first number is 0: formats are unstable, and the three platforms are supported alike (D-09). Neither has an end that a schedule names. Phase 8 of the stretch is where a promise inside that time would be made.

### What is measured

- **M1 took fifteen days,** from the owner's word on 2026-12-15 to its last change on the main branch on 2026-12-29.
- **M2 is in work since 2026-12-31.** Two of its twelve units were approved in its first two days, and the third is under review.
- **No release review has been made.**

No duration is derived from this, for any milestone or release ahead. Sizes compare the milestones and are not durations: M2 is the smaller of the two, and has one unit more. The reviews set the pace of M1, and not the building. The architect built seven of its eleven units, and the development team builds the milestones ahead. The milestones ahead build formats and layers that no code has tried yet.

Whether the roadmap gets dates is the owner's question. A first range, for the release of phase 1, is put to the owner when M2 has ended, if the owner wants dates.

## Releases

A release closes each phase. Governed execution is released whole, so that a job can be shown in its views and reviewed with the release that ran it. The architect prepares a candidate with its release report, and the owner approves it or does not ([ADR-0034](docs/src/adr/0034-releases-and-distribution.md)).

| Release | After | Brings |
|---|---|---|
| 0.1.0 | M2 | GA from Rust: the kernel and the library |
| 0.2.0 | M3 | Results and the experiment command |
| 0.3.0 | M6 | Tree GP and symbolic regression, from Rust and from the command line |
| 0.4.0 | M7 | The four GP forms, from Rust and from the command line |
| 0.5.0 | M11 | Governed execution, whole: policy, jobs and their records, the reports, review and handoff |
| 0.6.0 | M12 | Isolated evaluation |
| Later | M13 | The interactive viewer |

- Versions follow Semantic Versioning. Tags are `X.Y.Z`, without a `v` prefix.
- Releases with the same first two numbers compute the same results. A release that changes a result changes the second number, and says what changed. Only the latest of these lines gets fixes.
- The owner approves every release, and alone decides the timing of a major version. The step from version 0 to version 1 is not determined mechanically, and requires the owner's clear confirmation and decision: the owner's word of 2027-01-02, under "Schedule" above. After 0.9.0 comes 0.10.0.
- A release is a tag in the repository. Nothing is published to a package registry, or anywhere else, without the owner's explicit authorization for that route.
- Every release needs its gates to pass on Linux, macOS and Windows. Its report states the minimum Rust version, which is looked at again at each release, and every difference between the platforms ([ADR-0036](docs/src/adr/0036-platforms-and-rust-version.md)).
- The reports come with the release that brings governed jobs and review ([ADR-0039](docs/src/adr/0039-reports-with-review.md)). What a report can show for a result file of an earlier release is part of question Q-42.

The numbers are those expected today. A release that has to change results between two phases takes the next number, and the later ones move up. "Schedule" above has each release in detail, and proposes the phases after the viewer.

## Residual risks

Some risks remain that no design removes. Accepting one is the owner's. The [Residual Risks](docs/src/project/residual-risks.md) ledger holds each of them with what keeps it small, where a user is told, when it is looked at again, and what would end or change it, and every release report gives its state ([ADR-0038](docs/src/adr/0038-residual-risk-ledger.md)). The owner accepted its twelve entries on 2026-12-15, eight of them as lasting.

Four entries are for a time, and each comes back to the owner at a stated point:

| Entry | Comes back |
|---|---|
| 1. Code that a user supplies can hang or use up memory | With phase 6, which adds a driver that ends such code in a worker process. A run inside the process stays as it is, so the entry changes there and does not end. From the first release, gefe checks what it can see of such code |
| 2. Memory is bounded by settings, and not capped | With the design of phase 6 (question Q-45), which says whether gefe can set a limit on memory, and on which platforms |
| 8. A job that is interrupted is lost, and is run again | At the release review that follows the first release with governed jobs. Version 1.0 at the latest |
| 12. Governed jobs are released before anyone outside the project has reviewed the governed path | At every release review of a release with governed jobs. Version 1.0 at the latest |

## RFCs

One RFC for each milestone, with the milestone's title, and one handoff for it with a file for each unit of work ([ADR-0035](docs/src/adr/0035-rfcs-handoffs-and-reviews.md)). An RFC is written one milestone ahead: the RFC of M1 when the plan is authorized, each later one while the milestone before it is under review. Work on a milestone starts on the owner's word, when its handoff is ready. Numbers are given when an RFC is written, so the planned RFCs are listed here by milestone, and in the [RFC index](rfcs/README.md) by number once they exist.

Five questions of the design are open. What a validation record names when no job made it (Q-44) and what isolated evaluation needs of the formats (Q-46) were needed before M3, and are answered since 2026-12-31 ([ADR-0049](docs/src/adr/0049-the-validation-record-outside-a-job.md), [ADR-0050](docs/src/adr/0050-room-for-isolated-evaluation.md)); three points of the second bind the design of isolated evaluation, and the owner decided them on 2026-12-31 ([ADR-0051](docs/src/adr/0051-an-evaluation-that-was-ended.md)). Three are answered by an ADR before the RFC that needs it is written: bundled problems in a job (Q-43), before M8; reports (Q-42), before M10; evaluation in a worker process (Q-45), before M12. Two belong to work that is not planned in detail: the design of the viewer (Q-40) and external listeners (Q-41).

| RFC | Milestone | State |
|---|---|---|
| [001 Kernel](rfcs/done/001-kernel.md) | M1 | Implemented, and unreleased. Accepted on 2026-12-15. Units 01 to 07 were built by the architect ([ADR-0041](docs/src/adr/0041-architect-builds-the-foundation.md)), and units 08 to 11 by the development team from 2026-12-22. The milestone ended on 2026-12-29, and the RFC has its outcome |
| [002 Library](rfcs/accepted/002-library.md) | M2 | Accepted on 2026-12-30, with its [handoff](rfcs/handoffs/002-library/README.md). The owner decided the five points that it listed for the owner. The development team read it twice: it named nine points and then three, which the RFC decides, and confirmed that nothing stops a unit. A second read at the acceptance changed it once more, and the team read that too, with the same result. The development team builds its twelve units, and the architect reviews each. In work since 2026-12-31, on the owner's word: unit 01 first |

**Open technical debt.** Nine items of M1. The outcome of [RFC 001](rfcs/done/001-kernel.md) has each in full, with its unit. None is a defect that is known in the four crates. The fifth, the marks of the interpreter's jobs, is resolved since 2027-01-01 by unit 02 of M2. One item of M2, found by the review of that unit: the reader of the trace lines counts a test twice where a method has a line of its own inside a class that has one. No test is counted twice today, and the [handoff of RFC 002](rfcs/handoffs/002-library/README.md) says how a unit avoids it.

| # | What is owed | Resolved with, or why it stays |
|---|---|---|
| 1 | Nothing makes it impossible to forget the check of the first batch against the limit on evaluations | M2: the drivers of the library hold the loop |
| 2 | No test of the text of a pinned file has a report that says that the champion improved; four pinned runs hold it | M2, with the unit that adds its pinned runs |
| 3 | The page of measurements rounds its percentages against gefe, and does not say so | M2, with its measurements |
| 4 | The measurements are from one machine that does other work beside them | It stays while the project has the one machine. The release review of phase 1 takes them again, and compares |
| 5 | Nothing fails when a job or a test of the interpreter passes its mark of time | M2, before its first unit adds tests under the interpreter |
| 6 | An example that must not compile cannot say why it does not | It stays: a review reads the one line in which it differs from its twin |
| 7 | Under 13 mutants of the generator no test fails by itself, and one guard of a real space has no test | It stays: such a generator hangs, and does not go on with wrong numbers |
| 8 | What the reviews derived a second way is not in the repository | It stays: a pinned file that is added or changed is derived again in its review |
| 9 | Gaps of the gates' own tests and runs: self-tests that macOS and Windows skip, lines of the guard that no self-test holds, the gates `mutants` and `bench` on Linux only, what the tool of mutation testing makes no mutant of, no run of CI by a pull request | With the next change of each gate; the last with the first contribution from outside |

## Decisions of the owner

Every decision that the startup stages put to the owner is taken. The record of each, with options, risks and reasons, is in [Open Decisions](docs/src/project/open-decisions.md).

| ID | Decision | Decided |
|---|---|---|
| D-01 to D-06 | The foundations of the design | 2026-12-14, each as recommended |
| D-07 | Names | 2026-12-15: `gefe` and `gefe-*` |
| D-08 | Trust in user-supplied evaluators | 2026-12-15, on a revised request: such code is trusted, and guarded. Two checks inside the process from the first release, and evaluation in a worker process as phase 6 ([ADR-0037](docs/src/adr/0037-evaluator-checks-and-isolation.md)) |
| D-09 | Supported platforms and minimum Rust version | 2026-12-15, in the owner's own terms: Linux first; macOS and Windows equivalent, or as close as is possible, through the 0.x versions; a minimum Rust version that is determined flexibly and looked at again as things change. Carried out by [ADR-0036](docs/src/adr/0036-platforms-and-rust-version.md), which the owner confirmed |
| D-10 | Viewer technology | 2026-12-15: the toolkit is chosen by a trial, when the viewer is planned |
| D-11 | Public policies | 2026-12-15: a policy for reporting vulnerabilities before the first release, and a contribution policy when the first crate exists |
| D-12 | The residual risks | 2026-12-15, on a revised request: eight accepted as lasting and three for a time, kept in a ledger ([ADR-0038](docs/src/adr/0038-residual-risk-ledger.md)) |
| D-13 | The implementation plan | 2026-12-15: authorized, with the allowances, the targets and the release rules. The owner suggested a somewhat finer and more specific cut into phases, and confirmed the cut into eight ([ADR-0031](docs/src/adr/0031-milestones.md)). On a question of the architect's, the owner then decided that the reports come in the release that brings review, which makes the phases seven ([ADR-0039](docs/src/adr/0039-reports-with-review.md)). On a second question, the owner decided that a NaN result of a math function is compared as a NaN, which narrows the first criterion of M1 ([ADR-0040](docs/src/adr/0040-nan-results.md)) |
| D-14 | The review from outside | 2026-12-15: before a release that the owner names later, and version 1.0 at the latest |

What comes back to the owner next, as far as it is known:

| What | When |
|---|---|
| The word that work on a milestone may start. For M1 it was given on 2026-12-15, and is the authorization of implementation. For M2 it was given on 2026-12-31 | When the handoff of the milestone is ready |
| The use of hosted CI, for which the second unit of M1 waited | Asked on 2026-12-15, with what is known about the service and its cost, and given on the same day |
| The review request of each unit that the architect built, with the reading of a second reviewer; and of each unit that the development team builds, with the architect's review | At the end of each unit of M1 |
| Where the development team begins | When the owner hands a unit on |
| The approval of each release, with the state of every residual risk | At the end of each phase |
| The record that answers question Q-45: how isolated evaluation limits memory, and what a governed job with a user's own code promises | Before the RFC of M12 is written |
| The release before which the review from outside is needed (D-14) | At each release review from phase 5 on |
| Reserving the names on a package registry (D-07) | When the first crate exists, which is now: the four crates of M1 are on the main branch. The project publishes nothing without the owner's word |
| Whether the roadmap gets dates | Proposed in the review at the end of M1: at the end of M2. "Schedule" states what is measured, and derives nothing from it |
| The schedule past the viewer ([ADR-0052](docs/src/adr/0052-the-schedule-past-the-viewer.md)): what goes with the owner's word on version 1, the stretch of seven phases and its order, the second bound of the review from outside, and what is named at the review of entry 8 of the ledger | Now: proposed on 2027-01-02 |
| Whether phase 8 of the stretch, version lines in use, comes before the phases that are still ahead | Proposed: at the review of the first release with governed jobs |
| Whether a daemon and a listener are built (D-04) | Before phase 14 of the stretch, if the owner takes it into the plan |
| The policy for reporting vulnerabilities (D-11) | Before release 0.1.0 |
| Publishing on a package registry | Asked for by itself, at the review of the first release |

## Maintenance

The roadmap is reviewed at every stage gate, at the end of every milestone and phase, and whenever an RFC changes state. The review at the end of a milestone looks at six things: this roadmap, the requirements that are not yet met, the open debt, the results of the tests, the security risks, and the decisions on record. The state of each RFC is in the [RFC index](rfcs/README.md). Release history is in the [changelog](CHANGELOG.md).
