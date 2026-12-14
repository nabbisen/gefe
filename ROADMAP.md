# Roadmap

This is gefe's development plan: where the project stands, what comes next, and in what order. The architect maintains it and the owner authorizes it. An item marked **Proposed** does not yet have the owner's authorization.

Last updated: 2026-12-15.

## Current position

gefe is in its **startup phase**. No implementation exists. The four stages of design and planning are documented: the requirements, the architecture, the security and quality foundations, and the implementation plan. On 2026-12-14 the owner approved the requirements baseline and took the six decisions that the architecture needed. On 2026-12-15 the owner reviewed the design and the plan, authorized the plan, and took six more decisions. The owner also suggested to break the plan down into phases a little more and to define them more specifically, asked whether the guards for a user's own code are safe enough, and asked for a careful review of the residual risks, with a thought for how accepted ones are managed. The answers are in this roadmap and in the pages it names, as proposals.

**Next:** the owner's answer on four points: the cut into eight phases, the rules that carry out the decision on platforms, decision D-08 and decision D-12. After that the architect writes the RFC of the first milestone and its handoff, and work starts on the owner's word.

## Startup phase

Implementation does not begin until stages S1 to S4 are documented and the owner has authorized the result.

| Stage | Purpose | Main outputs | Status |
|---|---|---|---|
| S0 Project initialization | Establish mission, governance and working structure. Review all starting material | [Charter](docs/src/project/charter.md), [source materials review](docs/src/project/source-materials.md), [ADR log](docs/src/adr/README.md), [RFC lifecycle](rfcs/README.md), this roadmap | Done |
| S1 Initial investigation | Extract and organize the requirements. Keep source-derived requirements apart from recommendations | [Investigation report](docs/src/project/investigation.md), [requirements](docs/src/project/requirements.md) with their [traceability matrix](docs/src/project/traceability.md), [risk register](docs/src/project/risk-register.md), [open decisions](docs/src/project/open-decisions.md), [project inventory](docs/src/project/inventory.md) | Done; baseline approved 2026-12-14 |
| S2 Architecture and technical design | Define the architecture: crate responsibilities, dependency direction, core traits, data structures, Cargo features | [Architecture](docs/src/design/architecture.md) with its detail pages, ADR-0002 to ADR-0020 in the [ADR log](docs/src/adr/README.md), [deferred functionality](docs/src/design/deferred.md), [glossary](docs/src/reference/glossary.md) | Documented 2026-12-14. Reviewed by the owner on 2026-12-15; ADR-0002 is accepted with the names (D-07) |
| S3 Security and quality foundations | Review security and reliability. Define fail-closed behavior, validation gates, audit trails and the testing strategy | [Safety design](docs/src/design/safety.md), [threat model](docs/src/design/threat-model.md), [testing strategy](docs/src/design/testing.md) with its stated limits, [security and reliability review](docs/src/design/security-review.md), ADR-0021 to ADR-0030 | Documented 2026-12-14. Reviewed by the owner on 2026-12-15, who asked for more on two points. ADR-0021 with decision D-08, and decision D-12, are open, each with a revised request |
| S4 Implementation planning | Turn the architecture into milestones | [Implementation plan](docs/src/project/implementation-plan.md), ADR-0031 to ADR-0035, the templates for RFCs and handoffs in the [RFC directory](rfcs/README.md) | Documented 2026-12-15, and authorized by the owner on the same day (D-13), with ADR-0032 and ADR-0034. The owner suggested a somewhat finer cut into phases: ADR-0031 carries one, and waits for the owner's confirmation |

## Development plan

**Authorized by the owner on 2026-12-15** (decision D-13). **The cut into eight phases and milestone M11 are proposed**, and wait for the owner. Thirteen milestones, in the owner's order. What each milestone delivers, and the criteria by which it is accepted, are in the [Implementation Plan](docs/src/project/implementation-plan.md). The plan has an order and relative sizes. It has no dates, because no pace has been measured: the first milestone gives one.

### The phases

