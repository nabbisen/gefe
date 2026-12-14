# RFC 001 — Kernel

**Status.** Proposed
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

- The workspace: manifests, lints, the lists of forbidden methods and macros, the file that names the compiler of the gates, the gate scripts, the guard for heavy runs, the checks of the dependency rules, of the manifests and of the built tree, the checks of the supply chain.
- CI on the service of the repository's host, for the three supported platforms.
- `gefe-math`: square root, natural logarithm, and the check of the floating-point environment, with the record of carried code.
- `gefe-core`: seeds, keys, streams and sampling; objectives, fitness and the order; faults and errors; the traits of a search; individuals; the protocol with `step`; the generation report; stop reasons.
- `gefe-engine`: the engine with its three schemes, tournament selection, the two standard variations, the collector that keeps nothing, and the limits that a run counts.
- `gefe-ga`: real vectors and bit strings, with their spaces, initializers and operators.
- The package of joint tests with the example, and the benchmark package.
- Documentation: the API documentation, a page for contributors, a page of measurements, and in the reference the minimum Rust version with its reason, the table of limits and the table of platform differences.

Left out, with where it goes:

| Left out | Goes to |
|---|---|
| Time limits, stopping, threads, the library `gefe`, the checks on an evaluator | M2 |
| Integer vectors, permutations, arithmetic crossover | M2 |
| Files, commands, the validation vocabulary (`Gate`, `GateOutcome`, `GateReport`) | M3 |
| The non-dominated subset of a set of fitness values | M5 |
| Fuzz targets. M1 builds no reader | M3, with the first reader |
| A release | After M2 |

The contribution policy of the repository (decision D-11) is due with this milestone. It is a public policy, so the architect drafts it and the owner approves it. It is no unit of the handoff.

## Requirements and constraints

**Requirement rows.** PRN-11; CON-01, CON-02, CON-03; ARC-03, ARC-04, ARC-05; ENG-01 to ENG-12, ENG-14, ENG-15, ENG-20; GA-01, GA-02, GA-03, GA-06; GP-05, GP-07; EVL-05, EVL-07; REP-01 to REP-04, REP-09 to REP-11, REP-13 to REP-15; TEL-01, TEL-04; API-06; SAF-12, SAF-16, SAF-19, SAF-21, SAF-22, SAF-26; VER-04, VER-07 to VER-11, VER-15, VER-17, VER-19, VER-20, VER-22; QLT-02 to QLT-05, QLT-07 to QLT-11; DOC-01 to DOC-03. A row marked `M1+` in the [traceability matrix](../../docs/src/project/traceability.md) is first met here, and met again by each later milestone for what that milestone builds.

**Design pages.** The [Core Model](../../docs/src/design/core-model.md) is the design of `gefe-core` and `gefe-engine`. Its types, signatures, tables and twelve invariants are binding as they stand after the changes that this RFC declares below. [Representations](../../docs/src/design/representations.md), sections "GA" and "Numbers". The [Testing Strategy](../../docs/src/design/testing.md).

**Records.** [ADR-0002](../../docs/src/adr/0002-workspace-layout.md) (crates and the seven dependency rules), [ADR-0004](../../docs/src/adr/0004-core-abstraction.md) to [ADR-0009](../../docs/src/adr/0009-numerics.md), [ADR-0013](../../docs/src/adr/0013-ga-genotypes-and-operators.md), [ADR-0018](../../docs/src/adr/0018-dependencies-and-features.md), [ADR-0022](../../docs/src/adr/0022-limits.md), [ADR-0028](../../docs/src/adr/0028-testing-strategy.md) to [ADR-0030](../../docs/src/adr/0030-supply-chain.md), [ADR-0032](../../docs/src/adr/0032-measurement-and-allowances.md), [ADR-0033](../../docs/src/adr/0033-ci-and-gates.md), [ADR-0035](../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md), [ADR-0036](../../docs/src/adr/0036-platforms-and-rust-version.md).

**Decisions of the owner that bind it.** D-03 (the reproducibility promise), D-07 (names), D-09 (three platforms alike, and a minimum Rust version that is looked at again), D-13 (the plan).

### What this RFC adds to the design pages

The design pages leave the names of builders and helper methods to this RFC. It settles more than names at the points below. Each changes a design page and no record, and the page is brought into line in the same change.

1. **A ranked view is built in a scope, and its ranks carry its mark.** `Ranked::with` in the place of a type that "only the engine can make", and another signature of `Select::select`. The engine is in another crate than the type, so a constructor has to be public, and with an ordinary public constructor the promise of [ADR-0005](../../docs/src/adr/0005-engine-control.md) would not hold. A sketch of this form was compiled, and a selection that returns the rank of another view did not compile.
2. **`Ties` is a type of `gefe-core`**, because the order is defined there. `gefe-engine` exports it again.
3. **The name of an objective is restricted where it enters, and the number of objectives has a ceiling.** The helpers `minimize` and `maximize` name their objective `fitness`.
4. **The end of the range of generations is defined.** `stagnant` never exceeds the largest 32-bit number, and a search that has completed the generation with the largest number has no further one.
5. **What a search of a caller's own needs is public:** `Id::new`, `Individual::new`, `BatchCounts::of` and `GenerationReport::build`.
6. **A generation report is read through methods**, so that a report cannot be altered after it was built.
7. **`Rng` is neither `Clone` nor `Copy`.**
8. **The median** is the numerically smaller of the two middle values, in both directions.
9. **A real space** refuses bounds whose difference is not a finite number, and stores a bound of negative zero as positive zero. A mutation that is made from a space leaves a genotype of another length unchanged.

## Design

### Crates and modules

