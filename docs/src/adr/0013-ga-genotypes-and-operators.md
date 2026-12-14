# ADR-0013: GA genotypes and operators

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-12
- **Requirements:** GA-03, GA-04, GA-05, EVL-07
- **Related:** [ADR-0004](0004-core-abstraction.md), [ADR-0031](0031-milestones.md); [Representations and Evaluation](../design/representations.md#ga)
- **Superseded in part by:** [ADR-0031](0031-milestones.md), which is proposed: the mutations of real vectors and of integer vectors. Uniform reset is added for real vectors, and uniform reset and step for integer vectors

## Context

SRC-C details five families of GA genotype and uses marker traits to exclude operator pairings that would break an invariant, such as uniform crossover on a permutation (GA-05). Its operators work on slices of genes.

The owner wants a user's fitness function to be a closure with little ceremony (EVL-07), and data structures that are neither rigid nor vague (PRN-05).

**Verified.** In a sketch, a real vector and a permutation were evolved by one engine. Every individual of the permutation run was a valid permutation. Giving the permutation a one-point crossover did not compile: the compiler reported that the operator is not implemented for that genotype ([Architecture](../design/architecture.md#evidence), checks 11 and 13).

## Decision

### Genotypes

1. **A genotype without an invariant is a standard type.** A real vector is a `Vec<f64>`, a bit string a `Vec<bool>`, an integer vector a `Vec<i64>`. A user's evaluator takes exactly that type.
2. **A genotype with an invariant that an operator could break is a type of its own with private fields.** A permutation is a `Permutation`: every index from zero to its length, once each. It can be built only through constructors that check, and it offers a `check()` for tests (GP-07).

The first set suggested to stage S4 is these four. GA-03 stays in the backlog until S4 schedules it.

### Search spaces

A search space is declared once: for a real vector, its length and its bounds. The initializer and the operators that depend on the bounds are made from the space, so the bounds cannot be given twice and differently.

An operator made from a space keeps every value inside it. The genotype itself stays a plain vector.

A space is also the check of what belongs to it: the declared length, and every number finite and within its bounds. The facade evaluates a genotype through its space. A genotype outside the space is not given to the evaluator, and has the fault `infeasible` ([ADR-0008](0008-faults-and-errors.md)). A plain vector can hold any number, and this check is what keeps a value that is not finite out of every valid individual and every result. With the operators that gefe ships it never fires, which property tests check. It is there for an operator of the user's own.

### Operators

An operator is implemented for the genotypes it is valid for, and for no other:

| Operator | Implemented for |
|---|---|
| One-point, two-point and uniform crossover | Vectors of any element |
| Arithmetic crossover, Gaussian mutation | Real vectors, through a space |
| Bit-flip mutation | Bit strings |
| Order crossover, swap and inversion mutation | Permutations |

A pairing that would break an invariant is a compile error, with the genotype and the operator named in the message. No marker trait is needed: the implementation is the marker (GA-05).

Every operator keeps the length of a vector genotype. An operator of two parents of different lengths returns a copy of the first, under rule 5 of [ADR-0004](0004-core-abstraction.md).

### Mapping

The "codec" of SRC-C is the mapping of [ADR-0004](0004-core-abstraction.md): a value that turns a genotype into the type the problem is stated in. It can fail, and where the genotype is already that type, none is written. GA-04 is adopted in this form: status Keep.

## Options considered

1. **A gene trait, a chromosome trait and marker traits (SRC-C).** One generic operator serves every gene type. Three layers of traits before the first run, and a marker has to be remembered for each new genotype; forgetting one allows the invalid pairing.
2. **A newtype for every genotype.** Uniform. A user's closure would take `&RealVector` and unwrap it, for no invariant gained.
3. **Standard types where there is no invariant, own types where there is one.** Chosen.

For bounds: carrying them in the genotype makes every individual hold a copy of data that belongs to the problem. Giving them to each operator separately allows them to disagree. A space that makes the operators keeps them in one place.

## Consequences

- A user reads `Vec<f64>` in their own closure, and needs no type of gefe to write a fitness function.
- An operator written by a user for `Vec<f64>` works with gefe's operators for the same type.
- gefe does not prevent a user from pairing an operator that knows no bounds with a space. A genotype that such an operator moves outside the space is `infeasible`, and is counted. The space offers the operators that stay inside.
- A new genotype with an invariant needs its own operators. That is the cost of the invariant, wherever it is put.

## How it could be misread

- **Bounds as a property of the genotype.** A `Vec<f64>` knows no bounds. The API offers bounded operators only through the space, so the place where bounds live is visible in the code a user writes.
- **A compile error as a defect of gefe.** The error names the operator and the genotype. The documentation of each genotype lists its operators, and says why the others do not apply.
