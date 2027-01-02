# Unit 002/03 — The kernel

## Purpose

The three changes of the kernel that the checks of the drivers need: a search names its seed, the sample has a purpose of its own, and an evaluator in front of another names the fault that it gives by itself. With them, two things of `gefe-core` that the run layer needs: fault counts can be added, and `Debug` of an error shows its message. Afterwards a driver can choose the sample of a batch from the seed of the run, without an answer of the evaluator, code outside `gefe-core` can state the faults of a run, and no result of any search has changed.

## Background

[ADR-0047](../../../docs/src/adr/0047-the-check-sample.md) decided the three points, and nothing of it is built. As the code stands:

- `crates/gefe-core/src/search.rs`: the trait `Search` gives no seed. Its documentation holds the rules of the protocol and an example search, `Walk`. The tests have a small search, `Small`, in `crates/gefe-core/src/search/tests.rs`.
- `crates/gefe-core/src/purpose.rs`: `Purpose` has six variants, with the labels 1 to 6. The label of a purpose is the number of its variant.
- `crates/gefe-core/src/parts.rs`: `Evaluate` has `objectives` and `evaluate`. `Mapped` returns the fault of its mapping in the place of an evaluation. The forms of `Evaluate` for a reference and for a box pass both methods on.
- `crates/gefe-engine/src/engine.rs`: `Engine` holds the root key of its seed, and no function returns the seed. The tests of the limits have a search of their own, `Asks`, in `crates/gefe-engine/src/limits/tests.rs`.
- `crates/gefe-core/src/fault.rs`: `FaultCounts::none()` is visible inside the crate alone, and nothing adds two values. The documentation of the type says that its counts are those of one batch, and that the check of a batch makes them and nothing else. `total()` adds the five counts, which a comment says cannot overflow because their sum is at most the size of a batch.
- `crates/gefe-core/src/error.rs`: `ConfigError` and `ProtocolError` derive `Debug`, and each has a `Display` that is written by hand.

No other type of the repository implements `Search`.

## RFC and requirements

- RFC 002, section "Changes of the kernel", with its points on the review of `Purpose`, on what the trait says, on fault counts that can be added, on what `Debug` shows of an error and on what `Search::tell` says of an empty batch, and the point A8. "The errors", the point "`Debug` shows the message", for the form and its reason. ADR-0047, points 1 to 3 of its decision, and "How it could be misread".
- Acceptance criteria 10 and 17 of M2, each in part: the method by which a candidate outside its space, or without a phenotype, is known as one for which the evaluator is not reached, and the seed and the purpose from which the sample is drawn. Units 05 to 07 show the criteria.
- Requirement rows: EVL-07, EVL-10, EVL-11, REP-03, REP-10, and of the rows that are met again: ENG-12, ENG-14.
- Records: [ADR-0004](../../../docs/src/adr/0004-core-abstraction.md), [ADR-0005](../../../docs/src/adr/0005-engine-control.md), [ADR-0006](../../../docs/src/adr/0006-random-numbers.md), [ADR-0043](../../../docs/src/adr/0043-root-keys-and-purposes.md), [ADR-0047](../../../docs/src/adr/0047-the-check-sample.md), [ADR-0048](../../../docs/src/adr/0048-what-the-checks-do-not-find.md).
- Threat: TH-30.

## What changes

`crates/gefe-core/`: the modules `search`, `purpose`, `parts`, `fault` and `error`, each with its tests and the examples of its documentation. `crates/gefe-engine/`: the module `engine`, by the seed that an engine keeps and returns, and the search `Asks` of the tests of `limits`. Every search that unit 01 left in `joint-tests`, where it left one. `CHANGELOG.md`.

**Reviewed before the main branch: the change of `Purpose`.** The purposes are part of how keys are derived (RFC, "Changes of the kernel"; ADR-0029). The request names a commit that the main branch does not hold yet.

## What must not change

As in the README. Beside the three points of ADR-0047, exactly these of the public API of `gefe-core` change: the value of `FaultCounts` with every count at zero becomes public, under the name `FaultCounts::zero()`, `FaultCounts::checked_add` is new, and `Debug` of `ConfigError` and of `ProtocolError` is written by hand. Nothing else of the kernel's API changes: the variants, the fields, the `Display` and the comparison of the two errors stay as they are, and so does every other method of `FaultCounts`. No stream of a search is drawn from another key than before: the engine derives its keys as it did, and the eight pinned files are not touched. A report holds the fault counts of its own batch as before, and gets no running total of them: that would change the text that a pinned file is made of. The six labels that exist keep their numbers. `Evaluate` stays a trait that can be held as a trait object, and a closure through `minimize` or `maximize` stays an evaluator without a line more (EVL-07).

## Required implementation

