# ADR-0033: CI and the gates

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Architect. The platforms and the minimum Rust version are the owner's (D-09), and this record tests whatever the owner decides
- **Answers:** Q-36
- **Requirements:** CON-18, VER-09, VER-10, VER-15, QLT-09, QLT-10, QLT-11
- **Related:** D-09, D-11; [ADR-0012](0012-linear-grammar-graph-gp.md), [ADR-0018](0018-dependencies-and-features.md), [ADR-0028](0028-testing-strategy.md), [ADR-0029](0029-code-policies.md), [ADR-0030](0030-supply-chain.md), [ADR-0032](0032-measurement-and-allowances.md), [ADR-0034](0034-releases-and-distribution.md), [ADR-0035](0035-rfcs-handoffs-and-reviews.md), [ADR-0036](0036-platforms-and-rust-version.md); [Threat Model](../design/threat-model.md)
- **Superseded in part by:** [ADR-0036](0036-platforms-and-rust-version.md): the role of a platform that is not the reference. Every supported platform gets the gates that test gefe's behavior, the stress tests among them. [ADR-0046](0046-what-starts-a-gate.md): what starts the gates that are too long for every push. They start with every push to the main branch and by hand, and no gate runs weekly. "Scheduled" reads "long". The advisories are checked by the calendar from the first release on

## Context

[ADR-0028](0028-testing-strategy.md) says what is tested and when: with every change, on every platform, and on a schedule. It left open where each of these runs. The owner's rules split the work: where CI exists, it runs the full matrix; before a push, only the checks of what changed run on a developer's machine; heavy runs there are throttled and run one at a time (CON-18).

Today the project has no automated gate at all (risk R-26). The checks of the documentation are scripts that are run by hand.

A service that builds and tests the code is part of the supply chain. Whoever can change a workflow, an action it uses, or the machine it runs on, can make a failing change look green. The [Threat Model](../design/threat-model.md) takes this up as threat TH-49.

This record refers to records that the owner decides: on milestones, on measurement and allowances, and on releases. Where it does, it follows the owner's decision there.