Each crate begins with `#![no_std]`, and names `alloc` where it needs it. None has a Cargo feature, a build script or a procedural macro. Every public item is exported from the root of its crate. The modules are private, and are named here so that the units can be cut along them.

| Crate | Depends on | Modules |
|---|---|---|
| `gefe-math` | — | `sqrt`, `ln`, `environment` |
| `gefe-core` | `gefe-math` | `rng`, `objective`, `fitness`, `fault`, `error`, `parts`, `individual`, `ranked`, `search`, `report`, `stop` |
| `gefe-engine` | `gefe-core` | `engine`, `scheme`, `tournament`, `variation`, `limits` |
| `gefe-ga` | `gefe-core` | `real`, `bits`, `crossover` |

`gefe-engine` and `gefe-ga` do not depend on each other, also not for tests or examples ([ADR-0002](../../docs/src/adr/0002-workspace-layout.md)). An example in the documentation of one of them uses plain vectors and a small operator of its own. What needs both is in `joint-tests`.

### `gefe-math`

| Item | Meaning |
|---|---|
| `pub fn sqrt(x: f64) -> f64` | The square root, in software |
| `pub fn ln(x: f64) -> f64` | The natural logarithm, in software |
| `pub fn environment_is_default() -> bool` | Whether the floating-point environment of the calling thread is the default one, as far as five computations show it |

- The two functions are ported from the `libm` crate at the exact version that the tests pin as their reference. The port has no `unsafe`, no code that is chosen by platform, and no use of a method that the list forbids.
- `environment_is_default` is built from two private functions: one computes five results from values that pass through `core::hint::black_box`, and one decides from five results. The second is what the tests exercise with given values ([ADR-0029](../../docs/src/adr/0029-code-policies.md)).
- `crates/gefe-math/CARRIED.md` is the record of carried code: for each file its origin, the version, the license and the date. Each carried file keeps its notices, and `NOTICE` names the origin.

### Random streams

`Seed`, `Key` and `Rng` are as the Core Model has them, with the generator, the derivation and each sampling routine as its three tables define them.

- The block function is private. The domain values are constants with names.
- `Rng` keeps one block. It implements neither `Clone` nor `Copy`, so that a stream cannot be used twice by accident. `Key` and `Seed` are `Copy`.
- The labels of the purposes are constants of `gefe-core`: `purpose::INITIALIZATION` = 1, `VARIATION` = 2, `DATA_SPLIT` = 3, `CALLER` = 4, `DOMAIN_POINTS` = 5, `TEST_VECTORS` = 6. M1 uses the first two, and defines all six so that no later milestone can take a label twice.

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

- **A name** is made of ASCII letters, digits and `_`, starts with a letter, and has at most 64 bytes. A name reaches every result and every summary, so it is restricted where it enters ([ADR-0029](../../docs/src/adr/0029-code-policies.md)). The helpers `minimize(f)` and `maximize(f)` name their one objective `fitness`.
- **The number of objectives** has a ceiling, because every size has a limit ([ADR-0022](../../docs/src/adr/0022-limits.md)).
- **`Fitness`** holds one value in place, and more than one in a boxed slice. A fitness of one objective needs no allocation ([ADR-0007](../../docs/src/adr/0007-fitness-and-ordering.md)). The form is private.
- **One function holds the order**, and everything that ranks calls it. Values are compared with `<` and `>`, each use with the comment that says why it is exact: a fitness holds no NaN and no negative zero. Two entries with the same identifier compare as equal. Both functions compare objective by objective as far as both fitnesses have a value. A fitness of another width than the objectives never enters a search, because `tell` refuses it, and neither function panics on one.
- **`Id`** is `pub struct Id(u64)`, with `Id::new(u64)` and `get()`. It is `Copy` and ordered.
- **`FaultCounts`** holds one 64-bit count for each kind of `Fault`, with `get(Fault) -> u64`, `total() -> u64`, and an iteration in the order in which the kinds are declared.

### Errors

```rust
#[non_exhaustive]
pub enum ConfigError {
    /// A value that has to be at least one is zero, or a list is empty.
    Empty { field: &'static str },
    /// A value is above the largest that gefe supports.
    AboveCeiling { field: &'static str, ceiling: u64 },
    /// A number is finite, and outside the range that the setting allows.
    OutOfRange { field: &'static str },
    /// A number is NaN or infinite.
    NotFinite { field: &'static str },
    /// Two settings do not fit each other.
    Conflict { field: &'static str, with: &'static str },
    /// A name is not a valid name, or occurs twice.
    Name { field: &'static str },
}

#[non_exhaustive]
pub enum ProtocolError {
    /// `tell` was called, and no batch had been asked for.
    NothingAsked,
    /// The number of evaluations is not the size of the batch.
    BatchSize { expected: u64, got: u64 },
    /// The evaluation at `index` has another number of values than there are objectives.
    FitnessWidth { index: u64, expected: u64, got: u64 },
    /// The objectives of the evaluator are not those of the search.
    Objectives,
    /// The generation with the largest number is completed. The search has no further one.
    NoFurtherGeneration,
}
```

Each implements `Display`, with a message that says what to do, and `core::error::Error`. `gefe-ga` has `SpaceError`, with the first five variants of `ConfigError` under the same names.

Which refusal gives which variant. The name of a field is the name of the setting as the API documentation shows it.

