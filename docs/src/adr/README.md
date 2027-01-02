# Architecture Decision Records

An architecture decision record (ADR) captures one decision that shapes gefe's architecture: the context, the options considered, the choice, and its consequences.

## ADRs and RFCs

gefe keeps both. They answer different questions.

| | RFC | ADR |
|---|---|---|
| Answers | What will we build or change, and why? | Which option did we choose, and why? |
| Unit | A theme of work, with scope and acceptance criteria | One decision |
| States | Proposed, Accepted, Implemented, Withdrawn, Superseded | Proposed, Accepted, Rejected, Superseded |
| Ends | When the work ships, or the RFC is withdrawn | Never. It stays in force until another ADR supersedes it |
| Lives in | [`rfcs/`](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md) | `docs/src/adr/` |

An RFC cites the ADRs it relies on. An ADR never carries work status, scheduling or handoffs; those belong to RFCs. The reasoning is in [ADR-0001](0001-record-architecture-decisions.md).

## Conventions

- **File name.** `NNNN-short-title.md`, four digits, numbered in order of creation. Numbers are never reused.
- **Status.** `Proposed`, `Accepted`, `Rejected`, or `Superseded by ADR-NNNN`.
- **Decision owner.** Each ADR names who decides: the owner, for matters reserved to the owner; otherwise the architect. An ADR that the owner decides stays `Proposed` until the owner has decided.
- **Answers and requirements.** An ADR names the design questions it answers and the requirements it designs. The [Traceability Matrix](../project/traceability.md) and [Open Decisions](../project/open-decisions.md) take their ADR references from these two lines.
- **How it could be misread.** An ADR on something a user sees says how it could be misread, and what prevents that (decision D-05).
- **No rewriting.** An accepted ADR is changed only in its status and links. A changed decision is a new ADR that supersedes the old one. This holds from the commit that brings the ADR to the main branch. Before that, an ADR is under review together with the unit that it was written for, and that review can still change its text: nothing was built on it, and nobody has read it as settled.
- **One changed point.** Where a new ADR changes a single point of an accepted one, the new ADR has a line `Supersedes in part` and says in its text what it changes. The earlier ADR stays `Accepted`, keeps its text, and gets a line `Superseded in part by` that names the new ADR and the point. The design pages describe the design as it is now.
- **Index.** The table below is updated in the same commit as any ADR. It is rewritten from the ADR files by `docs/tools/generate.py`.

New ADRs start from the [template](template.md).

## Index

