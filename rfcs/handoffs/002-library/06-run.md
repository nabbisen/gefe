# Unit 002/06 — `gefe`: the driver `run`

## Purpose

Stated answers, and the driver that runs a search to a stop on one thread: the loop in its eight steps, what it refuses before anything is evaluated, the time limit and the stop request, the two checks of an evaluator, and the outcome with its history. Afterwards a search of gefe's own or of a caller's is run to a stop with its limits held by the driver, an evaluator that contradicts itself or the caller's statements ends the run with an error, and the outcome says how the run was checked.

## Background

`crates/gefe/` has the types of unit 05, and nothing that runs. `Outcome` and `History` have their readers, and nothing outside the tests makes either. `StatedAnswer` does not exist: the driver is its first reader, so it comes with this unit. `FaultCounts` of `gefe-core` has `none()` and `checked_add` since unit 03. The kernel drives one generation with `gefe_core::step`, which makes no check evaluation and knows no limit. `gefe_engine::Limits` has `check_first_batch`, which asks the search for its first batch, and `check`, which reads the last report. `gefe_math::float_environment_is_default` is the check of the floating-point environment. The tests of `joint-tests` drive a search with a loop of their own, `joint-tests/src/driver.rs`, which is no driver of gefe.

The outcome of the first milestone left as its first debt that nothing makes the check of the first batch impossible to forget. A driver holds the loop, and with it that check.

Unit 01 tried the points of the design that this unit builds on one thread: the walk of the sample, and the checks before each evaluation. Where its review changed the RFC, the RFC as it now stands is what is built.

## RFC and requirements

- RFC 002, section "The drivers", but for "Steps 5 and 6 on threads"; "Options, the stop handle and stated answers", the table of rules; "The outcome"; "The errors"; the points A1 to A7 and A11; "What the units are told beyond the tables", the points on where a lint is silenced and on the rule of the sample; "Decided by the owner", the rows on criterion 19 and on the seed, and what the same reading changed; "Units of work", the point "A type comes with the unit that first uses it"; "What the reading of the development team changed". [Execution](../../../docs/src/design/execution.md), section "Drivers": the loop, what a driver guarantees, the outcome. [ADR-0047](../../../docs/src/adr/0047-the-check-sample.md), points 2 and 4.
- Acceptance criteria 4, 5, 6, 7, 9, 16, 17 and 19 of M2, each in sequence. The first debt of the first milestone.
- Requirement rows: ENG-16, EVL-10, EVL-11, REP-12, TEL-02 for time, TEL-03, SAF-25; JOB-02, by the time limit and the stop of a run; and of the rows that are met again: ENG-15, EVL-05, REP-13, REP-15.
- Records: [ADR-0005](../../../docs/src/adr/0005-engine-control.md), [ADR-0008](../../../docs/src/adr/0008-faults-and-errors.md), [ADR-0016](../../../docs/src/adr/0016-observation-and-telemetry.md), [ADR-0029](../../../docs/src/adr/0029-code-policies.md), [ADR-0037](../../../docs/src/adr/0037-evaluator-checks-and-isolation.md), [ADR-0044](../../../docs/src/adr/0044-a-search-that-ends.md), [ADR-0047](../../../docs/src/adr/0047-the-check-sample.md), [ADR-0048](../../../docs/src/adr/0048-what-the-checks-do-not-find.md).
- Threats: TH-02, TH-26, TH-29, TH-30, TH-48.

## What changes

`crates/gefe/`: the module `answers`, with its tests; the module `outcome`, by what makes an `Outcome` and a `History`; the root of the crate, by the export of `StatedAnswer`; the module `run`, and below it the private modules for a batch in sequence, for the two checks and for the clock, each with its tests; `tests/public_types.rs` where a public type is added. `CHANGELOG.md`.

Reviewed before the main branch: no.

## What must not change

As in the README. The types of unit 05 are not changed, but for what only this unit can fill: how an `Outcome` and a `History` are made inside the crate. The four crates of the core layer are not changed. `step` stays what it is.

## Required implementation

Data structures first.

