# ADR-0007: Fitness and ordering

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-04. Settles conflict X-29
- **Requirements:** ENG-09, ENG-10, ENG-11, ENG-13, REP-13
- **Related:** D-03; [ADR-0005](0005-engine-control.md), [ADR-0008](0008-faults-and-errors.md), [ADR-0014](0014-symbolic-regression.md); [Core Model](../design/core-model.md#objectives-and-fitness)

## Context

The sources give fitness three shapes (conflict X-29): a bare `f64` in SRC-B, a family of validated, scaled and vector types in SRC-C, and error measures with a complexity value in SRC-A.

A bare float can be NaN, and a NaN breaks every ordering it enters. A bare float also says nothing about its direction, so users end up negating values. And where two individuals compare equal, the result of a sort depends on the sorting routine, which may change with the Rust version.

## Decision

### Objectives

An evaluator declares its objectives: an ordered list of at least one objective, each with a name and a direction, `minimize` or `maximize`. The list is the same for every candidate of a run.

### Fitness

A fitness is one finite `f64` for each declared objective, in the direction the user thinks in. Nothing is negated.

A fitness is built through one constructor:

- A NaN or an infinite value is refused, and the candidate has the fault `undefined` ([ADR-0008](0008-faults-and-errors.md)).
- A negative zero becomes a positive zero.

The constructor does not know the objectives. A fitness whose number of values differs from the number of objectives is refused when the search is told ([ADR-0005](0005-engine-control.md)). It is a system fault, because it is an error in the evaluator and not a property of the candidate.

An invalid individual has no fitness. It is never given a penalty value.

### One total order

Every ranking in gefe uses the same order:

1. A valid individual ranks before an invalid one.
2. Among valid individuals, the first objective decides, in its direction. An exact tie goes to the next objective, and so on.
3. A tie in every objective is broken by the identifier of the individual, by the rule the run was configured with: the older individual first, or the newer one first.
4. Invalid individuals are ordered among themselves by identifier, under the same rule.

Identifiers are unique within a run, so the order is total, and no result depends on a sorting routine.

### More than one objective

The standard engine ranks by priority: the order in which objectives are declared is their order of importance. A later objective only breaks exact ties in the earlier ones. Every result states the ranking in words.

A front of non-dominated candidates is computed by a function of `gefe-core`, from any set of fitness values (ENG-13). The first front that gefe produces is the front of accuracy against complexity in symbolic regression, which is kept by an archive beside the search ([ADR-0014](0014-symbolic-regression.md)). An engine that selects by dominance is a further implementation of the search protocol, and is deferred ([Deferred Functionality](../design/deferred.md)).

### Elitism

With the total order, "the best never gets worse" has an exact meaning: under the schemes that keep the best ([ADR-0005](0005-engine-control.md)), the first individual of generation n+1 never ranks after the first individual of generation n.

## Options considered

1. **A bare `f64` (SRC-B).** Nothing to learn. Admits NaN, carries no direction, cannot hold a second objective.
2. **A family of fitness types (SRC-C).** A type for each use. Several types for one idea, and a user has to choose among them before running anything.
3. **One validated type with declared objectives.** Chosen.

For invalid individuals:

1. **A penalty value.** The loop stays simple. A penalty is a number that enters every statistic, hides how many candidates failed, and can pass for a score.
2. **No fitness.** Chosen. The count of invalid individuals is part of every generation report.

For several objectives in the first engine:

1. **A weighted sum.** One number again. The weights are arbitrary, and they mix units.
2. **Selection by dominance.** The general answer. A second engine, before the first one is proven.
3. **Priority order.** Chosen for the standard engine. Exact, simple, and enough for "prefer the smaller of two equally accurate candidates".

## Consequences

- A user's evaluator returns plain numbers through `minimize` or `maximize`. The constructor runs on every evaluation.
- A single-objective fitness needs no allocation.
- Statistics such as the mean are computed over valid individuals only, and are reported with the count of valid ones.
- With priority order, a second objective has little pressure while exact ties in the first are rare. For symbolic regression this means that complexity is held by hard limits and by the archive, not by the ranking.

## How it could be misread

- **Two objectives as a trade-off.** A user who declares error and size may expect a search along a front. The standard engine does not do that: it ranks by priority. The documentation of the engine says so, the result says "ranked by error, then size", and the front of symbolic regression is labeled as coming from the archive.
- **"Best" without an objective.** Every output that says "best" names the objective and the direction.
- **An invalid individual as "fitness 0" or "infinitely bad".** It has no value at all, and outputs show the fault in place of a number.
