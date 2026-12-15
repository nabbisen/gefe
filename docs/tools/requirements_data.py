"""Requirement records. One call per requirement.

r(id, title, text, origin, status, sources, stage, decisions, milestone, verify, note)

- sources: citation keys, separated by spaces. "C2.1:FR-GA-04" cites an identifier inside a section.
  "~A3§2" means "derived from". "S0§5" cites a section of the source materials review.
- status: Binding | Keep | Change:<ref> | Decide:<ref> | Backlog | Decline | Add
- stage: the startup stage that designs the row (S2, S3, S4), "Later" for a row whose design waits
  for a decision that follows the startup, or "—".
- decisions: owner decisions and design questions, separated by spaces, sorted.
- milestone: the milestone of the implementation plan that first meets the row. "M3+" means that
  later milestones add to it. "L": later, in no milestone. "—": not tied to a milestone.
- verify: verification codes, separated by spaces.

The requirements page and the traceability matrix are generated from these records by generate.py.
Edit a record here, never in the generated pages.
"""

REQS = []


def r(id, title, text, origin, status, sources, stage="—", decisions="", milestone="—", verify="", note=None):
    REQS.append(dict(id=id, title=title, text=text, origin=origin, status=status,
                     sources=sources.split(), stage=stage, decisions=decisions.split(),
                     milestone=milestone, verify=verify.split(), note=note))


# ---------------------------------------------------------------- PRN
r("PRN-01", "Design quality",
  "The design ends up clean, safe and secure, robust and sophisticated.",
  "Owner", "Binding", "RULES-G", "—", "", "—", "INS")
r("PRN-02", "No confusion",
  "APIs and user interfaces do not confuse users or invite misunderstanding.",
  "Owner", "Binding", "RULES-G", "—", "D-05", "—", "INS",
  note="Not ranked among the priorities. It is a condition that every decision on something a user sees has to meet (D-05).")
r("PRN-03", "Design first",
  "Work proceeds from requirements through external, internal and program design to implementation and testing.",
  "Owner", "Binding", "RULES-G T0 TP", "—", "", "—", "INS")
r("PRN-04", "Data structures first",
  "Data structures and their relations are designed for long-term safety, maintainability and simplicity.",
  "Owner", "Binding", "RULES-G", "S2", "", "—", "INS")
r("PRN-05", "Balance",
  "No rigid structure tied to one feature, and no vague definition born of over-abstraction.",
  "Owner", "Binding", "RULES-G", "S2", "", "—", "INS")
r("PRN-06", "Tests follow the design",
  "Test cases are derived from design specifications, not from the code as written.",
  "Owner", "Binding", "RULES-G", "S3", "", "—", "INS")
r("PRN-07", "Less is more",
  "A user interface shows limited information along a considered workflow. Advanced views come in addition.",
  "Owner", "Binding", "RULES-G", "S2", "", "—", "INS")
r("PRN-08", "Priorities",
  "Correctness, safety, reproducibility, maintainability, performance, minimal dependencies.",
  "Owner", "Binding", "T0", "—", "D-05", "—", "INS",
  note="The order is also the default tie-break when two of them conflict. An ADR may depart from it, and says why (D-05).")
r("PRN-09", "Critical evaluation",
  "Preliminary proposals are evaluated, their objectives preserved, and improvements and unresolved decisions documented.",
  "Owner", "Binding", "T0", "—", "", "—", "INS")
r("PRN-10", "General purpose",
  "gefe is a general-purpose evolutionary computation framework. Symbolic regression is an important application, not the only one. GA and several GP representations are first-class.",
  "Owner", "Binding", "T0 TP", "—", "", "—", "INS")
r("PRN-11", "Lightweight core",
  "The core is lightweight and independent of external interfaces.",
  "Owner", "Binding", "T2", "S2", "Q-07", "M1", "STA INS")
r("PRN-12", "No over-engineering",
  "The first implementation is small, and paths for expansion stay clear.",
  "Owner", "Binding", "T4", "S4", "Q-34", "—", "INS")
r("PRN-13", "Simple structure",
  "The project structure is simple, standard, clean and easy to understand.",
  "Owner", "Binding", "RULES-G", "—", "", "—", "INS")
r("PRN-14", "Quality attributes",
  "The workspace is high-quality, modular, secure, extensible and well documented.",
  "Owner", "Binding", "T0", "—", "", "—", "INS")
r("PRN-15", "Order of safety work",
  "First \"won't break, won't hang\"; then \"won't pass bad solutions\"; then \"safe to operate from outside\".",
  "A", "Keep", "A3§4", "S3", "Q-34", "—", "INS")
r("PRN-16", "Data is the boundary",
  "The side that searches emits structured artifacts. The sides that visualize, verify and operate consume them.",
  "A", "Keep", "A8§2 A8§4", "S2", "Q-18", "—", "INS")
r("PRN-17", "Start small, split later",
  "Begin with a simple split of core and representations. Add governance, validation and job layers when they are needed. A responsibility stays inside a crate until it has earned its own.",
  "A, C", "Keep", "A2§6 C1.2", "S2", "Q-07", "—", "INS")

# ---------------------------------------------------------------- CON
r("CON-01", "Language",
  "Rust, 2024 edition.",
  "Owner", "Binding", "RULES-R", "—", "", "M1", "STA")
r("CON-02", "Module style",
  "`foo.rs` with a `foo/` directory. No `mod.rs`.",
  "Owner", "Binding", "RULES-R", "—", "", "M1", "STA")
r("CON-03", "Test layout",
  "Test modules are kept apart from implementation: `src/foo.rs` and `src/foo/tests.rs`. Large test files are split the same way, also under `tests/`.",
  "Owner", "Binding", "RULES-R", "—", "", "M1", "INS")
r("CON-04", "License",
  "Apache-2.0, with `LICENSE` and `NOTICE`. Author: nabbisen.",
  "Owner", "Binding", "RULES-G", "—", "", "—", "INS")
r("CON-05", "Language of documents",
  "English for all documentation and code comments.",
  "Owner", "Binding", "RULES-G", "—", "", "—", "DOC")
r("CON-06", "Documentation layout",
  "A concise `README.md` in the fixed structure. Full documentation in `docs/src` as an mdBook, organized by reader.",
  "Owner", "Binding", "RULES-G", "—", "", "—", "DOC")
r("CON-07", "Planning records",
  "Plans live in `rfcs/` and `ROADMAP.md`, changes in RFCs and `CHANGELOG.md`. RFCs follow RFC 000.",
  "Owner", "Binding", "RULES-G RFC-000", "—", "", "—", "INS")
r("CON-08", "Release tags",
  "`X.Y.Z`, without a `v` prefix.",
  "Owner", "Binding", "RULES-R ROLES", "—", "", "—", "INS")
r("CON-09", "No irreversible external action",
  "Nothing is published, deployed or changed irreversibly outside the repository without the owner's explicit authorization.",
  "Owner", "Binding", "T0 TP", "—", "", "—", "INS")
r("CON-10", "Startup gate",
  "Implementation starts only after investigation, architecture, security and quality design, and the implementation plan are documented and authorized.",
  "Owner", "Binding", "T0 TP", "—", "", "—", "INS")
r("CON-11", "Decisions on record",
  "Alternatives are compared and decisions documented as ADRs. Deferred functionality is identified.",
  "Owner", "Binding", "T0 T2 A2q", "S2", "", "—", "INS")
r("CON-12", "Evidence",
  "Completion is shown by actual test output. No unexecuted check is reported as passed.",
  "Owner", "Binding", "T6 TP ROLES", "—", "", "—", "INS")
r("CON-13", "Whole snapshots",
  "A milestone delivers a complete, integrated project state, not a patch, with a concise report of changes, verification results, outstanding risks and next steps.",
  "Owner", "Binding", "T5 T8 TP", "—", "", "—", "INS")
r("CON-14", "No silent change",
  "Approved architecture is not changed silently, and requirements are not weakened. Deviations and technical debt are recorded.",
  "Owner", "Binding", "T5", "—", "", "—", "INS")
r("CON-15", "Release duties",
  "At each release: a security audit; the threat model is updated when data flows, integrations or authorization logic changed; documents are verified against requirements and design.",
  "Owner", "Binding", "RULES-G", "S4", "Q-37", "—", "INS")
r("CON-16", "Traceability",
  "Roadmap items, RFCs, handoffs, implementation, tests and releases stay traceable to each other.",
  "Owner", "Binding", "ROLES", "—", "", "—", "INS")
r("CON-17", "Release content",
  "A release candidate carries documentation, test evidence, known limitations and reproducible verification instructions.",
  "Owner", "Binding", "T6", "S4", "Q-37", "—", "DOC INS")
r("CON-18", "Where tests run",
  "Where CI exists, it runs the full matrix. Before a push, only the checks of the changed crates run locally. Heavy local runs are throttled and run one at a time.",
  "Owner", "Binding", "RULES-R", "S4", "Q-36", "—", "INS")

# ---------------------------------------------------------------- ARC
r("ARC-01", "Defined areas",
  "Responsibilities and dependency boundaries are defined for: the shared engine; GA; GP in tree, linear, grammar and graph form; evaluators and symbolic regression; guardrails and validation; job execution, cancellation and resource governance; telemetry and reproducibility; artifacts, CLI, visualization and GUI; production integrations and external interfaces.",
  "Owner", "Binding", "T2", "S2", "Q-07", "—", "INS")
r("ARC-02", "Core definitions",
  "Core traits, data structures, APIs, Cargo features and the direction of dependencies are defined.",
  "Owner", "Binding", "T2", "S2", "Q-02 Q-07", "—", "INS")
r("ARC-03", "Pure core",
  "The core performs no external I/O and no process management, reads no environment variable, and has no UI dependency.",
  "A", "Keep", "A2§1 A7§1 A8§2", "S2", "Q-07", "M1", "STA INS")
r("ARC-04", "One-way dependencies",
  "Dependencies run one way, from consumers to the core, without cycles.",
  "A, B, C", "Keep", "A8§4 B4 C3.1", "S2", "Q-07", "M1+", "STA")
r("ARC-05", "One engine, many representations",
  "The same engine evolves every representation, and representations can be swapped.",
  "A, B, C", "Keep", "A2§2 B1 B2 B4 C3.2", "S2", "Q-02", "M1+", "DET INS")
r("ARC-06", "Not too fine",
  "The split is not so fine that it overwhelms new users.",
  "B, C", "Keep", "B2 C1.2", "S2", "Q-07", "—", "INS")
r("ARC-07", "Opt-in weight",
  "Heavy functionality is optional through Cargo features: parallelism, serialization and schema validation, external adapters, telemetry output.",
  "A, B", "Keep", "A4§2 B2", "S2", "Q-07", "M3", "STA",
  note="One feature exists: `artifact`, on the library `gefe`. Parallelism needs none, because it brings no dependency (ADR-0015, ADR-0018).")
r("ARC-08", "Additive features",
  "Enabling a feature never breaks a crate that depends on gefe.",
  "C", "Keep", "C1.2 C3.3", "S2", "Q-07", "M3", "STA",
  note="SRC-C itself breaks this rule: it adds `Send + Sync` bounds to public traits \"when parallel execution is enabled\" (NFR-CONC-01). A bound must not depend on a feature.")
r("ARC-09", "Only needed dependencies",
  "Each binary carries only the dependencies it needs. Server and control dependencies stay on the governed side.",
  "A", "Keep", "A7§3", "S2", "Q-07 Q-20", "M3+", "STA")
r("ARC-10", "Independent representations",
  "No representation crate depends on another.",
  "C", "Keep", "C3.1", "S2", "Q-07", "M5", "STA")
r("ARC-11", "Facade crate",
  "One facade crate re-exports the user-facing API, with a prelude and default features.",
  "C", "Keep", "C1.2 C3.1", "S2", "Q-07", "M2", "INS",
  note="The library `gefe` is the facade, with a prelude. It has one feature, `artifact`, which is off by default, so the default build has no third-party dependency (ADR-0018). The command is a crate of its own (ADR-0002).")

