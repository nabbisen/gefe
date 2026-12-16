# Unit 001/07 — `gefe-engine`

## Purpose

The standard engine with its three schemes, tournament selection, the two standard variations, and the limits that a run counts. Afterwards a search over any genotype can be built and driven with `step`, and ended by a limit.

## Background

`gefe-core` is complete for this milestone. `gefe-engine` is an empty library that depends on `gefe-core`, and on nothing else. It does not know `gefe-ga`: its tests and the examples of its documentation use plain vectors and a small operator of their own.

## RFC and requirements

- RFC 001, sections "`gefe-engine`" and "Limits". Core Model, sections "The standard engine" with "What is refused when an engine is built", "One generation" and "Limits", and "Invariants".
- Acceptance criteria 4, 6 and 7 of M1.
- Requirement rows: ARC-05, ENG-01 to ENG-09, ENG-14, ENG-15, ENG-20, GA-06, REP-02, REP-11, SAF-21, SAF-26.
- Records: ADR-0005, ADR-0006, ADR-0022.
- Threats: TH-26, TH-31.

## What changes

`crates/gefe-engine/`: the modules `engine`, `scheme`, `tournament`, `variation` and `limits`, each with its tests; the test-only module with the configuration of the property tests; the manifest, with `proptest` as a dependency of development. `Cargo.lock`. `CHANGELOG.md`.

Reviewed before the main branch: no.

## What must not change

As in the README. `gefe-core` is not changed, but for the trait `Vary`, whose `vary` takes the first parent by itself, as RFC 001 has it. Where the engine needs something else of it that is missing, stop and ask.

## Required implementation

Data structures first.

1. **`Config`** and **`Scheme`**, both non-exhaustive, with `Config::new`.
2. **`Engine<G, I, S, V, C = ()>`**, with `new`, `with_collector` and `collector`. It holds its population as a `Ranking`, one batch, the champion, its counters and the collector, and nothing that grows with the generations.
3. **`Search` for the engine**, by the steps of "One generation":
   - the stream of a slot is `root.for_purpose(purpose).derive(generation).derive(slot).stream()`, with the purpose of initialization in generation 0 and of variation afterwards;
   - the parents of a child are asked one after the other, through `Ranking::choose`, from the stream of its slot, and the variation draws from the same stream;
   - identifiers are given in the order of creation;
   - the next population is formed by the scheme, and ranked;
   - the champion is updated by the rule of the Core Model.
4. **`tell` builds everything of the new generation first, and puts it in place last.** It checks the whole batch before it changes anything, and before the collector is offered anything.
5. **The report** comes from the two builders of `gefe-core`. A refusal of theirs is passed on. From then on the engine is broken: `ask` returns an empty batch, and every `tell` returns the same error.
6. **`Tournament`**, **`Cross`** and **`MutateOnly`**, each built by a constructor, none with a public field.
7. **`Limits`**, as the RFC has it: `through_generation`; the three optional limits, each a plain number and a result; the four readers; `check_first_batch`; `check`, which takes one report and nothing else. `check` passes the numbers that it read to a private function that decides, so that the tests beside the code can try that function with numbers near the ceilings: a report with such numbers cannot be made outside `gefe-core`. The evaluation limit holds when the evaluations plus the next batch would exceed it, and an overflow of that sum counts as above the limit.
8. **The ceilings** as the public constants `MAX_POPULATION`, `MAX_OFFSPRING` and `MAX_TOURNAMENT_SIZE`, at the provisional values of the RFC. Unit 10 sets their values.
9. **The number of the generation** is a counter of the engine's own, from which it derives its streams and decides that it has no further generation.

Counts are 64 bits wide. A position in the population is a `usize`, and never enters a report.

## Required tests

One property test for each invariant, each with its trace line. The genotype of these tests is a plain vector.

- **Invariant 4, bounded evaluations** (`// trace: INV-04 ENG-07 LIM-evaluations`): the evaluations of a run never exceed its evaluation limit, under each scheme. The tests of this crate drive the engine with a small loop of their own, which calls `check_first_batch` and `check` as the Core Model describes it. The loop of `joint-tests` is unit 09, and this crate cannot use it.
- **Invariant 5, elitism** (`// trace: INV-05 ENG-09`): under `Plus`, and under `Generational` with at least one elite, the first individual never ranks after the first of the generation before. The champion is valid and never ranks after an earlier champion, under each scheme, with populations in which some or all candidates are invalid.
- **Invariant 6, state changes in `tell` only** (`// trace: INV-06`): any number of calls of `ask` returns the same batch and changes nothing that can be observed.
- **Invariant 7, replay** (`// trace: INV-07 REP-02`): two engines with the same definition are identical generation by generation. A run that is stopped after generation `n` equals a run with the generation limit `n`.
- **Invariant 8, independence of the driver** (`// trace: INV-08 REP-11`): the reports are the same when the batch is evaluated in a changed order and the evaluations are told in the order of the batch.
- **Invariant 10, bounded state** (`// trace: INV-10 ENG-20`): with a genotype type that counts how many of its values exist, the count after every generation is at most what the configuration allows: the population, one batch and the champion. The largest count at any moment is held too: `tell` copies no genotype.
- **Invariant 11, identifiers** (`// trace: INV-11`): unique within a run, and increasing in the order of creation.
- **Invariant 12, collector** (`// trace: INV-12`): a collector is offered every evaluated individual exactly once, in the order of identifiers, and never one of a batch that was refused.

