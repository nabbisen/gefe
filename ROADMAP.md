# Roadmap

This is gefe's development plan: where the project stands, what comes next, and in what order. The architect maintains it and the owner authorizes it. An item marked **Proposed** does not yet have the owner's authorization.

Last updated: 2026-12-15.

## Current position

gefe is in its **startup phase**. No implementation exists. The four stages of design and planning are documented: the requirements, the architecture, the security and quality foundations, and the implementation plan. On 2026-12-14 the owner approved the requirements baseline and took the six decisions that the architecture needed. The architecture, the safety design and the plan now wait for the owner's review, and eight decisions are open.

**Next:** the owner's decisions at the startup gate. After them the architect writes the RFC of the first milestone and its handoff, and work starts on the owner's word.

## Startup phase

Implementation does not begin until stages S1 to S4 are documented and the owner has authorized the result.

| Stage | Purpose | Main outputs | Status |
|---|---|---|---|
| S0 Project initialization | Establish mission, governance and working structure. Review all starting material | [Charter](docs/src/project/charter.md), [source materials review](docs/src/project/source-materials.md), [ADR log](docs/src/adr/README.md), [RFC lifecycle](rfcs/README.md), this roadmap | Done |
| S1 Initial investigation | Extract and organize the requirements. Keep source-derived requirements apart from recommendations | [Investigation report](docs/src/project/investigation.md), [requirements](docs/src/project/requirements.md) with their [traceability matrix](docs/src/project/traceability.md), [risk register](docs/src/project/risk-register.md), [open decisions](docs/src/project/open-decisions.md), [project inventory](docs/src/project/inventory.md) | Done; baseline approved 2026-12-14 |
| S2 Architecture and technical design | Define the architecture: crate responsibilities, dependency direction, core traits, data structures, Cargo features | [Architecture](docs/src/design/architecture.md) with its detail pages, ADR-0002 to ADR-0020 in the [ADR log](docs/src/adr/README.md), [deferred functionality](docs/src/design/deferred.md), [glossary](docs/src/reference/glossary.md) | Documented 2026-12-14. The owner's review is pending; ADR-0002 is the owner's to decide |
| S3 Security and quality foundations | Review security and reliability. Define fail-closed behavior, validation gates, audit trails and the testing strategy | [Safety design](docs/src/design/safety.md), [threat model](docs/src/design/threat-model.md), [testing strategy](docs/src/design/testing.md) with its stated limits, [security and reliability review](docs/src/design/security-review.md), ADR-0021 to ADR-0030 | Documented 2026-12-14. The owner's review is pending; ADR-0021 and decision D-12 are the owner's to decide |
| S4 Implementation planning | Turn the architecture into milestones | [Implementation plan](docs/src/project/implementation-plan.md), ADR-0031 to ADR-0035, the templates for RFCs and handoffs in the [RFC directory](rfcs/README.md) | Documented 2026-12-15. The owner's review is pending; ADR-0031, ADR-0032, ADR-0034 and decision D-13 are the owner's to decide |

## Development plan

**Proposed.** Twelve milestones in five phases, in the owner's order. What each milestone delivers, and the criteria by which it is accepted, are in the [Implementation Plan](docs/src/project/implementation-plan.md). The plan has an order and relative sizes. It has no dates, because no pace has been measured: the first milestone gives one.

| Phase | Milestone | Afterwards, one can | Size | State |
|---|---|---|---|---|
| 1. GA foundation | M1 Kernel | Run a genetic algorithm from Rust, one generation at a time, and get the same run from the same seed on every platform | Large | Proposed |
| | M2 Library | Start a search in a few lines, run it to a stop on one thread or several, limit its time and stop it from outside | Medium | Proposed |
| | M3 Results and the experiment command | Run a bundled GA sample with one command, read its summary, keep its result file, and repeat it | Large | Proposed |
| 2. Tree GP and symbolic regression | M4 Expression language | Build, evaluate, print, read and normalize expressions, with a cost that is known beforehand | Large | Proposed |
| | M5 Tree GP and symbolic regression | Fit a formula to data in memory from Rust, and get a front of candidates | Large | Proposed |
| | M6 Fitting from the command line | Fit a formula to a data file with one command, and see which checks each candidate passed | Medium | Proposed |
| 3. More representations | M7 Linear, grammar and graph GP | Search with each of the four GP forms, from Rust and from the command line | Large | Proposed |
| 4. Governed execution and review | M8 Policy, gates and admission | Write a policy, and learn whether a request would be admitted under it, and why not | Large | Proposed |
| | M9 Jobs and records | Run a governed job, stop it, read its state, and verify its directory | Large | Proposed |
| | M10 Review and handoff | Review a job, record a verdict, export a bundle, and check the bundle where it is received | Large | Proposed |
| 5. Visualization | M11 Reports without a display | Produce the seven views of a result as a file, in a batch | Medium | Proposed |
| | M12 Interactive viewer | Explore and review a result in a graphical interface | Not estimated | Proposed. Planned in detail after decision D-10 |

Sizes compare the milestones with each other. They are not durations.

Four things hold from the first milestone on, and are not added later: seeded reproducibility, limits that are checked, fail-closed errors, and property-based tests of the invariants.

