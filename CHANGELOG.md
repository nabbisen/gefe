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
- Implementation planning. No code yet.
  - Implementation plan: milestones in phases, each milestone with what it delivers and the criteria by which it is accepted, and with the requirements for testing and documentation and the targets for performance and security.
  - ADR-0031 to ADR-0035: the milestones; measurement, allowances and sample data; CI and the gates; releases and distribution; RFCs, handoffs and review requests.
  - Templates for an RFC, a handoff, a unit of work, a review request and a review, under `rfcs/templates`.
  - Decision requests D-13, the implementation plan, and D-14, the review of the governed path from outside. Three open questions of the design: reports (Q-42), bundled problems in a job (Q-43), and the validation record outside a job (Q-44).
  - How the plan was reviewed, and what the review changed, is the last section of the plan.

- After the owner's review of the design and the plan on 2026-12-15. No code yet. The owner accepted the ledger and the three records below on the same day. The design questions stay open.
  - A ledger of residual risks: each risk that the owner accepts, as lasting or for a time, with what keeps it small, where a user is told, when it is looked at again and what would end or change it. ADR-0038 has its rules, with decision D-12.
  - ADR-0036, which carries out the owner's decision on platforms: three supported platforms with the same gates, a table of every difference between them, and a minimum Rust version that is looked at again at every release.
  - ADR-0037, with decision D-08: checks on a fitness function of the user's own inside the process, by stated answers and by a sample that is evaluated twice, each counted and stated in every result, and evaluation in a worker process as a milestone of its own.
  - Requirements EVL-10 and EVL-11, and the design questions Q-45, Q-46 and Q-47.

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
- The roadmap lists the proposed milestones and releases in place of the outline of four steps.
- The traceability matrix names the milestone that first meets each requirement, in place of the step of the outline.
- Requirements touched by the plan: four backlog rows have a proposed first set and wait for decision D-13, as does one new row (REP-16). The baseline stays at 277 rows, of 315.
- Proposed with the plan, and not yet part of the design: a result names its version line, such as `0.3`, in its definition and the full version beside it, and releases of one line compute the same results (ADR-0034, which would change one point each of ADR-0017 and ADR-0026). The ceiling of a limit on an amount of work, such as a number of generations, follows from the arithmetic and is not measured (ADR-0032, which would change one point of ADR-0022).
- Architecture, after planning: the crate `gefe-gate` is created with the experiment command. In the workspace layout as proposed (ADR-0002), `gefe-artifact` holds every file format and the verification of a directory, and the bundled problems are in the library `gefe`.
- Proposed with the plan: hoist mutation for trees, uniform reset for real vectors, and uniform reset and step for integer vectors (ADR-0031, which would change one point each of ADR-0011 and ADR-0013).
- Risk register: what the plan changes for each risk, and three new risks (R-35 to R-37). Threat model: one new threat (TH-49).
- The owner authorized the implementation plan on 2026-12-15 and decided D-07, D-09, D-10, D-11, D-13 and D-14. ADR-0002, ADR-0032 and ADR-0034 are accepted, as they were put.
  - After the owner's suggestion: eight phases in the place of five, and thirteen milestones. Each phase is defined by the same seven points, and a release closes each. The first release comes after the second milestone.
  - By the owner's decision, macOS and Windows are supported as Linux is, or as close to it as is possible, and the minimum Rust version is not fixed.
  - The reports are milestone M12 and the viewer is M13, after the new milestone M11 for isolated evaluation.
  - Revised requests for D-08, trust in a user's own evaluator, and D-12, the residual risks. The first recommendation for each was withdrawn, and the owner decided both on the revised request. All fourteen decisions of the startup stages are taken, and ADR-0021, ADR-0031, ADR-0036, ADR-0037 and ADR-0038 are accepted.
  - Requirements: eight rows that waited for one of these decisions join the baseline, which is 285 of 317 rows. The row on the minimum Rust version is changed, and so are the two rows on isolation, whose means question Q-45 settles.
  - The design pages are completed for the checks on an evaluator: the loop of the drivers, what a driver guarantees, the two counts of the outcome and the result, and the invariant on bounded evaluations.