# ---------------------------------------------------------------- ENG
r("ENG-01", "Shared engine",
  "One evolutionary engine serves GA and every GP representation.",
  "Owner", "Binding", "T2", "S2", "Q-02", "M1+", "INS")
r("ENG-02", "Several strategies",
  "Several evolutionary strategies are supported.",
  "Owner", "Binding", "T0", "S2", "Q-06", "M1+", "INS",
  note="Three schemes on one engine: generational with elites, parents plus offspring, and offspring only (ADR-0005). Further strategies and their order are Q-34.")
r("ENG-03", "Generation loop",
  "The engine provides population management, selection, crossover, mutation, evaluation, replacement, elitism, stop conditions and hooks.",
  "A, B", "Keep", "A2§1 A2§2 B4 B5", "S2", "Q-06", "M1", "DET PBT")
r("ENG-04", "Representation-agnostic",
  "The engine contains no detail of any representation.",
  "A, B, C", "Keep", "A2§2 B4 C3.1", "S2", "Q-02", "M1", "STA INS")
r("ENG-05", "Stepwise execution",
  "A run can be advanced one generation at a time and inspected between steps, or run to a stop condition.",
  "A, B, C", "Keep", "A2§3 B5 C3.2 C4.1", "S2", "Q-06", "M1", "DET")
r("ENG-06", "Generational and steady-state",
  "Both replacement modes are available.",
  "B", "Keep", "B5", "S2", "Q-06", "M1", "DET",
  note="Steady-state replacement is the scheme \"parents plus offspring\" with few offspring. It needs no mode of its own (ADR-0005).")
r("ENG-07", "Stop conditions",
  "Stop conditions combine: generation limit, evaluation limit, stagnation limit, fitness target, elapsed time, cancellation.",
  "A, C", "Keep", "A3§3 A5§1 C2.3", "S2", "Q-06", "M1+", "DET PBT")
r("ENG-08", "Stop reason",
  "Every run ends with an explicit stop reason, and returns its results whether it completed, reached a limit or was cancelled.",
  "A, C", "Keep", "A1§1 A5§2 A5§4 C4.5", "S2", "Q-06", "M1+", "DET",
  note="The sources use three different sets of stop reasons (conflict X-33).")
r("ENG-09", "Elitism invariant",
  "With elitism, the best fitness never gets worse from one generation to the next, and the optimization direction is never inverted.",
  "A", "Keep", "A1§1", "S2", "Q-04", "M1", "PBT")
r("ENG-10", "Direction",
  "Each objective is maximized or minimized by configuration. Users do not negate values.",
  "C", "Keep", "C4.1", "S2", "Q-04", "M1", "DET PBT")
r("ENG-11", "Valid fitness",
  "A fitness value is validated. A NaN never enters an ordering.",
  "A, C", "Keep", "A3§3 C4.1", "S2", "Q-04", "M1", "PBT")
r("ENG-12", "Invalid individuals",
  "A failed evaluation makes an invalid individual, not a failed run. Invalid individuals are counted and reported.",
  "A", "Keep", "A1§1 A3§3 A5§3", "S2", "Q-05", "M1", "PBT DET",
  note="SRC-B aborts the run on any violation (SAF-11), and SRC-C raises an engine error on a NaN fitness. SAF-19 settles the difference.")
r("ENG-13", "Several objectives",
  "Fitness may have several objectives, and a Pareto front can be computed.",
  "Owner, A, B, C", "Keep", "T7 A8§1 B4 C4.1", "S2", "Q-04 Q-14", "M5", "PBT DET",
  note="The owner asks for Pareto fronts (T7). The first front is the one of symbolic regression, kept by an archive beside the search (ADR-0014). The standard engine ranks objectives by priority (ADR-0007). Engines that select by dominance are GA-09.")
r("ENG-14", "Typed errors",
  "Public APIs return typed errors with flat, actionable variants.",
  "C", "Keep", "C4.1", "S2", "Q-05", "M1+", "INS DET")
r("ENG-15", "Configuration checked first",
  "An invalid configuration is rejected before a run starts, naming the field and the reason.",
  "A, C", "Keep", "A3§3 C4.1", "S2", "Q-05", "M1+", "PBT DET")
r("ENG-16", "Cooperative cancellation",
  "A cancel request takes effect at defined points, can be repeated without harm, and always ends in a terminal state with the best result so far.",
  "A, B, C", "Keep", "A1§1 A3§3 B5 C2.3 C4.5", "S2", "Q-06", "M2", "PBT STR",
  note="SRC-C also lists cancellation as an error variant (C4.1). Here it is a stop reason that carries results (conflict X-07).")
r("ENG-17", "Parallel evaluation",
  "Fitness evaluation can run in parallel.",
  "A, B, C", "Keep", "A2§3 A4§2 B3 C3.3", "S2", "Q-16", "M2", "DET STR",
  note="Where it lives, and whether it is on by default, is Q-16.")
r("ENG-18", "Checkpoint and resume",
  "A run's population and random state can be saved and resumed. An incompatible resume fails cleanly.",
  "A, B, C", "Backlog", "A2§3 B13 C2.3 C4.5", "S2", "Q-19", "L", "DET",
  note="No owner direction asks for it. A resumed run must equal an uninterrupted one, or the difference must be stated.")
r("ENG-19", "Allocation discipline",
  "Buffer recycling, single-walk recombination, partial selection of elites, an optional fitness cache, and a threshold below which evaluation stays sequential.",
  "C", "Backlog", "C2.4:NFR-PERF-01 C2.4:NFR-PERF-02 C3.3 C4.2", "S4", "Q-35", "L", "BEN",
  note="Optimizations. Each needs a measurement before it is adopted (QLT-03).")
r("ENG-20", "Bounded growth",
  "Every collection that grows during a run (archives, histories, lineage, caches) has a bound.",
  "Architect", "Add", "—", "S2", "Q-25", "M1+", "STR INS")

# ---------------------------------------------------------------- GA
r("GA-01", "GA foundation first",
  "A working genetic algorithm on the shared engine is the first implementation goal.",
  "Owner", "Binding", "T0 T4", "S4", "Q-34", "M1", "REG")
r("GA-02", "First slice",
  "A fixed-length real-valued genotype with one-point crossover and random mutation, verified on a function with a known optimum.",
  "B", "Keep", "B10 B11", "S4", "Q-12 Q-34", "M1", "REG PBT")
r("GA-03", "Standard genotypes",
  "Binary; bounded numeric; per-gene bounds of mixed kind; finite alphabet; permutation.",
  "C", "Keep", "C2.1:FR-GA-01 C4.2", "S2", "D-13 Q-12", "M1+", "PBT",
  note="Decided with the plan on 2026-12-15 (D-13). The objective is kept. The first set is bit strings, real vectors, integer vectors and permutations (ADR-0013, ADR-0031). Bounds of mixed kind in one genotype and finite alphabets would stay in the backlog.")
r("GA-04", "Domain mapping",
  "A codec maps a genotype to a domain type, and the fitness function evaluates the domain type.",
  "C", "Keep", "C2.1:FR-GA-02 C3.2", "S2", "Q-02", "M2", "PBT",
  note="It is the mapping of the core model: a step of its own, which can fail (ADR-0004). Where the genotype is already the domain type, none is written (ADR-0013).")
r("GA-05", "Operator compatibility",
  "An operator that would break a genotype's invariants, such as uniform crossover on a permutation, is rejected at compile time.",
  "C", "Change:Q-12", "C2.1:FR-GA-03 C3.3", "S2", "Q-12", "M2", "STA",
  note="The objective is kept. An operator is implemented only for the genotypes it is valid for, so an invalid pairing does not compile. No marker trait is needed (ADR-0013).")
r("GA-06", "Selection and survival",
  "Parent selection: elite, tournament, roulette wheel, rank. Survivor policies: fitness, age, (μ+λ), (μ,λ), deterministic crowding. Optional elitism and parsimony pressure.",
  "A, C", "Keep", "A2§3 C2.1:FR-GA-04", "S4", "D-13 Q-12 Q-34", "M1", "PBT DET",
  note="Decided with the plan on 2026-12-15 (D-13). The objective is kept. The first set is tournament selection, and the three schemes of the engine: generational with elites, parents plus offspring, and offspring only (ADR-0005, ADR-0031). Roulette wheel and rank selection, age, crowding and pressure on size would stay in the backlog.")
r("GA-07", "Mutation modes",
  "Random, range, scaled range, step, scaled step, discrete. Adaptive crossover and mutation probabilities.",
  "C", "Backlog", "C2.1:FR-GA-05", "S4", "Q-34", "L", "PBT")
r("GA-08", "Other search engines",
  "Exhaustive enumeration for small spaces; hill climbing; an island model with migration.",
  "C", "Backlog", "C2.1:FR-GA-06 C4.2", "S4", "Q-06 Q-34", "L", "REG")
r("GA-09", "Multi-objective engines",
  "NSGA-II and NSGA-III. Later: differential evolution, ALPS, MOEA/D, SPEA2, CMA-ES.",
  "C", "Backlog", "C2.1:FR-GA-07", "S4", "Q-34", "L", "REG")
r("GA-10", "Population resets",
  "Mass extinction, genesis, degeneration and deduplication when the search stagnates.",
  "C", "Backlog", "C2.1:FR-GA-08", "S4", "Q-34", "L", "DET")

# ---------------------------------------------------------------- GP
r("GP-01", "Four representations",
  "GP is supported in tree, linear, grammar and graph form.",
  "Owner", "Binding", "T2 TP", "S2", "Q-08 Q-09 Q-10 Q-11", "M5+", "INS")
r("GP-02", "Order",
  "Tree-based GP follows the GA foundation. The other representations follow tree GP and symbolic regression.",
  "Owner", "Binding", "T4", "S4", "Q-34", "—", "INS")
r("GP-03", "Closure",
  "After any sequence of crossover and mutation, an individual stays within its limits (depth, node count, instruction count) and within its type and grammar constraints.",
  "A, B, C", "Keep", "A1§1 B2 C2.2:FR-GP-02 C2.2:FR-GP-03", "S2", "Q-08", "M5+", "PBT")
r("GP-04", "Bloat control",
  "Hard size limits and complexity penalties. Oversized individuals are rejected or removed.",
  "A, B, C", "Keep", "A3§3 B4 C2.2:FR-GP-03 C1.5:RSK-04", "S2", "Q-08 Q-25", "M5", "PBT")
r("GP-05", "Safe mapping",
  "Mapping any genotype to a phenotype never panics. It returns a phenotype, an explicit error or an invalid marker.",
  "A", "Keep", "A1§1", "S2", "Q-02", "M1+", "PBT",
  note="SRC-B calls the mapping trivial; in SRC-C decoding cannot fail (conflict X-05).")
r("GP-06", "Round trip",
  "Saving and restoring a genotype or an expression preserves its structure and meaning.",
  "A", "Keep", "A1§1", "S2", "Q-19", "M4+", "PBT",
  note="Met for expressions first: a program read back from its structured form or its text is the same program (ADR-0010). Genotypes are stored when checkpoints are (ADR-0017).")
r("GP-07", "Checkable invariants",
  "A representation states its invariants in a form that tests can check.",
  "B", "Keep", "B2", "S2", "Q-02", "M1+", "PBT")
r("GP-08", "Tree GP",
  "Expression trees with constrained crossover and mutation, and an interpreter.",
  "A, B", "Keep", "A2§2 B4 B11", "S2", "Q-08", "M5", "PBT REG")
r("GP-09", "Tree operators",
  "Initialization: full, grow, ramped half-and-half. Variation: subtree crossover; subtree, point and hoist mutation.",
  "C", "Keep", "C2.2:FR-GP-03", "S4", "Q-08", "M5", "PBT")
r("GP-10", "Primitive sets",
  "Functions of any arity, ephemeral random constants, and built-in arithmetic and boolean sets.",
  "C", "Keep", "C2.2:FR-GP-01", "S2", "Q-08 Q-13", "M4+", "PBT")