The review of stage S3 attached three conditions to the plan, and the plan carries them ([Security and Reliability Review](docs/src/design/security-review.md#recommendation)):

1. Each milestone that builds a format, or the first code of a crate of the run or review layer, begins by reading its design records against working code: M2, M3, M6, M7, M8, M9, M10 and M11, and M12 when it is planned.
2. Every limit gets its number by measurement, in the milestone that introduces it. The plan proposes one exception: the ceiling of a limit on an amount of work, such as a number of generations, follows from the arithmetic, because nobody runs that many ([ADR-0032](docs/src/adr/0032-measurement-and-allowances.md)).
3. Before a release on which other people rely for governed results, someone outside the project reviews the governed path. Which release that is, and who reviews, is the owner's decision D-14. Until that review, every release that brings governed execution says that it has not taken place.

What the plan leaves out, and where each part would go, is in [Deferred Functionality](docs/src/design/deferred.md) and in the backlog rows of the [Requirements](docs/src/project/requirements.md).

## Releases

**Proposed.** A release closes each phase, and phase 5 has a second one for the viewer. Governed execution is released together with its review, so that a job can be reviewed with the release that ran it. The architect prepares a candidate with its release report, and the owner approves it or does not ([ADR-0034](docs/src/adr/0034-releases-and-distribution.md)).

| Release | After | Brings |
|---|---|---|
| 0.1.0 | M3 | The GA foundation: library and experiment command |
| 0.2.0 | M6 | Tree GP and symbolic regression, from Rust and from the command line |
| 0.3.0 | M7 | The four GP forms, from Rust and from the command line |
| 0.4.0 | M10 | Governed execution, whole: policy, jobs and their records, review and handoff |
| 0.5.0 | M11 | Reports |
| Later | M12 | The interactive viewer |

- Versions follow Semantic Versioning. Tags are `X.Y.Z`, without a `v` prefix.
- Releases with the same first two numbers compute the same results. A release that changes a result changes the second number, and says what changed. Only the latest of these lines gets fixes.
- The owner approves every release, and alone decides the timing of a major version.
- A release is a tag in the repository. Nothing is published to a package registry, or anywhere else, without the owner's explicit authorization for that route.
- Reports come one release after governed execution. What a report can show for a job of the release before is part of question Q-42.

The numbers are those expected today. A release that has to change results between two phases takes the next number, and the later ones move up.

## RFCs

One RFC for each milestone, with the milestone's title, and one handoff for it with a file for each unit of work ([ADR-0035](docs/src/adr/0035-rfcs-handoffs-and-reviews.md)). An RFC is written one milestone ahead: the RFC of M1 when the plan is authorized, each later one while the milestone before it is under review. Work on a milestone starts on the owner's word, when its handoff is ready. Numbers are given when an RFC is written, so the planned RFCs are listed here by milestone, and in the [RFC index](rfcs/README.md) by number once they exist.

Three questions of the design are open, and each is answered by an ADR before the RFC that needs it is written: what a validation record names when no job made it (Q-44), before M3; bundled problems in a job (Q-43), before M8; reports (Q-42), before M11.

No RFC exists yet, and no technical debt is open.

## Decisions awaiting the owner

On 2026-12-14 the owner decided D-01 to D-06, each as recommended. The record, with options, risks and reasons, is in [Open Decisions](docs/src/project/open-decisions.md).

Five records are the owner's to decide, each together with a decision: the workspace layout, [ADR-0002](docs/src/adr/0002-workspace-layout.md), with the names of D-07; the trust boundaries, [ADR-0021](docs/src/adr/0021-trust-boundaries.md), with D-08; the milestones, [ADR-0031](docs/src/adr/0031-milestones.md), the allowances and targets, [ADR-0032](docs/src/adr/0032-measurement-and-allowances.md), and the release rules, [ADR-0034](docs/src/adr/0034-releases-and-distribution.md), with D-13. The plan is written on all five as proposed, and says which milestones change if one is decided differently.

Eight decisions are open:

| ID | Decision | Needed by |
|---|---|---|
| D-07 | Names | Before the RFC of M1 is accepted, together with ADR-0002 |
| D-08 | Trust in user-supplied evaluators | Release 0.1.0 for what the documentation says, and the RFC of M8 for the design. Together with ADR-0021 |
| D-09 | Supported platforms and minimum Rust version | Before the RFC of M1 is accepted |
| D-10 | Viewer technology | Before M12 is planned |
| D-11 | Public policies | Release 0.1.0 |
| D-12 | Acceptance of the residual risks | Before work on M1 starts |
| D-13 | The implementation plan | Before the RFC of M1 is written |
| D-14 | The review from outside: before which release, and by whom | The release of phase 4, which first brings governed execution |

One more word is the owner's, and is asked for when the handoff of M1 is ready: that work may start. It is the authorization of implementation. The use of hosted CI is asked for together with it, with what is known by then about the service and its cost. Before that handoff is worked on, the owner also names the place where review requests and reviews are exchanged.

## Maintenance

The roadmap is reviewed at every stage gate, at the end of every milestone and phase, and whenever an RFC changes state. The state of each RFC is in the [RFC index](rfcs/README.md). Release history is in the [changelog](CHANGELOG.md).
