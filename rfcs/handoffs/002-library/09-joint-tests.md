# Unit 002/09 — Joint tests

## Purpose

The library is tested as a whole: every genotype across threads, known optima over the two new genotypes, pinned runs for them, a driver beside the same search driven by hand, and a process of its own in which no variable of the environment changes a run. Afterwards the four genotypes give the same reports and the same outcome in sequence and on any number of threads, the check evaluations are shown to change nothing that a search computes, and the text that a pinned file is made of is held for a report that says that the champion improved.

## Background

The package `joint-tests` has, from the first milestone: the loop of its tests in `src/driver.rs`, which is no driver of gefe; the definitions of its runs in `src/definitions.rs` and its two problems in `src/problems.rs`; the determinism tests in `src/determinism.rs`; the known optima over bit strings and real vectors in `src/known_optima.rs`; the eight pinned runs in `src/pinned.rs`, with their files under `joint-tests/pinned/`; and the text of a champion and of a report in `src/written.rs`, with its tests against text that is written by hand. Since unit 01 it also has the trials of the check first. The example `step` left the package with unit 08.

A test of the pinned runs only compares, and nothing writes a file again. The gate `rules` holds that a commit which adds, changes or removes a file under `joint-tests/pinned/` names it in the changelog. The gate `miri` runs of this package the tests of the module `pinned`, by its name, and no other.

The outcome of the first milestone left as its second debt: a report that says that the champion improved is held by four of the pinned runs, and by no test of the text that the pinned files are made of.

## RFC and requirements

- RFC 002, section "Joint tests, examples and benchmarks": the points on the joint tests and on the variables of the environment. "What the units are told beyond the tables": the points on the known optima, on the pinned runs and on the variables of the environment. "Testing and verification": "Regression", and "Deterministic" for invariant 8. RFC 001, "Tests, and how they are traced", for the pinned runs as the first milestone has them.
- Acceptance criteria 3, 8, 12 and 18 of M2, each in part: 3 for every genotype; of 8, that no variable of the environment changes a report or an outcome; 12; of 18, that the reports and the outcome of a run are those of the same search driven with `step`. The second debt of the first milestone.
- Requirement rows: REP-06, EVL-11, and of the rows that are met again: REP-02, REP-09, REP-13, VER-08, VER-19, VER-22.
- Records: [ADR-0006](../../../docs/src/adr/0006-random-numbers.md), [ADR-0015](../../../docs/src/adr/0015-parallel-evaluation.md), [ADR-0028](../../../docs/src/adr/0028-testing-strategy.md), [ADR-0037](../../../docs/src/adr/0037-evaluator-checks-and-isolation.md), [ADR-0047](../../../docs/src/adr/0047-the-check-sample.md).
- Threats: TH-30, TH-48.

## What changes

`joint-tests/`: the manifest, by `gefe` among its dependencies; the definitions and the problems, for integer vectors and permutations; the determinism tests; the known optima; the pinned runs with their new files under `joint-tests/pinned/`; the text of a genotype for the two new genotypes, and the tests of the text; a module that holds a driver beside `step`; a program under `src/bin/` that runs a search and writes what it gave, with the test that starts it. The manifest of the workspace and `Cargo.lock`, where they change. `CHANGELOG.md`, with a line for each new pinned file, in the commit that adds it.

**Reviewed before the main branch: the pinned files.** The request names a commit that the main branch does not hold yet.

## What must not change

As in the README. The eight pinned files of the first milestone, and the tests that hold them. No code of the five crates: a defect that a joint test finds is reported, with a regression test, and is fixed in the crate by a change that names its unit. The loop of the tests in `src/driver.rs` stays as the tests of the first milestone use it.

## Required implementation

1. **Definitions for every genotype.** For each of the four genotypes, a definition that a driver runs and that the determinism tests share. The problems are the package's own, and are no part of the library's API.
2. **Across threads.** Each definition is run with `run`, and with `run_parallel` on 1, 2, 3 and 8 threads and on more threads than a batch has items. The reports and the outcome are compared field by field, with the seed that the outcome states and without the times.
3. **Known optima,** as the RFC names them. Over integer vectors: the sum of the squared distances to a stated target, for a length of 8 within -50 and 50, a space that is written `IntSpace::new(8, -50..=50)`, whose optimum is 0. Over permutations: the number of pairs that are out of order, for a length of 10, whose optimum is 0. Each is run with the preset of its genotype under each of the three schemes, from seeds that the unit pins, with the generation limit that the unit states, set by `through_generation`.
4. **Pinned runs for the two new genotypes.** Two definitions for each, of the size of those of the first milestone and run as those are, by the loop of the tests with `step`: a pinned file holds what the kernel computes. For each, the champion and the last generation report as text, compared with a file. The text of an integer vector and of a permutation is added to `src/written.rs` in the manner of the two that exist.
5. **The text of a pinned file.** A test of the text against text that is written by hand, from a report that says that the champion improved, beside one that says that it did not.
6. **A driver beside `step`.** The same search, from the same seed, is run by a driver and driven by hand with `step`, which makes no check evaluation. But for the two counts of criterion 19, the reports and the outcome are the same.
7. **The process with the variables.** A program of the package runs a search on threads and writes its reports and its outcome, without the times, to a handle. A test starts it as a process of its own, once as it is and once with the variables set for that process, and compares what the two wrote. The variables are those that unit 01 named in its review request, the ones that the standard library reads on the paths that a run takes, as the RFC lists them under "What the units are told beyond the tables": `RUST_MIN_STACK`, `RUST_BACKTRACE` and `RUST_LIB_BACKTRACE`. The test sets each of them, and the one for the stack size of a thread in any case.

