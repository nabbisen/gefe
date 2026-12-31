# Risk Register

*Started in stage S1, the initial investigation. Status: reviewed at the end of stage S4, and again after the owner's review and decisions of 2026-12-15. It is reviewed at every stage gate and at every release. The risks that the owner has accepted are kept in the ledger of [Residual Risks](residual-risks.md).*

The register lists what could make gefe fail its goals: as a product, as a design, and as a project. It differs from the [Threat Inventory](threat-inventory.md), which lists what can go wrong inside the running software. Several threats usually stand behind one product risk, and the entries name them.

The overview gives likelihood, impact and decision owner for each risk. The entries below it give description, detection, mitigation and residual risk.

Likelihood and impact are the architect's judgment **before** mitigation, on three levels: low, medium, high. They are judgments, not measurements. "Decision owner" names who has to decide when the risk needs a decision: the owner where scope, a significant risk or an outside action is involved, the architect otherwise.

## Overview

### Product risks

| ID | Risk | Likelihood | Impact | Decision owner |
|---|---|---|---|---|
| R-01 | Runaway evaluation | High | High | Owner (D-08, decided), architect |
| R-02 | Loss of reproducibility | High | High | Owner (D-03) |
| R-03 | Process abort by stack overflow | Medium | High | Architect |
| R-04 | Numeric faults go unnoticed | Medium | High | Architect |
| R-05 | Bad solutions pass | High | High | Owner |
| R-06 | Guardrail relaxation creeps in | Medium | High | Owner, architect |
| R-07 | The audit trail is trusted beyond what it guarantees | Medium | High | Owner |
| R-08 | An unvalidated candidate is taken as validated | Medium | High | Architect |
| R-09 | Hostile input and injected output | Medium | Medium | Architect |
| R-10 | Misuse through external interfaces | Low now | High | Owner (D-04) |
| R-11 | Supply chain | Medium | Medium | Architect, owner |
| R-12 | Concurrency defects | Medium | Medium | Architect |
| R-13 | Data disclosed through artifacts | Medium | Medium | Architect |
| R-33 | A governed result rests on a policy that nobody approved | Medium | High | Owner (D-12, decided) |
| R-34 | A rule is used beyond what was validated | Medium | High | Owner (D-12, decided) |
| R-36 | Results, jobs and bundles outlive the version line that made them | Medium | Medium | Owner (D-13, decided) |

### Design risks

| ID | Risk | Likelihood | Impact | Decision owner |
|---|---|---|---|---|
| R-14 | The core abstraction misses | Medium | High | Architect |
| R-15 | Four GP representations are generalized too early | Medium | Medium | Architect |
| R-16 | Symbolic regression bends the framework | Medium | High | Architect |
| R-17 | Scope exceeds capacity | High | Medium | Owner |
| R-18 | Performance without measurement | Medium | Medium | Architect, owner |
| R-19 | Persistent formats lock in early mistakes | Medium | Medium | Architect, owner |
| R-20 | Simplification changes meaning | High | High | Architect |
| R-21 | The reproducibility promise is set wrongly | Medium | High | Owner (D-03) |
| R-22 | The GUI toolkit cannot meet the rules | Medium | Medium | Owner (D-10) |
| R-30 | Carried code has a defect that a widely used crate would not have | Low | High | Architect, owner |
| R-31 | The run and review layers are designed without a prototype | Medium | Medium | Architect |
| R-32 | The first searches are weaker than users expect | Medium | Medium | Architect, owner |

### Project risks

| ID | Risk | Likelihood | Impact | Decision owner |
|---|---|---|---|---|
| R-23 | The baseline rests on unconfirmed assumptions | Low | Medium | Owner (D-01, D-02) |
| R-24 | Source errors are carried into the design | Medium | Medium | Architect |
| R-25 | Names are unavailable | Low | Medium | Owner (D-07) |
| R-26 | No automated gates yet | High | Low now | Architect, owner |
| R-27 | Documents drift from each other | High | Medium | Architect |
| R-28 | Tests give false confidence | Medium | High | Architect |
| R-29 | Licenses of third-party material | Medium | Medium | Owner, architect |
| R-35 | The plan has no measured pace | High | Medium | Owner (D-13, decided) |
| R-37 | The gates run on a service that the project does not control | Low | High | Architect, owner |

### What needed the owner first

- **R-01.** Decision D-08 says how gefe treats a user's own evaluator. The owner asked whether the first answer was safe enough, and it was not. The owner decided the revised request on 2026-12-15 ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md), [ADR-0021](../adr/0021-trust-boundaries.md)): such code is trusted and guarded by checks from the first release, evaluation in a worker process is a milestone, and governed execution takes no such code before it.
- **R-17, R-35.** The scope is large, and no pace is known. The owner authorized the plan on 2026-12-15 (decision D-13), suggested a somewhat finer and more specific cut into phases, and confirmed the cut into eight ([ADR-0031](../adr/0031-milestones.md)).
- **R-28.** Someone outside the project reviews the governed path before a release that the owner names later, and before version 1.0 at the latest (decision D-14, decided). Each release review of a release with governed jobs asks the owner again.
- **R-05, R-07, R-33, R-34.** Residual risks. The owner accepted eleven on 2026-12-15, eight as lasting and three for a time, in a ledger that brings each back at every release: decision D-12 in [Open Decisions](open-decisions.md), [Residual Risks](residual-risks.md) and [ADR-0038](../adr/0038-residual-risk-ledger.md).
- **R-29.** `gefe-math` carries code under the MIT license, so the license expression of that one crate is not Apache-2.0 alone ([ADR-0009](../adr/0009-numerics.md)). The owner's rules name one license.
- **R-30.** gefe maintains four pieces of code where a crate is the usual choice: a generator, math functions, SHA-256 and a CSV reader ([ADR-0018](../adr/0018-dependencies-and-features.md)). The architect decided so within the owner's promise on reproducibility, and reports it because it departs from common practice.

Decided on 2026-12-14: D-03 sets what reproducibility means (R-02, R-21). D-01 and D-02 confirm the base that everything else stands on (R-23).

### What stage S2 changed

The architecture answers the design side of many risks. The table says what it does and what remains. Likelihood and impact in the tables above stay as judged before mitigation.

