# RFC 001 — Kernel

**Status.** Implemented (unreleased). The milestone ended on 2026-12-29, and its outcome is the last section of this RFC. It was accepted on 2026-12-15, as [ADR-0041](../../docs/src/adr/0041-architect-builds-the-foundation.md) has it for a milestone that the architect builds: a second reviewer read it together with its handoff, the findings were taken up, no open question blocked a unit, and the owner said that the work may start. The corrections that followed that reading were not read a second time; the review of each unit read the part of the RFC that the unit built.
**Tracks.** Milestone M1, Kernel, of the [implementation plan](../../docs/src/project/implementation-plan.md#m1-kernel): the first milestone of phase 1, GA from Rust.
**Touches.** The workspace and its tools; CI; the crates `gefe-math`, `gefe-core`, `gefe-engine` and `gefe-ga`; the packages of joint tests and of benchmarks; the documentation for contributors and the reference.

## Summary

M1 builds the part on which reproducibility and every invariant rest: the workspace with its gates, the first math functions in software, random streams, the model of a search, the standard engine with three schemes, and two GA genotypes.

Afterwards a search can be driven from Rust, one generation at a time, with `step`. The same seed gives the same run, bit for bit, on Linux, macOS and Windows, in a debug and in a release build. Nothing is released by this milestone: the library that users call is M2, and release 0.1.0 follows it.

## Motivation

Everything later is built on these four crates and on these gates. A fault in the generator, in the order, or in a gate would be inherited by every representation and every result. They are therefore built first, alone, and held to pinned references before anything depends on them.

The roadmap entry is phase 1, milestone M1.

## Scope

Included:

- The workspace: manifests, lints, the lists of forbidden methods and macros, the file that names the versions of the compiler and of the tools, the gate scripts, the guard for heavy runs, the checks of the dependency rules, of the manifests, of the built tree and of the workflows, the checks of the supply chain.
- CI on the service of the repository's host, for the three supported platforms.
- `gefe-math`: square root, natural logarithm, and the check of the floating-point environment, with the record of carried code.
- `gefe-core`: seeds, keys, streams and sampling; objectives, fitness and the order; faults and errors; the traits of a search; individuals and their ranking; the protocol with `step`; the generation report; stop reasons.
- `gefe-engine`: the engine with its three schemes, tournament selection, the two standard variations, the collector that keeps nothing, and the limits that a run counts.
- `gefe-ga`: real vectors and bit strings, with their spaces, initializers and operators.
- The package of joint tests with the example, and the benchmark package.
- Documentation: the API documentation, a page for contributors, a page of measurements, and in the reference the minimum Rust version with its reason, the table of limits and the table of platform differences.

Left out, with where it goes:

| Left out | Goes to |
|---|---|
| Time limits, stopping, threads, the library `gefe`, the checks on an evaluator | M2 |
| The check that the parts of one search were made from one space. M1 gives every part its space to read | M2, with the builders |
| Integer vectors, permutations, arithmetic crossover | M2 |
| Files, commands, the validation vocabulary (`Gate`, `GateOutcome`, `GateReport`) | M3 |
| The non-dominated subset of a set of fitness values | M5 |
| Fuzz targets. M1 builds no reader | M3, with the first reader |
| A release | After M2 |

The contribution policy of the repository (decision D-11) is due with this milestone. It is a public policy, so the architect drafts it and the owner approves it. It is no unit of the handoff.

## Requirements and constraints

**Requirement rows.** PRN-11; CON-01, CON-02, CON-03; ARC-03, ARC-04, ARC-05; ENG-01 to ENG-12, ENG-14, ENG-15, ENG-20; GA-01, GA-02, GA-03, GA-06; GP-05, GP-07; EVL-05, EVL-07; REP-01 to REP-04, REP-09 to REP-11, REP-13 to REP-15; TEL-01, TEL-04; API-06; SAF-12, SAF-16, SAF-19, SAF-21, SAF-22, SAF-26; VER-04, VER-07 to VER-11, VER-15, VER-17, VER-19, VER-20, VER-22; QLT-02 to QLT-05, QLT-07 to QLT-11; DOC-01 to DOC-03. A row marked `M1+` in the [traceability matrix](../../docs/src/project/traceability.md) is first met here, and met again by each later milestone for what that milestone builds.

**Design pages.** The [Core Model](../../docs/src/design/core-model.md) is the design of `gefe-core` and `gefe-engine`. Its types, signatures, tables and twelve invariants are binding as they stand after the changes that this RFC declares below. [Representations](../../docs/src/design/representations.md), sections "GA" and "Numbers". The [Testing Strategy](../../docs/src/design/testing.md).

**Records.** [ADR-0002](../../docs/src/adr/0002-workspace-layout.md) (crates and the seven dependency rules), [ADR-0004](../../docs/src/adr/0004-core-abstraction.md) to [ADR-0009](../../docs/src/adr/0009-numerics.md), [ADR-0013](../../docs/src/adr/0013-ga-genotypes-and-operators.md), [ADR-0018](../../docs/src/adr/0018-dependencies-and-features.md), [ADR-0022](../../docs/src/adr/0022-limits.md), [ADR-0028](../../docs/src/adr/0028-testing-strategy.md) to [ADR-0030](../../docs/src/adr/0030-supply-chain.md), [ADR-0032](../../docs/src/adr/0032-measurement-and-allowances.md), [ADR-0033](../../docs/src/adr/0033-ci-and-gates.md), [ADR-0035](../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md), [ADR-0036](../../docs/src/adr/0036-platforms-and-rust-version.md), [ADR-0040](../../docs/src/adr/0040-nan-results.md).

**Decisions of the owner that bind it.** D-03 (the reproducibility promise), D-07 (names), D-09 (three platforms alike, and a minimum Rust version that is looked at again), D-13 (the plan), and the decision on a NaN result of a math function ([ADR-0040](../../docs/src/adr/0040-nan-results.md)).

### What this RFC adds to the design pages

The design pages leave the names of builders and helper methods to this RFC. It settles more than names at the points below. Each changes a design page and no record, and the page is brought into line in the same change. Most of them close a way in which a call that compiles could give a wrong result without an error.

1. **A population in rank order is a type, `Ranking`.** Only its one sort puts individuals in, and the ranking remembers the directions of the objectives that it was sorted under, so that no later call states them a second time. A selection is asked through it, sees a view that carries a mark, and returns a rank of that view. This takes the place of a view that "only the engine can make": the engine is in another crate, and with a public constructor the promise of [ADR-0005](../../docs/src/adr/0005-engine-control.md) would not hold. A `Rank` has no ordering of the standard kind, so that `max` of two ranks does not compile.
2. **A chance is a type, `Probability`.** `Rng::chance`, the standard variation and every mutation take it.
3. **A key makes one stream.** `RootKey`, `Key` and `Rng` are neither `Clone` nor `Copy`, and `stream` takes its key.
4. **`Ties` is a type of `gefe-core`**, because the order is defined there. `gefe-engine` does not export it a second time: an item has one path among the crates of the core layer, and the facade of M2 is where everything is found under one name.
5. **The name of an objective is restricted where it enters, and the number of objectives has a ceiling.** The helpers `minimize` and `maximize` name their objective `fitness`.
6. **A generation report is built by two functions that check what they are given, and is read through methods.** It carries the whole fitness of the champion, and the size of the batch that the search asks next.
7. **`Limits::check` reads one report and nothing else**, as [ADR-0005](../../docs/src/adr/0005-engine-control.md) has it. The limits take plain numbers, and refuse a zero. A second function refuses a first batch that is larger than the evaluation limit.
8. **The end of the range of generations is defined**, and so is a check inside a search that fails: the error `BrokenInvariant`, and never a value that looks right. A search that returned it asks for nothing from then on.
9. **The errors say more:** a zero and an empty list are two variants, a name that is not valid and a name that occurs twice are two, and an error about one element of a list says which. Each variant of the two error types of `gefe-core` has a function that builds it, because another crate cannot build a variant that may grow.
10. **What a search of a caller's own needs is public:** `Id::new`, `Individual::new`, `Ranking`, `BatchCounts::check`, the two functions that build a report, and the functions that build an error.
11. **`Config` and `Scheme` can grow** without breaking a caller.
12. **The median** is the numerically smaller of the two middle values, in both directions.
13. **In `gefe-ga`:** a real space refuses bounds whose difference is not a finite number, and stores a bound of negative zero as positive zero. Every mutation is made from its space, bit flip included, and every part that a space made names its space. Two-point crossover takes the vector as a ring.

## Design

### Crates and modules

Each crate begins with `#![no_std]`, and names `alloc` where it needs it. None has a Cargo feature, a build script or a procedural macro. Every public item is exported from the root of its crate, and from that crate only. The modules are private, and are named here so that the units can be cut along them. No crate has a public module. A crate may have a further private module where two of the named ones need the same thing, such as the error type of `gefe-ga`; the unit that adds one names it in its review request.

| Crate | Depends on | Modules |
|---|---|---|
| `gefe-math` | — | `sqrt`, `ln`, `float_environment` |
| `gefe-core` | `gefe-math` | `rng`, `purpose`, `probability`, `objective`, `fitness`, `fault`, `error`, `parts`, `individual`, `ranking`, `search`, `report`, `stop` |
| `gefe-engine` | `gefe-core` | `engine`, `scheme`, `tournament`, `variation`, `limits` |
| `gefe-ga` | `gefe-core` | `real`, `bits`, `crossover` |

`gefe-engine` and `gefe-ga` do not depend on each other, also not for tests or examples ([ADR-0002](../../docs/src/adr/0002-workspace-layout.md)). An example in the documentation of one of them uses plain vectors and a small operator of its own. What needs both is in `joint-tests`.

**What holds for every public type and function:**

- Every public type implements `Debug`. A lint holds it.
- `Copy`: `Seed`, `Purpose`, `Id`, `Probability`, `Direction`, `Ties`, `Fault`, `StopReason`, `Status`, `Rank`. `Clone` and not `Copy`: objectives, a fitness, an individual, a ranking, the counts of faults, the two errors, the reports, `Limits`, `Config`, `Scheme`, the spaces and the parts. Neither: `RootKey`, `Key`, `Rng`, the view of a ranking, the engine.
- A function that returns a value and does nothing else is marked `#[must_use]`, and so is every type that is built in a chain. A lint holds it. A limit that is set and then dropped is then a warning, and CI treats a warning as an error.
- An enumeration that takes its identifiers into a file or a summary has `as_str()`, which gives the identifier in lower case with underscores: `Direction`, `Ties`, `Fault`, `StopReason`, `Status`.
- Every public type of the four crates is `Send` and `Sync` where its type parameters are: none holds a shared pointer or a cell. The view of a ranking is the one exception, and is neither. It lives inside one call of `choose`, and it reads a ranking without knowing the type of its genotypes, so it cannot promise what that type has not. A rank is both. One test in each crate holds that for each of its public types, so that the drivers of M2 can share them between threads, and each unit adds its types to that test.

### `gefe-math`

| Item | Meaning |
|---|---|
| `pub fn sqrt(x: f64) -> f64` | The square root, in software |
| `pub fn ln(x: f64) -> f64` | The natural logarithm, in software |
| `pub fn float_environment_is_default() -> bool` | Whether the floating-point environment of the calling thread is the default one, as far as five computations show it |

- The two functions are ported from the `libm` crate at the exact version that the tests pin as their reference. The port has no `unsafe`, no code that is chosen by platform, and no use of a method that the list forbids. The reference is built without any feature that would let it use a routine of the processor. Cargo builds a crate once, with the features that all who use it ask for together, so a check holds that no crate of the tree switches a feature of the reference on.
- **What holds each function to its origin.** A comparison on arguments of every exponent does not hold `ln`: far from 1 the logarithm is large, and a change in the last bits of the polynomial is rounded away. A second reviewer changed one coefficient by one unit in the last place, the order of two additions, and the place where the method changes the power of two that it takes out, and every test passed. So `ln` is also compared on generated numbers from one half up to 2, where the last bits come from the polynomial; on numbers of every exponent next to that change; and on the arguments that told those changes apart. A second read found three more orders of the additions, and one unit more in three coefficients, that still passed: each moves fewer than one result in a million from one half up to 2, and the million generated arguments do not meet it. Arguments that tell these apart are in the table as well. That is the limit of the comparison, and it is stated: a change that moves fewer results than the generated arguments meet, and for which the table has no argument, is not seen in a result. Each of its nine constants is compared with the decimal value that the origin names, and for three of them that comparison is all that holds the last place. For `sqrt` a proof with whole numbers that the result is the nearest `f64` runs on generated numbers of every size above zero, the subnormal ones among them, and does not use the reference. Its table of first estimates is compared with a second writing, taken from the file of the origin: the iterations after the table correct an entry that is off by a little for almost every number, so that a comparison of roots does not see it. For `ln` no such proof exists, because its result is not always the nearest number: the comparison is what holds it.
- **A result that is a NaN is compared as a NaN.** For some arguments a function returns a NaN, as its origin does: a number below zero, and a NaN. Whether a result is a NaN is the same on every platform. Which NaN it is, by sign and payload, is not: Rust does not promise the bits of a NaN that an operation makes, processors differ in them, and the interpreter may vary them. The tests therefore compare every result that is a number bit for bit, the infinities and the zeros of both signs among them, and a NaN with "the reference returns a NaN too". This narrows the wording of criterion 1, which is the owner's: the owner decided it on 2026-12-15, as recommended ([ADR-0040](../../docs/src/adr/0040-nan-results.md)), and the criterion of the plan carries it. It is the whole exception. No test of `gefe-math` compares within a tolerance.
- `float_environment_is_default` is built from a private table of five probes, each an operation and its two numbers; a private function that computes them, with numbers that pass through `core::hint::black_box`; and one that decides from five results ([ADR-0029](../../docs/src/adr/0029-code-policies.md)). The tests reach all three. A test may not change the environment of its thread, so they compute with whole numbers what each probe gives under each rounding and with each of the two replacements of subnormal numbers, and hold three things: the default results are those of rounding to nearest; every other environment of that model changes a result; and each probe shows what its line in the source says it is there for. What no test can hold is that the results are computed when the program runs and not when it is built: without `black_box` the check answers `true` in every environment. Those two calls are a matter for a review, and the source says so. So is the one line of the function itself: a function that answered `true` without a computation would pass every test. The name says "float", because "environment" alone reads as the variables of a process.
- `crates/gefe-math/CARRIED.md` is the record of carried code: for each file its origin, the version, the license and the date. Each carried file keeps its notices, and `NOTICE` names the origin.

### Random streams

The generator, the derivation and each sampling routine are as the three tables of the Core Model define them. `Seed` stays the plain number that it is, written `Seed(42)`: every seed is as good as any other, so it has nothing to check.

```rust
impl RootKey {
    pub fn from_seed(seed: Seed) -> RootKey;
    pub fn from_digest(digest: &[u8; 32]) -> RootKey;
    /// The key of a purpose.
    pub fn for_purpose(&self, purpose: Purpose) -> Key;
}

#[non_exhaustive]
pub enum Purpose { Initialization, Variation, DataSplit, Caller, DomainPoints, TestVectors }

impl Key {
    /// The child key for a label.
    pub fn derive(&self, label: u64) -> Key;
    /// The stream of this key. It takes the key.
    pub fn stream(self) -> Rng;
}

/// A chance: a finite number from 0 to 1.
pub struct Probability { /* ... */ }

impl Probability {
    pub const ZERO: Probability;
    pub const HALF: Probability;
    pub const ONE: Probability;
    pub fn new(value: f64) -> Result<Probability, ConfigError>;
    pub fn get(self) -> f64;
}

impl Rng {
    pub fn chance(&mut self, probability: Probability) -> bool;
    // The other routines as the Core Model has them.
}
```

- **A key makes one stream.** `stream` takes its key, and a key cannot be copied. Two streams with the same numbers come only from running the same derivation twice, from the same seed or digest. In another run, that is how a run is repeated. In the same run it gives the same numbers a second time: a key that is kept gives each of its children again, as often as it is asked, so code that draws in a loop derives by a label that differs in each pass.
- **A root key has no stream, and its children have names** ([ADR-0043](../../docs/src/adr/0043-root-keys-and-purposes.md)). The review of this part found that a caller who wrote `root.derive(1)` for a stream of their own got the key from which the engine creates its first individuals, and that a seed and a digest could give one key. A root key is therefore a type of its own, made in a domain of its own, one for a seed and one for a digest; and what it gives is the key of a `Purpose`, written by its name.
- **`Rng` keeps one block.** It cannot be copied or cloned, so a stream is not used twice by accident.
- **`Probability` is checked once**, where it is made. A NaN cannot reach `chance`: the result of a division by zero is refused where it is made into a probability, and does not turn into "never". `chance(p)` is `unit() < p`, as before: never for 0, always for 1, and one draw in every case.
- The block function is private. The four domain values are constants with names, and a test writes each as a number of its own, so that a changed constant fails it.
- The purposes are the variants of the enumeration `Purpose`, and each has one label: `Initialization` = 1, `Variation` = 2, `DataSplit` = 3, `Caller` = 4, `DomainPoints` = 5, `TestVectors` = 6. The labels are part of the reproducibility promise. The label is the number of its variant, so `Purpose::Caller as u64` is 4, and not the place of the variant in the list; no number converts to a purpose. The enumeration is not exhaustive, so that a later purpose breaks no caller. M1 uses the first two, and defines all six so that no later milestone can take a label twice.

### Objectives, fitness and the order

```rust
impl Objective {
    pub fn minimize(name: &str) -> Result<Objective, ConfigError>;
    pub fn maximize(name: &str) -> Result<Objective, ConfigError>;
    pub fn name(&self) -> &str;
    pub fn direction(&self) -> Direction;
}

impl Objectives {
    pub fn new(objectives: Vec<Objective>) -> Result<Objectives, ConfigError>;
    /// One objective, the common case.
    pub fn single(objective: Objective) -> Objectives;
    pub fn len(&self) -> NonZeroUsize;
    pub fn first(&self) -> &Objective;
    pub fn iter(&self) -> impl Iterator<Item = &Objective>;
}

pub enum Ties { Older, Newer }

/// How `a` ranks against `b`: `Less` when `a` ranks first.
pub fn rank_order(
    objectives: &Objectives,
    ties: Ties,
    a: (Id, &Evaluation),
    b: (Id, &Evaluation),
) -> Ordering;

/// Whether `a` is better than `b` under the objectives. No identifiers, and no ties.
pub fn better(objectives: &Objectives, a: &Fitness, b: &Fitness) -> bool;
```

- **A name** is made of ASCII letters, digits and `_`, starts with a letter, and has at most 64 bytes. A name reaches every result and every summary, so it is restricted where it enters ([ADR-0029](../../docs/src/adr/0029-code-policies.md)).
- **The helpers `minimize(f)` and `maximize(f)`** name their one objective `fitness`. A search is built from the objectives that its evaluator states, `evaluator.objectives()`, so that the two cannot differ by a name that was typed twice. The example and the documentation of the engine show that form.
- **The number of objectives** has a ceiling, because every size has a limit ([ADR-0022](../../docs/src/adr/0022-limits.md)).
- **`Fitness`** holds one value in place, and more than one in a boxed slice. A fitness of one objective needs no allocation ([ADR-0007](../../docs/src/adr/0007-fitness-and-ordering.md)). The form is private. `Fitness::new` of no values gives a fitness of no values, which no set of objectives accepts.
- **One function holds the order**, and everything that ranks calls it. Values are compared with `<` and `>`, each use with the comment that says why it is exact: a fitness holds no NaN and no negative zero.
- **The order is total for whatever it is given**, and not only for the individuals of one run. Two entries compare as equal only where they have the same identifier and neither evaluation ranks before the other, as an entry and itself do. `Ranking::sort` is public, and the sort of the standard library may panic on an order that is not total. The first form of this rule took one identifier for equal whatever the evaluations: tried with the compiler of the gates, 84 of 2,000 sorts of 200 entries that shared identifiers panicked, and 1,449 ended out of order.
- **A fitness of another width than the objectives** does not reach either function inside a search: the check of a batch refuses it first. Called by hand with one, both functions compare the values that both have and that have an objective, and neither panics. Where those are equal, `better` is false both ways, and `rank_order` ranks the fitness with more of them first, before the identifiers decide. So a fitness that lacks a value loses its ties, and a fitness of no values ranks after every other fitness and before every fault. Without that step the order is not total: 1,973 of 2,000 sorts of entries of mixed widths panicked. The first form of the step ranked the fitness with fewer values first. It was as total, and it made a fitness of no values the first of every ranking, ahead of a candidate with an error of 0: a second reviewer showed it, and showed by a search over 21.8 million triples that the order with the step turned round is total too.
- **`Id`** has `Id::new(u64)` and `get()`. It is ordered.
- **`FaultCounts`** holds one 64-bit count for each kind of `Fault`, with `get(Fault) -> u64`, `total() -> u64`, and an iteration in the order in which the kinds are declared.

### Errors

```rust
#[non_exhaustive]
pub enum ConfigError {
    /// A number that has to be at least one is zero.
    Zero { field: &'static str },
    /// A list that needs an element has none.
    Empty { field: &'static str },
    /// A value is above the largest that gefe supports.
    AboveCeiling { field: &'static str, ceiling: u64 },
    /// A number is finite, and outside the range that the setting allows.
    OutOfRange { field: &'static str },
    /// A number is NaN or infinite.
    NotFinite { field: &'static str },
    /// Two settings do not fit each other.
    Conflict { field: &'static str, with: &'static str },
    /// A name is empty, too long, or holds a character that a name may not hold.
    InvalidName { field: &'static str },
    /// The name of the element at `index` occurred before in the list.
    DuplicateName { field: &'static str, index: usize },
}

#[non_exhaustive]
pub enum ProtocolError {
    /// `tell` was called, and no batch had been asked for.
    NothingAsked,
    /// The number of evaluations is not the size of the batch.
    BatchSize { expected: u64, got: u64 },
    /// The evaluation at `index` has another number of values than there are objectives.
    FitnessWidth { index: u64, expected: u64, got: u64 },
    /// The evaluator has another number of objectives than the search.
    ObjectiveCount { search: u64, evaluator: u64 },
    /// The objective at `index` has another name or another direction in the evaluator than in the search.
    ObjectiveMismatch { index: u64 },
    /// The search has completed its last generation: the one with the largest number, or the last that it planned.
    NoFurtherGeneration,
    /// Something that has to hold inside the search did not. This is a defect of the search, and not of the call.
    BrokenInvariant { check: &'static str },
}
```

- Each variant is itself marked as non-exhaustive, so that a later version can add a field to it.
- **Each variant has a function that builds it**, named like the variant in lower case with underscores, with the fields in their order: `ConfigError::zero(field)`, `ConfigError::above_ceiling(field, ceiling)`, `ProtocolError::nothing_asked()`, `ProtocolError::batch_size(expected, got)`, and so on for all fifteen. A variant that is marked as non-exhaustive cannot be built by another crate in the variant's own syntax, and that was tried with the compiler of the gates. `gefe-engine` raises errors of both types, and so does a search of a caller's own. Code that reads an error matches the variant with `..`. `SpaceError` is raised by `gefe-ga` alone, and needs no such functions.
- Each error implements `Display`, with a message that says what to do, and `core::error::Error`.
- A `field` is the name of the parameter, or of the field of `Config`, as the documentation of the refusing function shows it. One scheme, and no path with dots. The builders of M2 have names of their own, and their RFC says how they pass these on.
- `gefe-ga` has `SpaceError`, by the rule that each crate has its own error type ([ADR-0008](../../docs/src/adr/0008-faults-and-errors.md)). Its variants are `Zero`, `AboveCeiling`, `NotFinite`, `OutOfRange` and `Conflict` with the meanings above, and `TooWide`. Those that can concern one position of a list of bounds carry `position: Option<usize>`.

```rust
#[non_exhaustive]
pub enum SpaceError {
    Zero { field: &'static str },
    AboveCeiling { field: &'static str, ceiling: u64 },
    NotFinite { field: &'static str, position: Option<usize> },
    OutOfRange { field: &'static str },
    Conflict { field: &'static str, with: &'static str, position: Option<usize> },
    /// The difference of the two bounds of one pair is not a finite number.
    TooWide { position: Option<usize> },
}
```

- Each variant is marked as non-exhaustive, and the type is cloned, compared and printed, as `ConfigError` is.
- **`position`** is the place of a pair in the list of `with_bounds`, counted from 0. It is `None` where a refusal concerns no single position: for `RealSpace::new`, whose two bounds hold for every position, and for a `sigma`. A position of 0 there would send a reader to the first element of a list that was never given.
- **The names of the fields are those of `RealSpace::new`, for both functions that make a real space.** `with_bounds` has one parameter, the list. Its refusals name `length` for the number of pairs, and `lower` and `upper` for the two members of a pair: one thing that is wrong is one error, whichever function was called, and the documentation of `with_bounds` shows these names. So a list without a pair gives `Zero` with the field `length`, and a list that is longer than the ceiling gives `AboveCeiling` with it.
- **`TooWide` carries no field.** It concerns the two bounds of one pair together, and can concern nothing else: the variant is the name. A field can be added to it later without breaking a caller, and could not be taken away.
- **A space names the first thing that is wrong, in a fixed order,** so that one call gives one error on every platform and in every version. The length comes first, zero before the ceiling: a list that is too long is refused before any of its pairs is read. Then the pairs in the order of the list, and for one pair: a lower bound that is not finite; an upper bound that is not finite; a lower bound above the upper one; the width. So a pair of two NaN names `lower`, and a list whose first pair is in the wrong order and whose second holds a NaN names position 0. `new` checks its one pair in the same order, after the length.

Which refusal gives which variant:

| Refused | Variant | `field` |
|---|---|---|
| A name that is empty, too long, or not a name | `InvalidName` | `name` |
| An empty list of objectives | `Empty` | `objectives` |
| More objectives than the ceiling | `AboveCeiling` | `objectives` |
| A name that occurs twice | `DuplicateName`, with the index of the second | `objectives` |
| A probability that is NaN or infinite; one below 0 or above 1 | `NotFinite`; `OutOfRange` | `value` |
| A population, a number of offspring or a size of a tournament of zero | `Zero` | `population`, `offspring`, `size` |
| One of them above its ceiling | `AboveCeiling` | The same |
| `elites` not below `population` | `Conflict` | `elites`, with `population` |
| For `Comma`, `offspring` below `population` | `Conflict` | `offspring`, with `population` |
| A variation that asks for no parent | `Zero` | `parents` |
| A variation that asks for more parents than `population` | `Conflict` | `parents`, with `population` |
| An evaluation limit or a stagnation limit of zero | `Zero` | `evaluations`, `stagnation` |
| A target that is NaN or infinite | `NotFinite` | `target` |
| An evaluation limit below the size of the first batch | `Conflict` | `evaluations`, with `batch` |
| In `gefe-ga`: a length of zero; a length above its ceiling | `Zero`; `AboveCeiling` | `length` |
| A bound that is NaN or infinite | `NotFinite`, with the position | `lower`, `upper` |
| A lower bound above the upper one | `Conflict`, with the position | `lower`, with `upper` |
| Bounds whose difference is not a finite number | `TooWide`, with the position | — |
| A `sigma` that is NaN or infinite; one that is not above 0 | `NotFinite`; `OutOfRange` | `sigma` |

### The parts of a search, and the ranking

The traits `Init`, `Crossover`, `Mutate`, `Vary`, `Mapping`, `Evaluate` and `Collect`, the helpers, and the implementations for references and for boxes are as the Core Model has them. `minimize` and `maximize` return a `OneObjective<F>`: a type with a name, so that an evaluator can stand in a field of a caller's own type, and one that can be printed whatever kind of function `F` is, and sent where `F` can be. `Mapped` has its two parts as public fields, because it has nothing to check. A collector is shared as `&mut`, since `offer` changes it.

**Individuals.** As the Core Model has them, built by `Individual::new(id, born, parents: &[Id], genotype, evaluation)`.

**A population in rank order** is a type. Nothing but its sort puts individuals in, so the order always holds, and no search has to remember it. The ranking remembers the directions of the objectives that it was sorted under.

```rust
/// Individuals in rank order, best first.
pub struct Ranking<G> { /* ... */ }

impl<G> Ranking<G> {
    /// A ranking of no individuals, under `objectives`.
    pub fn empty(objectives: &Objectives) -> Ranking<G>;
    /// The individuals, ranked by the one order.
    pub fn sort(objectives: &Objectives, ties: Ties, individuals: Vec<Individual<G>>) -> Ranking<G>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn as_slice(&self) -> &[Individual<G>];
    pub fn first(&self) -> Option<&Individual<G>>;
    /// Keeps the best `len`.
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
    /// Whether this rank is the better one.
    pub fn ranks_before(&self, other: &Rank<'v>) -> bool;
    /// The better of the two.
    pub fn better_of(a: Rank<'v>, b: Rank<'v>) -> Rank<'v>;
}

pub trait Select {
    /// Chooses one parent from the view.
    fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v>;
}
```

- **The lifetime `'v` is the mark of one view.** Two things hold it. A selection is written for every mark: `select` has the lifetime as a parameter of its own, so it knows nothing about the mark of the call. And a rank has no public constructor: it is had from a view. So the only rank that a selection can return is one that it got from the view that it was given, in that call. It cannot return the rank of another view, or one that it kept from an earlier call: such code does not compile. This is how the promise of [ADR-0005](../../docs/src/adr/0005-engine-control.md) is held without a check at run time and without `unsafe`.
- **The view and its ranks are also invariant in the mark.** That is a second lock, and it is not what holds the promise above: a second reviewer made the mark covariant, and every attack on the promise still failed to compile. What invariance adds is that a rank cannot be passed off as one of a shorter mark, and that the ranks of two views cannot be compared.
- **The promise is as strong as the compiler's check of lifetimes.** That check has a known defect of long standing, through which code that is written for the purpose changes a lifetime without `unsafe`. It is not a defect of this design, and it defeats every guarantee by lifetimes. Whatever rank a selection returns that goes around the check in that way, `choose` gives nothing, or the individual at that position of the ranking that is asked: never an individual of another population, and `choose` does not panic. It is written so, and stays so. A view, or the evaluation that a rank shows, that is kept in that way is not covered: to use it is the undefined behavior of that defect, and no sentence of gefe can say what happens then.
- **A ranking remembers the directions of the objectives that it was sorted under,** and `choose` reads them from it. The first form took the objectives a second time in `choose`. A call with other objectives compiled, and the view then told the selection a direction that its ranks did not have. Names are not remembered: nothing that is computed from a ranking depends on one. A ranking of no individuals is made by `Ranking::empty(objectives)`, and there is no `Default`: a ranking without objectives would have nothing to remember.
- **Only `choose` makes a view.** It asks the selection and finds the individual of the rank itself, so no search writes that step, and none can look a rank up in another list.
- **`draw` is one bounded draw:** the rank at `index` of the length of the view. `Tournament` calls it once for each rank that it draws, so the number and the order of its draws are fixed.
- **A rank has no `Ord`.** A better rank has the smaller position, and with the standard ordering `a.max(b)` would be the worse of the two. `ranks_before` and `better_of` say what they return.
- **A selection of gefe's own or of a caller's** is written with one lifetime, and `Select` stays usable as `dyn`. A selection is tried in a test by sorting some individuals and calling `choose`.
- A sketch of these types was compiled with the compiler of the gates, with a small engine that uses them. A selection that keeps a rank, and one that calls `max`, did not compile.

### The protocol and the generation report

`Search` and `step` are as the Core Model has them. `step` compares the objectives first, asks, evaluates in order, and tells. It makes no check evaluation, and its documentation says that the checks of the library's drivers are then the caller's.

**The last generation.** The number of a generation has 32 bits. When the generation with the number 4,294,967,295 is completed, a search has no further one: `ask` returns an empty batch, and `tell` and `step` are refused with `NoFurtherGeneration` and change nothing. No counter wraps, in any build. A search of a caller's own can also end by its own plan, earlier: it gives a next batch of 0 in the report of its last generation, and behaves in the same way from then on. So **a report with a next batch of 0 is the last of its search**, for either reason, and that is the one sign of it: there is no second question to ask a report, and the first form of one, `is_last`, read as the end of a run. A run ends at such a report. Its stop reason is one of its own, `search_ended`, which the limits give like any other, unless the target was reached in that generation, which comes first in the order ([ADR-0044](../../docs/src/adr/0044-a-search-that-ends.md)). Without it, a loop that drives a search which ends by its plan would ask once more, be refused, and end with an error and no result.

**Where the individuals of a search come from.** Every individual of the population, and the champion, is a candidate of a batch of this search, with the evaluation that it was told, and the champion has the fitness of the best valid candidate so far. This is a rule of the protocol, and the documentation of `Search` has it among the others: the checks of the champion, and the check of the number of individuals, rest on it. A search that takes in individuals which were evaluated elsewhere, such as migrants from another population, is outside the protocol of this milestone. A report refuses it where it shows in what a report compares: a champion with a fitness that no candidate had, or more individuals than were evaluated. An individual from elsewhere that changes neither is not seen.

**The order of the refusals of `tell`:** a broken search first, then a search without a further generation, then a `tell` for which nothing was asked, then the batch. After the last generation nothing is pending either, and a search that looked at that first would answer `NothingAsked` where the rule says `NoFurtherGeneration`.

**A check inside a search that fails** gives `BrokenInvariant`, with a sentence that says what has to hold. It never gives a value that looks right. `tell` returns it. `ask` has no error, so a search that meets it there returns an empty batch, and its next `tell` returns the error. From then on the search is broken: `ask` returns an empty batch, and every `tell` returns the same error. The standard engine cannot meet one unless gefe has a defect, and that is the case it is for ([ADR-0008](../../docs/src/adr/0008-faults-and-errors.md)).

**The batch** is checked in one place, and its counts come from nowhere else:

```rust
impl BatchCounts {
    /// The counts of a batch whose size and widths are right.
    pub fn check<G>(
        objectives: &Objectives,
        batch: &[G],
        evaluations: &[Evaluation],
    ) -> Result<BatchCounts, ProtocolError>;
    pub fn evaluated(&self) -> u64;
    pub fn valid(&self) -> u64;
    pub fn faults(&self) -> &FaultCounts;
    /// The best fitness among the valid candidates, under the objectives.
    pub fn best(&self) -> Option<&Fitness>;
}
```

A report needs these counts, and nothing else makes them, so a `tell` that builds a report has to call the check. The check takes the pending batch itself, and not its size as a number: the first form took a number, and `check(objectives, evaluations.len(), evaluations)` compiled, read well, and checked no size. What the types do not hold, and the documentation says: the batch is a slice of any type, so the evaluations themselves can be passed in its place; and counts can be copied, so counts of an earlier batch can be handed over a second time. The report after generation 0 holds the size to what was announced, and every report holds the champion to the best of the counts that it is given.

**The counts hold the best fitness of the batch,** and the directions that it was found under. The check sees every fitness and is given the objectives, so it is the one place that can say what the best candidate of a batch scored. A report needs it: without it, the champion was held to the batch by a count alone, whether the batch had a valid candidate, and a champion with a fitness that no candidate had was accepted. A batch of no candidates is refused with `NothingAsked`: nothing was asked, and a search does not have to look for that case by itself. So the counts of a batch are of at least one candidate.

**The report** is built by two functions, and read through methods:

```rust
impl GenerationReport {
    /// The report of generation 0.
    pub fn first<G>(
        batch: BatchCounts,
        population: &Ranking<G>,
        champion: Option<&Individual<G>>,
        next_batch: usize,
    ) -> Result<GenerationReport, ProtocolError>;

    /// The report of the generation after this one.
    pub fn next<G>(
        &self,
        batch: BatchCounts,
        population: &Ranking<G>,
        champion: Option<&Individual<G>>,
        next_batch: usize,
    ) -> Result<GenerationReport, ProtocolError>;

    /// The direction of the first objective, of which the numbers of the report are.
    pub fn direction(&self) -> Direction;
    pub fn generation(&self) -> u32;
    pub fn evaluations(&self) -> u64;
    pub fn batch(&self) -> &BatchCounts;
    pub fn population(&self) -> &PopulationSummary;
    pub fn champion(&self) -> Option<&ChampionSummary>;
    pub fn improved(&self) -> bool;
    pub fn stagnant(&self) -> u32;
    pub fn next_batch(&self) -> u64;
}

impl PopulationSummary {
    pub fn valid(&self) -> u64;
    pub fn distinct(&self) -> u64;
    pub fn best(&self) -> Option<f64>;
    pub fn median(&self) -> Option<f64>;
    pub fn worst(&self) -> Option<f64>;
    pub fn mean(&self) -> Option<f64>;
}

impl ChampionSummary {
    pub fn id(&self) -> Id;
    /// Its whole fitness.
    pub fn fitness(&self) -> &Fitness;
    /// Its value of the first objective.
    pub fn value(&self) -> f64;
}
```

- The fields are those of the table of the Core Model, with two more: the whole fitness of the champion, and `next_batch`.
- **A report computes everything that it can**, so that it cannot disagree with itself or with the report before it:
  - The number of the generation is one more than that of the report before. After a report with a next batch of 0, `next` is refused with `NoFurtherGeneration`: a search that forgot to look gives the error that the rule asks for.
  - `evaluations` is that of the report before plus the batch. The sum stays at the largest 64-bit number where it would pass it. Under the ceilings of this RFC it stays below 2^53.
  - `improved` holds if there is a champion, and the report before had none or its champion had a worse fitness. The report before holds that fitness, so no search passes it. A champion that is replaced by another individual of the same fitness, as under `Ties::Newer`, has not improved.
  - `stagnant` is 0 when `improved`, and otherwise one more than in the report before; in a generation 0 without a champion it is 1. It stays at 4,294,967,295 where it would pass it.
  - The summary of the population is taken from the ranking, under the directions that the ranking remembers. So the first valid individual is the best one, and equal fitness values stand side by side, by the type.
  - **The builders take no objectives.** The first form took them a second time, and guarded against others. An argument that cannot be given wrongly is better than one that is checked: the ranking knows what it was sorted under, and the report takes it from there.
- **It checks what it is given**, and refuses with `BrokenInvariant` what cannot be true:
  - of the population: in `next`, a ranking under another number of objectives, or another direction, than the report before had, for which a report remembers them; a fitness whose width is not the number of the objectives; more individuals than the search has evaluated;
  - of the batch: counts that were checked under another number or direction of objectives than the population is ranked under; in `next`, another size than the report before gave as the next batch;
  - of the champion: one without a fitness, or with a fitness of another width; one where no candidate was valid so far, or none where one was; one whose fitness is not that of the best valid candidate so far; none where the population has a valid individual; one whose fitness is worse than that of the first individual of the population.

  **The fitness of the champion is the better of the fitness of the champion before and the best of the batch,** and there is a champion exactly where one of the two exists. The report before holds the first and the counts hold the second, so the builder compares, and no search states either. This one statement holds four things that the second form checked apart, and each of them in a weaker form: that a champion is not lost, that a batch with a valid candidate gives one, that a champion is not worse than the one before, and that an improvement comes with a valid candidate. It also refuses what those four let through: a champion with a fitness that no candidate had, and a champion that stays where a candidate of the batch was better.

  The RFC as it was accepted had four of these, all of the champion. The others were found when the builders were written, and by a second reviewer who gave the builders what cannot be true and got reports whose numbers looked right. `Individual::new` and `Ranking::sort` are public, so a search of a caller's own can hand over a fitness of any width, and the batch, the population and the size of the next batch are three things that it states apart. The size of the next batch matters outside the report: the evaluation limit reads it, so a search that announced too small a batch would pass its limit, and now its next `tell` is refused. The reviewer drove a search that keeps the rules, under each scheme and both rules for ties, with populations of invalid individuals and champions that had left the population: none of 179,406 reports would have been refused. A second read of that form found the champion held to the batch by a count alone, and proposed the statement above; in a model of the engine and of a search of a caller's own, none of 360,435 reports broke it. A search that announced too small a batch is refused at its next `tell`, which is after the larger batch was evaluated: the limit on evaluations is held against such a search only by a driver that compares the batch with what was announced before it evaluates, and the drivers of the milestone that builds them do.
- **What the builders do not compare,** said so that it is not taken for checked: that the identifiers of a run differ; that a champion with the identifier of the champion before has its fitness; that the first report of a search is built once, and that one report is continued once; which individual the champion is, beyond its fitness, so that a champion which was no candidate and has the fitness of the best one is not seen; that an individual of the population was a candidate of a batch, beyond their number; that the counts of a batch are of the batch of this generation, beyond its best fitness and, from generation 1 on, its size. Identifiers are the search's own.
- **`next_batch`** is the size of the batch that the search asks next, and 0 when it has no further generation. The report of the generation with the largest number has 0, whatever the builder is given: the builder knows that there is no further one. The limits read it from the report, and the builder of the next report holds the search to it.
- `distinct` counts fitness values that differ in any objective.
- The median of an even count is the numerically smaller of the two middle values, whatever the direction of the first objective.
- A mean that would be a negative zero is given as zero, as a fitness holds it. A mean of values of a tiny size can round to one. A mean is a sum that is divided, and each addition of the sum rounds. So it can lie outside the range from the worst to the best, by more the more valid individuals there are: three individuals of 0.1 have a mean one unit in the last place above 0.1, and a population at its ceiling of them a mean that differs from 0.1 in the twelfth digit. A test of a caller's own that holds the mean inside the range would fail, and the documentation of `mean` says so.
- Two reports can be compared for equality, and so can the counts of a batch, with their best fitness. The tests of the invariants on replay need it. Two reports are equal where every method gives the same and their objectives have the same number and directions.
- A report can be copied. It cannot be changed, so the counts that add up when it is built add up for good.

**Stop reasons.** `StopReason` and `Status` as the Core Model has them, with the seven reasons of [ADR-0044](../../docs/src/adr/0044-a-search-that-ends.md). `StopReason::status()` gives the status of a reason, by the table of the Core Model, so that no driver pairs the two by hand.

### `gefe-engine`

`Engine`, `Scheme`, `Tournament`, `Cross` and `MutateOnly` are as the Core Model has them, with these points:

```rust
#[non_exhaustive]
pub struct Config {
    pub population: usize,
    pub scheme: Scheme,
    pub ties: Ties,
}

impl Config {
    pub fn new(population: usize, scheme: Scheme, ties: Ties) -> Config;
}

#[non_exhaustive]
pub enum Scheme { /* as the Core Model has it */ }

impl<C, M> Cross<C, M> {
    /// With chance `chance`, for each child, the child is the crossover of both parents.
    pub fn new(crossover: C, chance: Probability, mutate: M) -> Cross<C, M>;
}

#[must_use]
pub struct Limits { /* ... */ }

impl Limits {
    /// The number of the last generation that the run may complete.
    pub fn through_generation(last: u32) -> Limits;
    pub fn evaluations(self, limit: u64) -> Result<Limits, ConfigError>;
    pub fn stagnation(self, generations: u32) -> Result<Limits, ConfigError>;
    pub fn target(self, value: f64) -> Result<Limits, ConfigError>;

    pub fn generation_limit(&self) -> u32;
    pub fn evaluation_limit(&self) -> Option<u64>;
    pub fn stagnation_limit(&self) -> Option<u32>;
    pub fn target_value(&self) -> Option<f64>;

    /// Refuses a search whose first batch is larger than the evaluation limit.
    pub fn check_first_batch<S: Search + ?Sized>(&self, search: &mut S) -> Result<(), ConfigError>;

    /// The stop reason that holds after the report of the last completed generation, if any.
    pub fn check(&self, last: &GenerationReport) -> Option<StopReason>;
}
```

- **`through_generation(12)`** reads as what it is: the run may complete generation 12. The name `generations(12)` would read as a count, which is the misreading that [ADR-0005](../../docs/src/adr/0005-engine-control.md) names.
- **The three optional limits are set alike:** a plain number, and a result. A zero is refused, like a population of zero, and no caller has to build a non-zero type by hand.
- **`check` gives `search_ended` for a report with a next batch of 0,** after the target and before the limits ([ADR-0044](../../docs/src/adr/0044-a-search-that-ends.md)). A search that has no further generation is no limit of the caller's, and the function that reads the last report is still the one place that says why a run ends. So the loop "check, then ask" never asks a search that has ended.
- **`check` is a function of one report,** and takes nothing else. The size of the next batch is in the report, and so is the direction in which the target is compared, so no caller states either, and the loop of a driver can be written as the design has it: check, then ask. The first form took the objectives beside the report, and a driver that passed others would have compared the target in the wrong direction.
- **`check_first_batch`** asks the search for its first batch, which changes nothing, because `ask` returns the same batch again. The loop of the tests calls it, and so will the drivers of M2. A search that is driven by hand with `step` and no limits has no such check, and the documentation of `step` says so.
- **`Config`** keeps its public fields, and is built by `Config::new`, so that a later setting does not break a caller. `Cross::new` has no error left, because its chance is checked where it is made.
- The engine holds its population as a `Ranking`. In `tell` it builds everything of the new generation first, and puts it in place last, so that a refused `tell` leaves it unchanged.
- Counts of the engine are 64 bits wide. A position in the population is a `usize`, and never enters a report.

Building the engine showed what the points above leave open. These hold too:

- **The checks of the engine.** Beside the checks of the report, the engine has five of its own, each a sentence that says what has to hold: the selection chooses each parent from a population that is not empty; the identifiers of a run do not run out; each child of a batch has the parents that the variation asked for; a report has the number of the generation that the engine counted; the collector returns from every offer. One that fails is `BrokenInvariant` with its sentence, and never a value that looks right.
- **A broken engine** asks nothing, and every `tell` returns the same error. Its population, its champion and the number of its generation are those of its last completed generation.
- **The collector is offered a batch before the report of its generation is built.** `tell` checks the batch, makes its individuals, offers each to the collector in the order of the identifiers, and then forms the population and builds the report. So every evaluated individual of an accepted batch is offered once, as invariant 12 has it, also in a generation in which a check fails after the offers: the check of the counter, and those of a report. Two checks of the engine fail before them, and then nothing of the batch is offered: where the identifiers of a run would run out, and where the lineage does not fit the batch. Nothing of a batch that was refused is offered. While it offers, the engine counts as broken: a collector is code of its author, and if it panics and the caller catches that, no later call offers the same individuals a second time.
- **`tell` copies no genotype.** The champion is one of the population, or it is kept apart when it leaves the population: it is moved, and not copied. So the engine holds at no moment more than its population, one batch and the champion. The bound `G: Clone` stays as the Core Model has it. The standard variations need it, and a bound can be dropped later without breaking a caller, and not added.
- **`ask` puts a batch in place when all of it exists.** An initializer, a selection or a variation that panics leaves no half of a batch: the engine is as it was, and asked again it makes the whole batch.
- **The number of parents is read once,** when the engine is built, and checked there. A variation whose answer changes later is given as many parents as it first said.
- **A variation is given its first parent by itself** ([ADR-0045](../../docs/src/adr/0045-first-parent-of-a-variation.md)): `vary(first, others, rng)`. The first form gave all parents as one slice. A variation that was given an empty one had no genotype that it could return: it could only panic, and gefe's own code does not panic on any input ([ADR-0008](../../docs/src/adr/0008-faults-and-errors.md), [ADR-0029](../../docs/src/adr/0029-code-policies.md)). Now a variation has a parent whatever it is given, and returns a child for every number of others. `Cross` without a second parent returns a mutated copy of the first, as when its parents are not crossed, and makes its one draw all the same. `MutateOnly` looks at the first parent alone. The engine gives a variation as many parents as it asks for, so none of this happens in a run of the engine. This changes the trait `Vary` of `gefe-core`, which unit 001/05 brought.
- **Where several settings cannot be used, the error names the first** in the order of the table of refusals: the population, then the scheme, then the parents.
- **What the types can do.** `Config`, `Scheme`, `Tournament` and `Limits` are cloned, compared and printed, and not copied, as the list of what is `Copy` has it. Settings grow: a later version can give `Config` or `Scheme` a field, and a selection a setting. A type that is copied without a word, or that promises an equality for every value, could then not take a name, a list or a rate without breaking the callers that relied on it. So none of them is `Copy`, and each is compared with `PartialEq` alone. `Limits` has a second reason: it is built step by step, and a copy made without a word could be the one that lacks a step. `Cross` and `MutateOnly` are cloned and printed where their parts are. An engine is printed with its settings and its counters, and without its parts and its individuals, whatever its parts are. It is not cloned: two engines that draw from the same streams would be one run twice.

### `gefe-ga`

```rust
impl RealSpace {
    /// The same bounds for every position.
    pub fn new(length: usize, lower: f64, upper: f64) -> Result<RealSpace, SpaceError>;
    /// Bounds for each position, as pairs of the lower and the upper one.
    pub fn with_bounds(bounds: Vec<(f64, f64)>) -> Result<RealSpace, SpaceError>;
    pub fn len(&self) -> NonZeroUsize;
    pub fn bounds(&self, position: usize) -> Option<(f64, f64)>;
    pub fn contains(&self, genotype: &[f64]) -> bool;
    pub fn initializer(&self) -> RealInit;
    pub fn gaussian(&self, per_position: Probability, sigma: f64) -> Result<RealGaussian, SpaceError>;
    pub fn reset(&self, per_position: Probability) -> RealReset;
}

impl BitSpace {
    pub fn new(length: usize) -> Result<BitSpace, SpaceError>;
    pub fn len(&self) -> NonZeroUsize;
    pub fn contains(&self, genotype: &[bool]) -> bool;
    pub fn initializer(&self) -> BitInit;
    pub fn flip(&self, per_position: Probability) -> BitFlip;
}

// Crossover<Vec<T>> for T: Clone
pub struct OnePointCrossover;
pub struct TwoPointCrossover;
pub struct UniformCrossover;
```

- **Names.** A type that belongs to one genotype begins with it: `RealInit`, `RealGaussian`, `RealReset`, `BitInit`, `BitFlip`. The integer vectors of M2 follow with `Int`. A crossover for any vector ends in `Crossover`. No type is named `Uniform` or `Gaussian` alone, which would read as a distribution. A space gives an `initializer`, because `init` is the method of the trait, which gives a genotype.
- **Two chances, two names.** The chance of `Cross` is for each child. The chance of a mutation is for each position of a genotype, and its parameter is named `per_position`. The two cannot be swapped with `sigma`, which is a plain number. `sigma` is absolute: it is in the unit of the values, and the same for every position, also where the bounds differ.
- **Every part comes from its space,** and has `space()`, which returns it. The spaces can be compared. Bit flip needs no bounds, and is made from its space all the same, so that there is one way.
- A space stores a bound of negative zero as positive zero.

Two helpers of the crate are written out, and used wherever a value is brought into its bounds:

```text
within(v, lower, upper) = lower   if not (v >= lower)     -- also for a NaN
                          upper   if v > upper
                          v       otherwise
draw(lower, upper)      = within(lower + unit() * (upper - lower), lower, upper)
```

**In `draw`, `within` is a guard that does not act while floats are rounded to the nearest.** `unit()` is at most 1 - 2^-53. For bounds that a space accepts, the product then rounds to nothing above the exact difference of the bounds, and the sum of the lower bound and such a value rounds to nothing above the upper one. The development team showed this by an argument, before it built the unit, and tried 399,696,450 pairs of bounds with the largest value of `unit()` and with drawn ones: none left its bounds. So no test of the library can show the guard at work, and none is asked for; `within` has tests of its own, and `RealGaussian` needs it at every draw. The guard stays, because the argument rests on the rounding and the rounding can be changed: with floats rounded upward, which a changed floating-point environment gives (TH-48), the same sum left its bounds for 1,948,447 of 2,000,000 drawn pairs. M1 does not refuse such an environment yet, since the check is called by the drivers of M2. Closure, invariant 9, is therefore held by two comparisons and not by an argument about rounding. What the guard returns is no value that only looks right: it is the nearer bound, which is what the design gives a mutated value that leaves its bounds. Mutation testing was expected to meet a mutant here that no test can tell from the original. It met none: the tool at the version of `tools/versions` makes no mutant that takes the guard out of `draw`. It changes `draw` and `within` themselves, in 16 ways, and a test catches each (unit 11).

**What each part draws**, in this order. The order is part of the reproducibility promise. `p` is the chance of the part.

| Part | Definition |
|---|---|
| `RealInit` | For each position in order: `draw(lower, upper)` with the bounds of that position |
| `BitInit` | For each position in order: `chance(HALF)` |
| `RealGaussian` | For each position in order: if `chance(p)`, the value `v` becomes `within(v + sigma * normal(), lower, upper)`. A position that is not chosen draws nothing further |
| `RealReset` | For each position in order: if `chance(p)`, the value becomes `draw(lower, upper)` |
| `BitFlip` | For each position in order: if `chance(p)`, the bit is inverted |
| `OnePointCrossover` | With length `n` of both parents: for `n` below 2, a copy of the first, and nothing is drawn. Otherwise `c = 1 + below(n - 1)`, and the child is the first `c` elements of the first parent and the rest of the second |
| `TwoPointCrossover` | For `n` below 2, a copy of the first, and nothing is drawn. Otherwise `start = below(n)` and `count = 1 + below(n - 1)`, in that order. The child is the first parent with `count` positions taken from the second: position `start` and those after it, going on from the last position to position 0 |
| `UniformCrossover` | For each position in order: if `chance(HALF)`, the element of the second parent; otherwise that of the first |

- **Both parents give something.** For a length of 2 or more, a child of one-point and of two-point crossover holds at least one position of each parent, so the chance of `Cross` is the chance that a child is a mix. Two cuts that are drawn freely would give a plain copy in 13 of 121 cases at a length of 10. Two-point crossover therefore takes the vector as a ring: a start, and a count from 1 to `n - 1`.
- Parents of different lengths give a copy of the first, and nothing is drawn ([ADR-0013](../../docs/src/adr/0013-ga-genotypes-and-operators.md)).
- A mutation leaves a genotype of another length than its space unchanged, and draws nothing. An operator has no error, by rule 5 of [ADR-0004](../../docs/src/adr/0004-core-abstraction.md), so this case is silent in M1. It arises when the parts of one search come from two spaces. The builders of M2 refuse that, by comparing the spaces of the parts, and their evaluation through the space counts a genotype of a wrong length as `infeasible`.
- For a parent inside its space, every result is inside it. A position that a mutation chooses is inside its bounds afterwards, whatever it held before.

### Limits

Each with its kind, what sets its value, and the value to build with. The trace name is used by the tests.

| Limit | Trace name | Kind | Set by | Value |
|---|---|---|---|---|
| Population | `LIM-population` | Size | A stress run | 1,048,576 |
| Offspring in one generation | `LIM-offspring` | Size | A stress run | 1,048,576 |
| Size of a tournament | `LIM-tournament` | Size | A stress run | 65,536 |
| Length of a GA genotype | `LIM-genotype-length` | Size | A stress run | 1,048,576 |
| Number of objectives | `LIM-objectives` | Size | A stress run | 16 |
| Generations | `LIM-generations` | Amount of work | The arithmetic: the range of 32 bits. No sum is taken on it that is not checked or bounded | 4,294,967,295 |
| Evaluations | `LIM-evaluations` | Amount of work | The arithmetic: the range of 64 bits. The comparison adds the size of the next batch with a check, and an overflow counts as above the limit | 18,446,744,073,709,551,615 |
| Stagnation | `LIM-stagnation` | Amount of work | The arithmetic: the range of 32 bits | 4,294,967,295 |

**The five ceilings of a size are public constants**, each in the crate that enforces it, so that a caller, the table of limits and the program of the stress runs read one value: `gefe_core::MAX_OBJECTIVES`, `gefe_engine::MAX_POPULATION`, `gefe_engine::MAX_OFFSPRING`, `gefe_engine::MAX_TOURNAMENT_SIZE` and `gefe_ga::MAX_GENOTYPE_LENGTH`, each a `usize`. Their values were provisional until unit 10 ran each in its stress run: all five held, none was lowered, and the table of limits has the record. One relation holds between two of them: the ceiling of the offspring is never below the ceiling of the population. The offspring of `Generational` are at most its population, and are held to their ceiling by that and by no comparison of their own; a constant assertion beside the two constants refuses a build in which it does not hold.

For the three limits on an amount of work, the ceiling is the range of the type. No value beyond it can be stated, and the test says so. The comparison of each is tested with numbers near the ceiling, in a test that runs no search of that length. A report cannot be made with such numbers from outside `gefe-core`, and that is meant. So the tests are cut by crate: in `gefe-core`, the tests beside the code set the counters of a report near the end, and try the two builders there. In `gefe-engine`, `Limits::check` reads the report and passes plain numbers to a private function that decides, and the tests beside the code call that function with numbers near the ceilings. The engine decides that it has no further generation from the counter of its own that it derives its streams from, and the tests beside the code set that counter.

**Each ceiling holds alone.** A population at its ceiling with a genotype length at its ceiling passes every constructor, and needs more memory than any machine has. M1 does not bound what two sizes need together. That memory is bounded by settings and not capped is entry 2 of the [Residual Risks](../../docs/src/project/residual-risks.md), and the table of limits says that a run at two ceilings is not thereby supported.

**The stress runs.** [ADR-0032](../../docs/src/adr/0032-measurement-and-allowances.md) has a stress run set one limit to its ceiling and every other setting to its default. M1 has no defaults yet, because the presets come with the library in M2. This RFC therefore names a base for the stress runs of M1: a population of 100, generational with one elite, a tournament of 2, real vectors of length 10 within -5 and 5, one-point crossover at a chance of 0.9 with Gaussian mutation at a chance of 0.1 for each position and a `sigma` of 0.5, on the quadratic problem below. Each run is driven with `step`, in a release build, through generations 0, 1 and 2, so for two generations after the first evaluation. The run for the offspring uses `Plus` with the ceiling as its number of offspring. The run for the objectives uses an evaluator that returns the value of the quadratic problem for each of its objectives.

A value that does not end within the stress allowance on each of the three platforms is lowered until it does. The table of limits records the value that held, with the peak of memory on each platform.

### The workspace

```text
Cargo.toml  Cargo.lock  clippy.toml  rustfmt.toml  deny.toml  .gitattributes
crates/gefe-math/  crates/gefe-core/  crates/gefe-engine/  crates/gefe-ga/
joint-tests/    not published; tests that need crates which may not depend on each other; the example
benches/        not published; the benchmark programs with their harness
tools/          versions, gate.py, heavy.py, child.py, checks/, hooks/
.github/workflows/
```

**Shared settings**, in the manifest of the workspace:

| Setting | Value | Reason |
|---|---|---|
| `version` | `0.1.0-dev` | A build between two releases says so ([ADR-0034](../../docs/src/adr/0034-releases-and-distribution.md)) |
| `edition` | `2024` | CON-01 |
| `rust-version` | `1.89` | [ADR-0036](../../docs/src/adr/0036-platforms-and-rust-version.md) |
| `resolver` | `3` | The resolver of the 2024 edition |
| `license` | `Apache-2.0`; for `gefe-math`, `Apache-2.0 AND MIT` | [ADR-0030](../../docs/src/adr/0030-supply-chain.md) |
| `publish` | `false`, in every package | Nothing is published before the owner authorizes it. The release procedure removes the line for the crates that are published |
| `authors` | `nabbisen` | The author of the project, as its license file and its notice name them |
| `repository` | The address of the public repository | Whoever holds a crate finds its source, its records and the place for a report |

The crates of gefe require each other by exact version, `=0.1.0-dev`, and by path. A dependency between two of them is written into a manifest by the unit whose code first uses it: the compiler of the gates reports a dependency that nothing uses, and the gates treat every warning as an error. Which edges may exist is held by the dependency rules from the start. `.gitattributes` gives every text file line feeds on every platform, so that a file which a test compares is the same bytes everywhere.

**Dependencies.** None at run time. For development, as [ADR-0018](../../docs/src/adr/0018-dependencies-and-features.md) and [ADR-0042](../../docs/src/adr/0042-reference-of-the-generator.md) admit them: `proptest`; `chacha20` and `libm`, each pinned to an exact version. `chacha20` is the reference of the generator in the place of `rand_chacha`: the crate for property tests brings it already, so it adds no package, and the two were found to give the same words. Each is taken without its default features, with the features that are used named one by one. The page for contributors keeps, for each of them, the exact version, the features and the tree of packages that it brings, and the unit that adds one writes that entry. `sha2` is not needed before M3.

**Lints.** The workspace's manifest carries one table of lints, and every package states that it inherits it, which the check of the manifests holds. The starting set, each line with the rule of [ADR-0029](../../docs/src/adr/0029-code-policies.md) that it enforces:

| Rule | Lints | Level |
|---|---|---|
| No `unsafe` | `unsafe_code` | `forbid` |
| No input causes a panic | `clippy::unwrap_used`, `expect_used`, `panic`, `unreachable`, `todo`, `unimplemented` | `deny` |
| No conversion that loses a value | `clippy::cast_possible_truncation`, `cast_possible_wrap`, `cast_sign_loss`, `cast_precision_loss` | `deny` |
| Floats are compared by a stated rule | `clippy::float_cmp`, `float_cmp_const` | `deny` |
| No loop over a hash map or set | `clippy::iter_over_hash_type` | `deny` |
| Nothing is printed with a macro that panics | `clippy::print_stdout`, `print_stderr`, `dbg_macro` | `deny` |
| The lists of `clippy.toml` | `clippy::disallowed_methods`, `disallowed_macros` | `deny` |
| Public items are documented | `missing_docs` | `warn`. CI turns every warning into an error |
| A result is not dropped unseen | `clippy::must_use_candidate`, `return_self_not_must_use`; `unused_must_use` | `deny` |
| Every public type can be printed in a message | `missing_debug_implementations` | `deny` |
| A configuration flag that is misspelled is an error | `unexpected_cfgs`, with the list of the flags that exist: in M1 the one of the fresh pass, `gefe_fresh_seeds` | `deny` |

The lints on indexing and on unchecked arithmetic are errors only in the crates that read input and in the cost computation. None of those exists in M1, so M1 does not switch them on. `clippy::suboptimal_flops`, which recommends fused multiply-add, stays off.

`clippy.toml` holds the list of forbidden methods and macros, each with its reason as the message:

| Forbidden | Reason |
|---|---|
| Every method of `f64` that computes a math function or rounds: `sqrt`, `cbrt`, `hypot`, `ln`, `ln_1p`, `log`, `log2`, `log10`, `exp`, `exp2`, `exp_m1`, `powf`, `powi`, the trigonometric, hyperbolic and inverse functions with `sin_cos` and `atan2`, `floor`, `ceil`, `round`, `round_ties_even`, `trunc`, `fract`, `mul_add`, `min`, `max`, `clamp` | [ADR-0009](../../docs/src/adr/0009-numerics.md): `gefe-math`, and a comparison that is written out |
| `std::env::var`, `var_os`, `vars`, `vars_os`; capturing a backtrace | No hidden input |
| `Instant::now` and `elapsed`, `SystemTime::now` and `elapsed` | The clocks are read in one named place each |
| `std::thread::spawn`, and `spawn` of a scope | Threads are started through a builder |
| `std::fs::File::create`, `std::fs::rename`, `std::fs::write` | Nothing is truncated or renamed |
| The macros `print`, `println`, `eprint`, `eprintln`, `dbg` | Libraries are silent |

**Where a lint is silenced.** Only by `#[expect]` with its reason, on the smallest item that needs it, so that the compiler says when it is no longer needed ([ADR-0029](../../docs/src/adr/0029-code-policies.md)). Never by `#[allow]`, and never for a module or a crate. The places that this RFC knows of: the conversion in `Rng::index`, whose value is below a bound that came from a `usize`; the conversion in `Rng::unit`, whose 53 bits a float holds exactly; and the two exemptions of the benchmarks below. Another place needs the architect's answer in writing first. Each review request lists every `#[expect]` that its unit added.

What code of tests may do, and what it may not:

- Inside a test function or a test module, `clippy.toml` allows unwrapping, expecting, panicking and indexing. The other rules hold in tests as well.
- A file of an integration test, whose helpers stand outside a test function, carries one reviewed line at its top, with the reason: `#![expect(...)]`, naming those of the four that its helpers use. It names no other, because the compiler reports an expectation that nothing meets, and indexing is no lint of M1. An example is held to the rules like any code.
- The benchmarks have two reviewed exemptions: the one place that reads the monotonic clock, and the one module that calls the platform's math functions for comparison.

**Tried in unit 01,** with the compiler of the gates, and kept as a self-test that `gate.py rules` runs: each lint of the starting set reports a line that is written to break it, and so does each forbidden method and macro; a twin without those lines is reported nowhere. The self-test also holds the level of each lint, against its own copy of the table above and against what the linter reports: a lint that only warns is reported under its name all the same, and refuses nothing. A line that allows `unsafe` for one item is itself reported as an error, which is what `forbid` adds to `deny`. What the trials showed:

- A forbidden path that does not exist in a crate without the standard library is accepted without a word. Such a crate has three of the forbidden methods, `min`, `max` and `clamp`, and each is reported there. The others cannot be called there at all.
- The allowances for tests reach a test function and everything inside a module that is compiled for tests only, a helper of that module included. They do not reach a helper of an integration test outside a test function, and not an example: both are reported, as the rules above have it. The other rules hold in tests: a forbidden method and a printing macro are reported inside a test function.
- The linter takes a file for test code also by its path: for a package that is built from its own folder, a file under `tests/` is allowed everything that a test function is. In a workspace a member is built from the root, and its files under `tests/` are held to the rules. gefe is built as a workspace only, and the self-test is laid out as one, so that a change of this behaviour is seen.
- Cargo of the gates reports a dependency of a manifest that no code uses. `gate.py lint` turns Cargo's warnings into errors too.

### Tools and gates

The scripts are Python, version 3.11 or later, with the standard library only. The tools of the documentation are Python already, so no new tool is asked of a contributor, and one script runs unchanged on the three platforms.

| File | What it is |
|---|---|
| `tools/versions` | The one place that names a version: the stable compiler of the gates, which starts at `1.100.1`; the dated nightly toolchain of the interpreter; and each tool that is run. The gates and the workflows both read it, and neither states a version itself |
| `tools/gate.py` | Every gate, each as a subcommand that CI and a developer both call. `gate.py prepush` is the gate before a push, of the column "before a push" of [ADR-0033](../../docs/src/adr/0033-ci-and-gates.md) |
| `tools/hooks/pre-push` | A hook that runs `gate.py prepush`. A contributor switches it on with one command, which the page for contributors gives |
| `tools/heavy.py` | The guard for heavy runs on a developer's machine: lowest priority, at most half the cores, one at a time, after a look at the load and the temperature, pausing above 85 °C until below 70 °C, and with the duration and the peak temperature reported at the end. A run that measures time is not paused, because the pause would be in its result: it is declared void when the temperature passed the threshold, and repeated after cooling. Where a system gives no reading, it says so and applies its other rules. The temperature is read from the sensors that Linux shows under `/sys/class`: the one place where a script reads a path outside the repository. The lock of "one at a time" is a file under `target/`, so it holds within one copy of the repository, and the look at the load covers the rest of the machine |
| `tools/child.py` | One child process: its exit status, its time and its peak of memory. `gate.py` and `heavy.py` both start what they run through it |
| `tools/checks/` | The checks that a gate runs, below |

The checks of `tools/checks/`:

- **The dependency rules** of [ADR-0002](../../docs/src/adr/0002-workspace-layout.md), for every edge between two packages of the workspace, of every kind: normal, build and development.
- **The manifests:** exact versions between gefe's crates; no default features of a dependency; no build script; no procedural macro; no feature beyond the one of `gefe`; every package inherits the lints of the workspace.
- **The built tree:** the packages that each of the four crates is built with, outside tests, are packages of the workspace only.
- **The lock file** is unchanged by a build.
- **The workflows:** every action is one of the host's own and is pinned to a commit; the token only reads, and no secret is used; a runner is named by its version; no workflow states the version of a toolchain or of a tool; every step that checks something is a call of `tools/gate.py`; a step that fails fails the run. The check reads the small part of YAML that these workflows need, and refuses a file that it cannot read.

  **The check holds lists of what a workflow may hold, and refuses everything else.** A list of what is forbidden passes whatever its author did not think of, and the service has many ways to run code or to hide a failure: a shell of another kind, a container, an expression, a variable that a tool reads, a step that may fail. The first form of the check was such a list, and a second reviewer found twelve ways around it. A second read, of the lists, found further ways, and each went through something that the lists allowed and the two workflows did not use. A third read found no way around the lists, and found text that the check accepted and that is no YAML, which the service refuses without running a job. So the lists are to hold what the two workflows use and nothing beside it, and the check accepts only what is YAML to every reader. The two workflows came with the unit that built hosted CI, and that unit cut each list to what they use. It took out a second name for Python in the call of a gate, the gates `mutants` and `bench`, the tool `cargo-mutants`, the commands `rustup target add` and `rustup component add`, the schedule among the events, and the cache with everything that it brought: its action, its folders, its key and two of the three things that an expression could read. A self-test reads the two files as the check reads them, each by itself. It fails where a list holds an entry that neither file uses, and where a file is not what the table of the workflows below says: its events, and its jobs. A job is one gate on one runner, and it runs once. Its name says which gate, and for a gate that runs on each platform also on which runner.

  - The keys of a workflow, of a job, of a strategy and of a step are named, each level with its own list. `env`, `if`, `container`, `services`, `environment`, `working-directory` and a shell of a step are in none of them. Neither is `needs`: the service skips a job whose need failed, and a job that was skipped is not a job that failed. The rights of the token and the shell are said once, for the workflow, and no job says them again.
  - The events that start a workflow are named: a push, a pull request, a start by hand without inputs. A pull request starts it for every branch, and so does a push, with one exception: a push may be held to the main branch alone, in the one form `branches: [main]`, which is how the long gates start ([ADR-0046](../../docs/src/adr/0046-what-starts-a-gate.md)). Every other filter is refused: a filter can leave every branch out, and a workflow that never starts fails nothing. Which workflow starts with which event is not for the lists to know. A self-test holds it against the table of the workflows below. A schedule is no event of the list: no workflow of M1 starts by the calendar.
  - A runner is one of a table of the check, and is named there by its version. A name that the service does not know starts nothing and fails nothing. The table is filled from the service's own list by the change that first uses a runner.
  - The workflow sets `bash` as the shell of every step, and nothing can set another. Without it the shell of one system reports only the last command of a step.
  - The actions are named, each with the commits at which it may be used and with the settings that it has to have and those that it may have. Forty digits alone do not show that a commit belongs to an action: the service also finds a commit that exists only in a copy of the action's repository under another account. So the check holds a table of commits, each with the version that it is, and a commit enters the table with the change that first uses it, after it was looked up in the repository of the action.
  - The action that copies the repository has to leave the token of the run out of the copy, and can copy nothing but the commit of the run.
  - No workflow keeps a cache, and the action that keeps one is not in the list. Cargo takes a built file for fresh by the times of the files, and not by what they hold. A cache of the built files is put back after the copy of the repository, so a job could report the build of another commit: the review of the unit found the seconds in which that can happen, between two pushes that follow each other closely. It had not happened in any job that the review read. A test of an earlier run could also leave files in such a cache, or change the unpacked sources of a dependency, and every later run would take them over. So a job builds from nothing, and a commit claims only what was built from it ([ADR-0033](../../docs/src/adr/0033-ci-and-gates.md)). The price is the time of a build in every job, which is about a minute today. Should it grow until it hurts, a cache comes back by a change of this design, with a reason why its files cannot go stale.
  - An expression reads a value of the matrix, and nothing else.
  - A matrix is lists of plain values. Nothing adds a combination outside the lists. The service pastes a value into a line before a shell reads it, so the check reads each line once for every value, as the shell will see it.
  - A line of a step is one command without anything of the shell: a call of a gate as `python3 tools/gate.py`, by a name from the list of the gates that the two workflows call, with `--ci` and with the options that the list names for that gate; or `rustup toolchain install` for a toolchain that `"$(python3 tools/gate.py versions NAME)"` names, with components and targets from lists of their own; or `cargo install --locked NAME --version "$(python3 tools/gate.py versions NAME)"` for `cargo-deny` or `mdbook`, with the same name in both places and nothing else on the line. The version is a word of its own, with a blank on each side: a shell glues it to whatever touches it.
  - Only a job that calls the notice `latest`, and no other gate, may fail without failing the run.
  - A value that is `true`, `false` or a number is written without quotes, and a time limit is at least one minute. In quotes such a value is a text, and what the service makes of a text in the place of a truth value was not tried: the check refuses it and need not know.
  - A file holds ASCII only and no control character, and a line holds a quote only in a form that every reader of YAML reads alike. Refused are a backslash inside double quotes; a quote that is still open at the end of its line, because a quoted text may run on over lines and would swallow the keys below it; a quote directly after a quoted text, which is how YAML writes a quote inside one; and a `#` after a blank inside quotes. Two jobs, or two lists of a matrix, do not differ only in the case of their names. Each of these lets the check and the service read different words.
  - What the check accepts is YAML. The service refuses a file that is none and creates no job: after a push that shows as a run that failed, and where nothing shows it the workflow never runs and fails nothing. So a value without quotes has a form of its own too: it begins with a letter, a digit, `$` or `~`, holds no colon before a blank, and does not end in a colon. An item of a list in brackets is a plain word. An item of a list is a dash and exactly one blank. No line ends in a blank. A block of lines after `|` is the commands of a step and nothing else, and no line of it stands to the left of its first.

  What the lists allow is what the two workflows of M1 need. A workflow that needs more changes the list in the same change, which is reviewed before it reaches the main branch.
- **The pinned files:** a commit that adds, changes or removes a file under `joint-tests/pinned/` adds a line to the changelog that names the file, in the same commit. A file that moves is one that is removed and one that is added, and the line names both, whatever the settings of git on a machine pair. A file in a folder is named with its folder. The check reads the history, so it holds for every commit and on every machine, and it refuses a copy of the repository without its whole history. It asks git by commands whose answer does not depend on what a machine has set for colours, for the pairing of renames, for signatures or for a program that compares, and it compares the changelog of a commit with that of its parent itself: a line that the newer one holds more often is a line that was added. It reads the objects as they are stored: an object that a machine keeps in the place of another one is not read, and a copy of the repository in which a file gives a commit other parents is refused, as one without its whole history is. The summary of the history that git keeps in a file beside the objects is not asked: a damaged one would give a commit other parents without a word.
- **The configuration of the property tests:** its copies in the packages are the same text, the module and its tests alike, and a package holds both or neither. In every source of a package but the module, the check refuses the names through which a test could go around it: the macro `proptest!`, also under another name; a runner or a configuration of a test's own; the two functions of the library that take or build a runner of its defaults; and the library's default range of sizes, which the library reads from the environment whatever a configuration says. Two of these names are words that gefe may use for something of its own, a runner and a new tree, and they are refused only in a source that names the library. In the module itself the check refuses a value from a default: the tests of the module hold each value, and cannot hold where it comes from. It refuses a file of failures of the test library in a package, by the names that the library gives one: the module keeps none, so a test that wrote one went around it. It reads the sources as text, line by line. It is a guard against a mistake and no proof, and a review reads the tests.

**The checks are tested themselves.** A check that never fails proves nothing, and a script is as easily wrong as the code it guards. Each check has fixtures that it has to refuse, at least one for each of its rules, and fixtures that it has to accept. `gate.py rules` runs these self-tests first, and fails when one fails. The reading of the peak of memory has a self-test of the same kind: a child process that allocates a stated amount is measured, and a second, smaller child after it is not reported with the peak of the first. They run on the three platforms from unit 02 on, because `rules` is a job of each platform, which is how the branches of the scripts for macOS and Windows are tried.

The gates, as subcommands. Unit 01 builds all of them, so that no later unit changes a script of a gate. A gate that runs a named set fails when a member of the set is missing: `stress` without its program or one of its five runs, `bench` without a workload, `test --fresh` without its marker. A gate that runs whatever tests exist passes on a workspace that has none yet, which is the state after unit 01: `test`, `msrv`, `miri`, `latest` and `mutants`.

| Subcommand | Runs |
|---|---|
| `fmt` | Formatting of the workspace |
| `lint` | Lints as errors, and so every warning of the compiler, of the linter and of Cargo |
| `test` | Every test, in a debug and in a release build. With `--fresh`, the property tests take fresh seeds. A test that exists only in that pass has to have run, or the gate fails: a pass that silently used the fixed seeds is thereby found |
| `nostd` | The four crates built for `thumbv7em-none-eabihf`, a target without the standard library |
| `msrv` | The build and the tests with the minimum Rust version |
| `rules` | The self-tests of the checks, and then the checks of `tools/checks/` |
| `deny` | Advisories, licenses, sources, bans, with `cargo-deny` and `deny.toml` |
| `docs` | The tests of the tools of the documentation pass; the generated pages are up to date; the checks of the documentation pass; the book builds; the API documentation builds without a warning |
| `stress` | Each stress run by itself: the program `stress` of `joint-tests`, in a release build, once for each ceiling, as a process of its own whose time and peak of memory the script records. The names of the ceilings are `population`, `offspring`, `tournament`, `genotype-length` and `objectives`. It fails when a run fails, when one of the five did not run, or when a run is above the stress allowance in time or in memory. **A run counts only where it wrote its line:** among what the program wrote, exactly one line begins with `stress `, and it is the line of the ceiling that was asked for, with three generations completed, in the form `stress NAME: the ceiling N, 3 generations completed, N evaluations, genotype length N, objectives N`. So a program that ends with status 0 and did nothing fails the gate. Through the guard on a developer's machine. The program is the binary target `stress` of `joint-tests`. A run that passes the allowance of time is ended |
| `miri` | The tests of the four crates and the pinned runs of `joint-tests` under the interpreter, for `s390x-unknown-linux-gnu` (big-endian) and `i686-unknown-linux-gnu` (32 bits): each of the two, or with `--target=TARGET` that one alone, which is how a job of `long.yml` calls it. **Each test runs in a process of its own.** The interpreter gives a process of a 32-bit target 4 GiB of addresses and gives none of them back, so the tests of a crate in one process run out of addresses: a limit of the tool, which shows nothing about the code. The gate asks each test program of a package (its library, its programs, its integration tests, and an example that its manifest marks as tested) for the names of its tests, and holds that the list counts as many as were read. It runs each by its exact name, several at a time, and holds that exactly that test ran and passed. A test that fails does not end the others, and each that failed is named, with the command that runs it alone. A test that has not ended after an hour is ended, and fails the gate as that. The hour is counted in the time in which the gate ran: while the guard of a developer's machine holds the gate and its tests, no test comes nearer to its end, and each such hold counts for a second at most. The call of the examples and the list calls have no limit of their own. A request to end the gate ends every test that runs, and a further request within ten seconds does not interrupt that, whether it is a signal to end or the interrupt from the keyboard. A request that comes later counts again, so that a gate which did not end can be asked once more. The first list call builds the test program, and the second list call and the calls for its tests find it built: one of them that builds anything fails the gate, because a source or a setting changed on the way and the results would be those of two trees. A test that is ignored under the interpreter is not run, and is named. The examples of the documentation run in one call for each target, and the gate holds that each of the four crates has its heading there with a result that says ok, and counts the examples that passed. The last line of the gate names the largest resident memory of one process of a test, which is that of the interpreter: it is no sum, and no number of addresses. The crate `chacha20`, which is the reference of the generator and also the generator of the library for property tests, is built as its plain code, without the instructions of one kind of processor: with them, one large property test runs out of addresses by itself. **On a developer's machine the gate is a heavy run:** it takes half the cores, and whoever starts it starts it through the guard, `python3 tools/heavy.py -- python3 tools/gate.py miri`, which lowers its priority, pauses it when the machine is hot, and ends its tests with it. Started without the guard and without `--ci`, the gate says so before it starts a test. A single test that needs more than the 4 GiB fails the gate, and is made smaller. The pinned runs are the tests of a module `pinned` of `joint-tests`, at any depth, in whichever of its test programs the module stands. **The gate fails where a pinned run is ignored under the interpreter, and where fewer pinned runs passed than there are pinned files:** a pinned run is made small enough for the interpreter and is not left out there, and each pinned file is the file of a run of its own |
| `latest` | The tests with the newest stable compiler that is installed. It ends with a status that is not 0 when they fail. It is a notice and no gate: the job that runs it is marked so that its failure shows and does not fail the run |
| `prepush` | The gate before a push, below |
| `versions` | Prints what `tools/versions` holds, and the minimum Rust version of the manifest as `msrv`, for a workflow that installs a toolchain or a tool. With a name, it prints that one value |
| `mutants` | Mutation testing of the four crates, through the guard. It passes only where no mutant was missed, and none ran out of time. Where the guard paused the run, a mutant that the tool reports as out of time is judged again ("Testing and verification"). A mutant is judged by the tests of the crate that it changes, and by no other: the tool is called so, and a test of another package that fails with a mutant does not catch it. A mutant that no test can tell from the original is named in the configuration of the tool, `.cargo/mutants.toml`, with its reason beside it. **The gate counts what the configuration leaves out.** Before the run it takes the tool's list of the mutants with the configuration and without it. The configuration states the number of mutants that its patterns leave out, in one line of the form `# Mutants left out: 69`, and the gate fails where the two lists differ by another number, where that line is missing or is there twice, where the list with the configuration names a mutant that the other does not, and where the run finds another number of mutants than its list names. The last line of the gate says the number. **Every call of the tool builds in a folder of the gate's own,** `target/mutants-build`, which the gate empties first, also before a run that judges again: no other gate finds the build of a mutant there, and no call of the tool finds the build of an earlier one. A call of the gate holds `target/mutants.lock` to its end, and a second call in the same copy is refused before it removes anything. The gate fails where a source that the tool mutates holds the word `mutants`: with the attribute `mutants::skip` the tool leaves a function out without the configuration ("Testing and verification") |
| `bench` | The benchmark programs, through the guard: every binary target of `benches` |

What holds for every gate, so that it shows the same thing wherever it runs:

- **The compiler and the tools are those of `tools/versions`.** A gate runs `cargo` with that version. With another compiler, or with a tool of another version, it says so before it runs anything and ends with a status that is not 0. `msrv`, `miri` and `latest` name their own toolchains. `gate.py versions` prints two names beside those of the file: `msrv`, from the manifest, and `latest`, the name under which `rustup` installs the newest stable compiler, so that no workflow writes either.
- **The lock file decides.** Every call of `cargo` that reads the lock file is made with `--locked`: every call of a gate or of a check that builds, tests, lints or resolves. `cargo fmt` reads no lock file and writes none.
- **The caller's environment does not reach a gate.** A gate passes a fixed list of variables on to what it runs, and nothing else: the paths that the system and the toolchain need. Flags for the compiler, a wrapper for it, or settings of the test library that a shell happens to hold do not change a result. The gate's own calls of git get the same list, so that no variable of the caller makes git read another repository, and the commit of the last line is the commit that was checked.

  **A configuration file of Cargo that is no file of the repository is read by the gate before Cargo reads it.** Cargo reads `.cargo/config.toml` in the repository, in every folder above it, and in its own folder of the user, and no option switches that off. Such a file can run the tests with another program, so that none runs and all count as passed; it can replace a dependency, set variables for what is run, or change a profile. A gate therefore reads each such file, the one in the repository too where git does not track it, and runs nothing where the file sets something that the gate does not name as harmless: it ends with a status that is not 0 and names the file and the setting. What it names is three short lists. The first is the tables that change only how Cargo reaches the network: `http`, `registries` and `registry`. The second is single settings that change no result: the number of jobs, and of `net` how often a fetch is tried again and which program fetches. The third is what a gate sets itself by a variable, which goes before a file, so that the file's value does not arrive: flags for the compiler and for the documentation, the two wrappers, the folders of the build, whether the network is used, and everything of `term`, because a gate reads what Cargo and the tests print. A file that passes is still named, and the last line says how many there were. A developer who keeps a linker or a profile in such a file takes it out while a gate runs; that is the price of a gate that no such file can turn. The gate `mutants` builds in a copy under the folder for temporary files, and reads the files above that folder in the same way.

  **The formatter and the linter read their settings from the repository, and from nowhere else.** rustfmt looks for a file of settings beside each source, in every folder above it, and in the folders of the user; a file that it finds there can make the same commit pass on one machine and fail on another. The gate `fmt` names the `rustfmt.toml` of the repository to it, so that it reads no other. That file sets nothing: gefe is formatted in the default style. Clippy reads a file `.clippy.toml` before `clippy.toml`, and with it the lists of forbidden methods and macros would not be read. The gate `lint` runs nothing where the repository holds a `.clippy.toml` at its root, whether git tracks it or not. What a caller may ask for is an option, in the open: `--ci` for a machine that runs nothing else, with which a gate has no guard and names no number of jobs, so that Cargo takes every core, or the number that a file of that machine names, where a gate otherwise uses half the cores; and `--offline`, with which nothing is fetched.
- **A gate says what it checked.** Its last line names the gate, the result, the commit and the compiler. Those lines are the evidence that a review request quotes.
- **The peak of memory** is that of one process: the built program itself, and not `cargo`. It is read with the standard library of Python: the resource usage of that one child on Linux and macOS, with the unit of each system brought to bytes, and the counters of the process on Windows, through the interface to the system's own functions that the standard library has. The usage of all children together would report an earlier and larger run.

**The gate before a push.** `gate.py prepush` checks what is committed:

- It refuses a tree that holds anything other than the commit, so that what passed is what is pushed. The gate compares the files itself: every file of the commit with the file in the tree, byte for byte, and with its mode where the system has one. It does not ask git for a status. A status takes shortcuts, and a setting of a machine turns each into a place where a change is not seen: a mark on a file that tells git not to compare it, a program that watches the files and reports nothing, the times of a file taken in the place of its content, another folder named as the tree. A folder of the commit that the tree holds as a link to another place is refused, because its files would be read from there. Every text file is checked out with line feeds on every system, so the bytes of a tree are those of its commit everywhere. A file that git has not seen yet counts, under its name as it is: a copy of the repository that carries the setting of a system on which two names are one where they differ in the case of a letter does not hide a new file. A file that the index holds in another state than the commit counts as well. A file that a list of ignored files names does not count, and a build reads it all the same. A list of ignored files that the commit does not hold is itself refused wherever git reads it, under its name in any case of its letters, whatever rule names the list itself: it could hide a new file beside it. git reads such a list in every folder that no rule hides, so a folder that a tool keeps for itself, with a list of its own in it, passes where a list that counts hides the folder. So there are two such lists. The repository's own names folders that tools write, and nothing else: each by its whole path from the root, and none by a pattern. So no rule of it meets a file or a folder inside a package by its name alone, and a new file there is seen. A self-test holds that form for every rule, and that no rule names a folder in which the commit holds a file. The other is what a machine keeps for itself, which the repository cannot see. The files that are known to change a result from there are found by the rules above: a configuration file of Cargo, of the formatter, or of the linter. That is a guard for the files that are known, and no proof that there is no other. One more kind is shut out: Python is told to read nothing from the folders in which it keeps compiled files beside the sources, by the gate for itself and for every Python that it starts, because a compiled file there can be made to be read in the place of a changed source. A compiled file that lies in the place of a source, and that a machine's own list hides, is of the kind above: no rule finds it.
- After its gates ran, the gate compares once more, and reads the commit once more. The gates run for minutes, and an editor or another shell can change a file meanwhile: a tree or a commit that is no longer the one that the gates began with fails the gate.
- The last line of every gate is made by the same comparison: a tree that holds anything other than the commit is named there as one with changes that are not committed. Where the comparison cannot be made, the tree counts as changed.
- Where a gate or one of its checks reads an object of git, it reads the object as it is stored. It asks for the names of files as they are: a name with a letter outside ASCII is the same name on every machine.
- The changed packages are those that differ between the main branch of the remote, as it was last fetched, and the commit. The packages that depend on them count as changed.
- A change outside every package counts as a change to all of them: a manifest of the workspace, the lock file, a configuration file, anything under `tools/`. A document changes no package: a file under `docs/` or `rfcs/`, and a Markdown file, the license or the notice at the top. The gate `docs` reads them, and it always runs.
- A changed manifest or lock file also runs `deny`, and a changed crate of the core layer also runs `nostd`.
- Called by the hook, it refuses a push of another commit than the one that is checked out.
- The gates that examine the whole always run: `fmt`, `rules`, `docs`. A set of changed packages that is empty therefore still checks something.

**Tools that are run and not linked**, with the versions that `tools/versions` holds at the start: `cargo-deny` 0.20.2, `cargo-mutants` 27.1.0, `mdbook` 0.5.4, a nightly toolchain pinned to a date for the interpreter, and Python 3.11 or later.

### CI

**What is known about the service.** CI runs on GitHub Actions. The repository is public. As the service documents it on 2026-12-15:

- Standard hosted runners are free and without a limit of minutes for a public repository. Larger runners are not free, and M1 uses none.
- A standard runner for a public repository has 4 processors and 16 GB of memory on Linux x86-64 and on Windows x86-64, and 3 processors and 7 GB of memory on macOS aarch64.
- Each job runs on a new virtual machine.

Not verified: the number of jobs that may run at the same time, the longest time of one job, how long a run waits for a macOS machine, and whether a checkout on Windows changes line endings where `.gitattributes` does not fix them. Unit 02 reports what it met. No workflow starts by a schedule ([ADR-0046](../../docs/src/adr/0046-what-starts-a-gate.md)), so what the service does with a schedule in a repository without activity is no question of M1. A release review reads the run of the long gates on the commit of the candidate, and does not assume that there is one.

One consequence follows at once. A stress run has to end within the stress allowance on each platform, and the macOS runner has less memory than the allowance names. In effect a ceiling of a size is bounded by 7 GB there.

**Workflows.**

| File | When | Jobs |
|---|---|---|
| `push.yml` | Every push and pull request; by hand | On each of the three platforms: `lint`, `test`, `msrv`, `rules`. Once, on Linux: `fmt`, `nostd`, `deny`, `docs` |
| `long.yml` | Every push to the main branch; by hand | On each of the three platforms: `test --fresh`, and from unit 10 on `stress`. On Linux: `miri` once for each of its two targets, and `latest` once |

**What starts a job follows from what can change its result** ([ADR-0046](../../docs/src/adr/0046-what-starts-a-gate.md)). `push.yml` holds the gates that are short enough for every push to every branch. `long.yml` holds the long gates: the hours of machines on three platforms are spent on a state of the main branch, and not on every commit of a unit under work. Nothing starts by the calendar. `long.yml` has no filter by the files that changed, and no run is ended for a newer one. It is started by hand for the newest commit of a branch that is not the main branch: for the review of a unit that adds tests, and the review request of that unit names the run. Such a start takes the file `long.yml` of that branch, so a branch that was cut before `long.yml` existed needs the main branch in it first. The notice `latest` is short, and stands in `long.yml` for a reason of its own: one notice for each state of the main branch is enough ([ADR-0046](../../docs/src/adr/0046-what-starts-a-gate.md), point 4).

**What a run of `long.yml` says.** A push of several commits has one run, on the last of them. A run that failed does not always name its commit as the cause: the fresh pass draws new cases in every run, the notice can meet a new compiler, and a stress run can miss its allowance on a slow machine. A push to the main branch asks for 16 jobs of `push.yml` and 9 of `long.yml`, 6 of the 25 on macOS: the interpreter has a job for each of its two targets, and the stress runs one for each platform. How many jobs the service runs at a time for the repository was not looked up. On 2026-12-20, in a run that was started by hand, the job on macOS waited 15 minutes for its machine.

**The time of the interpreter's job is measured.** On 2026-12-20 the job ran three times on the service, on the same tests: it took 79, 108 and 139 minutes, and its longest test 20, 27 and 34. Nearly every test was slower from one run to the next, and none out of proportion to the others, so the cause lies with the machines and not with the tests. What made the machines slower is not known: the logs name no processor, and the three times rose with the hour of the day. So 139 minutes is no upper end. The job is ended after 180 minutes and one test after 60, and the slowest run used 77 of every 100 minutes of the one and 57 of the other.

Two fifths of the time of the tests in each of those runs went to eleven tests that hold nothing there which another test does not hold: each counts what a generator makes, and has no statement of its own but the least numbers. Two of them run the library on the way, and what would fail in them there fails in the property tests that draw from the same generators. The longest test was one of them. They are marked as ignored under the interpreter, by the rule under "Tests, and how they are traced", and the gate names them. **The limits stay as they are, and no limit is raised to make room:** a limit that is raised hides a test that got slower, and the tests can be made shorter. The room is watched in its place. The review request of a unit that adds tests names three times from its run of `long.yml`, and since 2026-12-24 for each of the two jobs of the interpreter: that of the job, that of its longest test, and that of the yardstick, which says how slow the machine of that job was. The yardstick was the test `fitness::tests::a_long_list_of_entries_that_no_run_makes_is_sorted_into_the_order` of `gefe-core` for the big-endian target: on 2026-12-20 it took 819, 1,157 and 1,390 seconds. Since 2026-12-24 it is the test `ranking::tests::a_sort_of_whatever_it_is_given_ends_in_the_order_and_keeps_equal_entries_as_given` of `gefe-core`, in each job for the target of that job, for the reasons of the next paragraph. A unit that changes the yardstick names another test that it did not change, with the time of that test in the run before, for each target. A job of more than 90 minutes or a test of more than 30, in a run of the main branch or in one that was started by hand, is recorded in the table of the units by the architect, in the row of the unit whose run it was, or in that of unit 01 where the push was no unit, and the job or the test is made shorter before a further unit adds tests: by the order in which the tests start, by a smaller test, or by dividing the job, as it was divided by target on 2026-12-24. The marks are half of each limit, for two reasons that hold one at a time, and the yardstick says which machine a job had. On a machine as slow as the slowest that was seen, a job of 90 minutes leaves the hour that the gate needs to end a test which never ends, and to name it. On one as fast as the fastest, the same tests took 1.8 times as long on the slowest of 2026-12-20, which is 159 minutes and under the limit; a slower machine was seen since, and the next paragraph says what became of this reason.

**Both marks were passed on 2026-12-23, and the interpreter has a job for each target since.** The main branch ran twice that day on the same tests of the crates. The first run took 50 minutes for the job, and 966 seconds for the yardstick of that day. The second took 94 minutes and 1,847 seconds: the tests together took 1.9 times as long, each in proportion, on a machine slower than any that was seen before. The tests of `gefe-ga` were not among them yet: in the first run of their unit, on a branch, they took a quarter of the time of all tests, 5,801 of 22,164 seconds. Two of the ways of the rule above are taken, and a time is read a second way.

- **`long.yml` runs the interpreter in two jobs, one for each target,** and the gate takes the target that a job asks for: `gate.py miri --target=TARGET`. Without the option the gate runs each target, one after the other, as on a developer's machine. Each job has the limit of 180 minutes and the mark of 90. In the run of 94 minutes the tests of each target took 47. With the tests of `gefe-ga` as their unit first had them, that would be about 64 minutes on that machine, which is an estimate and no measurement. Measured on 2026-12-24, with the tests of `gefe-ga` as their unit ended on the main branch: 47 and 46 minutes, on two machines about as slow as that one. The check of the workflows refuses a call of the gate `miri` without a target, with two, and with one that the gate does not know.
- **The test that was longest sorts lists that are half as long under the interpreter,** by the rule under "Tests, and how they are traced". It was the yardstick. So the yardstick is from here on the test that was second, which this change leaves as it was, and each job has its own: the same test, for the target of that job, because each job has a machine of its own. In the two runs of that day it took 560 and 1,074 seconds for the big-endian target, and 439 and 843 for the 32-bit one. Its times of 2026-12-20 were not kept.
- **A time is also read at the pace of the slowest machine.** The slowest machine that was seen is now 2.3 times as slow as the fastest, by the times of the old yardstick, 819 and 1,847 seconds. So the second reason of the marks no longer holds: a job of 90 minutes on the fastest would take 203 on the slowest, which is over the limit. The marks stay at half of each limit, and a time of a job or of a test is read a second way: it is multiplied by the slowest time of the yardstick of its target that was seen, and divided by the time of the yardstick in its own job. Where the result is more than the limit, 180 minutes for a job and 60 for a test, the time counts as above its mark, and the rule above holds for it as for a time of more than the mark. The slowest times of the yardstick are 1,074 seconds for the big-endian target, as above, and 853.2 for the 32-bit one. The 843 above was replaced by 845.5 with the run of the main branch of 2026-12-24 that first had the tests of `gefe-ga`, the 845.5 by 848.4 with a later run of the main branch of the same day, and the 848.4 by 853.2 with the run of unit 11 of 2026-12-28. The architect replaces them here, in a change of this RFC, after a run with a slower one. Where the yardstick becomes another test, its slowest time is that of the old one, times the time of the new test and divided by that of the old one in the run before.

**A push that starts nothing.** The service starts no workflow for a push whose last commit message holds one of its words for skipping a run, such as `[skip ci]`. Then neither workflow runs, and a run that did not start fails nothing. No commit of gefe has such a message, and none gets one: the page for contributors says so.

**A workflow holds no job that cannot pass.** The program of the stress runs comes with unit 10, and until then `gate.py stress` fails, as it must, because it has nothing to run. A job of `stress` before unit 10 would fail every run of the main branch, and a run that always fails teaches everyone to stop reading it. Unit 10 adds the three jobs of `stress` together with the program, and the gate `stress` to the list of the check of the workflows, with the self-test that the time limit of such a job outlasts what the gate allows its runs. That change is reviewed before it reaches the main branch.

`deny` runs in `push.yml` alone: a second run on the same commit would say nothing new. A run of the advisories by the calendar has a purpose once there is a release that somebody uses, and comes with the first release ([ADR-0046](../../docs/src/adr/0046-what-starts-a-gate.md)). It is no part of M1.

Unit 02 wrote the second workflow as `weekly.yml`: started by hand, with a job of `stress` that could not pass and a job of `deny`, and with a weekly schedule to come in unit 10. The owner's decision of 2026-12-20 replaced that.

The rules of [ADR-0033](../../docs/src/adr/0033-ci-and-gates.md) hold: the token can read the repository and nothing more; no secret; actions of the host only, each pinned to a commit; a runner is named by its version and not as "latest"; tools installed at a stated version with their lock file; nothing is published. The record's rule for a cache binds a cache that exists, and M1 has none: the list of rules above says why. The token of the run is not left in the copy of the repository, where a later step could read it. Every step runs in the same shell on the three platforms, one that ends a step at the first command that fails.

A workflow contains no check of its own. Each step installs a toolchain or a tool at the version that `gate.py versions` prints, or calls `tools/gate.py`. The check of the workflows in `gate.py rules` holds these rules, so that they do not rest on a reviewer's eye alone.

Setting CI up is the first use of a service outside the project. It needs the owner's authorization, which is asked for with the word that starts the work. Unit 02 does not start without it.

### Joint tests, and the example

`joint-tests` holds what needs more than one crate of the core layer:

- **A loop for the tests.** M1 has no driver that applies limits: the drivers are M2. The tests drive a search with a small loop of their own, which calls `Limits::check_first_batch` before the first batch and `Limits::check` after each report, as the Core Model describes it.
- **The problems with a known optimum.** Bit counting: maximize the number of set bits of a bit string of length 64, whose optimum is 64. The quadratic problem: minimize the sum of squares of a real vector of length 10 within -5 and 5, with the target 0.000001. The settings and the seeds under which each scheme reaches them are found once, and then fixed in the tests.
- **The pinned runs.** At least these eight definitions, each small enough for the interpreter, with a population of at most 32 and at most 20 generations, generation 0 among them: each of the three schemes on each of the two problems; one with `Ties::Newer`; and one with an evaluator that gives a fault for a stated share of the candidates of every generation. The rule of that evaluator reads the whole candidate. A rule that makes a part of the space infeasible does not do: the search leaves that part, and the faults with it. In the run that was first built so, 27 of the 39 faults among 602 candidates came in the first two of its 20 generations, and ten generations had none. A test holds the share over the whole run. For each, the champion and the last generation report are written as text, every float as the 16 hexadecimal digits of its bits, and compared with a file under `joint-tests/pinned/`, which the test holds as text from the time it was compiled: the interpreter lets a test read no file. The files are pinned values: gefe made them once, the architect reviews them, and the test labels them as pinned. The same file holds on every platform, in both builds and under the interpreter, which is the comparison across platforms. The test only compares, and prints what differs. No switch writes a pinned file again: a change to one is made by hand from that output, is reviewed by the architect before it reaches the main branch, and is in the changelog as a change of results.
- **The example** `step`. Its body is one function that takes a handle to write to and returns what went wrong, as it is: the error of a write, or a refusal of the library. Its type is `Result<(), Box<dyn Error>>`, which a reader knows from the examples of the Rust documentation, and with it no line of the example converts an error. The example target calls it with standard output, and a test in the same file calls the same function with a buffer and reads what it wrote. Another test gives it a handle whose write fails, and takes the error of that write out of what comes back. The target is marked in the manifest so that its tests run with the others, and the interpreter gate counts it among the test programs of its package: an example is read in one file, by someone who has read nothing else, so its function does not move into a library to spare the gate a kind of target. It uses no macro that panics. It builds its engine from the objectives that its evaluator states.
- **The stress runs**, as a program: `stress`, with the name of one ceiling as its argument. A name that it does not know ends it with an error, so that a run which ran nothing cannot pass. It reads no clock: the gate measures its time. It is no test, so that the usual way of running every test does not run all ceilings in one process.

### Tests, and how they are traced

- **Property tests run from a fixed seed**, one for each test, so that a commit gives the same result on every run and every platform. No test keeps a file of earlier failures: a failure prints the case and the seed, and becomes a regression test. The long gates add a pass that is built with a configuration flag of the compiler, `gefe_fresh_seeds`, in which each property test takes a fresh seed and prints it with a failure. The flag is declared to the compiler, so that a misspelled one is an error, and a test of `joint-tests` that exists only under it shows the gate that the pass was the fresh one. The fresh seed comes from the test library's own source, which is the system's, and nothing of gefe reads a clock for it: the module draws one number from a runner that the library has seeded, and runs the test from that number, so that a failure can name it. A failure prints the failing case, as small as the library could make it, and the seed of the run, in both passes. Under the interpreter, the number of cases is lowered to a stated number, and so is the size of a test that is long. A test that cannot be made small enough is marked with `#[cfg_attr(miri, ignore)]`, and the review request names each: never a pinned run. A test that holds nothing but least numbers of what a generator makes is marked so too: under the interpreter a count is of 32 cases and is compared with nothing, so such a test takes its time there and shows nothing. The configuration of the property tests sets every value itself. It is one test-only module, `property_config` in `src/property_config.rs`, with its tests in `src/property_config/tests.rs`, and every package with property tests holds both files as the same text: a helper package that the crates share would be a dependency between them, which the dependency rules count for tests too ([ADR-0002](../../docs/src/adr/0002-workspace-layout.md)). A check holds that the copies are the same.
- **A property test is an ordinary test that calls the module**, with its seed and its number of cases: `check(seed, cases, &strategy, |value| …)`. **Tried in unit 03,** in the version of the test library that the unit took: the library can be kept from reading the environment, but not through its own way in. Its macro `proptest!` replaces values of any configuration that it is given by variables named `PROPTEST_…`; without a configuration it takes a new seed at every run and writes a file of failures next to the sources; and a default configuration reads the same variables. A runner that is built from a configuration with every field written out reads nothing. The module does that, the field that the library hides among them, so that a version of the library with a further field does not build until someone has decided its value. gefe therefore does not use the macro, and no test builds a runner or a configuration of its own: the check of the configuration refuses the three names outside the module. One default is still read from the environment, the size of a collection whose strategy states none, so a strategy states its sizes. The gates pass a fixed list of variables on in any case: the module is what holds for a test that is run by hand.
- **A test names what it shows.** The line above a test, or above a group of them, is a comment of the form `// trace: ENG-09 INV-05 TH-24 LIM-population`. It lists requirement rows, threats, invariants and limits. `INV-01` to `INV-12` are the twelve invariants of the Core Model, in its order. The names of the limits are those of the table above. A fail-closed row is named by its requirement row. A line counts where it stands directly above a test that runs with every change, or above a group of such tests: a module. A property test is an ordinary test, and the block form of the test library is not used. Only attributes and comments stand between, each attribute on one line. Above a helper, or above a test that is ignored or left out by a flag, it is an error, and so are a line of another spelling, a name twice in one line, and two lines above one item. A test that only the interpreter leaves out runs with every change, and counts. The self-tests of the scripts under `tools/` name what they show in the same way, with `# trace:` above a test function or a class of them: this is how the answers to the threats that a gate holds, such as TH-32 and TH-49, get the test that names them. This is how the traceability matrix takes the names of tests, which [ADR-0035](../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md) left to this RFC: the generator of the documentation reads these lines, fills the test column of the matrix, writes the page of traced tests, and fails on a line that is wrong. It reads the sources as formatted text. The generator was extended with this RFC, with tests of its own. The two generated pages change with the tests: a unit that adds, renames or removes a traced test runs the generator and commits what it wrote, and `gate.py docs` fails where the pages are not up to date.
- **Each generator has a test** that counts what it produces, as the Testing Strategy lists for numbers, for seeds, labels and bounds, and for populations.
- **Invariant 10, bounded state,** is tested with a genotype type that counts how many of its values exist. After every generation the count is at most what the configuration allows: the population, one batch and the champion.
- **What must not compile** is shown by an example in the documentation that is marked so, beside a twin that differs in one line and compiles. Without the twin, the example would also pass for a name that was misspelled. M1 has these: a key that is used after its stream was made; a match on `Purpose` or on `ConfigError` without a last arm; a variant of `ConfigError` that is written out; a selection that keeps a rank for a later call; a selection that takes `max` of two ranks; a rank and a view that are passed off as ones of a shorter mark; a ranking that is made from a list without the sort; a rank that is written out; and a field of a rank that is read. That a type is neither `Clone` nor `Copy`, and that a fitness and a rank have no ordering of the standard kind, is shown without a failing build, by a test that asks the compiler whether the type has the trait.
- **A refused call changes nothing.** For each refusal of the protocol, a test compares what can be observed before and after: the population, the champion, the number of the generation, the next batch, and what the collector was offered.

### Benchmarks

`benches` has one small harness: it runs a workload a fixed number of times after a warm-up, and reports the median and the spread, as a table and as one line of JSON. Times are whole nanoseconds. The number of timed runs is odd, so the median is a time that was measured. The function that computes it is defined for every count that is not zero: of an even number of times it takes the larger of the two middle ones, because no result is rounded in favor of gefe. The spread is the lowest and the highest time of the timed runs: with a small, fixed number of runs these two were measured, and a share between them would be an estimate. The workloads of M1: the generator, for 64-bit draws and for bounded draws; `sqrt` and `ln` beside the platform's functions; and the engine's own time for each individual and generation with an evaluator that costs nothing, at populations of 100, 1,000 and 10,000.

**The engine's workload** is the base of the stress runs, under "Limits", with the population at one of the three sizes, and with an evaluator that returns the first value of the genotype, to be minimized. That is one read and no arithmetic, and it gives candidates fitness values that differ, so that the ranking sorts as it does in a search; an evaluator that returns one number for all would have every comparison decided by the identifiers. One timed run builds the engine and drives it with `step` through generations 0 to 10. Its time is divided by the number of evaluations that the last report counts, and that quotient is the figure "for each individual and generation". The page of measurements says that the building of the engine and of the first population is in it.

Stage S2 measured the generator and the square root already. The first results are compared with those, and a first result that is worse by more than half is examined before the milestone is accepted ([ADR-0032](../../docs/src/adr/0032-measurement-and-allowances.md)). The page of the architecture says how stage S2 took each figure. Where one of them is no sound figure to compare with, the page of measurements says so and why, and the first result of the benchmark is the baseline.

**What the tests of the benchmarks hold.** A figure on the page of measurements is a claim, and a benchmark that measures something else than its name says makes a false one that no gate sees. So tests hold, beside the median and the spread: that the harness reads a time, in nanoseconds, by a workload that sleeps for a stated time and whose times are at least that; and that each workload of the math functions runs the function of its name, and is rounded as the code of gefe or as that of the platform. No test bounds a time from above by a clock: the guard of a developer's machine may hold a run still.

## Alternatives

| Question | Chosen | Not chosen, and why |
|---|---|---|
| How a selection sees a population | A type that holds the rank order, which alone makes the view, with a mark that the ranks carry | A sealed type of the engine: a search of a caller's own could use no `Select`. An ordinary public constructor of the view: a selection could return the rank of another view. A view that any search builds from a slice: that the slice is in rank order, and that a rank is looked up in the same slice, would be duties that only the documentation holds |
| A chance | A type, checked once | A plain number: it can be swapped with the number beside it, such as `sigma`, and a NaN from a division by zero means "never" without a word |
| How a report is built | Two functions that compute what they can and check the rest | One function that takes the number of the generation, the fitness before and the flag of improvement from its caller: a search that passes a wrong one gets a report that looks right, and a run that ends for a wrong reason |
| Where the limits get the size of the next batch | From the report | From an argument: the natural call does not compile, because the batch borrows the search, and the numbers that do compile are wrong under two of the three schemes |
| Two-point crossover | A ring: a start and a count | Two cuts drawn freely: a child is a plain copy of a parent in a share of the cases, so the stated chance of a crossover would not be the real one |
| Reading a report | Through methods | Public fields: a report could be altered after it was built, and its counts would no longer add up |
| The end of the range of generations | `stagnant` stays at the largest number; no further generation | A ceiling one below the range: the generation limit would need an error for one value. Leaving it open: a counter would wrap in a release build |
| A branch that cannot be reached | The error `BrokenInvariant` | A value that keeps the run going, such as the first individual: a defect would then show as a result |
| The language of the gate scripts | Python, standard library only | Shell: it does not run unchanged on Windows. A tool written in Rust inside the workspace: no second language, but it has to read manifests and the output of `cargo`, for which the standard library of Rust has no reader, so it would bring a dependency or a parser of its own into the lock file |
| How a test names its requirement | A comment beside the test | A list in a separate file: it goes stale silently. A name in the function's name: one test often shows several rows |
| Seeds of property tests | Fixed, with a fresh pass among the long gates | Fresh at every run: a commit could pass once and fail the next time, and a gate would stop meaning one thing |
| Bringing a mutated value back into its bounds | The nearer bound | Drawing again: the number of draws would have no bound. Reflecting: a second rule to specify and test, for no gain that was measured. That values gather on a bound is known, and the guide says so |
| `publish = false` | In every package | Left open: one mistaken command would publish a crate, which cannot be undone |

## Compatibility

Nothing exists yet, so nothing changes for a user. What this milestone fixes for later ones: the generator, the derivation, each sampling routine and the order in which each operator draws. A change to any of them changes results, and is announced as such. The minimum Rust version is 1.89.

Two points are settled here for the formats of M3. A history that is read back from a file becomes a record type of the crate that owns the formats, and not a `GenerationReport`: a report is made only by a search, through the two functions that check it. And a kept report holds the whole fitness of the champion, which a result with several objectives needs.

## Security and operation

| Threat | Answer that M1 builds |
|---|---|
| TH-23 An ambient or unsound random generator | One explicit generator, held to its reference. No global, no thread-local, no seed from the clock |
| TH-24 A NaN fitness breaks an ordering | `Fitness::new` refuses what is not finite. One total order |
| TH-26 Memory that a limit per candidate does not prevent | Ceilings of population, offspring, genotype length and objectives, each refused when built. Each holds alone: what two sizes need together is not bounded in M1 |
| TH-29 A panic in code that a user supplies | `step` lets it pass. Nothing is caught and turned into a fault |
| TH-30 Determinism lost without notice | Math in software; the pinned runs on every platform and in both builds |
| TH-31 Integer truncation or overflow | The lints on conversions; counts in 64 bits; checked additions at the limits; the end of the range of generations |
| TH-32 Supply chain | The lock file, `cargo-deny`, exact versions for the references, the checks of the manifests and of the built tree |
| TH-39 Dependence on the clock | The four crates build without the standard library, and so reach no clock |
| TH-43 A defect in carried code | The reference crate, bit for bit; the record of carried code |
| TH-48 A changed floating-point environment | `float_environment_is_default`. Its callers are the drivers of M2 |
| TH-49 The service reports a failing change as passed | Gates as scripts in the repository; actions pinned to a commit; a token that only reads; the architect reviews a change to a workflow or to a script of a gate before it reaches the main branch |

What fails closed: every constructor refuses a setting it does not accept, `tell` checks a whole batch before it changes anything, and a check inside a search that fails ends it with an error. An operator has no error. It returns a genotype, always, and one inside its space when its parents are.

An operator of gefe has nothing to tell an operator of a machine yet: M1 has no command.

## Testing and verification

| Kind | In M1 |
|---|---|
| Property-based | The rows of the Testing Strategy for `gefe-math`, `gefe-core`, `gefe-engine` and `gefe-ga`, without what belongs to permutations and to the facade. One property test for each of the twelve invariants |
| Regression | The generator against `chacha20`; `sqrt` and `ln` against `libm` on a table of special values and on generated arguments; the known optima; the pinned runs |
| Deterministic | A run twice; in a debug and in a release build; on every platform; a batch evaluated in a changed order; a run stopped after generation `n` against a run limited to `n` |
| Smoke | The example |
| Stress | The four ceilings of sizes that the plan names, each by itself, and likewise the ceiling of the number of objectives |

Reference values: the generator and the math functions have a reference crate. The known optima are properties of their problems. The pinned runs are pinned values, and say so.

Measurements: the benchmarks above, recorded with the machine. No target is measured in M1: the share of the pass that builds a report is M2. The stress runs are held against the stress allowance.

What cannot be tested: that the check of the environment fails in a changed environment ([ADR-0028](../../docs/src/adr/0028-testing-strategy.md)). Its decision is tested with given values. That a selection cannot keep a rank, and that two ranks have no `max`, are shown by examples that must not compile, each beside a twin that does. That a branch cannot be reached cannot be tested either: each such branch returns `BrokenInvariant`. Mutation testing was expected to list each with that reason, and lists none: the tool at the version of `tools/versions` makes no mutant that removes such a return (unit 11).

Mutation testing runs at the end, on the four crates, through the guard. A mutant that survives gets a test, or a written reason: the reason stands beside the mutant in the configuration of the tool, and in the page of measurements.

**The tests beside the code judge a mutant, and the joint tests do not.** The tests of a crate are to hold its code, each naming the invariant, the limit or the row that a line serves. A pinned run of `joint-tests` changes with nearly every change of the engine or of an operator, so it would catch most mutants and say of none what it broke: mutation testing would then measure the pinned runs. The development team tried the tool at the version of `tools/versions` before the unit: called for a package, it runs the tests of that package alone.

**A mutant whose tests do not end is not caught, and is not passed.** The tool ends its tests after a time limit, reports the mutant as out of time, and ends with a status that fails the gate. Each such mutant is examined. Where the code lacks a bound that it should have, it gets the bound, with a regression test. Where the code is right and only the mutant runs without end, the mutant is named in the configuration of the tool with that reason: a second kind beside the mutant that changes nothing, and listed apart from it in the page of measurements.

**What unit 11 named, and what the generator's two loops are.** The first whole run left 69 mutants that no test is asked to catch: 15 that change nothing, and 54 that only run without end. All 54 are of the generator. `below` and `normal` draw until a draw is accepted, and neither has a bound: a draw of `below` is refused with a chance below one in two, and a pair of `normal` with about one in five, so no stream reaches a bound, and a bound would be a branch that cannot be reached, in the two routines that every operator calls. With a stream that repeats or a comparison that is turned around, the draws are never accepted. The review gave each of the two loops a bound of 10,000 rounds, for the experiment alone, and under each of the 54 every test of the crate then ended and failed: the two loops are the only place where one of them runs without end. Under 13 of the 54 no test fails by itself, because what the mutant does is to draw for ever, and a test that ends cannot see that. A generator that is wrong in one of these ways does not go on with wrong numbers.

**A pattern of the configuration names the file, the column, the change and the function of its mutant, and not the line,** so that it holds where code moves above it; two name the line, where another mutant of the same shape is caught. Such a pattern would also meet a mutant of the same shape that is written later, which nobody examined. So the gate counts what the configuration leaves out, as the tool's list without the configuration less its list with it, says the number in its last line, and fails where it is not the number that is stated beside the patterns: 69 at unit 11, of 921. Whoever adds or removes a pattern changes that number in the same commit, and a reviewer sees both. The count does not say which mutants are left out. Where it fails, the gate prints the names, and the page of measurements has the list that was examined. **The gate fails where a source that the tool mutates holds the word `mutants`.** With the attribute `mutants::skip` a source tells the tool to make no mutant of a function. That takes the function out of both lists, so the count does not see it, and the attribute needs no crate: the tool reads it as text, also inside a `cfg_attr` whose condition never holds, which the compiler passes over, and also with blanks or a comment between the parts of its path. So the gate refuses the first word of the path wherever it stands, also in a comment. The sources are those that the tool names itself, where it is asked for its files without the configuration: a source that an attribute places outside the folder of its crate, or under a name that does not end in `.rs`, is among them. The gate reads them before it asks for a list of mutants. What a macro writes is not read by the tool, and so it marks nothing. **The tool also makes no mutant of a function that stands inside the call of a macro, or in a file that `include!` takes in, and neither the count nor the word sees that:** it needs no attribute. The four crates hold no `macro_rules!` and no `include!`, and the review of a unit that adds one says what it takes out of mutation testing. The configuration can also hold settings that change how a mutant is judged, and the count sees none of them: the file is among those that do not change without a review (the Handoff).

**The gate builds in a folder of its own.** The tool builds its copy of the tree, with a mutant in it, and Cargo takes that build for the build of the working copy, because the sources of the working copy are older. Unit 11 found it: after a run of `mutants`, the next gate ran the tests of the last mutant, and failed four of them. The review made it again with one mutant that builds. It does not show after every run: after a whole run whose last mutants do not build, the next gate built the crate anew. Had that mutant been one that no test catches, the gate would have passed on code that is not the code of the commit. The builds of `mutants` are therefore kept apart from those of every other gate, in a folder of their own inside `target/`. The gate empties that folder before each call of the tool, so that the first build of a call is made from nothing: a run that judges again does not find the build of the last mutant of the run before it, and a call of the gate does not find that of an earlier call. That costs the build of the four crates and of what their tests depend on, a few seconds in a run of hours. The records of a run stay where they were, in `target/mutants.out` and `target/mutants-again`. The service was not touched: each of its jobs starts without a build, and none of them runs this gate.

**A pause of the guard is kept out of the tool's time limit by judging again.** The guard holds a hot run still, and the clock of the tool goes on. The development team showed, with a sensor that read hot for 45 seconds, that a mutant which a test catches in 6 seconds is then reported as out of time. A longer limit does not answer it, because a pause has no longest length. No test of the crates reads a clock or waits for a time, so a pause makes no test pass and none fail: it can turn "caught" into "out of time", and nothing else. So the gate takes the tool's word for every mutant but those of one kind: the mutants that the tool names as out of time in a run that the guard paused.

- The gate has those judged again by the tool, in a run of their own that selects them by their exact names. The run has the arguments of the first one, and the time limit that the tool set for the first one as its least: the tool sets a limit from the tests of the packages that it mutates, and a run of few mutants would get a shorter one. Where the tool does not say the limit that it set, the gate fails.
- What that run says stands: caught, missed, or out of time in a run that the guard did not pause. A mutant that the run before built and this one does not build was judged by no test, and fails the gate.
- One that is out of time again, in a run that the guard paused again, is judged once more. The gate judges again at most three times: where a mutant is still out of time then, and the guard paused each of those runs, the gate fails and says that this mutant was not judged.
- A run that the guard did not pause is taken as the tool gives it, and so is every run on a machine without the guard.
- Where the first run missed a mutant as well, the gate fails at once and says that the others were not judged again: a missed mutant fails it in any case.
- The gate reads the lists that the tool writes of a paused run in which a mutant ran out of time, and of each run that judges again. It holds that they name as many mutants as the tool found, that a run which judges again judged every mutant that was asked for, and that the status of such a run is the one that its lists give. Where one of these does not hold, it fails.
- The tool at the version of `tools/versions` selects one kind of mutant whatever names it is given: the mutant that deletes a field from a struct expression, of which the engine's limits have three. What a run that judges again says of a mutant that was not asked for counts like the rest: more that is judged hides nothing.
- The first run's record stays where it was, and each run that judges again writes its own beside it. The records of an earlier call are removed at the start. Two calls of the gate at a time in one copy of the repository are not served: the tool keeps one record there, and the gate one folder for its builds. A call holds a lock of its own, `target/mutants.lock`, from before it removes anything to its end, and a second call is refused at once: it would remove the folder in which the first builds, and a mutant whose build fails so is named as one that does not build, which no test judges.

The guard counts a pause before it lets the run go on, and is waited for when a run ends: a run that ends as soon as it goes on has its pause in the report that the gate reads.

The same kind of mutant is not reached by the exclusions of the tool's configuration either. So a mutant that deletes a field is caught by a test. Where no test can tell one from the original, the unit stops and asks: the configuration cannot name it.

The gate fails where the workspace lacks one of the four crates, and where the tool finds no mutant. The tool only warns of a package that it does not find, and ends as if nothing were wrong.

A gate that calls the guard by itself, as `stress`, `bench` and `mutants` do, is not started through the guard, with `--ci` or without: a pause from outside is one that it cannot see. It refuses at once and says so.

## Acceptance criteria

The criteria of the milestone. The plan holds the full text of each, and it is the text that counts: a short form here drops nothing of it.

| # | Criterion | Shown by |
|---|---|---|
| 1 | Each function of `gefe-math` returns the bits of its pinned reference, on a table of special values and on generated arguments whose number the test states | `gate.py test`: the regression and property tests of `gefe-math` |
| 2 | The check of the floating-point environment passes on every platform of CI, in a debug and in a release build. Its decision is tested with given values | `gate.py test` in `push.yml`, on the three platforms |
| 3 | The generator returns the words of its pinned reference, for many keys and over long streams. Each sampling routine is tested against its definition, with bounds above 32 bits and with bounds that force a draw to be repeated | The tests of the module `rng`; the test of the generator of bounds |
| 4 | Each of the twelve invariants has a property test that names it. Invariant 8 is tested here by evaluating a batch in a changed order, and in M2 on threads | The tests traced as `INV-01` to `INV-12`; the matrix |
| 5 | Every initializer and operator of `gefe-ga` returns a genotype in its space, for generated spaces, parents and streams | The property tests of `gefe-ga` |
| 6 | Every wrong call of the protocol is refused with its typed error, and changes nothing that can be observed | One test for each variant of `ProtocolError` that a call can cause, each with the comparison of what can be observed before and after. `BrokenInvariant` is shown through the functions that build a report, with a champion that cannot be true |
| 7 | Every setting that the Core Model lists as refused is refused, with an error that names the field. Each ceiling is accepted at its value, and refused one beyond where a value beyond can be stated: where a ceiling is the range of its type, the test says so. The limits on generations, evaluations and stagnation are compared with numbers near their ceilings, in a test that runs no search of that length | One test for each row of the table of refusals; the tests of `Limits::check` and of the end of the range, beside the code |
| 8 | From pinned seeds, the engine finds the optimum of a bit-counting problem and reaches a stated target on a quadratic problem, under each of the three schemes | The known-optimum tests of `joint-tests` |
| 9 | For a fixed set of definitions, the champion and the last generation report are pinned bit for bit. They are the same on every platform of CI, in a debug and in a release build, and under the interpreter for a big-endian and for a 32-bit target | The pinned tests in `push.yml`; `gate.py miri` in `long.yml` |
| 10 | The four crates build for a target without the standard library, have no third-party dependency at run time, forbid `unsafe`, and have no build script and no procedural macro | `gate.py nostd`; `gate.py rules`, with its check of the built tree; `gate.py lint` |
| 11 | An example drives a search with `step` and writes its reports. CI compiles and runs it. It is in the package of joint tests until `gefe` exists | The test that calls the function of the example; the build of the example target in `gate.py test` |
| 12 | The first measurements are recorded: the generator, the two math functions beside the platform's, and the engine's own time for each individual and generation at three sizes of population | The page of measurements, with the output of `gate.py bench` and the machine |
| 13 | Each ceiling of a size is run by itself as a stress run, with `step`, for at least two generations after the first evaluation, on a problem whose evaluation is cheap. Each run stays within the stress allowance, and its peak of memory is recorded. Running two ceilings together is not thereby supported, and the table of limits says so | `gate.py stress` in `long.yml`, on the three platforms, which runs the program `stress` once for each ceiling; the table of limits |

What holds for every milestone, from the plan:

| # | Rule | Shown by |
|---|---|---|
| E1 | Whole, on the three platforms; a difference between them is in the table of platform differences | `push.yml` on the commit that the outcome names; the table |
| E2 | Rules | `gate.py rules`, `deny`, `nostd` |
| E3 | Tests from the design: every invariant, limit, fail-closed row and answer to a threat that M1 builds has a test that names it | The trace lines, the matrix, and the page of traced tests |
| E4 | Generators and references | The tests of the generators; the label of each expected value |
| E5 | Mutation testing | The report of `gate.py mutants` on the four crates |
| E6 | Limits | The table of limits; the tests of criterion 7; criterion 13 |
| E7 | Measurements | The page of measurements |
| E8 | Documentation | `gate.py lint` and `docs`; the changelog |
| E9 | Design and code agree | The review of each unit |
| E10 | Traceability | The matrix |
| E11 | Evidence | Each review request |
| E12 | Review | The outcome below |

Rule 13 of the plan, a check first, does not apply: M1 builds no format and no crate of the run or review layer.

## Units of work

| Unit | Content | Depends on | Criteria covered |
|---|---|---|---|
| 01 | The workspace: manifests, lints, `clippy.toml`, `deny.toml`, `.gitattributes`, `tools/` with every gate, the checks, the guard and the hook, the four crates as empty libraries, `joint-tests` with the one test of the fresh pass, and `benches` as an empty package. The page for contributors | — | 10; E2 |
| 02 | CI: the two workflows. In the reference: the minimum Rust version with its reason, and the table of platform differences | 01. It does not start before the owner has authorized the service | E1 |
| 03 | `gefe-math` | 01 | 1, 2 |
| 04 | Random streams: `Seed`, `RootKey`, `Purpose`, `Key`, `Rng`, sampling, with `Probability` and the error type of settings | 03 | 3 |
| 05 | Objectives, fitness, the order, faults, errors, the traits and helpers, individuals, the ranking with its view | 04 | 4 and 7, in part |
| 06 | The protocol: `Search`, `step`, the generation report, stop reasons | 05 | 6; 4 and 7, in part |
| 07 | `gefe-engine` | 06 | 4, 6, 7 |
| 08 | `gefe-ga` | 05 | 5; 7, in part |
| 09 | Joint tests: known optima, pinned runs, the example, the tests under the interpreter | 07, 08 | 8, 9, 11; 4, whole |
| 10 | Benchmarks, the program of the stress runs, the table of limits, the page of measurements | 09 | 12, 13; E6, E7 |
| 11 | Mutation testing on the four crates, and what it finds | 10 | E5 |

- **Who builds, and who reads.** By the owner's decision of 2026-12-15 the architect built units 01 to 07, in the place of the development team. The one who builds does not review: a second reviewer who did not build a unit read it, and the owner can review any unit ([ADR-0041](../../docs/src/adr/0041-architect-builds-the-foundation.md)). Where a line below says that the architect reviews, that reviewer is meant for a unit that the architect built. On 2026-12-22 the owner handed units 08 to 11 to the development team, as point 2 of that record provides: the team builds them, and the architect reviews each.
- Units 01, 02 and 04 change things that the architect reviews before they reach the main branch: the lists of lints and of forbidden methods, the scripts of the gates, the workflows, and the generator. Their review requests name a commit that the main branch does not hold yet. The pinned files of unit 09 are reviewed in the same way, and so is every later change to one.
- The other units change nothing under `tools/` and nothing under `.github/`, with two exceptions that are named here: unit 02 may correct a script where macOS or Windows shows it to be wrong, and unit 10 adds the jobs of `stress` to the workflow of the long gates, and with them the gate `stress` to the list of the check of the workflows, with its self-tests. Unit 01 builds every gate, with the file that names the versions. Where a later unit finds that it has to change one of them, that change is reviewed first in the same way, and the review request says so.
- A criterion that names every platform is shown on Linux when its unit is reviewed, and on the three platforms from the moment unit 02 is approved. No unit after 03 is approved before that.

## Dependencies and risks

- **Other RFCs.** None.
- **Open decisions.** None blocks M1. Question Q-47 is answered before the RFC of M2.
- **A precondition of unit 02.** The owner's authorization of hosted CI. It is asked for with the word that starts the work, as [ADR-0035](../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md) has it.
- **Third-party crates.** `proptest`, `chacha20` and `libm`, for tests only.
- **R-17, R-35: the scope is large, and no pace is known.** M1 gives the first measure of pace. The review of the plan at the end of the phase uses it.
- **R-02, R-26: the platforms differ.** All three run from unit 02 on, so a difference is met when it is made.
- **R-29: `gefe-math` carries code under a second license.** The record of carried code and `NOTICE` hold it.
- **The macOS runner has 7 GB of memory.** A ceiling of a size can come out lower than the stress allowance alone would give.
- **The ranking and its view rest on a property of lifetimes.** They were tried in a sketch of some two hundred lines with a small engine, and not in the crate. Unit 05 shows them with the examples that must not compile.
- **The API of M1 asks more typing than a plain one:** a probability is made before it is passed, and a limit returns a result. The presets and builders of M2 are where a search is written in a few lines.
- **Tools on a developer's machine.** The interpreter needs a nightly toolchain with its component. A tool that is missing is reported, and never installed with the rights of an administrator.

## Open questions

| Question | Who decides | Blocks |
|---|---|---|
| The exact versions of `proptest`, `chacha20` and `libm` | The architect, on the proposal of the unit that adds each | Nothing: the unit proposes the newest version that builds with the minimum Rust version |
| The date of the nightly toolchain for the interpreter | The architect, on the proposal of unit 01 | Nothing |
| The variables that a gate passes on to what it runs | The architect, on the proposal of unit 01, for each of the three platforms | Nothing |

## Outcome

*Written by the architect on 2026-12-29, when every unit was approved. The milestone was checked as a whole on the commit `f6e7b75` of the main branch, of 2026-12-29. The rows of the [handoff](../handoffs/001-kernel/README.md) hold the outcome of each review in full; this section is the summary that lasts.*

**The milestone is met.** Each of the thirteen criteria, and each of the twelve rules that hold for every milestone, is shown by what its row under "Acceptance criteria" names: on `f6e7b75`, or for the measurements on the commit that the evidence below names. Nothing of the scope was left out or moved. Nothing is released by it: the library that a user calls is M2.

- **Delivered:**
  - *The four crates,* each `#![no_std]`, without a third-party dependency at run time, without `unsafe`, a build script, a procedural macro or a Cargo feature. `gefe-math`: the square root and the natural logarithm in software, with the bits of their references, the check of the floating-point environment, and the record of carried code. `gefe-core`: seeds, keys, streams and sampling; objectives, fitness and the order; faults and the errors; the traits of a search, with the collector that keeps nothing; individuals and the ranking with its view; the protocol with `step`; the generation report; seven stop reasons. `gefe-engine`: the engine with its three schemes, tournament selection, the two standard variations, and the limits that a run counts. `gefe-ga`: real vectors and bit strings, with their spaces, initializers and operators.
  - *Around them:* the package of joint tests, with the known optima, eight pinned runs, the example that drives a search with `step`, and the program of the stress runs; the package of benchmarks; the gates of `tools/gate.py` with the guard for heavy runs, seven checks and their self-tests; two workflows on Linux, macOS and Windows, of 16 and of 9 jobs.
  - *Documentation:* the API documentation with its examples; the pages for contributors, of the measurements, of the limits and of the platforms; the test column of the matrix and the page of traced tests, which are generated from the trace lines; the contribution policy of the repository (decision D-11).
  - *What a run shows:* from one seed a search gives the same champion and the same reports, bit for bit, on the three platforms, in a debug and in a release build, and under the interpreter for a big-endian and for a 32-bit target.
  - *The three open questions of this RFC* were decided with their units: `proptest` 1.12.0, `chacha20` 0.10.2 and `libm` 0.2.16, for tests only; the nightly toolchain of 2026-11-21 for the interpreter; and the fixed list of variables that a gate passes on, under "Tools and gates".
- **Deviations from the approved design:** six, each with its record.
  - [ADR-0041](../../docs/src/adr/0041-architect-builds-the-foundation.md): the architect built units 01 to 07, and a second reviewer who did not build a unit read it. From 2026-12-22 the development team built units 08 to 11, as that record provides, and the architect reviewed each.
  - [ADR-0042](../../docs/src/adr/0042-reference-of-the-generator.md): the reference of the generator is the `chacha20` crate, for tests only.
  - [ADR-0043](../../docs/src/adr/0043-root-keys-and-purposes.md): a root key and a purpose are types of their own.
  - [ADR-0044](../../docs/src/adr/0044-a-search-that-ends.md): a search that has no further generation ends its run with a seventh stop reason.
  - [ADR-0045](../../docs/src/adr/0045-first-parent-of-a-variation.md): a variation is given its first parent by itself.
  - [ADR-0046](../../docs/src/adr/0046-what-starts-a-gate.md): no gate starts by the calendar alone. The long gates start with every push to the main branch.
  - *This RFC changed with its units, and those changes have no record of their own.* It is the program design, and where building or reading a unit showed a sentence of it to be wrong, unclear or not held, the sentence was corrected before the code, in a commit of its own. The history of this file has each such commit, and the row of the unit in the handoff says what the review changed. [ADR-0035](../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md) asks for an ADR where an approved design changes. The architect read these as changes of the program design, inside what the design pages and the records decide, and the owner can read one of them otherwise. The larger ones: a ranking remembers the directions that it was sorted under; a report holds the champion to the best valid candidate of the batches; the gate of the interpreter runs each test in a process of its own, in a job for each target, and leaves out the tests that the rule under "Tests, and how they are traced" names; the gates `mutants`, `stress` and `miri` hold what a reviewer had read by hand. Decisions of units 06 and 07 that were made after this RFC was accepted are named in their rows of the handoff as ones that the owner can reopen.
- **Technical debt:** nine items. None is a defect that is known in the four crates. The [roadmap](../../ROADMAP.md#rfcs) lists them while they are open. They are what asks for work, or stays as a gap that is known; every condition of a review is in the row of its unit in the handoff.

  | # | What is owed | Resolved with, or why it stays |
  |---|---|---|
  | 1 | The limit on evaluations holds for a loop that checks the first batch before it evaluates it, and nothing makes that check impossible to forget (unit 07) | M2: the drivers of the library hold the loop |
  | 2 | A report that says that the champion improved is held by four of the pinned runs, and by no test of the text that the pinned files are made of (unit 09) | M2, with the unit that adds its pinned runs |
  | 3 | The page of measurements rounds its percentages against gefe, by a point at most, and does not say so (unit 10) | M2, with its measurements |
  | 4 | The measurements are from one machine that does other work beside them, so that a figure is compared only with one that was taken beside it (unit 10) | It stays while the project has the one machine. The release review of phase 1 takes the measurements again, and compares them ([ADR-0034](../../docs/src/adr/0034-releases-and-distribution.md)) |
  | 5 | The two marks of the interpreter's jobs are sentences, and nothing fails when one is passed. The last line of the gate `miri` names neither its time nor its longest test (unit 01) | M2, before its first unit adds tests under the interpreter: on the slowest machine that was seen a job takes about an hour, and its mark is 90 minutes |
  | 6 | An example that must not compile cannot say why it does not. Its twin differs from it in one line, and a typing error in that line together with a missing mark still passes (unit 08) | It stays: the compiler of the gates does not hold such an example to a reason. A review reads the line |
  | 7 | Under 13 mutants of the generator no test fails by itself: each draws for ever, and a test that ends cannot see that. The guard in `draw` of a real space has no test, because it does not act while floats are rounded to the nearest (units 08 and 11) | It stays: a generator that is wrong in one of these ways hangs, and does not go on with wrong numbers. The 13 are among the 54 that the configuration of the tool names with that reason |
  | 8 | What the reviews derived a second way is not in the repository, and nothing makes it again: the eight pinned files from the batches themselves, the eleven mutants of `gefe-math` that give the bits of the original, the two loops with a bound (units 09 and 11) | It stays: a second derivation in the repository would be the code a second time. A pinned file that is added or changed is derived again in its review |
  | 9 | Of the gates: self-tests are skipped on macOS and on Windows, two and twenty-three on the machines of the service, and those of a link where a user can make none; a few changes of the guard's lines fail no self-test; the gates `mutants` and `bench` have run on Linux only; the tool of mutation testing makes no mutant of some things, which the count of the gate does not see; no run of CI by a pull request exists; and the further conditions of the gates in the rows of units 01 and 02 | With the next change of each gate, which a second reviewer reads; the last with the first contribution from outside |
- **Limits:** all eight have their value, and no provisional one is left. The [table of limits](../../docs/src/reference/limits.md) is the record.

  | Limit | Value | What set it |
  |---|---|---|
  | Population | 1,048,576 | Its stress run: 4.5 s and 0.55 GiB at most on the three platforms |
  | Offspring in one generation | 1,048,576 | Its stress run: 2.6 s and 0.35 GiB at most |
  | Size of a tournament | 65,536 | Its stress run: 0.4 s and 0.02 GiB at most |
  | Length of a GA genotype | 1,048,576 | Its stress run: 6.3 s and 1.61 GiB at most |
  | Number of objectives | 16 | Its stress run: under 0.1 s and 0.02 GiB at most |
  | Generations | 4,294,967,295 | The arithmetic: the range of 32 bits |
  | Evaluations | 18,446,744,073,709,551,615 | The arithmetic: the range of 64 bits |
  | Stagnation | 4,294,967,295 | The arithmetic: the range of 32 bits |

  The figures are those of the table, from the runs of the service on the commit `f88c399`. A run differs with its machine: on `f6e7b75` the run of the length took 9.1 seconds on macOS. The stress allowance is 30 minutes and 8 GiB. Each of the five values of a size held far inside it, and none was lowered. Whether a value could be higher was not asked: a ceiling is where gefe refuses, and no user has met one. Each ceiling holds alone, and a run at two ceilings is not thereby supported.
- **Targets:** M1 sets no target of speed. Its measurements are the first, and they are the baseline ([Measurements](../../docs/src/project/measurements.md), on the commit `f88c399`).
  - A 64-bit draw takes 3.643 ns and a bounded draw 5.778 ns. gefe's square root takes 5.748 ns and its logarithm 4.114 ns, about 3.7 and 2.3 times the platform's, rounded up as the page has it. The engine's own time for an individual and generation is 257.530, 283.434 and 322.215 ns at populations of 100, 1,000 and 10,000.
  - Against the figures of stage S2, none is worse by more than half, which is the line at which a first result is examined ([ADR-0032](../../docs/src/adr/0032-measurement-and-allowances.md)). The bounded draw is 46 % slower than its figure of stage S2, and was examined all the same: that figure is no baseline, and the page says why.
  - The two marks of the interpreter's jobs, 90 minutes for a job and 30 for a test, held on `f6e7b75`. The jobs took 31 and 41 minutes and their longest tests 9 and 12, with the yardstick at 565.8 and 618.1 seconds. Read the second way of "CI", at the pace of the slowest machine that was seen, that is 59 and 57 minutes for the jobs and 18 and 16 for the tests, against the limits of 180 and 60. Both marks were passed once, on 2026-12-23, by a job of 94 minutes: since 2026-12-24 the interpreter has a job for each target, and the test that was longest is shorter under it.
- **Risks that remain, and next steps:**
  - *The residual risks* are the twelve entries of the [ledger](../../docs/src/project/residual-risks.md), and M1 changes the state of none. It gives entry 2, memory that is bounded by settings and not capped, its first numbers: a run at one ceiling took 1.61 GiB at most, and a run at two ceilings is not supported. The architect found no risk that the ledger does not hold.
  - *Security.* M1 builds no reader, no file and no command, and takes nothing from a network. The three third-party crates that the packages name, and what those bring with them, are for tests only, and the checks of the supply chain pass on the commit.
  - *R-17, R-35, the pace.* The work of the milestone took fifteen days, from the owner's word on 2026-12-15 to its last change on the main branch on 2026-12-29, and 169 commits after the one that accepted this RFC. It is one point, and the plan gets no dates from it. What it taught:
    - The reviews set the pace, and not the building. A unit went through one to eight rounds. What the reviews found most often is given to a builder first now, in the handoff.
    - The gates took more rounds than any crate: eight for unit 01, and six changes after its approval, each because a later unit or a run met a gate as it was. One of the six failed the job `rules` on Windows for a day, and was corrected. M2 brings threads and time limits, which meet the interpreter and the guard, and the same is expected there.
    - The service is slow to start. A push to the main branch asks for 25 jobs, and machines for macOS are scarce: jobs were cancelled by the service without having had a machine, on the push of `f6e7b75` one of them three times, and it passed 76 minutes after the push. Few pushes, and none in a burst.
    - On the slowest machine that was seen, a job of the interpreter takes about an hour, and its mark is 90 minutes. What M2 adds under the interpreter has that room, and nothing fails when it is used up (debt 5).
    - One machine of the project does the heavy runs, beside other work, and the guard pauses a run while that machine is hot. The whole run of mutation testing took 7 h 54 min for unit 11, 6 h 26 min of it paused, and 2 h 52 min, 1 h 27 min of it paused, on `f6e7b75`.
  - *R-29, carried code.* `gefe-math` carries code under a second license. Its record, `crates/gefe-math/CARRIED.md`, and `NOTICE` hold it, and the check of the licenses passes.
  - *R-02, R-26, the platforms.* No difference between the three is known in gefe itself. Those of the tools are rows of the [table of platform differences](../../docs/src/reference/platforms.md).
  - *The minimum Rust version* was looked at, as at the end of every milestone, and stays at 1.89. Nothing of M1 needs a later one: the code builds and passes its tests with 1.89 on the three platforms. What holds the number there, the file locks of the standard library, is still ahead.
  - *Next:* question Q-47 is answered by an ADR, and then the RFC of M2 is written, with its handoff. Work on M2 starts on the owner's word.
- **Evidence:** on the commit `f6e7b75` of the main branch.
  - `python3 tools/gate.py prepush`, on the machine of the project: passed, with `fmt`, `rules`, `docs`, `lint`, `test` and `nostd`. `test` ran 686 tests and examples in a debug build and as many in a release build, and none was ignored.
  - [`push.yml`](https://github.com/nabbisen/gefe/actions/runs/52491383943): its 16 jobs passed on Linux, macOS and Windows, on a fourth attempt for want of a machine of macOS. Among them are `test`, `lint`, `rules` and the build and tests with the minimum Rust version on each of the three, and `deny`, `docs`, `fmt` and `nostd` on Linux.
  - [`long.yml`](https://github.com/nabbisen/gefe/actions/runs/52491383730): its 9 jobs passed on the first attempt. The tests with fresh seeds and the five stress runs passed on each of the three platforms. Under the interpreter, for each of the two targets, 472 tests and 118 examples of the four crates passed, and the 8 pinned runs; no pinned run was ignored. The gate names the 42 tests of the four crates that are ignored there. Of the joint tests it runs the pinned runs alone. What the interpreter leaves out runs with every push without it.
  - `python3 tools/gate.py mutants`, on the machine of the project: passed. The configuration leaves out 69 of the 921 mutants of the tool, which is the number that stands beside its patterns. Of the 852 that were tested, 618 were caught and 234 could not be built; none was missed, and none ran out of time. The run took 2 h 52 min, of which the guard had it paused for 1 h 27 min, at 97 °C at most. Afterwards the gate `test` passed in the same copy, with no source touched: the builds of the mutants were in the folder of their own.
  - `python3 tools/gate.py bench`, on the commit `f88c399`: the page of measurements. Since that commit only tests changed in the four crates, and nothing in the package of benchmarks.
  - Rules E3 and E10, by names: each of the twelve invariants, the eight limits and the eleven threats that this RFC names has a test that names it, between 1 and 151 of them, and so has each fail-closed row that M1 builds. Of the 72 requirement rows that this RFC names, 54 are named by tests, and the matrix verifies the other 18 by a static check, an inspection, a stress run, a benchmark or the documentation.
- **Reviews:** every unit is approved and on the main branch. The joint tests and mutation testing changed no code of the four crates. What the reviews found most often is listed in the handoff, under "What the reviews found so far".

  | Unit | Built by | On the main branch since | Review |
  |---|---|---|---|
  | 01 The workspace and the gates | The architect | 2026-12-16 | Approved after eight rounds of second reviewers. Six changes after the approval, each read by a second reviewer before the main branch, the last on 2026-12-29 in four rounds, and one correction of the fourth, after the job `rules` had failed on Windows |
  | 02 CI | The architect | 2026-12-16 | Approved after three rounds. One change after the approval, by ADR-0046, read in two rounds |
  | 03 `gefe-math` | The architect | 2026-12-16 | Approved after two reads |
  | 04 Random streams | The architect | 2026-12-16 | Approved after two reads and a confirmation. Two findings changed the design (ADR-0043) |
  | 05 The vocabulary of a search | The architect | 2026-12-16 | Approved after one read, whose take-up a second reviewer confirmed after the merge. One finding changed the design |
  | 06 The protocol and the report | The architect | 2026-12-19 | Approved after three reads. The second changed the design (ADR-0044) |
  | 07 `gefe-engine` | The architect | 2026-12-19 | Approved after two reads. Building it changed the design (ADR-0045) |
  | 08 `gefe-ga` | The development team | 2026-12-24 | Approved by the architect in the third round, after six corrections |
  | 09 Joint tests | The development team | 2026-12-26 | Approved by the architect in the second round, after four corrections |
  | 10 Measurements and limits | The development team | 2026-12-27 | Approved by the architect in the third round, after five corrections, and one that the architect had caused |
  | 11 Mutation testing | The development team | 2026-12-29 | Approved by the architect in one round, with no correction |

  The owner has the review requests, and can reopen any unit.
