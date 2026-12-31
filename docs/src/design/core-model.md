# Core Model

*Part of the [Architecture](architecture.md), stage S2. Status: proposed.*

This page defines the data structures and traits of `gefe-core` and `gefe-engine`: what every representation, problem, driver and record is built on. The code blocks show the shape of the API. Names of builders and helper methods are settled in the RFC of the first milestone, [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md); the structure, the semantics and the rules on this page are the design.

Both crates build without the standard library and without `unsafe`, and have no third-party dependency.

## Overview

| Concept | Type or trait | Crate |
|---|---|---|
| Seed, root key, purpose, key, random stream | `Seed`, `RootKey`, `Purpose`, `Key`, `Rng` | `gefe-core` |
| A chance | `Probability` | `gefe-core` |
| What is optimized | `Direction`, `Objective`, `Objectives` | `gefe-core` |
| How a tie in rank is broken | `Ties` | `gefe-core` |
| How good a candidate is | `Fitness`; `Evaluation` | `gefe-core` |
| Why a candidate has no fitness | `Fault` | `gefe-core` |
| Creating and varying genotypes | `Init`, `Crossover`, `Mutate`, `Vary` | `gefe-core` |
| From genotype to phenotype | `Mapping` | `gefe-core` |
| Judging a candidate | `Evaluate` | `gefe-core` |
| A member of a population | `Individual` | `gefe-core` |
| A population in rank order, and choosing parents from it | `Ranking`, `RankingView`, `Rank`, `Select` | `gefe-core` |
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

Decided in [ADR-0006](../adr/0006-random-numbers.md), and for the root key and the purposes in [ADR-0043](../adr/0043-root-keys-and-purposes.md). The construction below is part of the reproducibility promise: changing any line of it changes results, and is recorded as such.

```rust
pub struct Seed(pub u64);

/// The root key of a seed or of a digest. It has no stream.
pub struct RootKey { /* 256 bits */ }

impl RootKey {
    pub fn from_seed(seed: Seed) -> RootKey;
    /// The root key of a digest: of the identity of a candidate.
    pub fn from_digest(digest: &[u8; 32]) -> RootKey;
    /// The key of a purpose.
    pub fn for_purpose(&self, purpose: Purpose) -> Key;
}

/// What a key below a root key is for. Not exhaustive.
pub enum Purpose { Initialization, Variation, DataSplit, Caller, DomainPoints, TestVectors, CheckSample }

pub struct Key { /* 256 bits */ }

impl Key {
    /// The child key for a label.
    pub fn derive(&self, label: u64) -> Key;
    /// The stream of this key. It takes the key.
    pub fn stream(self) -> Rng;
}

/// A chance: a finite number from 0 to 1, checked where it is made.
pub struct Probability { /* ... */ }

pub struct Rng { /* a key, a block counter, one buffered block */ }

impl Rng {
    pub fn next_u64(&mut self) -> u64;
    pub fn below(&mut self, bound: NonZeroU64) -> u64;
    pub fn index(&mut self, len: NonZeroUsize) -> usize;
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T>;
    pub fn unit(&mut self) -> f64;
    pub fn chance(&mut self, probability: Probability) -> bool;
    pub fn normal(&mut self) -> f64;
    pub fn shuffle<T>(&mut self, items: &mut [T]);
}
```

A key makes one stream: `stream` takes its key, and neither a `RootKey`, a `Key` nor an `Rng` can be copied or cloned. Two streams with the same numbers come only from running the same derivation twice, from the same seed or digest. In another run, that is how a run is repeated. In the same run it gives the same numbers a second time: a key that is kept gives each of its children again, as often as it is asked, so code that draws in a loop derives by a label that differs in each pass. A root key has no stream and no child by a number, so that every stream has a purpose, and the purpose has a name in the code that makes the stream. A chance is a type of its own, so that it cannot be swapped with another number, and so that a NaN is refused where it is made and does not come to mean "never". Both were settled by [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md).

### The generator

The block function is ChaCha with 8 rounds. Its input is sixteen 32-bit words: the four constants of the algorithm, eight words of key, two words of block counter with the low word first, and two words of domain with the low word first. Its output is sixteen words.

