# Architectural Proposals

*Stage S1, initial investigation. Status: an inventory with the architect's assessment. No architecture is chosen here. That is the work of stage S2.*

The starting materials contain four bodies of architectural proposal. This page sets them side by side, measures them against what the owner asks of the architecture, and records their trade-offs and the defects found in them.

Statements about what a source says are **stated**. Comparisons and conclusions are the architect's **assessment**, unless marked **verified**. Crate names in the sources are placeholders; they are quoted here only to identify the proposals.

## 1. The yardstick

What the owner asks of the architecture. Each line is a binding row of the [Requirements](requirements.md) page.

| Asked of the architecture | Requirement |
|---|---|
| Responsibilities and dependency boundaries are defined for nine areas | ARC-01 |
| Core traits, data structures, APIs, Cargo features and dependency direction are defined | ARC-02 |
| The core is lightweight and independent of external interfaces | PRN-11 |
| One engine serves GA and every GP representation | ENG-01 |
| GA and several GP representations are first-class; gefe is not a symbolic-regression tool only | PRN-10 |
| GP comes in tree, linear, grammar and graph form | GP-01 |
| Experiments are structurally separate from governed execution, which has no relaxation switch | SAF-01, SAF-02 |
| The viewer is separate from the search engine and never writes production configuration | VIS-02, REV-04 |
| The first implementation is small, with clear paths for expansion | PRN-12 |
| Dependencies are minimal | QLT-04 |
| GA first, then tree GP and symbolic regression, then the rest | GA-01, GP-02 |
| Alternatives are compared, and decisions recorded as ADRs | CON-11 |

## 2. The proposals

### 2.1 SRC-A, exchange 2: four ways to split

The owner asked for several proposals from different viewpoints. SRC-A gave four, each with its own comparison.

| Proposal | Crates | Primary aim | Core thinness | Best suited to | Main caveat |
|---|---|---|---|---|---|
| 1. Search core, governance, boundaries | Core; guard; telemetry; runtime; thin MCP, CLI and HTTP layers | Clear safety governance, observability and external boundaries | High | Production operation, job control | The crate count grows; a heavy start |
| 2. Engine and representations | Engine; a crate each for tree, linear, grammar and graph GP; expression evaluation | Swappable representations and operators | Medium to high | Research, comparison of representations | Balancing one trait design across all representations |
| 3. Small kernel and adapters | Kernel; operators; I/O; runner; MCP adapter | Minimal dependencies, embedding, local rigor | Very high | Embedding; strict verification of single modules | Many crates to combine and wire |
| 4. Search and validation pipeline | Search; validate; artifact; orchestrator | Validation gates, explanation, the decision flow | Medium | Decision support, work under review and approval | Excessive for simple experiments |

SRC-A's own guidance (**stated**): when starting small, begin with a simple split like proposal 2 or 3 and add the layers of 1 and 4 when needed. When governance is planned from the first day, base the design on 1 or 4, keep each part a thin module at first, and make it a crate once its responsibility is clear.

### 2.2 SRC-A, exchanges 7 and 8: the chain it settles on

After the owner objected to a proof-of-concept mode (exchange 6), SRC-A's later answers converge on one structure.

```text
core      pure representation, evaluation and evolution primitives
  ^
guard     safe arithmetic, limits, constraints, validation gates
  ^
job       job state, cancellation, time limits, artifact and telemetry output
  ^
  +-- experiment binary   bundled samples, local trials only
  +-- governed binary     governed job execution, HTTP and MCP listeners
  +-- viewer, reports     artifacts, Pareto fronts, expression trees, behavior
```

Each layer depends on the one above it. The diagram is SRC-A's, with its placeholder names removed.

- **Core.** Genotypes, phenotypes, evaluators, operators, generation steps. No external I/O, no environment variable, no relaxation flag.
- **Guard.** Limits and constraint checks: complexity, depth, step count, ranges, validation gates.
- **Job.** Job states, time limits, cancellation, concurrency, progress and audit data. Governed execution goes through it.
- **Experiment binary.** Bundled samples and local data. Short limits are built in. It never connects to a production job store.
- **Governed binary.** Takes jobs from configuration files or a control plane, applies policy and gates, emits audit artifacts.
- **Viewer and reports.** A separate layer that reads artifacts only.

Experiments and governed jobs use different configuration types: the first has no production parameter, the second no field that relaxes anything. SRC-A's startup order is: core and guard with the experiment binary; then the job layer and governed binaries; then thin listeners.

