# Source Materials Review

*Stage S0, project initialization. Status: the architect's initial assessment. This page is not a specification.*

gefe started from a set of preliminary materials: the owner's rules and direction, and three exploratory documents. This page records the first review of them: what exists, how much weight each piece carries, where the pieces disagree, and what should be kept, changed or deferred.

Requirements are baselined in stage S1 and the architecture in stage S2 of the [roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md). Where this page takes a position, the position is an input to those stages, not a decision.

Stage S1 continues this review. Its report is the [Initial Investigation](investigation.md), which also records one correction to this page.

Statements are marked where the difference matters:

- **Stated**: the material says so.
- **Verified**: checked during this review; the check is named.
- **Assessment**: the architect's judgment.
- **Open**: needs a decision.

## 1. Inventory

The materials are kept by the owner outside this repository. The identifiers below let later documents cite them.

| ID | Material | What it is | Weight |
|---|---|---|---|
| RULES | Project rules: general, local workflow, Rust, GUI | The owner's standing rules | Binding |
| ROLES | Organization and workflow; role instructions | How owner, architect and development team work together | Binding |
| RFC-000 | RFC lifecycle policy | Adopted policy; in this repository as RFC 000 | Binding |
| TASKS | Staged task prompts 0 to 8 | The owner's direction for each stage | Binding for scope and sequence |
| SRC-A | Requirements exchanges | Eleven question-and-answer exchanges. The questions are the owner's own words; the answers are exploratory proposals | Questions: owner intent. Answers: proposals |
| SRC-B | Research report | Plan, requirements, architecture and design in one synthesis, written with SRC-A as input | Proposal |
| SRC-C | Appendix: reference survey | A specification derived from a survey of existing libraries. It was written without access to SRC-A, and says so | Reference and idea pool |

SRC-A is a translation. Its original was not reviewed beyond confirming that the section structure matches.

### Precedence

**Confirmed by the owner on 2026-12-14 (decision D-01).** When materials disagree, the one earlier in this list prevails:

1. RULES, ROLES, RFC-000
2. TASKS
3. SRC-A, the owner's questions
4. SRC-A, the answers
5. SRC-B
6. SRC-C

The task prompts themselves call SRC-A "the original requirements document" and the others "research results". SRC-B is derived from SRC-A, so where it departs from SRC-A the original prevails. SRC-C was written without the requirements and marks its own choices as provisional.

## 2. What each source contributes

### SRC-A: requirements exchanges

| # | The owner asked about | Durable content |
|---|---|---|
| 1 | What property-based testing and test design can guarantee, in place of formal proof | The properties tests can carry: operator closure, safe mapping, evaluator boundaries, seed reproducibility, elitism, cancellation. The limits: universal termination, rare combinations, concurrency timing, domain meaning |
| 2 | Several ways to split the workspace into crates | Four proposals from different viewpoints, their trade-offs, and guidance for choosing |
| 3 | A careful threat model | Trust boundaries, five threat categories, mitigations by layer, and an order of work: "won't break, won't hang", then "won't pass bad solutions", then "safe to operate from outside" |
| 4 | Quick start, easy installation, proof-of-concept use | Presets, bundled samples, short default limits, a single binary, optional features, a path from trial to production |
| 5 | Concrete commands, code and output formats | A summary for people and a structured report for machines. Both show seed, stop reason, guardrails, and candidates of differing complexity |
| 6 | **Doubt about shipping a "PoC mode" alongside production** | No relaxation switch on the governed path. Looseness comes from restricting scope, not from relaxing constraints. Fail closed |
| 7 | How to separate experiments from governed execution | Separate binaries, separate configuration and policy types, limits that only tighten |
| 8 | **Visualization and GUI matter for verifying results** | What to show: Pareto front, fit and residuals, extrapolation, tree structure, per-generation dynamics. The viewer is a separate layer that consumes artifacts |
| 9 | Screens and flows for comparing, verifying and adopting candidates | A summary band and three panes; a five-step review flow; an aid to decisions, never automatic adoption |
| 10 | Handing adopted candidates to existing systems with an audit trail | The viewer never rewrites production configuration. Decision records; three handoff patterns; re-validation on ingestion |
| 11 | Human edits and conditional adoption | An edited candidate is a new candidate and is validated again. Conditions are structured: applicability, fallback, review deadline. Audit records are append-only |

Rows 6 and 8 are in bold because there the owner states a position, not only a question.

### SRC-B: research report