| Refused | Variant | `field` |
|---|---|---|
| An empty list of objectives | `Empty` | `objectives` |
| More objectives than the ceiling | `AboveCeiling` | `objectives` |
| A name that is empty, too long, or not a name; a name that occurs twice | `Name` | `objective.name` |
| A population, an offspring number or a tournament size of zero | `Empty` | `population`, `scheme.offspring`, `tournament.size` |
| One of them above its ceiling | `AboveCeiling` | The same |
| `elites` not below `population` | `Conflict` | `scheme.elites`, with `population` |
| For `Comma`, `offspring` below `population` | `Conflict` | `scheme.offspring`, with `population` |
| A variation that asks for no parent | `Empty` | `vary.parents` |
| A variation that asks for more parents than `population` | `Conflict` | `vary.parents`, with `population` |
| A rate that is NaN or infinite; a rate below 0 or above 1 | `NotFinite`; `OutOfRange` | `cross.rate`, and in `gefe-ga` `rate` |
| A target that is NaN or infinite | `NotFinite` | `limits.target` |
| A length of zero; a length above its ceiling | `Empty`; `AboveCeiling` | `length` |
| A bound that is NaN or infinite | `NotFinite` | `lower`, `upper` |
| A lower bound above the upper one | `Conflict` | `lower`, with `upper` |
| Bounds whose difference is not finite | `OutOfRange` | `bounds` |
| A `sigma` that is NaN or infinite; one that is not above 0 | `NotFinite`; `OutOfRange` | `sigma` |

### The parts of a search, and the ranked view

The traits `Init`, `Crossover`, `Mutate`, `Vary`, `Mapping`, `Evaluate` and `Collect`, the helpers, and the implementations for references are as the Core Model has them. Selection changes in its signature:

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

pub trait Select {
    /// Chooses one parent from the population in rank order.
    fn select<'v>(&self, ranked: &Ranked<'v>, rng: &mut Rng) -> Rank<'v>;
}
```

- The lifetime `'v` is the mark of one view. `Ranked` and `Rank` are invariant in it, and `with` gives each view a mark of its own. A `Rank<'v>` can therefore come only from the view that the selection was given. A selection cannot return the rank of another view, or one that it kept from an earlier call: such code does not compile. This is how the promise of [ADR-0005](../../docs/src/adr/0005-engine-control.md) is held without a check at run time and without `unsafe`.
- That the slice is in rank order is the duty of the search that calls `with`, and the documentation says so.
- The engine reads the position of the rank, and takes the individual with `get`. The branch for a position that does not exist cannot be reached. It takes the first individual, and a comment says why it cannot be reached.
- A selection of gefe's own or of a caller's is written as before, with one lifetime in the place of two. `Select` stays usable as `dyn`.

**Individuals.** As the Core Model has them, built by `Individual::new(id, born, parents, genotype, evaluation)`. The parents are held as a boxed slice of `Id`.

### The protocol and the generation report

`Search` and `step` are as the Core Model has them. `step` compares the objectives first, asks, evaluates in order, and tells. It makes no check evaluation, and its documentation says that the checks of the library's drivers are then the caller's.

**The end of the range.** The number of a generation has 32 bits. When the generation with the number 4,294,967,295 is completed, a search has no further one: `ask` returns an empty batch, and `tell` and `step` are refused with `NoFurtherGeneration` and change nothing. No counter wraps, in any build.

**The report** is built in one place, and read through methods:

```rust
impl GenerationReport {
    /// The report of the generation after `previous`, or of generation 0.
    pub fn build<G>(
        objectives: &Objectives,
        previous: Option<&GenerationReport>,
        batch: BatchCounts,
        population: &[Individual<G>],   // in rank order
        champion: Option<&Individual<G>>,
        champion_before: Option<&Fitness>,
    ) -> Result<GenerationReport, ProtocolError>;

    pub fn generation(&self) -> u32;
    pub fn evaluations(&self) -> u64;
    pub fn batch(&self) -> &BatchCounts;
    pub fn population(&self) -> &PopulationSummary;
    pub fn champion(&self) -> Option<&ChampionSummary>;
    pub fn improved(&self) -> bool;
    pub fn stagnant(&self) -> u32;
}

impl BatchCounts {
    pub fn of(evaluations: &[Evaluation]) -> BatchCounts;
    pub fn evaluated(&self) -> u64;
    pub fn valid(&self) -> u64;
    pub fn faults(&self) -> &FaultCounts;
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
    pub fn value(&self) -> f64;
}
```

- The fields are those of the table of the Core Model, under its names.
- `build` computes everything else from its arguments, so that a report cannot disagree with itself:
  - The number of the generation is one more than that of `previous`, and 0 without one. After the largest number, `build` is refused with `NoFurtherGeneration`, which is its only error.
  - `evaluations` is that of `previous` plus the batch. The sum stays at the largest 64-bit number where it would pass it. Under the ceilings of this RFC it stays below 2^53.
  - `improved` holds if there is a champion, and there was none before or its fitness is better than `champion_before`. An individual without a fitness is no champion, and `build` then reports none.
  - `stagnant` is 0 when `improved`, and otherwise one more than in `previous`; in a generation 0 without a champion it is 1. It stays at 4,294,967,295 where it would pass it.
- A search keeps the fitness of its champion from before the generation, which costs no allocation for one objective. Under `Ties::Newer` a newer individual of equal fitness takes the champion's place without an improvement, which is why the generation in which the champion was born does not give `stagnant`.
- `distinct` counts fitness values that differ in any objective.
- The median of an even count is the numerically smaller of the two middle values, whatever the direction of the first objective.
- A report can be copied. It cannot be changed, so the counts that add up when it is built add up for good.

**Stop reasons.** `StopReason` and `Status` as the Core Model has them. Each has `as_str()`, which gives its identifier in lower case with underscores.

### `gefe-engine`

`Engine`, `Config`, `Scheme`, `Tournament`, `Cross`, `MutateOnly` and `Limits` are as the Core Model has them.

- `Limits` gets readers for what it holds, and `check` as the Core Model has it. `Limits::evaluations` and `stagnation` take types that exclude zero, so no zero means "off". `Limits::generations` takes every 32-bit number: its ceiling is the range of the type.
- The engine ranks with `rank_order`, by a sort that does not allocate for a comparison. Because the order is total, the result does not depend on the sorting routine.
- Counts of the engine are 64 bits wide. A position in the population is a `usize`, and never enters a report.

### `gefe-ga`

```rust
impl RealSpace {
    /// The same bounds for every position.
    pub fn new(length: usize, lower: f64, upper: f64) -> Result<RealSpace, SpaceError>;
    /// Bounds for each position.
    pub fn with_bounds(bounds: Vec<(f64, f64)>) -> Result<RealSpace, SpaceError>;
    pub fn len(&self) -> NonZeroUsize;
    pub fn bounds(&self, position: usize) -> Option<(f64, f64)>;
    pub fn contains(&self, genotype: &[f64]) -> bool;
    pub fn init(&self) -> RealInit;
    pub fn gaussian(&self, rate: f64, sigma: f64) -> Result<Gaussian, SpaceError>;
    pub fn uniform_reset(&self, rate: f64) -> Result<UniformReset, SpaceError>;
}