1. **The clock,** behind a private trait: the driver reads the elapsed time from it, compares it with the limit, and adds nothing to it. The one place of the crate that reads a clock is the private module of the clock under `run`, in its form for a real run, with an `#[expect]` and the reason of ADR-0029. **The check of the floating-point environment,** through a private function in the same way, so that a test gives the values of a changed environment. No public item takes either.
2. **`StatedAnswer<G>`,** in the module `answers`: `exactly`, `within` and `better`. `exactly` is `within` with a tolerance of zero. A stated answer has no method that reads it: the driver reads it inside the crate, and an error that is about one holds the candidates and what was stated in fields of its own. What is refused when an answer is made is the first row of the RFC's table of rules: no value; more values than `MAX_OBJECTIVES`; a value or a tolerance that is not finite; a negative tolerance. **`run`,** with the signature of the RFC: a search, an evaluator, the limits, the options, the stated answers and an observer. A genotype is `Clone` and `Debug`.
3. **Step 1, what is refused before anything is evaluated,** in the order of the RFC's table, each with its error. Where several hold, the error is the first. The environment is checked before the search is first asked. **The seed is read once,** as the first thing of step 1, by `Search::seed`, and the driver keeps that value for the run: every sample is drawn from it, and the outcome states it. The number of reports that a run keeps is `L / s + 1`, and one more where `s` does not divide `L`.
4. **Step 2, the stated answers,** by the table of rules of the RFC: in the order of the slice, a pair in the order of its two candidates, with a look at the stop request and at the clock before each evaluation. An answer of any form differs where the evaluator gives a fault for a candidate of it: a pair differs where either candidate has a fault, although the order of the kernel puts a valid candidate before an invalid one. A fitness with another number of values than the evaluator has objectives is an error of its own, `AnswerFitnessWidth`, for an answer of any form: no `tell` sees the evaluation of a stated answer, so the driver looks at the number of values itself, as each evaluation comes back and before anything is compared. Of a pair, a first candidate with such a fitness ends the checking before the second is evaluated. The first answer that differs, or whose fitness has another number of values, ends the checking, and is the error: `AnswerDiffers`, `OrderDiffers` or `AnswerFitnessWidth`, with the fields that the RFC names, filled from the answer. A run that is stopped here ends as `stopped`, and has completed no generation.
5. **Steps 3 and 4.** Before a batch: a limit that the run counts, or a search without a further generation, ends the run as `completed`; otherwise a stop request ends it as `stopped` with `cancelled`; otherwise a time limit that has passed, as `stopped` with `time_limit`. **An empty batch where one is due,** the first batch or a later one where the last report announced candidates: the driver tells the search an empty list. Where the search answers with `BrokenInvariant`, that is the error, as `RunError::Protocol`. In every other case the error is `RunError::EmptyBatch`, with the generation that was due. **A later batch of another size than the last report announced,** and not empty: `RunError::BatchSizeDiffers`, with the generation, the size that the report announced, and the size of the batch. The driver passes on no error of the kernel for a `tell` without an `ask` or for the size of a batch.
6. **Steps 5 and 6 in sequence.** The sample is chosen before the batch is evaluated, by the rule of ADR-0047, with the calls of `fault_in_front` that it needs, and the stop request and the clock are looked at before each candidate that the choice looks at. In a later batch the index is the first draw of the stream of `Purpose::CheckSample` for that generation, from the seed that the driver read in step 1. The driver takes the items in the order that the RFC gives a worker: the first evaluations of the sample, then the second ones, then every other candidate. So `run` does not call the evaluator in the order of the batch (A5). Before each item it looks at the stop request and at the clock.
7. **Step 7, when a batch does not end as usual:** the order of the RFC's six points holds in `run` as on threads. A panic of the evaluator passes through. A difference that was seen never becomes an outcome: the driver compares also in a batch that was cut short, for every candidate that has both of its answers. A batch that is whole is told, with whatever `tell` refuses. A fitness with another number of values than the objectives has no check of its own: where the two evaluations of a candidate differ in it, they differ, and where they agree in it, `tell` refuses the batch for the first evaluation.
8. **Step 8.** The evaluations of the first list are told to the search. The report goes to the observer, and into the history if the history keeps it, with the elapsed time beside it.
9. **The outcome,** made by what this unit adds to the module `outcome`, with the seed that the driver read, with the fault counts of the run, which the driver sums from `FaultCounts::none()` over the report of every completed generation with `checked_add`, and with the two counts as ADR-0047 defines them: the check evaluations of the stated answers are counted with the first generation that the run completes, and a run that completed none states zero and names no generation.
10. **A sum of fault counts that would pass 64 bits** cannot be reached: a report holds the evaluations of the run in 64 bits, and no candidate has two faults. The branch returns a broken invariant, `RunError::Protocol` with `ProtocolError::broken_invariant`, and no outcome.

## Required tests

Tests of the module `run`, on the test's clock. Each row of a table of the RFC has a test that names the row.