r("GP-11", "Strong typing",
  "Terminals, argument slots and return values carry types. Initialization and variation produce only well-typed trees.",
  "A, C", "Backlog", "A1§1 C1.4 C2.2:FR-GP-02 C4.3", "S2", "Q-08", "L", "PBT",
  note="The tree storage carries sorts from the start, because grammar GP is built on them. Sorts of the user's own, as a public feature, stay in the backlog (ADR-0011).")
r("GP-12", "Flat trees",
  "A tree is one contiguous postfix array, evaluated by a loop over a stack, without recursion.",
  "C", "Keep", "C2.4:NFR-PERF-01 C4.3", "S2", "Q-08", "M5", "BEN PBT",
  note="Adopted for safety: no operation on a tree recurses (GP-21). SRC-C argues by performance and says it has no measurement; no speed is claimed (ADR-0011).")
r("GP-13", "Linear GP",
  "Register-based instruction sequences with a small virtual machine.",
  "A, B", "Keep", "A2§2 B4 B11", "S2", "Q-09", "M7", "PBT")
r("GP-14", "VM safety",
  "The virtual machine never reads or writes outside its registers, stack or arrays, and never exceeds its instruction limit.",
  "A", "Keep", "A1§1 A3§2", "S2", "Q-09 Q-13", "M7", "PBT")
r("GP-15", "Grammar GP",
  "A grammar constrains individuals, and operators preserve validity.",
  "A, B", "Keep", "A1§1 A2§2 B4 B11", "S2", "Q-10", "M7", "PBT")
r("GP-16", "Grammar input",
  "Grammars are given in a defined format and parsed as untrusted input.",
  "B", "Keep", "B4 B6 B12", "S2", "Q-10", "M7", "PBT FUZ",
  note="The format is a tree grammar in a text form of gefe's own: each alternative is an expression pattern with holes. The concrete syntax is fixed with the milestone that implements it (ADR-0012).")
r("GP-17", "Graph GP",
  "Programs can be represented as graphs.",
  "Owner, A, B", "Keep", "T2 A2§2 B4", "S2", "Q-11", "M7", "PBT",
  note="The owner asks for a graph representation. Its form is the Cartesian one, which cannot contain a cycle (ADR-0012).")
r("GP-18", "Cartesian GP",
  "A node grid with input, computation and output zones; active-node tracking; point, single-active, split-point and multi-n mutation; node-level crossover; (1+4) and (μ+λ) evolution strategies with neutral search.",
  "C", "Backlog", "C2.2:FR-GP-04 C2.2:FR-GP-05 C4.4", "S2", "Q-11", "L", "PBT REG",
  note="The Cartesian form is adopted for GP-17, with point mutation and the engine's scheme of parents plus offspring (ADR-0012). The further operators of this row stay in the backlog, and are in no milestone (ADR-0031).")
r("GP-19", "CGP extensions",
  "Acyclic connections beyond feed-forward; five reorder strategies; strongly typed CGP.",
  "C", "Backlog", "C2.2:FR-GP-06 C2.2:FR-GP-07 C4.4", "S4", "Q-11", "L", "PBT")
r("GP-20", "Graph library and neural architectures",
  "Graph GP is built on a graph library and covers neural architectures.",
  "B", "Decline", "B4 B11", "S2", "Q-11 Q-20", "—", "",
  note="Declined by ADR-0012. The graph form is the Cartesian one, which needs an array and no library. Neural architectures are a non-goal (N-08).")
r("GP-21", "No candidate-deep recursion",
  "No operation on a candidate (evaluate, copy, drop, compare, hash, save, print, simplify) recurses to a depth that depends on the candidate.",
  "Architect", "Add", "S0§5", "S2", "Q-08", "M4+", "PBT STR")

# ---------------------------------------------------------------- EVL
r("EVL-01", "Defined everywhere",
  "Evaluation is defined for every input. Division by zero, overflow, underflow, non-finite values, empty input and extreme ranges yield a defined penalty, error or fallback, never undefined behavior or a crash.",
  "A, B", "Keep", "A1§1 A3§3 B6", "S2", "Q-13", "M4", "PBT")
r("EVL-02", "Step budget",
  "Evaluation always stops within its step budget. Lowering a budget, even to zero, never leads to non-termination.",
  "A", "Keep", "A1§1 A3§3", "S3", "Q-13 Q-25", "M4", "PBT")
r("EVL-03", "Time limit per evaluation",
  "An evaluation is aborted when it exceeds a time limit.",
  "A, B", "Change:EVL-09", "A3§3 A5§3 B6", "S3", "Q-25", "—", "",
  note="A process cannot stop its own computation by the clock: the means SRC-B names do not interrupt anything (source materials review, section 3). Built-in evaluation is bounded by steps instead, and the clock limits the job.")
r("EVL-04", "Pure evaluators",
  "Evaluators have no side effects and no access to the network, files or external tools.",
  "A, B", "Keep", "A3§3 B2", "S3", "D-08", "M4", "INS",
  note="Holds by construction for built-in evaluators. For user-supplied code it is a documented contract: the checks of ADR-0037 look at what an evaluator returns, and at nothing that it does besides (D-08).")
r("EVL-05", "Deterministic fitness",
  "The same candidate and the same input give the same fitness.",
  "B", "Keep", "B3", "S2", "Q-13", "M1+", "PBT",
  note="For user-supplied functions this is a documented contract, which gefe cannot enforce. The drivers of the library check a part of it in every run, by evaluating a sample of candidates twice (EVL-11, ADR-0037).")
r("EVL-06", "Isolation of foreign evaluators",
  "Evaluators that run external code run isolated: in a separate process with operating-system limits, or in a WebAssembly runtime.",
  "A, B", "Change:Q-45", "A3§3 B3 B6 B12", "S3", "D-08 Q-25 Q-45 Q-46", "M12", "",
  note="Decided with D-08 on 2026-12-15: evaluation in a worker process is a milestone of its own (ADR-0037). The row is met more narrowly than it reads: isolation is a driver that the caller chooses, and a run inside the process stays as it is. Its design is open (Q-45, Q-46), a limit on memory is not certain, and a WebAssembly runtime stays out. Until it exists, governed execution takes no code of the user's own (SAF-29).")
r("EVL-07", "User fitness functions",
  "A user supplies a fitness function through the Rust API with little ceremony. Closures are accepted.",
  "B, C", "Keep", "B8 C4.1", "S2", "Q-02", "M1", "DET")
r("EVL-08", "Common metrics",
  "Common fitness functions and error metrics are provided.",
  "A, B", "Keep", "A5§3 B4 B11", "S4", "Q-14", "M5", "DET")
r("EVL-09", "Bounded by construction",
  "Built-in evaluation is total and bounded by construction: closed primitive sets, checked arithmetic, a step budget and size limits. Wall-clock limits apply to jobs.",
  "Architect", "Add", "S0§6", "S2", "Q-13 Q-25", "M4", "PBT")

r("EVL-10", "Stated answers",
  "A caller can state what an evaluator has to give: a candidate with its value, or two candidates with their order. A run evaluates what was stated before its first generation, and does not start when an answer differs. Every result states how many answers were stated.",
  "Architect", "Add", "—", "S4", "D-08", "M2", "DET",
  note="Decided with D-08 on 2026-12-15, after the owner asked for guards against a user's mistakes (ADR-0037). It is the one check on whether an evaluator is right, and it checks what the caller states.")
r("EVL-11", "Asked twice",
  "The drivers evaluate a fixed, small number of candidates a second time, and compare the whole answer bit for bit. A difference ends the run as a broken contract, with no result. These check evaluations are counted by themselves, and every result states their number.",
  "Architect", "Add", "—", "S4", "D-08 Q-47", "M2", "DET PBT",
  note="Decided with D-08 on 2026-12-15 (ADR-0037). It finds an evaluator that keeps state or draws random numbers of its own, which would otherwise break the reproducibility promise without a sign (EVL-05).")

# ---------------------------------------------------------------- SR
r("SR-01", "Symbolic regression",
  "Symbolic regression is supported, after tree GP.",
  "Owner", "Binding", "T0 T4", "S2", "Q-14", "M5", "REG")
r("SR-02", "Data input",
  "Features and target come from memory through the Rust API, and from CSV or JSON files through the CLI.",
  "A", "Keep", "A5§1 A5§2", "S2", "Q-23", "M5+", "DET PBT",
  note="Files are read as CSV, by a strict reader. JSON input is deferred (ADR-0020).")
r("SR-03", "Several candidates",
  "A result lists several candidates of differing complexity, not only the most accurate.",
  "A", "Keep", "A4§3 A5§4 A8§1", "S2", "Q-14", "M5", "DET")
r("SR-04", "Candidate record",
  "Each candidate carries a readable expression, its structure, its complexity, its training and validation error, and its validation results.",
  "A", "Keep", "A4§3 A5§3", "S2", "Q-18", "M5+", "DET")
r("SR-05", "Held-out data",
  "Data is split into training, validation and, where used, test sets. Errors are reported per set.",
  "A", "Keep", "A3§3 A5§3 A9§1 A10§2", "S2", "Q-14", "M5", "DET")
r("SR-06", "Simplification",
  "Expressions are simplified for reading: constant folding and algebraic rules. Raw and simplified forms are both available.",
  "A, B", "Keep", "A2§2 A8§1 A9§1 B4", "S2", "Q-15", "M4", "PBT")
r("SR-07", "Meaning preserved",
  "Simplification does not change what an expression computes.",
  "A", "Keep", "A1§1", "S2", "Q-15", "M4", "PBT",
  note="\"The same\" needs a definition under floating-point arithmetic (Q-15).")
r("SR-08", "Complexity limit",
  "A maximum complexity can be set, and complexity is reported.",
  "A", "Keep", "A5§2 A5§3", "S2", "Q-14", "M5", "PBT",
  note="No source defines the measure. The values in SRC-A's example fit neither node count nor operator count (investigation, check 6). The measure is defined in ADR-0010: the number of operations, inputs and constants of the expression written out in full.")
r("SR-09", "Benchmark sets",
  "Symbolic regression is checked on Keijzer-6, Koza-3, Nguyen-7 and Pagie-1; boolean synthesis and classification on standard sets.",
  "C", "Keep", "C1.4 C2.5", "S4", "D-13 Q-35", "M5+", "REG",
  note="Decided with the plan on 2026-12-15 (D-13). The objective is kept. Symbolic regression is checked on a fixed set of formulas, with data generated from a seed. A problem carries a published name only after its definition was compared with the publication, and gefe bundles no data from a third party (ADR-0031, ADR-0032). Boolean synthesis and classification would stay in the backlog.")
r("SR-10", "Reproducible split",
  "The assignment of rows to training, validation and test sets is fixed by a seed and recorded.",
  "Architect", "Add", "—", "S2", "Q-14", "M5", "DET",
  note="The seed is the split's own, apart from the seed of the search, so that runs with different seeds work on the same rows (ADR-0014).")
r("SR-11", "One definition",
  "The expression that is validated, shown and exported is one and the same. A simplified form offered for adoption is validated itself.",
  "Architect", "Add", "—", "S2", "Q-15", "M4+", "PBT INS")

# ---------------------------------------------------------------- GRD
r("GRD-01", "Guardrails",
  "Limits on complexity, depth, step count and value ranges, and safe operations.",
  "A", "Keep", "A2§1 A7§1", "S3", "Q-25", "M4+", "PBT")
r("GRD-02", "Gate kinds",
  "Syntax and safety; finiteness; output range; domain rules (ranges, signs, monotonicity, forbidden conditions); held-out error; outliers; extrapolation.",
  "A", "Keep", "A2§4 A3§3 A5§3 A9§1 A11§1", "S3", "Q-27", "M3+", "PBT DET",
  note="Seven gates in a fixed order: structure, defined, range, rules, holdout, outliers, extrapolation (ADR-0024).")