impl BitSpace {
    pub fn new(length: usize) -> Result<BitSpace, SpaceError>;
    pub fn len(&self) -> NonZeroUsize;
    pub fn contains(&self, genotype: &[bool]) -> bool;
    pub fn init(&self) -> BitInit;
}

pub struct OnePoint;  pub struct TwoPoint;  pub struct Uniform;   // Crossover<Vec<T>> for T: Clone
impl BitFlip { pub fn new(rate: f64) -> Result<BitFlip, SpaceError>; }   // Mutate<Vec<bool>>
```

A space stores a bound of negative zero as positive zero. Two helpers of the crate are written out, and used wherever a value is brought into its bounds:

```text
within(v, lower, upper) = lower   if not (v >= lower)     -- also for a NaN
                          upper   if v > upper
                          v       otherwise
draw(lower, upper)      = within(lower + unit() * (upper - lower), lower, upper)
```

**What each part draws**, in this order. The order is part of the reproducibility promise.

| Part | Definition |
|---|---|
| `RealInit` | For each position in order: `draw(lower, upper)` with the bounds of that position |
| `BitInit` | For each position in order: `chance(0.5)` |
| `Gaussian` | For each position in order: if `chance(rate)`, the value `v` becomes `within(v + sigma * normal(), lower, upper)`. A position that is not chosen draws nothing further |
| `UniformReset` | For each position in order: if `chance(rate)`, the value becomes `draw(lower, upper)` |
| `BitFlip` | For each position in order: if `chance(rate)`, the bit is inverted |
| `OnePoint` | With length `n` of both parents: for `n` below 2, a copy of the first, and nothing is drawn. Otherwise `c = 1 + below(n - 1)`, and the child is the first `c` elements of the first parent and the rest of the second |
| `TwoPoint` | For `n` below 2, a copy of the first, and nothing is drawn. Otherwise `i = below(n + 1)` and `j = below(n + 1)`, in that order. With `lo` the smaller and `hi` the larger, the child is the first parent with the positions from `lo` up to, not including, `hi` taken from the second |
| `Uniform` | For each position in order: if `chance(0.5)`, the element of the second parent; otherwise that of the first |

- Parents of different lengths give a copy of the first, and nothing is drawn ([ADR-0013](../../docs/src/adr/0013-ga-genotypes-and-operators.md)).
- A mutation that is made from a space leaves a genotype of another length than the space unchanged, and draws nothing.
- For a parent inside its space, every result is inside it. A position that a mutation chooses is inside its bounds afterwards, whatever it held before.

### Limits

Each with its kind, what sets its value, and the value to build with. The trace name is used by the tests.

| Limit | Trace name | Kind | Set by | Provisional value |
|---|---|---|---|---|
| Population | `LIM-population` | Size | A stress run | 1,048,576 |
| Offspring in one generation | `LIM-offspring` | Size | A stress run | 1,048,576 |
| Size of a tournament | `LIM-tournament` | Size | A stress run | 65,536 |
| Length of a GA genotype | `LIM-genotype-length` | Size | A stress run | 1,048,576 |
| Number of objectives | `LIM-objectives` | Size | A stress run | 16 |
| Generations | `LIM-generations` | Amount of work | The arithmetic: the range of 32 bits. No sum is taken on it that is not checked or bounded | 4,294,967,295 |
| Evaluations | `LIM-evaluations` | Amount of work | The arithmetic: the range of 64 bits. The comparison adds the size of the next batch with a check, and an overflow counts as above the limit | 18,446,744,073,709,551,615 |
| Stagnation | `LIM-stagnation` | Amount of work | The arithmetic: the range of 32 bits | 4,294,967,295 |

For the three limits on an amount of work, the ceiling is the range of the type. No value beyond it can be stated, and the test says so. The comparison of each is tested with numbers near the ceiling, in a test that runs no search of that length: the tests beside the code set the counters of an engine, and of a report, to values near the end.

**The stress runs.** [ADR-0032](../../docs/src/adr/0032-measurement-and-allowances.md) has a stress run set one limit to its ceiling and every other setting to its default. M1 has no defaults yet, because the presets come with the library in M2. This RFC therefore names a base for the stress runs of M1: a population of 100, generational with one elite, a tournament of 2, real vectors of length 10 within -5 and 5, one-point crossover at a rate of 0.9 with Gaussian mutation, on the quadratic problem below. Each run is driven with `step`, in a release build, through generations 0, 1 and 2, so for two generations after the first evaluation. The run for the offspring uses `Plus` with the ceiling as its number of offspring. The run for the objectives uses an evaluator that returns the value of the quadratic problem for each of its objectives.

A value that does not end within the stress allowance on each of the three platforms is lowered until it does. The table of limits records the value that held, with the peak of memory on each platform, and says that a run at two ceilings together is not thereby supported.

### The workspace

```text
Cargo.toml  Cargo.lock  clippy.toml  deny.toml  .gitattributes
crates/gefe-math/  crates/gefe-core/  crates/gefe-engine/  crates/gefe-ga/
joint-tests/    not published; tests that need crates which may not depend on each other; the example
benches/        not published; the benchmark programs with their harness
tools/          toolchain, nightly, gate.py, heavy.py, checks/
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

