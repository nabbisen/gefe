# Roadmap

This is gefe's development plan: where the project stands, what comes next, and in what order. The architect maintains it and the owner authorizes it. An item marked **Proposed** does not yet have the owner's authorization.

Last updated: 2026-12-14.

## Current position

gefe is in its **startup phase**. No implementation exists. Stage S0 is complete and awaits the owner's review.

## Startup phase

Implementation does not begin until stages S1 to S4 are documented and the owner has authorized the result.

| Stage | Purpose | Main outputs | Status |
|---|---|---|---|
| S0 Project initialization | Establish mission, governance and working structure. Review all starting material | [Charter](docs/src/project/charter.md), [source materials review](docs/src/project/source-materials.md), [ADR log](docs/src/adr/README.md), [RFC lifecycle](rfcs/README.md), this roadmap | Done; awaiting owner review |
| S1 Initial investigation | Extract and organize the requirements. Keep source-derived requirements apart from recommendations | Project inventory, requirements traceability matrix, risk register, prioritized open decisions | Not started |
| S2 Architecture and technical design | Define the architecture: crate responsibilities, dependency direction, core traits, data structures, Cargo features | Architecture description, ADRs, list of deferred functionality | Not started |
| S3 Security and quality foundations | Review security and reliability. Define fail-closed behavior, validation gates, audit trails and the testing strategy | Threat model, safety design, testing strategy with its stated limits | Not started |
| S4 Implementation planning | Turn the approved architecture into milestones | Milestones with acceptance criteria, RFC portfolio and its order, release cycle | Not started |

## Development outline

**Proposed.** The order follows the owner's stated priorities. The scope and boundaries of each step are defined in S4.

1. **GA foundation.** The shared engine and a working genetic algorithm.
2. **Tree-based GP and symbolic regression.** With a thin Rust API and a quick-start CLI.
3. **More representations, and governance.** Linear, grammar and graph GP. Guardrails, validation gates, governed job execution, audit artifacts.
4. **Visualization and human review.** Viewer, candidate comparison, adoption records, handoff artifacts.

Three things belong to every step from the first one and are not added later: seeded reproducibility, bounded evaluation, and property-based tests of the invariants.

## Release policy

These constraints are known now. The release cycle itself is defined in S4.

- Versions follow Semantic Versioning. Tags are `X.Y.Z`, without a `v` prefix.
- The owner approves every release, and alone decides the timing of a major version.
- Nothing is published or deployed without the owner's explicit authorization.

## Decisions awaiting the owner

| # | Decision | Proposal | Needed by |
|---|---|---|---|
| 1 | Which starting material prevails when two disagree | The order in the [source materials review](docs/src/project/source-materials.md#precedence) | S1 |
| 2 | Whether `no_std` or embedded use is a goal | Not a requirement. Keep the core free of needless `std` use, so that the option stays open | S2 |
| 3 | Crate and command names | `gefe` and `gefe-*`. Availability on crates.io is not checked yet | S2 |
| 4 | Whether the order of the six priorities also ranks them when two conflict | Treat the order as the default tie-break | S2 |

S1 delivers the full, prioritized list of open decisions.

## Maintenance

The roadmap is reviewed at every stage gate and whenever an RFC changes state. The state of each RFC is in the [RFC index](rfcs/README.md). Release history is in the [changelog](CHANGELOG.md).
