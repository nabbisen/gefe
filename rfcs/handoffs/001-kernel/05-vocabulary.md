# Unit 001/05 — The vocabulary of a search

## Purpose

What a search is made of, before any search exists: objectives, fitness and the one order; faults; the errors of the protocol; the traits of the parts with their helpers; individuals; and the ranking with its view. Afterwards an engine and a genotype can each be written against these types, without knowing each other.

## Background

`gefe-core` has the random streams, `Probability` and `ConfigError`.

The ranking with its view rests on a property of lifetimes. It was tried in a sketch of some two hundred lines with a small engine, and not in the crate. This unit is where it is shown.

## RFC and requirements

- RFC 001, sections "Crates and modules", "Objectives, fitness and the order", "Errors", "The parts of a search, and the ranking". Core Model, sections "Objectives and fitness", "Faults and errors", "The parts of a search", "Individuals".
- Acceptance criteria 4 and 7 of M1, in part: invariants 1 and 2, and the rows of the table of refusals for names and objectives.
- Requirement rows: ARC-05, ENG-10 to ENG-12, ENG-14, ENG-15, EVL-05, EVL-07, GP-05, API-06, SAF-19, SAF-22, VER-20.
- Records: ADR-0004, ADR-0005, ADR-0007, ADR-0008, ADR-0022.
- Threats: TH-24, TH-26.

## What changes

`crates/gefe-core/`: the modules `objective`, `fitness`, `fault`, `parts`, `individual` and `ranking`, each with its tests; `ProtocolError` in the module `error`. `CHANGELOG.md`.

Reviewed before the main branch: no.

## What must not change

As in the README. The modules `rng` and `probability` are not changed.

## Required implementation

Data structures first.

1. **`Direction`, `Objective`, `Objectives`**, with the rule for a name and the ceiling of the number of objectives, which is the public constant `MAX_OBJECTIVES` at the provisional value of the RFC. Unit 10 sets its value. `Objectives::single` cannot fail.
2. **`Fitness`** and **`Evaluation`**: one value in place, more in a boxed slice, in a private form. `Fitness::new` refuses a value that is not finite with `Fault::Undefined`, and turns a negative zero into a positive one.
3. **`Fault`** and **`FaultCounts`**: one 64-bit count for each kind, `get`, `total`, and an iteration in the order in which the kinds are declared.
4. **`Id`**: `Id::new(u64)`, `get()`, ordered.
5. **`Ties`**, **`rank_order`** and **`better`**: one function holds the order, and everything that ranks calls it. Each comparison of two values carries the comment that says why it is exact.
6. **`ProtocolError`**: the seven variants of the RFC, non-exhaustive as `ConfigError` is, and with one function for each variant that builds it, in the same way.
7. **The traits** `Init`, `Crossover`, `Mutate`, `Vary`, `Mapping`, `Evaluate`, `Select` and `Collect`; the helpers `minimize` and `maximize` with their type `OneObjective`, and `Mapped`; `()` as a collector; and the implementation of each trait for a reference to an implementor and for a box of one.
8. **`Individual`**, built by `Individual::new(id, born, parents, genotype, evaluation)`, and read through its five methods.
9. **`Ranking`**, **`RankingView`** and **`Rank`**, as the RFC has them: `empty` gives a ranking of no individuals; only `sort` puts individuals in; a ranking remembers the directions that it was sorted under; only `choose` makes a view; the view and its ranks are invariant in the lifetime that marks them; a rank has no ordering of the standard kind.
10. **`as_str()`** for `Direction`, `Ties` and `Fault`.

## Required tests

