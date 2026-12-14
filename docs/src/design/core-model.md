# Core Model

*Part of the [Architecture](architecture.md), stage S2. Status: proposed.*

This page defines the data structures and traits of `gefe-core` and `gefe-engine`: what every representation, problem, driver and record is built on. The code blocks show the shape of the API. Names of builders and helper methods are settled in the RFC of the first milestone, [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md); the structure, the semantics and the rules on this page are the design.

Both crates build without the standard library and without `unsafe`, and have no third-party dependency.

## Overview

| Concept | Type or trait | Crate |
|---|---|---|
| Seed, key, random stream | `Seed`, `Key`, `Rng` | `gefe-core` |
| What is optimized | `Direction`, `Objective`, `Objectives` | `gefe-core` |
| How a tie in rank is broken | `Ties` | `gefe-core` |
| How good a candidate is | `Fitness`; `Evaluation` | `gefe-core` |
| Why a candidate has no fitness | `Fault` | `gefe-core` |
| Creating and varying genotypes | `Init`, `Crossover`, `Mutate`, `Vary` | `gefe-core` |
| From genotype to phenotype | `Mapping` | `gefe-core` |
| Judging a candidate | `Evaluate` | `gefe-core` |
| A member of a population | `Individual` | `gefe-core` |
| Choosing parents | `Select`, `Ranked`, `Rank` | `gefe-core` |
| Keeping individuals beside a search | `Collect` | `gefe-core` |
| A search that proposes and is told | `Search` | `gefe-core` |
| What a generation did | `GenerationReport` | `gefe-core` |
| How a run ended | `StopReason`, `Status` | `gefe-core` |
| A check for validation | `Gate`, `GateOutcome`, `GateReport` | `gefe-core` |
| The standard engine | `Engine`, `Config`, `Scheme` | `gefe-engine` |
| Standard selection | `Tournament` | `gefe-engine` |
| Standard variation | `Cross`, `MutateOnly` | `gefe-engine` |
| Limits that a run counts | `Limits` | `gefe-engine` |

A genotype is plain data. It implements no trait of gefe, and the engine asks only that it can be copied.

## Random streams

Decided in [ADR-0006](../adr/0006-random-numbers.md). The construction below is part of the reproducibility promise: changing any line of it changes results, and is recorded as such.

```rust
pub struct Seed(pub u64);

pub struct Key { /* 256 bits */ }

impl Key {
    pub fn from_seed(seed: Seed) -> Key;
    /// The root key of a digest: of the identity of a candidate.
    pub fn from_digest(digest: &[u8; 32]) -> Key;
    /// The child key for a label.
    pub fn derive(&self, label: u64) -> Key;
    /// The stream of this key.
    pub fn stream(&self) -> Rng;
}

pub struct Rng { /* a key, a block counter, one buffered block */ }

impl Rng {
    pub fn next_u64(&mut self) -> u64;
    pub fn below(&mut self, bound: NonZeroU64) -> u64;
    pub fn index(&mut self, len: NonZeroUsize) -> usize;
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T>;
    pub fn unit(&mut self) -> f64;
    pub fn chance(&mut self, probability: f64) -> bool;
    pub fn normal(&mut self) -> f64;
    pub fn shuffle<T>(&mut self, items: &mut [T]);
}
```

### The generator

The block function is ChaCha with 8 rounds. Its input is sixteen 32-bit words: the four constants of the algorithm, eight words of key, two words of block counter with the low word first, and two words of domain with the low word first. Its output is sixteen words.

| Operation | Definition |
|---|---|
| Root key of a seed | A key whose first two words are the low and the high half of the seed, and whose other words are zero; of that key, the child with label 0 |
| Root key of a digest | A key whose eight words are the 32 bytes of the digest in order, four bytes to a word with the low byte first; of that key, the child with label 0 |
| `derive(label)` | The first eight output words of the block with counter `label` and domain 1 |
| `stream()` | The output words of the blocks with counters 0, 1, 2, … and domain 0, in order |

Output and derivation use different domains, so no child key repeats a piece of a stream.

### Sampling

