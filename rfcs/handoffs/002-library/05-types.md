# Unit 002/05 — `gefe`: the types

## Purpose

The types that a run is given and that it returns, with what each refuses where it is made: the run options, the stop handle, stated answers, the outcome with its history, the errors, and the evaluator that holds a genotype against its space; and the exports of the facade. No driver exists yet. Afterwards a program names one crate for every item of the four below it, unit 06 has every type that its loop takes and returns, and a genotype outside its space has the fault `infeasible` without reaching an evaluator.

## Background

`crates/gefe/` is an empty library since unit 02, and the checks and the gates know it. The kernel has `Search::seed`, `Purpose::CheckSample` and `Evaluate::fault_in_front` since unit 03, and `gefe-ga` has the trait `Space` since unit 04. The errors of the kernel are `ConfigError` and `ProtocolError` of `gefe-core`, and `SpaceError` of `gefe-ga`. `GenerationReport`, `FaultCounts`, `Evaluation`, `Fault`, `Status` and `StopReason` are types of `gefe-core`.

## RFC and requirements

- RFC 002, sections "Crates and modules", "Evaluation through a space", "Options, the stop handle and stated answers", "The outcome", "The errors" and "Limits", with the points A1, A6, A7 and A11; "What the units are told beyond the tables", the point on the facade; "Decided by the owner", the rows on criterion 19 and on the seed. [Execution](../../../docs/src/design/execution.md), section "Drivers", for the outcome.
- Acceptance criterion 10 of M2.
- Requirement rows: ARC-11, ENG-16, EVL-10, EVL-11, TEL-02 for time; SAF-05, by a genotype that is held against its space before it is evaluated; JOB-02, by the time limit and the stop of a run; and of the rows that are met again: ENG-12, ENG-14, ENG-15.
- Records: [ADR-0008](../../../docs/src/adr/0008-faults-and-errors.md), [ADR-0016](../../../docs/src/adr/0016-observation-and-telemetry.md), [ADR-0022](../../../docs/src/adr/0022-limits.md), [ADR-0037](../../../docs/src/adr/0037-evaluator-checks-and-isolation.md), [ADR-0047](../../../docs/src/adr/0047-the-check-sample.md), [ADR-0048](../../../docs/src/adr/0048-what-the-checks-do-not-find.md).
- Threats: TH-26, TH-30.

## What changes

`crates/gefe/`: the modules `options`, `answers`, `outcome`, `error` and `space`, each with its tests; the root of the crate, by the exports of the items of the four crates; `src/property_config.rs` with its tests, the same text as in the four crates; `tests/public_types.rs`; the manifest, by the four crates and by `proptest` as a dependency of development, at the version that the kernel uses. The manifest of the workspace and `Cargo.lock`, where they change. In `docs/src/project/development.md`, the row of `proptest` in the table "Dependencies of development": `gefe` among its users, and nothing else on that page. `CHANGELOG.md`.

Reviewed before the main branch: no.

## What must not change

As in the README. The four crates of the core layer are not changed. The fields and the methods of each type are those of the RFC: a field that it shows as private stays private.

## Required implementation

Data structures first, each as the RFC writes it out.

