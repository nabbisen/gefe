# ADR-0006: Random numbers

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-03. Settles conflict X-08
- **Requirements:** REP-01, REP-02, REP-03, REP-04, REP-08, REP-10, REP-11, REP-13
- **Related:** D-03; [ADR-0004](0004-core-abstraction.md), [ADR-0015](0015-parallel-evaluation.md), [ADR-0024](0024-validation-gates.md), [ADR-0027](0027-handoff.md); [Core Model](../design/core-model.md#random-streams)
- **Superseded in part by:** [ADR-0043](0043-root-keys-and-purposes.md): a root key is a type of its own, with no child by a number and no stream. [ADR-0047](0047-the-check-sample.md): a driver of the library derives a key too, for the sample of its second check, by purpose and generation

## Context

The owner decided on one reproducibility promise that holds by construction (D-03): a named generator, sampling that gefe owns, and streams that belong to logical units.

The sources name generators that their own documentation calls non-portable (Source Materials Review, check 2), and they split streams by worker thread, which makes a result depend on the number of threads (conflict X-08). Stage S1 also found that a named generator is not enough: the routines that turn its output into a bounded integer or a float determine results too, and they change between versions of the usual library (Initial Investigation, check 4).

**Verified.**

- A prototype of the generator below, written in safe Rust without a dependency, produced 100,000 output words equal to those of the `rand_chacha` crate, version 0.10.0, from the same key ([Architecture](../design/architecture.md#evidence), check 3).
- It took 4.2 ns for a 64-bit value, 4.0 ns for a bounded draw, and 73 ns to derive a stream and draw from it once, on one machine under other load (check 4).
- A run that used it gave identical results on 1, 2, 3 and 8 threads (check 5).

## Decision

### The generator

ChaCha with 8 rounds, used as a keyed, counter-based generator: a 256-bit key, a 64-bit block counter and a 64-bit domain value. Its name in every result is `chacha8`.

gefe carries its own implementation in `gefe-core`. It is about sixty lines of integer arithmetic: addition, rotation and exclusive or. Tests compare it with a published implementation, word for word.

### Seed, keys and streams

1. **A seed is a 64-bit unsigned number.** It is shown in decimal. In a file it is a string of decimal digits, like every 64-bit integer ([ADR-0017](0017-artifacts-and-persistence.md)).
2. **A key is 256 bits.** The root key of a run is derived from its seed.
3. **A key has children.** `key.derive(label)` gives the child key for a 64-bit label. Children of different labels are independent of each other and of their parent.
4. **A key has one stream**, `key.stream()`, of type `Rng`.
5. **Every stream belongs to a logical unit.** The engine derives one key for each purpose, below it one for each generation, and below that one for each slot: the individual being created, or the child being made. Selection, crossover and mutation for one child draw from that child's stream.
6. **No stream belongs to a thread.** Nothing in the derivation knows how many threads there are.
7. **The split of a data set has a seed of its own** ([ADR-0014](0014-symbolic-regression.md)). Runs that differ in their seed then work on the same rows.

Derivation and output use the same block function under different domain values, so a derived key never repeats a piece of an output stream. The exact construction is part of the reproducibility promise. It is specified in [Core Model](../design/core-model.md#random-streams), and fixed by known-answer tests.

### Sampling

gefe owns every routine that turns generator output into a value, and each is specified:

| Routine | Method |
|---|---|
| A 64-bit value | Two 32-bit words of output, low word first |
| An integer below a bound | Widening multiplication with rejection. No bias |
| An index into a collection | The routine above, computed in 64 bits on every platform |
| A float in the unit interval | The top 53 bits of a 64-bit value, scaled |
| A yes or no with a given chance | A unit float compared with the chance |
| A shuffle | Fisher–Yates, from the last position down |
| A normally distributed float | The polar method, with logarithm and square root from `gefe-math` |

No routine panics. A draw from an empty range cannot be expressed.

### Rules

1. `Rng` is one concrete type. No trait of gefe is generic over a generator.
2. Library code has no global generator and no thread-local one, and never takes a seed from the clock or the operating system (REP-04). Only a command can do so, on explicit request ([ADR-0019](0019-entry-points-and-jobs.md)).
3. gefe's evaluators draw no random numbers. An evaluator is a function of the candidate ([ADR-0004](0004-core-abstraction.md)).
4. Changing the generator, the derivation, a sampling routine, or the order in which an operator draws changes results. Each such change is listed in the changelog as breaking reproducibility (REP-10).

## Options considered

1. **The standard generators of the `rand` crate, seeded (the sources).** Familiar. Documented as free to change their algorithm in any release, and the sampling routines belong to the crate. The promise would rest on code gefe does not control. An exact pin would fix that, and would force the same exact version on every user of gefe.
2. **A small fast generator such as a xoshiro or PCG variant, own code.** Fastest. Independent streams need jump functions or ad-hoc reseeding, and neither gives a principled tree of streams.
3. **A counter-based generator, own code: ChaCha with 8 rounds.** Chosen. Streams are made by deriving keys, to any depth, without coordination. The algorithm is public and widely implemented, so the implementation can be checked against others. It uses only integer operations, which behave the same everywhere.
4. **The same algorithm from a crate.** Less code to write. It brings the `rand` trait stack with it, and the derivation and sampling would still be gefe's own.

Speed was measured, not assumed: deriving a child's stream and drawing once took 73 ns ([Architecture](../design/architecture.md#evidence), check 4). That is small beside an evaluation that takes microseconds, and of the same order as the evaluation of a trivial fitness function. The second case is accepted: such a run is fast in any event.

## Consequences

- `gefe-core` contains a generator. It is small, and a test holds it to a reference.
- Users cannot plug in another generator. In exchange, one name in a result says everything about the randomness of a run.
- An operator that a user writes draws from the `Rng` it is given, and is as reproducible as gefe's own.
- An evaluator that needs randomness, such as one that samples rows, has to derive it from the candidate or from a key that its author stores in it. Noisy evaluation is not supported by the first engine ([Deferred Functionality](../design/deferred.md)).

## How it could be misread

- **"ChaCha" as a security feature.** The generator is chosen for streams that can be split and for a public specification. gefe makes no secrecy claim, and a seed is not a secret. The API documentation says so, and offers nothing named "secure".
- **"Same seed, same result" across versions.** The promise holds for one gefe version (REP-09). Every result records the version and the generator name.
- **A seed as a quality setting.** Every seed is as good as any other. The documentation of the seed says so, to keep users from hunting for a "good" seed.

## Open points

- The statistical checks of the sampling routines are part of the testing strategy ([ADR-0028](0028-testing-strategy.md)).
