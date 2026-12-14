# Roadmap

This is gefe's development plan: where the project stands, what comes next, and in what order. The architect maintains it and the owner authorizes it. An item marked **Proposed** does not yet have the owner's authorization.

Last updated: 2026-12-14.

## Current position

gefe is in its **startup phase**. No implementation exists. Stages S0 and S1 are complete. On 2026-12-14 the owner approved the requirements baseline and took the six decisions that stage S2 needed. Stage S2, the architecture, and stage S3, the security and quality foundations, are documented and wait for the owner's review. Stage S4 is next.

## Startup phase

Implementation does not begin until stages S1 to S4 are documented and the owner has authorized the result.

| Stage | Purpose | Main outputs | Status |
|---|---|---|---|
| S0 Project initialization | Establish mission, governance and working structure. Review all starting material | [Charter](docs/src/project/charter.md), [source materials review](docs/src/project/source-materials.md), [ADR log](docs/src/adr/README.md), [RFC lifecycle](rfcs/README.md), this roadmap | Done |
| S1 Initial investigation | Extract and organize the requirements. Keep source-derived requirements apart from recommendations | [Investigation report](docs/src/project/investigation.md), [requirements](docs/src/project/requirements.md) with their [traceability matrix](docs/src/project/traceability.md), [risk register](docs/src/project/risk-register.md), [open decisions](docs/src/project/open-decisions.md), [project inventory](docs/src/project/inventory.md) | Done; baseline approved 2026-12-14 |
| S2 Architecture and technical design | Define the architecture: crate responsibilities, dependency direction, core traits, data structures, Cargo features | [Architecture](docs/src/design/architecture.md) with its detail pages, ADR-0002 to ADR-0020 in the [ADR log](docs/src/adr/README.md), [deferred functionality](docs/src/design/deferred.md), [glossary](docs/src/reference/glossary.md) | Documented 2026-12-14. The owner's review is pending; ADR-0002 is the owner's to decide |
| S3 Security and quality foundations | Review security and reliability. Define fail-closed behavior, validation gates, audit trails and the testing strategy | [Safety design](docs/src/design/safety.md), [threat model](docs/src/design/threat-model.md), [testing strategy](docs/src/design/testing.md) with its stated limits, [security and reliability review](docs/src/design/security-review.md), ADR-0021 to ADR-0030 | Documented 2026-12-14. The owner's review is pending; ADR-0021 and decision D-12 are the owner's to decide |
| S4 Implementation planning | Turn the approved architecture into milestones | Milestones with acceptance criteria, RFC portfolio and its order, release cycle | Not started |

## Development outline

**Proposed.** The order follows the owner's stated priorities. The scope and boundaries of each step are defined in S4.

1. **GA foundation.** The shared engine and a working genetic algorithm.
2. **Tree-based GP and symbolic regression.** With a thin Rust API and a quick-start CLI.
3. **More representations, and governance.** Linear, grammar and graph GP. Guardrails, validation gates, governed job execution, audit artifacts.
4. **Visualization and human review.** Viewer, candidate comparison, adoption records, handoff artifacts.

Three things belong to every step from the first one and are not added later: seeded reproducibility, bounded evaluation, and property-based tests of the invariants.

Stage S1 found that the first step carries the largest share of the requirements, because these foundations start there. S4 splits the steps into milestones.

The architecture proposes fifteen crates and the step in which each is created: eight in step 1, four in step 2, one in step 3, two in step 4 ([ADR-0002](docs/src/adr/0002-workspace-layout.md)). What the first design leaves out, and where each part would go, is listed in [Deferred Functionality](docs/src/design/deferred.md).

The review of stage S3 recommends going on to the plan, and attaches three conditions that the plan has to carry ([Security and Reliability Review](docs/src/design/security-review.md#recommendation)):

1. Each milestone that builds a crate of the run or review layer starts by reading its design records against working code.
2. Every limit gets its number by measurement, in the milestone that introduces it.
3. Before a release on which other people rely for governed results, someone outside the project reviews the governed path.

## Release policy

These constraints are known now. The release cycle itself is defined in S4.

- Versions follow Semantic Versioning. Tags are `X.Y.Z`, without a `v` prefix.
- The owner approves every release, and alone decides the timing of a major version.
- Nothing is published or deployed without the owner's explicit authorization.

## Decisions awaiting the owner

On 2026-12-14 the owner decided D-01 to D-06, each as recommended. The record, with options, risks and reasons, is in [Open Decisions](docs/src/project/open-decisions.md).

Two architecture decisions are the owner's. The workspace layout, [ADR-0002](docs/src/adr/0002-workspace-layout.md), uses the names of D-07, so the two are decided together. The trust boundaries, [ADR-0021](docs/src/adr/0021-trust-boundaries.md), answer D-08, so those two are decided together as well. Stage S4 plans on both as proposed, and says so.

Six decisions remain open:

| ID | Decision | Needed by |
|---|---|---|
| D-07 | Names | Now, together with ADR-0002 |
| D-08 | Trust in user-supplied evaluators | Now, together with ADR-0021 |
| D-09 | Supported platforms and minimum Rust version | S4 |
| D-10 | Viewer technology | Before step 4 |
| D-11 | Public policies | The first release |
| D-12 | Acceptance of the residual risks | Before implementation is authorized |

## Maintenance

The roadmap is reviewed at every stage gate and whenever an RFC changes state. The state of each RFC is in the [RFC index](rfcs/README.md). Release history is in the [changelog](CHANGELOG.md).