| Operation | Definition |
|---|---|
| Root key of a seed | With the key whose first two words are the low and the high half of the seed, and whose other words are zero: the first eight output words of the block with counter 0 and domain 2 |
| Root key of a digest | With the key whose eight words are the 32 bytes of the digest in order, four bytes to a word with the low byte first: the first eight output words of the block with counter 0 and domain 3 |
| `for_purpose(purpose)` | With the root key: the first eight output words of the block whose counter is the label of the purpose, and domain 1 |
| `derive(label)` | The first eight output words of the block with counter `label` and domain 1 |
| `stream()` | The output words of the blocks with counters 0, 1, 2, … and domain 0, in order |

Output and derivation use different domains, so no child key repeats a piece of a stream. A root key has a domain of its own, one for a seed and one for a digest: no seed and no digest give the same key by construction, and no child of a key is a root key by construction.

### Sampling

| Routine | Definition |
|---|---|
| `next_u64` | Two words of the stream; the first is the low half |
| `below(n)` | With `x` a 64-bit draw, take the 128-bit product `x * n`. If its low half is below `n`, compute `t = (2^64 - n) mod n` and draw again while the low half is below `t`. The result is the high half |
| `index(len)` | `below(len)`, computed in 64 bits on every platform |
| `pick(items)` | The item at `index(len)`; nothing for an empty slice, and then nothing is drawn |
| `unit` | The upper 53 bits of a 64-bit draw, times 2^-53. In the half-open interval from 0 to 1 |
| `chance(p)` | `unit() < p`, for a `Probability`. Never for 0, always for 1, and one draw in every case |
| `normal` | The polar method: draw `u` and `v` as `2 * unit() - 1` until `s = u*u + v*v` lies strictly between 0 and 1; the result is `u * sqrt(-2 * ln(s) / s)`, with the functions of `gefe-math`. One value for each call |
| `shuffle` | For `i` from the last position down to 1: swap position `i` with position `below(i + 1)` |

No routine panics. A draw from an empty range cannot be written, because the bound's type excludes zero.

### Who draws from which stream

A seed has one root key, and so has the identity of a candidate. A stream of a search is derived from a root key by purpose, then by generation, then by slot: `root.for_purpose(purpose).derive(generation).derive(slot).stream()`. The stream of a check sample is derived by purpose and by generation, by a driver and not by the search ([ADR-0047](../adr/0047-the-check-sample.md)). The other streams are derived by purpose alone: `root.for_purpose(purpose).stream()`.