| Routine | Definition |
|---|---|
| `next_u64` | Two words of the stream; the first is the low half |
| `below(n)` | With `x` a 64-bit draw, take the 128-bit product `x * n`. If its low half is below `n`, compute `t = (2^64 - n) mod n` and draw again while the low half is below `t`. The result is the high half |
| `index(len)` | `below(len)`, computed in 64 bits on every platform |
| `pick(items)` | The item at `index(len)`; nothing for an empty slice, and then nothing is drawn |
| `unit` | The upper 53 bits of a 64-bit draw, times 2^-53. In the half-open interval from 0 to 1 |
| `chance(p)` | `unit() < p`. Never for `p` at or below 0 or NaN, always for `p` at or above 1 |
| `normal` | The polar method: draw `u` and `v` as `2 * unit() - 1` until `s = u*u + v*v` lies strictly between 0 and 1; the result is `u * sqrt(-2 * ln(s) / s)`, with the functions of `gefe-math`. One value for each call |
| `shuffle` | For `i` from the last position down to 1: swap position `i` with position `below(i + 1)` |

No routine panics. A draw from an empty range cannot be written, because the bound's type excludes zero.

### Who draws from which stream

A seed has one root key, and so has the identity of a candidate. A stream of a search is derived from a root key by purpose, then by generation, then by slot: `root.derive(purpose).derive(generation).derive(slot).stream()`. The other streams are derived by purpose alone: `root.derive(purpose).stream()`.

| Purpose | Label | Root key of | Below the purpose | Used for |
|---|---:|---|---|---|
| Initialization | 1 | The seed of the run | Generation, then slot | Creating the individual of that slot. The standard engine initializes in generation 0 only |
| Variation | 2 | The seed of the run | Generation, then slot | Choosing the parents of that child and making it |
| Data split | 3 | The split seed | — | Assigning rows to sets ([ADR-0014](../adr/0014-symbolic-regression.md)) |
| The caller's own use | 4 | The seed of the run | Whatever the caller derives | Anything a user's code needs that is not one of the above |
| Domain points | 5 | The identity of a candidate | — | The points at which gates check a declared domain, and then those on the margin around it ([ADR-0024](../adr/0024-validation-gates.md)) |
| Test vectors | 6 | The identity of a candidate | — | The inputs of the test vectors of a bundle ([ADR-0027](../adr/0027-handoff.md)) |

Nothing in the table mentions a thread.

## Objectives and fitness

Decided in [ADR-0007](../adr/0007-fitness-and-ordering.md).

```rust
pub enum Direction { Minimize, Maximize }

pub struct Objective { /* name, direction */ }

/// One objective or more, in order of priority.
pub struct Objectives { /* never empty; names differ; at most a ceiling */ }

/// One finite value for each objective.
pub struct Fitness { /* ... */ }

impl Fitness {
    pub fn new(values: &[f64]) -> Result<Fitness, Fault>;
    pub fn values(&self) -> &[f64];
}

pub type Evaluation = Result<Fitness, Fault>;
```

- `Fitness::new` refuses a NaN or an infinite value with `Fault::Undefined`, and turns a negative zero into a positive one.
- `Fitness::new` does not know the objectives. A fitness whose number of values differs from the number of objectives is a broken contract of the evaluator, not a property of the candidate: `tell` refuses the batch with an error.
- There is no ordering on `Fitness` alone. An order needs the objectives, and a rule for ties.
- The name of an objective is restricted where it enters: ASCII letters, digits and `_`, starting with a letter, and at most 64 bytes. The number of objectives has a ceiling. Both were added by [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md): a name reaches every result and every summary, and every size has a limit ([ADR-0022](../adr/0022-limits.md)).

### The order

A fitness is **better** than another, under given objectives, if at the first objective where their values differ its value is the better one in that objective's direction. Two fitnesses with the same values are equally good.

For two individuals `a` and `b` of one run:

1. If one is valid and the other is not, the valid one ranks first.
2. If both are valid and one has the better fitness, it ranks first.
3. Otherwise, the identifiers decide: under `Ties::Older` the lower identifier ranks first, under `Ties::Newer` the higher.

Identifiers are unique, so two different individuals never rank equal.

```rust
pub enum Ties { Older, Newer }
```

`Ties` is a type of `gefe-core`, because the order is defined here. `gefe-engine` exports it again.

A function of `gefe-core` computes the non-dominated subset of any set of fitness values under given objectives. It is a tool for fronts and plays no part in the order.

## Faults and errors

Decided in [ADR-0008](../adr/0008-faults-and-errors.md).