1. **`Search::seed(&self) -> Seed`,** without a provided form. It returns the seed that the search was built with, and the same seed for as long as the search lives. `Engine` keeps the seed beside the root key that it makes of it. Every search of the tests and of the examples of the documentation gets the method.
2. **`Purpose::CheckSample`,** with the label 7. The stream of the sample of a generation is `RootKey::from_seed(seed).for_purpose(Purpose::CheckSample).derive(generation).stream()`.
3. **`Evaluate::fault_in_front(&self, candidate: &T) -> Option<Fault>`,** provided as `None`. The name stays (A8).
   - `Mapped` returns the fault of its mapping, and where the mapping has a phenotype, what the evaluator behind returns for that phenotype.
   - The forms of `Evaluate` for a reference and for a box pass the call on.
   - `OneObjective`, which holds no other evaluator, leaves the method as it is provided.
4. **Fault counts can be added** (A8). The value with every count at zero becomes public, under the name `FaultCounts::zero()`: the first milestone has it inside the crate as `none()`, which would stand beside a method that returns `None` for something else, so it is renamed, with every use of it in the crate. `FaultCounts::checked_add(&self, other: &FaultCounts) -> Option<FaultCounts>` is new: the counts of both, kind by kind, or `None` where their total would pass 64 bits.
5. **What `Debug` shows of an error** (A8). For `ConfigError` and for `ProtocolError`, `Debug` is written by hand, in the form that the RFC gives under "The errors": the variant as a caller writes it in a `match`, with its type, as in `ConfigError::Zero`, then a colon, one space, and the text of `Display`. The type is part of it, because `Zero` and `Conflict` are variants of two errors of the kernel.

## Required tests

- **`seed`** (`// trace: REP-03`): an engine returns the seed that it was built with, before its first batch and after several generations. The run of an engine is what it was: the tests of the engine pass as they are, but for what the new method adds.
- **The seventh purpose** (`// trace: REP-10`): its label is 7; the six others keep theirs; the key of `CheckSample` differs from the key of each other purpose for the same seed. The test of the labels holds the list of the design, and is extended by the one line. **The known answers get its first draw:** the test of `rng` that holds the first draw of each purpose for the seed 42 gets a seventh line. The number is computed from the definition in the Core Model by an implementation that is neither the crate nor the reference of its tests, as the comment above the known answers has it for the six. The review computes it once more, with an implementation of its own, and the two are compared.
- **`fault_in_front` of `Mapped` names the fault that `evaluate` gives** (`// trace: EVL-11`), as a property test: for generated genotypes, a mapping that has no phenotype for some of them, and an evaluator behind that gives faults of its own. A candidate with a fault in front has that fault as its evaluation. A candidate without one reaches the evaluator behind. Where the evaluator behind is itself in front of another, its answer is passed on.
- **The generator of that test** (`// trace: VER-20`): a test counts what it makes, and fails without a genotype that has no phenotype, one that has, and one for which the evaluator behind names a fault in front.
- **Each form that passes the call on** (`// trace: EVL-11`): a reference, a box, and a box of a trait object, each around an evaluator that names a fault in front. A form that did not pass it on would answer `None` without a sign, so each has a test of its own.
- **The provided form:** an evaluator that holds no other, and a closure through `minimize`, answer `None` for every candidate.
- **It is no early exit:** `step` calls `evaluate` for every candidate of a batch, whatever `fault_in_front` returns.
- **The pinned runs are unchanged** (`// trace: REP-02 TH-30`): the tests of `joint-tests/src/pinned.rs` pass against the files as they are, in both builds and under the interpreter.
- **What must not compile:** the example of the documentation of `Purpose` that matches without a last arm, with its twin, names the seventh variant.
- **Fault counts are added** (`// trace: ENG-12`): the sum of two values has, for each kind, the sum of the two counts; `zero()` added to a value gives that value, on either side; a count at the largest value of 64 bits and a zero of the same kind give a sum, and the same count and a one give `None`, for each kind by itself; two values whose kinds each fit and whose total does not give `None`; the total of every sum that was given fits; neither value is changed by the call.
- **`Debug` of the two errors** (`// trace: ENG-14`): for each variant of `ConfigError` and of `ProtocolError`, `Debug` gives the variant with its type, as in `ConfigError::Zero` and `ProtocolError::BrokenInvariant`, a colon, one space, and the text that `Display` gives for the same value.

## Required documentation

