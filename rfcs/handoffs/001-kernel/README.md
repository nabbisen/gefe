# Handoff for RFC 001 — Kernel

**RFC.** [RFC 001, Kernel](../../accepted/001-kernel.md), accepted on 2026-12-15.

**Who builds.** By the owner's decision of 2026-12-15, the architect builds the units of this handoff in the place of the development team, for as long as the owner does not hand the work on ([ADR-0041](../../../docs/src/adr/0041-architect-builds-the-foundation.md)). The handoff holds for whoever builds a unit. Three things differ where the builder is the architect:

- **The review.** The one who builds does not review. A second reviewer who did not build the unit reads it, with the unit, the RFC and the code, and not the builder's account. The owner gets the review request of each unit and can review any of them. The outcome below names who built a unit, who read it, and the number of findings.
- **A question on the design.** The builder does not ask the architect in writing. The RFC is changed first, in a commit of its own that says why, and then the code. A point that is the owner's goes to the owner.
- **Hosted CI.** The owner authorized the use of the service on 2026-12-15. Unit 02 is built after unit 01.

A handoff says how to build and verify what the RFC decided. It decides nothing. Where it disagrees with the RFC, the RFC holds.

## What to read first

1. [RFC 001](../../accepted/001-kernel.md), all of it. It is the program design of this milestone.
2. The [Core Model](../../../docs/src/design/core-model.md), all of it. It is the design of `gefe-core` and `gefe-engine`, and it is binding as it stands.
3. [Representations](../../../docs/src/design/representations.md), the sections "GA" and "Numbers".
4. The [Testing Strategy](../../../docs/src/design/testing.md).
5. The [Implementation Plan](../../../docs/src/project/implementation-plan.md): "What holds for every milestone", and "M1 Kernel" with its thirteen criteria. The text of a criterion there is the text that counts.
6. The records that the RFC names under "Requirements and constraints". Read first: [ADR-0029](../../../docs/src/adr/0029-code-policies.md) on the code policies, [ADR-0033](../../../docs/src/adr/0033-ci-and-gates.md) on the gates, and [ADR-0035](../../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md) on units, review requests and reviews.
7. The forms: [a unit](../../templates/unit.md), [a review request](../../templates/review-request.md), [a review](../../templates/review.md).
8. The [tools of the documentation](../../../docs/tools/README.md): which pages are generated, and how.
9. From unit 02 on: the page for contributors that unit 01 writes, `docs/src/project/development.md`, with the gate before a push.

## What holds for every unit

A unit refers to these parts with "As in the README", and names only what it adds.

- **What must not change:**
  - The design and the plan: everything under `docs/src/adr/`, `docs/src/design/` and `docs/src/project/`, but for the pages that a unit names; `docs/tools/`; `rfcs/`; `ROADMAP.md`. They are the architect's.
  - The two generated pages are the exception, from unit 01 on: `docs/src/project/traceability.md` and `docs/src/project/traced-tests.md` change with the tests. They are never edited by hand. Run `python3 docs/tools/generate.py .` after a change to a traced test, and commit what it wrote in the same commit.
  - A public item, a limit, an error, an order of draws or an acceptance criterion otherwise than the RFC has it.
  - After unit 01 is approved: anything under `tools/`, the lints of the workspace, `clippy.toml` and `deny.toml`. After unit 02 is approved: anything under `.github/`. Unit 10 adds the schedule of the weekly workflow, and nothing else there; under `tools/` it adds the event of a schedule to the list of the check of the workflows, with its self-tests, and nothing else. Where a unit finds that it has to change one of them, it stops that part and asks. Such a change is reviewed before it reaches the main branch.
  - A pinned file, once the architect has reviewed it.
- **Prohibited shortcuts:**
  - No `unsafe`, no build script, no procedural macro, no Cargo feature, and no dependency that the unit does not name.
  - No `#[allow]`. An `#[expect]` with its reason only at a place that the RFC names under "Where a lint is silenced", or that the architect has answered in writing. The review request lists each. A lint that seems wrong is a question to the architect.
  - No test is removed, ignored, narrowed or given a wider tolerance to make a gate pass. No expected value is changed to what the code returns: an expected value names its reference, or is labeled as pinned.
  - No method of the forbidden list in another spelling. A minimum, a maximum and a comparison of floats are written out, each with the comment that says why it is exact.
  - No code that is chosen by platform in the four crates, and none that reads a clock, a variable of the environment, or a thread.
  - No value that looks right in a branch that cannot be reached. Inside a search that branch returns `BrokenInvariant`. Elsewhere the types are cut so that the branch does not exist.
  - Nothing is caught and turned into something else: a panic in code of a caller passes through.
  - Nothing is left for later without a word: no `todo`, no stub that returns a default, no public item without its documentation. What a unit cannot finish is in its review request under "Unresolved issues".
