# Handoff for RFC 002 — Library

**RFC.** [RFC 002, Library](../../accepted/002-library.md), accepted on 2026-12-30. This handoff follows it and has no state of its own: it is written against the RFC as the commit that last changed this folder has it, and where the RFC changes, the RFC is changed first and the handoff is brought into line after it. **The owner gave the word to start on 2026-12-31.** Unit 01 is the check first: no other unit of the milestone starts before it is approved.

**Who builds.** The development team builds each unit, and the architect reviews it, as [ADR-0035](../../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md) has it. Where a unit cannot be built as written, the team asks, and the architect changes the RFC first.

A handoff says how to build and verify what the RFC decided. It decides nothing. Where it disagrees with the RFC, the RFC holds.

**Five points of the RFC were the owner's, and are decided.** The owner decided each on 2026-12-30, as it was proposed ([ADR-0048](../../../docs/src/adr/0048-what-the-checks-do-not-find.md)). The RFC has them under "Decided by the owner", each with what goes with it, and the units are written for the decisions. Two points are still open, under "Open questions": both are the architect's, and neither blocks a unit.

## What to read first

1. [RFC 002](../../accepted/002-library.md), all of it. It is the program design of this milestone. Its section "What the units are told beyond the tables" holds what a builder would otherwise have to ask. Its last subsection, "What a second read at the acceptance changed", names what changed after the RFC was accepted. The development team read that too, and found nothing that stops a unit.
2. [Execution](../../../docs/src/design/execution.md), section "Drivers": the loop in its eight steps, what a driver guarantees, and the outcome. The RFC says under "What this RFC adds to the design pages" where it is more exact than that page, in the points A1 to A12.
3. [ADR-0047](../../../docs/src/adr/0047-the-check-sample.md), [ADR-0037](../../../docs/src/adr/0037-evaluator-checks-and-isolation.md) and [ADR-0048](../../../docs/src/adr/0048-what-the-checks-do-not-find.md): the two checks of an evaluator, the sample, what an outcome counts, and the list of what the checks do not find, with its one line more.
4. The [Core Model](../../../docs/src/design/core-model.md), as it stands after ADR-0047, and [Representations](../../../docs/src/design/representations.md), section "GA".
5. The [Safety Design](../../../docs/src/design/safety.md) and the [Threat Model](../../../docs/src/design/threat-model.md), for threads, panics and the floating-point environment. The [Testing Strategy](../../../docs/src/design/testing.md).
6. The [Implementation Plan](../../../docs/src/project/implementation-plan.md): "What holds for every milestone", and "M2 Library" with its nineteen criteria. The text of a criterion there is the text that counts.
7. The records that the RFC names under "Requirements and constraints". Read first: [ADR-0015](../../../docs/src/adr/0015-parallel-evaluation.md) on threads, [ADR-0022](../../../docs/src/adr/0022-limits.md) on limits, [ADR-0029](../../../docs/src/adr/0029-code-policies.md) on the code policies, [ADR-0033](../../../docs/src/adr/0033-ci-and-gates.md) on the gates, and [ADR-0035](../../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md) on units, review requests and reviews.
8. [RFC 001](../../done/001-kernel.md), for what this milestone keeps of the first: "Tests, and how they are traced"; under "The workspace", "Where a lint is silenced" and what code of tests may do; "Tools and gates"; and "CI", for the marks of the interpreter's jobs and the yardstick.
9. The forms: [a unit](../../templates/unit.md), [a review request](../../templates/review-request.md), [a review](../../templates/review.md).
10. The [tools of the documentation](../../../docs/tools/README.md): which pages are generated, and how.
11. The page for contributors, [Development](../../../docs/src/project/development.md), with the gate before a push and the rules for heavy runs.
12. The list "What the reviews found so far" in the [handoff of RFC 001](../001-kernel/README.md#what-the-reviews-found-so-far): what the reviews of the first milestone found most often, so that a builder can look for it first.

## What holds for every unit

A unit refers to these parts with "As in the README", and names only what it adds.

- **What must not change:**
  - The design and the plan: everything under `docs/src/adr/`, `docs/src/design/` and `docs/src/project/`, but for the pages that a unit names; `docs/tools/`; `rfcs/`; `ROADMAP.md`. They are the architect's. The design pages were brought into line with the points A1 to A12 of the RFC by the architect, in the change that accepted the RFC.
  - The two generated pages are the exception: `docs/src/project/traceability.md` and `docs/src/project/traced-tests.md` change with the tests. They are never edited by hand. Run `python3 docs/tools/generate.py .` after a change to a traced test, and commit what it wrote in the same commit.
  - A public item, a limit, an error, an order of draws or an acceptance criterion otherwise than the RFC has it. Of the API of `gefe-core` and `gefe-engine` nothing changes but the three points of [ADR-0047](../../../docs/src/adr/0047-the-check-sample.md) and the two things of `gefe-core` that the RFC names beside them under "Changes of the kernel", fault counts that can be added and what `Debug` shows of an error, all of which unit 03 builds. One thing of `gefe-ga` that the first milestone built changes its form, how a space takes its bounds, which unit 04 builds, with what `Debug` shows of `SpaceError`.
  - Anything under `tools/` or under `.github/`, the lints of the workspace, `clippy.toml`, `deny.toml`, and `.cargo/mutants.toml`, but for the four changes of the RFC's table "Tools and gates": G1 and G2 in unit 02, G3 in unit 10, G4 in unit 12. Each of those is reviewed before it reaches the main branch. Unit 01 adds its measurements to the package of benchmarks, which the gate `bench` runs as it is. Where another unit finds that it has to change one of these files, it stops that part and asks: such a change is reviewed first in the same way, and the review request says so.
  - No source that the tool of mutation testing mutates holds the word `mutants`: the gate refuses it. A mutant for which no test is asked is named in `.cargo/mutants.toml`, with its reason, by unit 12.
  - A pinned file. The eight files of the first milestone under `joint-tests/pinned/` are changed by no unit: no stream of a search is drawn from another key than before. A new pinned file is not changed once the architect has reviewed it.
- **Prohibited shortcuts:**
  - No `unsafe`, no build script, no procedural macro, no Cargo feature, and no dependency that the unit does not name. No crate has a third-party dependency at run time.
  - No `#[allow]`. An `#[expect]` with its reason, on the smallest item that needs it, only at a place that the RFC names. It names one, under "What the units are told beyond the tables": the private module of the clock under `run`, with the reason of [ADR-0029](../../../docs/src/adr/0029-code-policies.md), which unit 06 builds. A further place is a question to the architect. **A type comes with the unit that first uses it** (RFC, "Units of work"): the lint gate refuses a private field that nothing reads and a private function that nothing calls, and no unit writes an `#[expect]` for code that a later unit will use. Where a unit finds that it cannot build an item without one, the item belongs to a later unit, and the unit asks. The review request lists each `#[expect]` that its unit added. A lint that seems wrong is a question to the architect.
  - No test is removed, ignored, narrowed or given a wider tolerance to make a gate pass. No expected value is changed to what the code returns: an expected value names its reference, or is labeled as pinned.
  - No method of the forbidden list of `clippy.toml` in another spelling. A minimum, a maximum and a comparison of floats are written out, each with the comment that says why it is exact.
  - In the four crates of the core layer: no code that is chosen by platform, none that needs the standard library, and none that reads a clock, a variable of the environment, or a thread. The gate `nostd` builds them for a target without it.
  - In `gefe`, which may use the standard library: a thread is started through the builder of the standard library, with the stack size that gefe sets, and never by a call that panics when the system refuses. The monotonic clock is read in one place. No code reads a variable of the environment or the wall clock. Where a unit finds that `gefe` needs code that is chosen by platform, it stops and asks.
  - No value that looks right in a branch that cannot be reached. Inside a search that branch returns `BrokenInvariant`. Elsewhere the types are cut so that the branch does not exist.
  - Nothing is caught and turned into something else. A panic in code of a caller passes through, in sequence and on threads: it becomes neither an error nor an outcome.
  - Nothing is left for later without a word: no `todo`, no stub that returns a default, no public item without its documentation. What a unit cannot finish is in its review request under "Unresolved issues".
- **Modules and boundaries:**
  - The crates are five: `gefe-math`, `gefe-core`, `gefe-engine` and `gefe-ga` of the core layer, and `gefe`, the first crate of the run layer, in `crates/gefe/`. The modules of `gefe` are those of the RFC's table "Crates and modules". A further private module, where two of the named ones need the same thing, is named in the review request.
  - `gefe` depends on the four crates, each by exact version and by path, and on nothing else at run time. No crate of the core layer depends on `gefe`. A manifest names a dependency only from the unit whose code first uses it: the gates report a dependency that nothing uses.
  - Every public item is exported from the root of its crate. `gefe` is the one crate that exports an item of another, under the name that the item has there, and it adds no second name for any.
  - `gefe-engine` and `gefe-ga` do not depend on each other, also not for tests or examples. Tests that need both without `gefe` are in `joint-tests`. Nothing depends on `joint-tests` or on `benches`.
  - Tests live beside the code: `src/foo.rs` with `src/foo/tests.rs` (CON-03).
- **Compatibility:** Nothing is released, so nothing changes for a user, and every package keeps `publish = false`. What this milestone fixes for every later one, from release 0.1.0 on: the draws of every operator, the presets, the rule of the sample, and the values of the limits. They are built exactly as the RFC defines them. Before that release, the traits `Search` and `Evaluate` change as ADR-0047 has it, and one signature of the first milestone changes: a real space takes its bounds as a range. Who evaluates what on threads is no part of that promise: it changes no result. The minimum Rust version stays 1.89: a unit that would need a later one stops and asks.
- **Security:** The table of threats of the RFC, under "Security and operation", says what M2 builds against each, and what fails closed. The repository is public: no host name, account name, home directory, address or secret reaches a committed file, also not inside the output of a command that a page quotes.
- **Tests:**
  - A test names what it shows, in a line directly above it: `// trace: ENG-16 INV-08 TH-29`. The rules for these lines are those of RFC 001, under "Tests, and how they are traced", and the generator of the documentation holds them: it fails on a name that does not exist, on a line above a helper, above a test that is ignored or that a flag can leave out (a test that the interpreter alone leaves out, by `#[cfg_attr(miri, ignore)]`, keeps its line), or with an empty line below it. A limit is named by its trace name in the RFC's table "Limits", as `LIM-threads`. A fail-closed row is named by a requirement row of its line in the table "Fail closed" of the [Safety Design](../../../docs/src/design/safety.md#fail-closed). Where a unit writes a test "(`// trace: …`)", those names are owed. Further names that fit are welcome. This is how rules E3 and E10 of the milestone are met, unit by unit.
  - From unit 02 on, the gate `miri` runs the tests of `gefe` beside those of the four crates, and not the examples of its documentation. It names the time of its run and of its longest test in its last line, and with `--ci`, as a job of `long.yml` calls it, it fails where one passes its mark: 90 minutes for a run of the gate for one target, and 30 for one test. The threads of this milestone are the first that the interpreter runs. A test that is too long for the interpreter, as a test on more than two threads, a property test or a stress test can be, is made smaller there by a stated number. Where that cannot be done, it is marked with `#[cfg_attr(miri, ignore)]`. The review request names each test that was made smaller there or left out. No mark and no limit is raised to make room.
  - The review request of a unit that adds tests names three times from its run of `long.yml`, for each of the two jobs of the interpreter: that of the job, that of its longest test, and that of the yardstick, as the page for contributors has it. The gate compares a time as the machine took it: the reading at the pace of the slowest machine that was seen stays with the review.
  - No test waits for a time, and none reads the clock of the system: the guard for heavy runs pauses a run, and a pause must make no test pass and none fail. A test of `gefe` that needs time drives the run on a clock of its own, and a test with threads orders them by what they share, and not by sleeping.
  - Each crate has one test that holds `Send` and `Sync` for each of its public types, in `tests/public_types.rs`. A unit adds its types to it.
  - Property tests run from a fixed seed, one for each test, through the one configuration that every package holds as the same text, `src/property_config.rs`. No file of earlier failures is kept.
  - Each generator of a property test has a test of its own that counts what it produces, and fails when a class is missing (rule E4).
  - What must not compile is shown by an example of the documentation that is marked so, beside a twin that compiles and differs from it in one line.
  - A defect that a test finds becomes a regression test, named after it, before it is fixed.
- **Documentation** (DOC-01, DOC-02)**:** Every public item is documented. The documentation of a function that can refuse says what is refused and what to do. The documentation of a part that draws states the order and the number of its draws. The changelog gets a line for what the unit adds, under "Unreleased".
- **Commits:** Each commit names its unit in its message, as `002/NN`. No commit message holds one of the service's words for skipping a run.
- **Gates:** `python3 tools/gate.py prepush` passes for every commit that is pushed.
- **Heavy runs:** A stress run, the benchmarks, mutation testing and the tests under the interpreter are heavy runs on a developer's machine: one at a time, and with the duration and the peak temperature in the review request. The gates `stress`, `bench` and `mutants` call the guard by themselves and are started plainly. The gate `miri` is started through the guard as a whole: `python3 tools/heavy.py -- python3 tools/gate.py miri`. The gate `mutants` builds in a folder of its own, and a second call of it in the same working copy is refused while the first is at work.
- **Platforms:** A criterion that names every platform is shown by the run of `push.yml` on the commit that the request names, on Linux, macOS and Windows. Machines for macOS are scarce on the service: few pushes, and none in a burst. The units reach the main branch one at a time.
- **Required evidence:** For each check, the command as it was run and its output. For a gate, its last line is enough where it passed: it names the gate, the result, the commit and the compiler. Where a gate failed on the way, the request says so, with what was changed. A check that was not run is listed as not run, with the reason. Nothing is reported as passed that was not executed on the commit that the request names (rule E11).
- **Records:** A page that records a measurement or a run names the commit that it was taken on, and that is a commit which the main branch holds once the unit is there: the newest commit with code of the unit, with the page in a commit after it. Where the commits of a unit are made anew, their names change, and the record is taken anew.
- **Lines changed on purpose:** Before a review is asked, the builder changes the code of the unit in one place at a time, a comparison, a bound, a count, an order of draws or an order of checks, and sees that a test fails; then the change is undone. A change that no test notices is a missing test, or a line that does nothing. The request says how many were tried, and names each that no test noticed.
- **Form of the review request:** The template [`rfcs/templates/review-request.md`](../../templates/review-request.md). One request for each unit. It is not changed after it is handed over: a further round is a new request, which names the one before. Requests and reviews are exchanged outside the repository, in the place that the owner names before the work starts.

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

Go on with what does not depend on the answer. Each unit lists, under "Known risks", the points at which the RFC leaves a builder without an answer: they are questions to the architect, and no builder fills one in.

A value that the RFC calls provisional is built with as it stands: the stack size of a worker, the ceilings, the fixed number of the second check, the presets, and the arrangement by which the sample is evaluated on threads. The architect decides each on the measurements of units 01 and 10.

## Units

In their order. **A unit is started when the table below has each unit that it depends on as on the main branch, and from the newest commit of that branch.** No two units are built side by side. Unit 04 follows unit 03: both change code of the first milestone that the joint tests and the benchmarks call, and one after the other they do not meet in a file. **Unit 01 is the check first** (rule 13 of the plan, E13 of the milestone): no other unit starts before it is approved. Its review request holds the records that were read, the code that tried them, and each difference that was found, or the statement that none was. A difference that it finds changes the record through an ADR, and the RFC after it, before the unit that builds the point starts. The architect fills in the outcome at once after the review of each unit, with any condition.

| Unit | File | Depends on | Outcome of the review |
|---|---|---|---|
| 002/01 The check first | [01-check-first.md](01-check-first.md) | — | Approved on 2026-12-31, on `5ec275a`, in one round. No point of the design was found that cannot be built as written. The RFC has what the unit found, under "What the check first found": each handle is joined; a worker catches a panic at the evaluation; the request that a system refuses; the arrangement of the table stays. One change beyond the unit, a watch in the harness of the benchmarks, was accepted |
| 002/02 The gates | [02-gates.md](02-gates.md) | 01 | Approved on 2027-01-01, on `b40b64b`, in two rounds. The second round added what the unit as it was first written had left out: the check of the built tree asks for the tree of `gefe`. In the run of the long gates on `c4ee0f9`, whose scripts of the gates and whose workflows are those of `b40b64b`, the run of the interpreter took 38.0 minutes for the big-endian target and 24.9 for the 32-bit one, and the longest test 692 and 408 seconds. Read at the pace of the slowest machine that was seen, a job takes 59 and 58 minutes against the mark of 90, and the longest test 18 and 16 minutes against the mark of 30. The fifth debt of the first milestone is resolved with it. **Found by the review, and owed:** the reader of the trace lines counts a test twice where a method has a line of its own inside a class that has one. No test is counted twice today. Until the reader refuses such a line or counts once, a line stands above a class or above its methods, and not above both |
| 002/03 The kernel | [03-kernel.md](03-kernel.md) | 02 | Approved on 2027-01-02, on `c0e4ad4`, in two rounds. The second round added two things that the unit as it was first written had not asked for: the known answers of the generator hold the first draw of the seventh purpose, and the seed is rule 9 of the protocol in the documentation of `Search`. The number of the known answer was computed twice from the definition in the Core Model, by the development team and by the review, each without the other's and without the crate or its reference, and the two agree. No pinned run changed: 8 passed on each target of the interpreter, on `bc6f96f`, and the second round changed one line of a test, a comment and documentation. At the pace of the slowest machine that was seen, a job of the interpreter takes 56 and 60 minutes against the mark of 90, and the longest test 15 and 18 minutes against the mark of 30. The unit came to the main branch by a merge, because the main branch had moved by one commit that changes no code |
| 002/04 `gefe-ga` | [04-ga.md](04-ga.md) | 03 | — |
| 002/05 `gefe`: the types | [05-types.md](05-types.md) | 03, 04 | — |
| 002/06 `gefe`: the driver `run` | [06-run.md](06-run.md) | 05 | — |
| 002/07 `gefe`: `run_parallel` | [07-run-parallel.md](07-run-parallel.md) | 06 | — |
| 002/08 `gefe`: the builder | [08-builder.md](08-builder.md) | 07 | — |
| 002/09 Joint tests | [09-joint-tests.md](09-joint-tests.md) | 08 | — |
| 002/10 Measurements and limits | [10-measurements.md](10-measurements.md) | 09 | — |
| 002/11 The guide | [11-guide.md](11-guide.md) | 10 | — |
| 002/12 Mutation testing | [12-mutation-testing.md](12-mutation-testing.md) | 11 | — |

Units 02, 10 and 12 change things that are reviewed before they reach the main branch, and so do the change of `Purpose` in unit 03 and the pinned files of unit 09. The review request of each names a commit that the main branch does not hold yet.

The four debts that the outcome of the first milestone gives to this one are in units 02, 06, 09 and 10: the fifth, the first, the second and the third of its list.

## What the architect does beside the units

- Accepted the RFC on 2026-12-30, when the development team had read it twice, its questions were answered, and no open question blocked a unit, and brought the design pages into line with its points A1 to A12 in the same change.
- Keeps the generator of the documentation, which reads the trace lines and fills the test column of the matrix and the page of traced tests. Where it misreads a test that is written as the rules have it, that is the architect's to correct: report it, and do not bend the test.
- Reviews each unit, runs the gates for it, and records the outcome in the table above.
- Decides the provisional values on the measurements of units 01 and 10, and the request that a system refuses on the proposal of unit 01. Decided on 2026-12-31, with the review of unit 01: the request, and the arrangement of the second evaluations. The values wait for unit 10.
- Writes the outcome of the milestone into the RFC when every unit is approved. The release 0.1.0, its review and the policy for reporting vulnerabilities are no part of this handoff.