The crates of gefe require each other by exact version, `=0.1.0-dev`, and by path. `.gitattributes` gives every text file line feeds on every platform, so that a file which a test compares is the same bytes everywhere.

**Dependencies.** None at run time. For development, as [ADR-0018](../../docs/src/adr/0018-dependencies-and-features.md) admits them: `proptest`; `rand_chacha` and `libm`, each pinned to an exact version. Each is taken without its default features, with the features that are used named one by one. The page for contributors keeps, for each of them, the exact version, the features and the tree of packages that it brings, and the unit that adds one writes that entry. `sha2` is not needed before M3.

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

What code of tests may do, and what it may not:

- Inside a test function or a test module, `clippy.toml` allows unwrapping, expecting, panicking and indexing. The other rules hold in tests as well.
- A file of an integration test, whose helpers stand outside a test function, carries one reviewed line at its top that allows the same four, with the reason.
- The benchmarks have two reviewed exemptions: the one place that reads the monotonic clock, and the one module that calls the platform's math functions for comparison.

**Not tried.** These names are from reading, and the reader of this RFC confirmed with the compiler of the gates that each lint exists. Not tried: whether a forbidden path that does not exist in a crate without the standard library is accepted by the tool, and how far the allowances for tests reach. Unit 01 tries both, and reports a rule that cannot be enforced as written. It is not dropped.

### Tools and gates

The scripts are Python, version 3.11 or later, with the standard library only. The tools of the documentation are Python already, so no new tool is asked of a contributor, and one script runs unchanged on the three platforms.

| File | What it is |
|---|---|
| `tools/toolchain` | One line: the stable version that the gates use. It starts at `1.100.1` |
| `tools/nightly` | One line: the dated nightly toolchain that the interpreter uses |
| `tools/gate.py` | Every gate, each as a subcommand that CI and a developer both call. `gate.py push` is the gate before a push: it works out the changed packages and those that depend on them, and runs the gates of the column "before a push" of [ADR-0033](../../docs/src/adr/0033-ci-and-gates.md) |
| `tools/heavy.py` | The guard for heavy runs on a developer's machine: lowest priority, at most half the cores, one at a time, after a look at the load and the temperature, pausing above 85 °C until below 70 °C, and with the duration and the peak temperature reported at the end. Where a system gives no reading, it says so and applies its other rules |
| `tools/checks/` | The checks that a gate runs, below |

The checks of `tools/checks/`:

- **The dependency rules** of [ADR-0002](../../docs/src/adr/0002-workspace-layout.md), for every edge between two packages of the workspace, of every kind: normal, build and development.
- **The manifests:** exact versions between gefe's crates; no default features of a dependency; no build script; no procedural macro; no feature beyond the one of `gefe`; every package inherits the lints of the workspace.
- **The built tree:** the packages that each of the four crates is built with, outside tests, are packages of the workspace only.
- **The lock file** is unchanged by a build.

The gates, as subcommands. Unit 01 builds all of them, so that no later unit changes a script of a gate:

| Subcommand | Runs |
|---|---|
| `fmt` | Formatting of the workspace |
| `lint` | Lints as errors; the API documentation without a warning |
| `test` | Every test, in a debug and in a release build. With `--fresh`, the property tests take fresh seeds |
| `nostd` | The four crates built for `thumbv7em-none-eabihf`, a target without the standard library |
| `msrv` | The build and the tests with the minimum Rust version |
| `rules` | The checks of `tools/checks/` |
| `deny` | Advisories, licenses, sources, bans, with `cargo-deny` and `deny.toml` |
| `docs` | The generated pages are up to date; the checks of the documentation pass; the book builds |
| `stress` | Each stress run by itself, in a release build, as a process of its own whose peak of memory the script records. Through the guard on a developer's machine |
| `miri` | The tests of the core layer under the interpreter, for `s390x-unknown-linux-gnu` (big-endian) and `i686-unknown-linux-gnu` (32 bits) |
| `latest` | The tests with the newest stable compiler that is installed. A notice, and no gate |
| `mutants` | Mutation testing of the four crates, through the guard |
| `bench` | The benchmark programs, through the guard |

- A gate reads `tools/toolchain` and runs `cargo` with that version. Run with another compiler, it says so in its first line and ends with a status that is not 0. `msrv`, `miri` and `latest` name their own toolchains.
- The peak of memory of a process is read with the standard library of Python: the resource usage of a child on Linux and macOS, with the unit of each system brought to bytes, and the process counters of the system on Windows.

**Tools that are run and not linked**, with the versions that the page for contributors lists at the start: `cargo-deny` 0.20.2, `cargo-mutants` 27.1.0, `mdbook` 0.5.4, a nightly toolchain pinned to a date for the interpreter, and Python 3.11 or later.

### CI

**What is known about the service.** CI runs on GitHub Actions. The repository is public. As the service documents it on 2026-12-15:

- Standard hosted runners are free and without a limit of minutes for a public repository. Larger runners are not free, and M1 uses none.
- A standard runner for a public repository has 4 processors and 16 GB of memory on Linux x86-64 and on Windows x86-64, and 3 processors and 7 GB of memory on macOS aarch64.
- Each job runs on a new virtual machine.