A phase is the work up to one release. It is cut so that what is costly to change afterwards gets its first users early: an API, a file format, a command, a boundary between processes. What a phase releases is whole, and things that are of no use without each other are one phase. Each phase is defined by the same seven points in the plan: its purpose, what it first shows, what it needs before it starts, its milestones, what one can do at its end, its release, and what it leaves out ([ADR-0031](docs/src/adr/0031-milestones.md), proposed).

| Phase | First shows | At its end, one can | Needs before it starts | Release |
|---|---|---|---|---|
| 1. GA from Rust | The Rust API | Run a seeded, bounded genetic algorithm from Rust, alike on Linux, macOS and Windows, with gefe's checks on one's own fitness function | The four points under "Decisions of the owner", and the owner's word that work may start | 0.1.0 |
| 2. Experiments from the command line | The result format, and a command | Run a bundled sample with one command, read its summary, keep its result, and repeat it | The answers to Q-44 and Q-46 | 0.2.0 |
| 3. Tree GP and symbolic regression | The text form of an expression, and the reading of a data file | Fit a formula to data, from Rust and from the command line, and see which checks each candidate passed | — | 0.3.0 |
| 4. More GP representations | The format of a grammar | Search with each of the four GP forms | — | 0.4.0 |
| 5. Governed execution and review | The policy file and the job file; the job directory and its records; the bundle | Write a policy, run a governed job under it, review it, and hand its result over with a bundle that the receiving side checks | D-08 with ADR-0021, and the answer to Q-43 | 0.5.0 |
| 6. Isolated evaluation | The boundary between two processes | Run a search in worker processes, where an evaluator that does not return is ended | D-08, and the answer to Q-45 | 0.6.0 |
| 7. Reports | The report | Produce the seven views of a result as a file | The answer to Q-42 | 0.7.0 |
| 8. Viewer | The interface | Explore and review a result in a graphical interface | A trial of toolkits (D-10), and the answer to Q-40 | Later |

The first cut had five phases. Its first phase is now two, so that the first release comes after the second milestone. Visualization is two phases, one for each of its releases. Isolated evaluation is new. A phase ends with a review of the plan: the owner approves the release or does not, and decides what the next phase needs.

### The milestones

| Phase | Milestone | Afterwards, one can | Size | State |
|---|---|---|---|---|
| 1. GA from Rust | M1 Kernel | Run a genetic algorithm from Rust, one generation at a time, and get the same run from the same seed on every platform | Large | Planned |
| | M2 Library | Start a search in a few lines, run it to a stop on one thread or several, limit its time and stop it from outside | Medium | Planned |
| 2. Experiments from the command line | M3 Results and the experiment command | Run a bundled GA sample with one command, read its summary, keep its result file, and repeat it | Large | Planned |
| 3. Tree GP and symbolic regression | M4 Expression language | Build, evaluate, print, read and normalize expressions, with a cost that is known beforehand | Large | Planned |
| | M5 Tree GP and symbolic regression | Fit a formula to data in memory from Rust, and get a front of candidates | Large | Planned |
| | M6 Fitting from the command line | Fit a formula to a data file with one command, and see which checks each candidate passed | Medium | Planned |
| 4. More GP representations | M7 Linear, grammar and graph GP | Search with each of the four GP forms, from Rust and from the command line | Large | Planned |
| 5. Governed execution and review | M8 Policy, gates and admission | Write a policy, and learn whether a request would be admitted under it, and why not | Large | Planned |
| | M9 Jobs and records | Run a governed job, stop it, read its state, and verify its directory | Large | Planned |
| | M10 Review and handoff | Review a job, record a verdict, export a bundle, and check the bundle where it is received | Large | Planned |
| 6. Isolated evaluation | M11 Isolated evaluation | Run a search in worker processes, where an evaluator that does not return is ended | Large | Proposed, with decision D-08 |
| 7. Reports | M12 Reports without a display | Produce the seven views of a result as a file, in a batch | Medium | Planned |
| 8. Viewer | M13 Interactive viewer | Explore and review a result in a graphical interface | Not estimated | Planned in detail after the trial of toolkits (D-10) |

