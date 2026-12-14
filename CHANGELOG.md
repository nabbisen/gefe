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

### Changed

- Recommendations for the open decisions D-03, D-05 and D-06, after four further checks.
- The requirements are the approved baseline: the owner approved them and decided D-01 to D-06 on 2026-12-14.
  - One reproducibility promise that holds by construction, with math functions computed in software.
  - A `no_std` rule for the core layer. No embedded platform is promised.
  - Governed execution as a library and a local command line. No daemon and no listener until one is scheduled.
  - The order of the six priorities is the default tie-break. Clarity for users is a condition for every decision on something a user sees.
