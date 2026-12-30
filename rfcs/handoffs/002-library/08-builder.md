# Unit 002/08 — `gefe`: the builder

## Purpose

What a user writes: the builder `Ga` with a preset for each of the four genotypes, the prelude, the six examples, and the Quick Start of the README. Afterwards a search over a real vector is written in a few lines with a closure as its fitness function, no run can be built without a seed or without a generation limit, and a part that was made from another space is refused before anything runs.

## Background

`crates/gefe/` has the two drivers and their types, since units 05 to 07, among them `GaError`, `BuildError`, `InSpace`, `RunOptions` and `StatedAnswer`. `gefe-ga` has the four spaces, the traits `Space` and `SpacePart`, and each part that a space makes, since unit 04. `gefe-engine` has `Engine`, `Config`, `Scheme`, `Tournament`, `Cross` and `Limits`, each with its own checks and errors.

The one example of the first milestone, which drives the protocol by hand, is `joint-tests/examples/step.rs`, and the manifest of that package names it as a test. The README has a section "Quick Start" that says "Not available yet".

The plan has an example file as a program of gefe's own, which follows the code policies: it writes to a handle and handles the error, and uses no macro that panics. The example of the README is shown as a user writes it, with `println!`.

## RFC and requirements

- RFC 002, section "The builder and the presets": the example, the types, the table of methods, the eight points below it, and the presets with their three points. "Crates and modules": the facade and the prelude. "Joint tests, examples and benchmarks": the examples. "The errors": `BuildError` and `GaError`. "Limits": the point "The stack of a worker is said where a caller meets it". "What the units are told beyond the tables": the points on the facade and on the README. "Decided by the owner": the row on criterion 16, and what the same reading changed. The points A9 and A12.
- Acceptance criteria 1 and 2 of M2. Of criterion 16, its last sentence as the plan now words it: each example states an answer of its problem. The example of the README states one too.
- Requirement rows: ARC-11, API-01, API-02, API-04, API-05, GA-04, and of the rows that are met again: DOC-01, DOC-02, ENG-15, SAF-19.
- Records: [ADR-0002](../../../docs/src/adr/0002-workspace-layout.md), [ADR-0013](../../../docs/src/adr/0013-ga-genotypes-and-operators.md), [ADR-0019](../../../docs/src/adr/0019-entry-points-and-jobs.md), [ADR-0029](../../../docs/src/adr/0029-code-policies.md), [ADR-0032](../../../docs/src/adr/0032-measurement-and-allowances.md), [ADR-0037](../../../docs/src/adr/0037-evaluator-checks-and-isolation.md), [ADR-0048](../../../docs/src/adr/0048-what-the-checks-do-not-find.md).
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
3. **`Started<S, E, V>`,** not exhaustive, with its five public fields and two methods: `run(&mut self, observe)` and `run_parallel(&mut self, threads, observe)`, each of which passes everything that the builder made to the driver and returns an `Outcome` or a `RunError`. They take what `start` returned by reference, as a driver takes a search: after an outcome and after an error the search and the evaluator are still the caller's, and a second call is refused as a started search. **`FinishedRun<S, E, V>`,** with `outcome()`, `champion()`, `population()` and `into_parts()`, which gives the outcome and what `start` had made: the search as the run left it, and the evaluator as the builder made it, behind its space. It has no `seed()`: the seed is in the outcome.
4. **The methods,** each in the block of the RFC's table: for every `V`, or for `Parts` alone. The generation limit is set by `through_generation(u32)`, the name that `Limits` has for it: the number of the last generation, and no count. `variation` changes the type to `Whole<W>`, which has neither `crossover` nor `mutation`. A chain that called `crossover` or `mutation` before `variation` compiles, and is refused when the run is started: a `BuildError` for `variation`, whose cause is a conflict that names the earlier method, `crossover` where that was called and `mutation` otherwise. The builder remembers that the method was called, and not what it was given: a part that equals the preset is refused like any other.
5. **Nothing is checked before the end.** A setter takes a plain value and returns the builder. `run`, `run_parallel` and `start` check what the builder makes, in the order of the table, and the error is a `BuildError` for the first setting that cannot be used, named by the method that set it. One refusal is the builder's own although a driver has it too: an evaluation limit below the population is a `BuildError` for `evaluations`, with a conflict that names `population`, also from `start`. What `Ga::new` could not make of the preset it keeps, and what starts a run returns it: a part of a preset that could not be made has the setting `new`. No space that a constructor accepts gives one. The error is there because the parts of a space are made through functions that can refuse.
6. **A part of another space is refused:** the builder compares the space that a crossover or a mutation names with its own, and the cause is `OtherSpace`. A part that names none is taken. `Unbound(part)` wraps a part of the caller's own.
7. **`run(seed)` and `run_parallel(seed, threads)`** are `start(seed)`, and then `Started::run` or `Started::run_parallel` with an observer that does nothing. They return a `FinishedRun` or a `GaError`: what the builder refuses as `Build`, and what the driver refuses or finds as `Run`, as the driver gives it. Where one of them returns an error, the search is not given back: a caller who wants it after an error takes `start`. **`start(seed)`** builds the search with the seed, puts the evaluator behind an `InSpace`, and runs nothing. Nothing that was set is lost: the limits, the options and the answers are in what it returns.
8. **The presets,** at the provisional values of the RFC's table. The chance of `1.0 / n` is one division of floats. Every preset is bounded, and a limit that a caller adds stands beside the generation limit of the preset: a run with `evaluations(1_000_000)` and nothing else ends with generation 100, as `completed`, with the generation limit as its reason.
9. **The prelude,** with the items of the RFC's list and no other, each under the name that it has in its crate. The exports of the root are unit 05's, and this unit adds its own items to them.
10. **The examples.** Each is a program of gefe's own by the code policies, states an answer of its problem, and ends in a time that fits a test. `step` moves from the package of joint tests. **The Quick Start** is the example of the RFC, as a user writes it and line for line: it states the answer of the sphere at the origin, and has fifteen lines, which is what criterion 1 allows. The crate includes the README as documentation, in an item that exists only for documentation tests, so every Rust block of the README is compiled and run with the tests of `gefe`, and the text that is tested is the text that a user reads.

