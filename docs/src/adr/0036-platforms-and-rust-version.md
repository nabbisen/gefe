# ADR-0036: Supported platforms and the minimum Rust version

- **Status:** Proposed
- **Date:** 2026-12-15
- **Decision owner:** Owner. The owner decided D-09 on 2026-12-15, and that decision stands by itself ([Open Decisions](../project/open-decisions.md)). This record is how the architect proposes to carry it out. It goes beyond the owner's words in the points listed under "What goes beyond the decision", and it changes points of two records that the owner accepted. It is accepted when the owner has confirmed it
- **Requirements:** VER-15, QLT-10, QLT-11
- **Related:** D-03, D-09; [ADR-0018](0018-dependencies-and-features.md), [ADR-0026](0026-audit-integrity.md), [ADR-0028](0028-testing-strategy.md), [ADR-0029](0029-code-policies.md), [ADR-0032](0032-measurement-and-allowances.md), [ADR-0034](0034-releases-and-distribution.md)
- **Supersedes in part:** [ADR-0033](0033-ci-and-gates.md): the role of a platform that is not the reference. It gets every gate that tests gefe's behavior, the stress tests among them, and not only the tests and the comparison of results. [ADR-0032](0032-measurement-and-allowances.md): where a stress run is made and the stress allowance is held. It is each supported platform, and not the reference alone. [ADR-0034](0034-releases-and-distribution.md): rule 10 on the minimum Rust version, and what the release report says about that version and about the platforms

## Context

Decision D-09 asked which platforms gefe supports, and which Rust version is its minimum. The architect recommended Linux as the reference with macOS and Windows beside it, and Rust 1.89 as a minimum that rises only in a minor release.

The owner decided on 2026-12-15, and went further on the first point and less far on the second:

- Starting with Linux is right. Through the development of the 0.x versions, Windows and macOS get support that is equivalent to that of Linux, or as close to it as is possible.
- The minimum Rust version is not fixed for good. It is looked at again as things change, and set to what is best at that time.

[ADR-0033](0033-ci-and-gates.md) gave a platform that is not the reference "tests, and the comparison of results". [ADR-0032](0032-measurement-and-allowances.md) held every allowance on the reference platform. [ADR-0034](0034-releases-and-distribution.md) let the minimum Rust version rise only in a minor release, and said nothing more of it. Each is less than the decision asks, or other than it, so this record changes those points.

