# ADR-0028: Testing strategy

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-31
- **Requirements:** PRN-06, CON-12, VER-01, VER-02, VER-03, VER-07, VER-08, VER-09, VER-10, VER-11, VER-12, VER-13, VER-19, VER-20, VER-21, VER-22, VIS-06
- **Related:** D-03, D-09; [ADR-0006](0006-random-numbers.md), [ADR-0009](0009-numerics.md), [ADR-0015](0015-parallel-evaluation.md), [ADR-0018](0018-dependencies-and-features.md), [ADR-0029](0029-code-policies.md), [ADR-0032](0032-measurement-and-allowances.md), [ADR-0033](0033-ci-and-gates.md); [Testing Strategy](../design/testing.md)
- **Superseded in part by:** [ADR-0046](0046-what-starts-a-gate.md): the time "on a schedule", for three of the things that it is said of. The stress tests, fuzzing and the tests under the interpreter start with every push to the main branch and by hand. Mutation testing and the checks of advisories and licenses are no long gates, and that record says in its decision when they run

## Context

The owner asks for a testing strategy centered on five kinds of test: property-based, regression, deterministic, smoke and stress. The owner also asks that the limits of testing and the remaining risks are stated, that tests follow the design and not the code (PRN-06), and that nothing is reported as passed that was not run (CON-12). Assurance rests on tests and test design, not on formal verification (VER-03).

VER-21 asked this stage to evaluate three further techniques: fuzzing, an interpreter that detects undefined behavior, and mutation testing.