Restates SRC-A as scope and objectives, and adds: a recommended layout (one engine crate, one crate per representation, an evaluator crate, a CLI); the engine as an explicit state machine; run control; sandbox options; output and telemetry; API and CLI sketches; a testing strategy; six delivery phases; and a list of open decisions (grammar format, sandbox mechanism, GUI framework).

### SRC-C: appendix

Surveys existing evolutionary-computation libraries and specifies in detail: six crates by layer; GA genotypes, operators, selection and engines; tree GP as flat postfix arrays with strong typing; Cartesian GP; fitness types; an error enumeration; checkpointing; feature flags; a benchmark suite; toolchain and dependency rules.

## 3. Reliability

### Checks performed

All **verified** on 2026-12-14.

| # | Claim | In | Check | Result |
|---|---|---|---|---|
| 1 | A thread can be joined with a timeout (`join_timeout`) to bound an evaluation | SRC-B | Compiled a call with rustc 1.100.1 | **False.** No such method (E0599) |
| 2 | Seeding `StdRng` or `SmallRng` makes runs reproducible | SRC-B, SRC-C | rand 0.10.4 documentation and source | **True only for one build on one platform.** Both are documented as non-portable: a future version may replace the algorithm, and results may depend on the platform. `SmallRng` is a different generator on 32-bit and on 64-bit platforms |
| 3 | rand is at 0.10.x, 2024 edition, minimum Rust 1.85 | SRC-C | crates.io; crate manifest | Confirmed. 0.10.5 is current |
| 4 | rand 0.10 names its traits `Rng` (in rand_core) and `RngExt` (in rand) | SRC-C | Crate source | Confirmed |
| 5 | RUSTSEC-2026-0097: the ambient `rand::rng()` is unsound with a custom logger | SRC-C | RustSec advisory database | Confirmed. Dated 2026-04-09; fixed in rand 0.10.1 |
| 6 | thiserror is at 2.0.x, rand_distr at 0.6.x | SRC-C | crates.io | Confirmed: 2.0.21 and 0.6.0 |
| 7 | The surveyed Rust crates exist | SRC-C | crates.io | Confirmed: genetic_algorithm 0.28.0, genetic_algorithms 3.0.0, radiate 1.3.3, radiate-gp 1.3.3, genevo 0.7.1 |
| 8 | Stable Rust in late 2026 is 1.97.1 | SRC-C | Local stable toolchain | Outdated. Stable is 1.100.1, dated 2026-11-25 |

Not checked: the features attributed to third-party crates, performance figures quoted from other projects, and the academic citations.

### Assessment by source

**SRC-A** is internally consistent, and strongest where the project's risk lies: assurance, the threat model, governed execution, review and adoption. It is thin on algorithms and data structures. All its identifiers (`gp-*`, `evosr`) are placeholders. Some of what it shows needs a precise definition before it can be promised; a per-evaluation timeout of 50 ms is one example.

**SRC-B** is a useful checklist of concerns, and technically the weakest source.

- Checks 1 and 2 above.
- It proposes that the core crate switch on representation crates through Cargo features, while those crates depend on the core. That is a dependency cycle, which Cargo rejects.
- It suggests an async timeout or a timed channel receive to bound an evaluation. Neither stops a computation: the async timeout fires only when the task yields, and a timed-out receive leaves the worker thread running.
- Its `Individual` trait gives mutation and crossover no random-number generator, which contradicts its own reproducibility requirement.
- It asks tests to show that best fitness "improves monotonically" and that the search "converges". Neither is a property of an evolutionary run. SRC-A states the valid one: with elitism, the best fitness never gets worse.

**SRC-C** has its ecosystem facts right where they were sampled, apart from one stale toolchain version (check 8). Its weaknesses lie elsewhere.

- It was written without the requirements. Guardrails, validation gates, job control, artifacts, human review and the threat model do not appear in it.
- Its feature list is assembled from other libraries' catalogs, not derived from gefe's goals.
- It argues for flat-array trees by performance, cites no measurement of it, and says so.
- It contains tensions, within itself and with SRC-A:
  - Features must be additive, yet `Send + Sync` bounds are to apply "when parallel execution is enabled".
  - Runs must be bit-identical with `SmallRng`, yet 32-bit targets are required, where `SmallRng` is a different generator.
  - A NaN fitness is an engine error. In SRC-A a failed evaluation makes an invalid individual, which is routine in GP.
  - Decoding a genotype cannot fail. SRC-A requires the mapping to return an explicit error.

## 4. Where the materials disagree

"A", "B" and "C" stand for SRC-A, SRC-B and SRC-C. The initial position is an **assessment**; the last column names the stage that decides.

