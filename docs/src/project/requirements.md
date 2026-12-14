# Requirements

*Established in stage S1, the initial investigation. Status: **baseline**, approved by the owner on 2026-12-14 (decision D-02 in [Open Decisions](open-decisions.md)). Rows that waited for a design question move when an ADR answers it; the notes name the ADR.*

This page lists every requirement found in the starting materials, together with the requirements the architect adds. Each row says who states the requirement and where it stands. Where a row comes from, which decisions it depends on and how it is verified is in the [Traceability Matrix](traceability.md).

Nothing on this page is a design. A row says what gefe has to be or do. The [Architecture](../design/architecture.md) says how.

## How to read this page

**Origin** says who states the requirement.

| Origin | Meaning |
|---|---|
| Owner | The owner's rules, direction and task prompts, or the owner's own words in SRC-A |
| A, B, C | A proposal in SRC-A (its answers), in SRC-B or in SRC-C |
| Architect | Added by the architect, not taken from any source |

"Owner, A" means that the owner states the requirement and SRC-A adds detail. The source identifiers are explained in the [Source Materials Review](source-materials.md).

**Status** says where the row stands.

| Status | Meaning |
|---|---|
| Binding | Owner direction. Only the owner changes it |
| Keep | Adopted from a proposal |
| Add | Added by the architect, and adopted |
| Change (ID) | The objective is kept. The means is replaced by the requirement named, or settled by the question named |
| Decide (ID) | Open. It waits for the decision or question named |
| Backlog | A candidate without commitment. It is in no milestone of the [Implementation Plan](implementation-plan.md), and enters one only by a decision |
| Decline | Not adopted. The note gives the reason |

The baseline is the rows marked Binding, Keep and Add: 285 of 317.

| Status | Owner | Proposal | Architect | Total |
|---|---:|---:|---:|---:|
| Binding | 74 | – | – | 74 |
| Keep | 3 | 161 | – | 164 |
| Add | – | – | 47 | 47 |
| Change | – | 12 | – | 12 |
| Decide | – | 1 | – | 1 |
| Backlog | – | 16 | – | 16 |
| Decline | – | 3 | – | 3 |
| **Total** | **77** | **193** | **47** | **317** |

"Proposal" counts the rows whose origin is A, B or C alone.

Three conventions:

- Rows are short on purpose. A row marked Keep adopts the requirement as worded here, not every detail of the source text.
- A row is written in the present tense, as a statement of what gefe is or does once the requirement is met.
- An identifier is never reused. A requirement that is withdrawn keeps its number and is marked.

## Users and use cases

The sources name these users. Grouping them is the architect's reading.

| User | Wants to | Named in |
|---|---|---|
| First-time user | Install gefe, run a bundled sample and read a result within minutes | A4q, A5q |
| Rust developer | Run a GA, GP or symbolic-regression search in a few lines. Later: bring their own representation, operators or evaluator | T4, A4, A5, B8 |
| Researcher | Compare representations, operators and strategies, and repeat any run exactly | A2, B4 |
| Analyst with their own data | Fit formulas to a data file from the command line, and judge the candidates | A5, A8 |
| Operator of governed jobs | Run searches under a policy: fixed limits, mandatory gates, an audit trail | A6, A7 |
| Reviewer: field staff or domain expert | Compare candidates, check their behavior, and adopt or reject with reasons | A9q, T7 |
| Owner of a receiving system | Take a validated artifact into an existing approval or configuration-management flow | A10q, T7 |
| Auditor | Find out later why a candidate was adopted, from which run, and under which conditions | A10, A11 |
| External client or agent | Start, watch and cancel jobs through an interface | A3 |
| Maintainer or contributor | Understand the design, and change it safely | RULES-G |