r("GRD-03", "Gate reports",
  "Each gate reports pass or fail, with concrete examples of violations.",
  "A", "Keep", "A9§1", "S3", "Q-27", "M3+", "DET",
  note="A third outcome, `not_run`, marks a gate whose dependency did not pass. An example names a row of data by its number (ADR-0024).")
r("GRD-04", "Results per candidate",
  "Validation results are attached to each candidate.",
  "A", "Keep", "A3§4 A5§3", "S2", "Q-18 Q-44", "M3+", "DET")
r("GRD-05", "Mandatory gates",
  "In governed execution the mandatory gates are set by policy and cannot be skipped.",
  "Owner, A", "Binding", "T3 A6§2 A7§2", "S3", "Q-27", "M8", "DET INS",
  note="SRC-A once allows skipping \"if exceptionally permitted\" (A10§2). The owner's direction excludes such a switch (conflict X-16). No field, option or state for it exists (ADR-0024).")
r("GRD-06", "Guardrails in the result",
  "The guardrail settings in effect and the counts of violations are part of every result.",
  "A", "Keep", "A5§3 A5§4", "S2", "Q-18", "M3+", "DET")
r("GRD-07", "Declared domain",
  "A policy declares, for each input, the interval in which a result is meant to be used. The data lies within it, gates check it at domain points, and every rule that leaves gefe carries it.",
  "Architect", "Add", "—", "S3", "Q-27 Q-30", "M6+", "PBT DET",
  note="Without a declared domain, the claim \"valid where the data was\" is never stated, and a rule would leave without its range (ADR-0023, ADR-0024, ADR-0027).")
r("GRD-08", "Held-out rows from the policy",
  "In governed execution, the gates that measure error judge a candidate on the rows of a file that the policy names by its digest. Nothing in a request chooses them, and the gate on them is mandatory for a problem with data.",
  "Architect", "Add", "—", "S3", "Q-26 Q-27", "M8", "PBT DET",
  note="Answers threat TH-47: a requester who tries seeds until the measure of error on the held-out rows looks good. The rows judge a candidate. Whoever chooses between candidates or between jobs by them has used them for that choice, and gefe counts neither (ADR-0023, ADR-0024).")

# ---------------------------------------------------------------- JOB
r("JOB-01", "Job states",
  "A job has a defined state machine, and its progress can be queried.",
  "A", "Keep", "A2§1 A3§4 A7§1", "S2", "Q-22", "M9", "PBT")
r("JOB-02", "Time limit and cancellation",
  "A whole job has a time limit and can be cancelled. Cancel and query can be repeated without harm.",
  "A, B", "Keep", "A1§1 A3§3 B6", "S2", "Q-22 Q-25", "M2+", "PBT STR",
  note="The time limit bounds the search, and validation is bounded by its cost. A stop request is a file beside the job directory: the command places it only where a job is at work, and a second request changes nothing (ADR-0022, ADR-0026).")
r("JOB-03", "Parameter limits",
  "Limits apply to concurrency, generations, evaluations, duration, candidates and memory.",
  "A", "Keep", "A3§3 A7§2", "S3", "Q-25", "M8", "PBT",
  note="The owner names memory limits (T3). A process cannot cap the memory of a single evaluation. Admission computes an upper estimate of gefe's own data and refuses a job above the policy's maximum; a real cap needs the operating system (ADR-0022).")
r("JOB-04", "Policy and request",
  "A policy declares the permitted maxima and the mandatory gates. A job request beyond the policy is rejected or reduced to the cap.",
  "A", "Keep", "A3§3 A7§2", "S3", "Q-26 Q-43", "M8", "PBT",
  note="A request beyond the policy is rejected, with every violation listed. Nothing is reduced (ADR-0023).")
r("JOB-05", "No relaxation field",
  "The governed configuration has no field that disables validation or guardrails. Limits can only be tightened.",
  "Owner, A", "Binding", "T3 A6§2 A7§2", "S3", "Q-26", "M8", "STA INS")
r("JOB-06", "Validated requests",
  "A job request is validated against its schema before it runs.",
  "A", "Keep", "A3§3 A7§4", "S3", "Q-22", "M8", "PBT FUZ")
r("JOB-07", "Job records",
  "A job emits its state transitions, candidates, validation results and audit data.",
  "A", "Keep", "A7§1 A7§4", "S2", "Q-18 Q-22", "M9", "DET")
r("JOB-08", "Worker isolation",
  "Evaluation runs in isolated workers or processes.",
  "A", "Change:Q-45", "A2§1 A3§3", "S3", "D-08 Q-22 Q-45 Q-46", "M12", "",
  note="Decided with D-08 on 2026-12-15: a milestone of its own (ADR-0037), with its design open (Q-45, Q-46). Whether the runner of a governed job evaluates in worker processes is part of Q-45, so the row is not met as it reads until that is answered. A job is described completely by its files, so a supervising process can start the runner as a child (ADR-0021).")
r("JOB-09", "Consistent after interruption",
  "A cancelled or crashed job leaves records that are consistent and visibly incomplete, never a truncated record that reads as complete.",
  "Architect", "Add", "~A3§2", "S3", "Q-22", "M9", "DET STR",
  note="A directory verifies in each state in which a job can end, and holds the files of that state. A directory without a manifest is not verified, and reads as at work or as interrupted (ADR-0026).")
r("JOB-10", "Policy identity",
  "A policy is named together with the digest of its file: when a job is started or previewed, when a review is opened, and when a bundle is checked on receipt. The digest is recorded with every governed result and shown in every summary.",
  "Architect", "Add", "—", "S3", "Q-26", "M8+", "DET PBT",
  note="Answers threat TH-35, which the investigation left open, as far as gefe can: whoever relies on a result states the policy they rely on (ADR-0023).")
r("JOB-11", "No defaults in governed files",
  "A job file states every setting and every limit, and says of a limit that it does not use that it is not used. A policy states every maximum. Neither has a default or an absent field, and a policy has no value that means \"unlimited\".",
  "Architect", "Add", "—", "S3", "Q-26", "M8", "PBT DET",
  note="What ran can then be read from the request alone. A job always has a generation limit and a time limit (ADR-0022, ADR-0023).")

# ---------------------------------------------------------------- REP
r("REP-01", "Reproducibility",
  "Runs are reproducible. Reproducibility is verified at each release review.",
  "Owner", "Binding", "T0 T3 T6", "S2", "D-03", "M1+", "DET")
r("REP-02", "Same seed, same run",
  "The same seed, input and configuration give the same generations, selections, best individual and stop reason.",
  "A", "Keep", "A1§1", "S2", "D-03", "M1", "DET PBT")
r("REP-03", "Explicit generator",
  "Every random choice draws from a seeded generator that is passed explicitly.",
  "B, C", "Keep", "B5 C1.3", "S2", "Q-03", "M1", "STA INS")
r("REP-04", "No ambient generator",
  "Library code never uses a thread-local or global generator.",
  "C", "Keep", "C1.3 C1.5:RSK-05 C3.3", "S2", "Q-03", "M1", "STA")
r("REP-05", "Seed always known",
  "The seed is part of every result. When the user gives none, the seed actually used is reported.",
  "A", "Keep", "A3§3 A4§1 A5§1", "S2", "Q-21", "M3", "DET")
r("REP-06", "Parallel determinism",
  "Parallel execution gives bit-identical populations and fitness histories from run to run.",
  "C", "Keep", "C2.4:NFR-DET-01 C3.3", "S2", "Q-16", "M2", "DET",
  note="SRC-C derives child generators \"per thread or per individual\". Per thread breaks this requirement; see REP-11.")
r("REP-07", "Run record",
  "Each result records seed, configuration, versions (engine, operators, guardrail settings, data), time, stop reason and validation results.",
  "A, B", "Keep", "A3§3 A9§1 A10§2 B7", "S2", "Q-18", "M3", "DET")
r("REP-08", "Seeded standard generators",
  "Randomness comes from `StdRng` or `SmallRng` seeded with a 64-bit value. Results are identical \"given the same seed and hardware\".",
  "B, C", "Change:REP-10", "B3 B5 C2.4:NFR-DET-01", "S2", "Q-03", "—", "",
  note="Both generators are documented as non-portable: their algorithm may change in any release (source materials review, check 2).")
r("REP-09", "Reproducibility promise",
  "A run is determined by four things: the gefe version, the configuration, the data and the seed. With the same four, the result is the same on every supported platform and for any number of threads. Another gefe version may give other results, and the release notes say when.",
  "Architect", "Add", "S0§5", "S2", "D-03", "M1+", "DOC DET",
  note="The owner's decision D-03, option d. The promise is published for a platform only when tests on that platform demonstrate it.")
r("REP-10", "Named, portable generator",
  "The generator algorithm is named, portable and recorded in every result. Changing it is recorded as a reproducibility-breaking change.",
  "Architect", "Add", "S0§6", "S2", "Q-03", "M1+", "DET",
  note="A named generator is not enough: the sampling routines built on it determine results too (investigation, check 4).")
r("REP-11", "Streams per logical unit",
  "Random streams belong to logical units (an individual, an operation), never to threads. A result does not depend on the number of threads.",
  "Architect", "Add", "S0§6", "S2", "Q-03 Q-16", "M1", "DET")
r("REP-12", "Count-based replay",
  "A run stopped by the clock reports the generations and evaluations it completed, so that it can be repeated exactly with a count limit.",
  "Architect", "Add", "S0§6", "S2", "Q-06", "M2", "DET",
  note="What is reported is the number of the last completed generation, and the repeat takes it as its generation limit (ADR-0005).")
r("REP-13", "No hidden inputs",
  "No result depends on hash-map iteration order, memory addresses or the clock. A stop by time limit is the one exception, and it is reported.",
  "Architect", "Add", "—", "S2", "Q-03", "M1+", "DET INS")
r("REP-14", "Math functions in software",
  "Built-in evaluation computes math functions in software, so that a result does not depend on the platform's math library. The same functions are offered to evaluators that users supply.",
  "Architect", "Add", "S0§5", "S2", "D-03 Q-13", "M1+", "DET",
  note="Follows from D-03. The platform's functions gave different results in two builds on one machine (investigation, check 9).")
r("REP-15", "Floating-point environment",
  "Results are promised for the default floating-point environment: rounding to nearest, with subnormal numbers. Every driver checks for it before a run, and every worker before its first evaluation, and a run gives no result where the check sees a difference.",
  "Architect", "Add", "—", "S3", "D-03 Q-32", "M1+", "DET",
  note="A host program can change the environment of a thread, and results then change without a word. The check sees the moments at which it runs, not what happens between them. Rust itself assumes the default environment, so a program that changed it is outside what the language defines: the check is a help against a mistake, and no guarantee (ADR-0029).")
r("REP-16", "Versions and results",
  "Releases with the same first two numbers compute the same results. A release that changes a result changes the second number, and says what changed. A build between two releases carries a version that says so.",
  "Architect", "Add", "—", "S4", "D-03 D-13 Q-37", "M3", "DET DOC",
  note="The promise of REP-09 holds for one gefe version. This row says which versions count as one for it: those of one version line. Decided with the plan on 2026-12-15 (D-13, ADR-0034).")

# ---------------------------------------------------------------- TEL
r("TEL-01", "Generation statistics",
  "Per generation: best, median, worst and average fitness; size; diversity.",
  "Owner, A, B", "Keep", "T7 A2§1 A8§1 B7", "S2", "Q-17", "M1", "DET",
  note="The owner asks for fitness progression and diversity (T7). No source defines a diversity measure. The first measure is the number of distinct fitness values among valid individuals (ADR-0016).")
r("TEL-02", "Run metrics",
  "Time per generation, number of evaluations, memory used.",
  "B", "Keep", "B7", "S2", "Q-17", "M2", "DET",
  note="Time is measured by the driver, because the core layer has no clock. Memory use is not measured in the first design: the standard library has no portable way to ask for it (ADR-0016).")