- RFC 001, Kernel: the program design of the first milestone, proposed. No code yet.
  - The workspace with its lints and its lists of forbidden methods, the gates as scripts, and CI for the three platforms.
  - The names that the design pages left to it, the limits with the values to build with, what each GA operator draws and in which order, and the units of work.
  - Changed in the design pages with it, most of it to close a way in which a call that compiles could give a wrong result without an error: a type for a population in rank order, which alone lets a selection see it; a type for a chance; a key that makes one stream; the tie rule as a type of `gefe-core`; a rule for the name of an objective and a ceiling on their number; a generation report that is built by two functions which check what they are given, and that carries the size of the next batch for the limits; limits that take plain numbers; the end of the range of generations, and an error for a check inside a search that fails; and in the GA crate, every mutation made from its space, and a real space that refuses bounds whose difference is not finite.
  - The roadmap shows where the four later stages of the owner's staged tasks are found in the plan, and the form of a review has a section on safety, determinism and error handling.
  - How a test names the requirement, the invariant or the threat that it shows: a comment beside the test, which the generator of the documentation reads.
- By the owner's decision of 2026-12-15, the reports come in the release that brings review (ADR-0039, which changes four points of ADR-0031). No code yet.
  - Seven phases in the place of eight. The reports are built in the phase of governed execution, before review, and that phase holds four milestones. Release 0.5.0 brings the seven views together with governed jobs and their review, and there is no release for the reports alone.
  - Three milestones changed their number, because milestones are numbered in the order of work: the reports are M10, review and handoff is M11, and isolated evaluation is M12. The plan, the roadmap, the traceability matrix and the ledger of residual risks name them so. Records of earlier days keep the numbers of their day, and say so.
  - The design of the reports (question Q-42) is needed earlier, and has one more point to answer: what a report shows of a candidate that a review added by an edit.
- The handoff of RFC 001, drafted beside the proposed RFC: an entry page and one file for each of the eleven units of work. No code yet.
  - Each unit names what it builds, what it must not touch, the tests it owes with what each shows, the acceptance criteria it covers, and the evidence that its review asks for.
  - The draft was read against the RFC by a second reviewer: 28 findings. All were taken up before it was first committed, one of them as a question to the owner. Those that changed the design are among the points below.
- RFC 001 corrected and completed with its handoff. It stays proposed.
  - Corrected: an error of `gefe-core` could not have been raised by another crate, because a variant that may grow cannot be built outside its crate. Each variant gets a function that builds it. This was tried with the compiler.
  - Named: the five ceilings of a size as public constants; the public module of the purpose labels; the places where a lint may be silenced, and how; that every public type can be shared between threads.
  - The gates: the checks have tests of their own, with input that each has to refuse, and these run on all three platforms; a gate that runs a named set fails when a member is missing; the stress gate fails above its allowance; the weekly workflow gets its schedule when the program of the stress runs exists, so that it does not fail every week before.
  - The tests: the flag of the weekly pass with fresh seeds has a name; the configuration of the property tests is one file with the same text in every package, and a check holds that; a pinned file is part of the compiled test, because the interpreter reads no file.
  - In the design pages with it: `gefe-engine` does not export the tie rule a second time, and a search that met a failed check asks for nothing from then on. In the RFC alone: a tournament draws each rank with one bounded draw.
  - Put to the owner: a result of a math function that is a NaN can only be compared as a NaN, because neither Rust nor the processors promise the bits of one. This narrows the wording of the first acceptance criterion of the milestone.
- The generator of the documentation reads the trace lines of the tests.
  - A new column of the traceability matrix counts the tests that name a requirement, and a new page, Traced Tests, lists them by requirement, threat, invariant and limit.
  - A trace line that is wrong is an error of the generator: a name that does not exist, a line above a helper, or above a test that does not run with every change. The reader has 40 tests of its own.
- By the owner's decision of 2026-12-15, a NaN result of `sqrt` and `ln` is compared as a NaN, and every other result bit for bit (ADR-0040, which changes one sentence of ADR-0009). No code yet.
  - The first acceptance criterion of the first milestone carries the exception in its text. No tolerance enters any test.
  - Whether a result is a NaN is part of the reproducibility promise. Which NaN it is, by sign and payload, is not, and the documentation of the functions will say so.
  - The rule is decided for the first two functions. For a function that is added later, the question comes back with the criterion of its milestone.
- By the owner's decision of 2026-12-15, work on the first milestone starts, and the architect builds this first foundation in the place of the development team (ADR-0041, which changes ADR-0035 for the units that the architect builds).
  - The one who builds does not review: a second reviewer who did not build a unit reads it, and the owner gets the review request of each unit.
  - RFC 001 is accepted, and its handoff is in work.