- **Step 1** (`// trace: ENG-15 LIM-time-limit LIM-stated-answers`): one test for each row of the table of refusals, and for each pair of neighbours a test that the earlier row wins. Nothing was evaluated, and for each row above the two of the first batch the search was not asked. The time limit is accepted at its ceiling, and refused at zero and one nanosecond beyond. As many stated answers as their ceiling are accepted, and one more is refused.
- **The first debt** (`// trace: INV-04`): an evaluation limit below the first batch is refused by `run` before anything is evaluated, and the evaluations of the search never exceed the limit, for generated limits.
- **Stated answers as they are made** (`// trace: EVL-10 ENG-15`): one test for each refusal of the first row of the table, with the field that the error names; an answer at `MAX_OBJECTIVES` values is made, and one beyond is refused; a tolerance of zero is accepted; `exactly` makes what `within` makes with a tolerance of zero, which a test of the module reads from the private fields, because no public method reads an answer.
- **Criterion 9** (`// trace: LIM-history TH-26`): a run that keeps as many reports as the history may hold is accepted, and one that would keep one more is refused before it starts; `HistoryTooLong` holds the number of reports, the ceiling and the smallest step that fits; a run with that step is accepted; the number of reports against a slow count, for limits and steps around a multiple.
- **Criterion 4** (`// trace: ENG-16 REP-12 INV-07`): a stop request at every look of a short run, and a time limit at every reading of the test's clock, each leave a whole number of generations and the status `stopped`, with `cancelled` or `time_limit`. A run stopped at generation `n` equals a run limited to `n`, as a property test. A handle that was requested before the run gives `stopped` and no generation. A second request has no effect.
- **Criterion 5** (`// trace: ENG-16`): a count limit that holds at the same check as a stop request, and as a time limit, ends the run as `completed`, with the reason of the count limit.
- **Criterion 6** (`// trace: TH-29 SAF-25`): a panic of the evaluator reaches the caller with what it carried, from a first evaluation, from a second one and from a stated answer. It becomes neither an error nor an outcome, and the caller's stop handle is not set.
- **Criterion 7** (`// trace: REP-15 TH-48`): with the values of a changed environment the run ends with `FloatEnvironment`, gives no outcome, and has not asked the search.
- **Criterion 16** (`// trace: EVL-10`): the answers are evaluated before the first batch is evaluated, in their order. One test for each row of the table of rules: a value that differs; one within the tolerance and one beyond it; a stated zero that is met by a zero of either sign; a fault where values were stated; `better` that holds, that is the other way round, and that ties by values; a pair of which the first candidate has a fault, of which the second has one, and of which both have one, each of which differs, with `OrderDiffers` and both evaluations; a fitness with another number of values than the objectives, which is `AnswerFitnessWidth` and neither a difference nor an error of the protocol, for an answer with values and for either candidate of a pair, with the place, the candidate and the two numbers, and for the first candidate of a pair with no evaluation of the second; a pair of which the first candidate has a fault and the second such a fitness, which is `AnswerFitnessWidth` for the second; a candidate with a fault in front, which is evaluated like any other. The error shows the place, the candidate or the two candidates, what was stated and what came back, each in its named field, and the run did not start.
- **Criterion 17, in sequence** (`// trace: EVL-11 EVL-05`): an evaluator that counts its calls, one that draws random numbers of its own and one that keeps a value in its thread are each found in the first batch, with `SecondAnswerDiffers` and both answers. Each case of the record: a candidate whose answer is a fault, which has to be the same fault; a batch in which the evaluator is reached for no candidate; a candidate outside its space, which is not chosen; a panic in a second evaluation; a stop request and a time limit that are seen before one. An evaluator that names a fault in front and gives another answer ends the run with `FaultInFrontDiffers`.
- **The sample against its rule** (`// trace: EVL-11 LIM-first-batch-checks`), computed a second way in the test: the first candidates of the first batch for which the evaluator is reached, up to `FIRST_BATCH_CHECKS`, and fewer where there are fewer; in a later batch the index that the stream of the generation draws, the walk past candidates with a fault in front, the first of the batch following its last, and its end at the index that was drawn. An evaluator that records its calls sees, in each batch, the first evaluations of the sample, then the second ones, then the other candidates in the order of the batch.
- **Criterion 19** (`// trace: EVL-10 EVL-11`): the outcome states both counts, also when either is zero. The count of check evaluations is the one that the batches give, for generated definitions, as a property test. A run that completed no generation states zero check evaluations, whatever it had evaluated by then, and a test shows it: for a run that was stopped among the stated answers, and for one that was stopped inside the first batch. `generation()` is `None` for these runs, and for no other. An evaluation limit bounds the evaluations of the search. For a run that completed a generation and was not stopped inside a batch, the number of calls to the evaluator is the evaluations of the search plus the check evaluations, as the plan now words the criterion.
- **The seed is read once** (`// trace: EVL-11`): with a search of the test's own that names another seed at each call, the sample of every later batch is the one that the first value gives, computed a second way in the test, and `Outcome::seed()` is that value: the seed in the outcome is the one that the samples were drawn from. With an `Engine`, the outcome states the seed that the engine was built with.
- **Each point of step 7, in sequence:** a panic before everything else; an answer that differs before a stop; a batch that was cut short, which is abandoned and never told; in a whole batch, what `tell` refuses. Two evaluations of a candidate of the sample with two numbers of values are `SecondAnswerDiffers`. Two with the same wrong number are what `tell` refuses for the first evaluation, as `RunError::Protocol`, and so is a wrong number for a candidate outside the sample.
- **An empty batch and a batch of another size:** for the first batch, and for a later one where the last report announced candidates, with searches of the test's own: one that answers the empty list with `BrokenInvariant` gives `RunError::Protocol` with that error; one that accepts the empty list, and one that answers with another error, give `RunError::EmptyBatch` with the generation that was due, which is 0 for the first batch. A later batch of another size, and not empty, gives `RunError::BatchSizeDiffers` with the generation, the size that was announced and the size of the batch. No outcome has the status `completed` and no generation.
- **The outcome and the history:** the history keeps generation 0, the multiples of the step and the last completed generation, with one entry of `times()` for each; the observer gets every report, in order; the fault counts of the outcome are the sum of those of every report of the run, kind by kind, also where the history keeps not every report. The sum that would pass 64 bits is a broken invariant: a test of the function that sums holds it with counts that are doubled until they pass.
- **The generators** (`// trace: VER-20`): each has a test that counts what it makes.