| Topic | What the sources say | Owner direction | Initial position | Stage |
|---|---|---|---|---|
| Names | A: `gp-*` crates, `evosr` CLI<br>B: `evo_core`, `repr_*`, `evo` CLI<br>C: `evo-*`, marked provisional | The project is `gefe`. It must not become a symbolic-regression tool only | All source names are placeholders. A name that says only GP, or only symbolic regression, contradicts the scope. Proposed: `gefe` and `gefe-*` | S2 |
| Workspace split | A: four proposals; its later answers settle on a chain of core, guard, job, then demo, daemon and viewer<br>B: one engine crate, one crate per representation, evaluator, CLI, integration<br>C: six crates by layer | Clear responsibilities and dependency boundaries; a lightweight core; no over-engineering at the start | Put a crate boundary where dependencies or trust differ, not where a taxonomy suggests one. Start with few crates, and split when a boundary has proven itself | S2 |
| GP representations | A, B: tree, linear, grammar, graph<br>C: typed tree and Cartesian GP only | Tree, linear, grammar and graph | All four are in scope. Cartesian GP is one candidate for the graph representation | S2, S4 |
| Core abstraction | A: genotype, phenotype mapper, evaluator and operators, named but not specified<br>B: an `Individual` trait that mutates, crosses over and scores itself<br>C: `Gene`, `Chromosome`, `Genotype`, `Codec`, `Fitness`, `Engine` | Define core traits, data structures and APIs | Operators and evaluation are separate from the individual and take the random-number generator explicitly. The genotype-to-phenotype mapping is a first-class step that can fail | S2 |
| Failed evaluations | A: a failed evaluation makes an invalid individual; the run continues and counts them<br>B: any violation aborts the run<br>C: a NaN fitness is an engine error | Define fail-closed behavior | Two classes of fault. A candidate fault is contained, counted and reported. A system fault stops the run | S2, S3 |
| Random numbers | A: same seed, same result<br>B: one `StdRng`, passed around<br>C: a child `SmallRng` per worker or per individual | Reproducibility is a priority | A named, portable generator. One stream per logical unit, never per thread. A written reproducibility contract | S2 |
| Evaluation safety | A: step budget, safe arithmetic, timeouts, worker isolation<br>B: a WebAssembly or subprocess sandbox, left open<br>C: in-process only, no `unsafe` | Evaluator isolation; memory and execution limits | Evaluation that is total and bounded by construction. Process isolation only for foreign evaluators, in the governed layer. WebAssembly deferred | S3 |
| Experiments and governed execution | A: structural separation, no relaxation switch<br>B: one CLI for everything<br>C: not covered | Structurally separate; no guardrail-relaxation switches | SRC-A stands | S3 |
| `no_std` | A: a consideration in one of four proposals<br>B: not mentioned<br>C: a hard requirement, with embedded targets in CI | Not mentioned | Not a requirement unless the owner wants it. Keep the core free of needless `std` use, so that the option stays open | Owner, then S2 |
| Breadth of algorithms | A, B: framework level<br>C: a large catalog: multi-objective engines, islands, evolution strategies, hill climbing, exhaustive search, population resets | GA first, then tree GP and symbolic regression, then more | The catalog is a backlog of candidates, not a commitment | S4 |
| Network and async | A: a job layer, later HTTP and MCP listeners<br>B: async timeouts, metrics exporters<br>C: none | The core is independent of external interfaces | A synchronous core with no async runtime. Listeners are thin, optional and last | S2 |

## 5. What no source settles

- **The reproducibility contract.** The sources say "same seed, same result" and stop there. What exactly is promised across thread counts, platforms, Rust versions and gefe versions is not defined. Two facts make this more than a formality. The generators the sources name are not stable (check 2). And the standard library documents the precision of `sin`, `exp`, `powf` and 28 other `f64` functions as unspecified: it "varies by platform, Rust version, and can even differ within the same execution from one invocation to the next" (**verified** in the standard library source, 1.100.1). A symbolic-regression run built on them cannot be promised bit-identical everywhere.
- **The genotype-to-phenotype mapping.** The project is named after it, and the sources treat it in passing. For grammar-based and Cartesian GP the mapping is many-to-one, can fail, and costs time.
- **Terminology.** Individual, genotype, phenotype, candidate, fitness, score and objective are used inconsistently. SRC-C calls the record of genotype, fitness and age a "phenotype".
- **Symbolic regression essentials.** Fitting of constants; protected operators or invalid results; simplification rules that stay correct in floating point; how data is split for validation.
- **Limits a process cannot enforce on itself.** Within one process, a thread that does not cooperate cannot be stopped, and memory cannot be capped per evaluation. Such limits must hold by construction, or the work must run in a separate process.
- **Stack safety.** Trees built from pointers are evaluated, cloned, dropped and serialized by recursion. A deep enough tree overflows the stack, which ends the process and cannot be caught.
- **Persistent formats.** Artifacts and checkpoints are long-lived contracts. Their versioning and compatibility rules, a canonical form for hashing, and whether to sign are not defined.
- **Integrity and identity in review records.** A reviewer's identity in a local tool is self-asserted. "Append-only" on a writable file system can be made tamper-evident, not tamper-proof.
- **Data input.** Formats, size limits, and parsing as a boundary that receives untrusted input.
- **Policies.** The minimum supported Rust version; the supply chain (advisories, licenses); public contributions.
- **Performance targets.** No source gives a number.