**Verified.** On the development machine: the stable compiler 1.100.1, a nightly toolchain with the interpreter, and the tools named in [ADR-0030](0030-supply-chain.md). The file lock that governed execution needs is in the standard library since Rust 1.89 ([Security and Reliability Review](../design/security-review.md#evidence), check 8).

**Not verified.** Anything about the hosted service: which machines it offers, what is installed on them, and what it costs. This stage had no network access. The properties are checked before the workflows are written, and a property that does not hold changes this record through an ADR. Also not verified: how the build tool treats a package that is installed from a registry, and what the installer of toolchains does with a toolchain file in a copy of the repository. What this record says about the two comes from the architect's knowledge of those tools, and is tried before anything rests on it.

## Decision

### Where

CI runs on the service of the repository's host. Its workflows are files in the repository. They run for every push and every pull request, on a weekly schedule, and when started by hand.

Setting the workflows up makes use of a service outside the project, and so needs the owner's authorization. It is asked for together with the owner's word that starts the milestone which sets CI up ([ADR-0035](0035-rfcs-handoffs-and-reviews.md)). The RFC of that milestone states what was found out about the service by then: the machines it offers, what the project may use of it, and what it costs.

### One definition of each gate

Each gate is a command or a script in the repository. A workflow chooses a platform and a toolchain, and calls it. A developer runs the same script. No check exists only as lines of a workflow, so the gates do not depend on one service. A script runs unchanged on every platform of CI, and needs no tool beyond those that the page for contributors lists ([ADR-0030](0030-supply-chain.md)).

### What runs where

| Gate | With every push, in CI | Before a push, locally | On a schedule, and before a release |
|---|---|---|---|
| Formatting | The workspace | The workspace | — |
| Lints as errors; API documentation without a warning | The workspace, with and without the feature `artifact` | The changed crates | — |
| Unit, property, regression and deterministic tests | Every platform, in a debug and in a release build, with and without the feature | The changed crates, and those that depend on them | — |
| Pinned results, compared across platforms and builds | Every platform | — | — |
| The core layer, built for a target without the standard library | Yes | When a crate of the core layer changed | — |
| The minimum Rust version: build and tests | Yes | — | — |
| Dependency rules, also between the modules of `gefe-gp` ([ADR-0012](0012-linear-grammar-graph-gp.md)); checks of the manifests and of the built tree; the lock file unchanged | Yes | When a manifest or a `use` declaration changed | — |
| Advisories, licenses, sources, bans | Yes | When a manifest changed | Weekly, so that a new advisory is seen without a push |
| Documentation: the generated pages are up to date, the checks pass, the book builds | Yes | When a document changed | — |
| Smoke tests of each command, on every platform; each first-use path as a script, without a bound on its time | Yes, once a command exists | When a command changed | — |
| Stress tests ([ADR-0028](0028-testing-strategy.md)), among them the stress runs at the ceilings ([ADR-0032](0032-measurement-and-allowances.md)) | — | — | Weekly, in CI |
| The allowances: each bundled sample and each first-use path within theirs; a run of the experiment command at its caps | — | — | Weekly, in CI, on the reference platform. A measurement, and not a gate of a push ([ADR-0032](0032-measurement-and-allowances.md)) |
| Fuzz targets | — | — | Weekly in CI, 10 minutes each. Before a release, an hour each |
| The tests of the core layer and of the canonical encoding under the interpreter, for a big-endian and a 32-bit target | — | — | Weekly, in CI |
| The latest stable compiler | — | — | Weekly. A failure is a notice, and does not block |
| Mutation testing | — | At the end of a milestone, on what it built or changed | Before a release, locally, on the whole |
| Benchmarks | — | At the end of a milestone | At a release review, locally |

### Which gates block what

[ADR-0028](0028-testing-strategy.md) and [ADR-0029](0029-code-policies.md) left these points to this record.

1. **Every gate of the column "with every push" has to pass on the main branch.** A failure there is repaired before anything else reaches the main branch. A gate that runs after a push finds a fault. It does not keep one out, and that is said wherever the gates are described. Where an earlier record says that something blocks a merge, this is what it means.
2. **A scheduled gate does not block a push. It blocks a release.** The one exception is the trial of the latest stable compiler, which is a notice.
3. **No coverage tool is admitted.** A share of lines that were run says little about whether a test would notice a fault. The measure of the tests is mutation testing, on the core layer and on the code that enforces ([ADR-0028](0028-testing-strategy.md)).
4. **Overflow checks are on in the release builds of the commands, as the repository builds them.** An overflow in a command is then a panic, which ends it with status 1, and never a wrapped value. A library is built with the settings of the program that uses it, so gefe's own arithmetic that can overflow is checked in code, whatever the build ([ADR-0029](0029-code-policies.md)). Whether a command that is installed from a package registry gets the same setting was not verified, and is settled before anything is published there ([ADR-0034](0034-releases-and-distribution.md)).
5. **A commit claims only what was checked on it.** At the end of a milestone, every gate of a push has passed on the commit that its RFC names, and every unit in it is approved ([ADR-0035](0035-rfcs-handoffs-and-reviews.md)). A release is cut from a commit on which every gate has passed, the scheduled ones included, and holds only work whose review is complete ([ADR-0034](0034-releases-and-distribution.md)). A commit of the main branch between such points claims neither.

How the members of the team share the repository while they work is fixed by the owner's rules for the team (RULES), and no record repeats it. A contribution from outside follows the public policies (D-11).

### Platforms

| Platform | Role |
|---|---|
| The reference platform | Every gate runs here, and allowances are checked here |
| Every other platform | Tests, and the comparison of results |
| A big-endian and a 32-bit target, under the interpreter | Evidence for the core layer and the canonical encoding. Not platforms that gefe supports |

**Which platforms these are is the owner's decision D-09.** Until it is taken, the plan assumes the architect's recommendation: Linux on x86-64 as the reference, with macOS on aarch64 and Windows on x86-64 beside it. CI tests the platforms that the decision names, in the roles above.

A platform is named as supported when the comparison of whole runs passes on it in CI ([ADR-0028](0028-testing-strategy.md)). The documentation states the list, and states only what CI tests (QLT-11).

### Toolchains

1. **One stable version for the gates.** One file in the repository names it, and the gate scripts and CI read it. A new compiler with new lints then does not make the main branch fail by itself, and moving to a newer version is a change like any other. A gate that is run with another compiler says so, and its result does not count. The file is not one that the build tool obeys by itself: a user who builds a copy of the repository uses the compiler they have, from the minimum version on, and nothing is fetched for them.
2. **The minimum version is tested.** One job builds the workspace and runs its tests with the minimum Rust version. The plan assumes 1.89, one number for every crate; the decision is the owner's (D-09).
3. **The latest stable version is tried weekly**, as an early notice.
4. **A nightly toolchain, pinned to a date,** runs the fuzz targets and the interpreter, and nothing else. The code builds on stable Rust.

### Rules for the workflows

1. **Least privilege.** The token of a workflow can read the repository, and nothing more. No workflow holds a secret.
2. **CI publishes nothing**: no package, no tag, no release, no page. Publishing is done by a person, after the owner's authorization ([ADR-0034](0034-releases-and-distribution.md)).
3. **Actions of the host only**, each pinned to a commit. Tools are installed at a stated version with their lock file. No action or tool is taken at "latest".
4. **A change to a workflow, or to a script that a gate runs, is reviewed by the architect before it reaches the main branch**, as are the changes that [ADR-0029](0029-code-policies.md) lists. These are few and named. It is no step before the main branch for every change.
5. **A cache holds only what a build would make again.** It is keyed by the lock file and the toolchain.
6. **A pull request from outside the team** runs with no more than read access and without a secret, like every workflow. No trigger is used that would give it more.

### On a developer's machine

- **Before a push, one script** runs the checks of the changed crates. It is the same for everyone.
- **A heavy run goes through one guard script**: at the lowest priority, on at most half the cores, one at a time, after a look at the load and the temperature, and with its duration and its peak temperature reported. Where a system offers no reading of the temperature, the guard says so, and applies its other rules. Heavy runs are benchmarks, mutation testing, long fuzzing, and comparisons of two revisions.

### When a gate fails

- A failure on the main branch is repaired, by a fix or by a revert, before anything else reaches the main branch.
- The architect reads the result of every scheduled run. A scheduled gate that fails is a defect, and is recorded as one. It becomes a regression test before it is fixed ([ADR-0028](0028-testing-strategy.md)). A measurement that misses its allowance is handled as [ADR-0032](0032-measurement-and-allowances.md) says.
- A release is cut only from a commit on which every gate has passed, the scheduled ones included, but for the trial of the latest stable compiler. The release review runs the gates again on the reference platform, on a machine of the project, and does not only read what the service reported. For macOS and Windows, the evidence is what the service reported ([ADR-0034](0034-releases-and-distribution.md)).

## Options considered

Where the gates run:

| Option | Assessment |
|---|---|
| On developers' machines only | No second operating system, no second processor, and nothing that runs without someone remembering. The promise of equal results on every supported platform could not be shown |
| Everything in CI | Benchmarks on shared machines are noise. Mutation testing and long fuzzing take hours |
| **The matrix in CI, the comparisons locally (chosen)** | Each kind of check runs where its result means something. This is the split that the owner's rules describe |

What a gate can keep out:

| Option | Assessment |
|---|---|
| Every gate required before a change reaches the main branch | A fault is kept out, not only found. It needs a step between a change and the main branch for every change, and how work is integrated is fixed by the owner's rules for the team, which this record does not change |
| **The gate before a push, the gates after it, and repair before anything else (chosen)** | A fault can reach the main branch, and is found by the next run. A commit claims only what was checked on it: the end of a milestone and a release are the two points that claim more |

The compiler that CI builds with:

| Option | Assessment |
|---|---|
| Whatever is the latest stable | A new compiler brings new lints, and the main branch fails without a change of its own |
| The minimum version only | Old lints, and no notice of what newer compilers reject |
| A toolchain file that the build tool obeys | Everyone builds with the tested compiler. A user who only wants to try a copy of the repository gets a compiler fetched without asking, and the first-use path would measure that |
| **A version that the gates name, with the minimum and the latest tested beside it (chosen)** | A gate changes its answer only when the repository changes. A user builds with the compiler they have |

## Consequences

- Risk R-26 becomes smaller once CI is set up: from then on every push to the main branch is checked, and a failure is seen and repaired. What stays is that a check after a push finds a fault and does not keep it out.
- Setting all this up is work of its own, and it comes before any of gefe's own code is tested by it.
- The full matrix exists only on a hosted service. Because each gate is a script, a move to another service means new workflows and no new checks.
- The scheduled gates find a defect up to a week after the change that caused it. A release never waits less than one full round of them.
- The version that the gates name needs someone to move it. It is moved at least at every release.

## How it could be misread

- **A green run is not "safe".** It says that the listed gates passed on the listed platforms. What tests cannot show is in the [Testing Strategy](../design/testing.md#the-limits-of-testing).
- **The interpreter's targets are not supported platforms.** They show that the core layer and the encoding do not depend on byte order or word size. Nothing is promised for a machine of that kind.
- **"Supported" does not mean "the only place gefe works".** It means the place where CI has shown equal results.

## Open points

- The properties and the cost of the hosted service: found out before the workflows are written, and stated in the RFC of the milestone that sets CI up. Among them, whether its machines can run the stress runs within their allowance ([ADR-0032](0032-measurement-and-allowances.md)).
- The language of the gate scripts: chosen in the RFC of the milestone that sets CI up. It has to run unchanged on every platform of CI, with the tools that the page for contributors lists. The tools of the documentation are written in Python today.
- Linux on aarch64 as a fourth platform: added when the service offers such a machine, since it would be the first platform with another processor and the same operating system as the reference.
- A check of API compatibility between releases: decided before version 1.0. The tool is not installed today ([Architecture](../design/architecture.md#evidence), check 16).