```rust
#[non_exhaustive]
pub enum Fault {
    Mapping,
    Undefined,
    Budget,
    Limit,
    Infeasible,
}
```

A `Fault` is the reason one candidate has no fitness. It carries no text and no payload: it is counted by kind.

Everything else that can go wrong is an error: a typed enumeration in the crate that raises it, implementing `core::error::Error`. The errors of this layer:

| Error | Raised by | Variants say |
|---|---|---|
| `ConfigError` | Building a set of objectives, an engine, one of its standard parts, a set of limits | Which field, and why |
| `ProtocolError` | `Search::tell`, and `step` | The batch has the wrong size; nothing was asked; a fitness has the wrong number of values; the objectives of the evaluator are not those of the search |

## The parts of a search

Decided in [ADR-0004](../adr/0004-core-abstraction.md).

```rust
pub trait Init<G> {
    fn init(&self, rng: &mut Rng) -> G;
}

pub trait Crossover<G> {
    fn crossover(&self, a: &G, b: &G, rng: &mut Rng) -> G;
}

pub trait Mutate<G: ?Sized> {
    fn mutate(&self, genotype: &mut G, rng: &mut Rng);
}

pub trait Vary<G> {
    /// How many parents one child needs. At least one.
    fn parents(&self) -> usize;
    fn vary(&self, parents: &[&G], rng: &mut Rng) -> G;
}

pub trait Mapping<G: ?Sized> {
    type Phenotype;
    fn phenotype(&self, genotype: &G) -> Result<Self::Phenotype, Fault>;
}

pub trait Evaluate<T: ?Sized> {
    fn objectives(&self) -> Objectives;
    fn evaluate(&self, candidate: &T) -> Evaluation;
}

pub trait Select {
    /// Chooses one parent from the population in rank order.
    fn select<'v>(&self, ranked: &Ranked<'v>, rng: &mut Rng) -> Rank<'v>;
}

pub trait Collect<G> {
    /// Called once for every evaluated individual, in the order of identifiers.
    fn offer(&mut self, individual: &Individual<G>);
}
```

Selection sees the population through two types. A search shows its population, in rank order, to a function for the length of one call, and only the view of that call makes a `Rank`:

```rust
/// The view of a population in rank order, best first. Never empty.
pub struct Ranked<'v> { /* ... */ }

impl Ranked<'_> {
    /// Calls `f` with the view of `population`, which has to be in rank order, best first.
    /// Nothing for an empty population, and `f` is then not called.
    pub fn with<G, R>(
        objectives: &Objectives,
        population: &[Individual<G>],
        f: impl for<'v> FnOnce(&Ranked<'v>) -> R,
    ) -> Option<R>;
}

impl<'v> Ranked<'v> {
    pub fn len(&self) -> NonZeroUsize;
    pub fn objectives(&self) -> &Objectives;
    /// The rank at a position, counted from the best at 0. Nothing beyond the last.
    pub fn rank(&self, position: usize) -> Option<Rank<'v>>;
    /// A rank drawn uniformly.
    pub fn draw(&self, rng: &mut Rng) -> Rank<'v>;
}

/// One position of the view with the mark `'v`. A better rank compares as smaller.
pub struct Rank<'v> { /* ... */ }