**Verified.** The file lock that governed execution needs is in the standard library since Rust 1.89. The file facilities, the lock and the check of the floating-point environment were tried on Linux on x86-64 only ([Security and Reliability Review](../design/security-review.md#evidence)).

**Not verified.** Anything on macOS or Windows: no machine with either was at hand, and no CI exists yet. What the hosted service offers for the three platforms, and what it costs, is not known either ([ADR-0033](0033-ci-and-gates.md)).

## Decision

### Platforms

1. **Three platforms are supported through the 0.x versions:** Linux on x86-64, macOS on aarch64, and Windows on x86-64.
2. **"Supported" means the same on each.** Every gate that tests how gefe behaves runs on each of the three:
   - with every push: the build, the lints, every test in a debug and in a release build, the build and the tests with the minimum Rust version, the pinned results with their comparison across platforms, the smoke tests of each command, and each first-use path as a script;
   - on the weekly schedule and before a release: the stress tests, and among them the stress runs at the ceilings. A stress run has to end within the stress allowance on each of the three, so a ceiling of a size is a value that holds on each ([ADR-0032](0032-measurement-and-allowances.md)).
3. **Linux is the reference, and that word means three things only.**
   - Work on a milestone starts there. A milestone is still accepted only when its gates have passed on all three.
   - The numbers that decide something are taken there: the allowance for a run with default settings, for a run at the caps and for a first-use path, and the benchmarks with their targets. One machine gives numbers that can be compared. The same measurements are taken on the other two platforms before every release, and recorded in the release report. They decide nothing there, because the machines differ. A difference that a user would notice is a row of the table of differences.
   - A gate that examines the code, and not a platform, runs once: formatting, the checks of the supply chain, the documentation, the dependency rules, the build without the standard library, fuzzing, mutation testing, and the runs under the interpreter. Code that is compiled for one platform only is the exception: it is fuzzed and mutated on that platform.
4. **No difference between the platforms is silent.** The reference documentation has a table of platform differences. A row says what differs, on which platform, why, since which release, and whether it is a defect that a named milestone closes or a property of the platform. Code that is compiled for one platform only is listed there too. The release report of each release carries the table as it stands.
5. **A release needs all three.** No release is cut while a gate fails on one of them. A feature that cannot work alike on the three is released only after the owner has seen the difference in the release report ([ADR-0034](0034-releases-and-distribution.md)).
6. **The list changes only by the owner's decision.** Before version 1.0 the owner decides what is promised for the versions after it.

The reproducibility promise is published for a platform once the comparison of whole runs has passed on it ([ADR-0028](0028-testing-strategy.md), D-03). Under this record that comparison runs on all three from the first milestone, so the promise is meant for all three from the first release.

### The minimum Rust version

1. **There is always one number.** The manifests state it, and CI builds and tests with it at every push, on each supported platform. A user can read it before installing.
2. **It starts at the lowest version that the design needs.** Today that is 1.89, because the commands of governed execution and of review use the file locks of the standard library.
3. **It is looked at again at the end of every milestone and at every release review.** The architect states in the release report what the number is, what holds it there, and what a change would gain or cost. The owner approves it with the release.
4. **What decides it,** in this order: what correct and safe code needs; what the admitted dependencies need ([ADR-0018](0018-dependencies-and-features.md)); what users of the three platforms can install without special effort; and the cost of working around a missing feature.
5. **It does not change within a version line**, so a patch release never surprises a user. The changelog names every change ([ADR-0034](0034-releases-and-distribution.md)).
6. **Nothing is promised about how far behind the current compiler it stays.** Such a promise would fix the number by another route.

### What goes beyond the decision

The owner's words fix the direction. These points are the architect's, and the owner is asked to confirm them with this record:

1. **Which three.** Linux on x86-64, macOS on aarch64, and Windows on x86-64. Other pairs are not tested, and so not supported: among them macOS on x86-64, and Linux and Windows on aarch64.
2. **What "as close as is possible" leaves on one platform.** The numbers that decide something, and the gates that examine the code, as rule 3 has them. Everything that tests behavior runs on all three.
3. **Where the minimum Rust version starts,** at 1.89, and what decides a change.
4. **That it does not change within a version line.** The decision leaves it flexible. This rule limits the flexibility at one point, so that a patch release cannot stop building for a user.

## Options considered

For the platforms:

| Option | Outcome |
|---|---|
| Linux alone at first, the others when asked for | Least work now. Code and formats would settle on one platform's behavior, and each later platform would be a port. The decision excludes it |
| Three platforms, with the others tested less than the reference (ADR-0033 as it was) | Results are compared everywhere. Limits, locks and lints of platform-specific code would be shown on one platform only |
| **Three platforms with the same gates (chosen)** | A difference is found in the week it appears. The cost is machine time on three platforms, most of it for the weekly stress tests |

For the minimum version:

| Option | Outcome |
|---|---|
| A fixed number with a promise, such as "the last N releases" | Users can plan. The project binds itself before it knows what it needs |
| No stated number before 1.0 | No constraint. A user learns by a failed build |
| **One stated number, looked at again at each release (chosen)** | Users always know the number, and the project can move it for a reason |

## Consequences

- CI for all three platforms is set up in the first milestone, and its acceptance needs all three.
- Platform-specific code is kept as small as the design allows, and each piece is in the table of differences. Today the design has one such place in view: the lock of a job directory.
- Each milestone that builds on a file facility starts by trying it on every supported platform ([ADR-0026](0026-audit-integrity.md)).
- The weekly schedule runs the stress tests three times. What that costs on the hosted service is not known (risk R-37).
- A ceiling of a size is the same on every platform: the largest value at which the stress run ended on each.

## How it could be misread

- **"Reference" as "better supported".** It names where work starts and where the deciding numbers are taken. It is no rank.
- **"As close as is possible" as a way out.** A difference is listed with its reason, and the owner sees the list at every release.
- **The minimum version as a promise of duration.** It is the number of today, stated so that it can be relied on within a version line.
- **A platform that builds as a platform that is supported.** gefe may build elsewhere. Only the three are tested, and the documentation states only what CI tests (QLT-11).

## Open points

- What the hosted service offers for macOS and Windows, and its cost: found out before the workflows are written ([ADR-0033](0033-ci-and-gates.md)).
- The behavior of the lock on macOS and Windows: tried by the milestone that builds the runner.
- The platforms and the version policy from 1.0 on: the owner, before that version.