- **Modules and boundaries:**
  - The crates, their dependencies and their modules are those of the table "Crates and modules" of the RFC. A further private module, where two of the named ones need the same thing, is named in the review request. Every public item is exported from the root of its crate, and from that crate only: no crate exports an item of another a second time.
  - `gefe-engine` and `gefe-ga` do not depend on each other, also not for tests or examples. What needs both is in `joint-tests`.
  - Tests live beside the code: `src/foo.rs` with `src/foo/tests.rs` (CON-03).
- **Compatibility:** Nothing is released, so nothing changes for a user. What this milestone fixes for every later one: the generator, the derivation of keys, each sampling routine, and the order in which each part draws. They are built exactly as the tables define them.
- **Security:** The table of threats of the RFC, under "Security and operation", says what M1 builds against each. The repository is public: no host name, account name, home directory, address or secret reaches a committed file, also not inside the output of a command that a page quotes.
- **Tests:**
  - A test names what it shows, in a line directly above it: `// trace: ENG-09 INV-05 TH-24 LIM-population`. The rules for these lines are in the RFC, under "Tests, and how they are traced". The generator of the documentation reads them, and fails on a line that is wrong: a name that does not exist, a line above a helper, above a test that is ignored or that a flag can leave out, or with an empty line below it. Where a unit writes a test "(`// trace: …`)", those names are owed. Further names that fit are welcome.
  - A test that is too long for the interpreter is made smaller there by a stated number. Where that cannot be done, it is marked with `#[cfg_attr(miri, ignore)]`, and the review request names it.
  - Each crate has one test that holds `Send` and `Sync` for each of its public types. A unit adds its types to it.
  - Property tests run from a fixed seed, one for each test, through the one configuration that every package holds as the same text. No file of earlier failures is kept.
  - Each generator of a property test has a test of its own that counts what it produces, and fails when a class is missing.
  - A defect that a test finds becomes a regression test, named after it, before it is fixed.
- **Documentation** (DOC-01, DOC-02)**:** Every public item is documented. The documentation of a function that can refuse says what is refused and what to do. The changelog gets a line for what the unit adds, under "Unreleased".
- **Commits:** Each commit names its unit in its message, as `001/NN`.
- **Gates:** `tools/gate.py prepush` passes for every commit that is pushed. Unit 01 builds it. Until then the gates of the documentation hold: the generated pages are up to date, the checks pass, and the book builds.
- **Heavy runs:** A stress run, the benchmarks and mutation testing go through `tools/heavy.py` on a developer's machine: one at a time, and with the duration and the peak temperature in the review request.
- **Platforms:** A criterion that names every platform is shown on Linux when its unit is reviewed, and on the three platforms from the moment unit 02 is approved. No unit after 03 is approved before that.
- **Required evidence:** For each check, the command as it was run and its output. For a gate, its last line is enough where it passed: it names the gate, the result, the commit and the compiler. Where a gate failed on the way, the request says so, with what was changed. A check that was not run is listed as not run, with the reason. Nothing is reported as passed that was not executed on the commit that the request names.
- **Form of the review request:** The template [`rfcs/templates/review-request.md`](../../templates/review-request.md). One request for each unit. It is not changed after it is handed over. Requests and reviews are exchanged outside the repository, in the place that the owner names before the work starts.

## When to stop and ask

Stop that part of the work, and ask the architect in writing, when:

- a requirement is unclear, or contradicts another;
- the design cannot be built as written;
- a public item would change that the unit does not name;
- there is a concern about security;
- data or compatibility could be lost;
- the change grows far beyond the unit;
- a required test cannot be run;
- a defect elsewhere blocks the work;
- several reasonable ways differ in design;
- a cost or a risk is much higher than expected.

Go on with what does not depend on the answer.

## Units