r("TEL-03", "Hooks",
  "Lifecycle hooks with no-op defaults let a caller observe a run.",
  "A, C", "Change:Q-17", "A2§2 C2.3 C3.3", "S2", "Q-17", "M2", "DET",
  note="The objective is kept: a caller can observe a run. The means is the report that every generation returns, and one observer in the run driver. The engine calls no foreign code, so there are no hooks (ADR-0016).")
r("TEL-04", "Silent libraries",
  "Library crates emit nothing unless an observer is attached. Applications install the logger.",
  "C", "Keep", "C1.3", "S2", "Q-17", "M1+", "INS")
r("TEL-05", "Logging",
  "Log messages carry timestamps and optional structured fields. Sensitive information is kept out.",
  "B", "Keep", "B9", "S2", "Q-17 Q-18 Q-20", "M3", "INS",
  note="The commands write progress lines and records; the libraries write nothing. Kept out of both: data rows, file contents, environment variables, and paths beyond a file name (ADR-0016, ADR-0017).")
r("TEL-06", "Telemetry backends",
  "Tracing, metrics, OpenTelemetry, Prometheus.",
  "B, C", "Backlog", "B7 B11 C1.3 C3.3", "S4", "Q-17 Q-20", "L", "")
r("TEL-07", "Provenance",
  "Each candidate records the generation that found it, an outline of its ancestry and operators, and the counts of skipped or penalized evaluations.",
  "A", "Keep", "A2§1 A9§1", "S2", "Q-18", "M3+", "DET")
r("TEL-08", "Cost of observation",
  "Observation costs nothing measurable when it is not used.",
  "C", "Keep", "C2.4:NFR-PERF-03 C3.3", "S2", "Q-17 Q-35", "M2", "BEN",
  note="SRC-C says \"zero\". A check per hook remains; the requirement is that it cannot be measured. The measurable form, from the plan: the pass that builds a generation report takes at most 5% of the engine's own time for a generation, at three sizes of population (ADR-0032).")

# ---------------------------------------------------------------- ART
r("ART-01", "Structured results",
  "A run's result is a structured, versioned artifact: status, stop reason, seed, generations, evaluations, elapsed time, guardrail settings, invalid counts, and ranked candidates with metrics and validation.",
  "A", "Keep", "A5§3", "S2", "Q-18", "M3+", "DET")
r("ART-02", "Two forms",
  "The same result is available as a summary for people and as structured data for machines.",
  "A, B", "Keep", "A5§3 A8§3 B2 B7", "S2", "Q-18", "M3", "DET")
r("ART-03", "Formats",
  "JSON for results; CSV or JSON lines for per-generation logs; binary snapshots where needed.",
  "A, B", "Keep", "A5§3 A8§2 B7", "S2", "Q-18", "M3+", "DET",
  note="JSON for results; JSON Lines for progress and records. No binary format in the first design (ADR-0017).")
r("ART-04", "Schema as contract",
  "The artifact schema is the contract between producers and consumers. A consumer can be replaced without touching a producer.",
  "A", "Keep", "A8§2", "S2", "Q-18", "M3+", "DET INS")
r("ART-05", "Data for views",
  "Artifacts carry what the views need: Pareto front, generation history, evaluation points, constraint-check results.",
  "A", "Keep", "A8§2", "S2", "Q-18", "M3+", "DET",
  note="An artifact contains no row of the user's data. A view that needs data points reads the data file again, and checks its digest first (ADR-0017).")
r("ART-06", "Nothing hidden",
  "Stop reasons and counts of skipped or invalid candidates are always shown.",
  "A", "Keep", "A5§4", "S2", "Q-18", "M3", "DET")
r("ART-07", "Identity by hash",
  "Artifacts and data sets are identified by identifiers and hashes.",
  "A", "Keep", "A10§2", "S2", "Q-18 Q-29", "M3+", "DET")
r("ART-08", "Write once",
  "An artifact is not changed after it is written.",
  "A", "Keep", "A3§3", "S3", "Q-29", "M3+", "DET",
  note="SRC-A says \"near-immutable\". A file is created once and never opened for writing again. What a local tool can give beyond that is detection (ADR-0026).")
r("ART-09", "Standard packaging",
  "Candidates, Pareto fronts, provenance and review summaries are packaged in one standard form.",
  "A", "Keep", "A2§4", "S2", "Q-18 Q-30", "M9+", "DET")
r("ART-10", "Format rules",
  "Every persistent format has a version, a rule for a reader that meets an unknown version (reject), and a canonical byte form for hashing.",
  "Architect", "Add", "S0§5", "S2", "Q-18", "M3", "DET PBT")
r("ART-11", "Stable machine output",
  "Machine-readable output uses fixed identifiers and does not depend on the locale.",
  "Architect", "Add", "—", "S2", "Q-18", "M3", "DET")
r("ART-12", "No data in artifacts",
  "No artifact, record or bundle contains a row of the user's data. Where a row has to be named, as in the report of a gate, it is named by its number in its file.",
  "Architect", "Add", "—", "S3", "Q-18 Q-27", "M3+", "PBT INS",
  note="Answers threat TH-36, which the investigation left open (ADR-0017, ADR-0024, ADR-0027). "
       "A view of data points, such as a residual, is drawn from the data file itself, which its reader gives (ART-05). "
       "Text that a person writes, such as a note, a rationale or a memo of a review, is recorded as written and travels in a bundle: what it says is that person's (ADR-0025).")
r("ART-13", "Readable by its own reader",
  "Whatever gefe writes, its own reader accepts. A run that would write more than a reader's limits allow is refused before it starts.",
  "Architect", "Add", "—", "S3", "Q-18 Q-25", "M3+", "PBT DET",
  note="A long run would otherwise end with a result that gefe itself refuses, or with a full disk (threat TH-45, ADR-0022).")

# ---------------------------------------------------------------- CLI
r("CLI-01", "Quick-start CLI",
  "A quick-start command line exists, and it does not weaken production safety.",
  "Owner", "Binding", "T4 A4q A5q", "S2", "Q-21", "M3+", "SMK")
r("CLI-02", "Minutes to a first result",
  "A first-time user installs gefe, runs it and reads a result within minutes.",
  "Owner", "Binding", "A4q A5q", "S4", "Q-21", "M3+", "SMK",
  note="The measurable form, from the plan: the first-use path of the guide runs as a script, from a fresh copy of the repository to the first summary, within an allowance of five minutes on the reference platform (ADR-0032).")
r("CLI-03", "Zero configuration",
  "A first run needs no configuration: presets supply population, generations, operators, seed and stop conditions.",
  "A", "Keep", "A4§1", "S2", "Q-21", "M3+", "SMK")
r("CLI-04", "Bundled samples",
  "Self-contained sample problems run with one command and no external data.",
  "A", "Keep", "A4§1 A5§1", "S4", "Q-35", "M3+", "SMK")
r("CLI-05", "Short by default",
  "Default limits are small: a first run ends within seconds to tens of seconds and cannot hang for long.",
  "A", "Keep", "A4§1 A5§1", "S4", "Q-21 Q-25", "M3+", "SMK",
  note="The measurable form, from the plan: a run with default settings ends within an allowance of ten seconds on one thread of the reference platform, and the caps of the experiment command bound every other run of it (ADR-0022, ADR-0032).")
r("CLI-06", "Readable result",
  "A run prints the best candidate, the progress of the score, the stop reason and the validation result.",
  "A", "Keep", "A4§1", "S2", "Q-18", "M3+", "DET")
r("CLI-07", "Own data",
  "A command fits the user's data: input file, target column, limits in seconds and generations, seed, output format, output file.",
  "A", "Keep", "A5§1", "S2", "Q-21 Q-23", "M6", "DET")
r("CLI-08", "Summary layout",
  "One screen: status and reason; seed, generations, evaluations and elapsed time; guardrails; ranked candidates; checks.",
  "A", "Keep", "A5§3", "S2", "Q-18", "M3+", "DET")
r("CLI-09", "All algorithms",
  "The CLI runs GA and each GP representation, with operators, population size, generations, seed, thread count, verbosity and output file.",
  "B", "Keep", "B4 B8 B13", "S2", "D-13 Q-21", "M3+", "SMK",
  note="SRC-A's examples cover symbolic regression only. This row keeps GA and every GP representation reachable from the command line (PRN-10). The plan schedules a part of it: a sample for each GA genotype and each GP form, a fit with each GP form, and options for the seed, the population, the limits, the threads, the result file and the form of the output. A choice of operators and levels of verbosity are not scheduled: the Rust API offers every operator. The owner decides that with the plan (D-13, ADR-0031).")
r("CLI-10", "Exit status",
  "The CLI exits with a non-zero status when something went wrong.",
  "B", "Keep", "B6", "S2", "Q-21", "M3", "DET")
r("CLI-11", "Installation",
  "One binary or a pure Rust crate. No Python runtime, no external service, no special system library.",
  "A", "Keep", "A4§2", "S2", "Q-20", "M3", "STA")
r("CLI-12", "Install routes",
  "`cargo install`; examples in the workspace; prebuilt binaries; container images.",
  "A", "Keep", "A4§2 A5§1", "S4", "D-13 Q-39", "M3+", "",
  note="Publishing a crate, a binary or an image needs the owner's authorization (CON-09). The plan schedules a part of this row: the repository at a tag, and the package registry on an authorization of its own. Prebuilt programs and container images are not scheduled. The owner decides that with the plan (D-13, ADR-0031, ADR-0034).")
r("CLI-13", "Configuration files",
  "Runs and jobs can be configured from files (TOML or JSON).",
  "A, B", "Keep", "A7§1 B11", "S2", "Q-21", "M8", "DET PBT",
  note="Job and policy files are JSON, read by the bounded reader that reads every artifact. The experiment command takes options, or a result file to repeat (ADR-0018, ADR-0019).")
r("CLI-14", "History and resume",
  "One command lists past runs. Another resumes a run from a state file.",
  "B", "Backlog", "B9 B13", "S4", "Q-19", "L", "")

# ---------------------------------------------------------------- API
r("API-01", "Thin Rust API",
  "A thin, convenient Rust API exists.",
  "Owner", "Binding", "T4", "S2", "Q-21", "M2", "INS")
r("API-02", "Facade",
  "A search starts in a few lines through presets and builders, apart from the detailed traits for advanced users.",
  "A", "Keep", "A4§1 A5§2", "S2", "Q-21", "M2+", "DET")
r("API-03", "Promotion path",
  "The facade is a thin layer over the core traits and job specifications. A trial is promoted to governed execution by adding configuration, gates and job control, not by rewriting.",
  "A", "Keep", "A4§3", "S2", "Q-21", "M8+", "INS")
r("API-04", "Limits in every configuration",
  "A facade configuration always carries a seed and limits, with safe defaults.",
  "A", "Keep", "A4§3 A5§2", "S2", "Q-21 Q-25", "M2", "PBT",
  note="Limits have safe defaults and cannot be removed. The seed has no default in the Rust API: it is a required argument, so that repeated runs are not identical by accident (ADR-0019).")
r("API-05", "Examples",
  "Examples are provided in the README or an `examples/` directory, and as a tutorial.",
  "B", "Keep", "B2 B8 B11", "S4", "Q-34", "M2+", "SMK")
r("API-06", "Composable traits",
  "Public traits are object-safe or generic, so that parts can be combined.",
  "B", "Keep", "B4", "S2", "Q-02", "M1", "INS",
  note="The traits are generic, with static dispatch. Because no method is generic and the random stream is one concrete type, each trait can also be used behind a pointer (ADR-0004).")

# ---------------------------------------------------------------- VIS
r("VIS-01", "Visualization matters",
  "Visualization and GUI support are part of verifying results.",
  "Owner", "Binding", "A8q T2", "S2", "", "M10+", "INS")
r("VIS-02", "Independent viewer",
  "Visualization and human review are separate from the search engine.",
  "Owner", "Binding", "T7", "S2", "Q-07", "M10+", "STA")
