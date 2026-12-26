# Unit 001/09 — Joint tests

## Purpose

The engine and the genotypes meet for the first time. Afterwards a genetic algorithm finds known optima from pinned seeds, a fixed set of runs is pinned bit for bit on every platform, and an example drives a search with `step`.

## Background

`gefe-engine` and `gefe-ga` are complete for this milestone, and may not depend on each other. `joint-tests` is the package for what needs both. It holds one test of the fresh pass so far.

M1 has no driver that applies limits: the drivers are M2. The tests drive a search with a small loop of their own.

## RFC and requirements

- RFC 001, section "Joint tests, and the example", and "Testing and verification".
- Acceptance criteria 8, 9 and 11 of M1, criterion 4 as a whole, and rule E3.
- Requirement rows: GA-01, GA-02, REP-01, REP-02, REP-09, EVL-05, EVL-07, VER-08, VER-09, VER-17, VER-19, VER-22, DOC-03.
- Records: ADR-0005, ADR-0028, ADR-0033.
- Threat: TH-30.

## What changes

`joint-tests/`: the loop of the tests; the two problems; the tests of the known optima; the pinned runs with their files under `joint-tests/pinned/`; the example `step`, with its test. The manifest of the workspace, by the two lines of `gefe-engine` and `gefe-ga` under `[workspace.dependencies]`: this unit is the first whose code uses them. `Cargo.lock` if it changes. `CHANGELOG.md`.

**Reviewed before the main branch: the pinned files.** The request names a commit that the main branch does not hold yet.

## What must not change

As in the README. No code of the four crates is changed, with one exception: where a joint test shows a defect in one of them, the defect gets a regression test in that crate and is fixed there, and the request names it as a correction to the unit that built the code. Where the fix would change a public item, an order of draws or a result, stop and ask.

## Required implementation

1. **The loop of the tests**: it calls `Limits::check_first_batch` before the first batch and `Limits::check` after each report, as the Core Model describes it, and returns the reports and the stop reason.
2. **The two problems**, each with an evaluator that states its objectives:
   - bit counting: maximize the number of set bits of a bit string of length 64. The optimum is 64;
   - the quadratic problem: minimize the sum of squares of a real vector of length 10 within -5 and 5, with the target 0.000001.
3. **The settings and the seeds** under which each of the three schemes reaches each of the two optima. They are found once, and then fixed in the tests.
4. **The pinned runs**: at least the eight definitions of the RFC, each with a population of at most 32 and at most 20 generations, generation 0 among them. The evaluator of the run with faults gives a fault for a stated share of the candidates of every generation, by a rule that reads the whole candidate: a part of the space that is infeasible does not do, because the search leaves it. For each, the champion and the last generation report are written as text, every float as the 16 hexadecimal digits of its bits, and compared with a file under `joint-tests/pinned/`. The test holds each file as text from the time it was compiled, with `include_str!`, because the interpreter lets a test read no file. It only compares, and prints what differs. No switch writes a file again. The tests of the pinned runs are the tests of one module, `pinned`: `gate.py miri` runs the tests of that name, and fails where pinned files exist and none of them ran.
5. **The example `step`**, as an example target of `joint-tests`: its body is one function that takes a handle to write to and returns `Result<(), Box<dyn Error>>`: the error of a write, or a refusal of the library, as it is. The example target calls it with standard output. Its test stands in the same file, and the manifest marks the target so that its tests run with the others. It builds its engine from the objectives that its evaluator states, and uses no macro that panics.

## Required tests

- **The known optima** (`// trace: GA-01 GA-02 VER-17`): under each of the three schemes, bit counting reaches 64 and the quadratic problem reaches its target, from the fixed seeds. The stop reason is `target_reached`. The expected values are properties of the problems, and the tests say so.
- **The pinned runs** (`// trace: REP-02 REP-09 TH-30`): each definition against its file. The test labels the values as pinned: gefe made them, and they guard against change, not against a first mistake.
- **The run with faults** has them in the stated share: a test counts the faults of the whole run, and those of each generation, against bounds that follow from the share.
- **The text of a champion and of a report**, which the pinned files are made of, against text that is written by hand: from an individual and a report in which no two values are the same, so that a value in the place of another one fails the test; and for what a report does not have. The text of a champion has no form for a fault: a champion is valid, and the function that writes it ends with a message where it is given an individual that is not.
- **Deterministic** (`// trace: VER-19 INV-07 INV-08`):
  - a run twice gives the same text;
  - a run that is stopped after generation `n` equals a run with the generation limit `n`;
  - a batch that is evaluated in a changed order gives the same reports.