## Required tests

- **Criterion 1** (`// trace: API-01 API-02`): the example of the README is compiled and run as a documentation test of the crate, from the README itself. A test counts the lines of the block in the same file, every line, also an empty one, and fails above fifteen. The block hides no line.
- **Criterion 2** (`// trace: API-04`): an example of the documentation that leaves out the seed must not compile, beside its twin with the seed. A test over every preset holds that it carries a generation limit, and that every size has a value. No method of the builder removes a limit.
- **A preset runs for every space** (`// trace: API-04 ENG-15`), as a property test over generated spaces of each of the four kinds: no run with a preset fails on a setting that the caller did not make, and no space that a constructor accepts gives a `BuildError` with the setting `new`. Among the spaces: a length of one; bounds of one value; the longest length that the test's time allows, and the request says which.
- **The generators of that test** (`// trace: VER-20`): a test counts what each makes.
- **Each row of the table of methods:** what the method sets is in what `start` returns, in the engine, the limits, the options or the answers. `through_generation(200)` is the number of the last generation: generation 0 and 200 rounds of variation.
- **Each refusal** (`// trace: ENG-15`): one test for each setting that can be refused, with the name of the method in `setting()` and the cause in `cause()`: `Config` with the error of the kernel, `Space` with the error of the space, `OtherSpace`; a history step of zero; a whole variation after `crossover`, after `mutation`, and after both, which names `crossover`, each a `BuildError` for `variation` with a conflict; the same with a part that equals the preset; an evaluation limit below the population, a `BuildError` for `evaluations` with a conflict that names `population`, from `run` and from `start`, and a limit that equals the population is taken; where two settings cannot be used, the error is that of the first in the order of the table. What a driver refuses comes through `run` as `GaError::Run`, with the error of the driver unchanged, and `start` does not see it.
- **A limit beside the preset** (`// trace: API-04`): a run with `evaluations(1_000_000)` and nothing else ends with generation 100, as `completed`, with the generation limit as its reason; so does one with a stagnation limit, a target or a time limit that the run does not reach.
- **A part of another space** (`// trace: SAF-19`): a crossover and a mutation that were made from another space of the same kind are refused, each with its method; a part from an equal space is taken; a part that names no space is taken; a part of the caller's own is taken through `Unbound`, and does not compile without it, which an example with its twin shows.
- **What an unbound part or a whole variation makes outside the space** (`// trace: ENG-12 SAF-19`): the evaluator of the caller is not called for it, and the report of its generation counts it as `infeasible`, which for an operator is generation 1 at the earliest (A12).
- **The types of the chain:** `crossover` or `mutation` after `variation` does not compile, with a twin; called before it, the chain compiles, and what starts a run refuses it.
- **`run`, `run_parallel` and `start` agree:** the outcome of `Ga::run` is that of `Started::run`, and that of a driver which is given the five fields by hand, for the same seed; that of `run_parallel` and of `Started::run_parallel` is the same on 1, 2 and 3 threads. The observer of `Started::run` gets every report, in order, and a run with stated answers through it evaluates them. After an outcome and after an error, the search and the evaluator are still in what `start` returned, and a second call after a run that completed a generation gives `SearchStarted`.
- **`FinishedRun`:** the seed of its outcome is the one that was given; the champion and the population are those of the search; `into_parts()` gives the outcome and what `start` had made, with a search that `step` drives on and an evaluator that is still behind its space: for a genotype outside, the evaluator of the caller is not called.
- **The prelude** holds the items of the RFC's list, which a test names one by one, and the programs of the examples need no other import of gefe.
- **The examples** (`// trace: API-05`): each is compiled and run by the tests, and the test holds what it prints. Each states an answer of its problem (`// trace: EVL-10`), and so does the block of the README.
- **`Send` and `Sync`:** the one test of the crate, with the new public types.

## Required documentation