- **Invariant 1, total order** (`// trace: INV-01 ENG-11 TH-24`): for generated evaluations and identifiers, every two different individuals compare; the relation is antisymmetric and transitive; a valid one ranks before an invalid one; under each rule for ties.
- **Invariant 2, no value that is not finite** (`// trace: INV-02 ENG-11`): no `Fitness` holds a NaN, an infinity or a negative zero, for generated values with the special ones among them.
- **The order is total for whatever it is given** (`// trace: INV-01 SAF-22`): the property of invariant 1 also holds for generated entries that share identifiers and whose values have mixed widths, and `Ranking::sort` of such entries does not panic and ends in the order.
- **`better` and `rank_order` by hand with a fitness of another width:** both compare the values that both have and that have an objective, the fitness with more of them ranks first, and neither panics. A fitness of no values ranks after every other fitness.
- **Two entries with the same identifier** compare as equal where neither evaluation ranks before the other, and by their evaluations otherwise. An entry and itself compare as equal.
- **`Fitness::new` of no values** gives a fitness of no values, and no set of objectives accepts it: `BatchCounts::check` of unit 06 refuses it by its width, and the test of that is owed there.
- **`ProtocolError`**: each variant has a message, and each function that builds a variant gives that variant.
- **The generator of populations** (`// trace: VER-20`): a test counts what it produces, and fails without size one, all equal, and all invalid, each of them counted as the class that is named: also all invalid with several kinds of fault, each kind of fault, each sign of infinity, and the smallest numbers. Now and then the generator makes as many objectives as the ceiling allows.
- **The table of refusals**, one test for each row that concerns this unit (`// trace: ENG-15 LIM-objectives`): a name that is empty, too long, or not a name; an empty list of objectives; more objectives than the ceiling, with the ceiling accepted and one beyond refused; a name that occurs twice, with the index of the second.
- **`Ranking`**: a sort of generated individuals is in the one order; `truncate` keeps the best; `first` is the best; `choose` of an empty ranking gives nothing and draws nothing; `choose` returns the individual at the position of the rank that the selection returned; the view has the directions of the sort, whatever is called afterwards. The order by a late objective: sixteen objectives, of which only the last differs, in both directions.
- **`RankingView` and `Rank`**: `rank` beyond the last gives nothing; `draw` is `index` of the length, one bounded draw; `ranks_before` and `better_of` agree with the positions.
- **What must not compile**, each as an example in the documentation beside a twin that differs in one line and compiles: a selection that keeps a rank for a later call; a selection that takes `max` of two ranks; a rank, and a view, that is passed off as one of a shorter mark; a ranking that is made from a list without the sort; a rank that is written out; a field of a rank that is read.
- **No ordering of the standard kind**: the test that asks the compiler holds that neither a fitness nor a rank has `PartialOrd` or `Ord`.
- **`Select` as `dyn`**: a boxed selection is used through `choose`, as a reference and as the box itself. Each trait of a part through a box.
- **The helpers:** `minimize` and `maximize` name their objective `fitness`, and give the fault `undefined` for a result that is not finite; `Mapped` gives the fault of a failed mapping, and does not call the evaluator then.
- **`Send` and `Sync`**: the one test of the crate, with the public types of this unit: for a type with a parameter, with a parameter that is both. The view of a ranking is neither, and the test holds that too.

## Required documentation

The API documentation of every item. For `Ranking`, its view and `Rank`: what the mark guarantees, in words that need no knowledge of lifetimes. For `Select`: how a selection of a caller's own is written and tried. For `Evaluate`: its contract, as the table of the Core Model has it.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 4, in part. Invariants 1 and 2 each have a property test that names it | `python3 tools/gate.py test`: the tests traced as `INV-01` and `INV-02` |
| 7, in part. The refusals of names and of objectives, each with the variant and the field | `python3 tools/gate.py test` |
| A rank cannot be kept, and two ranks have no `max` | The examples that must not compile, with their twins, in `python3 tools/gate.py test` |

## Prohibited shortcuts

As in the README, and: no second ordering beside `rank_order`; no `PartialOrd` on `Fitness` or on `Rank`; no public constructor of a view or of a rank; no check at run time in the place of the mark.

## Modules and boundaries

As in the README. No type of this unit knows an engine or a genotype.

## Compatibility

As in the README. The order is part of the reproducibility promise.

## Security

Threats TH-24 and TH-26.

## Known risks

- **The mark.** What keeps a selection from returning a rank that is not of its view is that `select` is written for every mark, and that a rank cannot be made. The example of a kept rank is the evidence for that. The invariance of the view and of a rank is a second lock, and the examples of a shorter mark are the evidence for it. If any of them compiles, stop and ask.
- An example that must not compile also passes when it fails for another reason, such as a misspelled name. The twin guards against that.

## Required evidence

As in the README, and: the message of the compiler for each of the examples that must not compile.

## Form of the review request

As in the README.