- `Search::seed`: that it names the seed that the search was built with; that a caller states a seed in one place, where the search is built; that nothing holds a search of a caller's own to the seed that it returns, and what follows where it draws from another. The rules of the protocol in the documentation of `Search` get the method as a rule of its own, the ninth, as the Core Model has it. Rule 5, on the objectives, stays as it is: "the two" that a driver compares there are the objectives of the search and those of the evaluator, and a seed in the same rule would let them be read as the objectives and the seed.
- `Purpose::CheckSample`: what it is used for, and that the label is part of the reproducibility promise.
- `Evaluate`, the trait itself, in its first lines: that an evaluator which stands in front of another passes `fault_in_front` on, and what follows where one does not. The sample can then fall on a candidate for which the evaluator behind is not reached, so the second check sees less than it says. No report changes by it, of an outcome only the count of check evaluations can, and no error is raised that would not be one. It also says why the method is provided: an evaluator that stands in front of nothing writes nothing.
- `Evaluate::fault_in_front`: in its first lines, that it is no early exit and no way to save an evaluation; what `Some` and `None` say; that it is deterministic; that whatever holds an evaluator passes the call on, also a wrapper of a caller's own.
- `step`: nothing of its text is taken back. It makes no check evaluation, and asks no fault in front.
- `FaultCounts`: the sentences of the type that say that its counts are those of one batch, and that the check of a batch makes them and nothing else, change with the two functions: a value is the counts of one batch, or the sum of several. `zero()` and `checked_add`: what each gives, when `checked_add` gives `None`, and an example that sums the counts of two reports.
- `ConfigError` and `ProtocolError`: that `Debug` shows the message, and why: a `main` that returns its error prints it with `Debug`, and so do `unwrap` and `expect`; and that the fields are read by matching.
- `Search::tell`: one sentence more, that a driver of the library tells an empty list to a search that gave an empty batch where one was due, to learn whether the search is broken. The author of a search of their own reads there of a call that they would otherwise not expect.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 10 and 17, in part. An evaluator in front of another names the fault that it gives by itself, and that fault is its evaluation. A search names its seed, and the sample has a stream of its own | `python3 tools/gate.py test`: the tests traced as `EVL-11`, `REP-03` and `REP-10` |
| No pinned run changes | `python3 tools/gate.py test`; `python3 tools/gate.py miri`, in the run of `long.yml` that is started by hand on the branch of the unit |
| Fault counts can be added, and `Debug` of the two errors shows the message | `python3 tools/gate.py test`: the tests of the modules `fault` and `error` of `gefe-core` |
| The core layer still builds without the standard library, and its documentation builds | `python3 tools/gate.py nostd`; `python3 tools/gate.py docs` |
| The workspace is whole | `python3 tools/gate.py prepush`, and the run of `push.yml` on the three platforms |

## Prohibited shortcuts

As in the README, and: no provided form of `seed`; no seed that an engine computes back from a key; no kind of fault that is read to learn who gave a fault; no second name for `fault_in_front`; no pinned file that is written again; no addition of fault counts that wraps or saturates; no `none()` left beside `zero()`; no running total of faults in a report; no derived `Debug` on an error beside the one written by hand, and no second text of a message for it.

## Modules and boundaries

As in the README. The changes stay in the modules that hold the items today. `gefe-engine` gets nothing but the seed.

## Compatibility

As in the README. The traits `Search` and `Evaluate` change before any release. A search of a caller's own writes one more method. An evaluator that holds no other is written as before. `Purpose` is not exhaustive for code outside gefe, so a seventh variant breaks no match there. What `Debug` prints for the two errors changes before any release, and nothing in the repository reads that text.

## Security

Threat TH-30. A wrapper that does not pass `fault_in_front` on is taken as reached for every candidate: the check then holds only that the wrapper answers the same twice. Nothing in the kernel can find that, and the documentation of the method says so.

## Known risks

- The owner decided on 2026-12-30 that the seed stays what the sample is drawn from, and that the list of what the checks do not find gets a line for an evaluator in front that does not pass the call on (ADR-0048). The unit builds both as the RFC has them: the method `seed`, and the first lines of the trait.
- **`total()` of a sum.** `checked_add` gives `None` where the total of the result would pass 64 bits, as the RFC has it, and not only where one kind would. So the total of every value that the public API made fits, and `total()` stays the plain sum that it is. A test adds two values whose kinds each fit and whose total does not, and gets `None`.
- **The form of `Debug`** is the RFC's, to the character: the variant as a caller writes it in a `match`, with its type, as in `ConfigError::Zero`, then a colon, one space, and the text of `Display`. Units 04, 05 and 08 write the same form. The request shows one line of each variant.
- The plan's table of crates by milestone names `gefe-ga` alone as extended by M2. The RFC says under "Changes of the kernel" why `gefe-core` and `gefe-engine` change too: ADR-0047 adds them.
- A test that counts the calls of an evaluator by wrapping it has to pass `fault_in_front` on, or a driver takes another sample for it than for the evaluator alone (ADR-0047, "Consequences"). The evaluators of today's tests that count their calls, each named `Counted`, hold no other evaluator. The tests of units 05 to 07 will write wrappers that do.
- The tests of this unit run under the interpreter. Its two jobs have little room to their marks, which fail a job of `long.yml` from unit 02 on.

## Required evidence

As in the README, and: the last line of the gate `miri` for each target, with the number of pinned runs that passed and that none was ignored; the list of every type that implements `Search` or `Evaluate` in the repository, each with what the unit did to it; one line of `Debug` for each variant of the two errors; the known answer of the seventh purpose, with what computed it.

## Form of the review request

As in the README. The request names a commit that the main branch does not hold yet.