r("VIS-03", "Views",
  "Pareto fronts, fitness progression, diversity, expression trees, prediction curves, residuals and extrapolation behavior.",
  "Owner", "Binding", "T7", "S4", "Q-40 Q-42", "M10+", "DEM DET")
r("VIS-04", "Comparison and summaries",
  "Candidates can be compared, and validation is summarized.",
  "Owner", "Binding", "T7 A9q", "S4", "Q-40 Q-42", "M10+", "DEM")
r("VIS-05", "Languages",
  "Any GUI supports several languages.",
  "Owner", "Binding", "RULES-U", "Later", "Q-40", "M13", "DET")
r("VIS-06", "Testable GUI",
  "GUI behavior is checked at the cheapest level that can prove it: state logic without a UI, then a headless UI, then the real UI. Layout holds for every text size, language, theme and window size.",
  "Owner", "Binding", "RULES-U", "S3", "Q-31 Q-40", "M13", "DET DEM")
r("VIS-07", "Automation hooks",
  "The window size is set at launch. Every directory the application reads can be redirected. Theme and locale are fixed by its own configuration file. Actions are reachable through the accessibility interface.",
  "Owner", "Binding", "RULES-U", "Later", "D-10 Q-40", "M13", "DEM",
  note="These rules constrain the choice of toolkit (D-10).")
r("VIS-08", "Reviewers",
  "The viewer serves field staff and domain experts who compare, verify and adopt candidates.",
  "Owner", "Binding", "A9q", "S4", "Q-40", "M10+", "INS")
r("VIS-09", "Artifacts only",
  "The viewer reads artifacts: candidates, Pareto fronts, validation reports, generation histories and metadata.",
  "A", "Keep", "A8§2 A9§1", "S2", "Q-18", "M10+", "STA")
r("VIS-10", "Static reports",
  "Reports are generated without a display (SVG, HTML, Markdown or chart data) and can be used in CI and batch work. The same figures can be produced again later.",
  "A", "Keep", "A8§2 A8§3", "S2", "Q-42", "M10", "DET")
r("VIS-11", "Interaction",
  "Select candidates on the Pareto front, expand expression trees, explore extrapolation with sliders, and overlay several candidates.",
  "A", "Keep", "A8§2", "Later", "Q-40", "M13", "DEM")
r("VIS-12", "Layout",
  "A summary band (job identity, reproducibility data, guardrail and validation badges, adoption status) above three panes: Pareto front and candidate list; behavior, fit and extrapolation; validation, provenance and decision.",
  "A", "Keep", "A9§1", "Later", "Q-40", "M13", "DEM",
  note="To be checked against PRN-07 when the viewer is designed: the layout shows a great deal at once.")
r("VIS-13", "Extrapolation view",
  "The view extends beyond the training range by a chosen amount. With several inputs, one is varied while the others are fixed.",
  "A", "Keep", "A8§1 A9§1", "S4", "Q-40 Q-42", "M10+", "DEM DET")
r("VIS-14", "Two levels of detail",
  "The display switches between raw detail for experts and a readable form for field staff.",
  "A", "Keep", "A9§3", "Later", "Q-40", "M13", "DEM")
r("VIS-15", "Review flow",
  "Check the run's health; narrow candidates from the Pareto front; compare behavior and structure; examine gates and provenance; decide and export.",
  "A", "Keep", "A9§2", "S4", "Q-28 Q-40", "M10+", "DEM")
r("VIS-16", "Balanced candidates marked",
  "Candidates that balance simplicity and accuracy are marked.",
  "A", "Keep", "A8§1 A9§1", "Later", "Q-40", "M13", "DET",
  note="SRC-A calls this the elbow point and gives no definition.")
r("VIS-17", "Live progress",
  "The viewer can load progress snapshots of a running job.",
  "A", "Backlog", "A8§2", "Later", "Q-40", "L", "",
  note="SRC-B puts real-time interaction out of scope (conflict X-31).")
r("VIS-18", "Viewer technology",
  "A native toolkit or a browser-based viewer. Either can be replaced, since the artifact schema is the contract.",
  "A, B", "Keep", "A8§2 B7 B12", "Later", "D-10", "M13", "",
  note="By the owner's decision D-10 of 2026-12-15 the toolkit is chosen by a trial against the GUI rules, when the viewer is planned.")
r("VIS-19", "External tools",
  "Output can be read by external tools such as notebooks and dashboards.",
  "B", "Keep", "B7 B11", "S2", "Q-18", "M3+", "INS",
  note="This follows from open formats (ART-03). gefe ships no such tool.")

# ---------------------------------------------------------------- REV
r("REV-01", "Records",
  "Review notes and adoption records are kept.",
  "Owner", "Binding", "T7", "S3", "Q-28", "M11", "DET",
  note="Review and handoff are designed for expressions, which are what leaves gefe as a rule. A job whose candidates have another form ends with its verified directory, and has no review in this design (ADR-0025).")
r("REV-02", "Edited means new",
  "A candidate modified by a person receives a new identity and is validated afresh.",
  "Owner", "Binding", "T7 A11q", "S3", "Q-28", "M11", "PBT DET",
  note="Met for expressions: review is designed for them (REV-01, ADR-0025).")
r("REV-03", "Structured conditions",
  "Conditional adoption uses structured applicability conditions, fallback behavior and review deadlines.",
  "Owner", "Binding", "T7 A11q", "S3", "Q-28", "M11", "DET",
  note="Met for expressions: review is designed for them (REV-01, ADR-0025).")
r("REV-04", "No write to production",
  "The viewer never modifies production configuration directly.",
  "Owner", "Binding", "T7", "S3", "Q-30", "M11+", "STA INS")
r("REV-05", "Append-only audit",
  "Audit records are append-only.",
  "Owner", "Binding", "T7", "S3", "Q-29", "M9+", "PBT",
  note="gefe only adds records, and has no code that changes one. A file system cannot hold that against its own user, so each record is linked to the one before it, and a change shows to whoever kept the digest of the manifest (REV-25, ADR-0026).")
r("REV-06", "Handoff artifacts",
  "Validated handoff artifacts are provided for existing approval and configuration-management systems.",
  "Owner", "Binding", "T7 A10q", "S3", "Q-30", "M11", "DET",
  note="Met for expressions: handoff is designed for them. The artifact is a bundle, from which an organization makes what its systems take (REV-01, REV-18, ADR-0027).")
r("REV-07", "Decision aid",
  "Recording an adoption deploys nothing. Deployment stays with the existing release and approval flow.",
  "A", "Keep", "A9§3 A10§1", "S3", "Q-30", "M11", "INS")
r("REV-08", "States and verdicts",
  "Review states: unreviewed, pending, adopted, sent back. Verdicts: adopted, adopted with conditions, rejected.",
  "A", "Keep", "A9§1 A10§2", "S3", "Q-28", "M11", "PBT",
  note="Two vocabularies from two exchanges (conflict X-20) became one list of four verdicts: adopted, adopted with conditions, sent back, declined. The state of a candidate is read from the events and is never stored. \"Pending\" is not kept, and \"rejected\" stays the word for a job that was not admitted (ADR-0025).")
r("REV-09", "Decision record",
  "A record links the job (ID, seed, versions) and the candidate (ID, rank, raw and simplified expression, complexity). It carries hashes of the job artifact and the data set, a snapshot of validation results, and the decision: verdict, reviewer, time, rationale, caveats and comparison notes.",
  "A", "Keep", "A10§2 A11§3", "S3", "Q-28", "M11", "DET")
r("REV-10", "Edit lineage",
  "An edited candidate records its origin as human-modified, the candidate it derives from, the difference, the editor, the time and the reason.",
  "A", "Keep", "A10§4 A11§1", "S3", "Q-28", "M11", "DET")
r("REV-11", "Validation revoked on change",
  "Any change to a candidate's expression, coefficients or structure revokes its validated status at once. The same gates run again, and their result is a new snapshot.",
  "A", "Keep", "A11§1", "S3", "Q-27 Q-28", "M11", "PBT")
r("REV-12", "Scores kept apart",
  "An edited candidate does not inherit the search metrics of the original. Reference scores and re-evaluation scores are recorded separately.",
  "A", "Keep", "A11§1", "S3", "Q-28", "M11", "DET")
r("REV-13", "Mandatory condition fields",
  "Applicable range, fallback outside the range, and review deadline are mandatory structured fields. A memo for people is separate.",
  "A", "Keep", "A11§2 A11§4", "S3", "Q-28", "M11", "PBT")
r("REV-14", "Gate for conditions",
  "All gates pass within the applicable range, and the fallback outside it is defined and tested.",
  "A", "Keep", "A11§2 A11§3", "S3", "Q-27", "M11", "DET",
  note="The gates run again for the narrower domain. What the rule gives outside it is a fixed value or `no_answer`: it is checked when the verdict is recorded and again on receipt, and the test vectors hold points outside (ADR-0024, ADR-0025, ADR-0027).")
r("REV-15", "Guarded handoff",
  "Conditions, expression, fallback and deadline are handed over as one rule definition. A receiving system that cannot interpret the guard must reject it.",
  "A", "Keep", "A11§2", "S3", "Q-30", "M11", "DET",
  note="gefe cannot enforce what a receiving system does. A bundle has no form of the rule without where it applies and what it gives elsewhere, and a checker runs on receipt (ADR-0027).")
r("REV-16", "Locked until validated",
  "Adoption and export stay locked, in the interface and behind it, until validation of the exact candidate has completed.",
  "A, B", "Keep", "A11§4 B9", "S3", "Q-28", "M11", "PBT")
r("REV-17", "History kept",
  "Edits and changed conditions never overwrite earlier judgments or validation results.",
  "A, B", "Keep", "A11§4 B9", "S3", "Q-29", "M11", "PBT")
r("REV-18", "Handoff patterns",
  "(A) A pull request to configuration management. (B) A change request or ticket. (C) A self-contained bundle with a checksum.",
  "A, B", "Keep", "A10§3 B9", "S3", "Q-30", "M11", "DET",
  note="The bundle is built: it needs no other system. A pull request or a ticket is made from it by the organization, because gefe talks to no other system (ADR-0027).")
r("REV-19", "Re-validation on receipt",
  "Before deployment, the receiving side validates again: schema, basic tests and constraint checks.",
  "A", "Keep", "A10§4", "S3", "Q-30", "M11", "DET",
  note="The check on receipt takes the digest of the bundle that the receiving side expects, verifies the bundle, holds the rule against the verdict, evaluates every test vector, and runs again the gates that need no data. The results that need data are read from the events, and the output says which. It is run with the gefe version that made the bundle (ADR-0026, ADR-0027).")
r("REV-20", "Fallback handed over",
  "The rule or model to return to, and the conditions for retreat, are part of the handoff.",
  "A", "Keep", "A10§4", "S3", "Q-28 Q-30", "M11", "DET",
  note="What a rule gives where it does not apply is a fixed value, or `no_answer`: the receiving system goes on as before. A second formula as a fallback is deferred (ADR-0025).")
r("REV-21", "Send-back notes",
  "A candidate that is sent back carries notes that feed the next search.",
  "A", "Keep", "A9§2 A10§2", "S3", "Q-28", "M11", "DET",
  note="The notes are the rationale of the verdict `sent_back`. A person reads them and writes the next request: gefe carries nothing into a search by itself (ADR-0025).")
r("REV-22", "Signatures",
  "Records and bundles are signed.",
  "A, B", "Change:REV-26", "A10§1 A10§3 B9", "S3", "Q-29", "M11", "",
  note="No source says who holds the keys. gefe signs nothing, because it holds no key. It produces one digest that stands for a directory, and an organization signs that with its own tools and keys (ADR-0026).")
r("REV-23", "Reviewer identity",
  "Review events record who acted and when.",
  "A, B", "Keep", "A10§2 A11§3 B9", "S3", "Q-29", "M11", "DET",
  note="The identity is whatever is stated, and records call it so; see REV-26.")
