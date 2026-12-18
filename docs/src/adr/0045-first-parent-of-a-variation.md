# ADR-0045: A variation is given its first parent by itself

- **Status:** Accepted
- **Date:** 2026-12-16
- **Decision owner:** Architect
- **Requirements:** PRN-01, PRN-02, ENG-03, ENG-04, SAF-22
- **Supersedes in part:** [ADR-0004](0004-core-abstraction.md): the signature of `Vary::vary`. Everything else of that record stands
- **Related:** [ADR-0008](0008-faults-and-errors.md), [ADR-0029](0029-code-policies.md), [ADR-0041](0041-architect-builds-the-foundation.md); [Core Model](../design/core-model.md#the-parts-of-a-search); [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)

## Context

[ADR-0004](0004-core-abstraction.md) gave a variation its parents as one list:

```rust
pub trait Vary<G> {
    fn parents(&self) -> usize;
    fn vary(&self, parents: &[&G], rng: &mut Rng) -> G;
}
```

A variation says how many parents it needs, and a search gives it that many. The list itself can have any length, also none.

Building the two standard variations showed what that leaves open. `Cross` needs two parents and `MutateOnly` needs one. Each returns a genotype, and each has only its parents to make one from. Given an empty list, neither has anything that it could return. The one thing left to it is a panic.

gefe's own code does not panic on any input ([ADR-0008](0008-faults-and-errors.md), [ADR-0029](0029-code-policies.md)). The list of parents is an input of a public function. The standard engine never passes a short list. A search of a caller's own can, and so can a test or a variation that wraps another.

**By reading** the two variations as they were first written against that trait: each indexed its list, and an index beyond the end of a list is a panic of the standard library, with a message about an index. No form of them without that index, or without another branch that has nothing to return, was found.

## Decision

1. **`vary` takes the first parent by itself, and the others as a list:**

   ```rust
   pub trait Vary<G> {
       /// How many parents one child needs. At least one.
       fn parents(&self) -> usize;
       /// One child of its parents: the first, and the others.
       fn vary(&self, first: &G, others: &[&G], rng: &mut Rng) -> G;
   }
   ```

   A variation needs at least one parent, and a search refuses one that asks for none. The signature now says so: there is no call without a parent.
2. **A variation returns a child for every number of others, and does not panic.** This is part of its contract. One that is given fewer than it asks for says in its documentation what it then returns.
3. **The standard variations:** `Cross` without a second parent returns a mutated copy of the first, as when its parents are not crossed, and makes its one draw all the same. `MutateOnly` looks at the first parent alone. Both ignore further parents.
4. **A search gives a variation as many parents as it asks for.** That is unchanged, and the standard engine does. Point 3 says what happens when a search does not.

## Options considered

- **The list as it was, and a panic that the documentation names.** Nothing changes for the author of a variation. It departs from the rule that gefe's code does not panic on any input, in a function that every search calls for every child.
- **The first parent by itself, as decided.** One more argument. Every variation, the standard ones and a caller's own, can be written without a branch that has nothing to return.
- **The number of parents in the type,** as an array of that length. A wrong number could not be written at all. The number would then be part of the type of every variation and of every engine, a caller who names the type of an engine would have to state it, and a variation whose number is known only when it is built could not be written. The gain over the option above is a mistake that the standard engine does not make.
- **The number of parents as a number that cannot be zero,** for `parents()`. The type would say what the documentation says. It was left as a plain number: every author of a variation would write a conversion where they now write `2`, and a variation that says zero is refused where the engine is built, with an error that names the field. The mistake has one place where it shows, and the type would move the care for it into every variation.
- **A result in place of the child.** Every variation would have an error to return, and `ask`, which calls it, has none to pass on.

## Consequences

- A variation of a caller's own has one more argument. With one parent it reads `first`; with two, `others.first()`.
- A variation that is given fewer parents than it asks for returns a child and says nothing. That is a trade, and no pure gain: where the earlier form gave a panic, a search of a caller's own that passes too few now gets a result without a sign. A search that passes too few has a defect that this does not show. The tests of a search are where it shows: the standard engine has a test that every child has as many parents as its variation asks for.
- The standard engine chooses the first parent and then the others, from the stream of the slot, in that order. The order of the draws is what it was.
- Nothing was released with the earlier signature.

## How it could be misread

- **As leave to pass fewer parents.** It is none. The contract of a search is unchanged: as many as the variation asks for.
- **`others` as optional parents.** A variation that asks for three is given the first and two others. The split says that one parent always exists, and nothing about the rest.
- **As a check of the number.** Nothing here counts parents. The number that `parents()` states is checked once, when an engine is built: it is refused at zero and above the size of the population.
