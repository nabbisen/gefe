# Project Charter

The charter states what gefe is for, what it covers, what it puts first, and how decisions are made. It changes rarely, and a change to it is the owner's decision.

## Mission

Design and develop a high-quality, modular, secure, extensible and well-documented Rust workspace for evolutionary computation, supporting:

- Genetic Algorithms (GA)
- Genetic Programming (GP)
- Symbolic Regression
- multiple genetic representations and evolutionary strategies

gefe is a general-purpose evolutionary computation framework. Symbolic regression is an important application, but gefe must not become a symbolic-regression tool only. GA and several GP representations remain first-class concerns.

## Scope

The project covers the areas below. The architecture sets their boundaries, and the [roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md) sets the order in which they are built.

| Area | Covers |
|---|---|
| Evolutionary engine | The shared evolution loop, independent of any representation |
| Genetic algorithms | GA algorithms and representations |
| Genetic programming | Tree, linear, grammar and graph representations |
| Evaluation | Evaluators; symbolic regression |
| Guardrails and validation | Limits on candidates and their evaluation; validation gates |
| Job execution | Running, cancelling and limiting jobs; resource governance |
| Telemetry and reproducibility | Run records, seeds, provenance |
| Artifacts and interfaces | Result artifacts, CLI, visualization, GUI |
| Integrations | Production integrations and external interfaces |

## Priorities

Correctness, safety, reproducibility, maintainability, performance, and minimal dependencies.

This is the order in which the owner named them. It is also the default tie-break when two of them conflict. An ADR may depart from it, and says why. This is the owner's decision D-05, recorded in [Open Decisions](open-decisions.md).

## Design principles

The aim is a design that ends up clean, safe and secure, robust and sophisticated. APIs and user interfaces must not confuse users or invite misunderstanding. That second aim is not ranked among the priorities: it is a condition that every decision on something a user sees has to meet (D-05).

- **Design before implementation.** Work proceeds from requirements, through external design, internal design and program design, to implementation and testing.
- **Data structures and their relations come first.** They are designed for long-term safety, maintainability and simplicity.
- **Balance.** Avoid rigid structures tied to one feature, and avoid vague ones that come from pursuing abstraction too far.
- **Tests validate the design.** Test cases are derived from the design specification, not from the code as written.
- **Less is more.** A user interface shows limited information along a considered workflow. Advanced views are offered in addition, for experienced users.
- **Proposals are evaluated, not followed.** A preliminary proposal's objective is preserved; improvements and unresolved decisions are documented.
- **The core stays lightweight** and independent of external interfaces.
- **No over-engineering at the start.** The first implementation is kept small, with clear paths for expansion.

## Fixed constraints

Set by the owner; not open to redesign.

| Subject | Constraint |
|---|---|
| Language | Rust, 2024 edition. Modules use `foo.rs` with a `foo/` directory, not `mod.rs` |
| Tests | Test modules are kept apart from implementation: `src/foo.rs` and `src/foo/tests.rs` |
| License | Apache-2.0. Author: nabbisen |
| Documentation | English. A concise `README.md`; full documentation in `docs/src` as an mdBook, organized by reader |
| Planning | RFCs in `rfcs/` under [RFC 000](https://github.com/nabbisen/gefe/blob/main/rfcs/done/000-rfc-lifecycle-policy.md); `ROADMAP.md`; `CHANGELOG.md` |
| Releases | Tags are `X.Y.Z`, without a `v` prefix |
| GUI | Any GUI supports multiple languages |

## Roles and decision rights

| Role | Responsible for | Decides |
|---|---|---|
| Owner | Direction and governance of the project as a whole | Goals, priorities, scope, major milestones, important technology choices, major trade-offs, acceptance of significant risk, release approval, the timing of a major version |
| Architect | Planning, requirements, architecture and design; RFCs and handoffs; quality, risk and security management; review of implementation | Within the owner's direction: task breakdown, implementation order, review criteria, required tests, minor design detail |
| Development team | Implementation, tests, verification, review requests | Local implementation detail that conforms to the approved design |

A question that exceeds a role's decision rights goes up one level. The development team does not change requirements, public APIs, persistent formats, security boundaries or architecture on its own. The architect does not finalize what is reserved to the owner; the architect analyzes, lays out the options and risks, and recommends.

## How work proceeds

1. **Roadmap.** Owner and architect define the roadmap and milestones together. The owner authorizes them.
2. **RFC.** The architect turns roadmap items into [RFCs](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md). Decisions of lasting architectural weight are recorded as [ADRs](../adr/README.md).
3. **Handoff.** For an accepted RFC the architect prepares a handoff: what to implement, what not to touch, the required tests and the acceptance criteria.
4. **Implementation.** The development team implements, tests, and submits a review request with its evidence.
5. **Review.** The architect reviews against requirements and design. Completion is accepted on evidence, never on a report alone: changed files, test and build results, static analysis, traceability to requirements, known limitations.
6. **Release.** The architect recommends; the owner approves.

For the first foundation the owner decided otherwise on 2026-12-15: the architect builds it, and a second reviewer who did not build a unit reads it ([ADR-0041](../adr/0041-architect-builds-the-foundation.md)). The division above stands for everything else.

The form and the place of RFCs, handoffs and review requests are fixed in [ADR-0035](../adr/0035-rfcs-handoffs-and-reviews.md). The templates are in the [RFC directory](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md).

## Limits of authority

Nothing is published, deployed or changed irreversibly outside this repository without the owner's explicit authorization. That covers publishing packages and deploying services.

## Startup gate

Implementation does not start until the initial requirements and architecture have been reviewed and documented, and the owner has authorized the result. The stages that lead there are in the [roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md).