## Required documentation

The API documentation of `run`. In its first lines, for an evaluator that prints or counts: that the evaluator is not called in the order of the batch, because the candidates of the sample come first, then those again, then the others. After them: the loop in words that a user can follow, what is refused and in which order, what each error means and what to do, that a time limit is overrun by the evaluations in progress, that nothing inside the process ends an evaluation that does not return, that a started search is refused and can be driven on with `step`, and that the seed of the search is read once, and the outcome states the one that the samples were drawn from. `StatedAnswer`: each of the three forms with an example, and for `better`, in its first lines, that the evaluator has to give a fitness for each of the two candidates, and to rank the first before the second, so that a fault of either differs. It states the rule of the sample and the fixed number: the RFC has them stated in three places, and this is the first.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 4, 5, 6, 7, 9, 16, 17 and 19, each in sequence, with the text that the plan has for each | `python3 tools/gate.py test`: the tests of the module `run` of `gefe` |
| The first debt of the first milestone: the limits are the driver's to hold | `python3 tools/gate.py test`: the tests traced as `INV-04` |
| The workspace is whole | `python3 tools/gate.py prepush`, and the run of `push.yml` on the three platforms |

## Prohibited shortcuts

As in the README, and: no public clock, and no reading of the clock outside its one place; no point in time that is computed; no check that is left out for a search or an evaluator of gefe's own; no switch for the checks; no check evaluation that a report counts; no error that is made of a panic; no outcome after a difference was seen; no test that sleeps; no stated answer that is made without its checks; no public method that reads a stated answer; no check of the number of values of a second evaluation beside the comparison and `tell`; no error of the kernel passed on for an empty batch but `BrokenInvariant`; no fault counts that are summed from the history, or with an addition that wraps.

## Modules and boundaries

As in the README. The loop is written so that `run_parallel` shares it: unit 07 adds a batch on threads below the module `run`, and nothing of the loop a second time.

## Compatibility

As in the README. From release 0.1.0 on, the rule of the sample and the fixed number are part of what a version line promises.

## Security

Threats TH-02, TH-26, TH-29, TH-30 and TH-48. What fails closed is the list of the RFC under "Security and operation": each ends the run with an error and without an outcome.

## Known risks

- The `#[expect]` of the clock is the one that the RFC names for the crate. A second place that seems to need one is a question to the architect. The request lists the line.
- The last sentence of criterion 19 is decided: the plan words it for a run that completed a generation and was not stopped inside a batch, and asks for zero where none was completed (ADR-0048). The first lines of the documentation of the two counts are unit 05.
- The seed is read as the first thing of step 1, before any refusal, as the RFC has it: a run that step 1 refuses has read it, and nothing else of the search.
- **A total of faults beyond 64 bits** is `RunError::Protocol` with a broken invariant, as the RFC has it under "Changes of the kernel": point 10. It is the one branch of the driver that no test reaches through a run, and the README's rule for a branch that cannot be reached holds for it.
- The generation of `EmptyBatch` and of `BatchSizeDiffers` is that of the batch which was due, as the RFC writes it at the two variants.
- With one thread a second evaluation is on the thread of the first. The request says what the test in sequence shows for the evaluator that keeps a value in its thread.
- Whether a batch that a stop cut short had already met a difference depends on the moment of the stop, as the RFC says below step 7. A test brings the stop about at a look that it names, and holds nothing that depends on time.
- The tests run under the interpreter. A run of a test is kept short there by a stated number.

## Required evidence

As in the README, and: for each row of the RFC's tables under "Options" and "The drivers", the test that holds it; among the lines changed on purpose, the order of the refusals of step 1, each comparison of a count or of a time, and the rule of the sample.

## Form of the review request

As in the README.