Not verified: the number of jobs that may run at the same time, the longest time of one job, how long a run waits for a macOS machine, and whether a checkout on Windows changes line endings where `.gitattributes` does not fix them. Unit 02 reports what it met.

One consequence follows at once. A stress run has to end within the stress allowance on each platform, and the macOS runner has less memory than the allowance names. In effect a ceiling of a size is bounded by 7 GB there.

**Workflows.**

| File | When | Jobs |
|---|---|---|
| `push.yml` | Every push and pull request; by hand | On each of the three platforms: `lint`, `test`, `msrv`. Once, on Linux: `fmt`, `nostd`, `rules`, `deny`, `docs` |
| `weekly.yml` | Weekly; by hand | On each of the three platforms: `stress`, and `test --fresh`. Once, on Linux: `miri`, `deny`, `latest` |

The rules of [ADR-0033](../../docs/src/adr/0033-ci-and-gates.md) hold: the token can read the repository and nothing more; no secret; actions of the host only, each pinned to a commit; a runner is named by its version and not as "latest"; tools installed at a stated version with their lock file; a cache keyed by the lock file and the toolchain; nothing is published.

A workflow contains no check of its own. Each step installs a toolchain or a tool, or calls `tools/gate.py`.

Setting CI up is the first use of a service outside the project. It needs the owner's authorization, which is asked for with the word that starts the work. Unit 02 does not start without it.

### Joint tests, and the example

`joint-tests` holds what needs more than one crate of the core layer:

- **A loop for the tests.** M1 has no driver that applies limits: the drivers are M2. The tests drive a search with a small loop of their own, which calls `Limits::check` after each report, as the Core Model describes it. That an evaluation limit below the size of the first batch is refused is a rule of the drivers, and is tested in M2.
- **The problems with a known optimum.** Bit counting: maximize the number of set bits of a bit string of length 64, whose optimum is 64. The quadratic problem: minimize the sum of squares of a real vector of length 10 within -5 and 5, with the target 0.000001. The settings and the seeds under which each scheme reaches them are found once, and then fixed in the tests.
- **The pinned runs.** At least these eight definitions, each small enough for the interpreter, with a population of at most 32 and at most 20 generations: each of the three schemes on each of the two problems; one with `Ties::Newer`; and one with an evaluator that gives a fault for a stated share of the candidates. For each, the champion and the last generation report are written as text, every float as the 16 hexadecimal digits of its bits, and compared with a file in the repository. The files are pinned values: gefe made them once, the architect reviews them, and the test labels them as pinned. The same file holds on every platform, in both builds and under the interpreter, which is the comparison across platforms.
- **The example** `step`. Its body is one function that takes a handle to write to and returns the error of a write. The example target calls it with standard output, and a test calls the same function with a buffer and reads what it wrote. It uses no macro that panics.
- **The stress runs**, as tests that are ignored unless they are asked for by name.

### Tests, and how they are traced

- **Property tests run from a fixed seed**, one for each test, so that a commit gives the same result on every run and every platform. No test keeps a file of earlier failures: a failure prints the case and the seed, and becomes a regression test. The weekly run adds a pass that is built with a configuration flag of the compiler, in which each property test takes a fresh seed and prints it with a failure. Under the interpreter, the number of cases is lowered to a stated number. The shared configuration of the property tests sets every value itself. Whether the test library can be kept from reading the environment is tried in the first unit that uses it, and reported.
- **A test names what it shows.** The line above a test, or above a group of them, is a comment of the form `// trace: ENG-09 INV-05 TH-24 LIM-population`. It lists requirement rows, threats, invariants and limits. `INV-01` to `INV-12` are the twelve invariants of the Core Model, in its order. The names of the limits are those of the table above. A fail-closed row is named by its requirement row. This is how the traceability matrix takes the names of tests, which [ADR-0035](../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md) left to this RFC: the generator of the documentation reads these lines, fills the test column of the matrix, and fails on a name that does not exist. The architect extends the generator, before the first unit with tests is reviewed.
- **Each generator has a test** that counts what it produces, as the Testing Strategy lists for numbers, for seeds, labels and bounds, and for populations.
- **Invariant 10, bounded state,** is tested with a genotype type that counts how many of its values exist. After every generation the count is at most what the configuration allows: the population, one batch and the champion.
- **A refused call changes nothing.** For each refusal of the protocol, a test compares what can be observed before and after: the population, the champion, the number of the generation, the next batch, and what the collector was offered.

### Benchmarks

`benches` has one small harness: it runs a workload a fixed number of times after a warm-up, and reports the median and the spread, as a table and as one line of JSON. The workloads of M1: the generator, for 64-bit draws and for bounded draws; `sqrt` and `ln` beside the platform's functions; and the engine's own time for each individual and generation with an evaluator that costs nothing, at populations of 100, 1,000 and 10,000.

Stage S2 measured the generator and the square root already. The first results are compared with those, and a first result that is worse by more than half is examined before the milestone is accepted ([ADR-0032](../../docs/src/adr/0032-measurement-and-allowances.md)).

## Alternatives

