# ADR-0002: Workspace layout and dependency direction

- **Status:** Proposed
- **Date:** 2026-12-14
- **Decision owner:** Owner. The layout is major architecture, and it uses the names of decision D-07, which is open
- **Answers:** Q-07. Settles conflicts X-02 and X-36
- **Requirements:** PRN-11, PRN-13, PRN-16, PRN-17, ARC-01, ARC-02, ARC-03, ARC-04, ARC-05, ARC-06, ARC-09, ARC-10, ARC-11, ENG-01, ENG-04, VIS-01, VIS-02, SAF-01, SAF-08, SAF-12, INT-01, INT-06, QLT-09
- **Related:** D-04, D-06, D-07; [ADR-0004](0004-core-abstraction.md), [ADR-0018](0018-dependencies-and-features.md), [ADR-0019](0019-entry-points-and-jobs.md), [ADR-0025](0025-review-model.md)

## Context

The owner asks for clear responsibilities and dependency boundaries for nine areas, for a core that is lightweight and independent of external interfaces, for experiments that are structurally separate from governed execution, and for a viewer that is separate from the search engine. The owner also asks that the first implementation stay small.

The sources propose three layouts, compared in [Architectural Proposals](../project/architecture-proposals.md). They disagree on how many crates there are (conflict X-02) and on where the engine lives (conflict X-36): below the representations in SRC-A and SRC-B, above them in SRC-C.

Three decisions of the owner bind the layout. The core layer builds without the standard library (D-06). No listener is built until one is scheduled, and a listener is a crate and a binary of its own (D-04). Code that takes part in computing a result is pinned or carried (D-03).

The Source Materials Review set a rule for boundaries: a crate boundary belongs where dependencies or trust differ, not where a taxonomy suggests one.

