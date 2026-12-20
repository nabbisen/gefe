# ADR-0034: Releases and distribution

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Owner. Decided on 2026-12-15, with decision D-13, as the record was put. The approval of each release, the timing of a major version, and every route of publication stay reserved to the owner
- **Answers:** Q-37, Q-39
- **Requirements:** CON-08, CON-09, CON-15, CON-17, VER-06, CLI-12, REP-09, REP-16
- **Related:** D-03, D-09, D-11, D-13, D-14; [ADR-0018](0018-dependencies-and-features.md), [ADR-0019](0019-entry-points-and-jobs.md), [ADR-0026](0026-audit-integrity.md), [ADR-0030](0030-supply-chain.md), [ADR-0031](0031-milestones.md), [ADR-0032](0032-measurement-and-allowances.md), [ADR-0033](0033-ci-and-gates.md), [ADR-0035](0035-rfcs-handoffs-and-reviews.md); [Implementation Plan](../project/implementation-plan.md)
- **Superseded in part by:** [ADR-0036](0036-platforms-and-rust-version.md): rule 10 on the minimum Rust version, which the owner's decision D-09 does not fix, and what the release report says about it and about the platforms. [ADR-0038](0038-residual-risk-ledger.md): the release report also gives the state of each residual risk, and the release review looks at each. [ADR-0046](0046-what-starts-a-gate.md): the words "the scheduled ones" in the step of the candidate. They are the long gates, which have a run of their own on the commit of the candidate
- **Supersedes in part:** [ADR-0017](0017-artifacts-and-persistence.md): what a definition records as the gefe version. It records the version line, and the environment part of a result records the full version. [ADR-0026](0026-audit-integrity.md): which jobs `gefe-job compare` compares. It compares two jobs of one version line

## Context

The owner's rules fix much of a release already. Tags have the form `X.Y.Z`, without a prefix (CON-08). Nothing is published without the owner's explicit authorization (CON-09). At each release there is a security audit, the threat model is brought up to date, and the documents are verified (CON-15). A release candidate carries documentation, test evidence, known limitations and instructions to verify it (CON-17). A release review covers nine areas (VER-06). The architect proposes versions and timing and prepares a release. The owner approves each one, and decides alone when a major version comes.

Two things are not fixed: what a version number means before version 1.0, and by which routes gefe reaches a user. The sources name `cargo install`, prebuilt programs and container images (CLI-12).

A version has more weight in gefe than in most libraries. The reproducibility promise holds for one gefe version (D-03). Every result names the version that made it, and that name is part of what the result digest covers ([ADR-0017](0017-artifacts-and-persistence.md)). `repeat`, a review and a check on receipt compute again only with the version that made what they are given, `gefe-job compare` compares only two jobs of one version, and [ADR-0026](0026-audit-integrity.md) left to this stage which versions count as the same. Until that is decided, only the identical version does. Planning found four consequences that no earlier record answers:

- A build from the repository between two releases would carry the number of a release, and could give other results under that number.
- If only the identical version counts as the same, every fix leaves every result, job and bundle without a program that computes on it. A job could not be reviewed after an update. A receiving side could not take a corrected program without losing the check of the bundles it holds.
- Every change of the version changes every result digest. A test that held a fixed digest would have to be changed with each version, and a real change of results could pass among those changes unseen.
- The experiment command repeats a run from its result file, and refuses a result of another version. Under the rule of the identical version, a result could not be repeated after any update.

**Not verified.** How the public package registry and its documentation service behave today. This stage had no network access, and nothing was published or reserved. The owner has checked that the names are free (D-07). A name on the registry belongs to whoever publishes it first.

## Decision

### What a version means

