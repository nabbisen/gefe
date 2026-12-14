# Project Inventory

*Stage S1, initial investigation. Status: the state of the project on 2026-12-14, before the owner's decisions of that day. The counts under [Records](#records) are those of the proposal.*

What the project has, what it does not have yet, and the keys by which the starting materials are cited.

## Source materials

The materials are kept by the owner outside this repository. Their identifiers and weight are defined in the [Source Materials Review](source-materials.md).

| ID | Material | Extent |
|---|---|---|
| RULES | Project rules | Four documents: general, Rust, GUI, local workflow |
| ROLES | Organization and workflow; role instructions | Two documents |
| RFC-000 | RFC lifecycle policy | One document; in this repository as RFC 000 |
| TASKS | Staged task prompts | Nine prompts, numbered 0 to 8, and a note of guidance |
| SRC-A | Requirements exchanges | Eleven exchanges. Each has the owner's prompt and an answer in up to six sections |
| SRC-B | Research report | Fourteen sections |
| SRC-C | Appendix: reference survey | A preamble and eighteen sections in four parts |

For this stage, the rules, the task prompts and the three exploratory sources were read in full again. The organization document was read in full at stage S0, and its parts on requirements and decisions again.

## Citation keys

The [Requirements](requirements.md) and the [Traceability Matrix](traceability.md) cite the materials by these keys. The matrix lists every key with the title of its section, in its backward table.

**Owner direction**

| Key | Refers to |
|---|---|
| T0 to T8 | Task prompts 0 to 8: project initialization; initial investigation; architecture and technical design; security and quality foundations; implementation planning; begin implementation; quality assurance and release review; visualization and governance; ongoing development |
| TP | The guidance that accompanies the task prompts |
| RULES-G, RULES-R, RULES-U, RULES-W | The general, Rust, GUI and local-workflow rules |
| ROLES | The organization document and the role instructions |
| RFC-000 | The RFC lifecycle policy |
| A1q to A11q | The owner's own prompt in exchange 1 to 11 of SRC-A |

**Exploratory sources**

| Key | Refers to |
|---|---|
| A1 to A11 | Exchange 1 to 11 of SRC-A, as a whole |
| A3§2 | Section 2 of the answer in exchange 3 of SRC-A. Other sections alike |
| B1 to B14 | Section 1 to 14 of SRC-B, in order |
| C0 | The preamble of SRC-C |
| C1.1 to C4.5 | The sections of SRC-C, by its own numbers |
| C2.1 (FR-GA-04) | An identifier that SRC-C itself assigns, inside the section named |

**This project's own documents**

| Key | Refers to |
|---|---|
| S0 §3 | Section 3 of the Source Materials Review. Other sections alike |

The RULES-W key exists for completeness. The local-workflow rules are an internal working arrangement and, by their own terms, are not restated in public documents.

## Repository

| Path | Content |
|---|---|
| `README.md` | Introduction for users |
| `LICENSE`, `NOTICE` | Apache-2.0 license and attribution |
| `ROADMAP.md` | Stages, development outline, release policy |
| `CHANGELOG.md` | Notable changes |
| `rfcs/` | RFC index, the lifecycle folders, and RFC 000 |
| `docs/book.toml`, `docs/src/` | The documentation, as an mdBook |
| `docs/src/adr/` | Architecture decision records |
| `docs/src/project/` | Charter, source materials review, and the pages of this investigation |

The repository holds no source code, no Cargo workspace and no CI configuration.

## Records

| Record | Count | Where |
|---|---:|---|
| RFCs | 1 | RFC 000, implemented |
| ADRs | 1 | ADR-0001 |
| Requirements | 297 | [Requirements](requirements.md) |
| Non-goals | 12 | Requirements |
| Owner decisions, open | 11 | [Open Decisions](open-decisions.md) |
| Design questions, open | 41 | Open Decisions |
| Conflicting assumptions | 38 | Open Decisions |
| Threats | 39 | [Threat Inventory](threat-inventory.md) |
| Risks | 29 | [Risk Register](risk-register.md) |

No decision of the owner on the proposals of stage S0 or of this stage is on record yet.

## What does not exist yet

| Missing | Arrives with |
|---|---|
| Glossary | S2 (Q-01) |
| Architecture description; ADRs beyond the first | S2 |
| Threat model, safety design, testing strategy | S3 |
| Milestones, RFCs, release cycle | S4 |
| Formats for handoffs and review requests | S4 (Q-38) |
| CI | S4 (Q-36); it needs the owner's authorization |
| Benchmarks and sample data | S4 (Q-35) |
| Contribution policy; vulnerability-reporting policy | D-11 |
| Source code, tests, examples | After the startup gate |
| Published packages, reserved names | Only with the owner's explicit authorization (D-07) |

## Tooling

**Verified** in the development environment on 2026-12-14. The list says what is at hand for stages S3 and S4; it does not select anything.

| Purpose | Present | Not installed |
|---|---|---|
| Toolchain | Rust 1.100.1 stable with clippy and rustfmt; a nightly toolchain with Miri | — |
| Targets | Linux (GNU and musl), macOS (two architectures), Windows (GNU), WebAssembly, one embedded ARM target | — |
| Documentation | mdBook 0.5.4 | A link checker for mdBook |
| Supply chain | cargo-deny 0.20.2, cargo-audit 0.22.2 | cargo-machete, cargo-udeps |
| Testing | cargo-fuzz 0.13.2, cargo-mutants, cargo-hack | cargo-nextest, cargo-llvm-cov |
| Compatibility | — | cargo-semver-checks, cargo-msrv |

## Third-party items named by the sources

None of these is adopted by being named.

| Kind | Items | Named in | Treated as |
|---|---|---|---|
| Libraries surveyed | genetic_algorithm, genetic_algorithms, radiate, genevo, CRust_GP; Jenetics; DEAP | SRC-C | References for ideas. No code is taken from them (risk R-29) |
| Dependencies | rand, rayon, a logging facade, thiserror, smallvec, serde, clap, petgraph, tokio, wasmtime, tracing, metrics, OpenTelemetry, proptest, criterion | SRC-B, SRC-C | Candidates. Each needs an admission decision (QLT-06, QLT-08) |
| Benchmark problems | Sphere, Rastrigin, Rosenbrock; N-Queens, knapsack, TSP; ZDT, DTLZ; Keijzer-6, Koza-3, Nguyen-7, Pagie-1; boolean problems; UCI data sets | SRC-C | Backlog (SR-09, VER-17). Data sets need a license check |
| Advisory | RUSTSEC-2026-0097 | SRC-C | Confirmed (Source Materials Review, check 5). Answered by REP-04 |
