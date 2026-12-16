# Unit 001/06 — The protocol and the report

## Purpose

The trait of a search, `step`, the check of a batch, the generation report with its two builders, and the stop reasons. Afterwards a search of gefe's own or of a caller's can be written and driven one generation at a time, and every report agrees with itself and with the report before it.

## Background

`gefe-core` has the vocabulary of unit 05. No engine exists yet, so the tests of this unit drive a small search that is written in the tests.

## RFC and requirements

- RFC 001, section "The protocol and the generation report". Core Model, sections "The search protocol", "The generation report" and "How a run ends".
- Acceptance criterion 6 of M1, and criterion 4 in part: invariant 3, and invariant 2 for the fields of a report.
- Requirement rows: ENG-05, ENG-08, ENG-12, ENG-14, TEL-01, SAF-19, SAF-22, SAF-26.
- Records: ADR-0005, ADR-0008, ADR-0016, ADR-0044.
- Threats: TH-29, TH-31.

## What changes

`crates/gefe-core/`: the modules `search`, `report` and `stop`, each with its tests. `CHANGELOG.md`.

Of earlier units, by what the reviews of this one found: in `error`, the messages of `BrokenInvariant` and of `NoFurtherGeneration` with their documentation; in `objective` and `ranking`, one function each for the crate, through which a report reads the directions of a ranking; in `generators`, the helper that counts what a generator makes, which three test modules share; and the configuration of the property tests, in `gefe-core` and in `gefe-math`, which bounds how often a value is drawn again.

Reviewed before the main branch: no.

## What must not change

As in the README. The modules of units 04 and 05 are not changed, but for what "What changes" names, and for `fault`, which gets the way to count a fault, which only this crate can call. Unit 05 left it out because nothing counted yet.

## Required implementation

Data structures first.

1. **`BatchCounts`**, made only by `BatchCounts::check(objectives, batch, evaluations)`, which takes the pending batch itself. It refuses a batch of no candidates with `NothingAsked`, evaluations of another number than the batch with `BatchSize`, and a fitness of the wrong width with `FitnessWidth`, with the index. The counts hold the best fitness among the valid candidates, `best()`, and the directions that it was found under.
2. **`GenerationReport`**, **`PopulationSummary`** and **`ChampionSummary`**, read through methods under the names of the table of the Core Model. A report has no public field and no way to change it.
3. **`GenerationReport::first`** and **`next`**: they take no objectives, and read the directions from the ranking. They compute the number of the generation, the evaluations, `improved` and `stagnant`, and the summary of the population from the ranking. They refuse with `BrokenInvariant` what cannot be true, in the cases of the RFC: among them, a champion whose fitness is not the better of the fitness of the champion before and the best of the batch. In the report of the generation with the largest number `next_batch` is 0, whatever was given. After a report with a next batch of 0, `next` is refused with `NoFurtherGeneration`. `direction()` gives the direction of the first objective.
4. **The sums that stay at their largest value**: `evaluations` at the largest 64-bit number, `stagnant` at the largest 32-bit number. No counter wraps, in any build.
5. **The summary of a population**: `valid`, `distinct`, `best`, `median`, `worst`, `mean`. The mean is the sum in rank order divided by the count, absent when the sum is not finite, and zero where it would be a negative zero. The median of an even count is the numerically smaller of the two middle values.
6. **`Search`**, with the eight rules of the protocol in its documentation.
7. **`step`**: it compares the objectives of the search and of the evaluator first, asks, evaluates in order, and tells. A difference is `ObjectiveCount`, or `ObjectiveMismatch` with the index. It makes no check evaluation. A panic of the evaluator passes through.
8. **`StopReason`**, with its seven reasons, and **`Status`**, each with `as_str()`, and `StopReason::status()`.

## Required tests