The API documentation of every item. `variation`, in its first lines: that it stands in the place of a crossover and a mutation, that a chain which called `crossover` or `mutation` before it is refused when the run is started, and that the builder does not hold it against the space. `through_generation`: that the number is that of the last generation, and no count. `evaluations`, `stagnation`, `target` and `time_limit`, each in its first line: that the limit stands beside the generation limit of the preset and does not replace it, and that `through_generation` is what moves that limit. `Ga::run_parallel`, in its first lines: the size of the stack of a worker, and that an evaluator which needs more ends the process, without a message of gefe's, although it may work in `run` on the caller's thread. `Ga::run` and `Ga::run_parallel`: that the search is not given back with an error, and that `start` is for a caller who wants it then. `Started::run` and `Started::run_parallel`: that the search stays where it is, after an outcome and after an error, and that a second call is refused. `into_parts()`: why it gives the evaluator behind its space, and no bare one. `Unbound`: what the word says to a reader. `Ga::new`: the preset of each space, as a table, and that the values are provisional until the milestone ends. The crate's own first page: the Quick Start, and where the guide goes on. The README: the section "Quick Start", with the example and what it prints.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 1. The example of the README runs a search over a real vector with a closure as its fitness function, in at most fifteen lines. The tests compile and run it | `python3 tools/gate.py test`: the documentation test of `gefe`, and the test that counts its lines |
| 2. A run cannot be built without a seed and without limits: an example that leaves out the seed does not compile, and every preset carries a generation limit | `python3 tools/gate.py test`: the example that must not compile with its twin, and the test over every preset |
| The six examples are compiled and run on the three platforms | `python3 tools/gate.py test`, and the run of `push.yml` |
| The documentation builds without a warning, every link of the README resolves, and every Rust block of it is compiled and run | `python3 tools/gate.py docs`; `python3 tools/gate.py test` |
| The workspace is whole | `python3 tools/gate.py prepush` |

## Prohibited shortcuts

As in the README, and: no default for the seed; no method that removes a limit; no second name for the generation limit; no part that a caller set which is dropped without a sign; no `Started` method that takes the search away from the caller; no bare evaluator from a finished run; no setter that returns a result; no check of a setting before the end; no second name for an item of another crate; no item in the prelude that the RFC's list does not hold; no example that prints through a macro, but for the block of the README; no hidden line in that block; no second copy of that block for the tests; no preset that is tuned to one problem.

## Modules and boundaries

As in the README. The builder is in the module `ga`, and calls the checks of the kernel: it holds no rule of the engine or of a space a second time. `gefe-engine` and `gefe-ga` stay independent of each other, and the builder is where the two meet.

## Compatibility

As in the README. The API of this unit is the first that users see, and a name that is wrong costs more after release 0.1.0 than before: the review reads every public name against the glossary. From that release on, a change of a preset is a change of what a program computes, and the changelog names it.

## Security

Threats TH-26 and TH-30. The builder puts every evaluator behind an `InSpace`, so no genotype outside its space, and no value that is not finite, reaches the code of a caller through it. A part of another space is refused, and does not show only as faults in a report.

## Known risks

- Every block of the README that is fenced without a language, or as Rust, is compiled as a documentation test from this unit on. A block that is no program of Rust names its language. The request lists the blocks of the README and what each is fenced as.
- Where the property test of the presets finds a space that its constructor accepts and for which a part of the preset cannot be made, that is a difference to report: no preset is changed to fit, and no test is narrowed.
- The last sentence of criterion 16 is decided: in this milestone each example states an answer of its problem, and the bundled problems state theirs with the next one (ADR-0048). No answer is required by the builder, and no test of this unit says that one is.
- **The block of the README has fifteen lines as the RFC writes it.** Should it not fit into fifteen lines as the formatter writes it, stop and ask before anything is shortened.
- **The example `step` drives the protocol by hand,** where no driver checks an answer. As the RFC has it under "Joint tests, examples and benchmarks", it makes the same check itself before its loop: it evaluates a candidate whose value is known, compares, and says in a comment that a driver does this for a caller. It makes no `StatedAnswer` that nothing would check.
- `into_parts(self) -> (Outcome, Started<S, E, V>)` is the signature of the RFC. Another form is a public item that the unit does not name: ask first.
- **A second call of `Started::run`** is what a second call of a driver on the same search is, as the RFC has it: refused as a started search where the first completed a generation, and otherwise the same run from its beginning, because a search that is asked again before it was told gives the batch that is pending. A test holds both, the second with a first call that was stopped inside the first batch, and compares the two outcomes of that case but for their times.
- The cause of the two refusals that are the builder's own is `BuildCause::Config` with the `Conflict` of the kernel, as the RFC has it: the field `variation` with `crossover` or `mutation`, and the field `evaluations` with `population`. An evaluation limit that equals the population is accepted.
- A run with a preset has to end within the default allowance. Unit 10 shows it, and the architect decides the presets on its measurements.

## Required evidence

As in the README, and: the list of every public name of the crate, each beside the term of the glossary that it stands for, or the note that the glossary has none; the block of the README with its count of lines; what each example prints.

## Form of the review request

As in the README.