1. **The constants of the RFC's table "Limits",** at their provisional values and with the types of that table: `MAX_THREADS`, `MAX_HISTORY`, `MAX_STATED_ANSWERS` and `FIRST_BATCH_CHECKS`, each a `usize`; `WORKER_STACK`, a `usize` of bytes; `MAX_TIME_LIMIT`, a `Duration`. The documentation of each says that its value is provisional until unit 10.
2. **`RunOptions`,** not exhaustive, with its three public fields, `default()`, and the three methods that set one field each and return the options: `time_limit(Duration)`, `stop(&Stop)` and `history_step(NonZeroU32)`.
3. **`Stop`:** `new`, `request` and `is_requested`. A clone shares the flag. A second request has no effect, and a request cannot be taken back.
4. **`StatedAnswer<G>`:** `exactly`, `within` and `better`. `exactly` is `within` with a tolerance of zero. A stated answer has no method that reads it: an error that is about one holds the candidates and what was stated in fields of its own. What is refused when an answer is made is the first row of the RFC's table of rules: no value; more values than `MAX_OBJECTIVES`; a value or a tolerance that is not finite; a negative tolerance. The other rows of that table are checked in a run, and are unit 06.
5. **`Outcome`** and **`History`,** with private fields and the methods of the RFC's table, among them `seed()`, the seed that the search named when the run started (A6): for a history, `reports()`, `step()` and `times()`. `Outcome` has no comparison of its own. The times are kept beside the reports, never in one. Only the crate makes either: the drivers of units 06 and 07 fill them.
6. **`RunError<G>`,** **`BuildError`** and **`GaError<G>`,** not exhaustive, with the variants that the RFC writes out and no other. `GaError` holds a `BuildError` or a `RunError`, and no driver returns it. A variant holds what it is about in fields that are named, and nothing that it could not fill: `AnswerDiffers { place, candidate, stated, tolerance, returned }` and `OrderDiffers { place, better, worse, returned_better, returned_worse }` hold no `StatedAnswer`, and the two evaluations of a pair are named by their candidate. An error holds the candidate that it is about. Its message prints the candidate with its `Debug` form, cut after 200 characters, which the documentation states, and says what to do: that of `SecondAnswerDiffers` says that an evaluator which needs randomness derives it from the candidate, and that of `FloatEnvironment` says what the check looks at, as `gefe-math` documents it, that some code in the process changed it and gefe cannot say which, and that the run gave no outcome. `RunError<G>` is an error of the standard library for a genotype that is `Debug`. `BuildError` names the setting by the method of the builder that sets it, and holds the cause: `setting()` returns that name as a `&'static str`, and `cause()` a `&BuildCause`, an enumeration that can grow: `Config(ConfigError)`, `Space(SpaceError)`, `OtherSpace`.
7. **`InSpace<S, E>`:** `new(space, evaluator)`. `evaluate` returns `Fault::Infeasible` for a genotype that the space does not contain, and what the evaluator behind returns for every other. `fault_in_front` names that fault, and passes the call on for a genotype inside.
8. **The exports of the facade.** The root of `gefe` exports the items of the four crates, under the names that they have there (ARC-11). It adds no second name for any. The prelude is unit 08.

## Required tests

- **Criterion 10** (`// trace: ENG-12 SAF-19`): for a genotype outside its space, the evaluator behind `InSpace` is not called, the evaluation is the fault `infeasible`, and the report of a generation that holds such a candidate counts it under that kind. A genotype inside reaches the evaluator behind, and has its answer.
- **`fault_in_front` of `InSpace` names the fault that `evaluate` gives** (`// trace: EVL-11`), as a property test over generated spaces and genotypes, inside and outside. For a genotype inside, the call is passed on: with a `Mapped` behind, the fault of its mapping is named.
- **The generator of that test** (`// trace: VER-20`): a test counts what it makes, and fails without a genotype outside by its length, one outside by a value, one inside, and one inside for which the evaluator behind names a fault.
- **Stated answers** (`// trace: EVL-10 ENG-15`): one test for each refusal of the first row of the table, with the field that the error names; an answer at `MAX_OBJECTIVES` values is made, and one beyond is refused; a tolerance of zero is accepted; `exactly` makes what `within` makes with a tolerance of zero, which a test of the module reads from the private fields, because no public method reads an answer.
- **The stop handle** (`// trace: ENG-16`): a new handle is not requested; a clone sees the request of the other; a second request changes nothing; a request made on another thread is seen.
- **The run options:** the default has no time limit, no stop handle and a history step of 1; each method sets its field and no other.
- **The errors** (`// trace: ENG-14`): each variant has a message that names what was refused and what to do; the message of `FloatEnvironment` holds its three statements; each of the two variants of a stated answer is made with its named fields and gives each back, and its message shows the candidates, what was stated and what came back; a candidate whose `Debug` form has 200 characters is printed whole, and one of 201 is cut after 200 and is whole in the field; `setting()` and `cause()` give back what a `BuildError` was made with, for each of the three causes.
- **`Outcome` has no comparison** and no way to be made outside the crate: a test asks the compiler whether the type has the trait, as the first milestone does it for a fitness.
- **The exports of the facade** (`// trace: ARC-11`): a test names each public item of the four crates through the root of `gefe`. The request holds that list against the roots of the four crates, item by item.
- **`Send` and `Sync`:** the one test of the crate, with its public types. `Stop` is both.

