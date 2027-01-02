# Requirements Traceability Matrix

*Established in stage S1, the initial investigation. The matrix covers all 317 rows of the [Requirements](requirements.md) page, with the same identifiers and titles.*

The matrix traces in two directions. Forward: from each requirement to its sources, to the stage that designs it, to the ADRs that design it, to the decisions it depends on, to the milestone that first meets it, and to the way it is verified. Backward: from each section of each source to the requirements taken from it, so that nothing in the sources is dropped without a record.

The ADR column was added in stage S2, and stage S3 filled it for the rows it designs. Stage S4 put the milestone of the [Implementation Plan](implementation-plan.md) in the place of the step of the first outline. The Tests column was added with the first milestone, and is filled from the tests themselves as they are written.

## How to read the matrix

| Column | Meaning |
|---|---|
| Sources | Citation keys, defined in the [Project Inventory](inventory.md#citation-keys). "from X" marks an addition by the architect that is derived from X. "S0 §n" is section n of the [Source Materials Review](source-materials.md). "—" marks an addition with no source |
| Design | The startup stage that designs or settles the requirement: S2 architecture, S3 security and quality, S4 planning. "Later" is a row whose design waits for a decision that follows the startup: the viewer (D-10, Q-40) or a listener (Q-41). "—" is a standing rule that applies everywhere |
| ADR | The [architecture decision records](../adr/README.md) that design the requirement. The column is taken from the "Requirements" line of each record. "—" means that no record names the row yet: its stage has not designed it, or it is a standing rule or a backlog row |
| Decisions | The owner decisions (D) and design questions (Q) in [Open Decisions](open-decisions.md) that the requirement depends on |
| Milestone | The milestone of the [Implementation Plan](implementation-plan.md) that first meets the requirement. "M3+" means from M3 on, growing with later milestones. "L" means later than the thirteen milestones: a backlog row, or a row that waits for a decision. "—" means not tied to a milestone: a standing rule, or a row that is not adopted as it stands |
| Verify | How the requirement is verified; see the codes below. "—" means there is nothing to verify until the row's status is settled |
| Tests | How many tests name the row in a trace line. [Traced Tests](traced-tests.md) lists them, and says what a trace line is. "—" means that no test names the row |

The owner authorized the plan with decision D-13 on 2026-12-15, and confirmed its cut into phases. A row moves only together with the plan.

| Code | Verified by |
|---|---|
| PBT | Property-based test |
| DET | Deterministic test: unit, scenario or golden file |
| REG | Regression test on a problem with a known result |
| SMK | Smoke test |
| STR | Stress test |
| FUZ | Fuzzing |
| BEN | Benchmark |
| STA | Static check: compiler, lints, dependency and feature checks |
| INS | Inspection: design or code review |
| DOC | Documentation review |
| DEM | Demonstration with recorded evidence |

## Forward: from requirement to source, design and verification

### PRN: Principles

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| PRN-01 | Design quality | RULES-G | — | [0045](../adr/0045-first-parent-of-a-variation.md) | — | — | INS | — |
| PRN-02 | No confusion | RULES-G | — | [0003](../adr/0003-vocabulary.md), [0044](../adr/0044-a-search-that-ends.md), [0045](../adr/0045-first-parent-of-a-variation.md) | D-05 | — | INS | — |
| PRN-03 | Design first | RULES-G, T0, TP | — | — | — | — | INS | — |
| PRN-04 | Data structures first | RULES-G | S2 | [0004](../adr/0004-core-abstraction.md) | — | — | INS | — |
| PRN-05 | Balance | RULES-G | S2 | [0004](../adr/0004-core-abstraction.md) | — | — | INS | — |
| PRN-06 | Tests follow the design | RULES-G | S3 | [0028](../adr/0028-testing-strategy.md) | — | — | INS | — |
| PRN-07 | Less is more | RULES-G | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | — | — | INS | — |
| PRN-08 | Priorities | T0 | — | — | D-05 | — | INS | — |
| PRN-09 | Critical evaluation | T0 | — | — | — | — | INS | — |
| PRN-10 | General purpose | T0, TP | — | [0014](../adr/0014-symbolic-regression.md) | — | — | INS | — |
| PRN-11 | Lightweight core | T2 | S2 | [0002](../adr/0002-workspace-layout.md) | Q-07 | M1 | STA, INS | — |
| PRN-12 | No over-engineering | T4 | S4 | [0031](../adr/0031-milestones.md), [0052](../adr/0052-the-schedule-past-the-viewer.md) | Q-34 | — | INS | — |
| PRN-13 | Simple structure | RULES-G | — | [0002](../adr/0002-workspace-layout.md) | — | — | INS | — |
| PRN-14 | Quality attributes | T0 | — | — | — | — | INS | — |
| PRN-15 | Order of safety work | A3§4 | S3 | [0021](../adr/0021-trust-boundaries.md), [0031](../adr/0031-milestones.md), [0052](../adr/0052-the-schedule-past-the-viewer.md) | Q-34 | — | INS | — |
| PRN-16 | Data is the boundary | A8§2, A8§4 | S2 | [0002](../adr/0002-workspace-layout.md), [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | — | INS | — |
| PRN-17 | Start small, split later | A2§6, C1.2 | S2 | [0002](../adr/0002-workspace-layout.md) | Q-07 | — | INS | — |

### CON: Constraints

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| CON-01 | Language | RULES-R | — | — | — | M1 | STA | — |
| CON-02 | Module style | RULES-R | — | — | — | M1 | STA | — |
| CON-03 | Test layout | RULES-R | — | — | — | M1 | INS | — |
| CON-04 | License | RULES-G | — | [0030](../adr/0030-supply-chain.md) | — | — | INS | — |
| CON-05 | Language of documents | RULES-G | — | — | — | — | DOC | — |
| CON-06 | Documentation layout | RULES-G | — | — | — | — | DOC | — |
| CON-07 | Planning records | RULES-G, RFC-000 | — | [0035](../adr/0035-rfcs-handoffs-and-reviews.md) | — | — | INS | — |
| CON-08 | Release tags | RULES-R, ROLES | — | [0034](../adr/0034-releases-and-distribution.md), [0052](../adr/0052-the-schedule-past-the-viewer.md) | — | — | INS | — |
| CON-09 | No irreversible external action | T0, TP | — | [0034](../adr/0034-releases-and-distribution.md), [0052](../adr/0052-the-schedule-past-the-viewer.md) | — | — | INS | — |
| CON-10 | Startup gate | T0, TP | — | — | — | — | INS | — |
| CON-11 | Decisions on record | T0, T2, A2q | S2 | — | — | — | INS | — |
| CON-12 | Evidence | T6, TP, ROLES | — | [0028](../adr/0028-testing-strategy.md), [0035](../adr/0035-rfcs-handoffs-and-reviews.md), [0041](../adr/0041-architect-builds-the-foundation.md) | — | — | INS | — |
| CON-13 | Whole snapshots | T5, T8, TP | — | [0031](../adr/0031-milestones.md), [0035](../adr/0035-rfcs-handoffs-and-reviews.md), [0038](../adr/0038-residual-risk-ledger.md), [0052](../adr/0052-the-schedule-past-the-viewer.md) | — | — | INS | — |
| CON-14 | No silent change | T5 | — | [0035](../adr/0035-rfcs-handoffs-and-reviews.md), [0041](../adr/0041-architect-builds-the-foundation.md) | — | — | INS | — |
| CON-15 | Release duties | RULES-G | S4 | [0034](../adr/0034-releases-and-distribution.md) | Q-37 | — | INS | — |
| CON-16 | Traceability | ROLES | — | [0031](../adr/0031-milestones.md), [0035](../adr/0035-rfcs-handoffs-and-reviews.md), [0041](../adr/0041-architect-builds-the-foundation.md) | — | — | INS | — |
| CON-17 | Release content | T6 | S4 | [0034](../adr/0034-releases-and-distribution.md), [0038](../adr/0038-residual-risk-ledger.md) | Q-37 | — | DOC, INS | — |
| CON-18 | Where tests run | RULES-R | S4 | [0033](../adr/0033-ci-and-gates.md), [0046](../adr/0046-what-starts-a-gate.md) | Q-36 | — | INS | — |

### ARC: Architecture

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| ARC-01 | Defined areas | T2 | S2 | [0002](../adr/0002-workspace-layout.md) | Q-07 | — | INS | — |
| ARC-02 | Core definitions | T2 | S2 | [0002](../adr/0002-workspace-layout.md), [0004](../adr/0004-core-abstraction.md) | Q-02, Q-07 | — | INS | — |
| ARC-03 | Pure core | A2§1, A7§1, A8§2 | S2 | [0002](../adr/0002-workspace-layout.md) | Q-07 | M1 | STA, INS | — |
| ARC-04 | One-way dependencies | A8§4, B4, C3.1 | S2 | [0002](../adr/0002-workspace-layout.md) | Q-07 | M1+ | STA | 19 |
| ARC-05 | One engine, many representations | A2§2, B1, B2, B4, C3.2 | S2 | [0002](../adr/0002-workspace-layout.md), [0004](../adr/0004-core-abstraction.md) | Q-02 | M1+ | DET, INS | 3 |
| ARC-06 | Not too fine | B2, C1.2 | S2 | [0002](../adr/0002-workspace-layout.md) | Q-07 | — | INS | — |
| ARC-07 | Opt-in weight | A4§2, B2 | S2 | [0015](../adr/0015-parallel-evaluation.md), [0018](../adr/0018-dependencies-and-features.md) | Q-07 | M3 | STA | — |
| ARC-08 | Additive features | C1.2, C3.3 | S2 | [0015](../adr/0015-parallel-evaluation.md), [0018](../adr/0018-dependencies-and-features.md) | Q-07 | M3 | STA | — |
| ARC-09 | Only needed dependencies | A7§3 | S2 | [0002](../adr/0002-workspace-layout.md), [0018](../adr/0018-dependencies-and-features.md) | Q-07, Q-20 | M3+ | STA | — |
| ARC-10 | Independent representations | C3.1 | S2 | [0002](../adr/0002-workspace-layout.md), [0012](../adr/0012-linear-grammar-graph-gp.md) | Q-07 | M5 | STA | — |
| ARC-11 | Facade crate | C1.2, C3.1 | S2 | [0002](../adr/0002-workspace-layout.md), [0018](../adr/0018-dependencies-and-features.md) | Q-07 | M2 | INS | 2 |

### ENG: Evolutionary engine

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| ENG-01 | Shared engine | T2 | S2 | [0002](../adr/0002-workspace-layout.md) | Q-02 | M1+ | INS | 1 |
| ENG-02 | Several strategies | T0 | S2 | [0005](../adr/0005-engine-control.md) | Q-06 | M1+ | INS | 6 |
| ENG-03 | Generation loop | A2§1, A2§2, B4, B5 | S2 | [0004](../adr/0004-core-abstraction.md), [0005](../adr/0005-engine-control.md), [0045](../adr/0045-first-parent-of-a-variation.md) | Q-06 | M1 | DET, PBT | 8 |
| ENG-04 | Representation-agnostic | A2§2, B4, C3.1 | S2 | [0002](../adr/0002-workspace-layout.md), [0004](../adr/0004-core-abstraction.md), [0045](../adr/0045-first-parent-of-a-variation.md) | Q-02 | M1 | STA, INS | 1 |
| ENG-05 | Stepwise execution | A2§3, B5, C3.2, C4.1 | S2 | [0005](../adr/0005-engine-control.md) | Q-06 | M1 | DET | 5 |
| ENG-06 | Generational and steady-state | B5 | S2 | [0005](../adr/0005-engine-control.md) | Q-06 | M1 | DET | 1 |
| ENG-07 | Stop conditions | A3§3, A5§1, C2.3 | S2 | [0005](../adr/0005-engine-control.md), [0044](../adr/0044-a-search-that-ends.md) | Q-06 | M1+ | DET, PBT | 23 |
| ENG-08 | Stop reason | A1§1, A5§2, A5§4, C4.5 | S2 | [0005](../adr/0005-engine-control.md), [0044](../adr/0044-a-search-that-ends.md) | Q-06 | M1+ | DET | 9 |
| ENG-09 | Elitism invariant | A1§1 | S2 | [0005](../adr/0005-engine-control.md), [0007](../adr/0007-fitness-and-ordering.md) | Q-04 | M1 | PBT | 4 |
| ENG-10 | Direction | C4.1 | S2 | [0007](../adr/0007-fitness-and-ordering.md) | Q-04 | M1 | DET, PBT | 7 |
| ENG-11 | Valid fitness | A3§3, C4.1 | S2 | [0007](../adr/0007-fitness-and-ordering.md) | Q-04 | M1 | PBT | 16 |
| ENG-12 | Invalid individuals | A1§1, A3§3, A5§3 | S2 | [0008](../adr/0008-faults-and-errors.md) | Q-05 | M1 | PBT, DET | 10 |
| ENG-13 | Several objectives | T7, A8§1, B4, C4.1 | S2 | [0007](../adr/0007-fitness-and-ordering.md), [0014](../adr/0014-symbolic-regression.md) | Q-04, Q-14 | M5 | PBT, DET | — |
| ENG-14 | Typed errors | C4.1 | S2 | [0008](../adr/0008-faults-and-errors.md) | Q-05 | M1+ | INS, DET | 50 |
| ENG-15 | Configuration checked first | A3§3, C4.1 | S2 | [0005](../adr/0005-engine-control.md), [0008](../adr/0008-faults-and-errors.md) | Q-05 | M1+ | PBT, DET | 43 |
| ENG-16 | Cooperative cancellation | A1§1, A3§3, B5, C2.3, C4.5 | S2 | [0005](../adr/0005-engine-control.md), [0019](../adr/0019-entry-points-and-jobs.md) | Q-06 | M2 | PBT, STR | — |
| ENG-17 | Parallel evaluation | A2§3, A4§2, B3, C3.3 | S2 | [0015](../adr/0015-parallel-evaluation.md) | Q-16 | M2 | DET, STR | — |
| ENG-18 | Checkpoint and resume | A2§3, B13, C2.3, C4.5 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-19 | L | DET | — |
| ENG-19 | Allocation discipline | C2.4 (NFR-PERF-01, NFR-PERF-02), C3.3, C4.2 | S4 | — | Q-35 | L | BEN | — |
| ENG-20 | Bounded growth | — | S2 | [0005](../adr/0005-engine-control.md), [0016](../adr/0016-observation-and-telemetry.md), [0022](../adr/0022-limits.md) | Q-25 | M1+ | STR, INS | 1 |

### GA: Genetic algorithms

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| GA-01 | GA foundation first | T0, T4 | S4 | [0031](../adr/0031-milestones.md) | Q-34 | M1 | REG | 6 |
| GA-02 | First slice | B10, B11 | S4 | [0031](../adr/0031-milestones.md) | Q-12, Q-34 | M1 | REG, PBT | 5 |
| GA-03 | Standard genotypes | C2.1 (FR-GA-01), C4.2 | S2 | [0013](../adr/0013-ga-genotypes-and-operators.md), [0031](../adr/0031-milestones.md) | D-13, Q-12 | M1+ | PBT | 7 |
| GA-04 | Domain mapping | C2.1 (FR-GA-02), C3.2 | S2 | [0004](../adr/0004-core-abstraction.md), [0013](../adr/0013-ga-genotypes-and-operators.md) | Q-02 | M2 | PBT | — |
| GA-05 | Operator compatibility | C2.1 (FR-GA-03), C3.3 | S2 | [0013](../adr/0013-ga-genotypes-and-operators.md) | Q-12 | M2 | STA | — |
| GA-06 | Selection and survival | A2§3, C2.1 (FR-GA-04) | S4 | [0031](../adr/0031-milestones.md) | D-13, Q-12, Q-34 | M1 | PBT, DET | 7 |
| GA-07 | Mutation modes | C2.1 (FR-GA-05) | S4 | — | Q-34 | L | PBT | — |
| GA-08 | Other search engines | C2.1 (FR-GA-06), C4.2 | S4 | — | Q-06, Q-34 | L | REG | — |
| GA-09 | Multi-objective engines | C2.1 (FR-GA-07) | S4 | — | Q-34 | L | REG | — |
| GA-10 | Population resets | C2.1 (FR-GA-08) | S4 | — | Q-34 | L | DET | — |

### GP: Genetic programming

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| GP-01 | Four representations | T2, TP | S2 | [0012](../adr/0012-linear-grammar-graph-gp.md) | Q-08, Q-09, Q-10, Q-11 | M5+ | INS | — |
| GP-02 | Order | T4 | S4 | [0031](../adr/0031-milestones.md) | Q-34 | — | INS | — |
| GP-03 | Closure | A1§1, B2, C2.2 (FR-GP-02, FR-GP-03) | S2 | [0011](../adr/0011-tree-gp.md) | Q-08 | M5+ | PBT | — |
| GP-04 | Bloat control | A3§3, B4, C2.2 (FR-GP-03), C1.5 (RSK-04) | S2 | [0011](../adr/0011-tree-gp.md), [0014](../adr/0014-symbolic-regression.md), [0022](../adr/0022-limits.md) | Q-08, Q-25 | M5 | PBT | — |
| GP-05 | Safe mapping | A1§1 | S2 | [0004](../adr/0004-core-abstraction.md), [0008](../adr/0008-faults-and-errors.md) | Q-02 | M1+ | PBT | 2 |
| GP-06 | Round trip | A1§1 | S2 | [0010](../adr/0010-expression-language.md), [0017](../adr/0017-artifacts-and-persistence.md) | Q-19 | M4+ | PBT | — |
| GP-07 | Checkable invariants | B2 | S2 | [0011](../adr/0011-tree-gp.md) | Q-02 | M1+ | PBT | 2 |
| GP-08 | Tree GP | A2§2, B4, B11 | S2 | [0011](../adr/0011-tree-gp.md) | Q-08 | M5 | PBT, REG | — |
| GP-09 | Tree operators | C2.2 (FR-GP-03) | S4 | [0031](../adr/0031-milestones.md) | Q-08 | M5 | PBT | — |
| GP-10 | Primitive sets | C2.2 (FR-GP-01) | S2 | [0010](../adr/0010-expression-language.md), [0011](../adr/0011-tree-gp.md) | Q-08, Q-13 | M4+ | PBT | — |
| GP-11 | Strong typing | A1§1, C1.4, C2.2 (FR-GP-02), C4.3 | S2 | [0011](../adr/0011-tree-gp.md) | Q-08 | L | PBT | — |
| GP-12 | Flat trees | C2.4 (NFR-PERF-01), C4.3 | S2 | [0011](../adr/0011-tree-gp.md) | Q-08 | M5 | BEN, PBT | — |
| GP-13 | Linear GP | A2§2, B4, B11 | S2 | [0012](../adr/0012-linear-grammar-graph-gp.md) | Q-09 | M7 | PBT | — |
| GP-14 | VM safety | A1§1, A3§2 | S2 | [0012](../adr/0012-linear-grammar-graph-gp.md) | Q-09, Q-13 | M7 | PBT | — |
| GP-15 | Grammar GP | A1§1, A2§2, B4, B11 | S2 | [0012](../adr/0012-linear-grammar-graph-gp.md) | Q-10 | M7 | PBT | — |
| GP-16 | Grammar input | B4, B6, B12 | S2 | [0012](../adr/0012-linear-grammar-graph-gp.md) | Q-10 | M7 | PBT, FUZ | — |
| GP-17 | Graph GP | T2, A2§2, B4 | S2 | [0012](../adr/0012-linear-grammar-graph-gp.md) | Q-11 | M7 | PBT | — |
| GP-18 | Cartesian GP | C2.2 (FR-GP-04, FR-GP-05), C4.4 | S2 | [0012](../adr/0012-linear-grammar-graph-gp.md) | Q-11 | L | PBT, REG | — |
| GP-19 | CGP extensions | C2.2 (FR-GP-06, FR-GP-07), C4.4 | S4 | — | Q-11 | L | PBT | — |
| GP-20 | Graph library and neural architectures | B4, B11 | S2 | [0012](../adr/0012-linear-grammar-graph-gp.md) | Q-11, Q-20 | — | — | — |
| GP-21 | No candidate-deep recursion | S0 §5 | S2 | [0010](../adr/0010-expression-language.md), [0011](../adr/0011-tree-gp.md), [0029](../adr/0029-code-policies.md) | Q-08 | M4+ | PBT, STR | — |

### EVL: Evaluation

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| EVL-01 | Defined everywhere | A1§1, A3§3, B6 | S2 | [0009](../adr/0009-numerics.md), [0010](../adr/0010-expression-language.md) | Q-13 | M4 | PBT | — |
| EVL-02 | Step budget | A1§1, A3§3 | S3 | [0010](../adr/0010-expression-language.md), [0022](../adr/0022-limits.md) | Q-13, Q-25 | M4 | PBT | — |
| EVL-03 | Time limit per evaluation | A3§3, A5§3, B6 | S3 | [0022](../adr/0022-limits.md) | Q-25 | — | — | — |
| EVL-04 | Pure evaluators | A3§3, B2 | S3 | [0021](../adr/0021-trust-boundaries.md), [0037](../adr/0037-evaluator-checks-and-isolation.md) | D-08 | M4 | INS | — |
| EVL-05 | Deterministic fitness | B3 | S2 | [0009](../adr/0009-numerics.md), [0037](../adr/0037-evaluator-checks-and-isolation.md) | Q-13 | M1+ | PBT | 2 |
| EVL-06 | Isolation of foreign evaluators | A3§3, B3, B6, B12 | S3 | [0021](../adr/0021-trust-boundaries.md), [0037](../adr/0037-evaluator-checks-and-isolation.md), [0050](../adr/0050-room-for-isolated-evaluation.md), [0051](../adr/0051-an-evaluation-that-was-ended.md) | D-08, Q-25, Q-45, Q-46 | M12 | — | — |
| EVL-07 | User fitness functions | B8, C4.1 | S2 | [0004](../adr/0004-core-abstraction.md), [0013](../adr/0013-ga-genotypes-and-operators.md), [0037](../adr/0037-evaluator-checks-and-isolation.md), [0047](../adr/0047-the-check-sample.md) | Q-02 | M1 | DET | 5 |
| EVL-08 | Common metrics | A5§3, B4, B11 | S4 | [0031](../adr/0031-milestones.md) | Q-14 | M5 | DET | — |
| EVL-09 | Bounded by construction | S0 §6 | S2 | [0010](../adr/0010-expression-language.md), [0022](../adr/0022-limits.md) | Q-13, Q-25 | M4 | PBT | — |
| EVL-10 | Stated answers | — | S4 | [0037](../adr/0037-evaluator-checks-and-isolation.md), [0047](../adr/0047-the-check-sample.md), [0048](../adr/0048-what-the-checks-do-not-find.md) | D-08 | M2 | DET | — |
| EVL-11 | Asked twice | — | S4 | [0037](../adr/0037-evaluator-checks-and-isolation.md), [0047](../adr/0047-the-check-sample.md), [0048](../adr/0048-what-the-checks-do-not-find.md) | D-08, Q-47 | M2 | DET, PBT | 1 |

### SR: Symbolic regression

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| SR-01 | Symbolic regression | T0, T4 | S2 | [0014](../adr/0014-symbolic-regression.md) | Q-14 | M5 | REG | — |
| SR-02 | Data input | A5§1, A5§2 | S2 | [0020](../adr/0020-data-input.md) | Q-23 | M5+ | DET, PBT | — |
| SR-03 | Several candidates | A4§3, A5§4, A8§1 | S2 | [0014](../adr/0014-symbolic-regression.md) | Q-14 | M5 | DET | — |
| SR-04 | Candidate record | A4§3, A5§3 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M5+ | DET | — |
| SR-05 | Held-out data | A3§3, A5§3, A9§1, A10§2 | S2 | [0014](../adr/0014-symbolic-regression.md) | Q-14 | M5 | DET | — |
| SR-06 | Simplification | A2§2, A8§1, A9§1, B4 | S2 | [0010](../adr/0010-expression-language.md) | Q-15 | M4 | PBT | — |
| SR-07 | Meaning preserved | A1§1 | S2 | [0010](../adr/0010-expression-language.md) | Q-15 | M4 | PBT | — |
| SR-08 | Complexity limit | A5§2, A5§3 | S2 | [0014](../adr/0014-symbolic-regression.md) | Q-14 | M5 | PBT | — |
| SR-09 | Benchmark sets | C1.4, C2.5 | S4 | [0032](../adr/0032-measurement-and-allowances.md) | D-13, Q-35 | M5+ | REG | — |
| SR-10 | Reproducible split | — | S2 | [0014](../adr/0014-symbolic-regression.md) | Q-14 | M5 | DET | — |
| SR-11 | One definition | — | S2 | [0010](../adr/0010-expression-language.md), [0024](../adr/0024-validation-gates.md) | Q-15 | M4+ | PBT, INS | — |

### GRD: Guardrails and validation

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| GRD-01 | Guardrails | A2§1, A7§1 | S3 | [0022](../adr/0022-limits.md) | Q-25 | M4+ | PBT | — |
| GRD-02 | Gate kinds | A2§4, A3§3, A5§3, A9§1, A11§1 | S3 | [0024](../adr/0024-validation-gates.md) | Q-27 | M3+ | PBT, DET | — |
| GRD-03 | Gate reports | A9§1 | S3 | [0024](../adr/0024-validation-gates.md) | Q-27 | M3+ | DET | — |
| GRD-04 | Results per candidate | A3§4, A5§3 | S2 | [0017](../adr/0017-artifacts-and-persistence.md), [0024](../adr/0024-validation-gates.md), [0049](../adr/0049-the-validation-record-outside-a-job.md) | Q-18, Q-44 | M3+ | DET | — |
| GRD-05 | Mandatory gates | T3, A6§2, A7§2 | S3 | [0024](../adr/0024-validation-gates.md), [0049](../adr/0049-the-validation-record-outside-a-job.md) | Q-27 | M8 | DET, INS | — |
| GRD-06 | Guardrails in the result | A5§3, A5§4 | S2 | [0017](../adr/0017-artifacts-and-persistence.md), [0022](../adr/0022-limits.md) | Q-18 | M3+ | DET | — |
| GRD-07 | Declared domain | — | S3 | [0023](../adr/0023-policy.md), [0024](../adr/0024-validation-gates.md) | Q-27, Q-30 | M6+ | PBT, DET | — |
| GRD-08 | Held-out rows from the policy | — | S3 | [0023](../adr/0023-policy.md), [0024](../adr/0024-validation-gates.md) | Q-26, Q-27 | M8 | PBT, DET | — |

### JOB: Job execution

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| JOB-01 | Job states | A2§1, A3§4, A7§1 | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | Q-22 | M9 | PBT | — |
| JOB-02 | Time limit and cancellation | A1§1, A3§3, B6 | S2 | [0019](../adr/0019-entry-points-and-jobs.md), [0022](../adr/0022-limits.md) | Q-22, Q-25 | M2+ | PBT, STR | — |
| JOB-03 | Parameter limits | A3§3, A7§2 | S3 | [0022](../adr/0022-limits.md), [0023](../adr/0023-policy.md) | Q-25 | M8 | PBT | — |
| JOB-04 | Policy and request | A3§3, A7§2 | S3 | [0023](../adr/0023-policy.md) | Q-26, Q-43 | M8 | PBT | — |
| JOB-05 | No relaxation field | T3, A6§2, A7§2 | S3 | [0023](../adr/0023-policy.md) | Q-26 | M8 | STA, INS | — |
| JOB-06 | Validated requests | A3§3, A7§4 | S3 | [0023](../adr/0023-policy.md) | Q-22 | M8 | PBT, FUZ | — |
| JOB-07 | Job records | A7§1, A7§4 | S2 | [0019](../adr/0019-entry-points-and-jobs.md), [0026](../adr/0026-audit-integrity.md) | Q-18, Q-22 | M9 | DET | — |
| JOB-08 | Worker isolation | A2§1, A3§3 | S3 | [0021](../adr/0021-trust-boundaries.md), [0037](../adr/0037-evaluator-checks-and-isolation.md), [0050](../adr/0050-room-for-isolated-evaluation.md), [0051](../adr/0051-an-evaluation-that-was-ended.md) | D-08, Q-22, Q-45, Q-46 | M12 | — | — |
| JOB-09 | Consistent after interruption | from A3§2 | S3 | [0026](../adr/0026-audit-integrity.md) | Q-22 | M9 | DET, STR | — |
| JOB-10 | Policy identity | — | S3 | [0023](../adr/0023-policy.md) | Q-26 | M8+ | DET, PBT | — |
| JOB-11 | No defaults in governed files | — | S3 | [0023](../adr/0023-policy.md) | Q-26 | M8 | PBT, DET | — |

### REP: Reproducibility

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| REP-01 | Reproducibility | T0, T3, T6 | S2 | [0006](../adr/0006-random-numbers.md), [0017](../adr/0017-artifacts-and-persistence.md) | D-03 | M1+ | DET | 8 |
| REP-02 | Same seed, same run | A1§1 | S2 | [0006](../adr/0006-random-numbers.md) | D-03 | M1 | DET, PBT | 15 |
| REP-03 | Explicit generator | B5, C1.3 | S2 | [0006](../adr/0006-random-numbers.md), [0043](../adr/0043-root-keys-and-purposes.md), [0047](../adr/0047-the-check-sample.md) | Q-03 | M1 | STA, INS | 12 |
| REP-04 | No ambient generator | C1.3, C1.5 (RSK-05), C3.3 | S2 | [0006](../adr/0006-random-numbers.md) | Q-03 | M1 | STA | 2 |
| REP-05 | Seed always known | A3§3, A4§1, A5§1 | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | Q-21 | M3 | DET | — |
| REP-06 | Parallel determinism | C2.4 (NFR-DET-01), C3.3 | S2 | [0015](../adr/0015-parallel-evaluation.md) | Q-16 | M2 | DET | 1 |
| REP-07 | Run record | A3§3, A9§1, A10§2, B7 | S2 | [0017](../adr/0017-artifacts-and-persistence.md), [0049](../adr/0049-the-validation-record-outside-a-job.md) | Q-18 | M3 | DET | — |
| REP-08 | Seeded standard generators | B3, B5, C2.4 (NFR-DET-01) | S2 | [0006](../adr/0006-random-numbers.md) | Q-03 | — | — | — |
| REP-09 | Reproducibility promise | S0 §5 | S2 | [0017](../adr/0017-artifacts-and-persistence.md), [0034](../adr/0034-releases-and-distribution.md), [0050](../adr/0050-room-for-isolated-evaluation.md), [0051](../adr/0051-an-evaluation-that-was-ended.md), [0052](../adr/0052-the-schedule-past-the-viewer.md) | D-03 | M1+ | DOC, DET | 8 |
| REP-10 | Named, portable generator | S0 §6 | S2 | [0006](../adr/0006-random-numbers.md), [0042](../adr/0042-reference-of-the-generator.md), [0043](../adr/0043-root-keys-and-purposes.md), [0047](../adr/0047-the-check-sample.md) | Q-03 | M1+ | DET | 35 |
| REP-11 | Streams per logical unit | S0 §6 | S2 | [0006](../adr/0006-random-numbers.md), [0015](../adr/0015-parallel-evaluation.md), [0043](../adr/0043-root-keys-and-purposes.md) | Q-03, Q-16 | M1 | DET | 11 |
| REP-12 | Count-based replay | S0 §6 | S2 | [0005](../adr/0005-engine-control.md) | Q-06 | M2 | DET | — |
| REP-13 | No hidden inputs | — | S2 | [0006](../adr/0006-random-numbers.md), [0007](../adr/0007-fitness-and-ordering.md), [0009](../adr/0009-numerics.md), [0029](../adr/0029-code-policies.md) | Q-03 | M1+ | DET, INS | 1 |
| REP-14 | Math functions in software | S0 §5 | S2 | [0009](../adr/0009-numerics.md), [0040](../adr/0040-nan-results.md) | D-03, Q-13 | M1+ | DET | 24 |
| REP-15 | Floating-point environment | — | S3 | [0029](../adr/0029-code-policies.md) | D-03, Q-32 | M1+ | DET | 7 |
| REP-16 | Versions and results | — | S4 | [0034](../adr/0034-releases-and-distribution.md) | D-03, D-13, Q-37 | M3 | DET, DOC | — |

### TEL: Telemetry

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| TEL-01 | Generation statistics | T7, A2§1, A8§1, B7 | S2 | [0016](../adr/0016-observation-and-telemetry.md) | Q-17 | M1 | DET | 3 |
| TEL-02 | Run metrics | B7 | S2 | [0016](../adr/0016-observation-and-telemetry.md) | Q-17 | M2 | DET | — |
| TEL-03 | Hooks | A2§2, C2.3, C3.3 | S2 | [0016](../adr/0016-observation-and-telemetry.md) | Q-17 | M2 | DET | — |
| TEL-04 | Silent libraries | C1.3 | S2 | [0016](../adr/0016-observation-and-telemetry.md) | Q-17 | M1+ | INS | 1 |
| TEL-05 | Logging | B9 | S2 | [0016](../adr/0016-observation-and-telemetry.md) | Q-17, Q-18, Q-20 | M3 | INS | — |
| TEL-06 | Telemetry backends | B7, B11, C1.3, C3.3 | S4 | — | Q-17, Q-20 | L | — | — |
| TEL-07 | Provenance | A2§1, A9§1 | S2 | [0016](../adr/0016-observation-and-telemetry.md) | Q-18 | M3+ | DET | — |
| TEL-08 | Cost of observation | C2.4 (NFR-PERF-03), C3.3 | S2 | [0016](../adr/0016-observation-and-telemetry.md), [0032](../adr/0032-measurement-and-allowances.md) | Q-17, Q-35 | M2 | BEN | — |

### ART: Artifacts and output

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| ART-01 | Structured results | A5§3 | S2 | [0017](../adr/0017-artifacts-and-persistence.md), [0049](../adr/0049-the-validation-record-outside-a-job.md) | Q-18 | M3+ | DET | — |
| ART-02 | Two forms | A5§3, A8§3, B2, B7 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M3 | DET | — |
| ART-03 | Formats | A5§3, A8§2, B7 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M3+ | DET | — |
| ART-04 | Schema as contract | A8§2 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M3+ | DET, INS | — |
| ART-05 | Data for views | A8§2 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M3+ | DET | — |
| ART-06 | Nothing hidden | A5§4 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M3 | DET | — |
| ART-07 | Identity by hash | A10§2 | S2 | [0017](../adr/0017-artifacts-and-persistence.md), [0026](../adr/0026-audit-integrity.md) | Q-18, Q-29 | M3+ | DET | — |
| ART-08 | Write once | A3§3 | S3 | [0026](../adr/0026-audit-integrity.md) | Q-29 | M3+ | DET | — |
| ART-09 | Standard packaging | A2§4 | S2 | [0017](../adr/0017-artifacts-and-persistence.md), [0027](../adr/0027-handoff.md) | Q-18, Q-30 | M9+ | DET | — |
| ART-10 | Format rules | S0 §5 | S2 | [0017](../adr/0017-artifacts-and-persistence.md), [0049](../adr/0049-the-validation-record-outside-a-job.md), [0050](../adr/0050-room-for-isolated-evaluation.md), [0051](../adr/0051-an-evaluation-that-was-ended.md) | Q-18 | M3 | DET, PBT | — |
| ART-11 | Stable machine output | — | S2 | [0003](../adr/0003-vocabulary.md), [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M3 | DET | — |
| ART-12 | No data in artifacts | — | S3 | [0024](../adr/0024-validation-gates.md), [0027](../adr/0027-handoff.md) | Q-18, Q-27 | M3+ | PBT, INS | — |
| ART-13 | Readable by its own reader | — | S3 | [0022](../adr/0022-limits.md) | Q-18, Q-25 | M3+ | PBT, DET | — |

### CLI: Command line and installation

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| CLI-01 | Quick-start CLI | T4, A4q, A5q | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | Q-21 | M3+ | SMK | — |
| CLI-02 | Minutes to a first result | A4q, A5q | S4 | [0032](../adr/0032-measurement-and-allowances.md) | Q-21 | M3+ | SMK | — |
| CLI-03 | Zero configuration | A4§1 | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | Q-21 | M3+ | SMK | — |
| CLI-04 | Bundled samples | A4§1, A5§1 | S4 | [0032](../adr/0032-measurement-and-allowances.md) | Q-35 | M3+ | SMK | — |
| CLI-05 | Short by default | A4§1, A5§1 | S4 | [0032](../adr/0032-measurement-and-allowances.md) | Q-21, Q-25 | M3+ | SMK | — |
| CLI-06 | Readable result | A4§1 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M3+ | DET | — |
| CLI-07 | Own data | A5§1 | S2 | [0019](../adr/0019-entry-points-and-jobs.md), [0020](../adr/0020-data-input.md) | Q-21, Q-23 | M6 | DET | — |
| CLI-08 | Summary layout | A5§3 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M3+ | DET | — |
| CLI-09 | All algorithms | B4, B8, B13 | S2 | [0019](../adr/0019-entry-points-and-jobs.md), [0031](../adr/0031-milestones.md) | D-13, Q-21 | M3+ | SMK | — |
| CLI-10 | Exit status | B6 | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | Q-21 | M3 | DET | — |
| CLI-11 | Installation | A4§2 | S2 | [0018](../adr/0018-dependencies-and-features.md) | Q-20 | M3 | STA | — |
| CLI-12 | Install routes | A4§2, A5§1 | S4 | [0031](../adr/0031-milestones.md), [0034](../adr/0034-releases-and-distribution.md) | D-13, Q-39 | M3+ | — | — |
| CLI-13 | Configuration files | A7§1, B11 | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | Q-21 | M8 | DET, PBT | — |
| CLI-14 | History and resume | B9, B13 | S4 | — | Q-19 | L | — | — |

### API: Rust API

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| API-01 | Thin Rust API | T4 | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | Q-21 | M2 | INS | — |
| API-02 | Facade | A4§1, A5§2 | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | Q-21 | M2+ | DET | — |
| API-03 | Promotion path | A4§3 | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | Q-21 | M8+ | INS | — |
| API-04 | Limits in every configuration | A4§3, A5§2 | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | Q-21, Q-25 | M2 | PBT | — |
| API-05 | Examples | B2, B8, B11 | S4 | [0031](../adr/0031-milestones.md) | Q-34 | M2+ | SMK | — |
| API-06 | Composable traits | B4 | S2 | [0004](../adr/0004-core-abstraction.md) | Q-02 | M1 | INS | 5 |

### VIS: Visualization and viewer

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| VIS-01 | Visualization matters | A8q, T2 | S2 | [0002](../adr/0002-workspace-layout.md), [0039](../adr/0039-reports-with-review.md) | — | M10+ | INS | — |
| VIS-02 | Independent viewer | T7 | S2 | [0002](../adr/0002-workspace-layout.md) | Q-07 | M10+ | STA | — |
| VIS-03 | Views | T7 | S4 | [0031](../adr/0031-milestones.md), [0039](../adr/0039-reports-with-review.md) | Q-40, Q-42 | M10+ | DEM, DET | — |
| VIS-04 | Comparison and summaries | T7, A9q | S4 | [0031](../adr/0031-milestones.md), [0039](../adr/0039-reports-with-review.md) | Q-40, Q-42 | M10+ | DEM | — |
| VIS-05 | Languages | RULES-U | Later | — | Q-40 | M13 | DET | — |
| VIS-06 | Testable GUI | RULES-U | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31, Q-40 | M13 | DET, DEM | — |
| VIS-07 | Automation hooks | RULES-U | Later | — | D-10, Q-40 | M13 | DEM | — |
| VIS-08 | Reviewers | A9q | S4 | — | Q-40 | M10+ | INS | — |
| VIS-09 | Artifacts only | A8§2, A9§1 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M10+ | STA | — |
| VIS-10 | Static reports | A8§2, A8§3 | S2 | [0017](../adr/0017-artifacts-and-persistence.md), [0039](../adr/0039-reports-with-review.md) | Q-42 | M10 | DET | — |
| VIS-11 | Interaction | A8§2 | Later | — | Q-40 | M13 | DEM | — |
| VIS-12 | Layout | A9§1 | Later | — | Q-40 | M13 | DEM | — |
| VIS-13 | Extrapolation view | A8§1, A9§1 | S4 | — | Q-40, Q-42 | M10+ | DEM, DET | — |
| VIS-14 | Two levels of detail | A9§3 | Later | — | Q-40 | M13 | DEM | — |
| VIS-15 | Review flow | A9§2 | S4 | — | Q-28, Q-40 | M10+ | DEM | — |
| VIS-16 | Balanced candidates marked | A8§1, A9§1 | Later | — | Q-40 | M13 | DET | — |
| VIS-17 | Live progress | A8§2 | Later | — | Q-40 | L | — | — |
| VIS-18 | Viewer technology | A8§2, B7, B12 | Later | — | D-10 | M13 | — | — |
| VIS-19 | External tools | B7, B11 | S2 | [0017](../adr/0017-artifacts-and-persistence.md) | Q-18 | M3+ | INS | — |

### REV: Review, adoption and handoff

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| REV-01 | Records | T7 | S3 | [0025](../adr/0025-review-model.md), [0026](../adr/0026-audit-integrity.md) | Q-28 | M11 | DET | — |
| REV-02 | Edited means new | T7, A11q | S3 | [0025](../adr/0025-review-model.md) | Q-28 | M11 | PBT, DET | — |
| REV-03 | Structured conditions | T7, A11q | S3 | [0025](../adr/0025-review-model.md) | Q-28 | M11 | DET | — |
| REV-04 | No write to production | T7 | S3 | [0027](../adr/0027-handoff.md) | Q-30 | M11+ | STA, INS | — |
| REV-05 | Append-only audit | T7 | S3 | [0026](../adr/0026-audit-integrity.md) | Q-29 | M9+ | PBT | — |
| REV-06 | Handoff artifacts | T7, A10q | S3 | [0027](../adr/0027-handoff.md) | Q-30 | M11 | DET | — |
| REV-07 | Decision aid | A9§3, A10§1 | S3 | [0025](../adr/0025-review-model.md), [0027](../adr/0027-handoff.md) | Q-30 | M11 | INS | — |
| REV-08 | States and verdicts | A9§1, A10§2 | S3 | [0025](../adr/0025-review-model.md) | Q-28 | M11 | PBT | — |
| REV-09 | Decision record | A10§2, A11§3 | S3 | [0025](../adr/0025-review-model.md) | Q-28 | M11 | DET | — |
| REV-10 | Edit lineage | A10§4, A11§1 | S3 | [0025](../adr/0025-review-model.md) | Q-28 | M11 | DET | — |
| REV-11 | Validation revoked on change | A11§1 | S3 | [0024](../adr/0024-validation-gates.md), [0025](../adr/0025-review-model.md) | Q-27, Q-28 | M11 | PBT | — |
| REV-12 | Scores kept apart | A11§1 | S3 | [0025](../adr/0025-review-model.md) | Q-28 | M11 | DET | — |
| REV-13 | Mandatory condition fields | A11§2, A11§4 | S3 | [0025](../adr/0025-review-model.md) | Q-28 | M11 | PBT | — |
| REV-14 | Gate for conditions | A11§2, A11§3 | S3 | [0024](../adr/0024-validation-gates.md) | Q-27 | M11 | DET | — |
| REV-15 | Guarded handoff | A11§2 | S3 | [0027](../adr/0027-handoff.md) | Q-30 | M11 | DET | — |
| REV-16 | Locked until validated | A11§4, B9 | S3 | [0025](../adr/0025-review-model.md) | Q-28 | M11 | PBT | — |
| REV-17 | History kept | A11§4, B9 | S3 | [0026](../adr/0026-audit-integrity.md) | Q-29 | M11 | PBT | — |
| REV-18 | Handoff patterns | A10§3, B9 | S3 | [0027](../adr/0027-handoff.md) | Q-30 | M11 | DET | — |
| REV-19 | Re-validation on receipt | A10§4 | S3 | [0027](../adr/0027-handoff.md) | Q-30 | M11 | DET | — |
| REV-20 | Fallback handed over | A10§4 | S3 | [0027](../adr/0027-handoff.md) | Q-28, Q-30 | M11 | DET | — |
| REV-21 | Send-back notes | A9§2, A10§2 | S3 | [0025](../adr/0025-review-model.md) | Q-28 | M11 | DET | — |
| REV-22 | Signatures | A10§1, A10§3, B9 | S3 | [0026](../adr/0026-audit-integrity.md) | Q-29 | M11 | — | — |
| REV-23 | Reviewer identity | A10§2, A11§3, B9 | S3 | [0025](../adr/0025-review-model.md), [0026](../adr/0026-audit-integrity.md) | Q-29 | M11 | DET | — |
| REV-24 | Run ledger | B9 | S3 | [0026](../adr/0026-audit-integrity.md) | Q-29 | L | — | — |
| REV-25 | Tamper-evident records | S0 §6 | S3 | [0026](../adr/0026-audit-integrity.md) | Q-29 | M9+ | PBT | — |
| REV-26 | Authority stays outside | S0 §6 | S3 | [0021](../adr/0021-trust-boundaries.md), [0026](../adr/0026-audit-integrity.md) | Q-29 | M11 | DOC | — |
| REV-27 | Given dates | — | S3 | [0025](../adr/0025-review-model.md) | Q-28 | M11 | DET, PBT | — |
| REV-28 | Bundle identity | — | S3 | [0027](../adr/0027-handoff.md) | Q-30 | M11 | DET | — |
| REV-29 | Test vectors | — | S3 | [0027](../adr/0027-handoff.md) | Q-30 | M11 | PBT, DET | — |

### INT: External interfaces

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| INT-01 | Thin adapters | A2§1, A2§3, A3§4, A7§5 | S2 | [0002](../adr/0002-workspace-layout.md) | D-04, Q-07 | M9 | INS | — |
| INT-02 | Narrow MCP surface | A3§4 | Later | — | D-04, Q-41 | L | — | — |
| INT-03 | Server-side limits | A3§3, A6§2 | S3 | [0023](../adr/0023-policy.md) | D-04, Q-26 | L | PBT | — |
| INT-04 | Access control | A3§1, A3§2 | Later | — | D-04, Q-41 | L | — | — |
| INT-05 | Robust to disconnects | A3§2, A3§3 | Later | — | D-04, Q-41 | L | — | — |
| INT-06 | No loose route | A6§1 | S3 | [0002](../adr/0002-workspace-layout.md), [0021](../adr/0021-trust-boundaries.md) | Q-21 | M3 | STA, INS | — |
| INT-07 | Daemon | A7§1 | S2 | [0019](../adr/0019-entry-points-and-jobs.md) | D-04, Q-22 | L | — | — |
| INT-08 | Exporters and service inputs | B4, B11 | S4 | — | D-04, Q-20 | L | — | — |
| INT-09 | Language bindings | C0 | — | — | — | — | — | — |

### SAF: Safety and security

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| SAF-01 | Structural separation | T3, A6q, A7q | S3 | [0002](../adr/0002-workspace-layout.md), [0021](../adr/0021-trust-boundaries.md) | Q-21 | M3+ | STA, INS | — |
| SAF-02 | No relaxation switch | T3 | S3 | [0023](../adr/0023-policy.md) | Q-26 | M8+ | STA, INS | — |
| SAF-03 | Defined safeguards | T3 | S3 | [0024](../adr/0024-validation-gates.md), [0025](../adr/0025-review-model.md), [0026](../adr/0026-audit-integrity.md) | Q-27, Q-28, Q-29 | — | INS | — |
| SAF-04 | Security review topics | T3, A3q | S3 | [0021](../adr/0021-trust-boundaries.md) | Q-24, Q-25 | — | INS | — |
| SAF-05 | Untrusted candidates | A3§1 | S3 | [0021](../adr/0021-trust-boundaries.md) | Q-24 | M2+ | PBT | — |
| SAF-06 | Scope, not relaxation | A6§2 | S3 | [0022](../adr/0022-limits.md) | Q-21 | M3+ | INS, DET | — |
| SAF-07 | Basics always on | A4§3, A7§4 | S3 | [0022](../adr/0022-limits.md) | Q-21, Q-25 | M3+ | SMK, PBT | — |
| SAF-08 | No bridge | A6§2, A7§1 | S3 | [0002](../adr/0002-workspace-layout.md), [0021](../adr/0021-trust-boundaries.md) | Q-21 | M8 | STA | — |
| SAF-09 | Separate configuration types | A7§2 | S2 | [0019](../adr/0019-entry-points-and-jobs.md), [0023](../adr/0023-policy.md) | Q-21 | M8 | STA | — |
| SAF-10 | Fail closed on governed routes | A6§2 | S3 | [0023](../adr/0023-policy.md), [0024](../adr/0024-validation-gates.md) | Q-27 | M8+ | DET, PBT | — |
| SAF-11 | Abort on violation | B2, B6 | S3 | [0008](../adr/0008-faults-and-errors.md) | Q-05 | — | — | — |
| SAF-12 | No switch in the core | A7§1 | S2 | [0002](../adr/0002-workspace-layout.md), [0029](../adr/0029-code-policies.md) | Q-07 | M1 | STA | — |
| SAF-13 | Experiment data | A6§2 | S3 | [0022](../adr/0022-limits.md), [0032](../adr/0032-measurement-and-allowances.md) | Q-21 | — | — | — |
| SAF-14 | Untrusted input | B6, B9 | S3 | [0020](../adr/0020-data-input.md), [0021](../adr/0021-trust-boundaries.md) | D-08, Q-24 | M3+ | PBT, FUZ | — |
| SAF-15 | Trusted operator | B9 | S3 | [0021](../adr/0021-trust-boundaries.md) | Q-24 | — | — | — |
| SAF-16 | No unsafe code | C2.4 (NFR-CONC-01) | S3 | [0029](../adr/0029-code-policies.md) | Q-32 | M1+ | STA | 2 |
| SAF-17 | Documented boundaries | A3§1, B9 | S3 | [0021](../adr/0021-trust-boundaries.md) | Q-24 | — | DOC | — |
| SAF-18 | Least privilege | A3§3 | S3 | [0021](../adr/0021-trust-boundaries.md) | D-08 | L | INS | — |
| SAF-19 | Fault classes | S0 §6 | S2 | [0008](../adr/0008-faults-and-errors.md) | Q-05 | M1+ | PBT, DET | 34 |
| SAF-20 | Exact guarantee | S0 §6 | S3 | [0021](../adr/0021-trust-boundaries.md) | Q-21 | M8+ | DOC | — |
| SAF-21 | Limits and their enforcement | S0 §5 | S3 | [0022](../adr/0022-limits.md), [0050](../adr/0050-room-for-isolated-evaluation.md), [0051](../adr/0051-an-evaluation-that-was-ended.md) | Q-25 | M1+ | DOC, PBT | 1 |
| SAF-22 | No panic from input | — | S3 | [0029](../adr/0029-code-policies.md), [0045](../adr/0045-first-parent-of-a-variation.md) | Q-32 | M1+ | PBT, FUZ | 27 |
| SAF-23 | Escaped output | — | S3 | [0029](../adr/0029-code-policies.md) | Q-18 | M3+ | PBT | — |
| SAF-24 | Bounded parsers | — | S3 | [0020](../adr/0020-data-input.md), [0022](../adr/0022-limits.md) | Q-23 | M3+ | PBT, FUZ | — |
| SAF-25 | Panic in supplied code | — | S3 | [0021](../adr/0021-trust-boundaries.md) | D-08, Q-24 | M2 | DET, STR | 3 |
| SAF-26 | Checked sizes | — | S3 | [0029](../adr/0029-code-policies.md) | Q-32 | M1+ | STA, PBT | 8 |
| SAF-27 | Evidence is a job directory | — | S3 | [0021](../adr/0021-trust-boundaries.md), [0025](../adr/0025-review-model.md) | Q-24, Q-28 | M9+ | PBT, DET | — |
| SAF-28 | Exit status fails closed | — | S3 | [0029](../adr/0029-code-policies.md) | Q-21, Q-32 | M3+ | SMK, DET | — |
| SAF-29 | No code in governed execution | — | S3 | [0021](../adr/0021-trust-boundaries.md) | D-08, Q-24 | M8 | STA, INS | — |

### VER: Verification

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| VER-01 | Testing strategy | T3 | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31 | — | INS | — |
| VER-02 | Limits stated | T3, A1q | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31 | — | DOC | — |
| VER-03 | Tests over proofs | A1q | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31 | — | INS | — |
| VER-04 | Tests per milestone | T5 | S4 | [0031](../adr/0031-milestones.md) | Q-34 | M1+ | INS | — |
| VER-05 | Acceptance criteria | T4 | S4 | [0031](../adr/0031-milestones.md) | Q-34 | — | INS | — |
| VER-06 | Release review | T6 | S4 | [0034](../adr/0034-releases-and-distribution.md), [0038](../adr/0038-residual-risk-ledger.md), [0052](../adr/0052-the-schedule-past-the-viewer.md) | Q-37 | — | INS | — |
| VER-07 | Properties | A1§1, A1§4, B2, B3, B10 | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31 | M1+ | PBT | 5 |
| VER-08 | Regression tests | A1§4, B10 | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31 | M1+ | REG | 14 |
| VER-09 | Smoke tests in CI | A1§4, A7§3, B10 | S3 | [0028](../adr/0028-testing-strategy.md), [0033](../adr/0033-ci-and-gates.md) | Q-31, Q-36 | M1+ | SMK | 3 |
| VER-10 | Workspace-wide | A7§3 | S3 | [0028](../adr/0028-testing-strategy.md), [0033](../adr/0033-ci-and-gates.md) | Q-36 | M1+ | INS | — |
| VER-11 | Stress tests | A1§2, B10, C2.4 (NFR-CONC-01) | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31 | M1+ | STR | — |
| VER-12 | Known limits | A1§2 | S3 | [0028](../adr/0028-testing-strategy.md), [0038](../adr/0038-residual-risk-ledger.md) | Q-31 | — | DOC | — |
| VER-13 | Proofs for the remainder | A1§3, A1§4 | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31 | L | INS | — |
| VER-14 | Pass or fail | B10 | S4 | [0031](../adr/0031-milestones.md) | Q-34 | — | INS | — |
| VER-15 | CI matrix | B2, B10, C1.4 | S4 | [0033](../adr/0033-ci-and-gates.md), [0036](../adr/0036-platforms-and-rust-version.md), [0046](../adr/0046-what-starts-a-gate.md) | D-06, D-09, Q-36 | M1 | STA | 9 |
| VER-16 | Benchmarks | C1.4, C2.4 (NFR-PERF-01, NFR-PERF-02), C2.5 | S4 | — | Q-35 | L | BEN | — |
| VER-17 | Standard problems | C1.4, C2.5 | S4 | [0031](../adr/0031-milestones.md) | D-13, Q-35 | M1+ | REG | 6 |
| VER-18 | Monotonic improvement | B10 | — | — | — | — | — | — |
| VER-19 | Whole-run determinism tests | — | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31 | M1+ | DET | 3 |
| VER-20 | Generator quality | from A1§2 | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31 | M1+ | INS | 46 |
| VER-21 | More techniques | — | S3 | [0028](../adr/0028-testing-strategy.md) | Q-31 | — | INS | — |
| VER-22 | Reference values | — | S3 | [0028](../adr/0028-testing-strategy.md), [0040](../adr/0040-nan-results.md) | Q-31 | M1+ | INS | 13 |

### QLT: Performance, portability and dependencies

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| QLT-01 | Performance targets | T0, T4, T6 | S4 | [0032](../adr/0032-measurement-and-allowances.md) | Q-35 | — | BEN | — |
| QLT-02 | Low overhead | C2.4 (NFR-PERF-01), C3.3 | S4 | [0032](../adr/0032-measurement-and-allowances.md) | Q-35 | M1+ | BEN | — |
| QLT-03 | Measured claims | S0 §6 | S4 | [0032](../adr/0032-measurement-and-allowances.md) | Q-35 | M1+ | BEN | — |
| QLT-04 | Minimal dependencies | T0 | S2 | [0018](../adr/0018-dependencies-and-features.md), [0042](../adr/0042-reference-of-the-generator.md) | Q-20 | M1+ | STA | 10 |
| QLT-05 | Pure Rust | A4§2, B12 | S2 | [0009](../adr/0009-numerics.md), [0018](../adr/0018-dependencies-and-features.md) | Q-20 | M1+ | STA | — |
| QLT-06 | Named dependencies | B3, B4, B6, B7, B8, C1.3 | S2 | [0018](../adr/0018-dependencies-and-features.md) | Q-20 | — | — | — |
| QLT-07 | No default features | C1.3, C1.5 (RSK-03) | S2 | [0018](../adr/0018-dependencies-and-features.md), [0030](../adr/0030-supply-chain.md) | Q-20 | M1+ | STA | 2 |
| QLT-08 | Admission of dependencies | — | S2 | [0018](../adr/0018-dependencies-and-features.md), [0030](../adr/0030-supply-chain.md), [0042](../adr/0042-reference-of-the-generator.md) | Q-20, Q-33 | M1+ | STA, INS | — |
| QLT-09 | `no_std` core layer | A2§3, C1.1, C1.4, C2.4 (NFR-PORT-01), C3.3 | S2 | [0002](../adr/0002-workspace-layout.md), [0033](../adr/0033-ci-and-gates.md) | D-06 | M1+ | STA | 2 |
| QLT-10 | Toolchain | C1.3 | S4 | [0033](../adr/0033-ci-and-gates.md), [0036](../adr/0036-platforms-and-rust-version.md) | D-09 | M1 | STA | — |
| QLT-11 | Stated support | — | S4 | [0033](../adr/0033-ci-and-gates.md), [0036](../adr/0036-platforms-and-rust-version.md) | D-09 | M1+ | DOC | — |

### DOC: Documentation

| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |
|---|---|---|---|---|---|---|---|---|
| DOC-01 | Well documented | T0 | S4 | [0031](../adr/0031-milestones.md) | — | M1+ | DOC | — |
| DOC-02 | Kept current | T5, RULES-G | S4 | [0031](../adr/0031-milestones.md) | — | M1+ | DOC | — |
| DOC-03 | Usage documentation | B2, B8, B11, C1.4 | S4 | [0031](../adr/0031-milestones.md) | Q-34 | M1+ | DOC | 1 |

## Backward: from source to requirement

Every section of every source appears here. "Also in" names another page of this investigation that records the section's content. "Not carried" names what was left out, and why.

### Owner direction

| Key | Section | Requirements | Also in | Not carried |
|---|---|---|---|---|
| T0 | Task prompt 0: project initialization | PRN-03, PRN-08, PRN-09, PRN-10, PRN-14, CON-09, CON-10, CON-11, ENG-02, GA-01, SR-01, REP-01, QLT-01, QLT-04, DOC-01 | Charter | — |
| T1 | Task prompt 1: initial investigation | — | — | Instructions for this stage; met by these pages |
| T2 | Task prompt 2: architecture and technical design | PRN-11, CON-11, ARC-01, ARC-02, ENG-01, GP-01, GP-17, VIS-01 | — | — |
| T3 | Task prompt 3: security and quality foundations | GRD-05, JOB-05, REP-01, SAF-01, SAF-02, SAF-03, SAF-04, VER-01, VER-02 | — | — |
| T4 | Task prompt 4: implementation planning | PRN-12, GA-01, GP-02, SR-01, CLI-01, API-01, VER-05, QLT-01 | — | — |
| T5 | Task prompt 5: begin implementation | CON-13, CON-14, VER-04, DOC-02 | — | — |
| T6 | Task prompt 6: quality assurance and release review | CON-12, CON-17, REP-01, VER-06, QLT-01 | — | — |
| T7 | Task prompt 7: visualization and governance | ENG-13, TEL-01, VIS-02, VIS-03, VIS-04, REV-01, REV-02, REV-03, REV-04, REV-05, REV-06 | — | — |
| T8 | Task prompt 8: ongoing development | CON-13 | — | — |
| TP | Guidance that accompanies the task prompts | PRN-03, PRN-10, CON-09, CON-10, CON-12, CON-13, GP-01 | — | — |
| RULES-G | General rules | PRN-01, PRN-02, PRN-03, PRN-04, PRN-05, PRN-06, PRN-07, PRN-13, CON-04, CON-05, CON-06, CON-07, CON-15, DOC-02 | Charter | — |
| RULES-R | Rust rules | CON-01, CON-02, CON-03, CON-08, CON-18 | — | — |
| RULES-U | GUI rules | VIS-05, VIS-06, VIS-07 | — | The detailed test procedure (window capture, input automation); it applies when GUI work starts |
| RULES-W | Local workflow rules | — | — | An internal working arrangement. By its own rule it is not restated in public documents |
| ROLES | Organization and role instructions | CON-08, CON-12, CON-16 | Charter | Role duties and document formats; followed, not restated |
| RFC-000 | RFC lifecycle policy | CON-07 | RFC 000 | — |

### SRC-A

| Key | Section | Requirements | Also in | Not carried |
|---|---|---|---|---|
| A1q | Question: what tests can guarantee in place of formal proof | VER-02, VER-03 | — | — |
| A1§1 | What tests can guarantee | ENG-08, ENG-09, ENG-12, ENG-16, GP-03, GP-05, GP-06, GP-11, GP-14, GP-15, EVL-01, EVL-02, SR-07, JOB-02, REP-02, VER-07 | — | — |
| A1§2 | Limits of testing | VER-11, VER-12, VER-20 | Risk Register | — |
| A1§3 | Division of labor with formal verification | VER-13 | — | — |
| A1§4 | A test-design approach | VER-07, VER-08, VER-09, VER-13 | — | — |
| A2q | Request: several crate-splitting proposals | CON-11 | — | — |
| A2§1 | Proposal 1: search core, governance, external boundaries | ARC-03, ENG-03, GRD-01, JOB-01, JOB-08, TEL-01, TEL-07, INT-01 | Architectural Proposals | — |
| A2§2 | Proposal 2: engine and a family of representations | ARC-05, ENG-03, ENG-04, GP-08, GP-13, GP-15, GP-17, SR-06, TEL-03 | Architectural Proposals | — |
| A2§3 | Proposal 3: microkernel and adapters | ENG-05, ENG-17, ENG-18, GA-06, INT-01, QLT-09 | Architectural Proposals | — |
| A2§4 | Proposal 4: search and validation pipeline | GRD-02, ART-09 | Architectural Proposals | — |
| A2§5 | Comparison of the four | — | Architectural Proposals | A comparison table; no requirement of its own |
| A2§6 | Guidelines for choosing | PRN-17 | Architectural Proposals | — |
| A3q | Request: a careful threat model | SAF-04 | — | — |
| A3§1 | Trust boundaries and components | INT-04, SAF-05, SAF-17 | Threat Inventory | — |
| A3§2 | Threat categories | GP-14, JOB-09, INT-04, INT-05 | Threat Inventory | — |
| A3§3 | Mitigations | ENG-07, ENG-11, ENG-12, ENG-15, ENG-16, GP-04, EVL-01, EVL-02, EVL-03, EVL-04, EVL-06, SR-05, GRD-02, JOB-02, JOB-03, JOB-04, JOB-06, JOB-08, REP-05, REP-07, ART-08, INT-03, INT-05, SAF-18 | Threat Inventory | — |
| A3§4 | Priorities | PRN-15, GRD-04, JOB-01, INT-01, INT-02 | — | — |
| A4q | Question: quick start, easy installation, proof-of-concept use | CLI-01, CLI-02 | — | — |
| A4§1 | Quick start | REP-05, CLI-03, CLI-04, CLI-05, CLI-06, API-02 | — | — |
| A4§2 | Installation | ARC-07, ENG-17, CLI-11, CLI-12, QLT-05 | — | — |
| A4§3 | Proof-of-concept use | SR-03, SR-04, API-03, API-04, SAF-07 | — | The "PoC mode" itself; the owner objected to it in exchange 6 |
| A4§4 | Summary | — | — | A summary of the three sections before it |
| A5q | Request: concrete commands, code and output format | CLI-01, CLI-02 | — | — |
| A5§1 | CLI commands | ENG-07, SR-02, REP-05, CLI-04, CLI-05, CLI-07, CLI-12 | — | Command and option names; they are placeholders |
| A5§2 | Rust example | ENG-08, SR-02, SR-08, API-02, API-04 | — | Type and method names; they are placeholders |
| A5§3 | Output formats | ENG-12, EVL-03, EVL-08, SR-04, SR-05, SR-08, GRD-02, GRD-04, GRD-06, ART-01, ART-02, ART-03, CLI-08 | — | Field names and example values; they are illustrations |
| A5§4 | Keeping the output readable | ENG-08, SR-03, GRD-06, ART-06 | — | — |
| A6q | Statement: doubt about a PoC mode shipped with production | SAF-01 | — | — |
| A6§1 | Risks of bundling | INT-06 | Threat Inventory | — |
| A6§2 | Separation strategies | GRD-05, JOB-05, INT-03, SAF-06, SAF-08, SAF-10, SAF-13 | — | — |
| A6§3 | Comparison | — | — | A comparison of the two approaches; no requirement of its own |
| A7q | Question: how to separate experiments from governed execution | SAF-01 | — | — |
| A7§1 | Crate split | ARC-03, GRD-01, JOB-01, JOB-07, CLI-13, INT-07, SAF-08, SAF-12 | Architectural Proposals | — |
| A7§2 | Configuration and policy types | GRD-05, JOB-03, JOB-04, JOB-05, SAF-09 | — | — |
| A7§3 | Cargo and features | ARC-09, VER-09, VER-10 | — | — |
| A7§4 | Comparison | JOB-06, JOB-07, SAF-07 | — | — |
| A7§5 | Startup order | INT-01 | Architectural Proposals | — |
| A8q | Statement: visualization matters for verifying results | VIS-01 | — | — |
| A8§1 | What to visualize | ENG-13, SR-03, SR-06, TEL-01, VIS-13, VIS-16 | — | — |
| A8§2 | Placement in the architecture | PRN-16, ARC-03, ART-03, ART-04, ART-05, VIS-09, VIS-10, VIS-11, VIS-17, VIS-18 | Architectural Proposals | — |
| A8§3 | CLI, reports and GUI | ART-02, VIS-10 | — | — |
| A8§4 | Fit in the workspace | PRN-16, ARC-04 | Architectural Proposals | — |
| A9q | Request: screens and flows for reviewers | VIS-04, VIS-08 | — | — |
| A9§1 | Screen layout | SR-05, SR-06, GRD-02, GRD-03, REP-07, TEL-07, VIS-09, VIS-12, VIS-13, VIS-16, REV-08 | — | — |
| A9§2 | Interaction flow | VIS-15, REV-21 | — | — |
| A9§3 | Practical points | VIS-14, REV-07 | — | — |
| A10q | Request: handoff to existing systems, with the audit trail | REV-06 | — | — |
| A10§1 | Integration architecture | REV-07, REV-22 | — | — |
| A10§2 | Audit trail and review notes | SR-05, REP-07, ART-07, REV-08, REV-09, REV-21, REV-23 | — | Skipping validation "if exceptionally permitted"; excluded by the owner's direction |
| A10§3 | Handoff patterns | REV-18, REV-22 | — | — |
| A10§4 | Safety points of the handoff | REV-10, REV-19, REV-20 | Threat Inventory | — |
| A11q | Request: rules for human edits and conditional adoption | REV-02, REV-03 | — | — |
| A11§1 | Human modification | GRD-02, REV-10, REV-11, REV-12 | Threat Inventory | — |
| A11§2 | Conditional adoption | REV-13, REV-14, REV-15 | Threat Inventory | — |
| A11§3 | Handling matrix | REV-09, REV-14, REV-23 | — | — |
| A11§4 | Guard rules | REV-13, REV-16, REV-17 | — | — |

### SRC-B

| Key | Section | Requirements | Also in | Not carried |
|---|---|---|---|---|
| B1 | Scope and objectives | ARC-05 | — | Restates the mission and SRC-A's goals |
| B2 | Requirements (its digest of SRC-A) | ARC-05, ARC-06, ARC-07, GP-03, GP-07, EVL-04, ART-02, API-05, SAF-11, VER-07, VER-15, DOC-03 | — | — |
| B3 | External reference standards | ENG-17, EVL-05, EVL-06, REP-08, VER-07, QLT-06 | — | — |
| B4 | Architecture options and crate organization | ARC-04, ARC-05, ENG-03, ENG-04, ENG-13, GP-04, GP-08, GP-13, GP-15, GP-16, GP-17, GP-20, EVL-08, SR-06, CLI-09, API-06, INT-08, QLT-06 | Architectural Proposals | The `Individual` trait and the feature layout as written; see the source materials review, section 3 |
| B5 | Data structures and workflow | ENG-03, ENG-05, ENG-06, ENG-16, REP-03, REP-08 | — | Joining a thread with a timeout; the method does not exist |
| B6 | Safety, sandbox and security | GP-16, EVL-01, EVL-03, EVL-06, JOB-02, CLI-10, SAF-11, SAF-14, QLT-06 | Threat Inventory | — |
| B7 | Output, telemetry and reporting | REP-07, TEL-01, TEL-02, TEL-06, ART-02, ART-03, VIS-18, VIS-19, QLT-06 | — | — |
| B8 | User interfaces | EVL-07, CLI-09, API-05, QLT-06, DOC-03 | — | Command and type names; they are placeholders |
| B9 | Monitoring, logging and audit trail | TEL-05, CLI-14, REV-16, REV-17, REV-18, REV-22, REV-23, REV-24, SAF-14, SAF-15, SAF-17 | Threat Inventory | Its reading of conditional adoption; SRC-A and the owner say otherwise |
| B10 | Testing strategy | GA-02, VER-07, VER-08, VER-09, VER-11, VER-14, VER-15, VER-18 | — | — |
| B11 | Phased roadmap | GA-02, GP-08, GP-13, GP-15, GP-20, EVL-08, TEL-06, CLI-13, API-05, VIS-19, INT-08, DOC-03 | Architectural Proposals | — |
| B12 | Risks and open decisions | GP-16, EVL-06, VIS-18, QLT-05 | Open Decisions | The suggestion that a GUI is out of scope |
| B13 | Example commands | ENG-18, CLI-09, CLI-14 | — | — |
| B14 | Conclusion | — | — | No content of its own |

### SRC-C

| Key | Section | Requirements | Also in | Not carried |
|---|---|---|---|---|
| C0 | Preamble | INT-09 | — | A list of what it could not verify without the requirements: names, license, the order of tree and Cartesian GP, timelines for bindings |
| C1.1 | Positioning and scope | QLT-09 | Architectural Proposals | Claims about other libraries; not checked |
| C1.2 | Crate topology | PRN-17, ARC-06, ARC-08, ARC-11 | Architectural Proposals | — |
| C1.3 | Toolchain and dependencies | REP-03, REP-04, TEL-04, TEL-06, QLT-06, QLT-07, QLT-10 | — | — |
| C1.4 | Roadmap | GP-11, SR-09, VER-15, VER-16, VER-17, QLT-09, DOC-03 | Architectural Proposals | A crates.io dry run; publishing needs the owner's authorization |
| C1.5 | Risk register | GP-04, REP-04, QLT-07 | Risk Register | — |
| C2.1 | GA requirements | GA-03, GA-04, GA-05, GA-06, GA-07, GA-08, GA-09, GA-10 | — | — |
| C2.2 | GP requirements | GP-03, GP-04, GP-09, GP-10, GP-11, GP-18, GP-19 | — | — |
| C2.3 | Lifecycle, termination, observability | ENG-07, ENG-16, ENG-18, TEL-03 | — | — |
| C2.4 | Non-functional requirements | ENG-19, GP-12, REP-06, REP-08, TEL-08, SAF-16, VER-11, VER-16, QLT-02, QLT-09 | — | — |
| C2.5 | Benchmarks | SR-09, VER-16, VER-17 | — | — |
| C3.1 | Layers and dependency rules | ARC-04, ARC-10, ARC-11, ENG-04 | Architectural Proposals | — |
| C3.2 | Domain model and codec | ARC-05, ENG-05, GA-04 | Architectural Proposals | — |
| C3.3 | Cross-cutting subsystems | ARC-08, ENG-17, ENG-19, GA-05, REP-04, REP-06, TEL-03, TEL-06, TEL-08, QLT-02, QLT-09 | — | — |
| C4.1 | Core traits, fitness, errors | ENG-05, ENG-10, ENG-11, ENG-13, ENG-14, ENG-15, EVL-07 | Architectural Proposals | — |
| C4.2 | GA design | ENG-19, GA-03, GA-08 | — | — |
| C4.3 | Tree GP and typed GP design | GP-11, GP-12 | — | — |
| C4.4 | Cartesian GP design | GP-18, GP-19 | — | — |
| C4.5 | Serialization, checkpoints, cancellation | ENG-08, ENG-16, ENG-18 | — | — |

## SRC-C identifiers

SRC-C numbers its own requirements and risks. This table maps each of them.

| SRC-C identifier | gefe requirement | Status there | Remark |
|---|---|---|---|
| FR-GA-01 | GA-03 | Keep | — |
| FR-GA-02 | GA-04 | Keep | — |
| FR-GA-03 | GA-05 | Change (Q-12) | — |
| FR-GA-04 | GA-06 | Keep | — |
| FR-GA-05 | GA-07 | Backlog | — |
| FR-GA-06 | GA-08 | Backlog | — |
| FR-GA-07 | GA-09 | Backlog | — |
| FR-GA-08 | GA-10 | Backlog | — |
| FR-GP-01 | GP-10 | Keep | — |
| FR-GP-02 | GP-03, GP-11 | Backlog, Keep | — |
| FR-GP-03 | GP-03, GP-04, GP-09 | Keep | — |
| FR-GP-04 | GP-18 | Backlog | — |
| FR-GP-05 | GP-18 | Backlog | — |
| FR-GP-06 | GP-19 | Backlog | — |
| FR-GP-07 | GP-19 | Backlog | — |
| NFR-PERF-01 | ENG-19, GP-12, VER-16, QLT-02 | Backlog, Keep | — |
| NFR-PERF-02 | ENG-19, VER-16 | Backlog | — |
| NFR-PERF-03 | TEL-08 | Keep | — |
| NFR-DET-01 | REP-06, REP-08 | Change (REP-10), Keep | — |
| NFR-CONC-01 | SAF-16, VER-11 | Keep | Its conditional `Send + Sync` bound is not adopted (ARC-08) |
| NFR-PORT-01 | QLT-09 | Keep | — |
| RSK-01 | — | — | Risk R-24. The requirements it could not see are SRC-A, which this project has |
| RSK-02 | — | — | Risk R-14 |
| RSK-03 | QLT-07 | Keep | Risk R-11. It matters in full only if D-06 makes `no_std` a goal |
| RSK-04 | GP-04 | Keep | Risk R-01 for bloat. Premature convergence is a matter of search quality: TEL-01, GA-08, GA-10 |
| RSK-05 | REP-04 | Keep | Risk R-02 |

## Load per milestone

How many rows each milestone carries. A row marked with a plus sign is counted once, at the milestone where it starts. The numbers say where requirements are first met. They do not measure effort: the sizes of the milestones are in the plan.

| Phase | Milestone | Baseline rows (Binding, Keep, Add) | Other rows |
|---|---|---:|---:|
| 1. GA from Rust | M1 Kernel | 71 | 1 |
|  | M2 Library | 17 | 2 |
| 2. Experiments from the command line | M3 Results and the experiment command | 44 | 0 |
| 3. Tree GP and symbolic regression | M4 Expression language | 11 | 0 |
|  | M5 Tree GP and symbolic regression | 17 | 0 |
|  | M6 Fitting from the command line | 2 | 0 |
| 4. More GP representations | M7 Linear, grammar and graph GP | 5 | 0 |
| 5. Governed execution and review | M8 Policy, gates and admission | 16 | 0 |
|  | M9 Jobs and records | 8 | 0 |
|  | M10 Reports without a display | 9 | 0 |
|  | M11 Review and handoff | 25 | 1 |
| 6. Isolated evaluation | M12 Isolated evaluation | 0 | 2 |
| 7. Viewer | M13 Interactive viewer | 8 | 0 |
| | Later | 5 | 17 |
| | Not tied to a milestone | 47 | 9 |
| | **Total** | **285** | **32** |

## Decisions and the requirements behind them

The reverse of the Decisions column: how many requirements depend on each decision or question, and where it stands.

| Decision | State | Rows | Requirements that depend on it |
|---|---|---:|---|
| D-01 | Decided 2026-12-14 | 0 | — |
| D-02 | Decided 2026-12-14 | 0 | — |
| D-03 | Decided 2026-12-14 | 6 | REP-01, REP-02, REP-09, REP-14, REP-15, REP-16 |
| D-04 | Decided 2026-12-14 | 7 | INT-01, INT-02, INT-03, INT-04, INT-05, INT-07, INT-08 |
| D-05 | Decided 2026-12-14 | 2 | PRN-02, PRN-08 |
| D-06 | Decided 2026-12-14 | 2 | VER-15, QLT-09 |
| D-07 | Decided 2026-12-15 | 0 | — |
| D-08 | Decided 2026-12-15 | 9 | EVL-04, EVL-06, EVL-10, EVL-11, JOB-08, SAF-14, SAF-18, SAF-25, SAF-29 |
| D-09 | Decided 2026-12-15 | 3 | VER-15, QLT-10, QLT-11 |
| D-10 | Decided 2026-12-15 | 2 | VIS-07, VIS-18 |
| D-11 | Decided 2026-12-15 | 0 | — |
| D-12 | Decided 2026-12-15 | 0 | — |
| D-13 | Decided 2026-12-15 | 7 | GA-03, GA-06, SR-09, REP-16, CLI-09, CLI-12, VER-17 |
| D-14 | Decided 2026-12-15 | 0 | — |
| Q-01 | Answered: [0003](../adr/0003-vocabulary.md) | 0 | — |
| Q-02 | Answered: [0004](../adr/0004-core-abstraction.md) | 9 | ARC-02, ARC-05, ENG-01, ENG-04, GA-04, GP-05, GP-07, EVL-07, API-06 |
| Q-03 | Answered: [0006](../adr/0006-random-numbers.md) | 6 | REP-03, REP-04, REP-08, REP-10, REP-11, REP-13 |
| Q-04 | Answered: [0007](../adr/0007-fitness-and-ordering.md) | 4 | ENG-09, ENG-10, ENG-11, ENG-13 |
| Q-05 | Answered: [0008](../adr/0008-faults-and-errors.md) | 5 | ENG-12, ENG-14, ENG-15, SAF-11, SAF-19 |
| Q-06 | Answered: [0005](../adr/0005-engine-control.md) | 9 | ENG-02, ENG-03, ENG-05, ENG-06, ENG-07, ENG-08, ENG-16, GA-08, REP-12 |
| Q-07 | Answered: [0002](../adr/0002-workspace-layout.md) | 15 | PRN-11, PRN-17, ARC-01, ARC-02, ARC-03, ARC-04, ARC-06, ARC-07, ARC-08, ARC-09, ARC-10, ARC-11, VIS-02, INT-01, SAF-12 |
| Q-08 | Answered: [0011](../adr/0011-tree-gp.md) | 9 | GP-01, GP-03, GP-04, GP-08, GP-09, GP-10, GP-11, GP-12, GP-21 |
| Q-09 | Answered: [0012](../adr/0012-linear-grammar-graph-gp.md) | 3 | GP-01, GP-13, GP-14 |
| Q-10 | Answered: [0012](../adr/0012-linear-grammar-graph-gp.md) | 3 | GP-01, GP-15, GP-16 |
| Q-11 | Answered: [0012](../adr/0012-linear-grammar-graph-gp.md) | 5 | GP-01, GP-17, GP-18, GP-19, GP-20 |
| Q-12 | Answered: [0013](../adr/0013-ga-genotypes-and-operators.md) | 4 | GA-02, GA-03, GA-05, GA-06 |
| Q-13 | Answered: [0009](../adr/0009-numerics.md), [0010](../adr/0010-expression-language.md) | 7 | GP-10, GP-14, EVL-01, EVL-02, EVL-05, EVL-09, REP-14 |
| Q-14 | Answered: [0014](../adr/0014-symbolic-regression.md) | 7 | ENG-13, EVL-08, SR-01, SR-03, SR-05, SR-08, SR-10 |
| Q-15 | Answered: [0010](../adr/0010-expression-language.md) | 3 | SR-06, SR-07, SR-11 |
| Q-16 | Answered: [0015](../adr/0015-parallel-evaluation.md) | 3 | ENG-17, REP-06, REP-11 |
| Q-17 | Answered: [0016](../adr/0016-observation-and-telemetry.md) | 7 | TEL-01, TEL-02, TEL-03, TEL-04, TEL-05, TEL-06, TEL-08 |
| Q-18 | Answered: [0017](../adr/0017-artifacts-and-persistence.md) | 25 | PRN-16, SR-04, GRD-04, GRD-06, JOB-07, REP-07, TEL-05, TEL-07, ART-01, ART-02, ART-03, ART-04, ART-05, ART-06, ART-07, ART-09, ART-10, ART-11, ART-12, ART-13, CLI-06, CLI-08, VIS-09, VIS-19, SAF-23 |
| Q-19 | Answered: [0017](../adr/0017-artifacts-and-persistence.md) | 3 | ENG-18, GP-06, CLI-14 |
| Q-20 | Answered: [0018](../adr/0018-dependencies-and-features.md) | 11 | ARC-09, GP-20, TEL-05, TEL-06, CLI-11, INT-08, QLT-04, QLT-05, QLT-06, QLT-07, QLT-08 |
| Q-21 | Answered: [0019](../adr/0019-entry-points-and-jobs.md) | 22 | REP-05, CLI-01, CLI-02, CLI-03, CLI-05, CLI-07, CLI-09, CLI-10, CLI-13, API-01, API-02, API-03, API-04, INT-06, SAF-01, SAF-06, SAF-07, SAF-08, SAF-09, SAF-13, SAF-20, SAF-28 |
| Q-22 | Answered: [0019](../adr/0019-entry-points-and-jobs.md) | 7 | JOB-01, JOB-02, JOB-06, JOB-07, JOB-08, JOB-09, INT-07 |
| Q-23 | Answered: [0020](../adr/0020-data-input.md) | 3 | SR-02, CLI-07, SAF-24 |
| Q-24 | Answered: [0021](../adr/0021-trust-boundaries.md) | 8 | SAF-04, SAF-05, SAF-14, SAF-15, SAF-17, SAF-25, SAF-27, SAF-29 |
| Q-25 | Answered: [0022](../adr/0022-limits.md) | 15 | ENG-20, GP-04, EVL-02, EVL-03, EVL-06, EVL-09, GRD-01, JOB-02, JOB-03, ART-13, CLI-05, API-04, SAF-04, SAF-07, SAF-21 |
| Q-26 | Answered: [0023](../adr/0023-policy.md) | 7 | GRD-08, JOB-04, JOB-05, JOB-10, JOB-11, INT-03, SAF-02 |
| Q-27 | Answered: [0024](../adr/0024-validation-gates.md) | 10 | GRD-02, GRD-03, GRD-05, GRD-07, GRD-08, ART-12, REV-11, REV-14, SAF-03, SAF-10 |
| Q-28 | Answered: [0025](../adr/0025-review-model.md) | 16 | VIS-15, REV-01, REV-02, REV-03, REV-08, REV-09, REV-10, REV-11, REV-12, REV-13, REV-16, REV-20, REV-21, REV-27, SAF-03, SAF-27 |
| Q-29 | Answered: [0026](../adr/0026-audit-integrity.md) | 10 | ART-07, ART-08, REV-05, REV-17, REV-22, REV-23, REV-24, REV-25, REV-26, SAF-03 |
| Q-30 | Answered: [0027](../adr/0027-handoff.md) | 11 | GRD-07, ART-09, REV-04, REV-06, REV-07, REV-15, REV-18, REV-19, REV-20, REV-28, REV-29 |
| Q-31 | Answered: [0028](../adr/0028-testing-strategy.md) | 14 | VIS-06, VER-01, VER-02, VER-03, VER-07, VER-08, VER-09, VER-11, VER-12, VER-13, VER-19, VER-20, VER-21, VER-22 |
| Q-32 | Answered: [0029](../adr/0029-code-policies.md) | 5 | REP-15, SAF-16, SAF-22, SAF-26, SAF-28 |
| Q-33 | Answered: [0030](../adr/0030-supply-chain.md) | 1 | QLT-08 |
| Q-34 | Answered: [0031](../adr/0031-milestones.md) | 15 | PRN-12, PRN-15, GA-01, GA-02, GA-06, GA-07, GA-08, GA-09, GA-10, GP-02, API-05, VER-04, VER-05, VER-14, DOC-03 |
| Q-35 | Answered: [0032](../adr/0032-measurement-and-allowances.md) | 9 | ENG-19, SR-09, TEL-08, CLI-04, VER-16, VER-17, QLT-01, QLT-02, QLT-03 |
| Q-36 | Answered: [0033](../adr/0033-ci-and-gates.md) | 4 | CON-18, VER-09, VER-10, VER-15 |
| Q-37 | Answered: [0034](../adr/0034-releases-and-distribution.md) | 4 | CON-15, CON-17, REP-16, VER-06 |
| Q-38 | Answered: [0035](../adr/0035-rfcs-handoffs-and-reviews.md) | 0 | — |
| Q-39 | Answered: [0034](../adr/0034-releases-and-distribution.md) | 1 | CLI-12 |
| Q-40 | Open (later) | 13 | VIS-03, VIS-04, VIS-05, VIS-06, VIS-07, VIS-08, VIS-11, VIS-12, VIS-13, VIS-14, VIS-15, VIS-16, VIS-17 |
| Q-41 | Open (later) | 3 | INT-02, INT-04, INT-05 |
| Q-42 | Open (before the RFC of M10) | 4 | VIS-03, VIS-04, VIS-10, VIS-13 |
| Q-43 | Open (before the RFC of M8) | 1 | JOB-04 |
| Q-44 | Answered: [0049](../adr/0049-the-validation-record-outside-a-job.md) | 1 | GRD-04 |
| Q-45 | Open (before the RFC of M12) | 2 | EVL-06, JOB-08 |
| Q-46 | Answered: [0050](../adr/0050-room-for-isolated-evaluation.md) | 2 | EVL-06, JOB-08 |
| Q-47 | Answered: [0047](../adr/0047-the-check-sample.md) | 1 | EVL-11 |

D-01 and D-02 concern every row. D-07, D-11, D-12, D-14, Q-01 and Q-38 are not tied to single rows.

## Gaps

- **Tests.** No test exists yet, so no row traces to one. The Verify column states the intended method. The Tests column counts the tests that name a row. It does not show that they cover every part of the row: that is read in the review of each unit of work.
- **ADRs.** The ADR column shows which records name a row. It does not show that a record covers every part of the row.
- **Milestones and RFCs.** The Milestone column follows the plan that the owner authorized (D-13). No RFC exists yet, so no row traces to one.
- **Granularity.** Some rows bundle several items: GRD-02 lists seven kinds of gate, and VER-06 nine items of review. They are split when a milestone needs to verify the parts separately.
- **Sources.** SRC-A is a translation. The matrix cites the translation, and the original was not compared line by line.
