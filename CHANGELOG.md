# Changelog

Notable changes to gefe are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Release tags carry no `v` prefix.

## [Unreleased]

### Added

- Project initialization. No code yet.
  - Project charter, and a review of the materials the project started from.
  - Roadmap, with the startup stages that precede implementation.
  - RFC lifecycle policy (RFC 000, 5-folder variant) and the RFC index.
  - Architecture decision records, starting with ADR-0001.
  - Documentation skeleton as an mdBook under `docs/`.
  - `NOTICE` file.
- Initial investigation of the starting materials. No code yet.
  - Requirements, as a proposed baseline: 297 rows with origin and proposed status, non-goals, and the requirements that cannot be tested as written.
  - Requirements traceability matrix, forward and backward.
  - Risk register and threat inventory.
  - Comparison of the architectural proposals found in the starting materials.
  - Open decisions, in order of priority.
  - Project inventory.
- Architecture and technical design. No code yet.
  - Architecture description: fifteen crates in four layers, with dependency rules that tools can check.
  - Core model, representations and evaluation, execution, and the list of deferred functionality.
  - ADR-0002 to ADR-0020. ADR-0002, the workspace layout, is proposed for the owner's decision.
  - Glossary: one vocabulary for the API, the commands, the artifacts and the viewer.
  - Tools under `docs/tools` that generate the requirements page and the traceability matrix from one set of records, and check the pages against each other.
  - A review of the architecture pages against each other, by a second reviewer: 30 findings, all corrected before the pages were first committed. The architecture description lists those that changed the design.
- Security and quality foundations. No code yet.
  - Safety design: fail-closed behavior, structural separation, limits with the mechanism that holds each, policy and admission, seven validation gates, linked records, human review and handoff.
  - Threat model: 48 threats by flow with the answer and the remainder of each, misuse by entry point, and eleven residual risks.
  - Testing strategy: property-based, regression, deterministic, smoke and stress tests, with the limits of testing and the remaining risks.
  - Security and reliability review: 44 findings with their answers, the report of a second reviewer, a third reading of the pages for consistency with 18 further findings, a fourth with 30 more and a fifth with 33, the answers to all of them, evidence from eleven checks, and a recommendation with three conditions.
  - ADR-0021 to ADR-0030. ADR-0021, the trust boundaries, is proposed for the owner's decision.
  - Decision request D-12: acceptance of the residual risks.

### Changed

- Recommendations for the open decisions D-03, D-05 and D-06, after four further checks.
- The requirements are the approved baseline: the owner approved them and decided D-01 to D-06 on 2026-12-14.
  - One reproducibility promise that holds by construction, with math functions computed in software.
  - A `no_std` rule for the core layer. No embedded platform is promised.
  - Governed execution as a library and a local command line. No daemon and no listener until one is scheduled.
  - The order of the six priorities is the default tie-break. Clarity for users is a condition for every decision on something a user sees.
- Requirements moved by the architecture: eight rows that waited for a design question are settled, which brings the baseline to 261 of 298 rows. The traceability matrix names the ADR that designs each row.
- Risk register: what the architecture changes for each risk, and three new risks (R-30 to R-32).
- Architecture, after the safety review:
  - A fourth command, `gefe-review`, so that review does not wait for the viewer.
  - Governed execution takes no code of the user's own. A search with a fitness function of the user's own runs through the Rust API.
  - A policy is named together with its digest, declares the domain of each input, and names the held-out rows that the gates measure on.
  - A stop request ends a whole job. The time limit ends the search, and validation then runs in full.
  - A job directory verifies in each state in which a job can end, and a job at work is told from an interrupted one by a lock on a file of its own.
  - The check on receipt takes four required arguments: the bundle, its digest as the receiving side was told it, the digest of the policy, and the date.
  - Review and handoff are for expressions. A job of another form ends with its verified directory.
  - Three accepted ADRs are superseded in part, and say so in their headers (ADR-0014, ADR-0017, ADR-0019).
- Requirements moved by the safety design: three rows that waited for a design question are settled and sixteen are added, which brings the baseline to 277 of 314 rows.
- Risk register: what the safety design changes for each risk, and two new risks (R-33 and R-34).
- Glossary: the terms and closed lists of policy, gates, review and handoff.