1. **One version for all crates**, `X.Y.Z` ([ADR-0018](0018-dependencies-and-features.md)). Before version 1.0, X is 0.
2. **The version line** is the first two numbers of a release, such as `0.3`. **Releases of one line compute the same.** For the same definition, data and seed they give the same result, with the same result digest. For the same candidate, policy and data they give the same metrics, the same outcome of every gate and the same test vectors.
3. **A minor release** changes Y, and starts a new line. It may change the API, a file format, and results.
4. **A patch release** changes Z. It holds fixes only. It changes no public item, no format, and nothing that rule 2 names. A fix that changes a result is therefore a minor release, whatever its size.
5. **A result names both.** Its definition names the version line: the definition holds what determines the computation, and the result digest covers it. Its environment part names the full version of the build that wrote the file, which the digest does not cover. Two releases of one line therefore give equal result digests for equal runs. Every other file that names a gefe version names the full version.
6. **Computing again stays within a line.** `repeat`, every command of `gefe-review`, and the check on receipt compare the version line of the result, the job or the bundle with their own before they compute anything. With another line they refuse, name both versions, and end with exit status 2. They compare nothing in that case, so they cannot report a difference that no promise covers. `gefe-job compare` holds its two jobs to one line in the same way, where [ADR-0026](0026-audit-integrity.md) said one version: two releases of a line give equal result digests, so their jobs can be compared. This is the rule that the same record left to this stage. Reading and verifying depend on the versions of the formats alone, as that record decides.
7. **A build between releases says so.** Between two releases, the version in the repository ends in `-dev`. The version line of such a build is its whole version text, such as `0.4.0-dev`, so it shares a line with no release. No release computes on what such a build made. Two builds from different commits can carry the same text, and nothing is promised from one commit to the next: a message about a difference between two such builds says so. Every place that shows a version shows the full text.
8. **Every release says what it does to results.** The changelog of each release has a line "Results": unchanged since a named release, or changed, with what changed and why (REP-16).
9. **Pinned results do not name a version.** A test pins the digest of a copy of a result whose definition names a fixed text in the place of the gefe version ([Testing Strategy](../design/testing.md#regression-tests)). A change of the version then changes no pinned value. A change of a result changes one.
10. **The minimum Rust version rises only in a minor release**, and the changelog names it.
11. **Formats are unstable before version 1.0.** Each format has its own version number, and a reader refuses a number it does not list ([ADR-0017](0017-artifacts-and-persistence.md)). A minor release may change a format, under a new number. Its notes say, for each format, which numbers the release writes and reads.
12. **A result and a job directory stay readable.** Every later release reads and verifies each format number of a result and of a job directory that an earlier release wrote, until a record removes a number and the changelog says so. Reading and verifying them therefore work across lines. Computing again does not (rule 6). A review and a bundle are different: none of their commands reads without computing, so only a release of their own line reads them ([ADR-0026](0026-audit-integrity.md)). Their files are documents of stated formats, and stay readable as such.
13. **Version 1.0 is not planned here.** Its timing is the owner's. What a line is from that version on is decided with it.
14. **Only the latest line gets fixes.** An older line stays as its last release. Whoever holds results, jobs or bundles of an older line computes on them with that release, as it is (risk R-36).

### What this changes in earlier records

- [ADR-0017](0017-artifacts-and-persistence.md) has the definition of a result name the gefe version. **The definition names the version line, and the environment part names the full version.** The result digest covers the line, and not the full version.
- [ADR-0026](0026-audit-integrity.md) has `gefe-job compare` refuse two jobs of different gefe versions. **It refuses two jobs of different version lines.** The same record left to this stage which versions count as the same for computing again. Rule 6 answers that, and changes nothing there.

Everything else in the two records stands. Until the owner has decided this record, both hold as they are: a definition names the full version, and only the identical version counts as the same.

### When

A release closes each phase of the plan ([ADR-0031](0031-milestones.md)), and the last phase has a second one, for the viewer. The [Implementation Plan](../project/implementation-plan.md#releases) names the numbers that are expected today. A release that has to change results between two phases takes the next minor number, and the later ones move up. A patch release is made when a fix should not wait for the next phase.

Review computes again, and computing again stays within a line. Jobs and their review therefore come in one release: a release that brought jobs alone would leave them without any release that can review them.

### How

1. **The candidate.** The architect names a commit of the main branch on which every gate has passed, the scheduled ones included, but for the trial of the latest stable compiler ([ADR-0033](0033-ci-and-gates.md)).
2. **The release review** covers the nine areas of VER-06, each with the commands that were run and their output. The gates are run again for it on the reference platform, on a machine of the project: what the service of CI reported is not taken as the only evidence (threat TH-49). For macOS and Windows, the evidence is what the service reported. It includes the duties of CON-15: a security audit of what changed since the last release; the [Threat Model](../design/threat-model.md) brought up to date; the documents verified against requirements and design. It includes the comparison of benchmarks with the release before ([ADR-0032](0032-measurement-and-allowances.md)), mutation testing, and the long fuzzing runs.
3. **The release report** is a page of the documentation for each release. It holds the review's result for each area, the line on results, the known limitations, and the instructions by which anyone can repeat the verification from the tag (CON-17).
4. **The owner approves, or does not.** Until then nothing is tagged.
5. **The release commit** changes the version and the date in the changelog. The lock file changes with them, in the entries of gefe's own crates and in no other. The gates of a push run on this commit and pass, and its pinned results are those of the candidate. Only then is its tag `X.Y.Z` created and pushed. The next commit gives the repository the following `-dev` version.
6. **A tag is never moved or deleted.** A release with a defect is followed by a fixed one, and the changelog says which release not to use.
7. **A patch release** is cut from a branch that starts at the tag of the release it repairs. It holds that release and the fixes, and nothing else. It is made only when no pinned result has changed, and its review names each fix with the reason why it changes nothing that is computed.
8. **Before the first release**, a policy for reporting vulnerabilities is in the repository (D-11). A release is something that others use, on a registry or not.
9. **The review from outside.** A release on which others rely for governed results needs a review of the governed path by someone outside the project ([Security and Reliability Review](../design/security-review.md#recommendation)). Which release that is, and who reviews, is the owner's decision D-14. The review of the first release that brings governed execution asks it, and so does each release review after it, until it is answered. Until the review from outside has taken place, the README and the notes of every release that brings governed execution say that it has not.

### Routes

| Route | What a user does | Decision |
|---|---|---|
| The repository, at a tag | Builds the commands from source, or names the repository and the tag as a dependency | **The first route.** It needs nothing beyond the tag, which the owner approves with the release. The first-use path of the guide uses it |
| The public package registry | `cargo install` for the commands, a version requirement for the library | **Only on the owner's authorization, asked for by itself.** Publishing cannot be undone: a version can be withdrawn from new use, and never removed or replaced. The architect recommends deciding it at the review of the first release |
| Prebuilt programs | Downloads a file and runs it | **Not scheduled.** It needs a decision on how a program is built, by whom, and how a user checks that it is the released one (threat TH-32). That is an ADR of its own, and an authorization |
| Container images | Pulls an image | **Not scheduled**, for the same reasons, and one more: the base image is a dependency |
| A hosted copy of the book | Reads the documentation in a browser | **Not scheduled.** The book is readable in the repository. Hosting it is a publication, and needs an authorization |

Before a first publication on the registry, all of these hold:

- The names are decided (D-07).
- A policy for reporting vulnerabilities is in the repository (D-11).
- Each crate has its license files and a description, and builds from its package alone.
- The crates that users are not meant to call say so in their first line, and point to `gefe`.
- It is settled how an installed command gets what the tested one has: the locked versions of its dependencies, and the build settings of the repository, overflow checks among them. An installation from the registry does not use the lock file unless it is told to, and whether it uses the settings was not verified ([ADR-0033](0033-ci-and-gates.md)).
- The release was approved.

CI publishes nothing ([ADR-0033](0033-ci-and-gates.md)). A person publishes, after the authorization, with the commands of the documented procedure.

## Options considered

What a patch release may change:

| Option | Assessment |
|---|---|
| Anything that is announced | Cargo updates within the last number without asking. A user's results would change after a routine update, and the announcement is read afterwards, if at all |
| **No result, no format, no public item (chosen)** | One sentence that a user can rely on: the same first two numbers, the same results. The cost: a fix that changes a result needs a minor release, and the planned numbers move |

Which versions may compute again on a result, a job or a bundle:

| Option | Assessment |
|---|---|
| Only the identical version | Nothing rests on a promise. Every fix would leave every result, job and bundle without a program that computes on it: no review of a job after an update, and no corrected program on a receiving side that still holds bundles |
| Every version that reads the format | Results may differ between lines, and a difference would read as a fault or as tampering |
| **The same line (chosen)** | A fix reaches everyone who uses a line. It rests on the rule that a patch release changes nothing that is computed. The rule is checked for the pinned runs, and where it was broken, the first repeat that differs shows it |

A build between releases:

| Option | Assessment |
|---|---|
| The number of the last release | Two different sets of code under one name, and the promise is broken without a word |
| The number of the next release | The same, the other way round |
| **A marked version (chosen)** | A result says what made it. The cost: two changes of the version for each release |

Repeating with a version of another line:

| Option | Assessment |
|---|---|
| Compare the digests anyway | They always differ, because the line is part of the definition. The user reads a failure |
| Compare everything but the line | A third outcome beside "equal" and "different", which needs words that are easily misread as a pass or as a failure |
| **Refuse, and name the two versions (chosen)** | The command checks exactly what is promised. A comparison across lines can be added when there is a need, and it is deferred |

When to publish first:

| Option | Assessment |
|---|---|
| Now, with empty crates, to hold the names | Publishes something that is nothing, and cannot be undone. Not recommended |
| **With the first release (recommended)** | The procedure is exercised while little depends on it, the names are held from then on, and `cargo install` becomes the shortest way to a first result. What is published stays visible for good, and shows a GA foundation only |
| With the second release | The first public version already fits formulas to data. The names stay open for a phase longer |
| Not on the registry | Installation from the repository only. Every user needs the repository's address and a tag |

## Consequences

- The sentence "the same first two numbers, the same results" is checked mechanically for the pinned runs: a patch release is made only when none of them has changed. For every other run it rests on the review of the fixes. A patch release that broke the rule would be found by a repeat that differs, and would be a defect of that release.
- A fix to a math function, to an operator, to a gate or to the order of anything changes what is computed, and so needs a minor release. Such releases can come between phases. The results, jobs and bundles of the line before are then computed again with a release of that line, or not at all.
- A fix that changes nothing computed, such as one in a reader or in a message, reaches the users of a line without a new line. A receiving side can take it and still check the bundles it holds.
- A result file names the line in its definition and the full version in its environment part. The summary shows the full version.
- The version of the workspace is written in one place, and changes twice for each release.
- Users of a `-dev` build get results that name it. A report of a defect that carries such a version cannot be reproduced from the number alone, and has to name its commit.
- A user who moves to a new line cannot use `repeat` on result files of the old one. The message names the line to use. An older line gets no fixes, so its last release is the program for them.
- Readers of earlier format numbers stay in the code, with their tests. That is the price of results and job directories that outlive a version line, and a record can end it for a number. A review and a bundle are read only by a release of their own line.
- Until the registry is authorized, the quick start begins with the repository's address.

## How it could be misread

- **"0.x" as "anything goes".** Results, formats and the API change only in a minor release, and each release says what it changed.
- **"Results: unchanged" as a proof.** It says that the pinned runs are unchanged and that no change is known. The [Testing Strategy](../design/testing.md#the-limits-of-testing) says what that leaves open.
- **A line as a version.** `0.3` names every release from `0.3.0` on. Which build wrote a file is in the file, and the summary shows it.
- **A tag as a publication.** A tag makes a release. Whether gefe is on a registry is a separate matter, and the README says where gefe can be had.
- **A `-dev` version as a release.** It is neither the release before nor the release after. A difference that such a build finds says nothing about a release.
- **A refusal by `repeat` as a failure of reproducibility.** The message says that nothing was compared, and why.

## Open points

- Whether the first publication on the registry comes with the first release: the owner, at that release review.
- Whether tags are signed: the owner's choice. Nothing in gefe relies on it.
- A check of API compatibility between releases: before version 1.0 ([ADR-0033](0033-ci-and-gates.md)).
- A comparison of results across lines: deferred, see [Deferred Functionality](../design/deferred.md).
- What a version line is from version 1.0 on: with that version.
