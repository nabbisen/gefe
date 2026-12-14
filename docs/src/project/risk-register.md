# Risk Register

*Stage S1, initial investigation. Status: the first register. It is reviewed at every stage gate and at every release.*

The register lists what could make gefe fail its goals: as a product, as a design, and as a project. It differs from the [Threat Inventory](threat-inventory.md), which lists what can go wrong inside the running software. Several threats usually stand behind one product risk, and the entries name them.

The overview gives likelihood, impact and decision owner for each risk. The entries below it give description, detection, mitigation and residual risk.

Likelihood and impact are the architect's judgment **before** mitigation, on three levels: low, medium, high. They are judgments, not measurements. "Decision owner" names who has to decide when the risk needs a decision: the owner where scope, a significant risk or an outside action is involved, the architect otherwise.

## Overview

### Product risks

| ID | Risk | Likelihood | Impact | Decision owner |
|---|---|---|---|---|
| R-01 | Runaway evaluation | High | High | Owner (D-08), architect |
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

### What needs the owner first

- **R-01.** Decision D-08 accepts, or does not accept, that a user's own evaluator can hang a run.
- **R-17.** The scope is large. Stage S4 proposes milestones; the owner authorizes them.
- **R-05, R-07.** Two residual risks that no design removes. They are stated openly, for the owner to accept in stage S3.

Decided on 2026-12-14: D-03 sets what reproducibility means (R-02, R-21). D-01 and D-02 confirm the base that everything else stands on (R-23).

## Product risks

### R-01: Runaway evaluation

- **Description.** A candidate or a population takes unbounded time or memory: bloat, an evaluation that does not end, archives and histories that grow. The run hangs, or the host runs out of memory.
- **Detection.** Property tests of step budgets and size limits. Stress tests with candidates built to be as large and as slow as the limits allow. Memory measured over long runs.
- **Mitigation.** Evaluation bounded by construction (EVL-09). Size limits (GP-04). Bounded collections (ENG-20). A clock on the job (JOB-02). Every limit listed with the mechanism that holds it (SAF-21).
- **Residual risk.** A user-supplied evaluator can still hang or exhaust memory. Memory is bounded by counts and sizes, not capped by the operating system.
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
- **Residual risk.** A user's fitness function can return a value that is finite and wrong.
- **Related.** A3§2, C4.1; threats TH-04, TH-24, TH-31.

### R-05: Bad solutions pass

- **Description.** A candidate that exploits the fitness function, overfits the data or violates domain rules is reported as good, and adopted.
- **Detection.** Held-out data. Gates that report concrete violations. Views of behavior outside the training range. Human review.
- **Mitigation.** GRD-02, GRD-05, SR-05, VIS-13, REV-01.
- **Residual risk.** A gate checks only the rules that someone wrote down. No software removes this risk. It stays with the organization that adopts a candidate, and the user documentation says so (VER-12).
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
- **Detection.** Abuse cases per entry point, in the threat model of S3.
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
- **Mitigation.** Question Q-18 defines what an artifact may contain. TEL-05.
- **Residual risk.** Prediction curves and residuals reveal something of the data by their nature.
- **Related.** Architect's addition; threat TH-36.

## Design risks

### R-14: The core abstraction misses

- **Description.** The core traits turn out too abstract to use, with signatures nobody can read, or too narrow, shaped by vectors of genes or by trees, so that a later representation does not fit. Everything depends on them, and they are expensive to change once published.
- **Detection.** Before the traits are fixed, all four GP representations and two GA genotypes are sketched against them. In implementation, the second representation is the real test.
- **Mitigation.** Question Q-02, with those sketches. A small public surface. No publication before two representations run on the engine.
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

- **Description.** The baseline has 256 rows. Step 1 of the outline alone carries 81, because every cross-cutting foundation starts there: reproducibility, the fault model, limits, artifacts. Step 3 joins two unrelated bodies of work, three representations and governance. SRC-C adds a catalog of algorithms.
- **Detection.** Rows per milestone. Acceptance criteria per milestone.
- **Mitigation.** S4 splits the steps into milestones (Q-34). Backlog rows stay backlog until scheduled. Non-goals are stated.
- **Residual risk.** The first milestone stays the largest.
- **Related.** [Traceability Matrix](traceability.md), load per step.

