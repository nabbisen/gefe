# Unit 002/02 — The gates

## Purpose

Two changes of the gates, before any unit adds a test that the interpreter runs. The marks of the interpreter's jobs become numbers that fail a job, and the crate `gefe` enters the checks and the gates as an empty library. Afterwards a job or a test of the interpreter that passes its mark fails, and every later unit builds in a crate that the dependency rules, the interpreter and mutation testing already know.

## Background

The outcome of the first milestone left this as its fifth debt: the two marks of the interpreter's jobs, 90 minutes for a job and 30 for a test, are sentences, nothing fails when one is passed, and the last line of the gate `miri` names neither its time nor its longest test. On the slowest machine that was seen a job takes about an hour. The threads of this milestone are the first that the interpreter runs.

What exists:

- `tools/gate.py`: the list `CORE_CRATES`, on which `nostd`, `miri` and `mutants` run and which the gate before a push reads; the gate `miri`, with `MIRI_TEST_SECONDS`, the hour after which one test is ended; the last line of every gate. Its self-tests are in `tools/test_gate.py`.
- `tools/checks/dependency_rules.py`: the tables `CORE_LAYER`, `HELPERS` and `ADMITTED`. A package that no table names is a problem, and so is a package that a table names and the workspace does not have. Its self-tests are in `tools/checks/test_dependency_rules.py`, with the stand-in workspace of `tools/checks/fixtures.py`.
- `tools/checks/built_tree.py`: asks Cargo for the built tree of each crate of `CORE_LAYER`, outside tests, and refuses a package that the workspace does not have. Its self-tests are in `tools/checks/test_built_tree.py`.
- `.github/workflows/long.yml`: the job `miri`, once for each target, with a time limit of 180 minutes. `tools/checks/workflows.py` holds what a workflow may contain, with its self-tests in `tools/checks/test_workflows.py`.
- `docs/src/project/development.md`: the table of the gates and the paragraphs on the jobs of the interpreter.

## RFC and requirements

- RFC 002, section "Tools and gates": the rows G1 and G2, and the sentence below the table. "Crates and modules", its first paragraph, for what the crate is. RFC 001, "CI", for the marks as they stand.
- Rule E2 of the milestone, and the fifth debt of the first milestone.
- Requirement rows: ARC-11, and of the rows that are met again for what the milestone builds: ARC-04, QLT-09.
- Records: [ADR-0002](../../../docs/src/adr/0002-workspace-layout.md), [ADR-0018](../../../docs/src/adr/0018-dependencies-and-features.md), [ADR-0029](../../../docs/src/adr/0029-code-policies.md), [ADR-0033](../../../docs/src/adr/0033-ci-and-gates.md), [ADR-0046](../../../docs/src/adr/0046-what-starts-a-gate.md).

## What changes

New: `crates/gefe/Cargo.toml` and `crates/gefe/src/lib.rs`, an empty library with its documentation.

Changed: the manifest of the workspace, by the member; `Cargo.lock`; `tools/gate.py` and `tools/test_gate.py`; `tools/checks/dependency_rules.py`, `tools/checks/test_dependency_rules.py` and `tools/checks/fixtures.py`; `tools/checks/built_tree.py` and `tools/checks/test_built_tree.py`; `.github/workflows/long.yml`, `tools/checks/workflows.py` and `tools/checks/test_workflows.py`, only where a comment or a self-test of them states today what this unit changes; `docs/src/project/development.md`, by the rows and the paragraphs that say today what this unit changes; `CHANGELOG.md`.

**Reviewed before the main branch: the whole unit.** It changes scripts that a gate runs and a workflow of CI. The request names a commit that the main branch does not hold yet.

## What must not change

As in the README. The gate `nostd` stays with the four crates of the core layer. No gate gets a new name or a new option that the RFC does not name. The limits of the interpreter's jobs stay: 180 minutes for a job and 60 for a test. The marks are 90 minutes for a run of the gate for one target and 30 for one test, as RFC 001 has them. The number of mutants that `.cargo/mutants.toml` leaves out, and its patterns, are not touched. The lints of the workspace, `clippy.toml` and `deny.toml` are not changed.

## Required implementation

1. **G1, the marks as numbers.** The two marks become two numbers in the script of the gates: 90 minutes for a run of the gate `miri` for one target, and 30 minutes for one test, which the gate runs as a process of its own and can time. The gate names both times in its last line. With `--ci` it fails when one is passed. On a developer's machine it compares nothing: the guard for heavy runs pauses there, and the machine does other work. A time is compared as the machine took it: the reading at the pace of the slowest machine that was seen stays with the review.
2. **G2, the crate.** `gefe` is created as an empty library, in the same change as its entry in the check. Its manifest inherits the settings and the lints of the workspace, keeps `publish = false`, and has no build script, no Cargo feature and no dependency yet. It is not built without the standard library.
3. **G2, the dependency rules.** The check gets a table for the run layer, with `gefe` and the edges that ADR-0002 allows it: the four crates of the core layer. A helper package may depend on it, and no crate of the core layer may.
4. **G2, the built tree.** The check of the built tree asks for the tree of `gefe` as for each crate of the core layer: it reads the crates of both tables of the dependency rules. Outside its tests `gefe` is built with packages of the workspace only. Two other checks hold that today by two steps: the rules give `gefe` the four crates alone, and the tree of each of the four is checked. The tree is what still holds it once a crate from outside is admitted at run time for another crate of the run layer, and the rules know such a crate by its name alone. *Added by the review of the unit's first request: the unit as it was first written left this check out.*
5. **G2, the gates.** `miri` and `mutants` run on `gefe` beside the four crates, and fail where it is missing, as they do for each of the four. `miri` runs the tests of `gefe` and not the examples of its documentation, which are whole searches and run on the three platforms without the interpreter. `mutants` runs on the whole crate.
6. **What says today what the unit changes, and changes with it:** the text at the head of `tools/gate.py` and of `tools/checks/built_tree.py`; the comment above `CORE_CRATES`; the row of the built tree in the table of the checks of `rules` on the page for contributors, and the first sentence under "Dependencies of development" there; the rows of `miri` and of `mutants` in the table of the gates of the page for contributors, and its paragraph on the jobs of the interpreter; the comments in `long.yml` and in the check of the workflows that name the marks or the crates.