impl Rank<'_> {
    pub fn position(&self) -> usize;
    pub fn evaluation(&self) -> &Evaluation;
}
```

The lifetime `'v` is the mark of one view. Both types are invariant in it, and each call of `with` has a mark of its own. A `Rank<'v>` therefore exists only for a position of the view that the selection was given: a selection cannot return the rank of another view, or one kept from an earlier call, because such code does not compile. So a selection cannot return a rank outside the population, and the engine needs no error for one.

That the population is in rank order is the duty of the search that calls `with`. The function is public because the engine is in another crate than these types, and a search of a caller's own needs it too. This form was settled by [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md): with an ordinary public constructor, a selection could have returned the rank of a view of its own.

Contracts that the types do not express, and that property tests check for every implementation gefe ships:

| Trait | Contract |
|---|---|
| `Init`, `Crossover`, `Mutate`, `Vary` | The result satisfies the invariants of its type, and the limits and the search space of its representation. The result depends only on the arguments and on what is drawn from `rng` |
| `Mapping` | Deterministic. Does not panic for any genotype that satisfies its invariants |
| `Evaluate` | Deterministic: the same candidate gives the same evaluation, on every call, on every thread and in every process. `objectives()` returns the same list every time. An evaluator that needs randomness derives it from the candidate. The two drivers of the library check a part of this contract in every run, by evaluating a sample of candidates twice ([Execution](execution.md#the-loop)) |
| `Select` | The result depends only on the arguments and on what is drawn from `rng` |
| `Collect` | What it keeps is bounded by a rule that it states, and depends only on the individuals it was offered and their order |

Helpers in `gefe-core`:

| Helper | What it is |
|---|---|
| `minimize(f)`, `maximize(f)` | An evaluator with one objective, from a function that returns a number. A result that is not finite is the fault `undefined` |
| `Mapped { mapping, evaluator }` | An evaluator of genotypes, from a mapping and an evaluator of its phenotype. A failed mapping is the candidate's fault |
| `()` as a collector | Keeps nothing |
| Implementations for references | Each trait is implemented for a reference to an implementor, so parts can be shared without being moved |

Standard parts in `gefe-engine`. Each is built by a constructor that checks its settings; none has a public field.

| Part | What it does | Refused when built |
|---|---|---|
| `Tournament::new(size)` | Draws `size` ranks, and returns the best of them | A size of zero, or one above its ceiling |
| `Cross::new(crossover, rate, mutate)` | Needs two parents. With chance `rate`, the child is the crossover of both; otherwise a copy of the first. The child is then mutated | A rate that is not a number from 0 to 1 |
| `MutateOnly::new(mutate)` | Needs one parent. The child is a mutated copy | — |

## Individuals

```rust
pub struct Individual<G> { /* ... */ }

impl<G> Individual<G> {
    pub fn id(&self) -> Id;
    pub fn born(&self) -> u32;
    pub fn parents(&self) -> &[Id];
    pub fn genotype(&self) -> &G;
    pub fn evaluation(&self) -> &Evaluation;
}
```

| Field | Meaning |
|---|---|
| `id` | A 64-bit number, unique within the run, given in the order of creation: the individuals of generation 0 in slot order, then the children of each generation in slot order |
| `born` | The number of the generation in which the individual was created and evaluated |
| `parents` | The identifiers of the parents it was made from. Empty in generation 0 |
| `genotype` | The genotype |
| `evaluation` | Its fitness, or its fault |

An individual is never changed after it has been evaluated.

## The search protocol

Decided in [ADR-0005](../adr/0005-engine-control.md).

```rust
pub trait Search {
    type Genotype;

    fn objectives(&self) -> &Objectives;

    /// The genotypes that await evaluation.
    fn ask(&mut self) -> &[Self::Genotype];

    /// The evaluations of the batch last asked for, in its order.
    fn tell(&mut self, evaluations: Vec<Evaluation>) -> Result<GenerationReport, ProtocolError>;

    /// The current population, best first.
    fn population(&self) -> &[Individual<Self::Genotype>];

    /// The best valid individual seen so far, if any.
    fn champion(&self) -> Option<&Individual<Self::Genotype>>;

    /// The number of the last completed generation, if any.
    fn generation(&self) -> Option<u32>;
}

/// One generation, with evaluation in sequence.
pub fn step<S, E>(search: &mut S, evaluator: &E) -> Result<GenerationReport, ProtocolError>
where
    S: Search + ?Sized,
    E: Evaluate<S::Genotype> + ?Sized;