Sizes compare the milestones with each other. They are not durations. "Planned" means authorized with the plan, and not started.

Five things hold from the first milestone on, and are not added later: seeded reproducibility, limits that are checked, fail-closed errors, property-based tests of the invariants, and the same support for Linux, macOS and Windows (decision D-09; the rules are proposed in [ADR-0036](docs/src/adr/0036-platforms-and-rust-version.md)).

The review of stage S3 attached three conditions to the plan, and the plan carries them ([Security and Reliability Review](docs/src/design/security-review.md#recommendation)):

1. Each milestone that builds a format, or the first code of a crate of the run or review layer, begins by reading its design records against working code: M2, M3, M6, M7, M8, M9, M10, M11 and M12, and M13 when it is planned.
2. Every limit gets its number by measurement, in the milestone that introduces it. One class is an exception, which the owner accepted with the plan: the ceiling of a limit on an amount of work, such as a number of generations, follows from the arithmetic, because nobody runs that many ([ADR-0032](docs/src/adr/0032-measurement-and-allowances.md)).
3. Before a release on which other people rely for governed results, someone outside the project reviews the governed path. The owner names that release later, and it is version 1.0 at the latest (decision D-14). Until that review, every release that brings governed jobs says that it has not taken place.

What the plan leaves out, and where each part would go, is in [Deferred Functionality](docs/src/design/deferred.md) and in the backlog rows of the [Requirements](docs/src/project/requirements.md).

## Releases

A release closes each phase. Governed execution is released whole, so that a job can be reviewed with the release that ran it. The architect prepares a candidate with its release report, and the owner approves it or does not ([ADR-0034](docs/src/adr/0034-releases-and-distribution.md)).

| Release | After | Brings |
|---|---|---|
| 0.1.0 | M2 | GA from Rust: the kernel and the library |
| 0.2.0 | M3 | Results and the experiment command |
| 0.3.0 | M6 | Tree GP and symbolic regression, from Rust and from the command line |
| 0.4.0 | M7 | The four GP forms, from Rust and from the command line |
| 0.5.0 | M10 | Governed execution, whole: policy, jobs and their records, review and handoff |
| 0.6.0 | M11 | Isolated evaluation |
| 0.7.0 | M12 | Reports |
| Later | M13 | The interactive viewer |

- Versions follow Semantic Versioning. Tags are `X.Y.Z`, without a `v` prefix.
- Releases with the same first two numbers compute the same results. A release that changes a result changes the second number, and says what changed. Only the latest of these lines gets fixes.
- The owner approves every release, and alone decides the timing of a major version.
- A release is a tag in the repository. Nothing is published to a package registry, or anywhere else, without the owner's explicit authorization for that route.
- As proposed in ADR-0036: every release needs its gates to pass on Linux, macOS and Windows, and its report states the minimum Rust version, which is looked at again at each release, and every difference between the platforms.
- Reports come two releases after governed execution. What a report can show for a job of an earlier release is part of question Q-42.

The numbers are those expected today. A release that has to change results between two phases takes the next number, and the later ones move up.

## Residual risks

Some risks remain that no design removes. Accepting one is the owner's. The [Residual Risks](docs/src/project/residual-risks.md) ledger holds each of them with what keeps it small, where a user is told, when it is looked at again, and what would end or change it, and every release report gives its state. The ledger is **proposed** with decision D-12. The owner accepted the risk of entry 12 with decision D-14, and nothing else in the ledger is accepted.

Four entries are for a time, and each comes back to the owner at a stated point:

| Entry | Comes back |
|---|---|
| 1. Code that a user supplies can hang or use up memory (proposed) | With phase 6, which adds a driver that ends such code in a worker process. A run inside the process stays as it is, so the entry changes there and does not end. From the first release, gefe checks what it can see of such code |
| 2. Memory is bounded by settings, and not capped (proposed) | With the design of phase 6 (question Q-45), which says whether gefe can set a limit on memory, and on which platforms |
| 8. A job that is interrupted is lost, and is run again (proposed) | At the release review that follows the first release with governed jobs. Version 1.0 at the latest |
| 12. Governed jobs are released before anyone outside the project has reviewed the governed path (decision D-14) | At every release review of a release with governed jobs. Version 1.0 at the latest |

## RFCs

One RFC for each milestone, with the milestone's title, and one handoff for it with a file for each unit of work ([ADR-0035](docs/src/adr/0035-rfcs-handoffs-and-reviews.md)). An RFC is written one milestone ahead: the RFC of M1 when the plan is authorized, each later one while the milestone before it is under review. Work on a milestone starts on the owner's word, when its handoff is ready. Numbers are given when an RFC is written, so the planned RFCs are listed here by milestone, and in the [RFC index](rfcs/README.md) by number once they exist.

Five questions of the design are open, and each is answered by an ADR before the RFC that needs it is written: what a validation record names when no job made it (Q-44) and what isolated evaluation needs of the formats (Q-46), before M3; bundled problems in a job (Q-43), before M8; evaluation in a worker process (Q-45), before M11; reports (Q-42), before M12.

No RFC exists yet, and no technical debt is open.

## Decisions of the owner

The record of each decision, with options, risks and reasons, is in [Open Decisions](docs/src/project/open-decisions.md).

| ID | Decision | State |
|---|---|---|
| D-01 to D-06 | The foundations of the design | Decided on 2026-12-14, each as recommended |
| D-07 | Names | Decided on 2026-12-15: `gefe` and `gefe-*`. ADR-0002 is accepted with it |
| D-09 | Supported platforms and minimum Rust version | Decided on 2026-12-15, in the owner's own terms: Linux first; macOS and Windows equivalent, or as close as is possible, through the 0.x versions; a minimum Rust version that is determined flexibly and looked at again as things change |
| D-10 | Viewer technology | Decided on 2026-12-15: the toolkit is chosen by a trial, when the viewer is planned |
| D-11 | Public policies | Decided on 2026-12-15: a policy for reporting vulnerabilities before the first release, and a contribution policy when the first crate exists |
| D-13 | The implementation plan | Decided on 2026-12-15: authorized, with the allowances, the targets and the release rules (ADR-0032, ADR-0034). The owner suggested a somewhat finer and more specific cut into phases |
| D-14 | The review from outside | Decided on 2026-12-15: before a release that the owner names later, and version 1.0 at the latest |

Four things wait for the owner:

| What | The architect proposes | Needed before |
|---|---|---|
| The cut into phases ([ADR-0031](docs/src/adr/0031-milestones.md)) | The eight phases of this roadmap, as the answer to the owner's suggestion on D-13 | The RFC of M1 is written |
| How decision D-09 is carried out ([ADR-0036](docs/src/adr/0036-platforms-and-rust-version.md)) | Linux on x86-64, macOS on aarch64 and Windows on x86-64, with the same gates. Rust 1.89 as the minimum at the start, looked at again at every release, and never changed within a version line | The RFC of M1 is written |
| D-08: trust in user-supplied evaluators, with [ADR-0021](docs/src/adr/0021-trust-boundaries.md) and [ADR-0037](docs/src/adr/0037-evaluator-checks-and-isolation.md) | Such code stays trusted, and gefe guards it: two checks inside the process from the first release, and evaluation in a worker process as phase 6. The first recommendation is withdrawn | The RFC of M2 is written |
| D-12: the residual risks, with [ADR-0038](docs/src/adr/0038-residual-risk-ledger.md) | Eight are accepted as lasting and three for a time, and all are kept in the ledger | Work on M1 starts |

One more word is the owner's, and is asked for when the handoff of M1 is ready: that work may start. It is the authorization of implementation. The use of hosted CI is asked for together with it, with what is known by then about the service and its cost. Before that handoff is worked on, the owner also names the place where review requests and reviews are exchanged.

## Maintenance

The roadmap is reviewed at every stage gate, at the end of every milestone and phase, and whenever an RFC changes state. The state of each RFC is in the [RFC index](rfcs/README.md). Release history is in the [changelog](CHANGELOG.md).