| ADR | Title | Status | Decision owner |
|---|---|---|---|
| [0001](0001-record-architecture-decisions.md) | Record architecture decisions | Accepted | Architect |
| [0002](0002-workspace-layout.md) | Workspace layout and dependency direction | Accepted | Owner |
| [0003](0003-vocabulary.md) | One vocabulary | Accepted | Architect |
| [0004](0004-core-abstraction.md) | Core abstraction | Accepted | Architect |
| [0005](0005-engine-control.md) | Engine control, strategies and stop reasons | Accepted | Architect |
| [0006](0006-random-numbers.md) | Random numbers | Accepted | Architect |
| [0007](0007-fitness-and-ordering.md) | Fitness and ordering | Accepted | Architect |
| [0008](0008-faults-and-errors.md) | Faults and errors | Accepted | Architect |
| [0009](0009-numerics.md) | Numerics | Accepted | Architect |
| [0010](0010-expression-language.md) | Expression language, evaluation and simplification | Accepted | Architect |
| [0011](0011-tree-gp.md) | Tree GP | Accepted | Architect |
| [0012](0012-linear-grammar-graph-gp.md) | Linear, grammar and graph GP | Accepted | Architect |
| [0013](0013-ga-genotypes-and-operators.md) | GA genotypes and operators | Accepted | Architect |
| [0014](0014-symbolic-regression.md) | Symbolic regression | Accepted | Architect |
| [0015](0015-parallel-evaluation.md) | Parallel evaluation | Accepted | Architect |
| [0016](0016-observation-and-telemetry.md) | Observation and telemetry | Accepted | Architect |
| [0017](0017-artifacts-and-persistence.md) | Artifacts and persistence | Accepted | Architect |
| [0018](0018-dependencies-and-features.md) | Dependencies and Cargo features | Accepted | Architect |
| [0019](0019-entry-points-and-jobs.md) | Entry points and the job layer | Accepted | Architect |
| [0020](0020-data-input.md) | Data input | Accepted | Architect |
| [0021](0021-trust-boundaries.md) | Trust boundaries and the governed guarantee | Accepted | Owner |
| [0022](0022-limits.md) | Limits and their enforcement | Accepted | Architect |
| [0023](0023-policy.md) | Policy and admission | Accepted | Architect |
| [0024](0024-validation-gates.md) | Validation gates | Accepted | Architect |
| [0025](0025-review-model.md) | Review and adoption | Accepted | Architect |
| [0026](0026-audit-integrity.md) | Records and their integrity | Accepted | Architect |
| [0027](0027-handoff.md) | Handoff to a receiving system | Accepted | Architect |
| [0028](0028-testing-strategy.md) | Testing strategy | Accepted | Architect |
| [0029](0029-code-policies.md) | Code policies | Accepted | Architect |
| [0030](0030-supply-chain.md) | Supply chain | Accepted | Architect |
| [0031](0031-milestones.md) | How the work is cut into milestones | Accepted | Owner |
| [0032](0032-measurement-and-allowances.md) | Measurement, allowances and sample data | Accepted | Owner |
| [0033](0033-ci-and-gates.md) | CI and the gates | Accepted | Architect |
| [0034](0034-releases-and-distribution.md) | Releases and distribution | Accepted | Owner |
| [0035](0035-rfcs-handoffs-and-reviews.md) | RFCs, handoffs and review requests | Accepted | Architect |
| [0036](0036-platforms-and-rust-version.md) | Supported platforms and the minimum Rust version | Accepted | Owner |
| [0037](0037-evaluator-checks-and-isolation.md) | Checks on a caller's evaluator, and isolated evaluation | Accepted | Owner |
| [0038](0038-residual-risk-ledger.md) | A ledger of residual risks | Accepted | Owner |
| [0039](0039-reports-with-review.md) | The reports come with the release that brings review | Accepted | Owner |
| [0040](0040-nan-results.md) | A NaN result of a math function is compared as a NaN | Accepted | Owner |
| [0041](0041-architect-builds-the-foundation.md) | The architect builds the first foundation | Accepted | Owner |
| [0042](0042-reference-of-the-generator.md) | The reference of the generator is the `chacha20` crate | Accepted | Architect |
| [0043](0043-root-keys-and-purposes.md) | A root key and a purpose are types of their own | Accepted | Architect |
| [0044](0044-a-search-that-ends.md) | A search that has no further generation ends its run with a reason | Accepted | Architect |
| [0045](0045-first-parent-of-a-variation.md) | A variation is given its first parent by itself | Accepted | Architect |
| [0046](0046-what-starts-a-gate.md) | A gate starts with an event that can change its result | Accepted | Owner |
| [0047](0047-the-check-sample.md) | The check sample: its seed, its candidates, and its count | Accepted | Architect |
| [0048](0048-what-the-checks-do-not-find.md) | The checks of an evaluator: one more thing that they do not find, and four readings | Accepted | Owner |
| [0049](0049-the-validation-record-outside-a-job.md) | The validation record outside a job: who produced it, and by whose gates | Accepted | Architect |
| [0050](0050-room-for-isolated-evaluation.md) | Room for isolated evaluation: what the formats and the words mean until it exists | Accepted | Architect |
| [0051](0051-an-evaluation-that-was-ended.md) | An evaluation that was ended: what stays possible, what the run says, and what holds the claim | Accepted | Owner |
| [0052](0052-the-schedule-past-the-viewer.md) | The schedule past the viewer, and version 1 by the owner's decision | Proposed | Owner |