```

Rules of the protocol:

1. `ask` prepares a batch if none is pending, and returns the pending batch. Calling it again returns the same batch.
2. `tell` takes the evaluations of the pending batch, completes one generation, and clears the batch. Its errors leave the search unchanged.
3. Nothing but a successful `tell` changes what `population`, `champion` and `generation` return.
4. Generations are numbered from 0, and generation 0 is the initial population. How far a search has come is always given as the number of its last completed generation, never as a count of generations. The number has 32 bits. When the generation with the largest number is completed, the search has no further one: `ask` returns an empty batch, and `tell` is refused and changes nothing.
5. A search is given its objectives when it is built, and an evaluator declares its own. `step`, and every driver, compares the two before anything is evaluated, and refuses a difference.
6. `step` calls the evaluator once for each candidate that is evaluated, and makes no check evaluation. The checks that the drivers of the library make on an evaluator are then the caller's, and the documentation of `step` says so ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)).

## The generation report

| Field | Of | Meaning |
|---|---|---|
| `generation` | The run | The number of the generation just completed |
| `evaluations` | The run | Evaluations since the start, this generation included |
| `batch.evaluated` | The batch | Individuals evaluated in this generation |
| `batch.valid` | The batch | The valid ones among them |
| `batch.faults` | The batch | The invalid ones among them, by kind |
| `population.valid` | The population | Valid individuals in the population after this generation |
| `population.distinct` | The population | Distinct fitness values among them |
| `population.best`, `median`, `worst`, `mean` | The population | Of the first objective, over its valid individuals. Absent if there is none |
| `champion.id` | The champion | Its identifier. `champion` is absent until a valid individual has been seen |
| `champion.value` | The champion | Its value of the first objective |
| `improved` | The champion | Whether its fitness is better than the champion's was before this generation. A first champion counts as an improvement |
| `stagnant` | The champion | How many generations have been completed since its fitness last improved: 0 in a generation that improved it. While there is no champion, it is one more than `generation`. It never exceeds the largest 32-bit number |

The mean is the sum in rank order divided by the count. It is absent when that sum is not finite. The median of an even count is the numerically smaller of the two middle values, whatever the direction of the objective, so that it is always a value that occurs.

A report is built in one place, by a function of `gefe-core` that a search of a caller's own uses too, and it is read through methods under the names of this table. It cannot be changed afterwards, so its counts add up for good.

## The standard engine

```rust
pub struct Config {
    pub population: usize,
    pub scheme: Scheme,
    pub ties: Ties,   // of `gefe-core`
}

pub enum Scheme {
    Generational { elites: usize },
    Plus { offspring: usize },
    Comma { offspring: usize },
}

pub struct Engine<G, I, S, V, C = ()> { /* ... */ }

impl<G, I, S, V> Engine<G, I, S, V>
where
    G: Clone,
    I: Init<G>,
    S: Select,
    V: Vary<G>,
{
    pub fn new(
        config: Config,
        objectives: Objectives,
        seed: Seed,
        init: I,
        select: S,
        vary: V,
    ) -> Result<Self, ConfigError>;
}

impl<G, I, S, V, C> Engine<G, I, S, V, C>
where
    G: Clone,
    I: Init<G>,
    S: Select,
    V: Vary<G>,
    C: Collect<G>,
{
    /// As `new`, with a collector that is offered every evaluated individual.
    pub fn with_collector(
        config: Config,
        objectives: Objectives,
        seed: Seed,
        init: I,
        select: S,
        vary: V,
        collector: C,
    ) -> Result<Self, ConfigError>;

    pub fn collector(&self) -> &C;
}
```

`Engine` implements `Search`. `Config` is plain data: it is checked when the engine is built.

### What is refused when an engine is built

| Setting | Refused when |
|---|---|
| `population` | Zero, or above the engine's maximum |
| `elites` | Not below `population` |
| `offspring` | Zero; above the engine's maximum; for `Comma`, below `population` |
| The variation's `parents()` | Zero, or above `population` |

### One generation

Generation 0:

1. `ask`: for each slot from 0 to `population - 1`, the initializer creates a genotype from the stream of generation 0 and that slot.
2. `tell`: the genotypes become individuals, in slot order. Each is offered to the collector. They are ranked, and they are the population.
3. The champion is set, as below.

Generation `n`, from 1 on:

1. `ask`: for each offspring slot, in order, take the stream of generation `n` and that slot. Ask the selection for as many parents as the variation needs, one after the other, from that stream. Give the parents' genotypes to the variation, with the same stream. The result is the child of that slot.
2. `tell`: the children become individuals, in slot order. Each is offered to the collector. The next population is formed by the scheme, and ranked:

| Scheme | Offspring in each generation | Next population |
|---|---|---|
| `Generational { elites }` | `population - elites` | The first `elites` individuals of the current ranking, and all offspring |
| `Plus { offspring }` | `offspring` | The first `population` of the current population and the offspring ranked together |
| `Comma { offspring }` | `offspring` | The first `population` of the offspring ranked alone |

3. The champion is updated: if the first individual of the new ranking is valid, and either there is no champion yet or it ranks before the champion, it becomes the champion.

`tell` checks the whole batch before it changes anything, so a collector is never offered an individual of a batch that was refused or abandoned.

Everything the engine holds is bounded: the population, one batch, the champion, its counters, and what the collector keeps by its own rule.

### Limits

```rust
pub struct Limits { /* ... */ }