**Assessment.** The diagram hangs the viewer below the job layer, while the text says that the viewer reads artifacts only. If that is so, the viewer needs the artifact schema and nothing of the job layer. S2 decides where the schema lives (Q-07, Q-18).

### 2.3 SRC-B: one engine crate and a crate per representation

SRC-B starts from proposal 2 and recommends nine crates.

| Crate | Responsibility |
|---|---|
| Core engine | The loop, population, selection, elitism, termination; the traits `Individual`, `Evaluator`, `Selector`, `Recombiner`, `Mutator` |
| Tree, linear, grammar and graph representations | One crate each: genome type, operators, evaluation. Each implements `Individual` |
| Evaluator | Fitness scoring, several objectives, Pareto fronts, simplification, helpers for symbolic regression |
| CLI | One command line for every algorithm |
| Integration | Optional adapters: metrics exporters, problem definitions from files or services |
| Experiment | Optional examples |

The engine is an explicit state machine. Each representation is selected through a Cargo feature "in `cli` or `core`". Guardrails, validation, jobs and review have no crate; they appear as the fifth of six delivery phases.

### 2.4 SRC-C: six crates in four layers

SRC-C derives its structure from a survey of existing libraries.

| Layer | Crate | Responsibility |
|---|---|---|
| Foundation | Core | The traits `Gene`, `Chromosome`, `Genotype`, `Codec`, `Fitness`, `Observer`; errors; the random-number abstraction; a pull-based run-time |
| Representations and operators | GA | Standard genotypes, marker traits, selection, crossover, mutation |
| | GP | Typed tree GP on flat arrays; Cartesian GP |
| Engines | Engines | GA, exhaustive, hill-climbing, multi-objective, island and evolution-strategy engines; parallel execution |
| Facade and tools | Facade | Prelude, default features, logging and serialization adapters |
| | Benchmarks | Unpublished benchmark harness |

Its rules (**stated**): dependencies form an acyclic graph; representation crates depend on neither each other nor on executors or logging backends; features are additive; each core dependency is taken without default features.

## 3. Against the yardstick

**Assessment.** "Yes" means the proposal meets the line as written, "partly" that it meets it with a gap, "no" that it conflicts, and "—" that it does not address it.

| Asked of the architecture | SRC-A chain (2.2) | SRC-B (2.3) | SRC-C (2.4) |
|---|---|---|---|
| Nine areas with clear boundaries | Partly. Guardrails, jobs, artifacts, CLI, viewer and interfaces are placed. Everything algorithmic sits in one core crate | Partly. Engine, representations, evaluator and CLI are placed. Governance, jobs, artifacts and viewer are not | Partly. Engine, GA and GP are placed in detail. Nothing else is |
| A lightweight core, independent of external interfaces | Yes | Partly. The core takes a thread pool and a logging crate | Yes. The core carries the run-time and no executor |
| One engine for GA and every GP representation | Named, not specified | Yes in intent, through `Individual` | Yes for GA, tree and Cartesian GP |
| GA is first-class | No. Every crate is named for GP, and every example is symbolic regression | Yes | Yes. The most detailed source on GA |
| Tree, linear, grammar and graph GP | Named in proposal 2 | Yes, a crate each | No. Tree and Cartesian only |
| Experiments separate; no relaxation switch | Yes. This is its main contribution | No. One command line for everything | — |
| A separate viewer that only reads artifacts | Yes | Partly. Treated as optional | — |
| A small start with clear expansion paths | Partly. Its guidance says so; the chain has five crates and a viewer | No. Nine crates at once | Partly. Six crates, but a large catalog of engines |
| Minimal dependencies | Yes in the core | No. It names about a dozen | Partly. Careful about features; several crates all the same |
| GA, then tree GP and symbolic regression, then the rest | —. Its order is by safety layer | Partly. Symbolic-regression helpers come after the extra representations | Partly. Symbolic regression appears only as a benchmark |

No proposal can be adopted whole.

- **SRC-A** has the right structure for trust and safety, and almost no structure for algorithms.
- **SRC-B** has the right breadth of representations, and the weakest technical base ([Source Materials Review](source-materials.md), section 3).
- **SRC-C** has the best algorithmic detail and layering discipline, and nothing of guardrails, jobs, artifacts or review.