- **A debug and a release build** give the same pinned text: `gate.py test` runs both.
- **Under the interpreter**, for a big-endian and for a 32-bit target: the pinned runs, with the same files, none of them left out. The tests of the known optima are too long for it, and are marked with `#[cfg_attr(miri, ignore)]`.
- **The example** (`// trace: VER-09 DOC-03`): the test in its file calls its function with a buffer and reads what it wrote: one line for each report, and the stop reason. A handle whose write fails gives the error of that write back, and no panic.
- **Each limit ends a run** in the loop of the tests: the target, the generation limit, the evaluation limit and stagnation, each with its stop reason.
- **An evaluation limit below the first batch** is refused before anything is evaluated.

## Required documentation

The example carries comments that a reader can follow without the design pages: what a seed is, what the limits are, what a report holds. The documentation of the loop of the tests says that it is no driver of gefe.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 8. From pinned seeds, the engine finds the optimum of a bit-counting problem and reaches a stated target on a quadratic problem, under each of the three schemes | `python3 tools/gate.py test`: the known-optimum tests |
| 9. For a fixed set of definitions, the champion and the last generation report are pinned bit for bit. They are the same on every platform of CI, in a debug and in a release build, and under the interpreter for a big-endian and for a 32-bit target | The run of `push.yml` on the three platforms; `python3 tools/gate.py miri` |
| 11. An example drives a search with `step` and writes its reports. CI compiles and runs it | `python3 tools/gate.py test`: the test of the example, and the build of the example target |
| 4, whole. Each of the twelve invariants has a property test that names it | The page of traced tests: each of `INV-01` to `INV-12` with at least one test |
| E3. Every invariant, limit, row of the table of refusals and answer to a threat that M1 builds has a test that names it | The page of traced tests, read against the table of limits, the table of refusals and the table of threats of the RFC. What is missing is listed in the request |

## Prohibited shortcuts

As in the README, and: no pinned file that is written by a test or by a script in the repository; no seed that is searched for inside a test; no settings that are weakened until a scheme reaches an optimum without saying which were tried; no pinned run that is left out under the interpreter; no pinned file that a test reads at run time.

## Modules and boundaries

As in the README. `joint-tests` is not published, and nothing depends on it.

## Compatibility

As in the README. From this unit on, a change that alters a pinned file is a change of results: it is reviewed before the main branch, and is in the changelog as one. A commit that adds, changes or removes a pinned file names the file in the changelog in the same commit: the gate `rules` holds that for each commit by itself. A pinned file that is replaced between two rounds of the review is named in the request, with the reason.

## Security

Threat TH-30.

## Known risks

- A scheme may not reach an optimum with any small setting. The problem, its length and its target are fixed by the RFC, and are not changed without asking. The settings, the seeds and the number of generations are yours to find: say which were tried, and how many.
- The tests inside an example target run with the others, once the manifest marks the target so: the development team tried it before the unit, with the compiler of the gates and with the minimum Rust version. The interpreter gate refused such a target then. It counts it among the test programs of a package by a change of the architect's that is on the main branch before this unit starts (RFC 001, "Tools and gates", the row of `miri`). The function of the example stays in the file of the example.
- The interpreter is slow. If a pinned run does not end there in reasonable time, report the time, and ask before making the run smaller. In the run of the main branch that first had the tests of unit 08, the two jobs of the interpreter took 47 and 46 minutes, on machines about as slow as the slowest that was seen (the row of unit 08 in the README). A job so has about 40 minutes to its mark of 90, and a test has its mark of 30. Where the pinned runs take a job or a test past its mark, the request says so, and the builder asks what is made shorter: no pinned run is made smaller or left out to make room.
- A difference between two platforms in a pinned file is a defect of the highest kind in this milestone. Stop and ask: do not pin a file for each platform.

## Required evidence

As in the README, and: how each pinned file was made, with the command and the commit on which it was run; the settings and seeds that were tried for the known optima, and how many; the time of `gate.py miri` on the builder's machine for each target, which `--target=TARGET` runs alone; and among the lines changed on purpose, the checks of the loop of the tests, where a limit that is checked too late, or not at all, has to fail a test.

## Form of the review request

As in the README. The request names a commit that the main branch does not hold yet.