| Question | Chosen | Not chosen, and why |
|---|---|---|
| How a ranked view is made | In a scope, with a mark that its ranks carry | A sealed type of the engine: a search of a caller's own could use no `Select`. An ordinary public constructor: a selection could return the rank of another view, the engine would need a check at run time, and `ask` has no error to give |
| The report | Built in one place, read through methods | Public fields: a report could be altered after it was built, and its counts would no longer add up |
| The end of the range of generations | `stagnant` stays at the largest number; no further generation | A ceiling one below the range: `Limits::generations` would need an error for one value. Leaving it open: a counter would wrap in a release build |
| The language of the gate scripts | Python, standard library only | Shell: it does not run unchanged on Windows. A tool written in Rust inside the workspace: no second language, but it has to read manifests and the output of `cargo`, for which the standard library of Rust has no reader, so it would bring a dependency or a parser of its own into the lock file |
| How a test names its requirement | A comment beside the test | A list in a separate file: it goes stale silently. A name in the function's name: one test often shows several rows |
| Seeds of property tests | Fixed, with a fresh pass weekly | Fresh at every run: a commit could pass once and fail the next time, and a gate would stop meaning one thing |
| Bringing a mutated value back into its bounds | The nearer bound | Drawing again: the number of draws would have no bound. Reflecting: a second rule to specify and test, for no gain that was measured. That values gather on a bound is known, and the guide says so |
| `publish = false` | In every package | Left open: one mistaken command would publish a crate, which cannot be undone |

## Compatibility

Nothing exists yet, so nothing changes for a user. What this milestone fixes for later ones: the generator, the derivation, each sampling routine and the order in which each operator draws. A change to any of them changes results, and is announced as such. The minimum Rust version is 1.89.

## Security and operation

| Threat | Answer that M1 builds |
|---|---|
| TH-23 An ambient or unsound random generator | One explicit generator, held to its reference. No global, no thread-local, no seed from the clock |
| TH-24 A NaN fitness breaks an ordering | `Fitness::new` refuses what is not finite. One total order |
| TH-26 Memory that a limit per candidate does not prevent | Ceilings of population, offspring, genotype length and objectives, refused when built |
| TH-29 A panic in code that a user supplies | `step` lets it pass. Nothing is caught and turned into a fault |
| TH-30 Determinism lost without notice | Math in software; the pinned runs on every platform and in both builds |
| TH-31 Integer truncation or overflow | The lints on conversions; counts in 64 bits; checked additions at the limits; the end of the range of generations |
| TH-32 Supply chain | The lock file, `cargo-deny`, exact versions for the references, the checks of the manifests and of the built tree |
| TH-39 Dependence on the clock | The four crates build without the standard library, and so reach no clock |
| TH-43 A defect in carried code | The reference crate, bit for bit; the record of carried code |
| TH-48 A changed floating-point environment | `environment_is_default`. Its callers are the drivers of M2 |
| TH-49 The service reports a failing change as passed | Gates as scripts in the repository; actions pinned to a commit; a token that only reads; the architect reviews a change to a workflow or to a script of a gate before it reaches the main branch |

What fails closed: every constructor refuses a setting it does not accept, and `tell` checks a whole batch before it changes anything. An operator has no error. It returns a valid genotype, always.

An operator of gefe has nothing to tell an operator of a machine yet: M1 has no command.

## Testing and verification

| Kind | In M1 |
|---|---|
| Property-based | The rows of the Testing Strategy for `gefe-math`, `gefe-core`, `gefe-engine` and `gefe-ga`, without what belongs to permutations and to the facade. One property test for each of the twelve invariants |
| Regression | The generator against `rand_chacha`; `sqrt` and `ln` against `libm` on a table of special values and on generated arguments; the known optima; the pinned runs |
| Deterministic | A run twice; in a debug and in a release build; on every platform; a batch evaluated in a changed order; a run stopped after generation `n` against a run limited to `n` |
| Smoke | The example |
| Stress | The four ceilings of sizes that the plan names, each by itself, and likewise the ceiling of the number of objectives |

Reference values: the generator and the math functions have a reference crate. The known optima are properties of their problems. The pinned runs are pinned values, and say so.

Measurements: the benchmarks above, recorded with the machine. No target is measured in M1: the share of the pass that builds a report is M2. The stress runs are held against the stress allowance.

What cannot be tested: that the check of the environment fails in a changed environment ([ADR-0028](../../docs/src/adr/0028-testing-strategy.md)). Its decision is tested with given values. That a selection cannot return the rank of another view is shown by an example in the documentation that must not compile.

Mutation testing runs at the end, on the four crates, through the guard. A mutant that survives gets a test, or a written reason.

## Acceptance criteria

The criteria of the milestone. The plan holds the full text of each, and it is the text that counts: a short form here drops nothing of it.