### R-18: Performance without measurement

- **Description.** A design choice is argued by performance that nobody measured, or a target is set without a baseline. SRC-C argues for flat trees this way, and says so.
- **Detection.** Every performance claim in an ADR cites a benchmark in the repository.
- **Mitigation.** QLT-03; question Q-35. Where possible, a choice is made on other grounds: flat trees for stack safety.
- **Residual risk.** No numbers exist until the first implementation does.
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
- **Residual risk.** "The same" may have to be defined with a tolerance (Q-15).
- **Related.** A1§1 names the property; threat TH-37.

### R-21: The reproducibility promise is set wrongly

- **Description.** Too strict, and every numeric routine is frozen, speed is lost and each fix is a breaking change. Too loose, and results change with the thread count or the platform, and the third priority is not met.
- **Detection.** The cost of the portable path is measured on a prototype before the contract is published.
- **Mitigation.** One promise that holds by construction (D-03, option d, decided by the owner). It is published for a platform only when tests on that platform demonstrate it. A dependency that takes part in computing a result is pinned to an exact version, or its code is carried, because a compatible update can change a result ([Initial Investigation](investigation.md), check 11).
- **Residual risk.** Single math functions have been measured once ([Initial Investigation](investigation.md), check 9). The cost on a whole run is unknown until measured.
- **Related.** R-02.

### R-22: The GUI toolkit cannot meet the rules

- **Description.** The owner's GUI rules ask for several languages and for automation hooks, among them actions through the accessibility interface. Not every toolkit provides them. A toolkit chosen early may fail the rules late.
- **Detection.** A trial of the candidate toolkit against each rule, before commitment.
- **Mitigation.** D-10, option a. Artifacts are the only interface (VIS-09), so the viewer can be replaced. Headless reports come first (VIS-10).
- **Residual risk.** Interactive review arrives last.
- **Related.** The owner's GUI rules (RULES-U).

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
- **Mitigation.** CI is designed in S4 (Q-36) and exists before the first code milestone is accepted. Setting it up uses an outside service and needs the owner's authorization. Until then, the checks run by hand are listed in the [Initial Investigation](investigation.md).
- **Residual risk.** None once CI exists.
- **Related.** VER-15, CON-18.

### R-27: Documents drift from each other

- **Description.** Requirements, matrix, decisions, roadmap and ADRs refer to each other by identifier, and later RFCs and handoffs will too. The requirements page and the matrix repeat 298 identifiers and titles. Edits by hand will make them disagree.
- **Detection.** A consistency check over identifiers and links. It was run for this stage.
- **Mitigation.** The check becomes part of CI (Q-36). S4 considers whether requirement records should be kept as data and the pages generated.
- **Residual risk.** Meanings can drift even where identifiers match.
- **Related.** CON-16.

### R-28: Tests give false confidence

- **Description.** Property tests pass because their generators never produce the hard cases. Determinism tests pass on the one platform they ran on. A green result is read as "safe".
- **Detection.** Generator output is measured (VER-20). Mutation testing of the test suite is evaluated (VER-21).
- **Mitigation.** The limits of testing are stated (VER-02, VER-12). Tests are derived from the design, not from the code (PRN-06).
- **Residual risk.** What VER-12 lists: termination for every input, rare combinations, timing, domain validity.
- **Related.** A1§2.

### R-29: Licenses of third-party material

- **Description.** Benchmark data sets, sample data and algorithms ported from other libraries carry their own licenses. Bundling or porting without a check can conflict with Apache-2.0 or with a duty of attribution.
- **Detection.** A recorded license check for each data set and each ported algorithm. An automated license check of dependencies.
- **Mitigation.** Questions Q-33 and Q-35. Generated sample data is preferred (CLI-04). Algorithms are written from published descriptions, not from another library's code.
- **Residual risk.** Low.
- **Related.** SR-09.