r("REV-24", "Run ledger",
  "Each run's configuration and results are appended to a ledger file or a database.",
  "B", "Backlog", "B9", "S3", "Q-29", "L", "",
  note="A job is its directory, with its own linked records (ADR-0026). A ledger across jobs, or a database, is revisited when a daemon is scheduled (D-04).")
r("REV-25", "Tamper-evident records",
  "Audit records are hash-linked, so that a change or a removal can be detected. Documents call this tamper-evident, never tamper-proof.",
  "Architect", "Add", "S0§6", "S3", "Q-29", "M9+", "PBT")
r("REV-26", "Authority stays outside",
  "gefe records the identity it is given. Authentication and approval authority stay with the receiving system.",
  "Architect", "Add", "S0§6", "S3", "Q-29", "M11", "DOC")
r("REV-27", "Given dates",
  "A deadline is judged against a date that the caller gives. No decision about a deadline reads the clock.",
  "Architect", "Add", "—", "S3", "Q-28", "M11", "DET PBT",
  note="Answers threat TH-39, which the investigation left open (ADR-0025).")
r("REV-28", "Bundle identity",
  "A bundle is identified by the digest of its manifest. The export prints it, the receiving side states it to the check on receipt, and the check prints it again for the receiving system to record.",
  "Architect", "Add", "—", "S3", "Q-30", "M11", "DET",
  note="Answers threat TH-33 as far as gefe can. A verdict given after a bundle has left does not reach it. The stated digest is also what holds a bundle to its origin: a bundle that someone put together by hand agrees with itself (ADR-0027).")
r("REV-29", "Test vectors",
  "A bundle carries test vectors at points inside, on the border of and outside the domain in which its rule applies, with each expected answer as the exact bits of a number or as `no_answer`. The check on receipt evaluates every one.",
  "Architect", "Add", "—", "S3", "Q-30", "M11", "PBT DET",
  note="The validated function is the one that gefe's evaluator computes. The vectors show where another implementation differs, at the points they hold (ADR-0027).")

# ---------------------------------------------------------------- INT
r("INT-01", "Thin adapters",
  "CLI, HTTP and MCP are thin adapters over the job layer.",
  "A", "Keep", "A2§1 A2§3 A3§4 A7§5", "S2", "D-04 Q-07", "M9", "INS")
r("INT-02", "Narrow MCP surface",
  "MCP tools only start jobs, read progress, fetch candidates and cancel. The search itself runs on the governed side.",
  "A", "Keep", "A3§4", "Later", "D-04 Q-41", "L", "",
  note="Applies when a listener is built (D-04).")
r("INT-03", "Server-side limits",
  "External requests are validated strictly against a schema. Limits are fixed by policy on the server side. No client can relax a guardrail.",
  "A", "Keep", "A3§3 A6§2", "S3", "D-04 Q-26", "L", "PBT",
  note="Applies when a listener is built (D-04).")
r("INT-04", "Access control",
  "Authentication and authorization at the control plane. One client cannot cancel or inspect another's jobs.",
  "A", "Decide:Q-41", "A3§1 A3§2", "Later", "D-04 Q-41", "L", "",
  note="Named by SRC-A, specified by no source. It is designed when a listener is scheduled (D-04).")
r("INT-05", "Robust to disconnects",
  "Timeouts and reconnects cause no duplicate job, no inconsistent state and no orphaned worker.",
  "A", "Keep", "A3§2 A3§3", "Later", "D-04 Q-41", "L", "",
  note="Applies when a listener is built (D-04).")
r("INT-06", "No loose route",
  "No experiment mode can be reached from an external route.",
  "A", "Keep", "A6§1", "S3", "Q-21", "M3", "STA INS")
r("INT-07", "Daemon",
  "A daemon accepts jobs from configuration files or a control plane, and applies policy and gates.",
  "A", "Backlog", "A7§1", "S2", "D-04 Q-22", "L", "",
  note="No daemon until one is scheduled (D-04). If built, it is a crate and a binary of its own.")
r("INT-08", "Exporters and service inputs",
  "Metrics exporters; a web API; problem definitions read from service APIs.",
  "B", "Backlog", "B4 B11", "S4", "D-04 Q-20", "L", "")
r("INT-09", "Language bindings",
  "Bindings for other languages.",
  "C", "Decline", "C0", "—", "", "—", "",
  note="SRC-C names them only among the things it could not verify. Proposed as a non-goal (N-07).")

# ---------------------------------------------------------------- SAF
r("SAF-01", "Structural separation",
  "Casual experiments are structurally separate from governed production execution.",
  "Owner", "Binding", "T3 A6q A7q", "S3", "Q-21", "M3+", "STA INS")
r("SAF-02", "No relaxation switch",
  "Production execution has no switch that relaxes a guardrail.",
  "Owner", "Binding", "T3", "S3", "Q-26", "M8+", "STA INS")
r("SAF-03", "Defined safeguards",
  "Fail-closed behavior, validation gates, audit trails and human-review requirements are defined.",
  "Owner", "Binding", "T3", "S3", "Q-27 Q-28 Q-29", "—", "INS")
r("SAF-04", "Security review topics",
  "The security and reliability design covers evaluator isolation, runaway computation, memory and execution limits, unsafe arithmetic, concurrency, cancellation, reproducibility and external API misuse.",
  "Owner", "Binding", "T3 A3q", "S3", "Q-24 Q-25", "—", "INS")
r("SAF-05", "Untrusted candidates",
  "What evolution produces is treated like unverified input.",
  "A", "Keep", "A3§1", "S3", "Q-24", "M2+", "PBT")
r("SAF-06", "Scope, not relaxation",
  "The experiment side is looser only by scope: sample or small data, short enforced time limits, output kept to local reports.",
  "A", "Keep", "A6§2", "S3", "Q-21", "M3+", "INS DET")
r("SAF-07", "Basics always on",
  "The experiment side keeps time limits, step limits, safe arithmetic and seed recording.",
  "A", "Keep", "A4§3 A7§4", "S3", "Q-21 Q-25", "M3+", "SMK PBT")
r("SAF-08", "No bridge",
  "The experiment binary never connects to a production job store or to a route with external side effects.",
  "A", "Keep", "A6§2 A7§1", "S3", "Q-21", "M8", "STA")
r("SAF-09", "Separate configuration types",
  "Experiment and governed execution use different configuration types. The first has no production parameter; the second has no relaxation field.",
  "A", "Keep", "A7§2", "S2", "Q-21", "M8", "STA")
r("SAF-10", "Fail closed on governed routes",
  "When a constraint check, a validation gate, configuration validation or a limit setting is defective or fails, the work stops with an error. It never passes by loosening.",
  "A", "Keep", "A6§2", "S3", "Q-27", "M8+", "DET PBT")
r("SAF-11", "Abort on violation",
  "On any safety violation (panic, crash, timeout) the run aborts with an error.",
  "B", "Change:SAF-19", "B2 B6", "S3", "Q-05", "—", "",
  note="Right for system faults. A failing candidate is routine in GP and must not end the run (ENG-12).")
r("SAF-12", "No switch in the core",
  "The core has no relaxation flag and reads no environment variable.",
  "A", "Keep", "A7§1", "S2", "Q-07", "M1", "STA",
  note="No code of gefe reads one. Each command installs a panic hook of its own, because the hook of the standard library reads one. One read stays in the standard library, when memory cannot be allocated: it changes what is printed while the process ends, and nothing else (ADR-0029).")
r("SAF-13", "Experiment data",
  "The experiment side handles only synthetic, anonymized or small sample data, never production data.",
  "A", "Change:SAF-06", "A6§2", "S3", "Q-21", "—", "",
  note="Software cannot tell what a file contains. This becomes a documented boundary plus an enforced size limit.")
r("SAF-14", "Untrusted input",
  "User-supplied fitness or simulation code, constraint definitions such as grammars, and data from integrations are untrusted. External input passes through safe parsers, and unexpected behavior is logged.",
  "B", "Keep", "B6 B9", "S3", "D-08 Q-24", "M3+", "PBT FUZ",
  note="Data and definitions can be validated. Code that runs inside the process cannot; its status is D-08.")
r("SAF-15", "Trusted operator",
  "The CLI user and configuration files are trusted.",
  "B", "Change:Q-24", "B9", "S3", "Q-24", "—", "",
  note="SRC-A treats users and their job parameters as of limited trust (conflict X-13). Trust is now stated for each boundary and not for a person: the person at the experiment command is trusted, the requester of a governed job is bounded by the policy, and every file is untrusted (ADR-0021).")
r("SAF-16", "No unsafe code",
  "`unsafe` is forbidden in the core and representation crates.",
  "C", "Keep", "C2.4:NFR-CONC-01", "S3", "Q-32", "M1+", "STA",
  note="Extended to every crate of gefe (ADR-0029).")
r("SAF-17", "Documented boundaries",
  "Trust boundaries are documented.",
  "A, B", "Keep", "A3§1 B9", "S3", "Q-24", "—", "DOC")
r("SAF-18", "Least privilege",
  "Evaluators and hooks get no network or file access.",
  "A", "Keep", "A3§3", "S3", "D-08", "L", "INS",
  note="Built-in evaluators have no such access by construction. For external code it takes isolation (EVL-06).")
r("SAF-19", "Fault classes",
  "A candidate fault (invalid structure, failed mapping, evaluation error, exhausted budget) is contained, counted and reported, and the run goes on. A system fault (broken invariant, I/O failure, failed gate machinery, invalid configuration) stops the run with an error.",
  "Architect", "Add", "S0§6", "S2", "Q-05", "M1+", "PBT DET")
r("SAF-20", "Exact guarantee",
  "The governed guarantee is stated exactly: governed entry points offer no relaxation, and limits only tighten. A program that calls the engine library directly is outside it.",
  "Architect", "Add", "S0§6", "S3", "Q-21", "M8+", "DOC")
r("SAF-21", "Limits and their enforcement",
  "Each limit is guaranteed by construction, enforced cooperatively at stated points, or declared to need process isolation. The documentation lists every limit with its mechanism.",
  "Architect", "Add", "S0§5", "S3", "Q-25", "M1+", "DOC PBT",
  note="Four kinds in the end: by construction, at a check, at admission, and outside gefe (ADR-0022).")
r("SAF-22", "No panic from input",
  "No input through a public interface (arguments, files, artifacts, job requests) causes a panic, an abort or unbounded use of resources.",
  "Architect", "Add", "—", "S3", "Q-32", "M1+", "PBT FUZ")
r("SAF-23", "Escaped output",
  "Text that comes from data (column names, labels, notes, expressions) is escaped in every report, export and terminal output.",
  "Architect", "Add", "—", "S3", "Q-18", "M3+", "PBT")
r("SAF-24", "Bounded parsers",
  "Parsers of data, grammars, job requests, artifacts and bundles enforce limits on size and nesting.",
  "Architect", "Add", "—", "S3", "Q-23", "M3+", "PBT FUZ")
r("SAF-25", "Panic in supplied code",
  "A panic in code that a user supplies ends the run as a system fault. It is never counted as a fault of a candidate, and the other workers stop before their next evaluation.",
  "Architect", "Add", "—", "S3", "D-08 Q-24", "M2", "DET STR",
  note="Answers threat TH-29, which the investigation left open (ADR-0008, ADR-0015, ADR-0021).")
r("SAF-26", "Checked sizes",
  "A size, a count, an index or a cost that comes from input or from a candidate is computed with checked operations and checked conversions. A number that a result depends on has a width that no platform changes.",
  "Architect", "Add", "—", "S3", "Q-32", "M1+", "STA PBT",
  note="Answers threat TH-31, which the investigation left open (ADR-0029).")
r("SAF-27", "Evidence is a job directory",
  "Review and handoff accept a candidate only from a job directory that verifies. What a result file says about its own origin is not evidence.",
  "Architect", "Add", "—", "S3", "Q-24 Q-28", "M9+", "PBT DET",
  note="Otherwise an experiment's result, or a file made by hand, could pass for a governed one (ADR-0021, ADR-0025).")