The citation keys are defined in the [Project Inventory](inventory.md#citation-keys). No interface for an external client is built until one is scheduled (decision D-04).

## Principles and constraints

### PRN: Principles

Principles guide every design decision. PRN-01 to PRN-14 are the owner's; the [charter](charter.md) states them in prose.

| ID | Requirement | Origin | Status |
|---|---|---|---|
| PRN-01 | **Design quality.** The design ends up clean, safe and secure, robust and sophisticated. | Owner | Binding |
| PRN-02 | **No confusion.** APIs and user interfaces do not confuse users or invite misunderstanding. | Owner | Binding |
| PRN-03 | **Design first.** Work proceeds from requirements through external, internal and program design to implementation and testing. | Owner | Binding |
| PRN-04 | **Data structures first.** Data structures and their relations are designed for long-term safety, maintainability and simplicity. | Owner | Binding |
| PRN-05 | **Balance.** No rigid structure tied to one feature, and no vague definition born of over-abstraction. | Owner | Binding |
| PRN-06 | **Tests follow the design.** Test cases are derived from design specifications, not from the code as written. | Owner | Binding |
| PRN-07 | **Less is more.** A user interface shows limited information along a considered workflow. Advanced views come in addition. | Owner | Binding |
| PRN-08 | **Priorities.** Correctness, safety, reproducibility, maintainability, performance, minimal dependencies. | Owner | Binding |
| PRN-09 | **Critical evaluation.** Preliminary proposals are evaluated, their objectives preserved, and improvements and unresolved decisions documented. | Owner | Binding |
| PRN-10 | **General purpose.** gefe is a general-purpose evolutionary computation framework. Symbolic regression is an important application, not the only one. GA and several GP representations are first-class. | Owner | Binding |
| PRN-11 | **Lightweight core.** The core is lightweight and independent of external interfaces. | Owner | Binding |
| PRN-12 | **No over-engineering.** The first implementation is small, and paths for expansion stay clear. | Owner | Binding |
| PRN-13 | **Simple structure.** The project structure is simple, standard, clean and easy to understand. | Owner | Binding |
| PRN-14 | **Quality attributes.** The workspace is high-quality, modular, secure, extensible and well documented. | Owner | Binding |
| PRN-15 | **Order of safety work.** First "won't break, won't hang"; then "won't pass bad solutions"; then "safe to operate from outside". | A | Keep |
| PRN-16 | **Data is the boundary.** The side that searches emits structured artifacts. The sides that visualize, verify and operate consume them. | A | Keep |
| PRN-17 | **Start small, split later.** Begin with a simple split of core and representations. Add governance, validation and job layers when they are needed. A responsibility stays inside a crate until it has earned its own. | A, C | Keep |

Notes:

- **PRN-02.** Not ranked among the priorities. It is a condition that every decision on something a user sees has to meet (D-05).
- **PRN-08.** The order is also the default tie-break when two of them conflict. An ADR may depart from it, and says why (D-05).

### CON: Constraints

Fixed by the owner, and not open to redesign.

| ID | Requirement | Origin | Status |
|---|---|---|---|
| CON-01 | **Language.** Rust, 2024 edition. | Owner | Binding |
| CON-02 | **Module style.** `foo.rs` with a `foo/` directory. No `mod.rs`. | Owner | Binding |
| CON-03 | **Test layout.** Test modules are kept apart from implementation: `src/foo.rs` and `src/foo/tests.rs`. Large test files are split the same way, also under `tests/`. | Owner | Binding |
| CON-04 | **License.** Apache-2.0, with `LICENSE` and `NOTICE`. Author: nabbisen. | Owner | Binding |
| CON-05 | **Language of documents.** English for all documentation and code comments. | Owner | Binding |
| CON-06 | **Documentation layout.** A concise `README.md` in the fixed structure. Full documentation in `docs/src` as an mdBook, organized by reader. | Owner | Binding |
| CON-07 | **Planning records.** Plans live in `rfcs/` and `ROADMAP.md`, changes in RFCs and `CHANGELOG.md`. RFCs follow RFC 000. | Owner | Binding |
| CON-08 | **Release tags.** `X.Y.Z`, without a `v` prefix. | Owner | Binding |
| CON-09 | **No irreversible external action.** Nothing is published, deployed or changed irreversibly outside the repository without the owner's explicit authorization. | Owner | Binding |
| CON-10 | **Startup gate.** Implementation starts only after investigation, architecture, security and quality design, and the implementation plan are documented and authorized. | Owner | Binding |
| CON-11 | **Decisions on record.** Alternatives are compared and decisions documented as ADRs. Deferred functionality is identified. | Owner | Binding |
| CON-12 | **Evidence.** Completion is shown by actual test output. No unexecuted check is reported as passed. | Owner | Binding |
| CON-13 | **Whole snapshots.** A milestone delivers a complete, integrated project state, not a patch, with a concise report of changes, verification results, outstanding risks and next steps. | Owner | Binding |
| CON-14 | **No silent change.** Approved architecture is not changed silently, and requirements are not weakened. Deviations and technical debt are recorded. | Owner | Binding |
| CON-15 | **Release duties.** At each release: a security audit; the threat model is updated when data flows, integrations or authorization logic changed; documents are verified against requirements and design. | Owner | Binding |
| CON-16 | **Traceability.** Roadmap items, RFCs, handoffs, implementation, tests and releases stay traceable to each other. | Owner | Binding |
| CON-17 | **Release content.** A release candidate carries documentation, test evidence, known limitations and reproducible verification instructions. | Owner | Binding |
| CON-18 | **Where tests run.** Where CI exists, it runs the full matrix. Before a push, only the checks of the changed crates run locally. Heavy local runs are throttled and run one at a time. | Owner | Binding |

## Architecture and engine

### ARC: Architecture

What the architecture has to satisfy. The proposals themselves and their trade-offs are in [Architectural Proposals](architecture-proposals.md).

| ID | Requirement | Origin | Status |
|---|---|---|---|
| ARC-01 | **Defined areas.** Responsibilities and dependency boundaries are defined for: the shared engine; GA; GP in tree, linear, grammar and graph form; evaluators and symbolic regression; guardrails and validation; job execution, cancellation and resource governance; telemetry and reproducibility; artifacts, CLI, visualization and GUI; production integrations and external interfaces. | Owner | Binding |
| ARC-02 | **Core definitions.** Core traits, data structures, APIs, Cargo features and the direction of dependencies are defined. | Owner | Binding |
| ARC-03 | **Pure core.** The core performs no external I/O and no process management, reads no environment variable, and has no UI dependency. | A | Keep |
| ARC-04 | **One-way dependencies.** Dependencies run one way, from consumers to the core, without cycles. | A, B, C | Keep |
| ARC-05 | **One engine, many representations.** The same engine evolves every representation, and representations can be swapped. | A, B, C | Keep |
| ARC-06 | **Not too fine.** The split is not so fine that it overwhelms new users. | B, C | Keep |
| ARC-07 | **Opt-in weight.** Heavy functionality is optional through Cargo features: parallelism, serialization and schema validation, external adapters, telemetry output. | A, B | Keep |
| ARC-08 | **Additive features.** Enabling a feature never breaks a crate that depends on gefe. | C | Keep |
| ARC-09 | **Only needed dependencies.** Each binary carries only the dependencies it needs. Server and control dependencies stay on the governed side. | A | Keep |
| ARC-10 | **Independent representations.** No representation crate depends on another. | C | Keep |
| ARC-11 | **Facade crate.** One facade crate re-exports the user-facing API, with a prelude and default features. | C | Keep |

Notes:

- **ARC-07.** One feature exists: `artifact`, on the library `gefe`. Parallelism needs none, because it brings no dependency (ADR-0015, ADR-0018).
- **ARC-08.** SRC-C itself breaks this rule: it adds `Send + Sync` bounds to public traits "when parallel execution is enabled" (NFR-CONC-01). A bound must not depend on a feature.
- **ARC-11.** The library `gefe` is the facade, with a prelude. It has one feature, `artifact`, which is off by default, so the default build has no third-party dependency (ADR-0018). The command is a crate of its own (ADR-0002).

### ENG: Evolutionary engine

| ID | Requirement | Origin | Status |
|---|---|---|---|
| ENG-01 | **Shared engine.** One evolutionary engine serves GA and every GP representation. | Owner | Binding |
| ENG-02 | **Several strategies.** Several evolutionary strategies are supported. | Owner | Binding |
| ENG-03 | **Generation loop.** The engine provides population management, selection, crossover, mutation, evaluation, replacement, elitism, stop conditions and hooks. | A, B | Keep |
| ENG-04 | **Representation-agnostic.** The engine contains no detail of any representation. | A, B, C | Keep |
| ENG-05 | **Stepwise execution.** A run can be advanced one generation at a time and inspected between steps, or run to a stop condition. | A, B, C | Keep |
| ENG-06 | **Generational and steady-state.** Both replacement modes are available. | B | Keep |
| ENG-07 | **Stop conditions.** Stop conditions combine: generation limit, evaluation limit, stagnation limit, fitness target, elapsed time, cancellation. | A, C | Keep |
| ENG-08 | **Stop reason.** Every run ends with an explicit stop reason, and returns its results whether it completed, reached a limit or was cancelled. | A, C | Keep |
| ENG-09 | **Elitism invariant.** With elitism, the best fitness never gets worse from one generation to the next, and the optimization direction is never inverted. | A | Keep |
| ENG-10 | **Direction.** Each objective is maximized or minimized by configuration. Users do not negate values. | C | Keep |
| ENG-11 | **Valid fitness.** A fitness value is validated. A NaN never enters an ordering. | A, C | Keep |
| ENG-12 | **Invalid individuals.** A failed evaluation makes an invalid individual, not a failed run. Invalid individuals are counted and reported. | A | Keep |
| ENG-13 | **Several objectives.** Fitness may have several objectives, and a Pareto front can be computed. | Owner, A, B, C | Keep |
| ENG-14 | **Typed errors.** Public APIs return typed errors with flat, actionable variants. | C | Keep |
| ENG-15 | **Configuration checked first.** An invalid configuration is rejected before a run starts, naming the field and the reason. | A, C | Keep |
| ENG-16 | **Cooperative cancellation.** A cancel request takes effect at defined points, can be repeated without harm, and always ends in a terminal state with the best result so far. | A, B, C | Keep |
| ENG-17 | **Parallel evaluation.** Fitness evaluation can run in parallel. | A, B, C | Keep |
| ENG-18 | **Checkpoint and resume.** A run's population and random state can be saved and resumed. An incompatible resume fails cleanly. | A, B, C | Backlog |
| ENG-19 | **Allocation discipline.** Buffer recycling, single-walk recombination, partial selection of elites, an optional fitness cache, and a threshold below which evaluation stays sequential. | C | Backlog |
| ENG-20 | **Bounded growth.** Every collection that grows during a run (archives, histories, lineage, caches) has a bound. | Architect | Add |

Notes:

- **ENG-02.** Three schemes on one engine: generational with elites, parents plus offspring, and offspring only (ADR-0005). Further strategies and their order are Q-34.
- **ENG-06.** Steady-state replacement is the scheme "parents plus offspring" with few offspring. It needs no mode of its own (ADR-0005).
- **ENG-08.** The sources use three different sets of stop reasons (conflict X-33).
- **ENG-12.** SRC-B aborts the run on any violation (SAF-11), and SRC-C raises an engine error on a NaN fitness. SAF-19 settles the difference.
- **ENG-13.** The owner asks for Pareto fronts (T7). The first front is the one of symbolic regression, kept by an archive beside the search (ADR-0014). The standard engine ranks objectives by priority (ADR-0007). Engines that select by dominance are GA-09.
- **ENG-16.** SRC-C also lists cancellation as an error variant (C4.1). Here it is a stop reason that carries results (conflict X-07).
- **ENG-17.** Where it lives, and whether it is on by default, is Q-16.
- **ENG-18.** No owner direction asks for it. A resumed run must equal an uninterrupted one, or the difference must be stated.
- **ENG-19.** Optimizations. Each needs a measurement before it is adopted (QLT-03).

## Algorithms and representations

### GA: Genetic algorithms

The owner asks for a working GA first. The detail below comes almost entirely from SRC-C, which was written without the requirements, so most of it is backlog.

| ID | Requirement | Origin | Status |
|---|---|---|---|
| GA-01 | **GA foundation first.** A working genetic algorithm on the shared engine is the first implementation goal. | Owner | Binding |
| GA-02 | **First slice.** A fixed-length real-valued genotype with one-point crossover and random mutation, verified on a function with a known optimum. | B | Keep |
| GA-03 | **Standard genotypes.** Binary; bounded numeric; per-gene bounds of mixed kind; finite alphabet; permutation. | C | Keep |
| GA-04 | **Domain mapping.** A codec maps a genotype to a domain type, and the fitness function evaluates the domain type. | C | Keep |
| GA-05 | **Operator compatibility.** An operator that would break a genotype's invariants, such as uniform crossover on a permutation, is rejected at compile time. | C | Change (Q-12) |
| GA-06 | **Selection and survival.** Parent selection: elite, tournament, roulette wheel, rank. Survivor policies: fitness, age, (μ+λ), (μ,λ), deterministic crowding. Optional elitism and parsimony pressure. | A, C | Keep |
| GA-07 | **Mutation modes.** Random, range, scaled range, step, scaled step, discrete. Adaptive crossover and mutation probabilities. | C | Backlog |
| GA-08 | **Other search engines.** Exhaustive enumeration for small spaces; hill climbing; an island model with migration. | C | Backlog |
| GA-09 | **Multi-objective engines.** NSGA-II and NSGA-III. Later: differential evolution, ALPS, MOEA/D, SPEA2, CMA-ES. | C | Backlog |
| GA-10 | **Population resets.** Mass extinction, genesis, degeneration and deduplication when the search stagnates. | C | Backlog |

Notes:

- **GA-03.** Decided with the plan on 2026-12-15 (D-13). The objective is kept. The first set is bit strings, real vectors, integer vectors and permutations (ADR-0013, ADR-0031). Bounds of mixed kind in one genotype and finite alphabets would stay in the backlog.
- **GA-04.** It is the mapping of the core model: a step of its own, which can fail (ADR-0004). Where the genotype is already the domain type, none is written (ADR-0013).
- **GA-05.** The objective is kept. An operator is implemented only for the genotypes it is valid for, so an invalid pairing does not compile. No marker trait is needed (ADR-0013).
- **GA-06.** Decided with the plan on 2026-12-15 (D-13). The objective is kept. The first set is tournament selection, and the three schemes of the engine: generational with elites, parents plus offspring, and offspring only (ADR-0005, ADR-0031). Roulette wheel and rank selection, age, crowding and pressure on size would stay in the backlog.

### GP: Genetic programming

| ID | Requirement | Origin | Status |
|---|---|---|---|
| GP-01 | **Four representations.** GP is supported in tree, linear, grammar and graph form. | Owner | Binding |
| GP-02 | **Order.** Tree-based GP follows the GA foundation. The other representations follow tree GP and symbolic regression. | Owner | Binding |
| GP-03 | **Closure.** After any sequence of crossover and mutation, an individual stays within its limits (depth, node count, instruction count) and within its type and grammar constraints. | A, B, C | Keep |
| GP-04 | **Bloat control.** Hard size limits and complexity penalties. Oversized individuals are rejected or removed. | A, B, C | Keep |
| GP-05 | **Safe mapping.** Mapping any genotype to a phenotype never panics. It returns a phenotype, an explicit error or an invalid marker. | A | Keep |
| GP-06 | **Round trip.** Saving and restoring a genotype or an expression preserves its structure and meaning. | A | Keep |
| GP-07 | **Checkable invariants.** A representation states its invariants in a form that tests can check. | B | Keep |
| GP-08 | **Tree GP.** Expression trees with constrained crossover and mutation, and an interpreter. | A, B | Keep |
| GP-09 | **Tree operators.** Initialization: full, grow, ramped half-and-half. Variation: subtree crossover; subtree, point and hoist mutation. | C | Keep |
| GP-10 | **Primitive sets.** Functions of any arity, ephemeral random constants, and built-in arithmetic and boolean sets. | C | Keep |
| GP-11 | **Strong typing.** Terminals, argument slots and return values carry types. Initialization and variation produce only well-typed trees. | A, C | Backlog |
| GP-12 | **Flat trees.** A tree is one contiguous postfix array, evaluated by a loop over a stack, without recursion. | C | Keep |
| GP-13 | **Linear GP.** Register-based instruction sequences with a small virtual machine. | A, B | Keep |
| GP-14 | **VM safety.** The virtual machine never reads or writes outside its registers, stack or arrays, and never exceeds its instruction limit. | A | Keep |
| GP-15 | **Grammar GP.** A grammar constrains individuals, and operators preserve validity. | A, B | Keep |
| GP-16 | **Grammar input.** Grammars are given in a defined format and parsed as untrusted input. | B | Keep |
| GP-17 | **Graph GP.** Programs can be represented as graphs. | Owner, A, B | Keep |
| GP-18 | **Cartesian GP.** A node grid with input, computation and output zones; active-node tracking; point, single-active, split-point and multi-n mutation; node-level crossover; (1+4) and (μ+λ) evolution strategies with neutral search. | C | Backlog |
| GP-19 | **CGP extensions.** Acyclic connections beyond feed-forward; five reorder strategies; strongly typed CGP. | C | Backlog |
| GP-20 | **Graph library and neural architectures.** Graph GP is built on a graph library and covers neural architectures. | B | Decline |
| GP-21 | **No candidate-deep recursion.** No operation on a candidate (evaluate, copy, drop, compare, hash, save, print, simplify) recurses to a depth that depends on the candidate. | Architect | Add |

Notes:

- **GP-05.** SRC-B calls the mapping trivial; in SRC-C decoding cannot fail (conflict X-05).
- **GP-06.** Met for expressions first: a program read back from its structured form or its text is the same program (ADR-0010). Genotypes are stored when checkpoints are (ADR-0017).
- **GP-11.** The tree storage carries sorts from the start, because grammar GP is built on them. Sorts of the user's own, as a public feature, stay in the backlog (ADR-0011).
- **GP-12.** Adopted for safety: no operation on a tree recurses (GP-21). SRC-C argues by performance and says it has no measurement; no speed is claimed (ADR-0011).
- **GP-16.** The format is a tree grammar in a text form of gefe's own: each alternative is an expression pattern with holes. The concrete syntax is fixed with the milestone that implements it (ADR-0012).
- **GP-17.** The owner asks for a graph representation. Its form is the Cartesian one, which cannot contain a cycle (ADR-0012).
- **GP-18.** The Cartesian form is adopted for GP-17, with point mutation and the engine's scheme of parents plus offspring (ADR-0012). The further operators of this row stay in the backlog, and are in no milestone (ADR-0031).
- **GP-20.** Declined by ADR-0012. The graph form is the Cartesian one, which needs an array and no library. Neural architectures are a non-goal (N-08).

### EVL: Evaluation

| ID | Requirement | Origin | Status |
|---|---|---|---|
| EVL-01 | **Defined everywhere.** Evaluation is defined for every input. Division by zero, overflow, underflow, non-finite values, empty input and extreme ranges yield a defined penalty, error or fallback, never undefined behavior or a crash. | A, B | Keep |
| EVL-02 | **Step budget.** Evaluation always stops within its step budget. Lowering a budget, even to zero, never leads to non-termination. | A | Keep |
| EVL-03 | **Time limit per evaluation.** An evaluation is aborted when it exceeds a time limit. | A, B | Change (EVL-09) |
| EVL-04 | **Pure evaluators.** Evaluators have no side effects and no access to the network, files or external tools. | A, B | Keep |
| EVL-05 | **Deterministic fitness.** The same candidate and the same input give the same fitness. | B | Keep |
| EVL-06 | **Isolation of foreign evaluators.** Evaluators that run external code run isolated: in a separate process with operating-system limits, or in a WebAssembly runtime. | A, B | Change (Q-45) |
| EVL-07 | **User fitness functions.** A user supplies a fitness function through the Rust API with little ceremony. Closures are accepted. | B, C | Keep |
| EVL-08 | **Common metrics.** Common fitness functions and error metrics are provided. | A, B | Keep |
| EVL-09 | **Bounded by construction.** Built-in evaluation is total and bounded by construction: closed primitive sets, checked arithmetic, a step budget and size limits. Wall-clock limits apply to jobs. | Architect | Add |
| EVL-10 | **Stated answers.** A caller can state what an evaluator has to give: a candidate with its value, or two candidates with their order. A run evaluates what was stated before its first generation, and does not start when an answer differs. Every result states how many answers were stated. | Architect | Add |
| EVL-11 | **Asked twice.** The drivers evaluate a fixed, small number of candidates a second time, and compare the whole answer bit for bit. A difference ends the run as a broken contract, with no result. These check evaluations are counted by themselves, and every result states their number. | Architect | Add |

Notes:

- **EVL-03.** A process cannot stop its own computation by the clock: the means SRC-B names do not interrupt anything (source materials review, section 3). Built-in evaluation is bounded by steps instead, and the clock limits the job.
- **EVL-04.** Holds by construction for built-in evaluators. For user-supplied code it is a documented contract: the checks of ADR-0037 look at what an evaluator returns, and at nothing that it does besides (D-08).
- **EVL-05.** For user-supplied functions this is a documented contract, which gefe cannot enforce. The drivers of the library check a part of it in every run, by evaluating a sample of candidates twice (EVL-11, ADR-0037).
- **EVL-06.** Decided with D-08 on 2026-12-15: evaluation in a worker process is a milestone of its own (ADR-0037). The row is met more narrowly than it reads: isolation is a driver that the caller chooses, and a run inside the process stays as it is. Its design is open (Q-45, Q-46), a limit on memory is not certain, and a WebAssembly runtime stays out. Until it exists, governed execution takes no code of the user's own (SAF-29).
- **EVL-10.** Decided with D-08 on 2026-12-15, after the owner asked for guards against a user's mistakes (ADR-0037). It is the one check on whether an evaluator is right, and it checks what the caller states.
- **EVL-11.** Decided with D-08 on 2026-12-15 (ADR-0037). It finds an evaluator that keeps state or draws random numbers of its own, which would otherwise break the reproducibility promise without a sign (EVL-05).

### SR: Symbolic regression

All examples in SRC-A are symbolic regression. That makes this area the best specified, and the one most likely to bend the design toward itself (PRN-10).

| ID | Requirement | Origin | Status |
|---|---|---|---|
| SR-01 | **Symbolic regression.** Symbolic regression is supported, after tree GP. | Owner | Binding |
| SR-02 | **Data input.** Features and target come from memory through the Rust API, and from CSV or JSON files through the CLI. | A | Keep |
| SR-03 | **Several candidates.** A result lists several candidates of differing complexity, not only the most accurate. | A | Keep |
| SR-04 | **Candidate record.** Each candidate carries a readable expression, its structure, its complexity, its training and validation error, and its validation results. | A | Keep |
| SR-05 | **Held-out data.** Data is split into training, validation and, where used, test sets. Errors are reported per set. | A | Keep |
| SR-06 | **Simplification.** Expressions are simplified for reading: constant folding and algebraic rules. Raw and simplified forms are both available. | A, B | Keep |
| SR-07 | **Meaning preserved.** Simplification does not change what an expression computes. | A | Keep |
| SR-08 | **Complexity limit.** A maximum complexity can be set, and complexity is reported. | A | Keep |
| SR-09 | **Benchmark sets.** Symbolic regression is checked on Keijzer-6, Koza-3, Nguyen-7 and Pagie-1; boolean synthesis and classification on standard sets. | C | Keep |
| SR-10 | **Reproducible split.** The assignment of rows to training, validation and test sets is fixed by a seed and recorded. | Architect | Add |
| SR-11 | **One definition.** The expression that is validated, shown and exported is one and the same. A simplified form offered for adoption is validated itself. | Architect | Add |

Notes:

- **SR-02.** Files are read as CSV, by a strict reader. JSON input is deferred (ADR-0020).
- **SR-07.** "The same" needs a definition under floating-point arithmetic (Q-15).
- **SR-08.** No source defines the measure. The values in SRC-A's example fit neither node count nor operator count (investigation, check 6). The measure is defined in ADR-0010: the number of operations, inputs and constants of the expression written out in full.
- **SR-09.** Decided with the plan on 2026-12-15 (D-13). The objective is kept. Symbolic regression is checked on a fixed set of formulas, with data generated from a seed. A problem carries a published name only after its definition was compared with the publication, and gefe bundles no data from a third party (ADR-0031, ADR-0032). Boolean synthesis and classification would stay in the backlog.
- **SR-10.** The seed is the split's own, apart from the seed of the search, so that runs with different seeds work on the same rows (ADR-0014).

## Governed execution

### GRD: Guardrails and validation

| ID | Requirement | Origin | Status |
|---|---|---|---|
| GRD-01 | **Guardrails.** Limits on complexity, depth, step count and value ranges, and safe operations. | A | Keep |
| GRD-02 | **Gate kinds.** Syntax and safety; finiteness; output range; domain rules (ranges, signs, monotonicity, forbidden conditions); held-out error; outliers; extrapolation. | A | Keep |
| GRD-03 | **Gate reports.** Each gate reports pass or fail, with concrete examples of violations. | A | Keep |
| GRD-04 | **Results per candidate.** Validation results are attached to each candidate. | A | Keep |
| GRD-05 | **Mandatory gates.** In governed execution the mandatory gates are set by policy and cannot be skipped. | Owner, A | Binding |
| GRD-06 | **Guardrails in the result.** The guardrail settings in effect and the counts of violations are part of every result. | A | Keep |
| GRD-07 | **Declared domain.** A policy declares, for each input, the interval in which a result is meant to be used. The data lies within it, gates check it at domain points, and every rule that leaves gefe carries it. | Architect | Add |
| GRD-08 | **Held-out rows from the policy.** In governed execution, the gates that measure error judge a candidate on the rows of a file that the policy names by its digest. Nothing in a request chooses them, and the gate on them is mandatory for a problem with data. | Architect | Add |

Notes:

- **GRD-02.** Seven gates in a fixed order: structure, defined, range, rules, holdout, outliers, extrapolation (ADR-0024).
- **GRD-03.** A third outcome, `not_run`, marks a gate whose dependency did not pass. An example names a row of data by its number (ADR-0024).
- **GRD-05.** SRC-A once allows skipping "if exceptionally permitted" (A10§2). The owner's direction excludes such a switch (conflict X-16). No field, option or state for it exists (ADR-0024).
- **GRD-07.** Without a declared domain, the claim "valid where the data was" is never stated, and a rule would leave without its range (ADR-0023, ADR-0024, ADR-0027).
- **GRD-08.** Answers threat TH-47: a requester who tries seeds until the measure of error on the held-out rows looks good. The rows judge a candidate. Whoever chooses between candidates or between jobs by them has used them for that choice, and gefe counts neither (ADR-0023, ADR-0024).

### JOB: Job execution

| ID | Requirement | Origin | Status |
|---|---|---|---|
| JOB-01 | **Job states.** A job has a defined state machine, and its progress can be queried. | A | Keep |
| JOB-02 | **Time limit and cancellation.** A whole job has a time limit and can be cancelled. Cancel and query can be repeated without harm. | A, B | Keep |
| JOB-03 | **Parameter limits.** Limits apply to concurrency, generations, evaluations, duration, candidates and memory. | A | Keep |
| JOB-04 | **Policy and request.** A policy declares the permitted maxima and the mandatory gates. A job request beyond the policy is rejected or reduced to the cap. | A | Keep |
| JOB-05 | **No relaxation field.** The governed configuration has no field that disables validation or guardrails. Limits can only be tightened. | Owner, A | Binding |
| JOB-06 | **Validated requests.** A job request is validated against its schema before it runs. | A | Keep |
| JOB-07 | **Job records.** A job emits its state transitions, candidates, validation results and audit data. | A | Keep |
| JOB-08 | **Worker isolation.** Evaluation runs in isolated workers or processes. | A | Change (Q-45) |
| JOB-09 | **Consistent after interruption.** A cancelled or crashed job leaves records that are consistent and visibly incomplete, never a truncated record that reads as complete. | Architect | Add |
| JOB-10 | **Policy identity.** A policy is named together with the digest of its file: when a job is started or previewed, when a review is opened, and when a bundle is checked on receipt. The digest is recorded with every governed result and shown in every summary. | Architect | Add |
| JOB-11 | **No defaults in governed files.** A job file states every setting and every limit, and says of a limit that it does not use that it is not used. A policy states every maximum. Neither has a default or an absent field, and a policy has no value that means "unlimited". | Architect | Add |

Notes:

- **JOB-02.** The time limit bounds the search, and validation is bounded by its cost. A stop request is a file beside the job directory: the command places it only where a job is at work, and a second request changes nothing (ADR-0022, ADR-0026).
- **JOB-03.** The owner names memory limits (T3). A process cannot cap the memory of a single evaluation. Admission computes an upper estimate of gefe's own data and refuses a job above the policy's maximum; a real cap needs the operating system (ADR-0022).
- **JOB-04.** A request beyond the policy is rejected, with every violation listed. Nothing is reduced (ADR-0023).
- **JOB-08.** Decided with D-08 on 2026-12-15: a milestone of its own (ADR-0037), with its design open (Q-45, Q-46). Whether the runner of a governed job evaluates in worker processes is part of Q-45, so the row is not met as it reads until that is answered. A job is described completely by its files, so a supervising process can start the runner as a child (ADR-0021).
- **JOB-09.** A directory verifies in each state in which a job can end, and holds the files of that state. A directory without a manifest is not verified, and reads as at work or as interrupted (ADR-0026).
- **JOB-10.** Answers threat TH-35, which the investigation left open, as far as gefe can: whoever relies on a result states the policy they rely on (ADR-0023).
- **JOB-11.** What ran can then be read from the request alone. A job always has a generation limit and a time limit (ADR-0022, ADR-0023).

## Records

### REP: Reproducibility

Every source asks for reproducibility and none defines it. Rows REP-09 to REP-13 are the architect's attempt to make the requirement exact.

| ID | Requirement | Origin | Status |
|---|---|---|---|
| REP-01 | **Reproducibility.** Runs are reproducible. Reproducibility is verified at each release review. | Owner | Binding |
| REP-02 | **Same seed, same run.** The same seed, input and configuration give the same generations, selections, best individual and stop reason. | A | Keep |
| REP-03 | **Explicit generator.** Every random choice draws from a seeded generator that is passed explicitly. | B, C | Keep |
| REP-04 | **No ambient generator.** Library code never uses a thread-local or global generator. | C | Keep |
| REP-05 | **Seed always known.** The seed is part of every result. When the user gives none, the seed actually used is reported. | A | Keep |
| REP-06 | **Parallel determinism.** Parallel execution gives bit-identical populations and fitness histories from run to run. | C | Keep |
| REP-07 | **Run record.** Each result records seed, configuration, versions (engine, operators, guardrail settings, data), time, stop reason and validation results. | A, B | Keep |
| REP-08 | **Seeded standard generators.** Randomness comes from `StdRng` or `SmallRng` seeded with a 64-bit value. Results are identical "given the same seed and hardware". | B, C | Change (REP-10) |
| REP-09 | **Reproducibility promise.** A run is determined by four things: the gefe version, the configuration, the data and the seed. With the same four, the result is the same on every supported platform and for any number of threads. Another gefe version may give other results, and the release notes say when. | Architect | Add |
| REP-10 | **Named, portable generator.** The generator algorithm is named, portable and recorded in every result. Changing it is recorded as a reproducibility-breaking change. | Architect | Add |
| REP-11 | **Streams per logical unit.** Random streams belong to logical units (an individual, an operation), never to threads. A result does not depend on the number of threads. | Architect | Add |
| REP-12 | **Count-based replay.** A run stopped by the clock reports the generations and evaluations it completed, so that it can be repeated exactly with a count limit. | Architect | Add |
| REP-13 | **No hidden inputs.** No result depends on hash-map iteration order, memory addresses or the clock. A stop by time limit is the one exception, and it is reported. | Architect | Add |
| REP-14 | **Math functions in software.** Built-in evaluation computes math functions in software, so that a result does not depend on the platform's math library. The same functions are offered to evaluators that users supply. | Architect | Add |
| REP-15 | **Floating-point environment.** Results are promised for the default floating-point environment: rounding to nearest, with subnormal numbers. Every driver checks for it before a run, and every worker before its first evaluation, and a run gives no result where the check sees a difference. | Architect | Add |
| REP-16 | **Versions and results.** Releases with the same first two numbers compute the same results. A release that changes a result changes the second number, and says what changed. A build between two releases carries a version that says so. | Architect | Add |

Notes:

- **REP-06.** SRC-C derives child generators "per thread or per individual". Per thread breaks this requirement; see REP-11.
- **REP-08.** Both generators are documented as non-portable: their algorithm may change in any release (source materials review, check 2).
- **REP-09.** The owner's decision D-03, option d. The promise is published for a platform only when tests on that platform demonstrate it.
- **REP-10.** A named generator is not enough: the sampling routines built on it determine results too (investigation, check 4).
- **REP-12.** What is reported is the number of the last completed generation, and the repeat takes it as its generation limit (ADR-0005).
- **REP-14.** Follows from D-03. The platform's functions gave different results in two builds on one machine (investigation, check 9).
- **REP-15.** A host program can change the environment of a thread, and results then change without a word. The check sees the moments at which it runs, not what happens between them. Rust itself assumes the default environment, so a program that changed it is outside what the language defines: the check is a help against a mistake, and no guarantee (ADR-0029).
- **REP-16.** The promise of REP-09 holds for one gefe version. This row says which versions count as one for it: those of one version line. Decided with the plan on 2026-12-15 (D-13, ADR-0034).

### TEL: Telemetry

| ID | Requirement | Origin | Status |
|---|---|---|---|
| TEL-01 | **Generation statistics.** Per generation: best, median, worst and average fitness; size; diversity. | Owner, A, B | Keep |
| TEL-02 | **Run metrics.** Time per generation, number of evaluations, memory used. | B | Keep |
| TEL-03 | **Hooks.** Lifecycle hooks with no-op defaults let a caller observe a run. | A, C | Change (Q-17) |
| TEL-04 | **Silent libraries.** Library crates emit nothing unless an observer is attached. Applications install the logger. | C | Keep |
| TEL-05 | **Logging.** Log messages carry timestamps and optional structured fields. Sensitive information is kept out. | B | Keep |
| TEL-06 | **Telemetry backends.** Tracing, metrics, OpenTelemetry, Prometheus. | B, C | Backlog |
| TEL-07 | **Provenance.** Each candidate records the generation that found it, an outline of its ancestry and operators, and the counts of skipped or penalized evaluations. | A | Keep |
| TEL-08 | **Cost of observation.** Observation costs nothing measurable when it is not used. | C | Keep |

Notes:

- **TEL-01.** The owner asks for fitness progression and diversity (T7). No source defines a diversity measure. The first measure is the number of distinct fitness values among valid individuals (ADR-0016).
- **TEL-02.** Time is measured by the driver, because the core layer has no clock. Memory use is not measured in the first design: the standard library has no portable way to ask for it (ADR-0016).
- **TEL-03.** The objective is kept: a caller can observe a run. The means is the report that every generation returns, and one observer in the run driver. The engine calls no foreign code, so there are no hooks (ADR-0016).
- **TEL-05.** The commands write progress lines and records; the libraries write nothing. Kept out of both: data rows, file contents, environment variables, and paths beyond a file name (ADR-0016, ADR-0017).
- **TEL-08.** SRC-C says "zero". A check per hook remains; the requirement is that it cannot be measured. The measurable form, from the plan: the pass that builds a generation report takes at most 5% of the engine's own time for a generation, at three sizes of population (ADR-0032).

### ART: Artifacts and output

| ID | Requirement | Origin | Status |
|---|---|---|---|
| ART-01 | **Structured results.** A run's result is a structured, versioned artifact: status, stop reason, seed, generations, evaluations, elapsed time, guardrail settings, invalid counts, and ranked candidates with metrics and validation. | A | Keep |
| ART-02 | **Two forms.** The same result is available as a summary for people and as structured data for machines. | A, B | Keep |
| ART-03 | **Formats.** JSON for results; CSV or JSON lines for per-generation logs; binary snapshots where needed. | A, B | Keep |
| ART-04 | **Schema as contract.** The artifact schema is the contract between producers and consumers. A consumer can be replaced without touching a producer. | A | Keep |
| ART-05 | **Data for views.** Artifacts carry what the views need: Pareto front, generation history, evaluation points, constraint-check results. | A | Keep |
| ART-06 | **Nothing hidden.** Stop reasons and counts of skipped or invalid candidates are always shown. | A | Keep |
| ART-07 | **Identity by hash.** Artifacts and data sets are identified by identifiers and hashes. | A | Keep |
| ART-08 | **Write once.** An artifact is not changed after it is written. | A | Keep |
| ART-09 | **Standard packaging.** Candidates, Pareto fronts, provenance and review summaries are packaged in one standard form. | A | Keep |
| ART-10 | **Format rules.** Every persistent format has a version, a rule for a reader that meets an unknown version (reject), and a canonical byte form for hashing. | Architect | Add |
| ART-11 | **Stable machine output.** Machine-readable output uses fixed identifiers and does not depend on the locale. | Architect | Add |
| ART-12 | **No data in artifacts.** No artifact, record or bundle contains a row of the user's data. Where a row has to be named, as in the report of a gate, it is named by its number in its file. | Architect | Add |
| ART-13 | **Readable by its own reader.** Whatever gefe writes, its own reader accepts. A run that would write more than a reader's limits allow is refused before it starts. | Architect | Add |

Notes:

- **ART-03.** JSON for results; JSON Lines for progress and records. No binary format in the first design (ADR-0017).
- **ART-05.** An artifact contains no row of the user's data. A view that needs data points reads the data file again, and checks its digest first (ADR-0017).
- **ART-08.** SRC-A says "near-immutable". A file is created once and never opened for writing again. What a local tool can give beyond that is detection (ADR-0026).
- **ART-12.** Answers threat TH-36, which the investigation left open (ADR-0017, ADR-0024, ADR-0027). A view of data points, such as a residual, is drawn from the data file itself, which its reader gives (ART-05). Text that a person writes, such as a note, a rationale or a memo of a review, is recorded as written and travels in a bundle: what it says is that person's (ADR-0025).
- **ART-13.** A long run would otherwise end with a result that gefe itself refuses, or with a full disk (threat TH-45, ADR-0022).

## Interfaces

### CLI: Command line and installation

| ID | Requirement | Origin | Status |
|---|---|---|---|
| CLI-01 | **Quick-start CLI.** A quick-start command line exists, and it does not weaken production safety. | Owner | Binding |
| CLI-02 | **Minutes to a first result.** A first-time user installs gefe, runs it and reads a result within minutes. | Owner | Binding |
| CLI-03 | **Zero configuration.** A first run needs no configuration: presets supply population, generations, operators, seed and stop conditions. | A | Keep |
| CLI-04 | **Bundled samples.** Self-contained sample problems run with one command and no external data. | A | Keep |
| CLI-05 | **Short by default.** Default limits are small: a first run ends within seconds to tens of seconds and cannot hang for long. | A | Keep |
| CLI-06 | **Readable result.** A run prints the best candidate, the progress of the score, the stop reason and the validation result. | A | Keep |
| CLI-07 | **Own data.** A command fits the user's data: input file, target column, limits in seconds and generations, seed, output format, output file. | A | Keep |
| CLI-08 | **Summary layout.** One screen: status and reason; seed, generations, evaluations and elapsed time; guardrails; ranked candidates; checks. | A | Keep |
| CLI-09 | **All algorithms.** The CLI runs GA and each GP representation, with operators, population size, generations, seed, thread count, verbosity and output file. | B | Keep |
| CLI-10 | **Exit status.** The CLI exits with a non-zero status when something went wrong. | B | Keep |
| CLI-11 | **Installation.** One binary or a pure Rust crate. No Python runtime, no external service, no special system library. | A | Keep |
| CLI-12 | **Install routes.** `cargo install`; examples in the workspace; prebuilt binaries; container images. | A | Keep |
| CLI-13 | **Configuration files.** Runs and jobs can be configured from files (TOML or JSON). | A, B | Keep |
| CLI-14 | **History and resume.** One command lists past runs. Another resumes a run from a state file. | B | Backlog |

Notes:

- **CLI-02.** The measurable form, from the plan: the first-use path of the guide runs as a script, from a fresh copy of the repository to the first summary, within an allowance of five minutes on the reference platform (ADR-0032).
- **CLI-05.** The measurable form, from the plan: a run with default settings ends within an allowance of ten seconds on one thread of the reference platform, and the caps of the experiment command bound every other run of it (ADR-0022, ADR-0032).
- **CLI-09.** SRC-A's examples cover symbolic regression only. This row keeps GA and every GP representation reachable from the command line (PRN-10). The plan schedules a part of it: a sample for each GA genotype and each GP form, a fit with each GP form, and options for the seed, the population, the limits, the threads, the result file and the form of the output. A choice of operators and levels of verbosity are not scheduled: the Rust API offers every operator. The owner decides that with the plan (D-13, ADR-0031).
- **CLI-12.** Publishing a crate, a binary or an image needs the owner's authorization (CON-09). The plan schedules a part of this row: the repository at a tag, and the package registry on an authorization of its own. Prebuilt programs and container images are not scheduled. The owner decides that with the plan (D-13, ADR-0031, ADR-0034).
- **CLI-13.** Job and policy files are JSON, read by the bounded reader that reads every artifact. The experiment command takes options, or a result file to repeat (ADR-0018, ADR-0019).

### API: Rust API

| ID | Requirement | Origin | Status |
|---|---|---|---|
| API-01 | **Thin Rust API.** A thin, convenient Rust API exists. | Owner | Binding |
| API-02 | **Facade.** A search starts in a few lines through presets and builders, apart from the detailed traits for advanced users. | A | Keep |
| API-03 | **Promotion path.** The facade is a thin layer over the core traits and job specifications. A trial is promoted to governed execution by adding configuration, gates and job control, not by rewriting. | A | Keep |
| API-04 | **Limits in every configuration.** A facade configuration always carries a seed and limits, with safe defaults. | A | Keep |
| API-05 | **Examples.** Examples are provided in the README or an `examples/` directory, and as a tutorial. | B | Keep |
| API-06 | **Composable traits.** Public traits are object-safe or generic, so that parts can be combined. | B | Keep |

Notes:

- **API-04.** Limits have safe defaults and cannot be removed. The seed has no default in the Rust API: it is a required argument, so that repeated runs are not identical by accident (ADR-0019).
- **API-06.** The traits are generic, with static dispatch. Because no method is generic and the random stream is one concrete type, each trait can also be used behind a pointer (ADR-0004).

### VIS: Visualization and viewer

The owner states that visualization matters (SRC-A, exchange 8) and names its content in task prompt 7. SRC-B treats it as optional; that reading is not followed.

| ID | Requirement | Origin | Status |
|---|---|---|---|
| VIS-01 | **Visualization matters.** Visualization and GUI support are part of verifying results. | Owner | Binding |
| VIS-02 | **Independent viewer.** Visualization and human review are separate from the search engine. | Owner | Binding |
| VIS-03 | **Views.** Pareto fronts, fitness progression, diversity, expression trees, prediction curves, residuals and extrapolation behavior. | Owner | Binding |
| VIS-04 | **Comparison and summaries.** Candidates can be compared, and validation is summarized. | Owner | Binding |
| VIS-05 | **Languages.** Any GUI supports several languages. | Owner | Binding |
| VIS-06 | **Testable GUI.** GUI behavior is checked at the cheapest level that can prove it: state logic without a UI, then a headless UI, then the real UI. Layout holds for every text size, language, theme and window size. | Owner | Binding |
| VIS-07 | **Automation hooks.** The window size is set at launch. Every directory the application reads can be redirected. Theme and locale are fixed by its own configuration file. Actions are reachable through the accessibility interface. | Owner | Binding |
| VIS-08 | **Reviewers.** The viewer serves field staff and domain experts who compare, verify and adopt candidates. | Owner | Binding |
| VIS-09 | **Artifacts only.** The viewer reads artifacts: candidates, Pareto fronts, validation reports, generation histories and metadata. | A | Keep |
| VIS-10 | **Static reports.** Reports are generated without a display (SVG, HTML, Markdown or chart data) and can be used in CI and batch work. The same figures can be produced again later. | A | Keep |
| VIS-11 | **Interaction.** Select candidates on the Pareto front, expand expression trees, explore extrapolation with sliders, and overlay several candidates. | A | Keep |
| VIS-12 | **Layout.** A summary band (job identity, reproducibility data, guardrail and validation badges, adoption status) above three panes: Pareto front and candidate list; behavior, fit and extrapolation; validation, provenance and decision. | A | Keep |
| VIS-13 | **Extrapolation view.** The view extends beyond the training range by a chosen amount. With several inputs, one is varied while the others are fixed. | A | Keep |
| VIS-14 | **Two levels of detail.** The display switches between raw detail for experts and a readable form for field staff. | A | Keep |
| VIS-15 | **Review flow.** Check the run's health; narrow candidates from the Pareto front; compare behavior and structure; examine gates and provenance; decide and export. | A | Keep |
| VIS-16 | **Balanced candidates marked.** Candidates that balance simplicity and accuracy are marked. | A | Keep |
| VIS-17 | **Live progress.** The viewer can load progress snapshots of a running job. | A | Backlog |
| VIS-18 | **Viewer technology.** A native toolkit or a browser-based viewer. Either can be replaced, since the artifact schema is the contract. | A, B | Keep |
| VIS-19 | **External tools.** Output can be read by external tools such as notebooks and dashboards. | B | Keep |

Notes:

- **VIS-07.** These rules constrain the choice of toolkit (D-10).
- **VIS-12.** To be checked against PRN-07 when the viewer is designed: the layout shows a great deal at once.
- **VIS-16.** SRC-A calls this the elbow point and gives no definition.
- **VIS-17.** SRC-B puts real-time interaction out of scope (conflict X-31).
- **VIS-18.** By the owner's decision D-10 of 2026-12-15 the toolkit is chosen by a trial against the GUI rules, when the viewer is planned.
- **VIS-19.** This follows from open formats (ART-03). gefe ships no such tool.

### REV: Review, adoption and handoff

| ID | Requirement | Origin | Status |
|---|---|---|---|
| REV-01 | **Records.** Review notes and adoption records are kept. | Owner | Binding |
| REV-02 | **Edited means new.** A candidate modified by a person receives a new identity and is validated afresh. | Owner | Binding |
| REV-03 | **Structured conditions.** Conditional adoption uses structured applicability conditions, fallback behavior and review deadlines. | Owner | Binding |
| REV-04 | **No write to production.** The viewer never modifies production configuration directly. | Owner | Binding |
| REV-05 | **Append-only audit.** Audit records are append-only. | Owner | Binding |
| REV-06 | **Handoff artifacts.** Validated handoff artifacts are provided for existing approval and configuration-management systems. | Owner | Binding |
| REV-07 | **Decision aid.** Recording an adoption deploys nothing. Deployment stays with the existing release and approval flow. | A | Keep |
| REV-08 | **States and verdicts.** Review states: unreviewed, pending, adopted, sent back. Verdicts: adopted, adopted with conditions, rejected. | A | Keep |
| REV-09 | **Decision record.** A record links the job (ID, seed, versions) and the candidate (ID, rank, raw and simplified expression, complexity). It carries hashes of the job artifact and the data set, a snapshot of validation results, and the decision: verdict, reviewer, time, rationale, caveats and comparison notes. | A | Keep |
| REV-10 | **Edit lineage.** An edited candidate records its origin as human-modified, the candidate it derives from, the difference, the editor, the time and the reason. | A | Keep |
| REV-11 | **Validation revoked on change.** Any change to a candidate's expression, coefficients or structure revokes its validated status at once. The same gates run again, and their result is a new snapshot. | A | Keep |
| REV-12 | **Scores kept apart.** An edited candidate does not inherit the search metrics of the original. Reference scores and re-evaluation scores are recorded separately. | A | Keep |
| REV-13 | **Mandatory condition fields.** Applicable range, fallback outside the range, and review deadline are mandatory structured fields. A memo for people is separate. | A | Keep |
| REV-14 | **Gate for conditions.** All gates pass within the applicable range, and the fallback outside it is defined and tested. | A | Keep |
| REV-15 | **Guarded handoff.** Conditions, expression, fallback and deadline are handed over as one rule definition. A receiving system that cannot interpret the guard must reject it. | A | Keep |
| REV-16 | **Locked until validated.** Adoption and export stay locked, in the interface and behind it, until validation of the exact candidate has completed. | A, B | Keep |
| REV-17 | **History kept.** Edits and changed conditions never overwrite earlier judgments or validation results. | A, B | Keep |
| REV-18 | **Handoff patterns.** (A) A pull request to configuration management. (B) A change request or ticket. (C) A self-contained bundle with a checksum. | A, B | Keep |
| REV-19 | **Re-validation on receipt.** Before deployment, the receiving side validates again: schema, basic tests and constraint checks. | A | Keep |
| REV-20 | **Fallback handed over.** The rule or model to return to, and the conditions for retreat, are part of the handoff. | A | Keep |
| REV-21 | **Send-back notes.** A candidate that is sent back carries notes that feed the next search. | A | Keep |
| REV-22 | **Signatures.** Records and bundles are signed. | A, B | Change (REV-26) |
| REV-23 | **Reviewer identity.** Review events record who acted and when. | A, B | Keep |
| REV-24 | **Run ledger.** Each run's configuration and results are appended to a ledger file or a database. | B | Backlog |
| REV-25 | **Tamper-evident records.** Audit records are hash-linked, so that a change or a removal can be detected. Documents call this tamper-evident, never tamper-proof. | Architect | Add |
| REV-26 | **Authority stays outside.** gefe records the identity it is given. Authentication and approval authority stay with the receiving system. | Architect | Add |
| REV-27 | **Given dates.** A deadline is judged against a date that the caller gives. No decision about a deadline reads the clock. | Architect | Add |
| REV-28 | **Bundle identity.** A bundle is identified by the digest of its manifest. The export prints it, the receiving side states it to the check on receipt, and the check prints it again for the receiving system to record. | Architect | Add |
| REV-29 | **Test vectors.** A bundle carries test vectors at points inside, on the border of and outside the domain in which its rule applies, with each expected answer as the exact bits of a number or as `no_answer`. The check on receipt evaluates every one. | Architect | Add |

Notes:

- **REV-01.** Review and handoff are designed for expressions, which are what leaves gefe as a rule. A job whose candidates have another form ends with its verified directory, and has no review in this design (ADR-0025).
- **REV-02.** Met for expressions: review is designed for them (REV-01, ADR-0025).
- **REV-03.** Met for expressions: review is designed for them (REV-01, ADR-0025).
- **REV-05.** gefe only adds records, and has no code that changes one. A file system cannot hold that against its own user, so each record is linked to the one before it, and a change shows to whoever kept the digest of the manifest (REV-25, ADR-0026).
- **REV-06.** Met for expressions: handoff is designed for them. The artifact is a bundle, from which an organization makes what its systems take (REV-01, REV-18, ADR-0027).
- **REV-08.** Two vocabularies from two exchanges (conflict X-20) became one list of four verdicts: adopted, adopted with conditions, sent back, declined. The state of a candidate is read from the events and is never stored. "Pending" is not kept, and "rejected" stays the word for a job that was not admitted (ADR-0025).
- **REV-14.** The gates run again for the narrower domain. What the rule gives outside it is a fixed value or `no_answer`: it is checked when the verdict is recorded and again on receipt, and the test vectors hold points outside (ADR-0024, ADR-0025, ADR-0027).
- **REV-15.** gefe cannot enforce what a receiving system does. A bundle has no form of the rule without where it applies and what it gives elsewhere, and a checker runs on receipt (ADR-0027).
- **REV-18.** The bundle is built: it needs no other system. A pull request or a ticket is made from it by the organization, because gefe talks to no other system (ADR-0027).
- **REV-19.** The check on receipt takes the digest of the bundle that the receiving side expects, verifies the bundle, holds the rule against the verdict, evaluates every test vector, and runs again the gates that need no data. The results that need data are read from the events, and the output says which. It is run with the gefe version that made the bundle (ADR-0026, ADR-0027).
- **REV-20.** What a rule gives where it does not apply is a fixed value, or `no_answer`: the receiving system goes on as before. A second formula as a fallback is deferred (ADR-0025).
- **REV-21.** The notes are the rationale of the verdict `sent_back`. A person reads them and writes the next request: gefe carries nothing into a search by itself (ADR-0025).
- **REV-22.** No source says who holds the keys. gefe signs nothing, because it holds no key. It produces one digest that stands for a directory, and an organization signs that with its own tools and keys (ADR-0026).
- **REV-23.** The identity is whatever is stated, and records call it so; see REV-26.
- **REV-24.** A job is its directory, with its own linked records (ADR-0026). A ledger across jobs, or a database, is revisited when a daemon is scheduled (D-04).
- **REV-27.** Answers threat TH-39, which the investigation left open (ADR-0025).
- **REV-28.** Answers threat TH-33 as far as gefe can. A verdict given after a bundle has left does not reach it. The stated digest is also what holds a bundle to its origin: a bundle that someone put together by hand agrees with itself (ADR-0027).
- **REV-29.** The validated function is the one that gefe's evaluator computes. The vectors show where another implementation differs, at the points they hold (ADR-0027).

### INT: External interfaces

Whether and when gefe gets a network listener is the owner's decision D-04. Until then, the rows that describe one wait.

| ID | Requirement | Origin | Status |
|---|---|---|---|
| INT-01 | **Thin adapters.** CLI, HTTP and MCP are thin adapters over the job layer. | A | Keep |
| INT-02 | **Narrow MCP surface.** MCP tools only start jobs, read progress, fetch candidates and cancel. The search itself runs on the governed side. | A | Keep |
| INT-03 | **Server-side limits.** External requests are validated strictly against a schema. Limits are fixed by policy on the server side. No client can relax a guardrail. | A | Keep |
| INT-04 | **Access control.** Authentication and authorization at the control plane. One client cannot cancel or inspect another's jobs. | A | Decide (Q-41) |
| INT-05 | **Robust to disconnects.** Timeouts and reconnects cause no duplicate job, no inconsistent state and no orphaned worker. | A | Keep |
| INT-06 | **No loose route.** No experiment mode can be reached from an external route. | A | Keep |
| INT-07 | **Daemon.** A daemon accepts jobs from configuration files or a control plane, and applies policy and gates. | A | Backlog |
| INT-08 | **Exporters and service inputs.** Metrics exporters; a web API; problem definitions read from service APIs. | B | Backlog |
| INT-09 | **Language bindings.** Bindings for other languages. | C | Decline |

Notes:

- **INT-02.** Applies when a listener is built (D-04).
- **INT-03.** Applies when a listener is built (D-04).
- **INT-04.** Named by SRC-A, specified by no source. It is designed when a listener is scheduled (D-04).
- **INT-05.** Applies when a listener is built (D-04).
- **INT-07.** No daemon until one is scheduled (D-04). If built, it is a crate and a binary of its own.
- **INT-09.** SRC-C names them only among the things it could not verify. Proposed as a non-goal (N-07).

## Qualities

### SAF: Safety and security

The threats behind these rows are in the [Threat Inventory](threat-inventory.md).

| ID | Requirement | Origin | Status |
|---|---|---|---|
| SAF-01 | **Structural separation.** Casual experiments are structurally separate from governed production execution. | Owner | Binding |
| SAF-02 | **No relaxation switch.** Production execution has no switch that relaxes a guardrail. | Owner | Binding |
| SAF-03 | **Defined safeguards.** Fail-closed behavior, validation gates, audit trails and human-review requirements are defined. | Owner | Binding |
| SAF-04 | **Security review topics.** The security and reliability design covers evaluator isolation, runaway computation, memory and execution limits, unsafe arithmetic, concurrency, cancellation, reproducibility and external API misuse. | Owner | Binding |
| SAF-05 | **Untrusted candidates.** What evolution produces is treated like unverified input. | A | Keep |
| SAF-06 | **Scope, not relaxation.** The experiment side is looser only by scope: sample or small data, short enforced time limits, output kept to local reports. | A | Keep |
| SAF-07 | **Basics always on.** The experiment side keeps time limits, step limits, safe arithmetic and seed recording. | A | Keep |
| SAF-08 | **No bridge.** The experiment binary never connects to a production job store or to a route with external side effects. | A | Keep |
| SAF-09 | **Separate configuration types.** Experiment and governed execution use different configuration types. The first has no production parameter; the second has no relaxation field. | A | Keep |
| SAF-10 | **Fail closed on governed routes.** When a constraint check, a validation gate, configuration validation or a limit setting is defective or fails, the work stops with an error. It never passes by loosening. | A | Keep |
| SAF-11 | **Abort on violation.** On any safety violation (panic, crash, timeout) the run aborts with an error. | B | Change (SAF-19) |
| SAF-12 | **No switch in the core.** The core has no relaxation flag and reads no environment variable. | A | Keep |
| SAF-13 | **Experiment data.** The experiment side handles only synthetic, anonymized or small sample data, never production data. | A | Change (SAF-06) |
| SAF-14 | **Untrusted input.** User-supplied fitness or simulation code, constraint definitions such as grammars, and data from integrations are untrusted. External input passes through safe parsers, and unexpected behavior is logged. | B | Keep |
| SAF-15 | **Trusted operator.** The CLI user and configuration files are trusted. | B | Change (Q-24) |
| SAF-16 | **No unsafe code.** `unsafe` is forbidden in the core and representation crates. | C | Keep |
| SAF-17 | **Documented boundaries.** Trust boundaries are documented. | A, B | Keep |
| SAF-18 | **Least privilege.** Evaluators and hooks get no network or file access. | A | Keep |
| SAF-19 | **Fault classes.** A candidate fault (invalid structure, failed mapping, evaluation error, exhausted budget) is contained, counted and reported, and the run goes on. A system fault (broken invariant, I/O failure, failed gate machinery, invalid configuration) stops the run with an error. | Architect | Add |
| SAF-20 | **Exact guarantee.** The governed guarantee is stated exactly: governed entry points offer no relaxation, and limits only tighten. A program that calls the engine library directly is outside it. | Architect | Add |
| SAF-21 | **Limits and their enforcement.** Each limit is guaranteed by construction, enforced cooperatively at stated points, or declared to need process isolation. The documentation lists every limit with its mechanism. | Architect | Add |
| SAF-22 | **No panic from input.** No input through a public interface (arguments, files, artifacts, job requests) causes a panic, an abort or unbounded use of resources. | Architect | Add |
| SAF-23 | **Escaped output.** Text that comes from data (column names, labels, notes, expressions) is escaped in every report, export and terminal output. | Architect | Add |
| SAF-24 | **Bounded parsers.** Parsers of data, grammars, job requests, artifacts and bundles enforce limits on size and nesting. | Architect | Add |
| SAF-25 | **Panic in supplied code.** A panic in code that a user supplies ends the run as a system fault. It is never counted as a fault of a candidate, and the other workers stop before their next evaluation. | Architect | Add |
| SAF-26 | **Checked sizes.** A size, a count, an index or a cost that comes from input or from a candidate is computed with checked operations and checked conversions. A number that a result depends on has a width that no platform changes. | Architect | Add |
| SAF-27 | **Evidence is a job directory.** Review and handoff accept a candidate only from a job directory that verifies. What a result file says about its own origin is not evidence. | Architect | Add |
| SAF-28 | **Exit status fails closed.** Only exit status 0 is success. For the command that runs a governed job, 0 means that the job ended and that at least one candidate is validated. | Architect | Add |
| SAF-29 | **No code in governed execution.** Governed execution runs gefe's own parts only. Neither its command nor its library accepts an evaluator, an operator, a mapping, a selection, a collector, an observer or a gate of the user's own. | Architect | Add |

Notes:

- **SAF-11.** Right for system faults. A failing candidate is routine in GP and must not end the run (ENG-12).
- **SAF-12.** No code of gefe reads one. Each command installs a panic hook of its own, because the hook of the standard library reads one. One read stays in the standard library, when memory cannot be allocated: it changes what is printed while the process ends, and nothing else (ADR-0029).
- **SAF-13.** Software cannot tell what a file contains. This becomes a documented boundary plus an enforced size limit.
- **SAF-14.** Data and definitions can be validated. Code that runs inside the process cannot; its status is D-08.
- **SAF-15.** SRC-A treats users and their job parameters as of limited trust (conflict X-13). Trust is now stated for each boundary and not for a person: the person at the experiment command is trusted, the requester of a governed job is bounded by the policy, and every file is untrusted (ADR-0021).
- **SAF-16.** Extended to every crate of gefe (ADR-0029).
- **SAF-18.** Built-in evaluators have no such access by construction. For external code it takes isolation (EVL-06).
- **SAF-21.** Four kinds in the end: by construction, at a check, at admission, and outside gefe (ADR-0022).
- **SAF-25.** Answers threat TH-29, which the investigation left open (ADR-0008, ADR-0015, ADR-0021).
- **SAF-26.** Answers threat TH-31, which the investigation left open (ADR-0029).
- **SAF-27.** Otherwise an experiment's result, or a file made by hand, could pass for a governed one (ADR-0021, ADR-0025).
- **SAF-28.** A script that reads the status cannot take a job without a validated candidate for a success. The commands that report on a job directory say by their status that they could report, and print the state in their first line (threat TH-46; ADR-0019, ADR-0024, ADR-0029).
- **SAF-29.** With one such part in its process, a job can promise none of what it promises. Decided with ADR-0021 and D-08 on 2026-12-15. Whether a job takes such code once evaluation in a worker process exists is part of question Q-45.

### VER: Verification

| ID | Requirement | Origin | Status |
|---|---|---|---|
| VER-01 | **Testing strategy.** Testing centers on property-based, regression, deterministic, smoke and stress tests. | Owner | Binding |
| VER-02 | **Limits stated.** The limits of testing and the remaining risks are documented. | Owner | Binding |
| VER-03 | **Tests over proofs.** Assurance of the engine and the evaluators rests on property-based testing and test design, not on formal verification. | Owner | Binding |
| VER-04 | **Tests per milestone.** Every milestone adds unit, property-based and regression tests, and runs formatting, linting, tests and documentation checks. | Owner | Binding |
| VER-05 | **Acceptance criteria.** Every milestone has acceptance criteria. | Owner | Binding |
| VER-06 | **Release review.** A release review verifies: workspace integrity and dependency boundaries; API consistency and documentation; GA and GP correctness; operator and representation invariants; evaluator safety and resource limits; deterministic reproducibility; validation and audit functions; CLI and example usability; performance and regression behavior. | Owner | Binding |
| VER-07 | **Properties.** Property-based tests cover: closure; safe mapping; round trip; simplification; evaluator boundaries; step budgets; seed reproducibility; elitism; cancellation. | A, B | Keep |
| VER-08 | **Regression tests.** Fixed tests pin past defects, boundary cases, known optima and benchmark problems. | A, B | Keep |
| VER-09 | **Smoke tests in CI.** The whole loop runs in CI with few generations and small populations. The experiment binary's samples complete quickly and normally. | A, B | Keep |
| VER-10 | **Workspace-wide.** Property and regression tests of core and guardrails run across the whole workspace. | A | Keep |
| VER-11 | **Stress tests.** Long runs, large populations, many threads and simulated timeouts look for leaks, performance problems and concurrency defects. | A, B, C | Keep |
| VER-12 | **Known limits.** Tests do not prove termination for every input, the absence of rare boundary combinations, the absence of timing-dependent defects, or domain validity. | A | Keep |
| VER-13 | **Proofs for the remainder.** Formal verification or isolation is considered only for small, stable safety boundaries where failure would be catastrophic. | A | Keep |
| VER-14 | **Pass or fail.** Every feature has explicit pass and fail conditions. | B | Keep |
| VER-15 | **CI matrix.** CI runs the tests on every change, with no default features and with all features, with lints treated as errors and a clean advisory check. | B, C | Keep |
| VER-16 | **Benchmarks.** Allocation and throughput benchmarks; scaling over population sizes from 100 to 100,000; a published baseline. | C | Backlog |
| VER-17 | **Standard problems.** GA is checked on Sphere, Rastrigin and Rosenbrock; N-Queens, knapsack and TSP; ZDT and DTLZ. | C | Keep |
| VER-18 | **Monotonic improvement.** Tests show that the best fitness improves monotonically and that the search converges. | B | Decline |
| VER-19 | **Whole-run determinism tests.** Determinism tests compare complete run records, across repeated runs and across thread counts. | Architect | Add |
| VER-20 | **Generator quality.** Property-test generators are measured (sizes, depths, special values) and produce boundary cases on purpose. | Architect | Add |
| VER-21 | **More techniques.** Fuzzing of parsers, an interpreter that detects undefined behavior, and mutation testing of the test suite are evaluated in S3. | Architect | Add |
| VER-22 | **Reference values.** An expected value in a test comes from an independent reference, and the test names it. A value that gefe produced itself is labeled as pinned. | Architect | Add |

Notes:

- **VER-12.** Each limit is answered elsewhere: by construction (EVL-09), by stress tests (VER-11), by validation gates and human review (GRD-02, REV-01). What remains is stated in the testing strategy and put to the owner (D-12).
- **VER-15.** SRC-C adds a feature powerset, a WebAssembly target and a minimum-version job. D-06 settles the target: one job builds the core layer for a target without the standard library (QLT-09). gefe has one feature, so the tests run with it and without it. One job builds and tests with the minimum Rust version (D-09, ADR-0033).
- **VER-16.** Benchmarks with a recorded baseline come with every milestone (QLT-03, ADR-0032). What this row adds stays in the backlog: counts of allocations, and populations up to 100,000.
- **VER-17.** Decided with the plan on 2026-12-15 (D-13). The objective is kept. GA is checked on problems with a known optimum over each of the four genotypes, defined by code in the repository. A problem carries a published name only after its definition was compared with the publication (ADR-0031, ADR-0032). The sets for several objectives would wait for an engine that selects by dominance (GA-09).
- **VER-18.** Neither is a property of an evolutionary run. The valid forms are ENG-09 and a seeded regression on a problem with a known optimum (VER-08).
- **VER-21.** All three are adopted, each for a stated use (ADR-0028).
- **VER-22.** A value typed from memory agrees with a wrong implementation as readily as with a right one (ADR-0028).

### QLT: Performance, portability and dependencies

| ID | Requirement | Origin | Status |
|---|---|---|---|
| QLT-01 | **Performance targets.** Performance is a priority. Targets are set in implementation planning and checked at release review. | Owner | Binding |
| QLT-02 | **Low overhead.** Framework overhead stays low next to the cost of fitness evaluation. | C | Keep |
| QLT-03 | **Measured claims.** Performance claims rest on benchmarks kept in the repository. Targets are set from measured baselines. | Architect | Add |
| QLT-04 | **Minimal dependencies.** Dependencies are minimal. | Owner | Binding |
| QLT-05 | **Pure Rust.** Pure-Rust dependencies are preferred, and no external runtime is required. | A, B | Keep |
| QLT-06 | **Named dependencies.** The sources name rand, rayon and a logging facade for the core; thiserror, smallvec and serde; clap; petgraph; tokio; wasmtime; tracing, metrics and OpenTelemetry; proptest and criterion. | B, C | Change (QLT-08) |
| QLT-07 | **No default features.** Dependencies of core crates are taken without their default features. | C | Keep |
| QLT-08 | **Admission of dependencies.** A dependency is admitted by a recorded decision: need, alternatives, maintenance and license. Advisories and licenses are checked automatically. | Architect | Add |
| QLT-09 | **`no_std` core layer.** The core layer builds with `no_std` and `alloc`: engine, representations and built-in evaluation. One CI job builds it for a target that has no standard library. No embedded platform is promised. | A, C | Keep |
| QLT-10 | **Toolchain.** Minimum Rust version 1.85. `resolver = "3"` is declared in the workspace root. | C | Change (D-09) |
| QLT-11 | **Stated support.** Supported platforms and the minimum Rust version are stated. | Architect | Add |

Notes:

- **QLT-01.** No source gives a number. The plan has four allowances of time and memory, four targets that a measurement can miss, and for each benchmark a recorded baseline with a tolerance. The owner sets a target for each benchmark at the release review of its phase (ADR-0032).
- **QLT-02.** SRC-C reports that fitness evaluation takes over 80% of run time in typical workloads. Not checked. The time of the engine and the driver for each individual and generation is measured and published, and the guide says for which cost of an evaluation it stays below 5% of a run (ADR-0032).
- **QLT-03.** The benchmarks are programs in the repository, with a harness of gefe's own. Their results are recorded with the machine they were taken on (ADR-0032).
- **QLT-06.** Every crate that the sources name has a recorded decision (ADR-0018). Admitted at run time: `clap`, for the commands. Admitted for tests: `proptest`. The others are not admitted.
- **QLT-09.** The owner's decision D-06, option d. Narrower than SRC-C, which asks for WebAssembly and embedded targets as platforms.
- **QLT-10.** The resolver statement is verified (investigation, check 1). The number 1.85 is the source's, and it does not stand. By the owner's decision D-09 of 2026-12-15 the minimum version is not set for good: it is determined flexibly and looked at again as things change. ADR-0036 says how: one stated number at any time, 1.89 at the start.

### DOC: Documentation

The layout of the documentation is fixed by CON-06.

| ID | Requirement | Origin | Status |
|---|---|---|---|
| DOC-01 | **Well documented.** The workspace is well documented. | Owner | Binding |
| DOC-02 | **Kept current.** Documentation is updated with every milestone and verified at release. | Owner | Binding |
| DOC-03 | **Usage documentation.** Examples, a tutorial and API documentation. | B, C | Keep |

## Non-goals

What gefe does not plan or promise. A non-goal can be reopened, by the owner.

From the owner's direction and the sources:

| ID | gefe does not | Basis |
|---|---|---|
| N-01 | Become a tool for symbolic regression only | Owner (TP) |
| N-02 | Adopt or deploy a result by itself. People decide, and deployment stays with the existing release flow | Owner (T7); A9§3, A10§1 |
| N-03 | Offer a switch, mode, flag, environment variable or configuration field that relaxes a guardrail in governed execution | Owner (T3) |
| N-04 | Rely on formal verification as its main means of assurance | Owner (A1q); A1§3 |
| N-05 | Require an external runtime, an external service or a special system library | A4§2 |
| N-06 | Let a user steer a running search interactively | B12 |

Added by the architect, and approved with D-02:

| ID | gefe does not | Reason |
|---|---|---|
| N-07 | Provide bindings for other languages | SRC-C names them only among the things it could not verify. No one asks for them |
| N-08 | Evolve neural networks | Only SRC-B mentions neural architectures, in passing. They are a field of their own, with other evaluators and other costs |
| N-09 | Distribute one run over several machines | No source asks for it. SRC-A names distributed control only as something a first use must not require |
| N-10 | Manage identities, authenticate users or hold approval authority | These belong to the receiving system (REV-26) |
| N-11 | Sandbox arbitrary user code inside its own process | A process cannot contain code that runs inside it. Isolation, where wanted, means a separate process (D-08) |
| N-12 | Run as a hosted service | No source asks for it. A listener for local or internal use is not built until one is scheduled (D-04) |

## Requirements that cannot be tested as written

These rows are kept, but their source wording cannot be turned into a test. Each needs the rewording or the definition named in the last column before it enters a milestone.

| Requirement | Source wording | Why it cannot be tested | Route |
|---|---|---|---|
| CLI-02 | "try within minutes" | No starting point, no machine and no path are defined | Defined in stage S4: the first-use path of the guide as a script, within an allowance of time, measured in CI (ADR-0032) |
| CLI-05 | "seconds to tens of seconds" | The time depends on the machine | Defined in stage S3: caps that are compiled into the experiment command (ADR-0022). Defined in stage S4: defaults that fit a stated allowance of time on the reference platform (ADR-0032). The values come with the milestone that introduces each limit |
| EVL-03 | A timeout of 50 ms per evaluation | A process has no means to interrupt its own computation | Replaced by EVL-09. The cost of an evaluation is known before it runs, and the clock limits the search (ADR-0022) |
| REP-02 | "same seed, same result" | It does not say across what: thread counts, platforms, versions | The reproducibility promise (D-03, REP-09) |
| SR-08 | "complexity" | No measure is defined. The example values are neither node counts nor operator counts | Defined in stage S2: the size of the expression written out in full (ADR-0010) |
| VIS-16 | "elbow point" | No definition | Define the rule, or drop the marker (Q-40) |
| SAF-13 | "never production data" | Software cannot tell what a file contains | A documented boundary plus an enforced size limit (SAF-06) |
| ART-08, REV-05 | "near-immutable", "append-only" | A file on a writable file system can always be rewritten | Defined in stage S3 as what can hold and be tested: gefe writes a file once, only adds records, and a change is detected (REV-25, ADR-0026) |
| PRN-11, QLT-04 | "lightweight", "minimal" | No measure | Defined in stage S2: the core layer has no third-party dependency and no standard library, and both are checked by tools (ADR-0002, ADR-0018) |
| QLT-01 | Performance as a priority | No source gives a number | Defined in stage S4: allowances of time and memory, four targets that a measurement can miss, and for each benchmark a measured baseline with a tolerance (QLT-03, ADR-0032) |
| TEL-01 | "diversity" | Each representation needs its own measure, and none is defined | Defined in stage S2 for every representation: the number of distinct fitness values (ADR-0016). Measures on genotypes are deferred |
| TEL-05 | "sensitive information" | Not defined | Defined in stage S2: what an artifact and a progress line never contain (ADR-0016, ADR-0017) |
| TEL-08 | "zero overhead" | Zero cannot be shown | Defined in stage S4: the pass that builds a generation report, as a share of the time that the engine itself takes, with a stated maximum (ADR-0032) |
| EVL-04, EVL-05 | Evaluators are pure and deterministic | gefe cannot inspect user code | True by construction for built-in evaluation. For a user's own code: a documented contract; for what it returns, the answers that the caller states and a sample that is evaluated twice (ADR-0037); and the reported candidates are measured again (D-08, ADR-0021) |
| REV-15 | The receiving system "must reject" | gefe does not control the receiver | Defined in stage S3: a bundle has no form of the rule without its guard, and a checker runs on the receiving side (ADR-0027) |
| PRN-02 | Interfaces "do not confuse users" | It is a judgment | Each ADR for something a user sees says how it could be misread and what prevents it (D-05). Review criteria for each interface, and first-use tests (S4) |

## Acceptance criteria

Acceptance is defined at three levels.

1. **Requirement.** Each row names how it is verified, in the Verify column of the [Traceability Matrix](traceability.md). A row that cannot be verified as written is listed in the section above.
2. **Milestone.** The owner asks for acceptance criteria for every milestone (VER-05). They are written in stage S4, from the rows assigned to each milestone.
3. **Release.** The release review verifies the nine items of VER-06, and a release candidate carries what CON-17 lists.

At every level, completion is accepted on actual output, never on a report alone (CON-12).

## Changing this page

The owner approved this page as the baseline on 2026-12-14. Since then:

- A Binding row changes only by the owner's decision.
- Any other row changes through an ADR or an RFC that names it. An answer in [Open Decisions](open-decisions.md) moves the rows that wait for it.
- The [Traceability Matrix](traceability.md) repeats every identifier and title, and changes together with this page. Both pages are generated from one set of records by the tools in `docs/tools`, so they cannot disagree.