## Required tests

- **Criterion 3, for every genotype** (`// trace: REP-06 VER-19 TH-30`): one test for each of the four genotypes, as point 2 has it. With more threads than items, the batch is smaller than the number of threads that was asked for.
- **Criterion 12** (`// trace: VER-08 VER-22`): the optimum of each of the two problems, 0, is found from its pinned seed, with the preset of its genotype, under each of the three schemes. The expected value names its reference: the optimum is a property of the problem, and the test says why. A test of each problem holds its value for a genotype that is written by hand, at the optimum and away from it.
- **The pinned runs** (`// trace: REP-02 REP-09 TH-30`): each of the four new definitions against its file, in a debug and in a release build, on the three platforms, and under the interpreter for both targets, none of them left out. The test labels the values as pinned.
- **The second debt** (`// trace: VER-22`): the text of a report in which the champion improved, against text that is written by hand, with no two values the same, so that a value in the place of another fails the test.
- **Criterion 18, first part** (`// trace: EVL-11 INV-08`): for each genotype, the reports of the driver are those of `step`, report by report, and so are the champion, the population and the counts of the outcome, but for the check evaluations and the stated answers. The seed that the outcome states is the seed of the definition. With stated answers and without. The test says what it shows: that the drivers leave the engine's counts and random streams alone, and nothing more.
- **Criterion 8, last sentence** (`// trace: TH-48 REP-13`): what the program writes is the same with the variables set and without. The variable for the stack size of a thread is among those that are set. The test fails where the program could not be started, and does not pass by a process that printed nothing.

## Required documentation

The documentation of each module says what it shows and what it does not. The module of the pinned runs says how a new file is made, by hand from the output of the test. The documentation of the program says which variables the test sets, and why a test cannot set them in its own process.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 3. The reports and the outcome are identical in sequence and on 1, 2, 3 and 8 threads, and with more threads than items, for every genotype | `python3 tools/gate.py test`: the determinism tests of `joint-tests`; the run of `push.yml` on the three platforms |
| 8, last sentence. No environment variable of the process changes a report or an outcome | `python3 tools/gate.py test`: the test that starts a process, on the three platforms |
| 12. From pinned seeds, the engine finds the optimum of a problem with a known answer over integer vectors, and of one over permutations | `python3 tools/gate.py test`: the known-optimum tests |
| 18, first part. But for the two counts, the reports and the outcome of a run are those of the same search driven by hand with `step` | `python3 tools/gate.py test`: the tests of the driver beside `step` |
| The second debt of the first milestone | `python3 tools/gate.py test`: the test of the text |
| The new pinned files hold under the interpreter, and each is named in the changelog by the commit that adds it | `python3 tools/gate.py miri`, in the run of `long.yml` that is started by hand on the branch of the unit; `python3 tools/gate.py rules` |
| The workspace is whole | `python3 tools/gate.py prepush` |

## Prohibited shortcuts

As in the README, and: no pinned file that is written by a test or by a script in the repository; no pinned file that a test reads at run time; no seed that is searched for inside a test; no settings that are weakened until an optimum is reached without saying which were tried; no pinned run that is left out under the interpreter; no comparison of two outcomes that leaves out a field without naming it; no variable that a test sets in its own process.

## Modules and boundaries

As in the README. The package depends on the crates of gefe and on nothing else. Nothing depends on it. A problem or a helper of this package does not move into a crate.

## Compatibility

As in the README. A change that alters a pinned file is a change of results: it is reviewed before the main branch, and is in the changelog as one. A new pinned file is fixed once the architect has reviewed it.

## Security

Threats TH-30 and TH-48. The process test is what shows that a thread gets nothing from the environment. The program that it starts writes no path, no host name and no variable of the machine into what it prints.

## Known risks

- **The settings of the four pinned definitions** are the RFC's, under "What the units are told beyond the tables": for integer vectors, uniform crossover with uniform reset under `Generational`, and with the step mutation under `Plus`; for permutations, order crossover with swap under `Generational`, and with inversion under `Comma`; the other settings as the definitions of the first milestone have them. The review request gives the numbers that the unit chose, and the review of the pinned files reads them: a pinned file is not changed once it is reviewed.
- The seeds and the generation limit of the known optima are this unit's to pin and to state. The request names the settings and seeds that were tried, and how many: no seed is searched for inside a test, and no preset is changed to reach an optimum. A preset that does not reach one under a scheme is a finding for the architect, who decides the presets.
- No test of the repository starts a process today. Say in the request how the test finds the program, and what it does on each platform. Where the list of unit 01 names a variable that cannot be set to a harmless value on one platform, say so.
- The interpreter starts no process and reads no file. Of this package it runs the pinned runs alone, so the other tests of this unit do not run there.
- A difference between two platforms in a pinned file, or across threads, is a defect of the highest kind in this milestone. Stop and ask: do not pin a file for each platform, and do not make a test smaller until it passes.
- The known optima were too long for the interpreter in the first milestone, and are marked so that it leaves them out.
- The new pinned runs add to the time of the two jobs of the interpreter, whose marks fail a job since unit 02. Report the time before and after.

## Required evidence

As in the README, and: how each pinned file was made, with the command and the commit on which it was run; the settings and seeds that were tried for the known optima; the list of variables that the process test sets; the time of `python3 tools/gate.py miri` for each target, with the number of pinned runs that passed and that none was ignored.

## Form of the review request

As in the README. The request names a commit that the main branch does not hold yet.