| Purpose | Label | Root key of | Below the purpose | Used for |
|---|---:|---|---|---|
| Initialization | 1 | The seed of the run | Generation, then slot | Creating the individual of that slot. The standard engine initializes in generation 0 only |
| Variation | 2 | The seed of the run | Generation, then slot | Choosing the parents of that child and making it |
| Data split | 3 | The split seed | — | Assigning rows to sets ([ADR-0014](../adr/0014-symbolic-regression.md)) |
| The caller's own use | 4 | The seed of the run | Whatever the caller derives | Anything a user's code needs that is not one of the above |
| Domain points | 5 | The identity of a candidate | — | The points at which gates check a declared domain, and then those on the margin around it ([ADR-0024](../adr/0024-validation-gates.md)) |
| Test vectors | 6 | The identity of a candidate | — | The inputs of the test vectors of a bundle ([ADR-0027](../adr/0027-handoff.md)) |
| Check sample | 7 | The seed of the run | Generation | Choosing the candidate of a batch that a driver of the library evaluates a second time ([ADR-0047](../adr/0047-the-check-sample.md)). Built with the drivers |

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
- `Fitness::new` does not know the objectives. A fitness whose number of values differs from the number of objectives is a broken contract of the evaluator, not a property of the candidate: `tell` refuses the batch with an error. For the evaluation of a stated answer, which no `tell` sees, a driver of the library has an error of its own ([Execution](execution.md#the-loop), step 2).
- There is no ordering on `Fitness` alone. An order needs the objectives, and a rule for ties.
- The name of an objective is restricted where it enters: ASCII letters, digits and `_`, starting with a letter, and at most 64 bytes. The number of objectives has a ceiling. Both were added by [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md): a name reaches every result and every summary, and every size has a limit ([ADR-0022](../adr/0022-limits.md)).

### The order

A fitness is **better** than another, under given objectives, if at the first objective where their values differ its value is the better one in that objective's direction. Two fitnesses with the same values are equally good.

For two individuals `a` and `b` of one run:

1. If one is valid and the other is not, the valid one ranks first.
2. If both are valid and one has the better fitness, it ranks first.
3. Otherwise, the identifiers decide: under `Ties::Older` the lower identifier ranks first, under `Ties::Newer` the higher.

Identifiers are unique, so two different individuals never rank equal.

The function that holds the order is total for whatever it is given, also for entries that no run produces: two entries that share an identifier, or a fitness whose number of values is not that of the objectives. It then compares the values that both have and that have an objective; the fitness with more of them ranks first, so that a fitness of no values ranks after every other fitness; and the identifiers decide last. Two entries are equal only with the same identifier and with evaluations of which neither ranks first. A sort by an order that is not total may panic, and the sort of a ranking is public ([RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)).

```rust
pub enum Ties { Older, Newer }
```

`Ties` is a type of `gefe-core`, because the order is defined here.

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

A fault is to follow from the candidate and the definition alone, so that the same candidate has the same fault on every machine and at every speed. gefe's own parts keep this, and an evaluator of the caller's own is trusted to. An evaluation that is ended, for its time, for its memory or because its process died, ends its run, and is never counted under one of these kinds ([ADR-0050](../adr/0050-room-for-isolated-evaluation.md)). A run that goes on past such a candidate is deferred: it comes only by a decision of the owner, under the four conditions of [ADR-0051](../adr/0051-an-evaluation-that-was-ended.md).

Everything else that can go wrong is an error: a typed enumeration in the crate that raises it, implementing `core::error::Error`. A variant can get a further field in a later version, so another crate builds an error of `gefe-core` through a function of the error type, and reads one without naming every field. The errors of this layer:

| Error | Raised by | Variants say |
|---|---|---|
| `ConfigError` | Building a probability, a set of objectives, an engine, one of its standard parts, a set of limits | Which field, and why: a zero, an empty list, a value above its ceiling, outside its range or not finite, two settings that do not fit, a name that is not valid, a name that occurs twice. An error about one element of a list says which |
| `ProtocolError` | `Search::tell`, `step`, and the functions that build a report | The batch has the wrong size; nothing was asked; a fitness has the wrong number of values; the evaluator has another number of objectives than the search, or another name or direction at a stated place; the search has no further generation; a check inside the search failed |

`Debug` of an error shows the variant with its type, as in `ConfigError::Zero`, and then the message, and is written by hand for it. A program that returns its error from `main` prints that form, and so do `unwrap` and `expect`: a derived form would show the fields, and no word of what to do. It holds from the milestone that builds the library on, for the two errors above, for the error of a space, and for the errors of the library ([RFC 002](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)).

The run layer has errors of its own, the first of them the error of a run ([Execution](execution.md#the-error-of-a-run)). It names two system faults that the record's table does not list: a thread that the system refuses, and a floating-point environment that the check sees as changed.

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
    /// One child of its parents: the first, and the others.
    fn vary(&self, first: &G, others: &[&G], rng: &mut Rng) -> G;
}

pub trait Mapping<G: ?Sized> {
    type Phenotype;
    fn phenotype(&self, genotype: &G) -> Result<Self::Phenotype, Fault>;
}

pub trait Evaluate<T: ?Sized> {
    fn objectives(&self) -> Objectives;
    fn evaluate(&self, candidate: &T) -> Evaluation;
    /// The fault that this evaluator gives a candidate by itself, without
    /// reaching the evaluator that it stands in front of, if it does.
    fn fault_in_front(&self, candidate: &T) -> Option<Fault> { None }
}

pub trait Select {
    /// Chooses one parent from the view of a ranking.
    fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v>;
}

pub trait Collect<G> {
    /// Called once for every evaluated individual, in the order of identifiers.
    fn offer(&mut self, individual: &Individual<G>);
}
```

A population in rank order is a type. Nothing but its one sort puts individuals in, so the order holds by the type, and no search has to remember it. The ranking remembers the directions of the objectives that it was sorted under, so no later call states them a second time. A selection is asked through the ranking, sees a view of it, and returns a rank of that view:

```rust
/// Individuals in rank order, best first.
pub struct Ranking<G> { /* ... */ }

impl<G> Ranking<G> {
    /// A ranking of no individuals, under `objectives`.
    pub fn empty(objectives: &Objectives) -> Ranking<G>;
    /// The individuals, ranked by the one order.
    pub fn sort(objectives: &Objectives, ties: Ties, individuals: Vec<Individual<G>>) -> Ranking<G>;
    pub fn as_slice(&self) -> &[Individual<G>];
    pub fn first(&self) -> Option<&Individual<G>>;
    pub fn truncate(&mut self, len: usize);
    pub fn into_vec(self) -> Vec<Individual<G>>;
    /// Asks the selection for one parent. Nothing for an empty ranking.
    pub fn choose<S: Select + ?Sized>(&self, select: &S, rng: &mut Rng) -> Option<&Individual<G>>;
}

/// What a selection sees of a ranking: its evaluations in rank order. Never empty.
pub struct RankingView<'v> { /* ... */ }

impl<'v> RankingView<'v> {
    pub fn len(&self) -> NonZeroUsize;
    /// The directions of the objectives that the ranking was sorted under, in their order.
    pub fn directions(&self) -> impl Iterator<Item = Direction>;
    /// The first rank.
    pub fn best(&self) -> Rank<'v>;
    /// The rank at a position, counted from the best at 0. Nothing beyond the last.
    pub fn rank(&self, position: usize) -> Option<Rank<'v>>;
    /// A rank drawn uniformly.
    pub fn draw(&self, rng: &mut Rng) -> Rank<'v>;
}

/// One position of the view with the mark `'v`.
pub struct Rank<'v> { /* ... */ }

impl<'v> Rank<'v> {
    pub fn position(&self) -> usize;
    pub fn evaluation(&self) -> &'v Evaluation;
    pub fn ranks_before(&self, other: &Rank<'v>) -> bool;
    /// The better of the two.
    pub fn better_of(a: Rank<'v>, b: Rank<'v>) -> Rank<'v>;
}
```

The lifetime `'v` is the mark of one view. A selection is written for every mark, and a rank is had from a view and cannot be made in another way. A `Rank<'v>` therefore exists only for a position of the view that the selection was given: a selection cannot return the rank of another view, or one kept from an earlier call, because such code does not compile. So a selection cannot return a rank outside the population, and the engine needs no error for one. The view and its ranks are also invariant in the mark, as a second lock: the ranks of two views cannot be compared. The promise is as strong as the compiler's check of lifetimes ([RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)).

Only `choose` makes a view, and it finds the individual of the rank itself. No search writes that step, and none can look a rank up in another list. A rank has no ordering of the standard kind: the better rank has the smaller position, and `max` of two ranks would be the worse one. `ranks_before` and `better_of` say what they return.

This form was settled by [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md): the engine is in another crate than these types, so they have to be public, and a public view that any search builds from a slice would have left the rank order, and the lookup of a rank, as duties that only the documentation holds.

Contracts that the types do not express, and that property tests check for every implementation gefe ships:

| Trait | Contract |
|---|---|
| `Init`, `Crossover`, `Mutate`, `Vary` | The result satisfies the invariants of its type, and the limits and the search space of its representation. The result depends only on the part itself, which does not change, on the arguments, and on what is drawn from `rng` |
| `Mapping` | Deterministic. Does not panic for any genotype that satisfies its invariants |
| `Evaluate` | Deterministic: the same candidate gives the same evaluation, on every call, on every thread and in every process. `objectives()` returns the same list every time. An evaluator that needs randomness derives it from the candidate. The two drivers of the library check a part of this contract in every run, by evaluating a sample of candidates twice ([Execution](execution.md#the-loop)). `fault_in_front` is deterministic too, and it is no early exit: a driver evaluates every candidate of a batch. A candidate for which it names a fault has that fault as its evaluation, and whatever holds an evaluator passes that call on, as the forms for a reference and for a box do. It is built with the drivers ([ADR-0047](../adr/0047-the-check-sample.md)). The name was looked at again with their RFC, and stays: "in front" says where the evaluator stands. The documentation of the trait says in its first lines, and not only at the method, that an evaluator in front of another passes the call on, and what follows where one does not ([ADR-0048](../adr/0048-what-the-checks-do-not-find.md)) |
| `Select` | The result depends only on the part itself, which does not change, on the arguments, and on what is drawn from `rng` |
| `Collect` | What it keeps is bounded by a rule that it states, and depends only on the individuals it was offered and their order |

Helpers in `gefe-core`:

| Helper | What it is |
|---|---|
| `minimize(f)`, `maximize(f)` | An evaluator with one objective, from a function that returns a number: a `OneObjective<F>`. A result that is not finite is the fault `undefined` |
| `Mapped { mapping, evaluator }` | An evaluator of genotypes, from a mapping and an evaluator of its phenotype. A failed mapping is the candidate's fault, and `fault_in_front` names it, or what the evaluator behind names for the phenotype ([ADR-0047](../adr/0047-the-check-sample.md)) |
| `()` as a collector | Keeps nothing |
| Implementations for references | Each trait is implemented for a reference to an implementor, so parts can be shared without being moved |
| Implementations for boxes | Each trait is implemented for a `Box` of an implementor, so a part that is chosen at run time, such as a `Box<dyn Select>`, is a part |

Standard parts in `gefe-engine`. Each is built by a constructor that checks its settings; none has a public field.

| Part | What it does | Refused when built |
|---|---|---|
| `Tournament::new(size)` | Draws `size` ranks, and returns the best of them | A size of zero, or one above its ceiling |
| `Cross::new(crossover, chance, mutate)` | Needs two parents. With the chance `chance`, a `Probability`, the child is the crossover of both; otherwise a copy of the first. The child is then mutated | — |
| `MutateOnly::new(mutate)` | Needs one parent. The child is a mutated copy | — |

A variation is given its first parent by itself, and the others as a list ([ADR-0045](../adr/0045-first-parent-of-a-variation.md)), so it has a parent whatever it is given: it returns a child for every number of others, and does not panic. A search gives a variation as many parents as it asks for. Given no second parent, `Cross` returns a mutated copy of the first, as when the parents are not crossed, and makes its one draw all the same. `MutateOnly` looks at the first parent alone.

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

    /// The seed of the run: the one that this search was built with.
    fn seed(&self) -> Seed;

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
2. `tell` takes the evaluations of the pending batch, completes one generation, and clears the batch. Its errors leave the search unchanged. It looks first at whether the search is broken, then at whether it has a further generation, then at whether anything was asked, and then at the batch.
3. Nothing but a successful `tell` changes what `population`, `champion` and `generation` return.
4. Generations are numbered from 0, and generation 0 is the initial population. How far a search has come is always given as the number of its last completed generation, never as a count of generations. The number has 32 bits. When the generation with the largest number is completed, the search has no further one: `ask` returns an empty batch, and `tell` is refused and changes nothing. A search of a caller's own that ends earlier, by its own plan, does the same. The report of the last generation has a next batch of 0, and that is the sign of it. A run ends there: with the stop reason `search_ended`, or with `target_reached` where the target was reached in that generation.
5. A search is given its objectives when it is built, and an evaluator declares its own. The safe way to build a search is from the objectives that its evaluator states. `step`, and every driver, compares the two before anything is evaluated, and refuses a difference.
6. `step` calls the evaluator once for each candidate of a batch, and makes no check evaluation. The checks that the drivers of the library make on an evaluator are then the caller's, and the documentation of `step` says so ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)).
7. Every individual of the population, and the champion, is a candidate of a batch of this search, with the evaluation that it was told. The champion has the fitness of the best valid candidate so far. A search that takes in individuals which were evaluated elsewhere is outside this protocol.
8. A check inside a search that fails is the error `BrokenInvariant`, and never a value that looks right. `tell` returns it. `ask` has no error: a search that meets it there returns an empty batch, and its next `tell` returns the error, as does every `tell` after it ([ADR-0008](../adr/0008-faults-and-errors.md)). A search that has returned this error is broken, which is the one case in which an error of `tell` does not leave it as it was: it asks for nothing more, and `ask` returns an empty batch from then on.
9. A search names the seed that it was built with, and the same one for as long as it lives. Every search has one, also a search that draws nothing. A driver of the library draws the sample of its second check from it, and no driver takes a seed from its caller ([ADR-0047](../adr/0047-the-check-sample.md)). `fault_in_front` and `seed` are built with the drivers: the kernel as it stands has neither.

## The generation report

| Field | Of | Meaning |
|---|---|---|
| `generation` | The run | The number of the generation just completed |
| `evaluations` | The run | Evaluations since the start, this generation included. It never exceeds the largest 64-bit number |
| `batch.evaluated` | The batch | Individuals evaluated in this generation |
| `batch.valid` | The batch | The valid ones among them |
| `batch.faults` | The batch | The invalid ones among them, by kind |
| `batch.best` | The batch | The best fitness among the valid ones. Absent if there is none |
| `population.valid` | The population | Valid individuals in the population after this generation |
| `population.distinct` | The population | Distinct fitness values among them |
| `population.best`, `median`, `worst`, `mean` | The population | Of the first objective, over its valid individuals. Absent if there is none |
| `champion.id` | The champion | Its identifier. `champion` is absent until a valid individual has been seen |
| `champion.fitness` | The champion | Its whole fitness |
| `champion.value` | The champion | Its value of the first objective |
| `improved` | The champion | Whether its fitness is better than the champion's was before this generation. A first champion counts as an improvement |
| `stagnant` | The champion | How many generations have been completed since its fitness last improved: 0 in a generation that improved it. While there is no champion, it is one more than `generation`. It never exceeds the largest 32-bit number |
| `next_batch` | The search | The size of the batch that the search asks next. 0 when it has no further generation |

The mean is the sum in rank order divided by the count. It is absent when that sum is not finite, and a negative zero is given as zero. Each addition of the sum rounds, so a mean can lie outside the range from the worst to the best, by more the more valid individuals there are. The median of an even count is the numerically smaller of the two middle values, whatever the direction of the objective, so that it is always a value that occurs.

A report is built by two functions of `gefe-core`, one for generation 0 and one for the generation after a given report, which a search of a caller's own uses too. They compute what follows from the report before: the number of the generation, the evaluations, `improved` and `stagnant`. They take the counts of the batch, which only the check of the batch makes, the population as a `Ranking`, the champion, and the size of the next batch. They take no objectives: the ranking remembers what it was sorted under. And they refuse with `BrokenInvariant` what cannot be true. Of the population: a ranking under another number or direction of objectives than the report before had, a fitness whose width is not the number of the objectives, or more individuals than were evaluated. Of the batch: counts that were checked under another number or direction of objectives, or another size than the report before gave as the next batch. Of the champion: one without a fitness or with a fitness of another width; one where no candidate was valid so far, or none where one was; one whose fitness is not that of the best valid candidate so far, which is the better of the fitness of the champion before and the best of the batch; none while the population has a valid individual; or one whose fitness is worse than that of the first individual of the population. After a report with a next batch of 0 there is no further report: the builder refuses with `NoFurtherGeneration`. A report is read through methods under the names of this table. It cannot be changed afterwards, so its counts add up for good.

A report has the fault counts of its own batch, and a running total of the evaluations alone. Fault counts can be added outside the kernel: the type has a value of zero, and an addition that gives nothing where the total would not fit in 64 bits, so the total of a value that the public API made always fits. A driver of the library adds the counts of every report, and its outcome states the faults of the run ([RFC 002](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)). A running total in the report would have changed the text that a pinned file is made of.

## The standard engine

```rust
#[non_exhaustive]
pub struct Config {
    pub population: usize,
    pub scheme: Scheme,
    pub ties: Ties,   // of `gefe-core`
}

impl Config {
    pub fn new(population: usize, scheme: Scheme, ties: Ties) -> Config;
}

#[non_exhaustive]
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

`Engine` implements `Search`. `Config` is plain data: it is checked when the engine is built. It is built by `Config::new`, so that a later setting does not break a caller.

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

`tell` checks the whole batch before it changes anything, so a collector is never offered an individual of a batch that was refused or abandoned. It offers the individuals of an accepted batch before it builds the report. A check inside the engine that fails after that leaves the engine broken, with the population, the champion and the number of the generation of its last completed generation, and the collector has then been offered the batch that could not be completed.

Everything the engine holds is bounded: the population, one batch, the champion, its counters, and what the collector keeps by its own rule. `tell` copies no genotype: the champion is one of the population, or is kept apart when it leaves it.

### Limits

```rust
pub struct Limits { /* ... */ }

impl Limits {
    /// The number of the last generation the run may complete. Always present.
    pub fn through_generation(last: u32) -> Limits;
    /// Refused for zero.
    pub fn evaluations(self, limit: u64) -> Result<Limits, ConfigError>;
    /// Refused for zero.
    pub fn stagnation(self, generations: u32) -> Result<Limits, ConfigError>;
    /// Refused if the value is not finite.
    pub fn target(self, value: f64) -> Result<Limits, ConfigError>;

    /// Refuses a search whose first batch is larger than the evaluation limit.
    pub fn check_first_batch<S: Search + ?Sized>(&self, search: &mut S) -> Result<(), ConfigError>;

    /// The stop reason that holds after the report of the last completed generation, if any.
    pub fn check(&self, last: &GenerationReport) -> Option<StopReason>;
}
```

| Limit | Holds when |
|---|---|
| Target | `champion.value` is at the target, or better in the direction of the first objective |
| The search ended | `next_batch` is 0 |
| Generations | `generation` has reached the limit |
| Evaluations | `evaluations` plus `next_batch` would exceed the limit |
| Stagnation | `stagnant` has reached the set number |

The generation limit is the number of a generation. Because generation 0 is the initial population, it is also the number of rounds of variation that the run may complete: one number, read either way.

A search that has no further generation is no limit of the caller's, and `check` gives its reason all the same, from the same report ([ADR-0044](../adr/0044-a-search-that-ends.md)). So a loop that asks `check` after every generation never asks a search that has ended, and ends with a reason where the search ends before a limit holds.

When several hold, the reason is the first in the order above. `check` is a pure function of one report, so a run that is repeated with the same limits stops at the same place, and no limit needs the reports of earlier generations to be kept. The report carries the size of the next batch and the direction of the first objective, so no caller states either. Before the first batch there is no report: `check_first_batch` asks the search for its first batch, which changes nothing, and refuses one that is larger than the evaluation limit.

## How a run ends

```rust
#[non_exhaustive]
pub enum StopReason {
    TargetReached,
    SearchEnded,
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
| `target_reached`, `search_ended`, `generation_limit`, `evaluation_limit`, `stagnation` | `Limits::check` | `completed` |
| `cancelled`, `time_limit` | The driver ([Execution](execution.md#drivers)) | `stopped` |

`StopReason::status()` gives the status of a reason by this table, so no driver pairs the two by hand.

A system fault ends a run with an error. Such a run has no status, no stop reason and no result.

The two statuses answer one question: whether the run ended by itself, at a place that follows from its definition and its counted limits alone, or gefe ended it before its search ended, on a stop request or by a limit that the run does not count. `Status` is exhaustive and stays so. A stop reason that is added has one of the two ([ADR-0050](../adr/0050-room-for-isolated-evaluation.md)). A rule that reads a stop reason names the ones that it holds for: a reason that is added is under no rule by its likeness to another ([ADR-0051](../adr/0051-an-evaluation-that-was-ended.md)).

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
12. **Collector.** A collector is offered every evaluated individual exactly once, in the order of identifiers. Where a search breaks on a batch before it has offered any of it, none of that batch is offered. Where a collector does not return from an offer, the rest of that batch is not offered. In both cases the search offers nothing from then on.