**Verified**, on one x86-64 Linux machine ([Security and Reliability Review](../design/security-review.md#evidence), checks 3 to 5 and 7):

- A probe of the generator, the sampling routines, arithmetic in a fixed order, a canonical encoding and a checked cost gave the same output natively, and under the interpreter Miri for a big-endian 64-bit target and for a 32-bit target. Each interpreted run took 12 seconds.
- A mutation-testing trial on the generator of that probe made 59 mutants in two minutes. One test with a fixed expected output caught 34 of them, 5 ran into the time limit, and 4 did not compile. Of the 16 that survived, 15 pointed at three real gaps: no seed and no block counter above 32 bits, a branch of a sampling routine that the inputs never reached, and a function that was never called. The last survivor was an equivalent mutant.
- The lints that the code policies rely on exist in the installed toolchain, and each caught its case.
- A check of five arithmetic results, in safe code, told the default floating-point environment from five changed ones, and from a thread that was started under a changed one.

## Decision

### Principles

1. **Tests are derived from the design.** Every invariant in the design pages has a name. A test names the invariant it checks, and the invariant is written before the code.
2. **Expected values come from a reference, never from memory.** A value in a test is produced by an independent implementation or a published source, and the test says which. Where no reference exists, the value is produced by gefe once, reviewed, and labeled as a pinned value (VER-22).
3. **A test is a function of its inputs.** No test depends on the time, the network, the locale, the order of threads or the files of the machine. A test that uses random inputs prints its seed and can be repeated from it.
4. **Evidence is output.** A report that tests passed gives the command and its summary lines. A check that was not run is listed as not run (CON-12).
5. **A defect becomes a test** before it is fixed.

### The five kinds

| Kind | Answers | Examples |
|---|---|---|
| Property-based | Does an invariant hold for every input a generator can make? | An operator returns a valid genotype. A program read back from text is the same program. The canonical form computes the same as the raw form. An evaluation never costs more than its budget. A reader never panics, whatever the bytes. Whatever gefe writes, its reader accepts |
| Regression | Does what once held still hold? | A past defect. A boundary case. A known optimum. The generator against its reference crate. SHA-256 against published values. A sample file of each format version. A fixed run, by its pinned digest |
| Deterministic | Is a run a function of its definition? | The same definition gives the same result digest: twice, on one and on several threads, in a debug and in a release build, on every platform of CI. A stopped run equals a run limited to the same generation |
| Smoke | Does the whole thing work at all? | Each command, end to end, with small settings: a sample, a fit, a job from admission to manifest, a review, a bundle, the check on receipt. The exit statuses |
| Stress | Does it hold at its limits and over time? | The largest and deepest candidate through every operation, on a thread with a small stack. Long runs, with the peak of memory compared with the estimate. Many threads. A stop at every possible point. A process ended at random moments. Files at and beyond every limit of a reader |

The catalog of properties, by crate, is in the [Testing Strategy](../design/testing.md).

### Generators are tested too

A property test is as good as its generator. Each generator has a test of its own that counts what it produces: sizes, depths, and the special values of its domain. For numbers these are zero of both signs, the smallest and largest magnitudes, infinities and not-a-number where an input can hold them. Boundary cases are produced on purpose, not left to chance (VER-20).

The trial above shows why: one seed and ten bounds looked thorough, and left 16 of 59 mutants alive.

### The further techniques

| Technique | Decision | Use |
|---|---|---|
| Fuzzing | Adopted | Every reader and parser, and the evaluator with arbitrary programs. Run before a release and on a schedule, not with every change. A finding becomes a regression test. The same targets also run as property tests, so that they are exercised on stable Rust with every change |
| An interpreter that detects undefined behavior (Miri) | Adopted, for a second purpose | gefe has no `unsafe` code, so there is little undefined behavior to find. The interpreter can run a test for another target. The tests of the core layer and of the canonical encoding run under it for a big-endian and for a 32-bit target, on a schedule |
| Mutation testing | Adopted | The core layer, and the code that enforces: limits, ordering, admission, gates, verification. Run when a crate's tests are first complete, and before a release. A surviving mutant gets a test, or a written reason why it is equivalent |
| Coverage of lines | Not a gate | It shows code that no test reaches, and little else. It may be used to look for gaps |
| Formal verification | Not now | Considered only for small, stable parts where a failure would be severe: the total order, the canonical encoding, the cost bound (VER-13) |

Fuzzing and Miri need a nightly toolchain. They are tools around the code; the code itself builds on stable Rust.

### What runs when

| When | What |
|---|---|
| With every change | Formatting, lints as errors, unit, property, regression, deterministic and smoke tests of the changed crates and of those that depend on them; the dependency rules; the documentation tools |
| In CI, on every platform | The same for the whole workspace, in a debug and in a release build; the comparison of result digests across platforms, builds and numbers of threads; the build of the core layer for a target without the standard library |
| On a schedule, and before a release | Stress tests; fuzzing; the tests under Miri for other targets; mutation testing; the checks of advisories and licenses |

CI itself is designed in stage S4 (Q-36). Heavy runs on a developer's machine follow the owner's rules for local runs.

### Checks that the tests cannot reach in the usual way

Two parts of the design guard against a state that a test cannot bring about in safe code. Each is tested as far as safe code goes, and the rest is stated.

| Part | Tested | Not tested with every change |
|---|---|---|
| The check of the floating-point environment ([ADR-0029](0029-code-policies.md)) | Its decision, with given values. That it passes in the default environment, in a debug build and in a release build, on every platform of CI | That it fails in a changed environment. Changing the environment needs `unsafe` code, and by the library's own words a program in which it was changed is undefined. A probe showed it once, on one machine, in a debug build and in a release build |
| The lock that tells a job at work from an interrupted one, and the lock of a review ([ADR-0026](0026-audit-integrity.md)) | With two processes, on every platform of CI. For a job: the second reads the job as at work, and reads its records; two readers at the same moment do not take each other for a runner. For a review: of two commands that record, the second is refused; after a command was killed in the middle of an event, the next one passes over the file and names it | File systems on which locks do not work |

### A graphical interface

Behavior is checked at the cheapest level that can show it: state logic without a user interface, then the interface without a display, then the real one. Layout is checked for every text size, language, theme and window size that the application offers (VIS-06). The details follow the choice of technology (D-10).

### The limits of testing

Tests show the presence of defects, not their absence. The [Testing Strategy](../design/testing.md#the-limits-of-testing) lists what the tests cannot show, what answers each limit instead, and the risk that remains. The list is part of the user documentation.

## Options considered

For the main means of assurance:

1. **Formal verification.** The strongest statement, for what it covers. The owner excludes it as the main means, and its cost for an evolving design is high.
2. **Example tests only.** Easy to write. They check the cases someone thought of.
3. **Properties, with generators that are themselves measured, around a small set of pinned examples.** Chosen.

For expected values: values typed from memory or copied from the code under test agree with a wrong implementation as readily as with a right one. In this project's own preparation, a digest typed from memory was wrong, and a reference tool showed it.

For platform differences: tests on real hardware of each kind are the real evidence, and CI runs them where runners exist. An interpreter for other targets covers word size and byte order where no hardware is at hand. It does not cover what a compiler's code generator does.

For the two builds: a result that differs between a debug and a release build would break the promise for every developer who tries both. The comparison is cheap, and it also covers checks that only one of the two builds contains.

## Consequences

- Writing a property and its generator takes longer than writing an example. It is done once for each invariant.
- Some suites are slow. They run on a schedule, and a release waits for them.
- Reference crates are pinned to exact versions, as dependencies of tests only ([ADR-0018](0018-dependencies-and-features.md)).
- Two tools need a nightly toolchain. A change in either tool can break a scheduled run without any change in gefe.

## How it could be misread

- **A green run as "safe".** The documentation states the limits beside the results, and a release note lists what was not run.
- **"Deterministic" as "tested on my machine".** The promise is published for a platform only when the comparison ran there (D-03).
- **A killed mutant count as a quality score.** It is a tool for finding gaps. No percentage is set as a goal, and none is published.
- **Fuzzing time as coverage.** A fuzzing run reports what it found. It does not claim what it did not find.

## Open points

- The CI matrix, and which suites block a merge, are decided in stage S4 (Q-36).
- Benchmarks and performance targets are question Q-35.
- A coverage tool is not installed. Whether one is used is decided with CI.