- **Invariant 3, counts add up** (`// trace: INV-03 TEL-01`): for generated sequences of batches, in every report `batch.valid` plus the faults equals `batch.evaluated`, and `evaluations` is the sum over the generations so far.
- **Invariant 2 for a report** (`// trace: INV-02`): no field of a report holds a value that is not finite, for generated populations, with all invalid and with values whose sum is not finite among them.
- **`BatchCounts::check`** (`// trace: ENG-14`): a batch of no candidates; a batch that is too short and one that is too long; a fitness that is too narrow and one that is too wide, with the index of the first; a fitness of no values. The best fitness of a batch against a slow statement, in both directions and with more than one objective; none for a batch of faults alone. The counts add up to the size of the batch. Each count is at most the length of a list, so their sum stays inside 64 bits, which the review of unit 05 asked this unit to hold.
- **The builders against a slow statement of each rule**, written in the test: `improved`, `stagnant`, `evaluations`, and each field of the summary. Among the cases: a generation 0 without a champion, where `stagnant` is 1; a first champion, which counts as an improvement; an even and an odd count for the median, in both directions; one valid individual; none.
- **The end of the range** (`// trace: LIM-generations LIM-stagnation LIM-evaluations TH-31`): a report whose counters are set near the end by the tests beside the code. The report of the largest generation has a next batch of 0; `next` is refused with `NoFurtherGeneration` after it, and after any report with a next batch of 0; `stagnant` and `evaluations` stay at their largest value. No search of that length is run, and the test says so.
- **`BrokenInvariant`** (`// trace: ENG-14`): one test for each case of the RFC. Of the population: in `next`, a ranking under another number of objectives, and under another direction; a fitness of another width; more individuals than were evaluated. Of the batch: counts that were checked under another number of objectives, and under another direction; in `next`, another size than was announced. Of the champion: one without a fitness; one with a fitness of another width; none where the report before had one; none where the batch has a valid candidate; one where no candidate was valid so far; none where the population has a valid individual; one that is worse than the champion before; one that stays where a candidate of the batch was better; one that is better than every candidate so far, in generation 0 and later; one that is worse than the first individual of the population, also where that population has several valid individuals and the champion lies between them, and where it is worse in a second objective alone. Each case alone, so that the check that refuses is the one that the test names. One test holds that the list of the checks in the tests is the list of the code.
- **The generators of these tests** (`// trace: VER-20`): each has a test that counts what it makes, as the README asks: among the classes, a population without a valid individual, a mean that is absent beside valid individuals, a mean that would be a negative zero, a first champion after generation 0, a champion that is no longer in the population, a champion that is replaced by another individual of the same fitness, a batch without a valid candidate after there is a champion, and two batches of different sizes in one run.
- **`step`**, with a small search of the tests:
  - another number of objectives, another name, and another direction are each refused before the search is asked and before anything is evaluated, and the search is afterwards as it was;
  - the evaluator is called once for each candidate, in the order of the batch;
  - a panic of the evaluator is not caught (`// trace: TH-29`);
  - an evaluator that returns a fitness of another number of values than it states objectives is refused with `FitnessWidth`, through `step`.
- **A refused call changes nothing** (`// trace: ENG-14`): for each refusal that the small search can meet, what can be observed before and after is the same. The comparison is code of these tests. Unit 07 writes its own for the engine: tests of one crate are not shared with another.
- **`Send` and `Sync`**: the public types of this unit join the one test of the crate.

## Required documentation

The API documentation of every item. For `Search`: the rules of the protocol. For `step`: that it makes no check evaluation, that the checks of the library's drivers are then the caller's, and that a search driven by hand without limits has no check of its first batch. For the two builders: what they compute, what they take, and what they refuse.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 6, in part. A batch of the wrong size or width, and a difference of objectives, are refused with their typed errors. `BrokenInvariant` is shown through the functions that build a report, with a champion that cannot be true | `python3 tools/gate.py test` |
| 4, in part. Invariant 3 has a property test that names it | `python3 tools/gate.py test`: the test traced as `INV-03` |
| 7, in part. The comparisons near the ceilings of generations, evaluations and stagnation, in a test that runs no search of that length | `python3 tools/gate.py test` |

## Prohibited shortcuts

As in the README, and: no public field on a report; no builder that takes the number of a generation, a flag of improvement or a fitness "before" from its caller; no wrapping and no saturating arithmetic that the RFC does not name.

## Modules and boundaries

As in the README. The small search of the tests stays in the tests: it is no public item.

## Compatibility

As in the README. A report is made only by a search, through the two builders. The formats of M3 keep a history as a record type of their own.

## Security

Threats TH-29 and TH-31.

## Known risks

- The mean of values that are finite can have a sum that is not. The rule for that case is in the Core Model, and has a test here.
- `distinct` compares whole fitness values. With several objectives, two individuals that agree in the first objective and differ in a later one are distinct.

## Required evidence

As in the README.

## Form of the review request

As in the README.
