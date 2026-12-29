# ADR-0004: Core abstraction

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Superseded in part by:** [ADR-0045](0045-first-parent-of-a-variation.md): `Vary::vary` takes the first parent by itself, and the others as a list. [ADR-0047](0047-the-check-sample.md): `Evaluate` gets a method that names the fault which an evaluator in front of another gives by itself
- **Answers:** Q-02. Settles conflicts X-04 and X-05
- **Requirements:** PRN-04, PRN-05, ARC-02, ARC-05, ENG-03, ENG-04, GA-04, GP-05, EVL-07, API-06
- **Related:** [ADR-0002](0002-workspace-layout.md), [ADR-0005](0005-engine-control.md), [ADR-0006](0006-random-numbers.md), [ADR-0007](0007-fitness-and-ordering.md), [ADR-0008](0008-faults-and-errors.md); [Core Model](../design/core-model.md)

## Context

Every crate depends on the core abstraction, and it is expensive to change once published (risk R-14). The sources offer three shapes (conflict X-04).

- SRC-B: an `Individual` that mutates, crosses over and scores itself. It receives no random-number generator, and it ties evaluation to the representation.
- SRC-C: `Gene`, `Chromosome`, `Genotype` and a `Codec`, with operators working on a mutable slice of genes. Generic code can then break the invariants that typed trees, graphs and permutations depend on. Its decoding cannot fail (conflict X-05).
- SRC-A: genotype, phenotype mapper, evaluator and operators, named and not specified.

The project is named after the step from genotype to phenotype. For grammar and graph GP that step is many-to-one, costs time, and can fail.

**Verified.** The traits below were compiled in a sketch and driven by one engine with two GA genotypes (a real vector, a permutation) and four GP forms (tree, grammar, linear, Cartesian). The sketch builds for a target without the standard library, and every trait also works behind a pointer ([Architecture](../design/architecture.md#evidence), checks 11 to 13). The names in the sketch were working names.

## Decision

The parts of a search are separate values, each with one job. A genotype is plain data and implements no trait of gefe.

```rust
/// Creates a genotype.
pub trait Init<G> {
    fn init(&self, rng: &mut Rng) -> G;
}

/// Makes one genotype from two.
pub trait Crossover<G> {
    fn crossover(&self, a: &G, b: &G, rng: &mut Rng) -> G;
}

/// Changes a genotype in place.
pub trait Mutate<G: ?Sized> {
    fn mutate(&self, genotype: &mut G, rng: &mut Rng);
}

/// Makes one child from the parents it asks for. The engine calls this.
pub trait Vary<G> {
    fn parents(&self) -> usize;
    fn vary(&self, parents: &[&G], rng: &mut Rng) -> G;
}

/// The step from a genotype to its phenotype. It can fail.
pub trait Mapping<G: ?Sized> {
    type Phenotype;
    fn phenotype(&self, genotype: &G) -> Result<Self::Phenotype, Fault>;
}

/// Says how good a candidate is.
pub trait Evaluate<T: ?Sized> {
    fn objectives(&self) -> Objectives;
    fn evaluate(&self, candidate: &T) -> Result<Fitness, Fault>;
}
```

The rules behind the signatures:

1. **Operators and evaluators are values apart from the genotype.** One operator serves many problems, and one problem many representations.
2. **Every random choice takes the stream as an argument** ([ADR-0006](0006-random-numbers.md)). `Rng` is one concrete type, not a type parameter.
3. **The mapping is a step of its own, and it can fail.** A failed mapping is a candidate fault ([ADR-0008](0008-faults-and-errors.md)). Where genotype and phenotype are the same, nothing is written: an evaluator of the genotype is used directly. `Mapped { mapping, evaluator }` joins a mapping and an evaluator of its phenotype into an evaluator of the genotype.
4. **An evaluator declares what it optimizes** ([ADR-0007](0007-fitness-and-ordering.md)). A closure becomes an evaluator through `minimize(closure)` or `maximize(closure)`, so no evaluator exists without a direction.
5. **An operator returns a valid genotype, always.** Its signature has no error. An operator that cannot make a valid child returns a copy of its first parent. This is the closure property of GP-03, held by construction.
6. **One child for each variation.** Each child has a random stream of its own, so a result cannot depend on the order in which children are made.
7. **Static dispatch, and pointers where wanted.** Engines and drivers take the parts as type parameters. Because no method is generic and `Rng` is concrete, every trait can also be used as `dyn`, and gefe implements each trait for references to its implementors.
8. **No bound depends on a Cargo feature.** `Send` and `Sync` appear only on the functions that evaluate on threads ([ADR-0015](0015-parallel-evaluation.md)).
9. **The engine asks of a genotype only that it can be copied** (`Clone`). It never looks inside one.

Selection and collectors are parts in the same sense. They concern the engine, and are decided in [ADR-0005](0005-engine-control.md).

A representation with an invariant keeps it in a type with private fields, and offers a check that tests can call (GP-07).

## Options considered

1. **An individual that carries its operators and scores itself (SRC-B).** One trait to implement. Evaluation is tied to the representation, the same genotype cannot serve two problems, and the generator has to come from somewhere hidden.
2. **A hierarchy of gene, chromosome and genotype over a slice of genes (SRC-C).** Familiar from GA libraries. A tree, a grammar derivation or a permutation is not a slice of independent genes, so the engine's assumptions would not hold for GP, which the owner places on the same engine (ENG-01).
3. **One "problem" trait that creates, varies and evaluates.** One trait for a user to write. It joins what the representation knows with what the problem knows, so neither can be reused.
4. **Dynamic dispatch everywhere.** Shorter type names. A call through a pointer for every gene-level operation, for nothing: rule 7 gives both.
5. **Separate values, generic over the genotype.** Chosen.

Two smaller choices:

- **A fallible operator signature.** Rejected: it moves the closure property from the operator, which can guarantee it, to every caller, which would have to handle a case that should not exist.
- **A mapping that cannot fail, with a marker value for failure.** Rejected: a marker is a second meaning of the phenotype type, and can be evaluated by mistake.
- **A typed way for an evaluator to end a run.** Not offered in the first design. An evaluator returns a fitness, or a fault of the candidate. One that cannot go on for a reason that is not the candidate's, such as a file that is gone, panics, and the run ends ([ADR-0008](0008-faults-and-errors.md)). A second error type in every evaluator would serve a case that no built-in evaluator has ([Deferred Functionality](../design/deferred.md)).

## Consequences

- The standard engine has five type parameters: genotype, initializer, selection, variation, and a collector that is absent unless one is asked for. The type is long. Users of the facade do not write it.
- A user's evaluator of a GA genotype is one closure and one word: `minimize(|x: &Vec<f64>| ...)`.
- A new representation implements `Init`, the operators that are valid for it, and a `Mapping` if its genotype is not what gets evaluated. It needs no change to the engine.
- An operator pairing that would break an invariant does not compile, because the operator is not implemented for that genotype ([ADR-0013](0013-ga-genotypes-and-operators.md)).
- A mapping is computed again whenever a genotype is evaluated or shown. Caching is left out until a measurement asks for it.

## How it could be misread

- **"Where is the genotype trait?"** There is none. The glossary and the first page of the API documentation say so, with the reason.
- **Evaluating the wrong thing.** A user could write an evaluator of the genotype where the phenotype was meant. The types prevent it for GP: a tree is not a program, and only a program has the interpreter.
- **`minimize` on a quantity that should be maximized.** The direction is one word at the place where the function is written, and every result names it.

## Open points

- The final names of the facade's builders are settled in the RFC for the first milestone, with an API review against the glossary.