impl Limits {
    /// The number of the last generation the run may complete. Always present.
    pub fn generations(limit: u32) -> Limits;
    pub fn evaluations(self, limit: NonZeroU64) -> Limits;
    pub fn stagnation(self, generations: NonZeroU32) -> Limits;
    /// Refused if the value is not finite.
    pub fn target(self, value: f64) -> Result<Limits, ConfigError>;

    /// The stop reason that holds after the report of the last completed generation, if any.
    pub fn check(&self, objectives: &Objectives, next_batch: usize, last: &GenerationReport)
        -> Option<StopReason>;
}
```

| Limit | Holds when |
|---|---|
| Target | `champion.value` is at the target, or better in the direction of the first objective |
| Generations | `generation` has reached the limit |
| Evaluations | `evaluations` plus the size of the next batch would exceed the limit |
| Stagnation | `stagnant` has reached the set number |

The generation limit is the number of a generation. Because generation 0 is the initial population, it is also the number of rounds of variation that the run may complete: one number, read either way.

When several hold, the reason is the first in the order above. `check` is a pure function of one report, so a run that is repeated with the same limits stops at the same place, and no limit needs the reports of earlier generations to be kept.

## How a run ends

```rust
#[non_exhaustive]
pub enum StopReason {
    TargetReached,
    GenerationLimit,
    EvaluationLimit,
    Stagnation,
    Cancelled,
    TimeLimit,
}

pub enum Status { Completed, Stopped }
```

| Identifier | Set by | Status |
|---|---|---|
| `target_reached`, `generation_limit`, `evaluation_limit`, `stagnation` | `Limits::check` | `completed` |
| `cancelled`, `time_limit` | The driver ([Execution](execution.md#drivers)) | `stopped` |

A system fault ends a run with an error. Such a run has no status, no stop reason and no result.

## Validation vocabulary

`gefe-core` defines the words that validation uses, so that the crates that produce, record and show validation results share them.

```rust
pub trait Gate<C: ?Sized> {
    fn name(&self) -> &'static str;
    fn check(&self, candidate: &C) -> GateReport;
}

pub enum GateOutcome { Pass, Fail, NotRun }
```

Which gates exist, in which order they run, and what follows from each outcome is decided in [ADR-0024](../adr/0024-validation-gates.md). A gate that gefe ships is named and versioned there. A `Gate` of the caller's own is code of the caller, and exists in the Rust API only ([ADR-0021](../adr/0021-trust-boundaries.md)).

## Invariants

The statements below follow from the design. They are what the property tests of the first milestone are derived from (PRN-06).

1. **Total order.** For any two different individuals of a run, exactly one ranks before the other, and the relation is transitive.
2. **No value that is not finite.** No `Fitness` holds a NaN or an infinity, and no report field does.
3. **Counts add up.** In every report, `batch.valid` plus the sum of `batch.faults` equals `batch.evaluated`, and `evaluations` is the sum of `batch.evaluated` over the generations so far.
4. **Bounded evaluations.** The evaluations of the search never exceed the evaluation limit of the run. A driver of the library calls the evaluator more often, for its check evaluations. It counts them by themselves, and their number is bounded before the run starts ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)).
5. **Elitism.** Under `Plus`, and under `Generational` with at least one elite, the first individual of a generation never ranks after the first of the generation before. The champion is valid, and never ranks after an earlier champion, under any scheme.
6. **State changes in `tell` only.** Any number of `ask` calls between two `tell` calls returns the same batch and changes nothing observable.
7. **Replay.** Two runs with the same definition are identical generation by generation, as far as both go. A run stopped after generation `n` equals a run with the generation limit `n`.
8. **Independence of the driver.** The sequence of reports does not depend on how, or on how many threads, the batch was evaluated. It is the same with and without check evaluations.
9. **Closure.** Every genotype that an initializer or an operator of gefe returns satisfies the invariants of its type, and the limits and the search space of its representation.
10. **Bounded state.** The memory the engine holds is a function of its configuration, not of how far the run has come. A collector states its own bound.
11. **Identifiers.** Identifiers are unique within a run and increase in the order of creation.
12. **Collector.** A collector is offered every evaluated individual exactly once, in the order of identifiers.
