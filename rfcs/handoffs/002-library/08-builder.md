# Unit 002/08 — `gefe`: the builder

## Purpose

What a user writes: the builder `Ga` with a preset for each of the four genotypes, the prelude, the six examples, and the Quick Start of the README. Afterwards a search over a real vector is written in a few lines with a closure as its fitness function, no run can be built without a seed or without a generation limit, and a part that was made from another space is refused before anything runs.

## Background

`crates/gefe/` has the two drivers and their types, since units 05 to 07, among them `GaError`, `BuildError`, `InSpace`, `RunOptions` and `StatedAnswer`. `gefe-ga` has the four spaces, the traits `Space` and `SpacePart`, and each part that a space makes, since unit 04. `gefe-engine` has `Engine`, `Config`, `Scheme`, `Tournament`, `Cross` and `Limits`, each with its own checks and errors.

The one example of the first milestone, which drives the protocol by hand, is `joint-tests/examples/step.rs`, and the manifest of that package names it as a test. The README has a section "Quick Start" that says "Not available yet".

The plan has an example file as a program of gefe's own, which follows the code policies: it writes to a handle and handles the error, and uses no macro that panics. The example of the README is shown as a user writes it, with `println!`.

## RFC and requirements

- RFC 002, section "The builder and the presets": the example, the types, the table of methods, the eight points below it, and the presets with their three points. "Crates and modules": the facade and the prelude. "Joint tests, examples and benchmarks": the examples. "The errors": `BuildError` and `GaError`. "What the units are told beyond the tables": the points on the facade and on the README. The points A9 and A12.
- Acceptance criteria 1 and 2 of M2. Of criterion 16, by the proposal of the RFC for its last sentence: each example states an answer of its problem.
- Requirement rows: ARC-11, API-01, API-02, API-04, API-05, GA-04, and of the rows that are met again: DOC-01, DOC-02, ENG-15, SAF-19.
- Records: [ADR-0002](../../../docs/src/adr/0002-workspace-layout.md), [ADR-0013](../../../docs/src/adr/0013-ga-genotypes-and-operators.md), [ADR-0019](../../../docs/src/adr/0019-entry-points-and-jobs.md), [ADR-0029](../../../docs/src/adr/0029-code-policies.md), [ADR-0032](../../../docs/src/adr/0032-measurement-and-allowances.md).
- Threats: TH-26, TH-30.

## What changes

`crates/gefe/`: the modules `ga` and `prelude`, each with its tests; the root of the crate, by the item that includes the README as documentation and exists only for documentation tests; `examples/` with `real`, `bits`, `integers`, `permutation`, `mapping` and `step`; `tests/public_types.rs`; the manifest. `joint-tests/`: the example `step` leaves it, with its entry in the manifest. `README.md`: the section "Quick Start". `CHANGELOG.md`.

Reviewed before the main branch: no.

## What must not change

As in the README. The drivers and their types are not changed. No item of the four crates gets a second name. The parts of `gefe-ga` and the checks of `gefe-engine` are not changed: the builder calls them. No other section of the README changes.

## Required implementation

Data structures first, each as the RFC writes it out.

1. **`GaSpace`,** sealed, for the four spaces of `gefe-ga` and no other type: the initializer, the crossover and the mutation of the preset, and what makes the three from the space.
2. **`Variation<S>`,** sealed, with `Parts<C, M>` and `Whole<W>`. **`Unbound<P>`,** with its one public field. **`Ga<S, E, V>`,** which holds the space, the evaluator, the settings as they were given, and `V`.
3. **`Started`,** not exhaustive, with its five public fields. **`FinishedRun`,** with `outcome()`, `seed()`, `champion()`, `population()` and `into_search()`.
4. **The methods,** each in the block of the RFC's table: for every `V`, or for `Parts` alone. `variation` changes the type to `Whole<W>`, which has neither `crossover` nor `mutation`.
5. **Nothing is checked before the end.** A setter takes a plain value and returns the builder. `run`, `run_parallel` and `start` check what the builder makes, in the order of the table, and the error is a `BuildError` for the first setting that cannot be used, named by the method that set it. What `Ga::new` could not make of the preset it keeps, and what starts a run returns it: a part of a preset that could not be made has the setting `new`. No space that a constructor accepts gives one. The error is there because the parts of a space are made through functions that can refuse.
6. **A part of another space is refused:** the builder compares the space that a crossover or a mutation names with its own, and the cause is `OtherSpace`. A part that names none is taken. `Unbound(part)` wraps a part of the caller's own.
7. **`run(seed)` and `run_parallel(seed, threads)`** build the search with the seed, put the evaluator behind an `InSpace`, and call the driver. They return a `FinishedRun` or a `GaError`: what the builder refuses as `Build`, and what the driver refuses or finds as `Run`, as the driver gives it. **`start(seed)`** builds the same and runs nothing. Nothing that was set is lost.
8. **The presets,** at the provisional values of the RFC's table. The chance of `1.0 / n` is one division of floats.
9. **The prelude,** with the items of the RFC's list and no other, each under the name that it has in its crate. The exports of the root are unit 05's, and this unit adds its own items to them.
10. **The examples.** Each is a program of gefe's own by the code policies, states an answer of its problem, and ends in a time that fits a test. `step` moves from the package of joint tests. **The Quick Start** is the example of the RFC, as a user writes it. The crate includes the README as documentation, in an item that exists only for documentation tests, so every Rust block of the README is compiled and run with the tests of `gefe`, and the text that is tested is the text that a user reads.

## Required tests