| Risk | What the architecture does | What remains |
|---|---|---|
| R-01 | The cost of evaluating a program is known before it runs, and is checked against a budget. Sizes are limited when a candidate is built. Collections are bounded ([ADR-0010](../adr/0010-expression-language.md), [ADR-0011](../adr/0011-tree-gp.md), [ADR-0005](../adr/0005-engine-control.md)) | A user's own evaluator (D-08). The limits and their values are stage S3 (Q-25) |
| R-02 | A generator and sampling routines of gefe's own, streams by label, math functions in software, a fixed order for every sum and every ranking ([ADR-0006](../adr/0006-random-numbers.md), [ADR-0007](../adr/0007-fitness-and-ordering.md), [ADR-0009](../adr/0009-numerics.md)). A prototype gave identical results on one and on several threads ([Architecture](../design/architecture.md#evidence), checks 5 and 11) | Shown on one machine. The promise is published for a platform only when tests on it pass (D-03) |
| R-03 | Every representation is stored flat, and no operation on a candidate recurses ([ADR-0010](../adr/0010-expression-language.md) to [ADR-0012](../adr/0012-linear-grammar-graph-gp.md)). Files are read with a limit on nesting ([ADR-0017](../adr/0017-artifacts-and-persistence.md)) | The stress tests of stage S3 |
| R-04 | A fitness value is finite or it does not exist. A result that is not finite makes the candidate invalid at the step where it arises. No operator is quietly redefined ([ADR-0007](../adr/0007-fitness-and-ordering.md), [ADR-0009](../adr/0009-numerics.md)) | A user's fitness function that returns a finite, wrong value |
| R-06 | Experiments and governed jobs are separate commands in separate crates, and the experiment command does not depend on the job crate. Dependency rules are checked by a tool ([ADR-0002](../adr/0002-workspace-layout.md), [ADR-0019](../adr/0019-entry-points-and-jobs.md)) | The policy and its review rule are stage S3 (Q-26) |
| R-08 | A candidate is identified by a digest of its canonical form. A simplified or edited candidate is a different candidate ([ADR-0010](../adr/0010-expression-language.md), [ADR-0017](../adr/0017-artifacts-and-persistence.md)) | The review states are stage S3 (Q-28) |
| R-09 | One bounded reader for every file gefe reads. Unknown content is refused. All output for people is rendered in one crate ([ADR-0017](../adr/0017-artifacts-and-persistence.md), [ADR-0020](../adr/0020-data-input.md)) | Fuzzing is stage S3 (Q-31) |
| R-12 | Only evaluation runs in parallel, on scoped threads, and results are placed by index. No random number is drawn in a worker ([ADR-0015](../adr/0015-parallel-evaluation.md)) | Timing-dependent defects in cancellation; stage S3 |
| R-13 | An artifact contains no row of the user's data, no path beyond a file name, and no user or host name ([ADR-0017](../adr/0017-artifacts-and-persistence.md)) | A formula and its errors reveal something of the data by their nature |
| R-14 | One engine ran two GA genotypes and four GP forms in a sketch ([Architecture](../design/architecture.md#evidence), checks 11 to 13) | The sketch is not the implementation. Grammar and graph GP are built late |
| R-15 | The four GP forms share the expression language and nothing else. Each is a module of one crate ([ADR-0012](../adr/0012-linear-grammar-graph-gp.md)) | — |
| R-16 | Symbolic regression is a crate beside GA and GP, which neither the engine nor the core vocabulary knows ([ADR-0014](../adr/0014-symbolic-regression.md)). Artifacts and commands are defined for a GA result first | Review of each milestone against a GA problem |
| R-18 | The choices that cost speed were measured before they were made: software math, the finite check, the generator ([Architecture](../design/architecture.md#evidence), checks 4 and 6 to 8). No speed is claimed for flat trees or for parallel evaluation | One machine, small programs. Benchmarks in the repository are Q-35 |
| R-19 | Formats carry a version, readers are strict, and formats are marked unstable until a stated release ([ADR-0017](../adr/0017-artifacts-and-persistence.md)) | The formats are designed, not yet used |
| R-20 | Only exact rules. "The same" is defined without a tolerance. An algebraic rewrite makes a new candidate, which is validated itself ([ADR-0010](../adr/0010-expression-language.md)) | The list of exact rules has to be proven rule by rule, in tests |
| R-21 | The cost of the portable path was measured on expression evaluation: none for arithmetic, up to 1.44 times with functions ([Architecture](../design/architecture.md#evidence), check 6) | The cost on a whole run |
| R-27 | The requirements page and the matrix are generated from one set of records, and a check compares identifiers, numbers, ADR headers and links across all pages (`docs/tools`) | Meanings can drift where identifiers match. The check is not yet in CI |
| R-29 | See the entry: one crate carries code under a second license | The owner's view on the license expression |

### What stage S3 changed

Stage S3 designed the safeguards and reviewed the architecture ([Security and Reliability Review](../design/security-review.md)). The table says what that does for each risk and what remains. Nothing here is built yet: "does" means "is designed to".

| Risk | What stage S3 does | What remains |
|---|---|---|
| R-01 | Every limit has a row, a mechanism and a ceiling. The cost of validation and an estimate of memory are checked at admission. A search cannot be configured so that no candidate fits ([ADR-0022](../adr/0022-limits.md)) | The numbers, which each milestone sets: see the row of stage S4 below. A user's own evaluator (D-08) |
| R-02 | A check of the floating-point environment, a minimum and a maximum that are fixed for zeros, one version for all crates, and tests that compare whole runs across threads, builds and targets ([ADR-0028](../adr/0028-testing-strategy.md), [ADR-0029](../adr/0029-code-policies.md)) | The comparison on each platform, when CI exists |
| R-03 | A stress test with the deepest candidate on a small stack ([Testing Strategy](../design/testing.md#stress-tests)) | It runs when the code exists |
| R-05 | Seven gates in a fixed order, a declared domain, held-out rows that no request can choose, and a verdict that needs a validation record ([ADR-0024](../adr/0024-validation-gates.md), [ADR-0025](../adr/0025-review-model.md)) | A candidate that passes every gate and is wrong. It is residual risk 3 of D-12 |
| R-06 | No option, variable or field relaxes a limit or a gate, and a test holds the fields of the two governed formats against a reviewed list. Governed execution takes no code ([ADR-0021](../adr/0021-trust-boundaries.md), [ADR-0023](../adr/0023-policy.md)) | The policy that a requester names: R-33 |
| R-07 | Linked records, a manifest whose digest stands for a directory, and a stated verification for a job directory, for a review and for a bundle. A prototype found each change that was tried. The check on receipt takes the digest of the bundle from the receiving side ([ADR-0026](../adr/0026-audit-integrity.md), [ADR-0027](../adr/0027-handoff.md); [Security and Reliability Review](../design/security-review.md#evidence), check 6) | A consistent rewrite, or a directory or a bundle made by hand, where nobody kept a digest outside |
| R-08 | An edit gives a new identity. A verdict of adoption needs a validation record of that exact candidate, and only an adopted candidate is exported ([ADR-0025](../adr/0025-review-model.md), [ADR-0027](../adr/0027-handoff.md)) | What a receiving system does: R-34 |
| R-09 | A limit for everything a reader reads, counted while reading. Messages that do not repeat content. Fuzzing of each reader ([ADR-0022](../adr/0022-limits.md), [ADR-0028](../adr/0028-testing-strategy.md), [ADR-0029](../adr/0029-code-policies.md)) | It runs when the code exists |
| R-10 | Misuse listed by entry point ([Threat Model](../design/threat-model.md#misuse-by-entry-point)) | As before: none while no listener exists |
| R-11 | Rules for admitting, pinning and checking dependencies, and for what counts as a build ([ADR-0030](../adr/0030-supply-chain.md)) | The checks run in CI, which does not exist yet (R-26) |
| R-12 | Rules for stopping and for a process that ends, with stress tests for both. Threads that cannot panic at their start ([ADR-0022](../adr/0022-limits.md), [ADR-0026](../adr/0026-audit-integrity.md)) | A defect that needs a schedule no test met |
| R-13 | No row of data in any artifact, record or bundle; a row is named by its number (ART-12). What a person writes in a note or a memo is theirs | As before |
| R-28 | Five kinds of test, each with what it has to show. Generators that are measured. Mutation testing. A table of what tests cannot show ([ADR-0028](../adr/0028-testing-strategy.md)) | A green result that is read as "safe" |
| R-31 | A prototype of a job directory: runner, status reader and verifier, in fourteen cases ([Security and Reliability Review](../design/security-review.md#evidence), check 6) | Admission, gates, review and the bundle have no prototype. A third reading of the pages found 18 points, a fourth 30 more and a fifth 33, several of which a prototype of the review path would have met. What was designed after the prototype and never run is listed under "Not verified" on the review page. The lock between a runner and its readers, and the lock of a review, were each tried by themselves, on Linux (checks 10 and 11). The review's first condition asks each milestone to read its records against working code first |

### What stage S4 changed

Stage S4 turned the design into a plan ([Implementation Plan](implementation-plan.md)). The table says what the plan does for each risk and what remains. Nothing here is built yet.

| Risk | What the plan does | What remains |
|---|---|---|
| R-01 | Each limit gets its default, its cap and its ceiling in the milestone that introduces it. A default, a cap and the ceiling of a size come from a measurement against a stated allowance: the ceiling of a size is a value at which a stress run has ended. The ceiling of a limit on an amount of work follows from the arithmetic ([ADR-0032](../adr/0032-measurement-and-allowances.md)) | The numbers, until each milestone |
| R-02 | Whole runs are compared across platforms, builds and numbers of threads with every change, from the first milestone. Releases of one version line compute the same, and a build between two releases says so ([ADR-0033](../adr/0033-ci-and-gates.md), [ADR-0034](../adr/0034-releases-and-distribution.md)) | A platform is named only after the comparison has passed there. What an older line made: R-36 |
| R-11 | The checks of the supply chain run in CI with every change ([ADR-0033](../adr/0033-ci-and-gates.md)). From the first release on, the advisories are also checked by the calendar, for the releases that are supported ([ADR-0046](../adr/0046-what-starts-a-gate.md)) | The service itself: R-37 |
| R-14, R-16 | Every representation has the same standing: the same kinds of test, problems with known answers, a sample of its own. That the engine is not changed for GP is an acceptance criterion ([ADR-0031](../adr/0031-milestones.md)) | — |
| R-17 | Twelve milestones in five phases. Each is whole, so the work can stop after any of them with something that runs. The first sets are small ([ADR-0031](../adr/0031-milestones.md)) | The first milestone is among the largest. No pace is known: R-35 |
| R-18 | Allowances for what a user waits for, four targets that a measurement can miss, a recorded baseline with a tolerance for each benchmark, and no claim about speed without a benchmark ([ADR-0032](../adr/0032-measurement-and-allowances.md)) | No number exists before the first milestone. The allowances and targets are proposals until the owner authorizes the plan |
| R-19 | At the end of phase 1 the whole path of an experiment has run on real output: a search is defined, run, validated, recorded, summarized and repeated. Formats are unstable before version 1.0, a change of format is a minor release, and every later release reads the results and the job directories that an earlier one wrote ([ADR-0034](../adr/0034-releases-and-distribution.md)) | The result format is extended in later milestones, and each extension can meet an early mistake |
| R-22 | Reports without a display come before the viewer, which is planned after decision D-10 | As before |
| R-25 | The names are needed for the first manifest. Publishing on the registry is asked for by itself ([ADR-0034](../adr/0034-releases-and-distribution.md)) | A name is held only once a crate is published under it |
| R-26 | CI is designed: the platforms of decision D-09, each gate a script in the repository, the long gates with every push to the main branch ([ADR-0033](../adr/0033-ci-and-gates.md), [ADR-0046](../adr/0046-what-starts-a-gate.md)). It is set up in the first milestone | Until then every gate is run by hand. From then on a push is checked, and a check after a push finds a fault without keeping it out. Only the end of a milestone and a release claim that the gates have passed. The properties and the cost of the hosted service were not verified |
| R-27 | The check of the pages now also holds the plan, the roadmap and the matrix against each other, and reports a record that names a milestone | Meanings can drift where names match |
| R-28 | Measured generators, and mutation testing of the code that enforces, are criteria of every milestone. A review of the governed path from outside is asked for before others rely on governed results (decision D-14) | Until that review has taken place, every release that brings governed execution says so |
| R-29 | gefe bundles no data from a third party. Samples and test problems are formulas and seeds ([ADR-0032](../adr/0032-measurement-and-allowances.md)) | The license expression of `gefe-math`, as before |
| R-31 | Eight milestones start by reading their design records against working code: M2, M3, M6, M7, M8, M9, M10 and M12, and M13 does when it is planned. The reading is the first unit of its milestone, and nothing else starts before it is approved ([Implementation Plan](implementation-plan.md#what-holds-for-every-milestone)) | What such a reading finds changes the records, and the milestones after it. Governed execution and review meet code last, in phase 4. Three points of the design are open: Q-42, Q-43 and Q-44 |
| R-32 | How often a search recovers a known formula is measured and published as it is, for trees and then for the three other forms ([ADR-0032](../adr/0032-measurement-and-allowances.md)) | The rates can be low. Improvements such as fitted constants are decided on that evidence |

### What the owner's review of 2026-12-15 changed

The owner authorized the plan, decided six decisions, and sent two back. The table says what changed for each risk. It was written as a set of proposals, and the owner accepted them on the same day. The rows of the stages above stand as they were written, with two exceptions: the reports and the viewer are named by the milestone numbers that they had after that review, M12 and M13, and where a row speaks of five phases, of phase 1 or of phase 4, the phases of that day are meant.

| Risk | What changed | What remains |
|---|---|---|
| R-01 | By decision D-08, a user's own evaluator is checked inside the process from the first release, by the answers that the caller states and by a sample that is evaluated twice. Evaluation in a worker process is milestone M11, and it ends an evaluator that does not return, in a run that uses it ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)) | A run inside the process cannot be ended, also afterwards. A function that is wrong in the same way every time. A limit on memory may need an exception to gefe's own rules. Entries 1 and 2 of the ledger |
| R-02, R-26 | By decision D-09, macOS and Windows are supported as Linux is, or as close to it as is possible. By [ADR-0036](../adr/0036-platforms-and-rust-version.md), the gates that test behavior, the stress tests among them, run on all three from the first milestone, every difference between the platforms is in a table with its reason, and the minimum Rust version is looked at again at every release | More machine time on a service whose properties and cost were not looked at: R-37 |
| R-12 | A job that is interrupted is still lost. By decision D-12 it is accepted only for a time, and the owner decides again at the release review that follows the first release with governed jobs, and before version 1.0 at the latest | Entry 8 of the ledger |
| R-17 | Eight phases in the place of five, each with rules that cut it and seven points that define it ([ADR-0031](../adr/0031-milestones.md)) | The first milestone is among the largest |
| R-19 | The first release comes after two milestones, and the result format has a release of its own before expressions are built on it | A fault in a format is still carried by what was written with it |
| R-28 | The review from outside is decided: before a release that the owner names later, and version 1.0 at the latest (D-14) | Until then every release that brings governed jobs says that it has not taken place. Entry 12 of the ledger |
| R-31 | Nine milestones start by reading their design against working code: M11 is added. Governed execution and review meet code in phase 5. What isolated evaluation needs of the formats is answered before the first format is built (Q-46) | Five points of the design are open: Q-42 to Q-46 |
| R-35 | A pace is known after the first phase, which is two milestones and not three | No date before that |
| R-36 | Seven releases before the viewer in the place of five, and so two more version lines | A user who moves to a newer line keeps the older release for what the older line made |
| R-37 | Three platforms run the same gates, so more depends on the hosted service. The long gates run with every push to the main branch ([ADR-0046](../adr/0046-what-starts-a-gate.md)), which asks for more machines than a weekly run did | Its properties and its cost are found out before the workflows are written, and the owner is told before authorizing its use |
| Residual risks | A ledger with rules: lasting or for a time, a date of acceptance, a review at every release, a trigger, the place where a user is told ([Residual Risks](residual-risks.md), [ADR-0038](../adr/0038-residual-risk-ledger.md)), by decision D-12 | The ledger has to be kept true |

### What the owner's decision on the reports changed

On 2026-12-15 the owner decided that the reports come in the release that brings review ([ADR-0039](../adr/0039-reports-with-review.md)). The rows above stand as they were written, and name the milestones by the numbers of their day: there the reports are M12, review and handoff is M10, and isolated evaluation is M11. Since this decision the reports are M10, review and handoff is M11, and isolated evaluation is M12.

| Risk | What changed | What remains |
|---|---|---|
| R-17 | Seven phases in the place of eight. Phase 5 holds four milestones, three of them large, as the one exception to the rule of three | Phase 5 is the longest stretch between two releases, and shows the most at once. Each of its milestones is accepted by itself |
| R-31 | The same nine milestones start by reading their design against working code. The design of the reports is needed earlier, before the RFC of M10 (Q-42) | Six points of the design were open: Q-42 to Q-47. Q-47 is answered since 2026-12-30 ([ADR-0047](../adr/0047-the-check-sample.md)), Q-44 and Q-46 since 2026-12-31 ([ADR-0049](../adr/0049-the-validation-record-outside-a-job.md), [ADR-0050](../adr/0050-room-for-isolated-evaluation.md)), and three are open |
| R-35 | Governed jobs reach users one milestone later than before, because their release waits for the reports | No pace is known, so nothing is claimed about how long that is |
| R-36 | Six releases before the viewer in the place of seven, and so one version line fewer. Every job has a release of its own line that makes every view of it | What a report can show for a result file of an earlier line is open (Q-42) |

## Product risks

### R-01: Runaway evaluation

- **Description.** A candidate or a population takes unbounded time or memory: bloat, an evaluation that does not end, archives and histories that grow. The run hangs, or the host runs out of memory.
- **Detection.** Property tests of step budgets and size limits. Stress tests with candidates built to be as large and as slow as the limits allow. Memory measured over long runs.
- **Mitigation.** Evaluation bounded by construction (EVL-09). Size limits (GP-04). Bounded collections (ENG-20). A clock on the job (JOB-02). Every limit listed with the mechanism that holds it (SAF-21).
- **Residual risk.** A user-supplied evaluator can still hang or exhaust memory, until evaluation in a worker process exists ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)). Memory is bounded by counts and sizes, not capped by the operating system. Entries 1 and 2 of the ledger of [Residual Risks](residual-risks.md).
- **Related.** A3§2; SRC-C's RSK-04; threats TH-01, TH-02, TH-26.

### R-02: Loss of reproducibility

- **Description.** The same seed and input give different results: with another number of threads, on another platform, with another Rust or gefe version, or after a dependency upgrade. Reviews and audits then rest on runs that cannot be repeated.
- **Detection.** Determinism tests that compare whole run records across repeats and thread counts (VER-19). The same tests on every declared platform. A reference run record per release.
- **Mitigation.** The reproducibility promise (D-03, REP-09). Math functions in software (REP-14). A named portable generator and gefe's own sampling routines (REP-10). Streams per logical unit (REP-11). No hidden inputs (REP-13), which the `no_std` rule for the core layer checks in part (QLT-09).
- **Residual risk.** Identical results across platforms depend on math functions computed in software. Differences between gefe versions are allowed, and announced.
- **Related.** SRC-C's RSK-05; Source Materials Review, section 5; threats TH-23, TH-30.

### R-03: Process abort by stack overflow

- **Description.** A deep candidate overflows the stack while it is evaluated, copied, dropped, compared, saved or printed. The process ends at once. Nothing can catch it, and the run is lost with its records.
- **Detection.** Stress tests that push the deepest candidate the limits allow through every operation.
- **Mitigation.** No recursion whose depth depends on a candidate (GP-21). Flat storage (GP-12). Depth limits enforced when a candidate is built (GP-03).
- **Residual risk.** Recursion inside a dependency, for example a serialization library that walks a nested structure. It is checked for each dependency.
- **Related.** Architect's addition; threat TH-25.

### R-04: Numeric faults go unnoticed

- **Description.** A NaN, an infinity, an overflow or a truncating conversion enters a fitness value, an ordering or a size, and corrupts a result without a crash. A wrong result that looks right is the worst failure for the first priority, correctness.
- **Detection.** Property tests with special values (VER-20). Lints against lossy conversions (Q-32). Fuzzing of evaluators.
- **Mitigation.** A validated fitness type (ENG-11). Evaluation defined for every input (EVL-01). Fixed-width types wherever a result depends on them.
- **Residual risk.** A user's fitness function can return a value that is finite and wrong. The answers that its author states, and a sample that is evaluated twice, find some of these ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)).
- **Related.** A3§2, C4.1; threats TH-04, TH-24, TH-31.

### R-05: Bad solutions pass

- **Description.** A candidate that exploits the fitness function, overfits the data or violates domain rules is reported as good, and adopted.
- **Detection.** Held-out data. Gates that report concrete violations. Views of behavior outside the training range. Human review.
- **Mitigation.** GRD-02, GRD-05, SR-05, VIS-13, REV-01.
- **Residual risk.** A gate checks only the domain rules that someone wrote down. No software removes this risk. It stays with the organization that adopts a candidate, and the user documentation says so (VER-12).
- **Related.** A1§2, A3§2; threats TH-06, TH-07, TH-08.

### R-06: Guardrail relaxation creeps in

- **Description.** A convenience flag, a debugging option, a default value or a "temporary" bypass weakens the governed path over time.
- **Detection.** A review rule for every change to a governed configuration type. A static check that these types have no relaxing field. Tests that a request beyond the policy is refused.
- **Mitigation.** SAF-01, SAF-02, SAF-09, SAF-12, JOB-05. Separate binaries. An ADR for any change to governed configuration.
- **Residual risk.** A program that calls the engine library directly is outside the guarantee (SAF-20).
- **Related.** The owner's direction (T3); A6§1; threats TH-15, TH-16, TH-17.

### R-07: The audit trail is trusted beyond what it guarantees

- **Description.** Documents or screens call records "append-only", "immutable" or "signed", and users take them as proof. A local file can be rewritten, and a reviewer's name is whatever was typed in.
- **Detection.** Documentation reviewed against a wording rule. Tests that a changed or removed record is detected.
- **Mitigation.** Hash-linked records, called tamper-evident and never tamper-proof (REV-25). Authority stays with the receiving system (REV-26).
- **Residual risk.** Someone who rewrites all records and their links consistently is not detected without an anchor outside gefe.
- **Related.** Architect's addition; threats TH-14, TH-34.

### R-08: An unvalidated candidate is taken as validated

- **Description.** A candidate that was edited, simplified or changed after its validation still carries the status.
- **Detection.** Property tests of the review states: any change revokes validation, and export is refused until the exact candidate has been validated.
- **Mitigation.** REV-02, REV-11, REV-16, SR-11, ART-07.
- **Residual risk.** A receiving system that ignores the status. Validation on receipt answers it (REV-19).
- **Related.** A3§2, A11§1; threats TH-13, TH-18, TH-37, TH-38.

### R-09: Hostile input and injected output

- **Description.** A malformed or malicious file crashes a gefe program or exhausts its memory. Text taken from data runs as markup in a report, as a control sequence in a terminal, or as a formula in a spreadsheet.
- **Detection.** Fuzzing of every parser. Tests that send hostile strings through every output path.
- **Mitigation.** SAF-22, SAF-23, SAF-24, ART-10.
- **Residual risk.** Each new output format is a new context for injection.
- **Related.** B6 in part; threats TH-22, TH-27, TH-28.

### R-10: Misuse through external interfaces

- **Description.** A listener lets a client or an agent start excessive jobs, act on the jobs of others, or reach a loose path.
- **Likelihood.** Low while no listener exists. High once one does.
- **Detection.** Misuse listed by entry point, in the [Threat Model](../design/threat-model.md#misuse-by-entry-point).
- **Mitigation.** No listener until the owner schedules one (D-04, option a). INT-02, INT-03, INT-06.
- **Residual risk.** None while no listener exists.
- **Related.** A3§2; threats TH-03, TH-09, TH-10, TH-17.

### R-11: Supply chain

- **Description.** A dependency is vulnerable, unsound, abandoned or malicious. A license conflicts with Apache-2.0. A dependency's default features pull in more than intended.
- **Detection.** Advisory and license checks on every change; the tools for both are installed. A review of the dependency tree at each release.
- **Mitigation.** QLT-04, QLT-07, QLT-08; question Q-33.
- **Residual risk.** A vulnerability not yet known in an admitted dependency.
- **Related.** SRC-C's RSK-03; threat TH-32.

### R-12: Concurrency defects

- **Description.** Safe Rust excludes data races. It does not exclude deadlocks, a cancellation that is lost, or results that depend on the order of threads. Such defects appear rarely and evade tests.
- **Detection.** Stress tests (VER-11). Determinism tests across thread counts (VER-19).
- **Mitigation.** No `unsafe` (SAF-16). A simple parallel structure: evaluate in parallel, combine in a fixed order. Streams per logical unit (REP-11).
- **Residual risk.** Tests do not exclude timing-dependent defects (VER-12).
- **Related.** A1§2; threat TH-30.

### R-13: Data disclosed through artifacts

- **Description.** Artifacts, logs and reports carry rows of the user's data, and are passed on for review.
- **Detection.** A review of the artifact schema, field by field, for where its content comes from.
- **Mitigation.** [ADR-0017](../adr/0017-artifacts-and-persistence.md) defines what an artifact may contain. TEL-05.
- **Residual risk.** Prediction curves and residuals reveal something of the data by their nature.
- **Related.** Architect's addition; threat TH-36.

### R-33: A governed result rests on a policy that nobody approved

- **Description.** Whoever starts a job names its policy. A requester can write one of their own, with wide maxima and bounds that never fail, and the result reads as governed. A requester who has seen the held-out rows can also tune a search to them.
- **Detection.** The digest of the policy is recorded in every governed result and printed in every summary. A review opens only with the digest that the reviewer expects, and the check on receipt takes the digest that the receiving side expects.
- **Mitigation.** JOB-10, JOB-11, GRD-08. Ceilings that no policy exceeds, gates that no policy leaves out, and held-out rows that the policy names ([ADR-0023](../adr/0023-policy.md)).
- **Residual risk.** An organization that publishes no digest of its approved policy, or a reviewer who copies the digest from the job under review. gefe cannot know who has seen the held-out rows, nor how often they were used to choose: among the candidates of a review, or among many jobs.
- **Related.** Threats TH-35, TH-47; [Security and Reliability Review](../design/security-review.md#the-second-review).

### R-34: A rule is used beyond what was validated

- **Description.** An adopted formula leaves gefe and is used where no gate looked: outside its domain, after its date, without its guard, or computed with another math library, where a difference in the last bit can flip a comparison.
- **Detection.** The check on receipt: the expected bundle, the expected policy, the rule held against its verdict, the date, every test vector bit for bit, and the gates that need no data.
- **Mitigation.** GRD-07, REV-15, REV-19, REV-20, REV-28, REV-29. A rule that answers for every input, and a bundle that has no form of the rule without its guard ([ADR-0025](../adr/0025-review-model.md), [ADR-0027](../adr/0027-handoff.md)).
- **Residual risk.** A receiving system that does not run the check, takes the digest of the bundle from the bundle at hand, drops the guard, or computes differently at a point that no vector holds. A verdict given later does not reach a bundle that has left.
- **Related.** Threats TH-19, TH-20, TH-33, TH-44; R-08.

### R-36: Results, jobs and bundles outlive the version line that made them

- **Description.** A result may change with a minor release. A job, a review and a bundle are therefore computed again only by a release of the version line that made them. An organization that keeps records for years, and moves to newer lines, loses the means to run gates or test vectors on what it kept, unless it keeps the old release as well.
- **Detection.** The command refuses, names both versions and ends with status 2. Nothing is compared, so no difference is reported that only the version explains.
- **Mitigation.** REP-16. Reading and verifying go by the version of a format: every later release reads and verifies the results and the job directories that an earlier one wrote. A review and a bundle are read only by a release of their own line, because none of their commands reads without computing. Releases of one line compute the same, so a fix reaches a line without cutting it off from what it made. Jobs and their review are released together, so no job is released that no release can review. Every release says what it does to results, and stays available as its tag ([ADR-0026](../adr/0026-audit-integrity.md), [ADR-0034](../adr/0034-releases-and-distribution.md)).
- **Residual risk.** Only the latest line gets fixes. An older line stays as its last release, with the defects that are known by then, and that release is the only program that computes again on what the line made. What a report can show for a result of an earlier line is open (Q-42). Every job has a release of its own line that makes every view of it, because the reports come with the release that first brings jobs ([ADR-0039](../adr/0039-reports-with-review.md)). A comparison of results across lines is deferred.
- **Related.** Threat TH-30; R-02, R-19.

## Design risks

### R-14: The core abstraction misses

- **Description.** The core traits turn out too abstract to use, with signatures nobody can read, or too narrow, shaped by vectors of genes or by trees, so that a later representation does not fit. Everything depends on them, and they are expensive to change once published.
- **Detection.** Before the traits were fixed, all four GP representations and two GA genotypes were sketched against them ([Architecture](../design/architecture.md#evidence), checks 11 to 13). In implementation, the second representation is the real test.
- **Mitigation.** [ADR-0004](../adr/0004-core-abstraction.md), made with those sketches. A small public surface. No publication before two representations run on the engine.
- **Residual risk.** Grammar and graph GP arrive late. A mismatch found then costs a breaking change.
- **Related.** SRC-C's RSK-02; the caveat of SRC-A's proposal 2.

### R-15: Four GP representations are generalized too early

- **Description.** Shared machinery for tree, linear, grammar and graph GP is designed before one of them works, and fits none.
- **Detection.** Review of ADRs for abstractions with a single user.
- **Mitigation.** PRN-12, PRN-17. Share only what two implementations need.
- **Residual risk.** Some duplication between representations at first.
- **Related.** PRN-05.

### R-16: Symbolic regression bends the framework

- **Description.** Symbolic regression is the best-specified area: every example in SRC-A is one. The engine, the artifacts and the command line take on its assumptions (a data set, a complexity, an expression), and GA becomes second-class. That contradicts the owner's direction (PRN-10).
- **Detection.** Every core type and artifact field is reviewed against a GA problem that has no data set, such as a permutation problem.
- **Mitigation.** GA comes first (GA-01). The command line covers every algorithm (CLI-09). Names and examples cover GA from the start.
- **Residual risk.** Low, if the first milestone is a GA.
- **Related.** The owner's scope reminder (TP).

### R-17: Scope exceeds capacity

- **Description.** The baseline has 285 rows. Phases 1 and 2 of the plan alone first meet 132 of them, because every cross-cutting foundation starts there: reproducibility, the fault model, limits, artifacts. The owner's third group joins two unrelated bodies of work, three representations and governance, and the plan cuts it in two. SRC-C adds a catalog of algorithms.
- **Detection.** Rows per milestone. Acceptance criteria per milestone.
- **Mitigation.** The plan has seven phases and thirteen milestones, each milestone whole and with criteria of its own, and schedules small first sets ([ADR-0031](../adr/0031-milestones.md), [ADR-0039](../adr/0039-reports-with-review.md)). Backlog rows are in no milestone. Non-goals are stated.
- **Residual risk.** The first milestone is among the largest: it carries the workspace, CI and the code policies besides four crates. Phases 1 and 2 create nine of the fifteen crates. Phase 5 holds four milestones, three of them large, and is the longest stretch between two releases. No pace is known (R-35).
- **Related.** [Traceability Matrix](traceability.md), load per milestone.

### R-18: Performance without measurement

- **Description.** A design choice is argued by performance that nobody measured, or a target is set without a baseline. SRC-C argues for flat trees this way, and says so.
- **Detection.** Every performance claim in an ADR cites a benchmark in the repository.
- **Mitigation.** QLT-03; question Q-35. Where possible, a choice is made on other grounds: flat trees for stack safety.
- **Residual risk.** The first numbers come from prototypes on one machine ([Architecture](../design/architecture.md#evidence)). Numbers for the implementation exist only once it does.
- **Related.** Source Materials Review, section 3.

### R-19: Persistent formats lock in early mistakes

- **Description.** Artifacts, checkpoints and bundles are read by other programs and kept for audits. A weak first schema is expensive to change.
- **Detection.** Schema review before the first release. Round-trip and golden-file tests. A reader test for each older version.
- **Mitigation.** Format rules (ART-10). Formats are marked unstable until a stated release.
- **Residual risk.** Audit records written in an early format must stay readable.
- **Related.** Source Materials Review, section 5.

### R-20: Simplification changes meaning

- **Description.** Rules that hold for real numbers do not hold for floating-point numbers. A simplified formula then behaves differently from the one that was validated, and the simplified one is what people read and adopt.
- **Detection.** Property tests that compare raw and simplified forms on generated inputs, special values included.
- **Mitigation.** SR-07, SR-11. Only exact rules, or validation of the simplified form itself.
- **Residual risk.** Each exact rule has to be shown exact, special values included. A rule that is wrong changes a formula silently. "The same" is defined without a tolerance ([ADR-0010](../adr/0010-expression-language.md)).
- **Related.** A1§1 names the property; threat TH-37.

### R-21: The reproducibility promise is set wrongly

- **Description.** Too strict, and every numeric routine is frozen, speed is lost and each fix is a breaking change. Too loose, and results change with the thread count or the platform, and the third priority is not met.
- **Detection.** The cost of the portable path is measured on a prototype before the contract is published.
- **Mitigation.** One promise that holds by construction (D-03, option d, decided by the owner). It is published for a platform only when tests on that platform demonstrate it. A dependency that takes part in computing a result is pinned to an exact version, or its code is carried, because a compatible update can change a result ([Initial Investigation](investigation.md), check 11).
- **Residual risk.** The cost was measured on the evaluation of expressions ([Architecture](../design/architecture.md#evidence), check 6), not on a whole run.
- **Related.** R-02.

### R-22: The GUI toolkit cannot meet the rules

- **Description.** The owner's GUI rules ask for several languages and for automation hooks, among them actions through the accessibility interface. Not every toolkit provides them. A toolkit chosen early may fail the rules late.
- **Detection.** A trial of the candidate toolkit against each rule, before commitment.
- **Mitigation.** D-10, option a. Artifacts are the only interface (VIS-09), so the viewer can be replaced. Headless reports come first (VIS-10).
- **Residual risk.** Interactive review arrives last.
- **Related.** The owner's GUI rules (RULES-U).

### R-30: Carried code has a defect that a widely used crate would not have

- **Description.** gefe carries four pieces of code where a crate is the usual choice: the ChaCha8 generator, math functions, SHA-256 and a CSV reader. A widely used crate has many users who find its defects. gefe's copy has only gefe. A defect in the generator or in a math function changes results silently, and a defect in SHA-256 weakens every digest in a record.
- **Detection.** Each piece is tested against a published specification and against the reference crate, on fixed vectors and on generated inputs. The reference crates are pinned to exact versions and used in tests only. The readers are fuzzed.
- **Mitigation.** Each piece is small, has a fixed specification, and contains no `unsafe`. The reasons are recorded for each: results must not change with a dependency update ([ADR-0006](../adr/0006-random-numbers.md), [ADR-0009](../adr/0009-numerics.md)), and the core layer and the record formats stay free of third-party code ([ADR-0018](../adr/0018-dependencies-and-features.md), [ADR-0020](../adr/0020-data-input.md)).
- **Residual risk.** A defect in a case that neither the tests nor the reference cover. For SHA-256, the carried code is slower than the reference crate; no claim of speed is made, and no secret is processed.
- **Related.** R-11, R-21; [Architecture](../design/architecture.md#evidence), checks 3, 8 and 10.

### R-31: The run and review layers are designed without a prototype

- **Description.** The core layer was sketched and run before its ADRs were written. The crates above it were not: artifacts, gates, reports, jobs and review exist as designs only. A design that has not met code usually changes when it does.
- **Detection.** The first milestone that implements each crate reviews its ADR first. A change found then goes through an ADR that supersedes the old one. Stage S3 prototyped one part, the life of a job directory, and it changed one rule: what is validated after a stop request ([ADR-0024](../adr/0024-validation-gates.md)).
- **Mitigation.** The formats are marked unstable until a stated release. The layers are behind narrow crate boundaries, so a change stays local. The plan puts the artifact crate into phase 2, where it meets a real result early, and that milestone starts with a check of the formats against working code.
- **Residual risk.** Rework in phase 5, where governed execution is built on formats that the earlier phases fixed.
- **Related.** R-19; [ADR-0017](../adr/0017-artifacts-and-persistence.md), [ADR-0019](../adr/0019-entry-points-and-jobs.md).

### R-32: The first searches are weaker than users expect

- **Description.** The first design chooses what is simple and exact over what searches best. Constants in symbolic regression are found by mutation, not fitted. The standard engine ranks objectives by priority, and engines that select by dominance are deferred. Simplification applies exact rules only. A user who compares gefe with a specialized tool may find worse formulas for the same budget, and judge the framework by that.
- **Detection.** Benchmarks on known problems, with stated limits ([ADR-0032](../adr/0032-measurement-and-allowances.md)). The first-use path is tried by someone who did not write it.
- **Mitigation.** The documentation says what the first design does not do, and [Deferred Functionality](../design/deferred.md) lists it. Each deferred part has a place in the design: a fitting step is one more operator, a dominance engine is one more implementation of the search protocol.
- **Residual risk.** Search quality is not a correctness property and cannot be promised. It is measured, and improved when measured.
- **Related.** PRN-10; [ADR-0014](../adr/0014-symbolic-regression.md), [ADR-0007](../adr/0007-fitness-and-ordering.md).

## Project risks

### R-23: The baseline rests on unconfirmed assumptions

- **Description.** SRC-A is a translation, and its original was not compared line by line. One reader extracted the requirements. The owner confirmed the precedence of the sources and approved the baseline on 2026-12-14.
- **Detection.** The matrix lets any row be checked against its source.
- **Mitigation.** Every row cites its sources. After approval, a change goes through an ADR or an RFC.
- **Residual risk.** A mistranslation in SRC-A would pass unnoticed.
- **Related.** D-01, D-02.

### R-24: Source errors are carried into the design

- **Description.** The sources contain errors; the ones found are listed in the Source Materials Review and in [Architectural Proposals](architecture-proposals.md). More may remain where nothing was checked: the features attributed to other libraries, performance figures quoted from other projects, academic citations.
- **Detection.** A claim is checked when a design decision first rests on it, and the check is recorded in the ADR.
- **Mitigation.** Sources are treated as proposals (PRN-09).
- **Residual risk.** Low.
- **Related.** SRC-C's RSK-01: its own first risk is that it was written without the requirements.

### R-25: Names are unavailable

- **Description.** `gefe`, or a `gefe-*` name, is taken on crates.io before gefe publishes under it. The owner checked on 2026-12-14: the names are free.
- **Detection.** A lookup before the first publication.
- **Mitigation.** Decision D-07, which includes when to reserve the names.
- **Residual risk.** A name is held only once a crate is published under it.
- **Related.** D-07.

### R-26: No automated gates yet

- **Description.** The repository has no CI. Every check runs only when someone runs it by hand. The impact is low while the repository holds documents, and high once it holds code.
- **Detection.** Not applicable: this is the present state.
- **Mitigation.** CI is designed in [ADR-0033](../adr/0033-ci-and-gates.md), and is set up in the first milestone, before any of gefe's own code is accepted. Setting it up uses an outside service and needs the owner's authorization. Until then, the checks run by hand are listed in the [Initial Investigation](investigation.md).
- **Residual risk.** None once CI exists.
- **Related.** VER-15, CON-18.

### R-27: Documents drift from each other

- **Description.** Requirements, matrix, decisions, roadmap and ADRs refer to each other by identifier, and later RFCs and handoffs will too. The requirements page and the matrix repeat 317 identifiers and titles. Edits by hand will make them disagree.
- **Detection.** A consistency check over identifiers, numbers, ADR headers and links. It is run before every commit of these pages.
- **Mitigation.** Since stage S2, requirement records are kept as data, and both pages are generated from them (`docs/tools`). The check becomes part of CI (Q-36).
- **Residual risk.** Meanings can drift even where identifiers match.
- **Related.** CON-16.

### R-28: Tests give false confidence

- **Description.** Property tests pass because their generators never produce the hard cases. Determinism tests pass on the one platform they ran on. A green result is read as "safe".
- **Detection.** Generator output is measured (VER-20). Mutation testing of the test suite is evaluated (VER-21).
- **Mitigation.** The limits of testing are stated (VER-02, VER-12). Tests are derived from the design, not from the code (PRN-06).
- **Residual risk.** What VER-12 lists: termination for every input, rare combinations, timing, domain validity.
- **Related.** A1§2.

### R-29: Licenses of third-party material

- **Description.** Benchmark data sets, sample data and code ported from other libraries carry their own licenses. Bundling or porting without a check can conflict with Apache-2.0 or with a duty of attribution.
- **Detection.** A recorded license check for each data set and each ported algorithm. An automated license check of dependencies.
- **Mitigation.** Questions Q-33 and Q-35. Generated sample data is preferred (CLI-04). Algorithms are written from published descriptions, not from another library's code, with one exception that is decided and recorded: the math functions of `gefe-math` are ported from the `libm` crate, which is under the MIT license ([ADR-0009](../adr/0009-numerics.md)). Every carried file keeps its notice, `NOTICE` names the origin, and the license of each file is checked when it is taken in.
- **Residual risk.** `gefe-math` is the one crate whose license expression is not Apache-2.0 alone. The project's license does not change. The owner's rules name one license, so this is reported to the owner.
- **Related.** SR-09.

### R-35: The plan has no measured pace

- **Description.** The plan orders thirteen milestones and gives their relative sizes. It gives no dates: no code exists, and nobody has worked on this code base yet. The sizes are estimates, and the first milestone is among the largest.
- **Detection.** The end of each milestone: what was planned, what was delivered, and how long it took. The review of the plan at the end of each phase.
- **Mitigation.** Sizes in place of dates. Every milestone is whole, so the work can stop after any of them with something that runs. The first milestone is cut into units that are reviewed one by one ([ADR-0031](../adr/0031-milestones.md), [ADR-0035](../adr/0035-rfcs-handoffs-and-reviews.md)).
- **Residual risk.** The later milestones are planned on an architecture that the earlier ones may change. A date that someone derives from the sizes has no basis.
- **Related.** R-17, R-31.

### R-37: The gates run on a service that the project does not control

- **Description.** The full matrix of platforms exists only in the CI of the repository's host. Whoever can change a workflow, an action that it uses or the machine it runs on can make a failing change look as if it had passed. Nothing about the service was verified in stage S4: which machines it offers, what is installed on them, and what it costs. The owner is told what is known of both before authorizing its use.
- **Detection.** A gate that passes in CI and fails where a person runs the same script. The review of every change to a workflow, or to a script that a gate runs.
- **Mitigation.** Each gate is a script in the repository that runs anywhere, and a workflow only calls it. A workflow can read the repository and nothing more, holds no secret, publishes nothing, and uses actions of the host only, each pinned to a commit. The release review runs the gates again on the reference platform, on a machine of the project ([ADR-0033](../adr/0033-ci-and-gates.md), [ADR-0034](../adr/0034-releases-and-distribution.md)).
- **Residual risk.** The host itself. macOS and Windows are checked by the service alone, and they are supported platforms like Linux (decision D-09). A gate that runs after a push finds a fault, and does not keep it out.
- **Related.** Threat TH-49; R-11, R-26.
