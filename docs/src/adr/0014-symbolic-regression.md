# ADR-0014: Symbolic regression

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-14
- **Requirements:** PRN-10, SR-01, SR-03, SR-05, SR-08, SR-10, ENG-13, GP-04
- **Related:** [ADR-0007](0007-fitness-and-ordering.md), [ADR-0010](0010-expression-language.md), [ADR-0020](0020-data-input.md), [ADR-0023](0023-policy.md), [ADR-0024](0024-validation-gates.md); [Representations and Evaluation](../design/representations.md#symbolic-regression)
- **Superseded in part by:** [ADR-0024](0024-validation-gates.md): which rows the gates measure on. They are held-out rows, and never the validation set

## Context

Symbolic regression is the application the sources describe most, and the owner states that it must not define the framework (PRN-10). SRC-A shows the output it wants: several candidates of differing complexity, each with its errors. No source defines the complexity measure, says how constants are found, or says how the front of accuracy against complexity comes about.

## Decision

### An application of the expression language

`gefe-sr` depends on `gefe-core` and `gefe-expr`. Its problem type implements the evaluator trait for programs, so every representation that maps to a program can search it. It does not depend on `gefe-gp`.

### Data

A data set is a table of columns of finite `f64` values: the features and one target. It is checked when it is built: at least one row, columns of equal length, no value that is not finite. A table that fails is refused with the place of the fault. Nothing is repaired or filled in.

### Split

Rows are assigned to a training set, a validation set and, where asked for, a test set (SR-05).

- The assignment is a seeded shuffle. Its seed is the **split seed**: a setting of its own, apart from the seed of the search (SR-10). Two runs on the same data with the same split settings therefore use the same rows, and runs that differ in their seed can be compared. The split seed has a fixed default, which is shown, in the library and in the experiment command; a job file has to state it. The result records the split seed, the sizes and a digest of the assignment.
- The search sees the training rows and nothing else.
- Validation rows are used after the search: to choose among the candidates of the front, and by the gates.
- Test rows are used once, to report.

### Objectives and error measures

The problem declares two objectives, in this order: the error on the training set, minimized, and the complexity, minimized. The standard engine ranks by priority ([ADR-0007](0007-fitness-and-ordering.md)).

The error that steers the search is the mean squared error by default. The root mean squared error, the mean absolute error and the coefficient of determination are computed for every reported candidate, on each set. Every sum runs over the rows in their order ([ADR-0009](0009-numerics.md)).

### Complexity

The measure is the one of [ADR-0010](0010-expression-language.md): the number of operations, inputs and constants of the expression written out in full. A maximum can be set (SR-08). A candidate beyond it has the fault `limit`.

### Constants

A constant enters a candidate as a random constant when a node is created, and changes by mutation. The first design fits no coefficient: no linear scaling, no least-squares step ([Deferred Functionality](../design/deferred.md)).

### The front

An archive beside the search keeps, for each complexity from one to the maximum, the valid individual with the least training error that the search has evaluated. An equal error does not replace an entry.

- The archive is bounded by the maximum complexity (ENG-20).
- It is a collector of the engine ([ADR-0005](0005-engine-control.md)): the engine offers it every evaluated individual, in the order of identifiers. What it holds depends neither on threads nor on who drives the search, and each entry keeps the identifier, the generation of birth and the parents of its individual.
- It does not steer the search.

When the search ends, the entries are brought to canonical form ([ADR-0010](0010-expression-language.md)), which can lower a complexity and never changes an error. Entries that have become the same candidate are joined, and an entry is dropped if a less complex one is at least as accurate. What remains is the front: several candidates of differing complexity (SR-03), with an error that falls as the complexity rises. Its entries are measured on every set. The steps and their tie rules are in [Representations and Evaluation](../design/representations.md#the-front), which is the definition.

One candidate of the front is marked as recommended: the one with the least error on the validation set, and among equals the least complex. The rule is printed with the result.

### Gates

The checks that an expression has to pass to count as validated are pure functions in `gefe-sr`. `gefe-gate` runs them ([ADR-0024](0024-validation-gates.md)).

## Options considered

For the front:

1. **Selection by dominance in the engine.** The front is the population. A second engine before the first is proven ([ADR-0007](0007-fitness-and-ordering.md)).
2. **The final population, sorted.** No extra structure. A good small candidate that was once found and later lost is gone.
3. **An archive by complexity.** Chosen. It is bounded and simple, and the engine knows it only as a collector.

For constants:

1. **Random constants and mutation.** Chosen as the first step. Simple and exact to reproduce. Slow to find a good coefficient.
2. **Linear scaling of each candidate.** A large gain in practice, in closed form. The model then has two coefficients that the shown expression has to carry, and the gain should be shown by measurement first.
3. **Numeric optimization of constants.** The strongest. Iterative numerics inside evaluation, with its own questions of convergence and reproducibility.

For the measure: counting instructions favors representations that share values and makes the same formula score differently by representation. Counting the written-out expression matches what a reader sees.

## Consequences

- Without fitted coefficients, the first version will need more evaluations than established tools on problems that depend on constants. The limitation is stated, and option 2 is the first candidate for improvement, to be decided on benchmark results (Q-35).
- With priority order, complexity matters to the ranking only at equal error. Size is held by limits and made visible by the archive.
- A reported error is always tied to a named set. There is no error "of the candidate" as such.

## How it could be misread

- **The recommended candidate as "the answer".** It is the entry with the least validation error. The result shows the whole front and the rule, and calls the entry "recommended by validation error", not "best".
- **The training error as the quality of a model.** Every table of candidates shows the errors by set, side by side, with the sets named.
- **The front as the output of a multi-objective search.** It is an archive of the best candidate seen at each complexity. The result says so.
- **"Validation" twice.** The validation set is data. Validation by gates is a procedure. The glossary separates "validation set" from "validated", and outputs never shorten either.
- **A new seed as a new split.** The seed of the search moves no row. The split has a seed of its own, and the summary prints both.