## Required documentation

The API documentation of every item. For `better`, in its first lines: that the evaluator has to give a fitness for each of the two candidates, and to rank the first before the second, so that a fault of either differs. For `check_evaluations()`, in its first line: that every count of evaluations in an outcome belongs to completed generations, and that a run which was stopped before its first generation was completed states zero although it may have called the evaluator. For `stated_answers()`, in its first line: that it is the number of answers that were stated, and that such a run may not have evaluated each. For `seed()`: that it is the seed that the search named when the run started, as the driver read it, and that for a search of gefe, which draws from the seed that it names, it is with the definition what repeats the run. For `generation()`: that it is `None` for a run that completed no generation, and for no other. For `RunError`: the table from variant to kind, as the RFC has it under "The errors", with the two system faults of the run layer that it names (A7), and that a candidate is cut after 200 characters. For `GaError`: why a driver has an error of its own. For `Outcome`: why it has no comparison, and that the times are no part of what two runs are compared by. For `InSpace`: that the evaluator behind is not reached for a genotype outside. For each constant: its kind, and what sets its value. The first page of the crate: that a program names this one crate, and where each group of items comes from.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 10. A genotype outside its space is not evaluated: it has the fault `infeasible`, and the fault is counted | `python3 tools/gate.py test`: the tests of the module `space` of `gefe` |
| The crate has no dependency outside gefe at run time, and its documentation builds without a warning | `python3 tools/gate.py rules`; `python3 tools/gate.py deny`; `python3 tools/gate.py docs` |
| The workspace is whole | `python3 tools/gate.py prepush`, and the run of `push.yml` on the three platforms |

## Prohibited shortcuts

As in the README, and: no public field that the RFC shows as private; no `PartialEq` on `Outcome`; no constructor of `Outcome` or of `History` outside the crate; no stated answer that is made without its checks; no public method that reads a stated answer; no `StatedAnswer` and no array of evaluations in a variant of an error; no message that prints a whole candidate; no variant of an error that the RFC does not name; no variant of `RunError` for what the builder refuses; no item of another crate under a second name, and none that is left out of the root without a word.

## Modules and boundaries

As in the README. Each type is in the module that the RFC's table names for it, and is exported from the root of the crate. `gefe` is the one crate that exports an item of another.

## Compatibility

As in the README. `RunOptions`, `RunError`, `BuildError`, `GaError` and `BuildCause` are not exhaustive, so that a later release can add to them. The two ceilings of the history and of the stated answers are fixed with release 0.1.0, and can be raised later and never lowered.

## Security

Threats TH-26 and TH-30. No value that is not finite reaches an evaluator through `InSpace`. An error prints a bounded part of a candidate: a genotype can be a million numbers long.

## Known risks

- **A stated answer cannot be read from outside the crate,** and has no comparison. The drivers of units 06 and 07 read it inside the crate, and fill the fields of an error from it. A test outside the crate that needs what was stated keeps its own copy.
- The constants of this unit are refused against in units 06 and 07, and the tests that name each limit by its trace name are there and in unit 10. A test of this unit that holds a limit names it too.
- No driver exists in this unit. The test of criterion 10 that reads a report drives one generation with `step` of `gefe-core`.
- The tests of the crate run under the interpreter from this unit on.

## Required evidence

As in the README, and: the list of the public items of the crate, each with the place of the RFC that names it; the list of the items of the four crates, each with its export.

## Form of the review request

As in the README.