- **Criterion 1** (`// trace: API-01 API-02`): the example of the README is compiled and run as a documentation test of the crate, from the README itself. A test counts the lines of the block in the same file, every line, also an empty one, and fails above fifteen. The block hides no line.
- **Criterion 2** (`// trace: API-04`): an example of the documentation that leaves out the seed must not compile, beside its twin with the seed. A test over every preset holds that it carries a generation limit, and that every size has a value. No method of the builder removes a limit.
- **A preset runs for every space** (`// trace: API-04 ENG-15`), as a property test over generated spaces of each of the four kinds: no run with a preset fails on a setting that the caller did not make, and no space that a constructor accepts gives a `BuildError` with the setting `new`. Among the spaces: a length of one; bounds of one value; the longest length that the test's time allows, and the request says which.
- **The generators of that test** (`// trace: VER-20`): a test counts what each makes.
- **Each row of the table of methods:** what the method sets is in what `start` returns, in the engine, the limits, the options or the answers. `generations(200)` is the number of the last generation.
- **Each refusal** (`// trace: ENG-15`): one test for each setting that can be refused, with the name of the method in `setting()` and the cause in `cause()`: `Config` with the error of the kernel, `Space` with the error of the space, `OtherSpace`; a history step of zero; where two settings cannot be used, the error is that of the first in the order of the table. What a driver refuses comes through `run` as `GaError::Run`, with the error of the driver unchanged, and `start` does not see it.
- **A part of another space** (`// trace: SAF-19`): a crossover and a mutation that were made from another space of the same kind are refused, each with its method; a part from an equal space is taken; a part that names no space is taken; a part of the caller's own is taken through `Unbound`, and does not compile without it, which an example with its twin shows.
- **What an unbound part or a whole variation makes outside the space** (`// trace: ENG-12 SAF-19`): the evaluator of the caller is not called for it, and the report of its generation counts it as `infeasible`, which for an operator is generation 1 at the earliest (A12).
- **The types of the chain:** `crossover` or `mutation` after `variation` does not compile, with a twin; set before it, they compile, and `variation` replaces them.
- **`run`, `run_parallel` and `start` agree:** the outcome of `run` is that of a driver which is given what `start` returns, for the same seed, and that of `run_parallel` on 1, 2 and 3 threads.
- **`FinishedRun`:** the seed is the one that was given; the champion and the population are those of the search; `into_search()` gives a search that `step` drives on.
- **The prelude** holds the items of the RFC's list, which a test names one by one, and the programs of the examples need no other import of gefe.
- **The examples** (`// trace: API-05`): each is compiled and run by the tests, and the test holds what it prints. Each states an answer.
- **`Send` and `Sync`:** the one test of the crate, with the new public types.

## Required documentation

The API documentation of every item. `variation`, in its first lines: that it replaces a crossover and a mutation that were set before it, and that the builder does not hold it against the space. `Unbound`: what the word says to a reader. `Ga::new`: the preset of each space, as a table, and that the values are provisional until the milestone ends. `generations`: that the number is that of the last generation. The crate's own first page: the Quick Start, and where the guide goes on. The README: the section "Quick Start", with the example and what it prints.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 1. The example of the README runs a search over a real vector with a closure as its fitness function, in at most fifteen lines. The tests compile and run it | `python3 tools/gate.py test`: the documentation test of `gefe`, and the test that counts its lines |
| 2. A run cannot be built without a seed and without limits: an example that leaves out the seed does not compile, and every preset carries a generation limit | `python3 tools/gate.py test`: the example that must not compile with its twin, and the test over every preset |
| The six examples are compiled and run on the three platforms | `python3 tools/gate.py test`, and the run of `push.yml` |
| The documentation builds without a warning, every link of the README resolves, and every Rust block of it is compiled and run | `python3 tools/gate.py docs`; `python3 tools/gate.py test` |
| The workspace is whole | `python3 tools/gate.py prepush` |

## Prohibited shortcuts

As in the README, and: no default for the seed; no method that removes a limit; no setter that returns a result; no check of a setting before the end; no second name for an item of another crate; no item in the prelude that the RFC's list does not hold; no example that prints through a macro, but for the block of the README; no hidden line in that block; no second copy of that block for the tests; no preset that is tuned to one problem.

## Modules and boundaries

As in the README. The builder is in the module `ga`, and calls the checks of the kernel: it holds no rule of the engine or of a space a second time. `gefe-engine` and `gefe-ga` stay independent of each other, and the builder is where the two meet.

## Compatibility

As in the README. The API of this unit is the first that users see, and a name that is wrong costs more after release 0.1.0 than before: the review reads every public name against the glossary. From that release on, a change of a preset is a change of what a program computes, and the changelog names it.

## Security

Threats TH-26 and TH-30. The builder puts every evaluator behind an `InSpace`, so no genotype outside its space, and no value that is not finite, reaches the code of a caller through it. A part of another space is refused, and does not show only as faults in a report.

## Known risks

- Every block of the README that is fenced without a language, or as Rust, is compiled as a documentation test from this unit on. A block that is no program of Rust names its language. The request lists the blocks of the README and what each is fenced as.
- Where the property test of the presets finds a space that its constructor accepts and for which a part of the preset cannot be made, that is a difference to report: no preset is changed to fit, and no test is narrowed.
- The owner decides the last sentence of criterion 16 before the RFC is accepted. The examples are written for the proposal.
- A run with a preset has to end within the default allowance. Unit 10 shows it, and the architect decides the presets on its measurements.

## Required evidence

As in the README, and: the list of every public name of the crate, each beside the term of the glossary that it stands for, or the note that the glossary has none; the block of the README with its count of lines; what each example prints.

## Form of the review request

As in the README.
