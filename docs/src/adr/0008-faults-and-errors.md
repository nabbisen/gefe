# ADR-0008: Faults and errors

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-05. Settles conflict X-06
- **Requirements:** ENG-12, ENG-14, ENG-15, GP-05, SAF-11, SAF-19
- **Related:** [ADR-0004](0004-core-abstraction.md), [ADR-0007](0007-fitness-and-ordering.md), [ADR-0010](0010-expression-language.md); [Core Model](../design/core-model.md#faults-and-errors)
- **Superseded in part by:** [ADR-0024](0024-validation-gates.md): when a gate that cannot be run is a system fault. It is one in a job. In a review, where a person chooses the domain, it is a refusal

## Context

The sources treat a failed evaluation in three ways (conflict X-06): SRC-A contains it and goes on, SRC-B aborts the run, and SRC-C raises an engine error.

In GP, failing candidates are routine. In a measurement, 204 of 300 random expressions that used logarithm and square root were undefined on at least one of 1,000 rows ([Architecture](../design/architecture.md#evidence), check 9). A run that aborts on the first of them never finishes. A run that hides them misleads.

## Decision

Two classes, kept apart in the types.

### Candidate fault

A candidate fault says why one candidate has no fitness. The individual is invalid, ranks after every valid one, and the run goes on.

| Kind | Meaning |
|---|---|
| `mapping` | The genotype has no phenotype |
| `undefined` | Evaluation met a value that is not a finite number |
| `budget` | Evaluation would cost more than the budget allows |
| `limit` | The candidate is larger than a size limit |
| `infeasible` | The candidate is outside what the problem allows: outside its search space, or refused by a constraint of the evaluator |

Faults are counted by kind. The counts are part of every generation report and of every result (ENG-12, ART-06). The list can grow. In Rust, the type is marked as non-exhaustive, so code that matches on it has to handle a kind it does not know. In a file, a new kind is a new version of the format, and a reader refuses a version it does not know ([ADR-0017](0017-artifacts-and-persistence.md)).

A generation in which every individual is invalid is not an error. The reports show it, and the run ends by one of its limits. A run that never saw a valid individual ends without a best candidate, and says so.

### System fault

A system fault says that gefe cannot go on. The run ends with an error and gives no result. A system fault is never turned into a candidate fault, and never the other way round.

| Kind | Example |
|---|---|
| Invalid configuration | A population of zero. Found before the run starts; the error names the field and the reason (ENG-15) |
| Misuse of the protocol | Evaluations told for a batch that was not asked for |
| Broken contract | An evaluator returns three values for two objectives. The training error of a candidate differs when it is computed again on its canonical form |
| Broken invariant | A check inside gefe fails. This is a defect in gefe |
| Failed input or output | A file cannot be read or written |
| Failed gate machinery | A gate could not be run ([ADR-0024](0024-validation-gates.md)) |

### Error types

- Each crate has its own error type: an enumeration with flat variants that say what to do (ENG-14). An error that concerns a setting carries the name of the field.
- Error types implement `core::error::Error`, which works without the standard library. No macro crate is used.
- Enumerations that may grow are marked as non-exhaustive.

### Panics

- gefe's own code does not panic on any input ([ADR-0029](0029-code-policies.md)).
- A panic in code that a user supplies, an evaluator or an operator, is a system fault. gefe does not catch it to make a candidate fault out of it: a panic says that the user's code is wrong or cannot go on, and in either case its other results cannot be trusted.
- An evaluator of the user's own that cannot go on, for a reason that is not the candidate's, panics. It is the one way it has to end the run ([ADR-0004](0004-core-abstraction.md)).
- The job runner records a panic as the terminal state `failed` ([ADR-0019](0019-entry-points-and-jobs.md)).

## Options considered

1. **Abort on any violation (SRC-B).** Nothing wrong ever goes unnoticed. No GP run would complete.
2. **A penalty fitness.** See [ADR-0007](0007-fitness-and-ordering.md).
3. **An engine error for an invalid fitness (SRC-C).** The same as option 1 for the commonest case.
4. **Two classes.** Chosen. The requirement SAF-19 states them, and SAF-11 is changed into it.

For a panic in an evaluator:

1. **Catch it and mark the candidate invalid.** The run survives. A defect in the user's code is then counted as a property of candidates, and the run reports a result built on a broken evaluator. Catching also needs the standard library, which the core layer does not have.
2. **Let it end the run.** Chosen.

## Consequences

- An evaluator that wants to refuse a candidate returns a fault. It does not panic and does not return a large number.
- The fault counts make failing candidates visible. A primitive set under which most candidates are undefined shows up in the first generation report.
- "Abort on violation", which SRC-B asks for, holds for system faults only.

## How it could be misread

- **An invalid candidate as an error of the run.** Outputs call the two by different words, fault and error, and place them in different parts of a result.
- **A run with many invalid candidates as a successful search.** The summary shows the count of valid evaluations beside the total, and gates look only at valid candidates.
- **`infeasible` as a judgment of quality.** It says that a candidate is outside what the problem allows. It is not the outcome of a gate and not the verdict of a review, which have words of their own ([ADR-0024](0024-validation-gates.md), [ADR-0025](0025-review-model.md)).