And:

- **Each scheme against a slow statement of its rule**, written in the test: which individuals form the next population.
- **The table of refusals**, one test for each row that concerns this crate (`// trace: ENG-15`), with the variant and the field: population, offspring and the size of a tournament at zero and above the ceiling; `elites` not below `population`; `Comma` with `offspring` below `population`; a variation that asks for no parent, and for more than `population`; an evaluation limit and a stagnation limit of zero; a target that is not finite; an evaluation limit below the first batch.
- **Each ceiling at its value and one beyond** (`// trace: LIM-population LIM-offspring LIM-tournament`): accepted at the ceiling, and refused one beyond. The test builds the engine and does not run it.
- **Every wrong call of the protocol** (`// trace: ENG-14`), each with the comparison of what can be observed before and after: the population, the champion, the number of the generation, the next batch, and what the collector was offered. `tell` when nothing was asked; a batch that is too short and one that is too long; a fitness of the wrong width; `step` with an evaluator of another number of objectives, of another name, and of another direction; `tell` and `step` after the last generation.
- **The end of the range** (`// trace: LIM-generations`): the tests beside the code set the counter of an engine to the last generation. `ask` then returns an empty batch, and `tell` and `step` are refused with `NoFurtherGeneration`. The test says that it ran no search of that length.
- **A broken engine:** a refusal of a builder of the report, brought about by the tests beside the code, is returned by `tell`, and by every `tell` after it, and `ask` returns an empty batch from then on.
- **The checks of the engine**, each brought about by the tests beside the code, with what a broken engine does from then on: identifiers that run out; a batch whose parents are not those of its candidates; a population from which no parent can be chosen; a report with another number than the engine counted.
- **Parts that panic:** a collector that panics leaves an engine that is broken, and that offers nothing a second time. An initializer that panics while a batch is made leaves no half of a batch.
- **`Limits::check`** (`// trace: ENG-07 LIM-generations LIM-evaluations LIM-stagnation`): each row of the table "Holds when"; among them `search_ended` for a report with a next batch of 0, which the tests beside the code make with a search of their own that ends by its plan; the order when several hold; that it is the same for the same report, whatever was called before; and, through the private function, the comparison of each limit with numbers near its ceiling.
- **`Send` and `Sync`**: the one test of the crate, with its public types: for a type with parameters, with parameters that are both.
- **`Tournament`**: it draws its ranks with `draw`, one after the other, and returns the best of them. The number of draws is its size.
- **`Cross` and `MutateOnly`**: with a chance of 0 the child is a mutated copy of the first parent, and with 1 a mutated crossover. One draw decides, in every case. Given no second parent, `Cross` returns a mutated copy of the first and makes its draw; neither of the two panics for any number of others.

## Required documentation

The API documentation of every item. The example of the crate builds its engine from the objectives that its evaluator states. For `Limits`: that the generation limit is the number of a generation and not a count, with one example. For each scheme: what the next population is.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 4, in part. Invariants 4 to 8 and 10 to 12 each have a property test that names it. Invariant 8 is tested here by evaluating a batch in a changed order | `python3 tools/gate.py test`: the tests traced as `INV-04` to `INV-08` and `INV-10` to `INV-12`, as the page of traced tests lists them |
| 6. Every wrong call of the protocol is refused with its typed error, and changes nothing that can be observed | `python3 tools/gate.py test` |
| 7. Every setting that the Core Model lists as refused is refused, with an error that names the field. Each ceiling is accepted at its value, and refused one beyond where a value beyond can be stated. The limits on generations, evaluations and stagnation are compared with numbers near their ceilings, in a test that runs no search of that length | `python3 tools/gate.py test` |
| The crate builds without the standard library, and does not depend on `gefe-ga` | `python3 tools/gate.py nostd`, `rules` |

## Prohibited shortcuts

As in the README, and: no stream that is shared between two slots; no draw outside the stream of a slot; no sort beside `Ranking::sort`; no lookup of a rank beside `Ranking::choose`; no report that the engine fills in by itself.

## Modules and boundaries

As in the README. The engine contains no detail of any representation. It does not export `Ties`, or any other item of `gefe-core`, a second time.

## Compatibility

As in the README. The order of the draws of a generation is part of the reproducibility promise.

## Security

Threats TH-26 and TH-31. Each ceiling holds alone: what two sizes need together is not bounded in M1, and the documentation of the constants says so.

## Known risks

- A test at the ceiling of the population must not allocate a population: it builds the engine, which allocates nothing before the first `ask`. If the engine cannot be built that way, stop and ask.
- The test of invariant 10 counts values, not bytes. It shows that nothing accumulates, and not how much memory a run needs.

## Required evidence

As in the README, and: the page of traced tests as the generator wrote it.

## Form of the review request

As in the README.