**Verified.** A sketch of the core layer below was compiled. Its six crates build for a target without the standard library, and one engine drove two GA genotypes and four GP forms through them ([Architecture](../design/architecture.md#evidence), checks 11 to 14). The run layer and the review layer were not sketched.

## Decision

Fifteen crates in four layers. A crate is created when its first content is scheduled, not before.

### Core layer

Builds with `no_std` and `alloc`. No dependency outside this layer. No `unsafe`.

| Crate | Responsibility | Depends on |
|---|---|---|
| `gefe-math` | Math functions computed in software | — |
| `gefe-core` | The vocabulary: seeds and random streams, objectives and fitness, faults, the traits that a representation, a problem and a search implement, the validation vocabulary | `gefe-math` |
| `gefe-engine` | The evolutionary engine: population, selection, replacement, stop rules | `gefe-core` |
| `gefe-ga` | GA genotypes and their operators | `gefe-core` |
| `gefe-expr` | The expression language: operations, programs, the interpreter, text form, exact simplification | `gefe-math` |
| `gefe-gp` | GP genotypes in tree, grammar, linear and graph form, their operators, and their mapping to programs | `gefe-core`, `gefe-expr` |
| `gefe-sr` | Symbolic regression: data set, error measures, the regression problem, the archive and the front of accuracy against complexity, gates for expressions | `gefe-core`, `gefe-expr` |

### Run layer

Uses the standard library: threads, clock, files.

| Crate | Responsibility | Depends on |
|---|---|---|
| `gefe-artifact` | The formats of files: results, records and data tables. Types, versions, bounded reading, writing, digests | `gefe-core`, `gefe-expr` |
| `gefe-gate` | Validation: runs the gates that are set for a candidate and produces its validation record | `gefe-core`, `gefe-expr`, `gefe-sr`, `gefe-artifact` |
| `gefe-report` | Everything rendered for people from artifacts: terminal summary and static reports | `gefe-artifact`, `gefe-expr`, `gefe-sr` |
| `gefe` | The library users depend on: the facade over the core layer with its builders and presets, and the run drivers | The core layer. With its feature `artifact`: `gefe-artifact`, `gefe-gate`, `gefe-report` |
| `gefe-cli` | The experiment command, `gefe`. A binary without a library | `gefe`, `gefe-artifact`, `gefe-gate`, `gefe-report` |
| `gefe-job` | Governed execution: policy, job request, admission, job runner, job records. A library, and the command `gefe-job` | `gefe`, `gefe-artifact`, `gefe-gate`, `gefe-report` |

### Review layer

| Crate | Responsibility | Depends on |
|---|---|---|
| `gefe-review` | Review records, edits, conditions, handoff bundles. A library, and two commands: `gefe-review` for the reviewer, and `gefe-check` for the check on receipt | `gefe-artifact`, `gefe-gate`, `gefe-report`, `gefe-expr`, `gefe-sr` |
| `gefe-viewer` | The interactive viewer | `gefe-review`, `gefe-report`, `gefe-artifact` |

### Adapters

Not scheduled (D-04). An adapter is a crate and a binary of its own, and depends on `gefe-job` only.

### Rules

1. A crate of the core layer depends only on crates of the core layer.
2. `gefe-engine` and the representation crates do not depend on each other. `gefe-ga` and `gefe-gp` do not depend on each other. Neither depends on `gefe-sr`.
3. `gefe-expr` depends on `gefe-math` only.
4. `gefe-cli` has no library target, so no crate can depend on it. It does not depend on `gefe-job`.
5. `gefe-artifact`, `gefe-gate`, `gefe-report` and the crates of the review layer do not depend on `gefe-engine`, `gefe-ga`, `gefe-gp`, `gefe`, `gefe-cli` or `gefe-job`.
6. `gefe-artifact` depends on `gefe-core` and `gefe-expr`, and on no other gefe crate.
7. An adapter depends on `gefe-job`, and on nothing that `gefe-job` does not expose.

Rules 1 to 6 are checked in CI against the output of `cargo tree`. Rule 7 concerns crates that do not exist yet: it is a condition of the ADR that admits the first adapter.

### What the rules give

| Property | Follows from |
|---|---|
| The core layer performs no I/O and reads no clock, environment variable or file | It is built for a target without the standard library (D-06) |
| The engine knows no representation, and no representation knows the engine | Rule 2 |
| The interpreter that executes candidates has the smallest base that can be reviewed: itself and the math functions | Rule 3 |
| Symbolic regression is an application, open to every representation that yields a program | `gefe-sr` depends on `gefe-expr`, not on `gefe-gp` |
| The viewer, the review tools and the check on receipt contain no search code | Rule 5 |
| "Validated" has one implementation, shared by experiments, jobs, review and the check on receipt | `gefe-gate` |
| The experiment command contains no job code, and nothing governed contains the experiment command | Rule 4 |
| An adapter cannot reach around the job layer | Rule 7 |
| A consumer written in Rust reads artifacts, and evaluates the candidates in them, through one crate with no search code behind it | Rule 6 |
| Every closed list has one definition: the type and its identifiers are in `gefe-core` or `gefe-expr`, and the file formats use them | Rule 6 allows it, and a test of `gefe-artifact` goes through every list |
| The library has no third-party dependency unless its user asks for result files | The feature `artifact` ([ADR-0018](0018-dependencies-and-features.md)) |

### Order of creation

The step of the development outline in which each crate is first needed, by the Step column of the [Traceability Matrix](../project/traceability.md). Stage S4 decides, and may split a step.

| Step of the outline | Crates created |
|---|---|
| 1. GA foundation | `gefe-math`, `gefe-core`, `gefe-engine`, `gefe-ga`, `gefe-artifact`, `gefe-report`, `gefe`, `gefe-cli` |
| 2. Tree GP and symbolic regression | `gefe-expr`, `gefe-gp`, `gefe-sr`, `gefe-gate` |
| 3. More representations, and governance | `gefe-job` |
| 4. Visualization and human review | `gefe-review`, `gefe-viewer` |

### Names

`gefe` and `gefe-*`, as proposed in D-07. The owner has checked that the names are free. They stay provisional until the owner decides D-07.

## Options considered

Four complete layouts, measured against the yardstick that stage S1 set.

| Layout | Crates |
|---|---|
| Chain, from SRC-A's later answers | Core (engine, representations and evaluation together), guard, job, demo command, daemon, viewer |
| Layers, from SRC-C | Core traits; GA; GP; an engine crate above both; a facade. Nothing for governance or review |
| By representation, from SRC-B | Engine; one crate for each representation; evaluators; one command for everything; integrations |
| **Side by side (chosen)** | The fifteen crates above |

| Yardstick | Chain | Layers | By representation | Side by side |
|---|---|---|---|---|
| The engine knows no representation (ENG-04) | By convention: one crate holds both | Broken: the engine depends on the representations | Checked by the compiler | Checked by the compiler, in both directions |
| Representations are independent (ARC-10) | By convention | Yes | Yes | GA against GP: checked. The GP forms: by a rule inside one crate |
| A light core without the standard library (PRN-11, QLT-09) | One large crate has to keep the rule | Yes | SRC-B puts logging and thread pools into the core | Seven small crates, each checked, none with an outside dependency |
| Expressions can be evaluated without the engine | No | No | Unclear | Yes: `gefe-expr` |
| The viewer is separate from the engine (VIS-02) | It reads artifacts, but needs evaluation, which sits beside the engine | Not covered | Not covered | Checked: rule 5 |
| Experiments are structurally separate (SAF-01) | Yes. This is its strength, and it is kept | Not covered | Broken: one command | Yes: rules 4 and 7 |
| Symbolic regression stays an application (PRN-10) | Inside the core | Inside GP | An evaluator crate | A crate of its own, over the expression language |
| All nine areas have a home (ARC-01) | Yes | No | No governance, no review | Yes |
| Crates in total, and in the first step | 6, and 2 | 6, and 4 | 9, and 4 | 15, and 8 |

A fifth option, one crate with Cargo features in place of crates, was not carried further. Features cannot express the separation of experiments from governed execution, which the owner requires to be structural, and a feature is exactly the kind of switch that SAF-02 excludes.

Why the four boundaries that no source has:

- **`gefe-core` apart from `gefe-engine`.** Representations, problems and the review layer need the vocabulary, not the engine. With the engine inside the core, every one of them would link it, and rule 5 could not hold. In Rust practice, a crate named "core" holds traits and basic types.
- **`gefe-expr` apart from `gefe-gp`.** The interpreter is the safety boundary for candidates, and the review layer needs it without any search code.
- **`gefe-gate` apart from `gefe-review`.** The experiment command shows validation results, and must not link the handoff code (SAF-08).
- **`gefe-cli` apart from `gefe`.** A command needs an argument parser, and a library does not. Within one package, Cargo gives a command's dependencies to the library as well, unless a feature stands between them, and that feature would then stand between a new user and the first run.

## Consequences

- Fifteen crates are more than any source proposes, and the first step creates eight. This is the price of rules that a tool can check. Each crate of the first step is small.
- Users meet one library, `gefe`, and four commands, one for each role: `gefe` for experiments, `gefe-job` for governed execution, `gefe-review` for review, and `gefe-check` for the check on receipt. Stage S3 added the third, so that review does not wait for the viewer ([ADR-0025](0025-review-model.md)). The command `gefe` is installed from the crate `gefe-cli`, a common arrangement for a library that has a command beside it.
- Six rules have to be checked mechanically. Without the check they erode.
- A boundary drawn now can still prove wrong. Merging two crates behind the facade does not change what users depend on. Before the first release, such a merge costs little.
- A new representation is a module of `gefe-gp` or `gefe-ga`, or a crate of its own that depends on `gefe-core`. A new search method implements the search protocol and depends on `gefe-core`. Neither touches the engine.

## How it could be misread

- **`cargo install gefe` for the command.** The crate `gefe` is the library, and Cargo answers that it has no binary. The first lines of the README and of the guide give the command to type.
- **"Core" as "the engine".** In gefe the core is the vocabulary, and the engine is one user of it. The crate descriptions say so.

## Open points

- D-07: the names, and when to reserve them. The owner decides.
- Stage S4 fixes the step at which each crate is created, and the CI job that checks the rules (Q-36).
- `gefe-job` is a library and a command in one package, so an adapter would compile the command's argument parser. The package is split when the first adapter is scheduled.
- Whether the GP forms stay in one crate is reviewed when the second form is implemented ([ADR-0012](0012-linear-grammar-graph-gp.md)).