| # | Criterion | Shown by |
|---|---|---|
| 1 | Each function of `gefe-math` returns the bits of its pinned reference, on a table of special values and on generated arguments whose number the test states | `gate.py test`: the regression and property tests of `gefe-math` |
| 2 | The check of the floating-point environment passes on every platform of CI, in a debug and in a release build. Its decision is tested with given values | `gate.py test` in `push.yml`, on the three platforms |
| 3 | The generator returns the words of its pinned reference, for many keys and over long streams. Each sampling routine is tested against its definition, with bounds above 32 bits and with bounds that force a draw to be repeated | The tests of the module `rng`; the test of the generator of bounds |
| 4 | Each of the twelve invariants has a property test that names it. Invariant 8 is tested here by evaluating a batch in a changed order, and in M2 on threads | The tests traced as `INV-01` to `INV-12`; the matrix |
| 5 | Every initializer and operator of `gefe-ga` returns a genotype in its space, for generated spaces, parents and streams | The property tests of `gefe-ga` |
| 6 | Every wrong call of the protocol is refused with its typed error, and changes nothing that can be observed | One test for each variant of `ProtocolError`, each with the comparison of what can be observed before and after |
| 7 | Every setting that the Core Model lists as refused is refused, with an error that names the field. Each ceiling is accepted at its value, and refused one beyond where a value beyond can be stated: where a ceiling is the range of its type, the test says so. The limits on generations, evaluations and stagnation are compared with numbers near their ceilings, in a test that runs no search of that length | One test for each row of the table of refusals; the tests of `Limits::check` and of the end of the range, beside the code |
| 8 | From pinned seeds, the engine finds the optimum of a bit-counting problem and reaches a stated target on a quadratic problem, under each of the three schemes | The known-optimum tests of `joint-tests` |
| 9 | For a fixed set of definitions, the champion and the last generation report are pinned bit for bit. They are the same on every platform of CI, in a debug and in a release build, and under the interpreter for a big-endian and for a 32-bit target | The pinned tests in `push.yml`; `gate.py miri` in `weekly.yml` |
| 10 | The four crates build for a target without the standard library, have no third-party dependency at run time, forbid `unsafe`, and have no build script and no procedural macro | `gate.py nostd`; `gate.py rules`, with its check of the built tree; `gate.py lint` |
| 11 | An example drives a search with `step` and writes its reports. CI compiles and runs it. It is in the package of joint tests until `gefe` exists | The test that calls the function of the example; the build of the example target in `gate.py test` |
| 12 | The first measurements are recorded: the generator, the two math functions beside the platform's, and the engine's own time for each individual and generation at three sizes of population | The page of measurements, with the output of `gate.py bench` and the machine |
| 13 | Each ceiling of a size is run by itself as a stress run, with `step`, for at least two generations after the first evaluation, on a problem whose evaluation is cheap. Each run stays within the stress allowance, and its peak of memory is recorded. Running two ceilings together is not thereby supported, and the table of limits says so | `gate.py stress` in `weekly.yml`, on the three platforms; the table of limits |

What holds for every milestone, from the plan:

| # | Rule | Shown by |
|---|---|---|
| E1 | Whole, on the three platforms; a difference between them is in the table of platform differences | `push.yml` on the commit that the outcome names; the table |
| E2 | Rules | `gate.py rules`, `deny`, `nostd` |
| E3 | Tests from the design: every invariant, limit, fail-closed row and answer to a threat that M1 builds has a test that names it | The trace lines, and the matrix |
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
| 01 | The workspace: manifests, lints, `clippy.toml`, `deny.toml`, `.gitattributes`, `tools/` with every gate and the guard, the four crates as empty libraries, `joint-tests` and `benches` as empty packages. The page for contributors | — | 10; E2 |
| 02 | CI: the two workflows. In the reference: the minimum Rust version with its reason, and the table of platform differences | 01. It does not start before the owner has authorized the service | E1 |
| 03 | `gefe-math` | 01 | 1, 2 |
| 04 | Random streams: `Seed`, `Key`, `Rng`, sampling | 03 | 3 |
| 05 | Objectives, fitness, the order, faults, errors, the traits and helpers, individuals, the ranked view | 04 | 4 and 7, in part |
| 06 | The protocol: `Search`, `step`, the generation report, stop reasons | 05 | 6; 4, in part |
| 07 | `gefe-engine` | 06 | 4, 6, 7 |
| 08 | `gefe-ga` | 05 | 5; 7, in part |
| 09 | Joint tests: known optima, pinned runs, the example, the tests under the interpreter | 07, 08 | 8, 9, 11 |
| 10 | Benchmarks, stress runs, the table of limits, the page of measurements | 09 | 12, 13; E6, E7 |
| 11 | Mutation testing on the four crates, and what it finds | 10 | E5 |

- Units 01, 02 and 04 change things that the architect reviews before they reach the main branch: the lists of lints and of forbidden methods, the scripts of the gates, the workflows, and the generator. Their review requests name a commit that the main branch does not hold yet.
- The other units change nothing under `tools/` and nothing under `.github/`: unit 01 builds every gate, with the two files that name the toolchains. Where a later unit finds that it has to change one of them, that change is reviewed first in the same way, and the review request says so.
- A criterion that names every platform is shown on Linux when its unit is reviewed, and on the three platforms from the moment unit 02 is approved. No unit after 03 is approved before that.

## Dependencies and risks

- **Other RFCs.** None.
- **Open decisions.** None blocks M1. Question Q-47 is answered before the RFC of M2.
- **A precondition of unit 02.** The owner's authorization of hosted CI. It is asked for with the word that starts the work, as [ADR-0035](../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md) has it.
- **Third-party crates.** `proptest`, `rand_chacha` and `libm`, for tests only.
- **R-17, R-35: the scope is large, and no pace is known.** M1 gives the first measure of pace. The review of the plan at the end of the phase uses it.
- **R-02, R-26: the platforms differ.** All three run from unit 02 on, so a difference is met when it is made.
- **R-29: `gefe-math` carries code under a second license.** The record of carried code and `NOTICE` hold it.
- **The macOS runner has 7 GB of memory.** A ceiling of a size can come out lower than the stress allowance alone would give.
- **The ranked view rests on a property of lifetimes.** It was tried in a sketch of forty lines, and not in the crate. Unit 05 shows it with an example that must not compile.
- **Tools on a developer's machine.** The interpreter needs a nightly toolchain with its component. A tool that is missing is reported, and never installed with the rights of an administrator.

## Open questions

| Question | Who decides | Blocks |
|---|---|---|
| The exact versions of `proptest`, `rand_chacha` and `libm` | The architect, on the proposal of the unit that adds each | Nothing: the unit proposes the newest version that builds with the minimum Rust version |
| The date of the nightly toolchain for the interpreter | The architect, on the proposal of unit 01 | Nothing |

## Outcome

Written by the architect when the milestone ends.

- **Delivered:**
- **Deviations from the approved design:**
- **Technical debt:**
- **Limits:**
- **Targets:**
- **Risks that remain, and next steps:**
- **Evidence:**
- **Reviews:**