The three are complementary more than they are rivals. S2 has to combine them: the separation by trust from SRC-A, the engine and representation split from SRC-A's proposal 2 and SRC-B, the layering rules from SRC-C. The principle proposed in the Source Materials Review still holds: put a crate boundary where dependencies or trust differ, not where a taxonomy suggests one.

## 4. Trade-offs by design axis

The sources differ along these axes. The last column names the question in [Open Decisions](open-decisions.md) that settles each.

| Axis | Positions in the sources | What is traded | Question |
|---|---|---|---|
| Where the engine lives | A, B: in the core. C: a run-time in the core, and engines in a crate above the representations, which may depend on them | One crate keeps the engine free of representations by construction. A crate above keeps heavy strategies and parallelism out of the core, but invites engines that know one representation | Q-07 |
| How fine the split is | From three to five crates at the start (A's guidance) to nine (B) | More crates give boundaries that the compiler enforces. They also cost versioning, publishing and a harder first reading, and a published boundary is expensive to move | Q-07 |
| What an individual is | B: an object that mutates, crosses over and scores itself. C: a hierarchy of genes in a mutable slice. A: genotype, a mapper to a phenotype, an evaluator | B is the easiest to explain; it hides the random generator and ties evaluation to the representation. C is fast and familiar for GA; generic code can break the invariants that trees and graphs depend on. A matches the project's name and allows a mapping that fails; it is not specified | Q-02 |
| Static or dynamic dispatch | B: "object-safe or generic". C: generics and marker traits | Generics give speed and checks at compile time, and cost complex signatures; SRC-C lists that as its own risk. Trait objects compose simply and cost a call in the hottest loop | Q-02 |
| Engine control | B: runs to completion. C: a pull-based iterator. A: a job with progress | A step function is the smallest primitive, and the other two can be built on it. An iterator fixes one calling style | Q-06 |
| Tree storage | B: boxed nodes. C: one flat postfix array | Boxed nodes are simple and invite recursion, which can overflow the stack. A flat array is compact and needs no recursion; subtree operations and typed editing get harder. Its performance is unmeasured | Q-08 |
| Fault handling | A: contain the candidate. B: abort the run. C: an engine error | Containing keeps a run alive through routine failures. Aborting is right when the system itself is at fault | Q-05 |
| Parallelism | A: in the runner, opt-in. B: in the core. C: in the engine layer, on by default | On by default is fast out of the box, and adds a dependency and a determinism burden for everyone. Opt-in keeps the default small | Q-16 |
| Where governance sits | A: crates between the core and the binaries. B: a late phase, no crate | With crates, the experiment binary cannot even link the job store. Without them, nothing enforces the separation | Q-07, Q-21 |
| Features or crates for optional weight | B: features of the core select representations. C: additive features. A: features for parallelism, serialization and adapters | Each feature doubles the combinations to test. Each crate adds a unit to version | Q-07 |
| Observability | A, C: hooks with no-op defaults. B: logging and metrics crates in the core | Hooks cost no dependency and leave output to the application. Built-in logging is convenient and puts dependencies into the core | Q-17 |
| How the viewer is coupled | A: artifact files are the only interface | Loose coupling makes the viewer replaceable. The schema becomes a long-lived contract, and an early mistake in it is expensive | Q-18 |

## 5. Delivery sequences

| Source | Sequence |
|---|---|
| Owner (T4) | A working GA foundation; then tree-based GP and symbolic regression; then additional representations and governance. A thin Rust API and a quick-start CLI |
| SRC-A, exchange 3 | By safety: "won't break, won't hang"; then "won't pass bad solutions"; then "safe to operate from outside" |
| SRC-A, exchange 7 | Core and guard with an experiment binary; then the job layer and governed binaries; then thin listeners |
| SRC-B | Six phases: core GA engine; tree GP; additional representations; evaluator and utilities; governance and integration; UI and visualization |
| SRC-C | Five phases: foundation; GA and search strategies; typed tree GP; Cartesian GP and advanced engines; hardening, observability and release |

**Assessment.** The owner's order is by algorithm, and SRC-A's is by safety layer. The two do not compete. The roadmap's outline follows the owner's order and applies SRC-A's first safety layer from the first step. Two things in the other sequences are not followed. SRC-B places the symbolic-regression helpers after the extra representations; the owner places symbolic regression with tree GP. SRC-C leaves hardening and observability to the last phase; bounded evaluation and reproducibility belong to every step from the first.

## 6. Defects found in the proposals

The [Source Materials Review](source-materials.md), section 3, recorded these: a thread join with a timeout that does not exist; a dependency cycle through Cargo features; timeouts that do not stop a computation; an `Individual` without a random generator; tests for "monotonic improvement" and "convergence"; trait bounds that depend on a feature; a mapping that cannot fail; a NaN fitness as an engine error.

This stage adds the following. The checks are listed in the [Initial Investigation](investigation.md).

| # | In | Defect | Basis | Consequence for S2 |
|---|---|---|---|---|
| 1 | SRC-C | Its exact fitness type wraps an `isize`. On the 32-bit targets that SRC-C itself requires, an `isize` has 32 bits, so the same problem has another range and another overflow point | **Verified**, check 5 | Anything that affects a result uses a fixed-width type (Q-04, Q-32) |
| 2 | SRC-C | Tree nodes store the subtree length in 16 bits and the arity in 8. Cartesian GP indexes nodes in 16 bits. No limit or check is stated | Stated in its design | Limits on size follow from the widths and are checked, not assumed (Q-08, Q-11) |
| 3 | SRC-C | Observation is called "zero-overhead". The engine holds an optional observer, and a test of the option remains at every hook | Stated in its design | The cost is small, and it is measured, not asserted (TEL-08) |
| 4 | SRC-C | It cites a fix in a library release to justify checkpointing the random generator's state. The fix concerns a deserialized distribution, not generator state | **Verified**, check 3 | Checkpointing of generator state needs its own argument (Q-19) |
| 5 | SRC-C | Cancellation is an error variant in one section, and a stop that returns the best result in another | Stated in its design | Cancellation is a stop reason (ENG-16, Q-06) |
| 6 | SRC-C | The engines crate depends on the representation crates for "specialized hooks" | Stated in its design | An engine that knows a representation is no longer shared (ENG-04, Q-07) |
| 7 | SRC-B | `Individual::fitness` takes no context: no data, no evaluator, no budget | Stated in its code | Evaluation is a separate value with its own inputs (Q-02) |
| 8 | SRC-B | Its commands pass the fitness as a string, and a grammar file to tree GP. What the string means is not said | Stated in its examples | If it is an expression, it is a parser for untrusted input that nobody has designed. If it is a name, a registry is needed (Q-21, Q-23) |
| 9 | SRC-B | It writes the generator as `rand::StdRng`. The type lives in `rand::rngs` | **Verified**, check 2 | None. A sign of how closely the source was checked |
| 10 | SRC-B | It describes SRC-A's proposal 1 and conditional adoption differently from SRC-A | Comparison of the two texts | Where SRC-B restates SRC-A, SRC-A is read directly |
| 11 | SRC-A | The example output gives complexity values that are neither the node counts nor the operator counts of the expressions shown | **Verified**, check 6 | The example is an illustration, not a specification (Q-14) |
| 12 | SRC-A | All crate names say GP, and all examples are symbolic regression | Stated throughout | Names and examples in gefe cover GA from the start (PRN-10) |

## 7. What no proposal covers

The Source Materials Review lists these in its section 5: the reproducibility contract, the genotype-to-phenotype mapping, terminology, the essentials of symbolic regression, limits that a process cannot enforce on itself, stack safety, persistent formats, integrity and identity in review records, data input, policies and performance targets. Each now has a requirement, a decision or a question:

| Gap | Now covered by |
|---|---|
| Reproducibility contract | D-03; REP-09 to REP-13 |
| Genotype-to-phenotype mapping | Q-02; GP-05 |
| Terminology | Q-01 |
| Symbolic-regression essentials | Q-13, Q-14, Q-15; SR-10, SR-11 |
| Limits a process cannot enforce | D-08, Q-25; EVL-09, SAF-21 |
| Stack safety | GP-21 |
| Persistent formats | Q-18, Q-19; ART-10, ART-11 |
| Integrity and identity of records | Q-29; REV-25, REV-26 |
| Data input | Q-23; SAF-24 |
| Policies | D-09, D-11, Q-33 |
| Performance targets | Q-35; QLT-03 |

## 8. Carried to S2

- An ADR for each axis of section 4. The first three axes decide the rest.
- A comparison of at least two complete workspace layouts against the yardstick of section 1, as the owner asks (CON-11).
- The defects of section 6 are constraints on the design, not items to fix in the sources.