In their order, one at a time. One unit may be passed: unit 02 waited for the owner's authorization of the service, which was given on 2026-12-15, and unit 03 may be worked on and reviewed before unit 02 is done. No unit after 03 is approved before unit 02 is. M1 builds no format and no crate of the run or review layer, so it has no check that comes first. The architect fills in the outcome at once after the review of each unit, with any condition.

| Unit | File | Depends on | Reviewed before the main branch | Outcome of the review |
|---|---|---|---|---|
| 001/01 The workspace and the gates | [01-workspace.md](01-workspace.md) | — | Yes | **On the main branch since 2026-12-16.** Built by the architect. Read by second reviewers who did not build it, in eight rounds, each of the later ones on what the round before had changed. Findings: 14, 13 and 11 in the first three rounds. The later rounds are counted by their corrections, 25, 28, 21, 12 and 8, each of which was undone in turn and failed a self-test. Every finding was taken up or answered in the review request, and the reader of the last round confirmed its corrections. **Conditions:** nothing was run on macOS or Windows, which unit 02 does; the lists of the check of the workflows are provisional until unit 02 cuts them. The owner has the review request and can reopen the unit |
| 001/02 CI | [02-ci.md](02-ci.md) | 01, and the owner's authorization of the service (given 2026-12-15) | Yes | **On the main branch since 2026-12-16.** Built by the architect. Read by a second reviewer who did not build it, in three rounds. The first had 13 findings, and its verdict was that the unit was not ready: a cache of built files could have let a job report the build of another commit, the check accepted workflows that the design does not have, and its self-tests read the text of the files. The second found every earlier example refused by the check or failed by a self-test, and seven further points, two of them false sentences. The third confirmed the take-up of those and left four small points. Two were taken up after it and were not read again: what shows them is that the change which each answers fails a self-test. The other two are choices, and the review request names them. 57 changes were tried one at a time, 36 that widen the check and 21 that bend a workflow away from the design, and each fails a self-test. Shown on the service: the 16 jobs of `push.yml` passed on Linux, macOS and Windows on the commit that was merged, and again on the main branch; `weekly.yml` was started by hand on the main branch, and its jobs passed but for `stress`, which fails until unit 10 brings its program; four commits that were broken on purpose each failed at their gate, on each platform where a machine was had, and nowhere else. **Conditions:** no run by a pull request exists; machines for macOS are scarce on the service, and a push waited for them between 12 and 22 minutes that day; no workflow keeps a cache and the schedule comes with unit 10, which are two changes of RFC 001 that the owner can overrule. The owner has the review request and can reopen the unit |
| 001/03 `gefe-math` | [03-math.md](03-math.md) | 01 | No | **On the main branch since 2026-12-16.** Built by the architect. Read twice by second reviewers who did not build it. Both found the carried code the same as its origin, and found tests that did not hold it there: faults that were put into the code passed. After the first read, 43 such faults each fail a test. After the second, 43 of 45 do, and the two that pass are the two that the texts name as not seen. The corrections of the second read were not read a third time: what shows them is that fault run, and that each of the ten corrections of the checks fails a self-test where it is undone. **Condition:** nothing was run on macOS or Windows, which unit 02 does. The owner has the review request and can reopen the unit |
| 001/04 Random streams | [04-random-streams.md](04-random-streams.md) | 03 | Yes | **On the main branch since 2026-12-16.** Built by the architect. Read twice by second reviewers who did not build it, and the corrections of the second read were confirmed by their reader. The first read had 10 findings and no defect in the generator or in a routine. Two of them changed the design: a seed and a digest shared one space of keys, and a purpose was a plain number (ADR-0043). The second read had 11 findings: among them, nothing held what the types refuse, and seven faults passed there. The confirmation found ten of the eleven corrections done and one half done, which was then completed. Faults put into the code and into the generators of the tests, one at a time: after the first read 80 of 82 fail a test, and the two that pass narrow a generator whose values another of its arms also draws; the 29 after the second read all fail. Shown on the service, on the commit that was merged: the 16 jobs of `push.yml` pass on Linux, macOS and Windows, with the tests of the unit on each. **Condition:** the last commit, which changes examples of the documentation and one comment, was read by the builder alone: each of its eleven refusals was undone in turn and failed its example. The owner has the review request and can reopen the unit |
| 001/05 The vocabulary of a search | [05-vocabulary.md](05-vocabulary.md) | 04 | No | **On the main branch since 2026-12-16.** Built by the architect. Read by a second reviewer who did not build it. The read found no defect in what the code does, and had 22 findings: 5 to fix and 17 small. Three things that the unit said are held were held by no test, the objectives of a view were whatever a call was given, and a fitness of no values ranked as the best individual. Each finding is taken up or answered. One changed the design: a ranking remembers the directions that it was sorted under, so no later call states objectives a second time. Faults put into the code, one at a time: the 31 after the read all fail a test or do not compile. Shown on the service, on the commit that was merged: the 16 jobs of `push.yml` pass on Linux, macOS and Windows, with the tests of the unit on each. The round that took up the findings was confirmed by a second reviewer after the merge: nothing blocks, 20 of the 22 findings are closed and 2 closed in part, as the builder had said, and 8 new points, 1 to fix and 7 small. The one to fix is a sentence of the design that the report of unit 06 makes true; the seven small ones are taken up in two commits that reached the main branch with unit 06, and five faults for them each fail a test. **Conditions:** those two commits were read by the builder, and then by the reader of unit 07, who found nothing wrong in them. The gate `miri` passes for the big-endian target and fails for the 32-bit one, by a limit of the interpreter and not by a fault that it found: the tests of the crate in one process use up the addresses of a 32-bit process. The gate is changed to run each test in a process of its own, as a change of its own that is reviewed before the main branch; until then the 32-bit run is shown by hand. The owner has the review request and can reopen the unit |
| 001/06 The protocol and the report | [06-protocol.md](06-protocol.md) | 05 | No | **On the main branch since 2026-12-19.** Built by the architect. Read three times by second reviewers who did not build it: the unit, its rework, and the third round. No read found a defect in what the code computes, or a search that keeps the rules and is refused. The first read had 14 findings, 3 to fix: checks that were held only in a weaker form, generators without a count, and reports that the builders accepted although they contradict themselves. The second had 14 new points, 3 to fix, and changed the design: a report holds the champion to the best valid candidate of the batches, with eleven checks in the place of thirteen, and a run whose search has no further generation ends with a stop reason of its own, `search_ended` (ADR-0044, which adds a seventh to a closed list). The third had 9 new points, 1 to fix: the new stop reason had not reached the pages of a job. Each finding is taken up or answered. Faults put into the code, one at a time: 137 of 140 fail a test, and the three that pass change nothing that can be seen; 9 more for the last round each fail a test or do not compile. Shown on the service, on the commit that was merged: the 16 jobs of `push.yml` pass on Linux, macOS and Windows. **Conditions:** the last round, which changes design pages, documentation and tests and no line that runs, was read by the builder, and then by the reader of unit 07, who confirmed that and noted that it adds a point and two consequences to ADR-0044 after that record was accepted on the same branch; nothing was released between. No run under the interpreter was made on this unit: the gate `miri` waits for the change that unit 05 names. The owner has the review request and can reopen the unit: the seventh stop reason, the checks of the champion, and the rule that every individual of a search is a candidate of one of its batches are decisions that were made after the RFC was accepted |
| 001/07 `gefe-engine` | [07-engine.md](07-engine.md) | 06 | No | — |
| 001/08 `gefe-ga` | [08-ga.md](08-ga.md) | 05 | No | — |
| 001/09 Joint tests | [09-joint-tests.md](09-joint-tests.md) | 07, 08 | The pinned files | — |
| 001/10 Measurements and limits | [10-measurements.md](10-measurements.md) | 09 | The schedule of the weekly workflow | — |
| 001/11 Mutation testing | [11-mutation-testing.md](11-mutation-testing.md) | 10 | No | — |

A unit that is reviewed before the main branch names, in its review request, a commit that the main branch does not hold yet.

## What the architect does beside the units

- Keeps the generator of the documentation, which reads the trace lines and fills the test column of the matrix and the page of traced tests. Where it misreads a test that is written as the RFC has it, that is the architect's to correct: report it, and do not bend the test.
- Drafts the contribution policy of the repository for the owner's approval (decision D-11). It is no unit.
- Reviews each unit, runs the gates for it, and records the outcome in the table above.
- Writes the outcome of the milestone into the RFC when every unit is approved.