r("SAF-28", "Exit status fails closed",
  "Only exit status 0 is success. For the command that runs a governed job, 0 means that the job ended and that at least one candidate is validated.",
  "Architect", "Add", "—", "S3", "Q-21 Q-32", "M3+", "SMK DET",
  note="A script that reads the status cannot take a job without a validated candidate for a success. The commands that report on a job directory say by their status that they could report, and print the state in their first line (threat TH-46; ADR-0019, ADR-0024, ADR-0029).")
r("SAF-29", "No code in governed execution",
  "Governed execution runs gefe's own parts only. Neither its command nor its library accepts an evaluator, an operator, a mapping, a selection, a collector, an observer or a gate of the user's own.",
  "Architect", "Add", "—", "S3", "D-08 Q-24", "M8", "STA INS",
  note="With one such part in its process, a job can promise none of what it promises. Decided with ADR-0021 and D-08 on 2026-12-15. Whether a job takes such code once evaluation in a worker process exists is part of question Q-45.")

# ---------------------------------------------------------------- VER
r("VER-01", "Testing strategy",
  "Testing centers on property-based, regression, deterministic, smoke and stress tests.",
  "Owner", "Binding", "T3", "S3", "Q-31", "—", "INS")
r("VER-02", "Limits stated",
  "The limits of testing and the remaining risks are documented.",
  "Owner", "Binding", "T3 A1q", "S3", "Q-31", "—", "DOC")
r("VER-03", "Tests over proofs",
  "Assurance of the engine and the evaluators rests on property-based testing and test design, not on formal verification.",
  "Owner", "Binding", "A1q", "S3", "Q-31", "—", "INS")
r("VER-04", "Tests per milestone",
  "Every milestone adds unit, property-based and regression tests, and runs formatting, linting, tests and documentation checks.",
  "Owner", "Binding", "T5", "S4", "Q-34", "M1+", "INS")
r("VER-05", "Acceptance criteria",
  "Every milestone has acceptance criteria.",
  "Owner", "Binding", "T4", "S4", "Q-34", "—", "INS")
r("VER-06", "Release review",
  "A release review verifies: workspace integrity and dependency boundaries; API consistency and documentation; GA and GP correctness; operator and representation invariants; evaluator safety and resource limits; deterministic reproducibility; validation and audit functions; CLI and example usability; performance and regression behavior.",
  "Owner", "Binding", "T6", "S4", "Q-37", "—", "INS")
r("VER-07", "Properties",
  "Property-based tests cover: closure; safe mapping; round trip; simplification; evaluator boundaries; step budgets; seed reproducibility; elitism; cancellation.",
  "A, B", "Keep", "A1§1 A1§4 B2 B3 B10", "S3", "Q-31", "M1+", "PBT")
r("VER-08", "Regression tests",
  "Fixed tests pin past defects, boundary cases, known optima and benchmark problems.",
  "A, B", "Keep", "A1§4 B10", "S3", "Q-31", "M1+", "REG")
r("VER-09", "Smoke tests in CI",
  "The whole loop runs in CI with few generations and small populations. The experiment binary's samples complete quickly and normally.",
  "A, B", "Keep", "A1§4 A7§3 B10", "S3", "Q-31 Q-36", "M1+", "SMK")
r("VER-10", "Workspace-wide",
  "Property and regression tests of core and guardrails run across the whole workspace.",
  "A", "Keep", "A7§3", "S3", "Q-36", "M1+", "INS")
r("VER-11", "Stress tests",
  "Long runs, large populations, many threads and simulated timeouts look for leaks, performance problems and concurrency defects.",
  "A, B, C", "Keep", "A1§2 B10 C2.4:NFR-CONC-01", "S3", "Q-31", "M1+", "STR")
r("VER-12", "Known limits",
  "Tests do not prove termination for every input, the absence of rare boundary combinations, the absence of timing-dependent defects, or domain validity.",
  "A", "Keep", "A1§2", "S3", "Q-31", "—", "DOC",
  note="Each limit is answered elsewhere: by construction (EVL-09), by stress tests (VER-11), by validation gates and human review (GRD-02, REV-01). What remains is stated in the testing strategy and put to the owner (D-12).")
r("VER-13", "Proofs for the remainder",
  "Formal verification or isolation is considered only for small, stable safety boundaries where failure would be catastrophic.",
  "A", "Keep", "A1§3 A1§4", "S3", "Q-31", "L", "INS")
r("VER-14", "Pass or fail",
  "Every feature has explicit pass and fail conditions.",
  "B", "Keep", "B10", "S4", "Q-34", "—", "INS")
r("VER-15", "CI matrix",
  "CI runs the tests on every change, with no default features and with all features, with lints treated as errors and a clean advisory check.",
  "B, C", "Keep", "B2 B10 C1.4", "S4", "D-06 D-09 Q-36", "M1", "STA",
  note="SRC-C adds a feature powerset, a WebAssembly target and a minimum-version job. D-06 settles the target: one job builds the core layer for a target without the standard library (QLT-09). gefe has one feature, so the tests run with it and without it. One job builds and tests with the minimum Rust version (D-09, ADR-0033).")
r("VER-16", "Benchmarks",
  "Allocation and throughput benchmarks; scaling over population sizes from 100 to 100,000; a published baseline.",
  "C", "Backlog", "C1.4 C2.4:NFR-PERF-01 C2.4:NFR-PERF-02 C2.5", "S4", "Q-35", "L", "BEN",
  note="Benchmarks with a recorded baseline come with every milestone (QLT-03, ADR-0032). What this row adds stays in the backlog: counts of allocations, and populations up to 100,000.")
r("VER-17", "Standard problems",
  "GA is checked on Sphere, Rastrigin and Rosenbrock; N-Queens, knapsack and TSP; ZDT and DTLZ.",
  "C", "Keep", "C1.4 C2.5", "S4", "D-13 Q-35", "M1+", "REG",
  note="Decided with the plan on 2026-12-15 (D-13). The objective is kept. GA is checked on problems with a known optimum over each of the four genotypes, defined by code in the repository. A problem carries a published name only after its definition was compared with the publication (ADR-0031, ADR-0032). The sets for several objectives would wait for an engine that selects by dominance (GA-09).")
r("VER-18", "Monotonic improvement",
  "Tests show that the best fitness improves monotonically and that the search converges.",
  "B", "Decline", "B10", "—", "", "—", "",
  note="Neither is a property of an evolutionary run. The valid forms are ENG-09 and a seeded regression on a problem with a known optimum (VER-08).")
r("VER-19", "Whole-run determinism tests",
  "Determinism tests compare complete run records, across repeated runs and across thread counts.",
  "Architect", "Add", "—", "S3", "Q-31", "M1+", "DET")
r("VER-20", "Generator quality",
  "Property-test generators are measured (sizes, depths, special values) and produce boundary cases on purpose.",
  "Architect", "Add", "~A1§2", "S3", "Q-31", "M1+", "INS")
r("VER-21", "More techniques",
  "Fuzzing of parsers, an interpreter that detects undefined behavior, and mutation testing of the test suite are evaluated in S3.",
  "Architect", "Add", "—", "S3", "Q-31", "—", "INS",
  note="All three are adopted, each for a stated use (ADR-0028).")
r("VER-22", "Reference values",
  "An expected value in a test comes from an independent reference, and the test names it. A value that gefe produced itself is labeled as pinned.",
  "Architect", "Add", "—", "S3", "Q-31", "M1+", "INS",
  note="A value typed from memory agrees with a wrong implementation as readily as with a right one (ADR-0028).")

# ---------------------------------------------------------------- QLT
r("QLT-01", "Performance targets",
  "Performance is a priority. Targets are set in implementation planning and checked at release review.",
  "Owner", "Binding", "T0 T4 T6", "S4", "Q-35", "—", "BEN",
  note="No source gives a number. The plan has four allowances of time and memory, four targets that a measurement can miss, and for each benchmark a recorded baseline with a tolerance. The owner sets a target for each benchmark at the release review of its phase (ADR-0032).")
r("QLT-02", "Low overhead",
  "Framework overhead stays low next to the cost of fitness evaluation.",
  "C", "Keep", "C2.4:NFR-PERF-01 C3.3", "S4", "Q-35", "M1+", "BEN",
  note="SRC-C reports that fitness evaluation takes over 80% of run time in typical workloads. Not checked. The time of the engine and the driver for each individual and generation is measured and published, and the guide says for which cost of an evaluation it stays below 5% of a run (ADR-0032).")
r("QLT-03", "Measured claims",
  "Performance claims rest on benchmarks kept in the repository. Targets are set from measured baselines.",
  "Architect", "Add", "S0§6", "S4", "Q-35", "M1+", "BEN",
  note="The benchmarks are programs in the repository, with a harness of gefe's own. Their results are recorded with the machine they were taken on (ADR-0032).")
r("QLT-04", "Minimal dependencies",
  "Dependencies are minimal.",
  "Owner", "Binding", "T0", "S2", "Q-20", "M1+", "STA")
r("QLT-05", "Pure Rust",
  "Pure-Rust dependencies are preferred, and no external runtime is required.",
  "A, B", "Keep", "A4§2 B12", "S2", "Q-20", "M1+", "STA")
r("QLT-06", "Named dependencies",
  "The sources name rand, rayon and a logging facade for the core; thiserror, smallvec and serde; clap; petgraph; tokio; wasmtime; tracing, metrics and OpenTelemetry; proptest and criterion.",
  "B, C", "Change:QLT-08", "B3 B4 B6 B7 B8 C1.3", "S2", "Q-20", "—", "",
  note="Every crate that the sources name has a recorded decision (ADR-0018). Admitted at run time: `clap`, for the commands. Admitted for tests: `proptest`. The others are not admitted.")
r("QLT-07", "No default features",
  "Dependencies of core crates are taken without their default features.",
  "C", "Keep", "C1.3 C1.5:RSK-03", "S2", "Q-20", "M1+", "STA")
r("QLT-08", "Admission of dependencies",
  "A dependency is admitted by a recorded decision: need, alternatives, maintenance and license. Advisories and licenses are checked automatically.",
  "Architect", "Add", "—", "S2", "Q-20 Q-33", "M1+", "STA INS")
r("QLT-09", "`no_std` core layer",
  "The core layer builds with `no_std` and `alloc`: engine, representations and built-in evaluation. One CI job builds it for a target that has no standard library. No embedded platform is promised.",
  "A, C", "Keep", "A2§3 C1.1 C1.4 C2.4:NFR-PORT-01 C3.3", "S2", "D-06", "M1+", "STA",
  note="The owner's decision D-06, option d. Narrower than SRC-C, which asks for WebAssembly and embedded targets as platforms.")
r("QLT-10", "Toolchain",
  "Minimum Rust version 1.85. `resolver = \"3\"` is declared in the workspace root.",
  "C", "Change:D-09", "C1.3", "S4", "D-09", "M1", "STA",
  note="The resolver statement is verified (investigation, check 1). The number 1.85 is the source's, and it does not stand. By the owner's decision D-09 of 2026-12-15 the minimum version is not set for good: it is determined flexibly and looked at again as things change. ADR-0036 says how: one stated number at any time, 1.89 at the start.")
r("QLT-11", "Stated support",
  "Supported platforms and the minimum Rust version are stated.",
  "Architect", "Add", "—", "S4", "D-09", "M1+", "DOC")

# ---------------------------------------------------------------- DOC
r("DOC-01", "Well documented",
  "The workspace is well documented.",
  "Owner", "Binding", "T0", "S4", "", "M1+", "DOC")
r("DOC-02", "Kept current",
  "Documentation is updated with every milestone and verified at release.",
  "Owner", "Binding", "T5 RULES-G", "S4", "", "M1+", "DOC")
r("DOC-03", "Usage documentation",
  "Examples, a tutorial and API documentation.",
  "B, C", "Keep", "B2 B8 B11 C1.4", "S4", "Q-34", "M1+", "DOC")