## 6. Objectives to keep, proposals to change

The preliminary proposals are not adopted as written. Each row keeps the objective and states an **assessment** of the means. The directions become decisions only through ADRs in stages S2 and S3.

| Objective to keep | Means proposed | Assessment | Direction |
|---|---|---|---|
| Runs can be reproduced | `StdRng` seeded once (B); child generators "per thread" (C) | These generators may change between versions and platforms. A stream per thread makes results depend on scheduling | A named, portable generator, recorded in every result. One stream per logical unit: per individual, or per operation |
| Runs end on time and can still be reproduced | A time limit together with a seed (A) | A run stopped by the clock cannot be repeated from its seed alone | Keep time limits, as a safety measure. Report the generations and evaluations completed, so that the run can be replayed with a count-based limit |
| No candidate can hang or crash a run | A WebAssembly or subprocess sandbox; thread and async timeouts (B) | gefe's own representations are data executed by gefe's own interpreter, not foreign code. The proposed timeouts do not stop a computation | Evaluation that is total and bounded by construction: closed primitive sets, checked arithmetic, a step budget, size limits, no recursion. Process isolation for foreign evaluators only |
| Fail closed | Abort on any violation (B); neutralize evaluation errors (A) | Both are right, at different levels | Two classes of fault: candidate faults are contained and counted; system faults stop the run |
| Governed execution cannot be loosened | Separate binaries and configuration types (A) | Sound. A library, though, cannot stop a developer from calling the engine directly | State the guarantee exactly: the governed entry points offer no relaxation, and limits only tighten |
| Representations can be swapped | An `Individual` that carries its operators (B); a mutable slice of genes (C) | The first hides the random-number generator and ties evaluation to the representation. The second lets generic code break the invariants that typed trees and graphs depend on | An engine generic over the representation. Operators and evaluators are separate values. The core assumes no slice of genes |
| Invalid operator pairings are rejected at compile time | Marker traits per operator family (C) | The objective is right. The mechanism may be heavier than needed | Prefer operator implementations that exist only for valid representations. Add markers only where they earn their place |
| Compact, fast trees | Flat postfix arrays, argued by performance (C) | The performance is unmeasured. The layout has a firmer merit: it needs no recursion | Adopt it on safety grounds. Treat the performance as a hypothesis, and benchmark it |
| Features are additive | `Send + Sync` bounds when `parallel` is on (C) | A bound that appears with a feature can break a crate that did not ask for the feature | Bounds are unconditional, or sit only on the parallel entry points |
| An audit trail that can be trusted | "Append-only", "signed" (A, B) | The wording promises more than a local tool can deliver | Hash-linked records, described as tamper-evident. Approval authority and identity stay with the receiving system |
| A lightweight core | Parallelism and logging crates inside the core (B) | Conflicts with minimal dependencies | The core depends on as little as possible. Parallelism, serialization and logging are optional, or sit above it |

## 7. Carried forward

**To the owner**

- Confirm the precedence in [section 1](#precedence).
- Is `no_std` or embedded use a goal? Only SRC-C asks for it.
- Names: `gefe` and `gefe-*` are proposed. Their availability on crates.io has not been checked yet.
- Does the order of the six priorities in the [charter](charter.md#priorities) also rank them when two conflict?

These four became decisions D-01, D-06, D-07 and D-05 in [Open Decisions](open-decisions.md), which holds their current state. The list above is kept as it was put.

**To S1.** Extract the requirements against the identifiers in section 1. Record for each whether it comes from the owner's own words, from a proposal, or from the architect.

**To S2.** An ADR for each topic in sections 4 and 6. A glossary.

**To S3.** The fault classes; each limit and how it is enforced; the integrity of audit records; the limits of testing.

**To S4.** The order of the backlog; the benchmarks that test the performance hypotheses.