## Required tests

Self-tests of the scripts. A self-test names what it shows with `# trace:` above it, as the self-tests beside it do.

- **A mark that is passed fails the gate with `--ci`:** a run above its mark, a test above its mark, and each at its mark, which passes. Without `--ci` the same times fail nothing, and are named.
- **The last line names both times,** that of the run and that of its longest test, for a run that passed and for one that failed, with `--ci` and without.
- **The two numbers stand once,** in the script of the gates: a self-test holds each at its value, and the limit of the job in `long.yml` and the hour that ends one test stay above them.
- **The crate in the dependency rules** (`# trace: ARC-04 TH-32`): `gefe` with its four edges passes; an edge from a crate of the core layer to `gefe` is a problem; a dependency of `gefe` on a third-party crate at run time is a problem; a workspace without `gefe` is a problem; a helper package that depends on `gefe` passes.
- **The crate in the built tree,** in a class of its own, with `# trace: TH-32 QLT-04 ARC-11` above the class: a workspace in which `gefe` alone is built with a package from outside is a problem, and the problem names `gefe`; a workspace in which only the tests of `gefe` use that package passes. The self-test that counts one problem for each crate which is built with the math crate counts one more. A trace line stands above the class and none above a method of it: the reader of the trace lines counts a test twice that has a line of its own inside a class with a line.
- **The crate in the gates:** `miri` runs the test programs of `gefe` and not the examples of its documentation, and the examples of the documentation of the four crates as before; `mutants` asks the tool for the whole of `gefe`; each fails for a workspace without it. `nostd` builds the four and not `gefe`.
- **The gate before a push** plans `nostd` by the four crates of the core layer, as before: the list that `nostd` and that plan read is no longer the list of `miri` and `mutants`.
- **Each changed line fails a self-test** where it is undone: the lines changed on purpose of the README, for the scripts.

## Required documentation

The page for contributors: what the gate `miri` compares, that it compares with `--ci` alone, and when it fails; which crates `miri`, `mutants` and `nostd` run on, and that `miri` leaves out the examples of the documentation of `gefe`; the two marks; which crates the check of the built tree asks for, and that `gefe` has no dependency at run time outside the workspace. The documentation of the crate `gefe` at the head of its library says what the crate is, and that it is empty until unit 05.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| E2. The dependency rules, the checks of the manifests and of the built tree, and the checks of advisories, licenses and sources pass, with the crate `gefe` in the checks. The core layer builds for a target without the standard library | `python3 tools/gate.py rules`; `python3 tools/gate.py deny`; `python3 tools/gate.py nostd` |
| The fifth debt of the first milestone. A job or a test of the interpreter that passes its mark fails, and the last line of the gate names the time and the longest test | The self-tests, through `python3 tools/gate.py rules`; a run of `long.yml` that is started by hand on the branch of the unit, with the last line of `python3 tools/gate.py miri --ci --target=TARGET` from each of its two jobs |
| The workspace is whole with the empty crate | `python3 tools/gate.py prepush`, and the run of `push.yml` on the three platforms |

## Prohibited shortcuts

As in the README, and: no mark and no limit that is raised; no test of the four crates that is left out under the interpreter to make room; no number of a mark in two places; no self-test that reads the text of a script where it can call it; no entry of `gefe` in a table before the crate exists, and no crate before its entry.

## Modules and boundaries

As in the README. The scripts stay Python with the standard library only, from version 3.11 on. A workflow calls a gate and checks nothing itself.

## Compatibility

As in the README. A gate that ran on four crates runs on five. The last line of the gate `miri` gets two parts more: what reads that line is named in the request.

## Security

As in the README. The checks of this unit are what keeps a third-party crate out of the library at run time, and the library out of the core layer.

## Known risks

- The gate knows two times of its own: the time in which it ran, which the hour of one test counts, and the time on the wall. With `--ci` no guard pauses, and the two are one. Say in the request which the last line names on a developer's machine.
- The unit starts when unit 01 is approved. The trials of unit 01 are in `joint-tests`, of which the gate `miri` runs the pinned runs alone: where a trial sits in a module that the gate takes for a pinned run, say so in the request.
- The interpreter has no test of `gefe` to run until unit 05. Its library is a test program without a test, and the gate has to pass with it. Show it in the run of `long.yml`.
- The self-tests of the gates run on Linux, macOS and Windows with every push. A self-test whose stand-in writes text with the line ends of the system failed on Windows in the first milestone.
- Machines for macOS are scarce on the service. One push for the review, and none in a burst.

## Required evidence

As in the README, and: the last line of the gate `miri` from each job of the run of `long.yml`, with the time of the job, of its longest test and of the yardstick; the number of lines changed on purpose in the scripts, each with the self-test that fails; what on the page for contributors changed.

## Form of the review request

As in the README. The request names a commit that the main branch does not hold yet.
