# RFC 002 — Library

**Status.** Accepted on 2026-12-30, as [ADR-0035](../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md) has it: the owner decided the five points that were the owner's, the development team read it twice and confirmed that nothing stops a unit, and no open question blocks one. Work on its units starts on the owner's word, which the owner gave on 2026-12-31.
**Tracks.** Milestone M2, Library, of the [implementation plan](../../docs/src/project/implementation-plan.md#m2-library): the second and last milestone of phase 1, GA from Rust.
**Touches.** The new crate `gefe`; the crates `gefe-core`, `gefe-engine` and `gefe-ga`; the packages of joint tests and of benchmarks; the checks and four gates; the README, the guide and the reference.

## Summary

M2 builds the library that users depend on. A search over one of four GA genotypes is written in a few lines, with a closure as its fitness function, and is run to a stop: bounded in generations and in time, on one thread or several, and stoppable from outside.

The two drivers check the evaluator in every run, by the answers that a caller states and by evaluating a small sample of candidates a second time. The outcome of a run says how it was checked.

Afterwards, phase 1 has the code that its release needs. The release itself, 0.1.0, is no part of this milestone: its review and the policy for reporting vulnerabilities follow, and it is made on the owner's authorization.

## Motivation

M1 built the kernel, and its API asks for more typing than a user should need: a search is driven by hand with `step`, and nothing stops a run from outside or bounds it in time. M2 is where a user meets gefe.

It is also where the owner's decision D-08 is built: a mistake in what a fitness function of the user's own returns is caught inside the process, as far as gefe can see it, from the first release.

The roadmap entry is phase 1, milestone M2.

## Scope

Included:

- `gefe`: the two drivers `run` and `run_parallel`, with run options, the stop handle, stated answers, the outcome with its history, and the error of a run; the evaluator that holds a GA genotype against its space; the builder `Ga` with a preset for each genotype; the prelude.
- `gefe-core` and `gefe-engine`: the three changes of [ADR-0047](../../docs/src/adr/0047-the-check-sample.md): a search names its seed, a seventh purpose, and an evaluator in front of another names the fault that it gives by itself.
- `gefe-ga`: integer vectors and permutations, with their spaces, initializers and operators; the arithmetic crossover; a Gaussian mutation whose width follows the bounds of each position, which the plan's first set does not name and the preset needs; a trait for spaces and one for the parts that a space makes; the bounds of a space written as a range, also for the real vectors of M1.
- Examples: one for each genotype, one with a mapping from a permutation to a domain type, and the one that drives the protocol by hand, which moves here from the package of joint tests.
- Joint tests for the new genotypes and for the drivers on threads; benchmarks and stress runs for what the milestone adds.
- The checks and the gates, for the new crate and for what the outcome of M1 left owing: under "Tools and gates".
- Documentation: the Quick Start of the README, the first five pages of the guide, the API documentation of `gefe`, and the reference for the limits that the milestone adds.

Left out, with where it goes:

| Left out | Goes to |
|---|---|
| Result files, summaries, the result digest, the commands | M3 |
| The bundled problems. The examples and the joint tests have problems of their own, which are no part of the library's API | M3, as the plan's first sets have it |
| A third form of a stated answer, which states a fault. [ADR-0037](../../docs/src/adr/0037-evaluator-checks-and-isolation.md) defines two forms | A later RFC, if a need shows |
| A run that goes on from a search which has completed a generation. A driver refuses such a search | Checkpoint and resume, which the design defers. A caller goes on by hand, with `step` |
| An observer and another initializer on the builder. A caller who needs one takes what `start` returns, or the parts of the kernel | A later RFC, if a need shows |
| A pool of threads that lives as long as a run. The threads of a batch are started for that batch | A later change inside the driver, if the measurement of criterion 15 asks for it. It changes no result |
| Memory use as a run metric | Deferred by [ADR-0016](../../docs/src/adr/0016-observation-and-telemetry.md) |
| The Cargo feature `artifact` of the library | M3, with the crate that it names |
| The release 0.1.0, its review, and the policy for reporting vulnerabilities | After the milestone: the release procedure of [ADR-0034](../../docs/src/adr/0034-releases-and-distribution.md), on the owner's authorization |

## Requirements and constraints

**Requirement rows.** ARC-11; ENG-16, ENG-17; GA-04, GA-05; EVL-10, EVL-11; REP-06, REP-12; TEL-02, for time: memory is deferred by ADR-0016; TEL-03; TEL-08; API-01, API-04; SAF-25. Four rows that the matrix marks `M2+` are first met here, for what this milestone builds: API-02 and API-05; JOB-02, by the time limit and the stop of a run, on which a job rests later; and SAF-05, by a genotype that is held against its space before it is evaluated. The rows that the [traceability matrix](../../docs/src/project/traceability.md) marks `M1+` are met again for what this milestone builds.

**Design pages.** [Execution](../../docs/src/design/execution.md), section "Drivers", is the design of the two drivers. The [Core Model](../../docs/src/design/core-model.md), as it stands after ADR-0047. [Representations](../../docs/src/design/representations.md), section "GA". The [Safety Design](../../docs/src/design/safety.md) and the [Threat Model](../../docs/src/design/threat-model.md), for threads, panics and the floating-point environment. The [Testing Strategy](../../docs/src/design/testing.md).

**Records.** [ADR-0002](../../docs/src/adr/0002-workspace-layout.md), [ADR-0004](../../docs/src/adr/0004-core-abstraction.md), [ADR-0005](../../docs/src/adr/0005-engine-control.md), [ADR-0006](../../docs/src/adr/0006-random-numbers.md), [ADR-0008](../../docs/src/adr/0008-faults-and-errors.md), [ADR-0013](../../docs/src/adr/0013-ga-genotypes-and-operators.md), [ADR-0015](../../docs/src/adr/0015-parallel-evaluation.md), [ADR-0016](../../docs/src/adr/0016-observation-and-telemetry.md), [ADR-0019](../../docs/src/adr/0019-entry-points-and-jobs.md), [ADR-0022](../../docs/src/adr/0022-limits.md), [ADR-0028](../../docs/src/adr/0028-testing-strategy.md), [ADR-0029](../../docs/src/adr/0029-code-policies.md), [ADR-0032](../../docs/src/adr/0032-measurement-and-allowances.md), [ADR-0033](../../docs/src/adr/0033-ci-and-gates.md), [ADR-0035](../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md), [ADR-0036](../../docs/src/adr/0036-platforms-and-rust-version.md), [ADR-0037](../../docs/src/adr/0037-evaluator-checks-and-isolation.md), [ADR-0044](../../docs/src/adr/0044-a-search-that-ends.md), [ADR-0046](../../docs/src/adr/0046-what-starts-a-gate.md) and [ADR-0047](../../docs/src/adr/0047-the-check-sample.md).

**Decisions of the owner that bind it.** D-03 (the reproducibility promise), D-06 (no threads in the core layer), D-07 (names), D-08 (the checks on a user's own code), D-09 (three platforms alike), D-13 (the plan).

### What this RFC adds to the design pages

Each point is something that the design left to this RFC, or that the design does not say, or a place where this RFC is more exact than a page. The pages were brought into line in the change that accepted this RFC, and not before: a proposed RFC decides nothing.

| # | Addition | Page |
|---|---|---|
| A1 | The two drivers take the stated answers as an argument of their own, a slice of `StatedAnswer`, and ask that a genotype is `Clone` and `Debug` | Execution, "Drivers" |
| A2 | The fixed number of the second check is 8, as a provisional value | Execution; the table of limits |
| A3 | A driver refuses a search that has completed a generation. For a batch that is empty where one is due, it passes on a broken invariant of the search, and otherwise names the empty batch | Execution, "The loop", steps 1 and 4 |
| A4 | The order of step 1: the check of the floating-point environment comes before the search is first asked, because asking draws. Objectives that differ are an error of the protocol, as `step` has it, where the page said "configuration errors" | Execution, "The loop", step 1 |
| A5 | Who evaluates the sample on threads, how many workers a batch starts, and what holds when two things end a batch at once. In `run` too the candidates of the sample are evaluated first, where the page said "in order". In a run on threads the stated answers are evaluated on a thread that is started as a worker is | Execution, "The loop", steps 5 to 7 |
| A6 | The outcome also carries the seed of the run, its fault counts and the elapsed time, and the history the elapsed time at each report that it keeps. The times are no part of what two runs are compared by | Execution, "The outcome" |
| A7 | The error of a run holds the candidate that it is about. Two system faults of the run layer have a name: a thread that the system refuses, and a floating-point environment that the check sees as changed. A batch that is empty where one is due, a batch of another size than was announced, and a fitness of a stated answer with another number of values than the objectives are errors of a run with names of their own | Execution; Core Model, "Faults and errors" |
| A8 | `fault_in_front` keeps its name. Fault counts can be added, and their value of zero is public. `Debug` of an error shows its message | Core Model |
| A9 | The traits `Space` and `SpacePart` of `gefe-ga`; the genotype `Permutation` over `usize`; the Gaussian mutation by a share of the bounds; the bounds of a space written as a range | Representations, "GA" |
| A10 | The definition of each operator that the milestone adds, to the draw | Representations, "GA" |
| A11 | A ceiling for the number of stated answers | Execution; the table of limits |
| A12 | A genotype outside its space shows in the report of the generation that made it, which for an operator is generation 1 at the earliest. Representations said "the first generation report" | Representations, "GA" |

## Design

### Crates and modules

`gefe` is the first crate of the run layer, and the first that uses the standard library. It depends on `gefe-math`, `gefe-core`, `gefe-engine` and `gefe-ga`, each by exact version and by path, and on nothing else at run time. It forbids `unsafe`, and has no build script and no procedural macro. It has no Cargo feature in this milestone.

| Module of `gefe` | Holds |
|---|---|
| `options` | `RunOptions`, `Stop`, and the ceilings |
| `answers` | `StatedAnswer` |
| `outcome` | `Outcome`, `History` |
| `error` | `RunError`, `BuildError`, `GaError` |
| `space` | `InSpace` |
| `run` | The two drivers, and the loop that both share. Below it: a batch in sequence, a batch on threads, the two checks, and the clock |
| `ga` | `Ga`, `GaSpace`, `Variation`, `Parts`, `Whole`, `Started`, `FinishedRun`, `Unbound` |
| `prelude` | Listed below |

The modules follow the layout of the kernel: `foo.rs` beside `foo/`, tests apart.

**The facade exports the items of the crates below it** under the names that they have there, so that a program names one crate (ARC-11). It is the one crate that exports an item of another, and it adds no second name for any.

**The prelude** is what the programs of the guide need, and no more: `Ga`, `FinishedRun`, `Unbound`; `RealSpace`, `BitSpace`, `IntSpace`, `PermutationSpace`, `Permutation`; `minimize`, `maximize`, `Mapped`; `Seed`, `Probability`, `Scheme`, `Ties`; `Stop`, `StatedAnswer`; `run`, `run_parallel`, `RunOptions`, `Limits`, `Outcome`, `RunError`, `GaError`; the traits `Search`, `Evaluate`, `Mapping`, `Space`; `Evaluation`, `Fault`, `Fitness`, `GenerationReport`, `StopReason`, `Status`.

### Changes of the kernel

They are those of [ADR-0047](../../docs/src/adr/0047-the-check-sample.md), and two things of `gefe-core` that the reading of the development team found: fault counts that can be added, and what `Debug` shows of an error. Nothing else of the API of `gefe-core` and `gefe-engine` changes. One thing of `gefe-ga` that M1 built changes its form, how a space takes its bounds: see "`gefe-ga`: two genotypes more". The plan's table of crates by milestone names `gefe-ga` alone as extended by M2: these two crates are added by that record, which the plan asked for before this RFC.

- `Search::seed(&self) -> Seed`, without a provided form. `Engine` keeps the seed that it was built with. Every search of the repository's tests and joint tests gets the method.
- `Purpose::CheckSample`, with the label 7. The known answers of the generator get its first draw, as they have that of each of the six before it: the label is part of the reproducibility promise, and the known answers are that promise in numbers.
- `Evaluate::fault_in_front(&self, candidate: &T) -> Option<Fault>`, provided as `None`. `Mapped` returns the fault of its mapping, and where the mapping has a phenotype, what the evaluator behind returns for it. The forms of `Evaluate` for a reference and for a box pass the call on.
- **The trait says it, and not only the method.** The documentation of `Evaluate` says in its first lines that an evaluator which stands in front of another passes `fault_in_front` on, and what follows where one does not: the sample can fall on a candidate for which the evaluator behind is not reached, so the second check sees less than it says. No report changes by it, of an outcome only the count of check evaluations can, and no error is raised that would not be one. This is why the method is provided: an evaluator that stands in front of nothing, which is nearly every one, writes nothing, and what is forgotten weakens a check and makes no result wrong.
- **Fault counts can be added** (A8). The value with every count at zero becomes public, under the name `FaultCounts::zero()`: M1 has it inside the crate as `none()`, which would stand beside a method that returns `None` for something else. `FaultCounts::checked_add(&self, other: &FaultCounts) -> Option<FaultCounts>` is new: the counts of both, or `None` where their total would pass 64 bits. So the total of a value that the public API made always fits, and `total()` cannot overflow, whatever was added. A report has the fault counts of its own batch, and a running total of the evaluations alone, so no code outside `gefe-core` could state the faults of a run, which the outcome does. A running total in the report would change the text that a pinned file is made of. The type says today that its counts are those of one batch, and that nothing but the check of a batch makes them: those sentences change with it. A driver adds the counts of every report, also where the history keeps fewer. A total beyond 64 bits is more faults than a run can have evaluations: a driver that meets `None` returns `RunError::Protocol` with a broken invariant, and this is the one branch of the driver that no test of `gefe` reaches through a run.
- **What `Debug` shows of an error** (A8). For `ConfigError` and `ProtocolError`, and for `SpaceError` of `gefe-ga`, `Debug` is written by hand, in the form that "The errors" gives for the errors of `gefe`, and for the reason that stands there. Unit 03 and unit 04 make the change, each for its crate.
- **`Search::tell` says what a driver does with an empty batch.** Its documentation gets one sentence: a driver of the library tells an empty list to a search that gave an empty batch where one was due, to learn whether the search is broken. The author of a search of their own reads there of a call that they would otherwise not expect.
- **The name stays** (A8). It was looked at again beside `early_fault`, `refuses` and `fault_before`. Each of those reads as something that an evaluator does for its own candidates, which is the misreading that the record warns of. "In front" says where the evaluator stands, and the glossary has the term.
- No pinned run changes: no stream of a search is drawn from another key than before. The unit that makes these changes shows it by the pinned files, which it does not touch.
- The purposes are part of how keys are derived, so the change of `Purpose` is reviewed before it reaches the main branch ([ADR-0029](../../docs/src/adr/0029-code-policies.md)).

### `gefe-ga`: two genotypes more

**Two traits.**

```rust
/// A search space: what the genotypes of a problem look like.
pub trait Space {
    type Genotype;
    /// Whether the genotype belongs to the space.
    fn contains(&self, genotype: &Self::Genotype) -> bool;
}

/// A part of a search that may have been made from a space.
pub trait SpacePart<S> {
    /// The space that this part was made from. `None` for a part that needs
    /// no space, such as one-point crossover.
    fn made_from(&self) -> Option<&S>;
}
```

The four spaces implement `Space`, and every initializer, crossover and mutation of `gefe-ga` implements `SpacePart` for the space of its genotype. A part that a space makes also has the method `space()`, as the parts of M1 have it. `OrderCrossover` is made from no space, like one-point crossover.

**What is refused,** in the order in which a row names it, each with the variant and the field that `RealSpace` and `BitSpace` use for the same refusal: `Zero` and `AboveCeiling` for a length, `Conflict` for a lower bound above the upper one, `TooWide` with the position for bounds of integers that hold too many values, `Zero` for a `max_step` of zero, `NotFinite` and `OutOfRange` for a `share`, each with the field named as the argument. One variant is new: `NotAPermutation { position }`.

**What is drawn.** In the tables below, `index(n)` is one call of `Rng::index` and `below(n)` one call of `Rng::below`; each can draw more than once, as the kernel defines it. `chance(p)` is one call of `Rng::chance`. A part is given a genotype of the length of its space: for another length it changes nothing and draws nothing, as the parts of M1 do. The order and the number of calls are part of the reproducibility promise from the first release on, and the documentation of each item states them.

**Bounds are written as a range.** `IntSpace::new(length, bounds)` takes an inclusive range, as in `IntSpace::new(8, -50..=50)`, and `IntSpace::with_bounds` takes a `Vec` of them, one for each position. Three whole numbers in a row would compile in every order: `IntSpace::new(1, 10, 100)`, meant as 100 values between 1 and 10, would be a space of length 1, and nothing would say so. `RealSpace::new` and `RealSpace::with_bounds` of M1 take the same form, as in `RealSpace::new(10, -5.0..=5.0)`: two spaces of one crate are not written in two ways, and a range reads as what it is. What a space refuses, what it draws and every pinned run stay as they are. An end that is no finite number is refused first, as before, and then a range that is empty, with the refusal `Conflict` that M1 has for a lower bound above the upper one: a range whose start is above its end, and one that was iterated to its end, whose ends say nothing. The errors name `lower` and `upper` as M1 does, since they say which end is meant. Unit 04 changes the calls of M1 with it.

The argument is `impl Bounds<i64>`, or `impl Bounds<f64>`: a sealed trait of `gefe-ga`, which `core::ops::RangeInclusive` implements, and nothing else in this milestone. A range that is open at an end, or that leaves its end out, does not compile, and the trait carries a message for that case which says how bounds are written. The trait is there for the long run. The language has a second family of range types, stable since Rust 1.95, and range syntax is planned to make those in a later edition: a signature that named the type of today would refuse the same text then. With a trait of its own, gefe adds the other type when its minimum Rust version allows, and no caller changes a line. The implementation takes the two ends out of the range by value: the ends of a range that was iterated over are not specified otherwise.

A space gives the bounds of a position back as M1 does, as the pair of the lower and the upper one. A returned pair cannot be taken for anything else, and no range type of the language is fixed in a return value.

**Integer vectors.** The genotype is `Vec<i64>`. With `lower` and `upper` the bounds of a position, `count` is the number of values within them.

| Item | Definition |
|---|---|
| `IntSpace::new(length, lower..=upper)`, `IntSpace::with_bounds(bounds)` | Refused: a length of zero or above `MAX_GENOTYPE_LENGTH`; a lower bound above the upper one; bounds whose `count` does not fit in 64 bits, which is the one pair of the smallest and the largest `i64` |
| `contains` | The declared length, and every value within its bounds |
| `initializer()`, an `IntInit` | For each position in order: the value `lower + below(count)` |
| `reset(per_position)`, an `IntReset` | For each position in order: `chance(per_position)`, and where it holds, the value `lower + below(count)` |
| `step(per_position, max_step)`, an `IntStep`. `max_step` is a `u64`, and zero is refused | For each position in order: `chance(per_position)`. Where it holds, a value outside its bounds is first set to the nearer bound. Then, with `v` the value, `lo` the larger of `lower` and `v - max_step`, `hi` the smaller of `upper` and `v + max_step`, and `m = hi - lo`: where `m` is zero, nothing more is drawn. Otherwise `k = below(m)`, and the value becomes `lo + k`, or `lo + k + 1` where `lo + k` is not below `v`. Each other value within the step and the bounds has the same chance |

No operation on a bound or on a value overflows: `v - max_step` and `v + max_step` end at the range of `i64`, the differences are computed in unsigned 64 bits, and `m` is at most `count - 1`. A test holds each definition at both ends of the range of `i64`.

**Permutations.** `Permutation` holds every index from 0 to its length once each, as `usize`. Its fields are private. With `n` the length:

| Item | Definition |
|---|---|
| `Permutation::new(Vec<usize>) -> Result<Permutation, SpaceError>` | Refused unless it is a permutation of its indices, with a new variant of `SpaceError` that names the first position which is out of range or holds a value a second time; and for a length of zero or above `MAX_GENOTYPE_LENGTH` |
| `Permutation::identity(length) -> Result<Permutation, SpaceError>`, `as_slice()`, `len()`, `check()` | `check` says whether the invariant holds, for tests. No public item gives a mutable view |
| `PermutationSpace::new(length)`, `contains` | Refused: a length of zero or above `MAX_GENOTYPE_LENGTH`. `contains`: the declared length |
| `initializer()`, a `PermutationInit` | The identity, shuffled with one call of `Rng::shuffle` |
| `swap(per_genotype)`, a `PermutationSwap` | For `n` of 1: nothing is drawn. Otherwise `chance(per_genotype)`, and where it holds: `i = index(n)`, `j = index(n - 1)`, and `j` is raised by one where it is not below `i`. The values at `i` and `j` change places |
| `inversion(per_genotype)`, a `PermutationInversion` | For `n` of 1: nothing is drawn. Otherwise `chance(per_genotype)`, and where it holds: `start = index(n)`, `count = 2 + index(n - 1)`. The `count` values from position `start` on are put in reverse order. The permutation is taken as a ring: the run can go on from the last position to position 0, and then the two ends change places. The documentation says so in its first lines, for a problem in which the first and the last position mean something |
| `OrderCrossover` | For `n` of 1, and for parents of two lengths: a copy of the first parent, and nothing is drawn. Otherwise `start = index(n)`, `count = 1 + index(n - 1)`, as two-point crossover draws them. The child takes the `count` values of the first parent from position `start` on, in place, on the ring. The other positions are filled in the order of the ring, from the position after the run, with the values of the second parent that the child does not have yet, in the order in which the second parent holds them from that same position on. For `n` of 2 the child is the first parent, whatever is drawn |

- The run of a crossover or of an inversion is taken on the ring, as M1 takes it for two-point crossover: with two cut points on a line, the first and the last position would be part of a run far less often than the middle.
- A swap and an inversion take a chance for a genotype, where a mutation of a vector takes one for each position: a permutation has no position that changes alone. The parameter is named `per_genotype` for that reason, beside the `per_position` of a vector: a caller who carries `1.0 / n` over from a vector reads the difference in the name.
- A permutation stays a permutation under each of them, which a property test holds for generated parents and streams. One-point, two-point and uniform crossover are defined for `Vec<T>`, and a `Permutation` is none: applying one does not compile, and an example that must not compile shows it.

**Arithmetic crossover.** `RealSpace::arithmetic()` makes an `ArithmeticCrossover`. For parents of two lengths: a copy of the first, and nothing is drawn. Otherwise one number `a` is drawn with one call of `Rng::unit`, for the whole child. For the values `x` and `y` of the first and the second parent at a position, the value of the child is `c = x + a * (y - x)`, held within the two: with `lo` as `x` and `hi` as `y` where `x <= y` holds, and the other way round where it does not, the value is `lo` where `c >= lo` does not hold, `hi` where `c > hi` holds, and `c` otherwise. These are the comparisons by which the real space holds a value within its bounds, written out. Rounding therefore does not put a child outside the bounds of parents that are within them, and parents within the space give a child within it. The rule also says what a zero of either sign and a parent that holds no number give, and the documentation states both.

**Gaussian mutation by a share of the bounds.** `RealSpace::gaussian_share(per_position: Probability, share: f64)` makes a `RealShareGaussian`. It is `gaussian` with a standard deviation of its own for each position: `share * (upper - lower)`, computed when the part is made. `share` is above zero and at most 1, and is refused otherwise: a width beyond the bounds says nothing more, and with a share of at most 1 no width overflows. The draws are those of `gaussian`. A position whose bounds are one value keeps it. It exists because `gaussian` takes one absolute width for every position, which no preset can choose for every space: with a width from the narrowest bounds the wide positions hardly move, and a space whose narrowest bounds are one value would have no width at all.

### Evaluation through a space

```rust
/// An evaluator in front of another: a genotype outside the space has the
/// fault `infeasible`, and the evaluator behind is not reached.
pub struct InSpace<S, E> { /* a space and an evaluator */ }
```

`InSpace::new(space, evaluator)`. Its `evaluate` returns `Fault::Infeasible` for a genotype that the space does not contain, and what the evaluator behind returns for every other. Its `fault_in_front` names that fault, and passes the call on for a genotype inside. The builder puts every evaluator behind one, so no value that is not finite reaches an evaluator through it.

### Options, the stop handle and stated answers

```rust
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct RunOptions {
    pub time_limit: Option<Duration>,
    pub stop: Option<Stop>,
    pub history_step: NonZeroU32,
}
```

`RunOptions::default()` has no time limit, no stop handle, and a history step of 1. Three methods set one field each and return the options, `time_limit(Duration)`, `stop(&Stop)` and `history_step(NonZeroU32)`, because a struct that can get a field later is not written as a literal outside its crate.

```rust
/// A handle through which a run is stopped from outside.
#[derive(Debug, Clone, Default)]
pub struct Stop { /* a shared flag */ }

impl Stop {
    pub fn new() -> Stop;
    /// Asks the run to stop at the next point at which it looks. A second
    /// request has no effect. A request cannot be taken back.
    pub fn request(&self);
    pub fn is_requested(&self) -> bool;
}
```

A clone shares the flag, so one handle goes to the run and one stays with the caller, also on another thread. A handle that was requested before the run is seen at its first look: such a run ends as `stopped`, and has completed no generation.

```rust
/// What a caller says an evaluator has to give.
#[derive(Debug, Clone)]
pub struct StatedAnswer<G> { /* private */ }

impl<G> StatedAnswer<G> {
    /// The evaluator has to give these values for the candidate, each as
    /// the same number.
    pub fn exactly(candidate: G, values: &[f64]) -> Result<StatedAnswer<G>, ConfigError>;
    /// The same, with each value at most `tolerance` away from what was
    /// stated.
    pub fn within(candidate: G, values: &[f64], tolerance: f64)
        -> Result<StatedAnswer<G>, ConfigError>;
    /// The evaluator has to give a fitness for each of the two candidates,
    /// and to rank the first before the second.
    pub fn better(better: G, worse: G) -> StatedAnswer<G>;
}
```

`exactly` is `within` with a tolerance of zero. A stated answer has no method that reads it. An error that is about one holds the candidates and what was stated in fields of its own, so no reader returns an `Option` for the form that it does not belong to.

| Rule | |
|---|---|
| Refused when an answer is made | No value; more values than `MAX_OBJECTIVES`; a value or a tolerance that is not finite; a negative tolerance |
| Refused in step 1 of a run | More answers than `MAX_STATED_ANSWERS` (A11). An answer with another number of values than the evaluator has objectives |
| "The same number" | Equal as numbers: a stated zero is met by a zero of either sign. The tolerance is absolute, and one tolerance holds for each value of an answer by itself |
| An answer of any form, where the evaluator gives a fault for a candidate of it | It differs. An answer is stated about candidates that have values |
| `better` | The first has to come before the second by the order of the objectives. Two that tie differ from what was stated. **A fault of either candidate differs too,** although the order of the kernel puts a valid candidate before an invalid one. Otherwise a second candidate that was mistyped, and lies outside its space, would meet the answer without the evaluator being asked about it, and a check that the caller wrote would say nothing. The error shows both evaluations. A caller who means to state that a candidate is invalid waits for the third form, which this RFC leaves out |
| A fitness with another number of values than the evaluator has objectives | An error of its own, for an answer of any form: `RunError::AnswerFitnessWidth`, with the place of the answer, the candidate, the fitness that came back, and the number of objectives. No `tell` sees the evaluation of a stated answer, so the driver looks at the number of values itself, as each evaluation comes back and before anything is compared. Of a pair, a first candidate with such a fitness ends the checking before the second is evaluated. It is not said to differ: `OrderDiffers` holds no number of objectives, and for a pair whose two fitnesses have the same wrong number of values its message would send a reader to an order that was never compared. In a batch the same defect stays what `tell` refuses, with the index of the evaluation: there the search still holds the batch, and gives it again when it is asked |
| A candidate with a fault in front | It is evaluated like any other, by `evaluate`, and its answer is compared like any other. This closes the open point of ADR-0047 |
| The order | The answers are evaluated in the order of the slice, a pair in the order of its two candidates, and the driver looks at the stop request and the clock before each evaluation. The first answer that differs, or whose fitness has another number of values, ends the checking, and is the error |
| The thread | In `run`, the caller's. In `run_parallel`, one thread that is started for the stated answers as a worker of a batch is, with the same stack, and joined before the first batch is evaluated: `run_parallel` makes no call of `evaluate` on the caller's thread. The answers are evaluated one after another on it, and outside any batch. With no stated answer, no such thread is started. The driver looks at the stop request and the clock before it starts the thread, as before a batch, and a run that is stopped there starts none. A thread that the system refuses is `ThreadRefused`. What holds for a worker holds on this thread: it checks the floating-point environment before anything else, and then looks at the stop request and the clock before each evaluation; a panic is passed on. The thread compares each answer as its evaluation comes back, so the first that differs, or whose fitness has another number of values, ends the checking. It gives back the place of that answer, which candidate of a pair it was, and what came back. The driver's own thread makes the error from it, `AnswerDiffers`, `OrderDiffers` or `AnswerFitnessWidth`, with the candidate from the slice: the genotype is not asked to be `Send`. An evaluator can depend on its thread without its author knowing: a value that was set up on the thread of `main`, a context of a foreign library. On the caller's thread such an evaluator would give the stated answers, and other values on every worker, which agree among themselves: the run would pass both checks and be wrong without a sign. So the answers are checked where the work is done |

**Why an argument of their own** (A1). `RunOptions` knows nothing of a genotype, so one value of it serves runs of different searches, and it can have a default. An answer holds candidates. A field for them would give `RunOptions` a type parameter that every caller without answers has to name.

### The drivers

```rust
pub fn run<S, E, O>(
    search: &mut S,
    evaluator: &E,
    limits: &Limits,
    options: &RunOptions,
    answers: &[StatedAnswer<S::Genotype>],
    observe: O,
) -> Result<Outcome, RunError<S::Genotype>>
where
    S: Search + ?Sized,
    S::Genotype: Clone + Debug,
    E: Evaluate<S::Genotype> + ?Sized,
    O: FnMut(&GenerationReport);
```

`run_parallel` has the same arguments and `threads: NonZeroUsize` before the observer, and asks in addition that the genotype and the evaluator are `Sync`, as the design has it. A genotype is `Clone` and `Debug` because an error holds the candidate that it is about, and prints it (A1, A7).

The loop is that of [Execution](../../docs/src/design/execution.md#the-loop), in its eight steps. What this RFC adds to it:

**Step 1, what is refused before anything is evaluated,** in this order. Where several hold, the error is the first.

| Refused | Error |
|---|---|
| A search that has completed a generation: `generation()` is not `None` (A3) | `RunError::SearchStarted` |
| A floating-point environment that the check sees as changed (A4) | `RunError::FloatEnvironment` |
| Objectives of the evaluator that differ from those of the search | `RunError::Protocol`, with the error that `step` gives for it |
| A time limit of zero, or above its ceiling | `RunError::Config`, field `time_limit` |
| A number of threads above its ceiling | `RunError::Config`, field `threads` |
| A generation limit that would keep more reports than the history may hold | `RunError::HistoryTooLong`, with the number of reports, the ceiling, and the smallest step that fits |
| More stated answers than their ceiling | `RunError::Config`, field `answers` |
| A stated answer with another number of values than the evaluator has objectives | `RunError::StatedAnswerWidth`, with the place of the answer in the slice |
| A first batch that is empty (A3) | `RunError::EmptyBatch`, or the broken invariant of the search: see below |
| A first batch above the evaluation limit | `RunError::Config`, as `Limits::check_first_batch` gives it |

- **The reports that a run keeps,** for a generation limit `L` and a step `s`: `L / s + 1`, and one more where `s` does not divide `L`. The division is that of whole numbers.
- **The environment is checked before the search is first asked** (A4). Asking for the first batch draws it, and a caller who gets `FloatEnvironment` must not hold a search whose first batch was made in a changed environment.
- **The seed is read once,** as the first thing of step 1, and the driver keeps it for the run: every sample is drawn from that value, and the outcome states it. ADR-0047 asks that a search names the same seed for its whole life. A search of the caller's own that does not cannot move the sample by it, and the seed in the outcome is the one that the samples were drawn from.
- **Why a started search is refused** (A3). Before a batch, a driver asks `Limits::check` with the last report, and a search does not give its last report. A driver that took a started search would have to run one generation unchecked, or to guess. Refusing also makes "the first batch of a run" and "generation 0" the same thing for every run of a driver, so the rules of ADR-0047 need no second reading. The search is not lost: it is still the caller's, and `step` drives it on.
- **An empty batch where one is due** (A3): the first batch, or a later one where the last report announced candidates. A search returns an empty batch when it asks for nothing more, and also after a check inside it failed. The driver tells such a search an empty list. Where the search answers with `BrokenInvariant`, that is the error, as `RunError::Protocol`: it is what happened. In every other case the error is `RunError::EmptyBatch`, with the generation that was due: the search gave no candidates, and had not ended. The error of the kernel for a `tell` without an `ask` would send the author of a search to look for a call that nobody made. A run never returns an outcome with the status `completed` and no generation.
- **A later batch of another size than the last report announced,** and not empty: `RunError::BatchSizeDiffers`, with the generation, the size that the report announced, and the size of the batch that the search gave, both as numbers of 64 bits. The driver widens the length of the batch with a private function of its own, as each crate of the kernel has one: a length has at most 64 bits on every platform that Rust supports. The error of the kernel for the size of a batch speaks of evaluations that were given, and the caller of a driver gave none.
- **The limits are the driver's to hold.** A caller of a driver cannot forget the check of the first batch or the check after a report: the loop makes both. This is what the outcome of M1 left owing as its first debt.

**Steps 5 and 6 on threads** (A5). The threads of a batch are scoped threads, started through the builder of the standard library with the stack size that gefe sets, and joined before the batch is told. The driver's own thread evaluates nothing: the stated answers were evaluated before, in step 2, on a thread of the same kind. An evaluator that needs a deeper stack than a worker has therefore ends the process at the first evaluation that needs it, whether that is a stated answer or a candidate of a batch, and the documentation of `run_parallel` says so where it states the size of that stack.

The sample is chosen by the driver before the workers start, by the rule of ADR-0047, with the calls of `fault_in_front` that it needs. With `n` the number of threads that was asked for:

| | |
|---|---|
| The items of a batch | One for each candidate, and one more for each candidate of the sample: its second evaluation |
| The workers of a batch | `n`, or as many as the batch has items where that is fewer. A batch with a second evaluation has two items at least, so a run on two or more threads makes it with two workers at least |
| The candidate at place `j` of the sample, counted from 0, with `w` workers | Its first evaluation belongs to worker `j mod w`, and its second to worker `(j + 1) mod w` |
| Every other candidate | Taken by whichever worker asks next, from a shared counter |
| A worker | Makes the first evaluations that belong to it, then the second ones, then takes from the counter |

So a second evaluation is an item of its batch, no step in sequence follows the batch, and with two or more workers it is made on another thread than the first, whatever the scheduler does. With one worker, and in `run`, the one takes its items in the same order. So `run` does not call the evaluator in the order of the batch either: the candidates of the sample come first, then those again, then the others (A5). The documentation of `run` says so in its first lines, for an evaluator that prints or counts. Every result is placed by the index of its candidate. The evaluation that is told to the search, and that an error names as the first, is the one of the first list, whichever was made earlier in time.

Before each item, a worker looks at the stop request, at the clock, and at the driver's flag, and it looks before it takes an index from the counter, as ADR-0015 has it. A worker that meets a panic raises the flag. A thread that the system refuses raises it too, and the workers that were started are joined. Each worker checks the floating-point environment before its first item, and raises the flag where the check sees a change.

**Each thread is joined by its handle** (found by unit 01). The end of a scope waits for the closures of its threads, and not for the destructors of their thread-local values, which can still be running when the scope has returned. The join of a handle waits for those too. So the driver joins every handle of a batch before it decides anything about the batch, and the handle of the thread of the stated answers before the first batch is evaluated, and leaves no thread to the end of its scope. When a batch is told, and when `run_parallel` returns, no code of the evaluator runs on a thread that the driver started.

**A worker catches a panic where it is met,** around the one evaluation, so that the item is known: without that, the driver could not pass on the panic of the item which comes first. The worker keeps what the panic carried, raises the flag, and starts no further item. The driver passes the panic on with `resume_unwind`, after every handle is joined. The panic hook has then run once, on the worker, and does not run a second time. A panic is turned into nothing else, and nothing that was evaluated in that batch is used. What a panic of a later item carried is dropped. In `run` nothing is caught: a panic passes through the driver.

**The threads have names:** `gefe-worker` for a worker of a batch, and `gefe-answers` for the thread of the stated answers. A panic message names the thread that it was met on, and so do a debugger and a profiler: with a name, each says that the thread is one of gefe's and not of the caller's making. The names are no part of what a version line promises.

**Step 7, when a batch does not end as usual** (A5). The driver decides after every worker is joined, and the first of these that holds is what the run returns:

1. A panic of an evaluator is passed on to the caller, with what it carried. Where several workers met one, it is that of the item which comes first: the first evaluations in the order of the batch, and then the second ones.
2. `RunError::ThreadRefused`.
3. `RunError::FloatEnvironment`.
4. An answer that differs. The driver compares in the order of the batch, and the error names the candidate with the lowest index. It compares also in a batch that was cut short, for every candidate that has both of its answers: a difference that was seen never becomes an outcome.
5. The batch was cut short by a stop request or by the time limit: it is abandoned, and the run ends as `stopped`.
6. The batch is whole: it is told, with whatever `tell` refuses. A fitness with another number of values than the objectives needs no point of its own. Where the two evaluations of a candidate differ in it, they differ, and point 4 holds. Where they agree in it, `tell` refuses the batch for the first evaluation.

In `run` the same order holds. Nothing of an outcome depends on the scheduler. Three things of an error can: which of two panics was met before the flag stopped the other, whether a worker met a panic before a refused thread stopped it, and whether a batch that a stop cut short had already met a difference.

**This arrangement was tried by the first unit,** with the other points that the plan names for it, beside a plainer one, in which the first worker makes every first evaluation of the sample and the second worker every second one. Both can be built as written, and on 1, 2, 3 and 8 workers both gave the evaluations that the batch gives in sequence, on the three platforms. For a sample of one candidate, which is that of every later batch, the two are the same. They differ in the first batch alone, and **the arrangement of the table stays.** With eight workers or more, the answers of eight pairs of threads are compared, where the plainer one compares those of one pair, so an evaluator that depends on its thread is met on more threads. And it puts two evaluations of the sample in sequence on a thread, where the plainer one puts eight.

**The clock.** The driver reads the elapsed time from a clock that it holds behind a private trait, and the check of the floating-point environment through a private function in the same way. The tests of the crate drive a run on a clock of their own, and give a worker the values of a changed environment. No public item takes either: a time limit on a clock of the caller's would be one more way to make a run depend on something that no definition names.

### The outcome

```rust
#[derive(Debug, Clone)]
pub struct Outcome { /* private */ }
```

| Method | Returns |
|---|---|
| `status()`, `stop_reason()` | As the design has them |
| `seed()` | The seed that the search named when the run started, as the driver read it (A6). For a search of gefe, which draws from the seed that it names, it is with the definition what repeats the run |
| `generation()` | The number of the last completed generation, or `None` |
| `evaluations()` | The evaluations of the search in completed generations |
| `faults()` | The fault counts of the same evaluations, by kind (A6) |
| `check_evaluations()`, `stated_answers()` | As [ADR-0047](../../docs/src/adr/0047-the-check-sample.md) defines them |
| `history()` | A `History`: `reports()`, in the order of their generations; `step()`; and `times()`, with one time for each report that it keeps: the elapsed time of the run when the report was made (A6) |
| `elapsed()` | The time from the start of the run to its end, by the driver's clock (A6) |

- **The driver measures time for the run and for each generation,** as [ADR-0016](../../docs/src/adr/0016-observation-and-telemetry.md) decides. The times are kept beside the reports, never in one: a report is what two runs are compared by. The time of a generation is the difference of two entries, where the history keeps every report.
- **What a count of zero means is said in the first line.** Every count of evaluations in an outcome belongs to completed generations. A run that was stopped before its first generation was completed states no evaluations and no check evaluations, although it may have called the evaluator, for stated answers and for a part of the first batch. The first line of the documentation of `check_evaluations()` says so. That of `stated_answers()` says that it is the number of answers that were stated, and that such a run may not have evaluated each. `generation()` is `None` for these runs and for no other.
- **`Outcome` has no comparison of its own.** Two runs of one definition agree in everything but the times. A comparison that silently left them out would be a trap, and one that included them would call two equal runs different. A test compares the fields that it means. The value to compare two runs by is the result digest, which M3 builds.

### The errors

```rust
// `Debug` is written by hand, for each of the three errors: see below.
#[non_exhaustive]
pub enum RunError<G> {
    /// A setting of the run was refused before anything was evaluated.
    Config(ConfigError),
    /// The search has already completed a generation.
    SearchStarted,
    /// The history would keep more reports than it may hold.
    HistoryTooLong { reports: u64, ceiling: usize, smallest_step: u32 },
    /// A stated answer has another number of values than the evaluator
    /// has objectives. Nothing was evaluated.
    StatedAnswerWidth { place: usize, values: usize, objectives: usize },
    /// The search and the evaluator do not fit, or one of them broke the
    /// protocol.
    Protocol(ProtocolError),
    /// The search gave no candidates where a batch was due, and had not
    /// ended. The generation is that of the batch which was due.
    EmptyBatch { generation: u32 },
    /// The search gave a batch of another size than its last report
    /// announced. The generation is that of the batch, as above.
    BatchSizeDiffers { generation: u32, announced: u64, given: u64 },
    /// A stated answer of a candidate with its values differs. The run
    /// did not start.
    AnswerDiffers { place: usize, candidate: G, stated: Vec<f64>, tolerance: f64,
                    returned: Evaluation },
    /// A stated answer of two candidates differs: the evaluator does not
    /// rank the first before the second, or gave a fault for one of them.
    /// The run did not start.
    OrderDiffers { place: usize, better: G, worse: G,
                   returned_better: Evaluation, returned_worse: Evaluation },
    /// The evaluator gave, for a candidate of a stated answer, a fitness
    /// with another number of values than it has objectives. The run did
    /// not start.
    AnswerFitnessWidth { place: usize, candidate: G, returned: Fitness, objectives: usize },
    /// The evaluator gave another answer the second time.
    SecondAnswerDiffers { generation: u32, index: usize, candidate: G,
                          first: Evaluation, second: Evaluation },
    /// An evaluator named a fault in front, and gave another answer.
    FaultInFrontDiffers { generation: u32, index: usize, candidate: G,
                          in_front: Fault, returned: Evaluation },
    /// The system refused a thread.
    ThreadRefused(std::io::Error),
    /// The check of the floating-point environment saw a change.
    FloatEnvironment,
}

/// A setting of the builder that cannot be used.
#[non_exhaustive]
pub struct BuildError { /* the method that set it, and the cause */ }

/// What `Ga::run` and `Ga::run_parallel` return in the place of a run.
#[non_exhaustive]
pub enum GaError<G> {
    Build(BuildError),
    Run(RunError<G>),
}
```

- **It holds the candidate** (A7), because the owner's decision asks that the error shows it. The message prints it with its `Debug` form, cut after 200 characters, which the documentation states: a genotype can be a million numbers long. The whole candidate is in the field. `RunError<G>` is an error of the standard library for a genotype that is `Debug`.
- **`Debug` shows the message.** A `main` that returns its error, as the example of the README does, prints the error with `Debug`, and so do `unwrap` and `expect`. A derived form would give a newcomer the fields of a variant with the whole candidate, and no word of what to do. So `Debug` of `RunError`, of `BuildError` and of `GaError` is written by hand: the variant as a caller writes it in a `match`, with its type, as in `RunError::AnswerDiffers`, then a colon, one space, and the text of `Display`, which cuts the candidate. The type is part of it because a bare name does not say which error it is: `Zero` and `Conflict` are variants of two errors of the kernel. `BuildError` is a struct, and shows the name of its type alone. A variant that holds another error of gefe and nothing else shows that error in its own form, and no name of the variant before it: `RunError::Config` and `RunError::Protocol`, and both variants of `GaError`. So a broken invariant reads as `ProtocolError::BrokenInvariant`, whatever passed it on. `ThreadRefused` is not such a variant: it shows its own name, and the error of the system is in its message. `BuildCause` is no error, and nothing prints it for a user: its `Debug` is derived, and the text of a `BuildError` is made from it. The fields stay public for a caller who matches on an error, and the documentation of each error says that `Debug` shows the message, and that what the error holds is read by matching, or through the two methods of `BuildError`. The three errors of the kernel that the same `?` can show take the same form, so that one program does not print its errors in two ways: see "Changes of the kernel". A test of `gefe` holds it for each kind of error that the example can return: it takes the `Debug` form of the boxed error, which is what the standard library prints for a `main` that returns one, and starts no process.
- **A variant holds what it is about in fields that are named,** and nothing that it could not fill. `AnswerDiffers` and `OrderDiffers` hold no `StatedAnswer` of either form, and the two evaluations of a pair are named by their candidate, and not by a place in an array.
- **Each message says what to do.** That of `SecondAnswerDiffers` says that an evaluator which needs randomness derives it from the candidate, as ADR-0037 asks. That of `FloatEnvironment` says what the check looks at, as `gefe-math` documents it, that some code in the process changed it and gefe cannot say which, and that the run gave no outcome. That of `AnswerFitnessWidth` shows the fitness, names the two numbers, and says that the evaluator states its objectives in one place and returns a fitness in another, and that the two have to agree. `StatedAnswerWidth` is the other case, and its message says so: there the answer that the caller stated has another number of values than the evaluator has objectives, and nothing was evaluated.
- **`BuildError`** names the setting by the method of the builder that sets it, `population` or `crossover`, whatever the kernel calls the field, and holds the cause. `setting()` returns that name as a `&'static str`, and `cause()` a `&BuildCause`, an enumeration that can grow: `Config(ConfigError)`, `Space(SpaceError)`, `OtherSpace`. A part of a preset that `Ga::new` could not make has the setting `new`. Where two settings do not fit each other, as a population of 1 and the one elite of the preset's scheme, the kernel names two fields, and one of them can be a setting that the caller never made. `elites` and `offspring` are set through `scheme`, and `parents`, the number of parents that a variation takes, through `variation` alone: a crossover takes two parents whatever it is, so no call of `crossover` changes that number. The setting of the error is then a method that the caller called, and one at which the caller can mend the conflict: of two that the caller called, the one that stands later in the order in which "Nothing is checked before the end" names the methods. With a crossover and a mutation, a conflict of `parents` with `population` therefore has the setting `population`, whether `crossover` was called or not, and its message says that a crossover takes two parents. The message says of the other setting what it is, and that it is the preset's where the caller did not set it. A test holds each conflict that the engine knows, of `elites`, of `offspring` and of `parents` with `population`, in each case that can occur through the builder. Two cannot: the preset's scheme has no offspring to conflict with a population that was set alone, and the population of the preset is not below the two parents of a crossover. A conflict of `parents` with a population that was set, and a crossover, needs a scheme that was set too: a population of 1 alone is refused for the one elite first. No space that a constructor accepts gives a part of a preset that cannot be made, which the property test of the presets holds: the error is there because the parts of a space are made through functions that can refuse.
- **`GaError`** is what the two methods of the builder return that run a search. A driver that is called by itself builds nothing, and its error has no variant that it could never fill.
- In the words of [ADR-0008](../../docs/src/adr/0008-faults-and-errors.md), each variant is a system fault, of this kind:

  | Variant | Kind |
  |---|---|
  | `Config`, `HistoryTooLong`, `StatedAnswerWidth`; `BuildError` | Invalid configuration |
  | `SearchStarted` | Misuse of the protocol |
  | `Protocol` | That of the error which it holds: misuse of the protocol, a broken contract, or a broken invariant |
  | `AnswerDiffers`, `OrderDiffers`, `AnswerFitnessWidth`, `SecondAnswerDiffers`, `FaultInFrontDiffers` | Broken contract, of the evaluator |
  | `EmptyBatch`, `BatchSizeDiffers` | Broken contract, of the search |
  | `ThreadRefused`, `FloatEnvironment` | No kind in that record's table. They are named with this RFC (A7) |
- A panic of an evaluator is no error: it is passed on.

### The builder and the presets

```rust
use gefe::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = RealSpace::new(10, -5.0..=5.0)?;
    let sphere = minimize(|x: &Vec<f64>| x.iter().map(|v| v * v).sum::<f64>());
    let origin = StatedAnswer::exactly(vec![0.0; 10], &[0.0])?;

    let ga = Ga::new(space, sphere).answer(origin);
    let finished = ga.through_generation(200).run(Seed(42))?;
    match finished.champion() {
        Some(best) => println!("{:?}", best.evaluation()),
        None => println!("no valid candidate"),
    }
    Ok(())
}
```

This is the example of the README, in fifteen lines, which is what criterion 1 allows. The test that counts them counts every line of the block, also an empty one, and the block hides none.

**It states an answer.** The first program that a user copies shows the one check on whether a fitness function is right, in one line, with a value that nobody has to invent: the sphere at the origin. ADR-0037 does not require an answer, and neither does the builder. The example shows the habit. Should the block not fit into fifteen lines as the formatter writes it, unit 08 asks before it shortens anything.

**The types.**

```rust
/// A space that the builder has a preset for. Sealed: the four spaces of
/// `gefe-ga` implement it, and no other type can.
pub trait GaSpace: Space + Clone + PartialEq {
    type Init: Init<Self::Genotype>;
    type Crossover: Crossover<Self::Genotype>;
    type Mutation: Mutate<Self::Genotype>;
    /* what makes the three, from the space */
}

pub struct Ga<S: GaSpace, E, V = Parts<<S as GaSpace>::Crossover, <S as GaSpace>::Mutation>> {
    /* the space, the evaluator, the settings as they were given, and V */
}

/// How a builder varies. Sealed: `Parts` and `Whole` implement it.
pub trait Variation<S: GaSpace> {
    /// The variation of the search that the builder makes.
    type Vary: Vary<S::Genotype>;
}

/// A crossover and a mutation: `Cross<C, M>` of the engine. Each is the
/// preset of the space until a method sets another.
pub struct Parts<C, M> { /* private */ }
/// A whole variation of the caller's own.
pub struct Whole<W> { /* private */ }

/// Wraps a crossover or a mutation that was made from no space.
pub struct Unbound<P>(pub P);

/// What `start` returns: everything that a driver takes.
#[non_exhaustive]
pub struct Started<S: GaSpace, E, V: Variation<S>> {
    /// An `Engine` over the initializer of the space, a tournament, and
    /// the variation of `V`.
    pub search: /* that engine */,
    pub evaluator: InSpace<S, E>,
    pub limits: Limits,
    pub options: RunOptions,
    pub answers: Vec<StatedAnswer<S::Genotype>>,
}

impl<S: GaSpace, E, V: Variation<S>> Started<S, E, V> {
    /// Runs the search with `run`, with everything that the builder made.
    /// The search stays here, after an outcome and after an error.
    pub fn run(&mut self, observe: impl FnMut(&GenerationReport))
        -> Result<Outcome, RunError<S::Genotype>>;
    /// The same with `run_parallel`.
    pub fn run_parallel(&mut self, threads: NonZeroUsize, observe: impl FnMut(&GenerationReport))
        -> Result<Outcome, RunError<S::Genotype>>;
}

/// A run that has ended: its outcome, and what `start` had made.
pub struct FinishedRun<S: GaSpace, E, V: Variation<S>> { /* private */ }
```

**The methods.** "For every `V`" is the block of the builder with any variation, and "for `Parts`" the block that exists only while the variation is a crossover and a mutation.

| Method | Block | Meaning, and what it changes in the type |
|---|---|---|
| `Ga::new(space, evaluator)` | `V` as the preset | The preset of the space. It makes the parts of the preset from the space, and returns the builder: what it could not make it keeps, and what starts a run returns it |
| `population(usize)`, `scheme(Scheme)`, `ties(Ties)`, `tournament(usize)` | Every `V` | Settings of the engine, as plain values |
| `through_generation(u32)`, `evaluations(u64)`, `stagnation(u32)`, `target(f64)` | Every `V` | The limits that a run counts, each under the name that `Limits` has for it. `through_generation(200)` is the number of the last generation: generation 0 and 200 rounds of variation. It is no count, which is why the kernel does not call it one, and the builder gives the same thing no second name |
| `time_limit(Duration)`, `stop(&Stop)`, `history_step(u32)` | Every `V` | The run options. A step of zero is refused at the end |
| `answer(StatedAnswer)` | Every `V` | Adds a stated answer |
| `crossover(part, chance: f64)` | `Parts<C, M>` | Another crossover, which is a `SpacePart` of the space, with its chance as a plain number. The type becomes `Parts<C2, M>` |
| `mutation(part)` | `Parts<C, M>` | Another mutation, which is a `SpacePart` of the space. The type becomes `Parts<C, M2>` |
| `variation(vary)` | `Parts<C, M>` | A whole variation of the caller's own, in the place of both. The type becomes `Whole<W>`, which has neither `crossover` nor `mutation`: a chain that sets one of them after it does not compile. A chain that set one of them before it compiles, and is refused when the run is started: a `BuildError` for `variation`, whose cause is `BuildCause::Config` with the kernel's `ConfigError::Conflict`, for the field `variation` with the earlier method: `crossover` where that was called, and `mutation` otherwise. The builder remembers that the method was called, and not what it was given: a part that equals the preset is refused like any other, which a test holds. No part that a caller set is dropped without a sign |
| `run(seed)`, `run_parallel(seed, threads: NonZeroUsize)` | Every `V` | Builds the search with the seed, and runs it to a stop: `start(seed)`, and then `Started::run` or `Started::run_parallel` with an observer that does nothing. `Result<FinishedRun, GaError>` |
| `start(seed)` | Every `V` | Builds the search and the evaluator. `Result<Started, BuildError>`. Nothing that was set is lost: the limits, the options and the answers are in what it returns. `Started::run(observe)` and `Started::run_parallel(threads, observe)` pass all of it to the driver, so a caller who wants an observer does not write the six arguments of a driver by hand, and cannot leave the answers out on the way. They take what `start` returned by reference, as a driver takes a search: after an outcome and after an error the search and the evaluator are still the caller's. A second call is what a second call of a driver on the same search is: refused as a started search where the first completed a generation, and otherwise the same run from its beginning, because a search that is asked again before it was told gives the batch that is pending. A stop handle that was requested stays requested, and it is in the options that `start` returned: a second call with it is stopped before anything, until the caller puts another handle or none in its place. The fields are public for a caller who drives the protocol by hand |

1. **The seed is the argument of what starts a run, and has no default.** A program that leaves it out does not compile. It is stated once: the builder makes the search with it, and the driver reads it from the search ([ADR-0047](../../docs/src/adr/0047-the-check-sample.md)).
2. **Every preset is bounded.** The generation limit and every size have a value, and no method removes one. A limit that a caller adds stands beside the generation limit of the preset, and does not replace it: a run with `evaluations(1_000_000)` and nothing else ends with generation 100, as `completed`, with the generation limit as its reason. `evaluations`, `stagnation`, `target` and `time_limit` say so in the first line of their documentation, and name `through_generation` as what moves that limit.
3. **Nothing is checked before the end.** A setter takes a plain value and returns the builder, so that a search reads as one chain. `run`, `run_parallel` and `start` check what the builder makes, in six steps, and the error is a `BuildError` of the first step that refuses: (1) a part of the preset that could not be made; (2) the engine, with `population`, `scheme` and `ties`, and with the number of parents of the variation, which the engine holds against the population; (3) the selection, with `tournament`; (4) the parts, with `crossover`, `mutation` and `variation`; (5) the limits, with `through_generation`, `evaluations`, `stagnation` and `target`; (6) the options, with `history_step`. Within a step, what a constructor of the kernel refuses comes in the order of that constructor. What the builder refuses by itself has no constructor to follow, and the builder sets its order. For step 2 the builder needs of the variation its number of parents alone: two with a crossover and a mutation, and what a whole variation states. So a refusal of that number, a zero or a conflict with the population, belongs to step 2, before the tournament, although the method that set it is named in step 4. In step 4 the methods are checked in the order in which the step names them, and for a crossover its space before its chance: `crossover` with a part of another space and a chance of 2.0 is refused for the space. After `variation`, an earlier `crossover` or `mutation` is not checked, because the builder did not keep it: the error is that of `variation`. In step 5 no constructor sets an order either, since the limits are set one by one: they are checked in the order in which the step names them, and the evaluation limit below the population after them. The rows of the table above stand in the order of a reader, and not in this one. What a driver refuses, a time limit of zero or a history that would be too long, comes from the driver as the driver gives it, through `run` and `run_parallel`. `start` runs no driver, and does not see it. One refusal is the builder's own although a driver has it too: an evaluation limit below the population. A driver names it by the first batch, a word that a caller of the builder never wrote. The builder gives a `BuildError` for `evaluations`, whose cause is `BuildCause::Config` with `ConfigError::Conflict`, for the field `evaluations` with `population`. A limit that equals the population is accepted, as the driver accepts it.
4. **A part of another space is refused.** A crossover or a mutation names the space that it was made from, and the builder compares it with its own: `BuildError`, for `crossover` or `mutation`. A part of `gefe-ga` that needs no space names none and is taken.
5. **`Unbound(part)`** wraps a crossover or a mutation of the caller's own, which was made from no space, so that the builder takes it. The word is written where such a part is passed, and a reader sees that the builder does not hold this part against the space. A whole variation is of the caller's own by its nature, and needs no wrapper: `variation` says in its first lines that the builder does not hold it against the space. What such a part makes outside the space is not evaluated: it has the fault `infeasible`, and the report of its generation counts it (A12).
6. **A part of `gefe-ga` with other settings** is made from the space before the builder takes the space, with the kernel's own types: `let mutation = space.gaussian_share(Probability::new(0.2)?, 0.05)?;`. The builder shortens the first search, and not every search.
7. **`FinishedRun`** has `outcome()`, `champion()`, `population()`, and `into_parts(self) -> (Outcome, Started<S, E, V>)` for a caller who goes on by hand, which gives the outcome and what `start` had made: the search as the run left it, and the evaluator as the builder made it, behind its space. A caller who went on with the search and a bare evaluator would lose that guard without a sign. The seed is in the outcome. Where `Ga::run` returns an error, the search is not given back: a caller who wants it after an error takes `start`. It is not called a result: a result is the artifact of M3.
8. **A mapping** needs no method. `Mapped { mapping, evaluator }` is an evaluator of the genotype, and is passed as one.

**The presets,** as provisional values. With `n` the length of the space:

| Setting | Preset |
|---|---|
| Population | 100 |
| Scheme, ties | `Generational` with one elite; `Ties::Older` |
| Selection | A tournament of 2 |
| Generation limit | 100 |
| Crossover, at a chance of 0.9 | Uniform, for the three vectors. Order, for a permutation |
| Mutation of a real vector | `gaussian_share`, at a chance of `1.0 / n` for each position, with a share of 0.1 |
| Mutation of a bit string, of an integer vector | Bit flip, and uniform reset, at a chance of `1.0 / n` for each position |
| Mutation of a permutation | Swap, at a chance of 0.2 |

- **A preset works for every space that its constructor accepts,** which a property test holds over generated spaces: no run with a preset fails on a setting that the caller did not make.
- `1.0 / n` is one division of floats, with `n` as the float that it is exactly: a length is at most 2^20.
- A run with a preset ends within the default allowance of [ADR-0032](../../docs/src/adr/0032-measurement-and-allowances.md) for an evaluator of the costs of criterion 15, which the unit of the measurements shows. The values that result are recorded in the outcome of this RFC, and from the first release on a change of one is a change of what a program computes: the changelog names it.

### Limits

| Limit | Trace name | Kind | Provisional value | Set by |
|---|---|---|---:|---|
| Threads, `gefe::MAX_THREADS`, a `usize` | `LIM-threads` | Size | 1,024 | A stress run on each platform |
| History, `gefe::MAX_HISTORY`, a `usize` | `LIM-history` | Size | 65,536 reports | A stress run on each platform, with as many generations as fill it |
| Stated answers, `gefe::MAX_STATED_ANSWERS`, a `usize` | `LIM-stated-answers` | Size | 1,024 | A stress run on each platform (A11) |
| Time limit, `gefe::MAX_TIME_LIMIT`, a `Duration` | `LIM-time-limit` | Amount of work | The largest count of nanoseconds in 64 bits | The arithmetic. The driver compares the elapsed time with the limit and adds nothing, so no value overflows. The ceiling is what a 64-bit field of a later record holds. One nanosecond more can be written, and is refused |
| Stack of a worker, `gefe::WORKER_STACK`, a `usize` of bytes | `LIM-worker-stack` | Size | 2 MiB | The value that the standard library uses where none is given, which unit 01 read in its source at the version of the gates: 2 MiB on Linux, on macOS and on Windows. The stress run at the ceiling of threads holds it. No setting changes it: an evaluator that needs a deeper stack runs with `run`, on a thread of the caller's own making |
| Candidates evaluated a second time in the first batch, `gefe::FIRST_BATCH_CHECKS`, a `usize` | `LIM-first-batch-checks` | Amount of work | 8 | This RFC (A2), and the measurement of criterion 18 |
| Integer vectors, permutations | `LIM-genotype-length`, of M1 | Size | `MAX_GENOTYPE_LENGTH`, as it is | The stress run of M1 holds a vector of eight bytes for each position. A test holds that the two new genotypes take no more |

- **Why 8.** One second evaluation finds an evaluator that counts its calls or keeps a value in its thread. Where a second answer differs from the first once in four times, a sample of 8 meets a difference nine times in ten, and every later generation adds one. The number is small beside a population of 100, and it is paid once in a run.
- **Why the history and the stated answers start low.** A ceiling can be raised later without breaking a program, and cannot be lowered. Both are fixed with release 0.1.0, before the file of a result exists: the most that a result file may contain is the number of the history, and M3 designs its file for it. Unit 10 states the size of 65,536 reports in memory, so that the RFC of M3 starts from a number.
- **The stack of a worker is said where a caller meets it.** An evaluator that needs more stack than a worker has ends the process, without a message of gefe's, although the same evaluator may work in `run` on the caller's thread. The documentation of `run_parallel` and of `Ga::run_parallel` states the size and this consequence in its first lines, and that it holds for the stated answers too, which are evaluated on a thread of the same kind, and the page of the guide on limits repeats both.
- A value that fails its stress run on one platform is lowered for all three, as in M1.

### Tools and gates

Each of these changes something that is reviewed before it reaches the main branch.

| # | Change | Unit |
|---|---|---|
| G1 | **The marks of the interpreter's jobs fail a job.** Each of the two jobs has a mark for its whole time and one for its longest test, which are sentences today. They become two numbers in the script of the gates, 90 minutes for a run of the gate `miri` for one target and 30 minutes for one test, which the gate runs as a process of its own and can time. The gate names both times in its last line. With `--ci` it fails when one is passed. On a developer's machine it compares nothing: the guard for heavy runs pauses there, and the machine does other work. A time is compared as the machine took it: the reading at the pace of the slowest machine that was seen stays with the review | 02 |
| G2 | **The crate `gefe` enters the checks.** The check of the dependency rules gets a table for the run layer, with the crate and the edges that [ADR-0002](../../docs/src/adr/0002-workspace-layout.md) allows it. The check of the built tree asks for the tree of `gefe` as for each of the four crates of the core layer: outside its tests the library is built with packages of the workspace only, which is what [ADR-0018](../../docs/src/adr/0018-dependencies-and-features.md) promises of it. The rules hold the same today by two steps, and the tree is what still holds it once a crate from outside is admitted at run time for another crate of the run layer. The gates `miri` and `mutants` run on it beside the four crates of the core layer: `miri` runs its tests and not the examples of its documentation, which are whole searches and run on the three platforms without the interpreter; `mutants` runs on the whole crate. The gate `nostd` stays with those four. The crate is created as an empty library in the same change, as the check asks | 02 |
| G3 | **The gate `stress` gets the runs of this milestone:** `threads`, `history` and `answers`, in the program of the stress runs that M1 has, each with a line of the form that the gate reads. A run of M1 completes three generations, and the gate asks for that number: it now asks each run for its own, which is three for `threads` and `answers` as for the runs of M1, and for `history` as many as fill the history. The three join the job `stress` of the workflow of the long gates, whose time limit follows its rule as before: half an hour for each run, after the build | 10 |
| G4 | **The configuration of mutation testing** names the mutants of this milestone that are left out, each with its reason | 12 |

G1 comes before any unit adds a test that the interpreter runs. The threads of this milestone are the first that it runs.

### Joint tests, examples and benchmarks

- **Unit 01** keeps its code in the package of joint tests, which may use every crate and needs no change of a gate.
- **Joint tests.** The determinism tests run every genotype in sequence and on 1, 2, 3 and 8 threads, and on more threads than a batch has items. Known optima over integer vectors and over permutations. Pinned runs for the two new genotypes, and with them a test of the text that a pinned file is made of, which holds a report that says that the champion improved: the second debt of M1. The same search driven by a driver and by hand with `step`.
- **No environment variable reaches a run.** The test starts a program of the joint tests as a process of its own, with the variables that the standard library reads set for that process, and compares what it prints. A test cannot set a variable of its own process without `unsafe`.
- **Under the interpreter,** for a big-endian and for a 32-bit target: the tests of `gefe`, which G2 brings into the gate, and the pinned runs of the joint tests as before. The tests of the drivers on threads are among them, on two threads and with short runs. A test on more threads, a property test and a stress test is made smaller there or left out, by the rule of the handoff, and the review request of the unit names each: the two marks hold from G1 on.
- **Examples,** in `gefe`: `real`, `bits`, `integers`, `permutation`, `mapping`, `step`. CI compiles and runs each. Each states an answer of its problem. The example `step` drives the protocol by hand, where no driver checks an answer: it makes the same check itself, before its loop, by evaluating a candidate whose value is known and comparing, and says in a comment that a driver does this for a caller. The example of the README is a documentation test of the crate, counted in lines by a test.
- **Benchmarks:** the pass that builds a report as a share of the engine's time for a generation; evaluation on threads beside evaluation in sequence, for evaluators of three stated costs; the check evaluations as a share of the time of a run.

### What the units are told beyond the tables

- **Where a lint is silenced.** One place in `gefe` reads a clock: the private module of the clock under `run`, with an `#[expect]` and the reason of [ADR-0029](../../docs/src/adr/0029-code-policies.md). No other place of the crate is named here: a further one is a question to the architect.
- **Unit 01** keeps the code that tries the design as tests in the package of joint tests. Its three measurements are programs of the package of benchmarks, which has the one place where a clock is read and which the gate `bench` runs as it is: the walk of the sample, the start of the threads of a batch, and the first reading of criterion 14. Unit 10 keeps the last two: no benchmark of a driver measures the start of the threads by itself, and the reading of criterion 14 calls the two functions of the kernel as they are. It removes the walk, which carries a copy of the rule of its own, and whose figures are under "What the check first found".
- **Criterion 14.** The pass that builds a report is the two functions of `gefe-core` that build one, for generation 0 and for a later generation. The benchmark calls each by itself on a population of each of the three sizes of M1, and sets its time against the engine's own time for a generation at that size, as the page of measurements has it since M1. The share is the first divided by the second.
- **Criteria 15 and 18.** The three costs are evaluators that call the square root of `gefe-math` 16, 1,024 and 65,536 times for a candidate. A cost is stated as that number, and the page gives the time of one evaluation beside it, as measured.
- **The facade.** Unit 05 exports the items of the four crates at the root of `gefe`. Unit 08 adds the prelude.
- **The README and the guide are compiled.** The crate includes the README and each page of the guide as documentation, in an item that exists only for documentation tests, so every Rust block of them is compiled and run with the tests of `gefe`, and the text that is tested is the text that a user reads. The test that counts the lines of the example reads the same file.
- **The guide** is `docs/src/guide/`, with the pages `first-search.md`, `genotypes-and-operators.md`, `limits-and-stopping.md`, `reproducibility.md` and `own-fitness-function.md`, under a part "Guide" of `docs/src/SUMMARY.md` in the place of its placeholder. Unit 11 changes that file for these lines.
- **The rule of the sample and the fixed number** are stated in three places: the documentation of `run`, by unit 06; the table of limits, by unit 10; and the page on what reproducibility promises, by unit 11.
- **The table of platform differences** gets what the milestone finds about threads and their stacks with unit 07, which builds them. Unit 01 gives its findings in its review request.
- **Known optima.** Over integer vectors: the sum of the squared distances to a stated target, for a length of 8 within -50 and 50, whose optimum is 0. Over permutations: the number of pairs that are out of order, for a length of 10, whose optimum is 0. Each is run with the preset of its genotype under each of the three schemes, from seeds that the unit pins, with the generation limit that the unit states.
- **Pinned runs.** Two definitions for each of the two new genotypes, of the size of those of M1 and run as those are, by the loop of the tests with `step`. Between its two definitions a genotype uses each of its mutations: for integer vectors, uniform crossover with uniform reset under `Generational`, and with the step mutation under `Plus`; for permutations, order crossover with swap under `Generational`, and with inversion under `Comma`. The other settings are those of the definitions of M1, and the review of the pinned files reads the numbers that the unit chose. A pinned file holds what the kernel computes, and the test of a driver beside `step` shows that a driver gives the same.
- **The variables of the environment.** Unit 01 reads in the source of the standard library, for the version of the gates, which variables it reads on the paths that a run takes, and names them in its review request. They are three: `RUST_MIN_STACK`, which is read where a thread is started without a size, and no thread of gefe's is; `RUST_BACKTRACE`, which the panic hook reads, and the hook for a failed allocation; and `RUST_LIB_BACKTRACE`, which only the capture of a backtrace reads. The test of unit 09 sets each of them, and the one for the stack size of a thread in any case.

## Alternatives

| Alternative | Why not |
|---|---|
| The stated answers as a field of `RunOptions` | Under "Options, the stop handle and stated answers" |
| An error that names a candidate by its index, and holds none | A stated answer has a place that the caller can look up. A candidate of a batch has none that a user would think of after the run, and the owner's decision asks that the error shows it |
| The builder takes ready parts without a trait, and checks nothing | A part of another space would show only as faults in a report. M1 gave every part its space to read for this check |
| The builder makes each part itself, from a closure that it hands its space | No part of another space by a mistake, and no trait. Every call that sets a part would be a closure with a result, which is more to read than the part itself, and a caller who ignores the argument is not held |
| One error type for the builder and for the drivers | `start` runs nothing, and a driver builds nothing: each would have variants that it can never fill |
| The preset of a real vector with `gaussian`, at a width from the narrowest bounds | Under "`gefe-ga`: two genotypes more" |
| The time of a generation left to the caller's observer | The builder has no observer, and ADR-0016 has the driver measure it |
| The first worker makes every first evaluation of the sample, the second worker every second one | Plainer. Eight evaluations run in sequence on one thread, whatever the number of threads, and one pair of threads alone compares its answers. Unit 01 built both, and the arrangement of the table stays: under "The drivers" |
| As many workers as threads were asked for, also for a small batch | A run on a thousand threads with a batch of ten would start a thousand threads for each generation, and would fail on a refused thread that it did not need |
| The walk of the sample in a worker | The driver would wait for nothing. Who makes which evaluation would then not be known when the workers start. Unit 01 measures the walk in the driver with a mapping that often has no phenotype, and the stop rule of ADR-0047 bounds it |
| A pool of threads for the whole run | Under "Scope": left out, and measured by criterion 15 |
| A public clock for a time limit | Under "The drivers" |
| A driver that takes a started search | Under "The drivers" |
| Two cut points on a line, for order crossover and inversion | Under "`gefe-ga`: two genotypes more" |
| `Vec<u32>` for a permutation | Half the memory. Every use of a value as an index would then convert, and the draws are computed in 64 bits either way |
| No ceiling for the stated answers | They are a slice that the caller holds, and nothing of gefe keeps them. A list without a ceiling is still the one size of a run that nothing bounds, and a ceiling cannot be added after a release without breaking a program |

## Compatibility

- Nothing was released, so no user is broken. The traits `Search` and `Evaluate` change as ADR-0047 has it, before the first release.
- One signature of M1 changes: `RealSpace::new` and `RealSpace::with_bounds` take their bounds as a range. Nothing that a space refuses or draws changes with it.
- `gefe` is the crate that users name. The name is held on the registry by the owner. Every package keeps `publish = false`, and nothing of this milestone publishes.
- From 0.1.0 on, the draws of every operator, the presets, the rule of the sample and the values of the limits are part of what a version line promises. Which worker evaluates what, and how many threads a batch starts, is not: it changes no result, and a later driver may do it otherwise. One thing about threads is promised, because a check rests on it: `run_parallel` makes no call of `evaluate` on the caller's thread. `objectives` and `fault_in_front` are called there, and the documentation of `run_parallel` says so.
- The minimum Rust version stays 1.89 unless a unit shows a need, which is then looked at as ADR-0036 has it.

## Security and operation

| Threat | What M2 builds |
|---|---|
| TH-02, an evaluation that does not end | Nothing inside the process ends it. The first page of the guide on a fitness function of one's own says so, and what to do |
| TH-25, stack overflow | Workers with a stack of a fixed size |
| TH-26, memory | The ceilings of threads, of the history and of the stated answers; the check of the history before a run |
| TH-29, a panic in a user's code | Passed on, in sequence and on threads. No worker starts an evaluation after it |
| TH-30, determinism lost without notice | Results placed by index; the two checks of an evaluator; the tests across threads |
| TH-48, the surrounding process | The check of the floating-point environment in the driver, in each worker and in the thread of the stated answers; threads through the builder, so that no environment variable reaches a run |

**What fails closed.** A setting beyond a ceiling, a started search, a stated answer that differs or whose fitness has another number of values, a second answer that differs, a fault in front that the evaluation does not give, a batch that is empty where one is due or of another size than was announced, a refused thread and a changed floating-point environment each end the run with an error and without an outcome.

**What a user has to know,** and the guide says on the page about a fitness function of one's own: such code is trusted, and what that means for time and for memory; gefe checks what it returns, by a sample; the list of what the checks do not find, from ADR-0037 with the line of ADR-0048, that an evaluator which wraps another has to pass `fault_in_front` on; a time limit is overrun by the evaluations in progress; what to do when a run does not end; and that an evaluator does not decide an answer by a clock: a candidate that is refused because its evaluation took too long has a fault that depends on the machine, no check finds it, and such a candidate is refused by a cost that is counted ([ADR-0051](../../docs/src/adr/0051-an-evaluation-that-was-ended.md)).

## Testing and verification

- **Property-based.** Every initializer and operator of the two new genotypes, the arithmetic crossover and the Gaussian mutation by a share keep a genotype in its space. `fault_in_front` of `Mapped` and of `InSpace` names the fault that `evaluate` gives. A preset runs for every space. The count of check evaluations of a run is the one that its batches give, for generated definitions. A run stopped at generation `n` equals a run limited to `n`.
- **Deterministic.** Each row of the tables under "Options" and "The drivers", and each point of step 7. Each refusal of the builder, with the setting that its error names: among them a whole variation after a crossover or a mutation, and an evaluation limit below the population. A pair of stated candidates of which one has a fault. A stop request at every look of a short run. A time limit on the test's clock. Each case of criterion 17. Each form that passes `fault_in_front` on. Invariant 8 of the Core Model on threads, which M1 left to this milestone.
- **Regression.** Pinned runs for the two new genotypes; the pinned runs of M1 unchanged.
- **Smoke.** The examples, and the example of the README.
- **Stress.** The three new ceilings; a stop at every point; a population in which every candidate is invalid; a long run in which the engine and the outcome hold no more than their configuration allows.
- **Generators** are measured, and each expected value names its reference or is labeled as pinned, as in M1.
- **Measurements,** each held against its target or allowance: criterion 14 against 5%, with a first reading in unit 01, because it is the one target of the milestone and measures code of M1; criteria 15 and 18 are measured and stated, and have no target; the presets against the default allowance; the stress runs against the stress allowance.
- **What cannot be tested.** A changed floating-point environment is tested with the values that it gives, because gefe's tests do not change the environment. A thread that the system refuses is tested by a request that no system grants, which unit 01 found: a stack of a quarter of the address space, `1 << (usize::BITS - 2)` bytes. On Linux, on macOS and on Windows it returns an error and ends no process. The test holds that an error came back, and not which: Linux and macOS answer that a resource is lacking, and Windows that a parameter is wrong. The size is a whole number of pages, so the standard library does not round it: the largest `usize` is not used, because the rounding would pass the end of the type. The test with the request is for a target with pointers of 64 bits: with 32 bits the same expression is 1 GiB, which a system may grant. Under the interpreter of the gates the request is granted, on both of its targets, also on the one with pointers of 64 bits: the review of unit 01 tried it. So the test with the request is left out there. Beside the request, the path is tested by a private function that takes the result of the request: it is the test of the path where no request is refused, and of a refused thread at a place that the request cannot reach alone. **The tests with the private function are the ones that the matrix counts.** The test with the request is a test of its own and names no requirement: a flag leaves it out for a target with pointers of 32 bits, and a trace line stands only above a test that runs with every change. It shows one thing more than the others, that a refusal of a real system arrives as the error that the private function is given.

## Acceptance criteria

The criteria of the milestone. The plan holds the full text of each, and it is the text that counts: a short form here drops nothing of it.

| # | Criterion | Shown by |
|---|---|---|
| 1 | The example of the README runs a search over a real vector with a closure, in at most fifteen lines | The documentation test of `gefe`, and the test that counts its lines |
| 2 | No run without a seed and without limits | The example that must not compile; a test over every preset |
| 3 | Reports and outcome identical in sequence and on 1, 2, 3 and 8 threads, and with more threads than items, for every genotype | Tests of `gefe` for one genotype; the determinism tests of the joint tests for each |
| 4 | A stop request at every check, and a time limit on the test's clock, leave whole generations and `stopped`. A run stopped at `n` equals a run limited to `n`. A second request has no effect | Tests of `gefe`: `run`, in sequence and on threads |
| 5 | A count limit at the same check as a stop or a time limit ends as `completed` | The same |
| 6 | A panic in an evaluator is passed on, in sequence and on threads | The same |
| 7 | A changed floating-point environment ends the run with a system fault | Tests of `gefe`, with given values, in the driver, in a worker, and in the thread of the stated answers |
| 8 | Threads above the ceiling are refused; a refused thread is an error; no environment variable changes a report or an outcome | Tests of `gefe`; the joint test that starts a process |
| 9 | A run that would keep more reports than the history may hold is refused | Tests of `gefe`: `run` |
| 10 | A genotype outside its space is not evaluated, has the fault `infeasible`, and is counted | Tests of `gefe`: `space` |
| 11 | A permutation stays one under every operator. One-point crossover on one does not compile | Property tests of `gefe-ga`; the example that must not compile |
| 12 | Known optima over integer vectors and over permutations, from pinned seeds | The joint tests |
| 13 | The stress tests that need only the library | `gate.py stress`, and the stress tests of `gefe` |
| 14 | The pass that builds a report is at most 5% of the engine's time for a generation | `gate.py bench`, and the page of measurements |
| 15 | Parallel evaluation beside evaluation in sequence, for three costs | The same, and the guide |
| 16 | Stated answers are evaluated before the first generation, and an answer that differs starts no run. In M2 each example states an answer of its problem | Tests of `gefe`: `run`; the examples, and the example of the README. For the last sentence, see "Decided by the owner" |
| 17 | An evaluator that gives another answer the second time is found in the first batch, and each case of the record has a test | Tests of `gefe`: `run`, in sequence and on threads |
| 18 | The check evaluations change nothing that the search computes, and their cost is measured | The joint test against the same search driven with `step`; `gate.py bench` |
| 19 | The two counts of the outcome | Tests of `gefe`: `run`, in sequence and on threads. For the last sentence, see "Decided by the owner" |
| E1 | Whole, on the three platforms; a difference between them is in the table of platform differences | `push.yml` on the commit that the outcome names; the table, with what unit 01 finds about threads and their stacks |
| E2 | Rules | `gate.py rules`, `deny`, `nostd`, with the crate `gefe` in the checks (G2) |
| E3 | Tests from the design: every invariant, limit, fail-closed row and answer to a threat that M2 builds has a test that names it | The trace lines, the matrix, and the page of traced tests, for the six threats of "Security and operation" and the limits of "Limits" |
| E4 | Generators and references | The tests of the generators; the label of each expected value |
| E5 | Mutation testing, on the code that the milestone built or changed in the core layer, and on the code of `gefe` that enforces: the loop of the drivers with its refusals and its limits, the two checks, the placing of results, `InSpace`, and the checks of the builder. The gate runs on the whole of `gefe`, which is more than the rule asks: the crate is small, and a list of files in a gate is one more thing that has to be kept true | The report of `gate.py mutants` (G2, G4), recorded on the page of measurements beside the record of M1 |
| E6 | Limits | The table of limits; the tests of the refusals; criterion 13 |
| E7 | Measurements | The page of measurements; criteria 14, 15 and 18 |
| E8 | Documentation | `gate.py docs`; the guide; the changelog, which each unit extends |
| E9 | Design and code agree | The reviews; the additions A1 to A12 on the design pages |
| E10 | Traceability | The matrix, which the generator writes from the trace lines of each unit |
| E11 | Evidence | The review request of each unit |
| E12 | Review | The outcome of this RFC |
| E13 | A check first | Unit 01 |

## Units of work

| Unit | Content | Depends on | Criteria covered |
|---|---|---|---|
| 01 | The check first: the design of the drivers is read against working code, in the package of joint tests. Threads through the builder with a fixed stack, and a request that the system refuses; the driver's flag and a panic that is passed on; the check of the floating-point environment in a worker; the thread of the stated answers, which is started as a worker is; who evaluates the sample, in the two arrangements; the walk of the sample, measured with a mapping that often has no phenotype; what starting the threads of a batch costs; a first reading of criterion 14 | — | E13 |
| 02 | The gates: the marks of the interpreter (G1); the crate `gefe` as an empty library, in the checks and in the gates (G2) | 01 | E2; the fifth debt of M1 |
| 03 | The kernel: `Search::seed`, `Purpose::CheckSample`, `Evaluate::fault_in_front`; fault counts that can be added; `Debug` of the two errors of `gefe-core` | 02 | 10 and 17, in part |
| 04 | `gefe-ga`: integer vectors, permutations, arithmetic crossover, the Gaussian mutation by a share, `Space`, `SpacePart`; bounds as a range, also for `RealSpace`; `Debug` of `SpaceError` | 03 | 11 |
| 05 | `gefe`: the types and what they refuse. `RunOptions`, `Stop`, `Outcome`, `History`, `RunError`, `InSpace`; the exports of the facade | 03, 04 | 10 |
| 06 | `gefe`: `StatedAnswer`; the driver `run`, with the loop and the two checks | 05 | 4, 5, 6, 7, 9, 16, 17, 19, each in sequence; the first debt of M1 |
| 07 | `gefe`: `run_parallel`, with its tests under the interpreter; the table of platform differences | 06 | 6, 7, 8, 17 on threads; 3, 4, 5 and 19 on threads, for one genotype; invariant 8 on threads |
| 08 | `gefe`: the builder with `BuildError` and `GaError`, the presets, the prelude; the examples and the Quick Start | 07 | 1, 2 |
| 09 | Joint tests: across threads for every genotype, known optima, pinned runs, the test of the text of a pinned file, a driver beside `step`, the process with the variables | 08 | 3, 8, 12, 18 in part; the second debt of M1 |
| 10 | Benchmarks and stress runs (G3); the table of limits; the page of measurements, with a sentence on how it rounds | 09 | 13, 14, 15, 18; E6, E7; the third debt of M1 |
| 11 | The guide: a first search; genotypes and operators; limits and stopping; what reproducibility promises; a fitness function of one's own | 10 | E8 |
| 12 | Mutation testing on what the milestone built or changed, and what it finds (G4) | 11 | E5 |

- **A type comes with the unit that first uses it.** The lint gate refuses a private field that nothing reads and a private function that nothing calls. `StatedAnswer` is read by the driver alone, so unit 06 builds it, with the tests of what it refuses. The errors of the builder come with unit 08. `Outcome` and `History` have their readers in unit 05, and get what makes them in unit 06. No unit writes an `#[expect]` for code that a later unit will use.
- **Who builds, and who reads.** The development team builds each unit, and the architect reviews it, as [ADR-0035](../../docs/src/adr/0035-rfcs-handoffs-and-reviews.md) has it. Unit 04 follows unit 03: both change code of M1 that the joint tests and the benchmarks call, and one after the other they do not meet in a file.
- Units 02, 10 and 12 change things that are reviewed before they reach the main branch, as the table of "Tools and gates" names them. Their review requests name a commit that the main branch does not hold yet. So do the change of `Purpose` in unit 03 and the pinned files of unit 09.
- No other unit changes anything under `tools/` or under `.github/`. Where one finds that it has to, that change is reviewed first in the same way, and the review request says so.
- No other unit starts before 01 is approved, as the plan has it for a check first. The code of unit 01 is in the package of joint tests, of which the interpreter runs the pinned runs alone, so G1 still comes before any test that the interpreter runs. A difference that unit 01 finds changes the record through an ADR, and this RFC after it, before the unit that builds the point starts.
- The four debts of M1 that its outcome gives to this milestone are in units 02, 06, 09 and 10.

## Dependencies and risks

- **Other RFCs.** RFC 001, which is implemented.
- **Open decisions.** None of the design questions blocks M2: Q-47 is answered. The five points that were the owner's are decided, under "Open questions".
- **Third-party crates.** None at run time. `proptest` for the tests of `gefe`, at the version that the kernel uses.
- **R-17, R-35: scope and pace.** M1 took fifteen days with eleven units. M2 has twelve, of which six build code that users call.
- **R-02, R-26: the platforms differ.** Threads, their stacks and a refused thread are where they differ most. Unit 01 ran on the three platforms before anything was built on it. A request for a stack that no system grants returns an error on each, of another kind on Windows than on the two others, and ends no process. Not tried: a system that is out of threads, and a floating-point environment that was really changed.
- **The interpreter and threads.** A job of the interpreter takes about an hour on the slowest machine that was seen, against a mark of 90 minutes. Unit 02 makes the mark hold, and units 03 to 09 keep what they add under it short.
- **The target of criterion 14 has a first reading.** It measures code of M1, and unit 01 read it first: 0.5% to 0.8% of the engine's own time for a generation, at the three sizes, against a target of 5%. Unit 10 measures it for the record.
- **Hosted machines for macOS are scarce.** A push to the main branch asks for 25 jobs, six of them on macOS, and a job has waited more than an hour. The units are merged one at a time.
- **Who evaluates the sample was run by unit 01.** Both arrangements can be built as written, and "on another thread" of ADR-0037 holds in each.
- **Two ceilings are fixed with 0.1.0 before the file of a result exists:** the history and the stated answers. They start low for that reason, and the RFC of M3 is held to them.
- **The API is the first that users see.** A name that is wrong costs more after 0.1.0 than before. The review of unit 08 reads every public name against the glossary, and the release review of phase 1 reads the whole API again.

## Open questions

Two are open, and both are the architect's. Neither blocks a unit.

| Question | Who decides | Blocks |
|---|---|---|
| The stack size of a worker, the ceilings, the fixed number and the presets | The architect, on the measurements of unit 10 | Nothing: the provisional values are built with |
| Whether `run_parallel` asks that a genotype can be sent to a thread, beside shared. The check first showed that the workers of a batch do not need it, and that a pool would. A bound can be dropped after a release without breaking a program, and cannot be added | The architect, with the measurement of criterion 15 in unit 10, before the release review of the phase | Nothing: the bounds of this RFC are built with |

Two were decided on the check first, on 2026-12-31. The arrangement of the table under "Steps 5 and 6 on threads" evaluates the sample. And the request that a system refuses is a stack of `1 << (usize::BITS - 2)` bytes, the same on the three platforms, under "Testing and verification".

### Decided by the owner

Five points were the owner's. The owner decided each on 2026-12-30 as it was proposed, and asked that each be held once more against what a user can misread and against a mistake that passes without a sign. What that reading added stands in the last column.

| Point | Decision | What goes with it |
|---|---|---|
| The last sentence of criterion 19 | It holds for a run that completed a generation and was not stopped inside a batch. A run that completed none states zero check evaluations, as [ADR-0047](../../docs/src/adr/0047-the-check-sample.md) has it | The plan's criterion says so in its own text. The first line of the documentation of each count says what zero means: see "The outcome" |
| The last sentence of criterion 16, on the bundled problems | In M2 each example states an answer of its problem. The bundled problems come with M3, and state theirs there | The plan holds the sentence as a criterion of M3, so that it does not rest on a memory. The example of the README states an answer too |
| "For whatever reason" in ADR-0037 | It holds where each evaluator in front says so, and the list of what the checks do not find gets a line for one that does not pass the call on ([ADR-0048](../../docs/src/adr/0048-what-the-checks-do-not-find.md)) | The trait `Evaluate` says it in its first lines, and not only its method: see "Changes of the kernel". The guide carries the line with the list |
| "From the seed" in ADR-0037 | It stays. A search names its seed | A driver reads the seed once, and the outcome states it: see "The drivers" and "The outcome" |
| The sentence of a summary in ADR-0037, for a run that completed no generation | The RFC of M3 words it. M2 prints no summary | The plan's criterion of M3 on that sentence asks for it by name, and ADR-0048 records what the sentence must not say |

**What the same reading changed in this RFC,** beyond the five points: a pair of stated candidates differs where either has a fault; a whole variation after a crossover or a mutation is refused, and not taken in their place; the builder names its generation limit as the kernel does; `Started` runs itself, and a finished run gives its evaluator back; an error of a stated answer holds its own fields; the outcome states the seed; the bounds of a space are written as a range; and a chance for a whole genotype is named as one. Each is in its section above.

### What the reading of the development team changed

The development team read this RFC and its handoff as the commit `119aca2` has them, before acceptance, and named nine points. Each is decided in its section: the fault counts of an outcome, which the kernel could not give ("Changes of the kernel"); the width of a second evaluation, which is a difference or a refusal of `tell` and no point of its own (step 7); `StatedAnswer`, which moves to the unit of its first reader ("Units of work"); the errors of a batch that is empty or of another size, which were borrowed from the protocol and spoke to the wrong reader ("The drivers", "The errors"); `Debug` of an error, which is what a `main` prints ("The errors"); the thread of the stated answers ("Options, the stop handle and stated answers"); the order of the builder's checks, and the setting that a conflict names ("The builder and the presets"); a second call of `Started::run` with a handle that stays requested; and the order of evaluations in `run`, which A5 now names.

The team read the changed RFC a second time, as the commit `a8ee201` has it, confirmed that nothing stops a unit, and named three places. Two are decided in their sections: the order inside a step of the builder's checks, for what no constructor of the kernel orders; and the cases of a conflict of the engine that cannot occur through the builder, which no test is asked for. The third was a sentence of the handoff on the message for a fitness of a stated answer with another number of values, which `OrderDiffers` cannot give, since it holds no number of objectives. That showed the rule of the first round to be the wrong one. The case has an error of its own, `AnswerFitnessWidth`, as the team had proposed in its first reading, so that no message speaks of an order that was never compared.

### What a second read at the acceptance changed

The RFC was accepted on that confirmation. A second reader, who had written none of it, then read the accepted text against the code, against the design pages, and against what a user can misread. This subsection names what that read changed. The development team read it afterwards, as the commit `0cd106c` has it, and found nothing that stops a unit. One sentence was made exact on that reading: what the thread of the stated answers gives back, which also holds for a fitness of another width and names the candidate of a pair.

- **The stated answers of a run on threads** are evaluated on a thread that is started as a worker is, and not on the caller's: an evaluator that depends on its thread would otherwise pass both checks and be wrong without a sign ("Options, the stop handle and stated answers", the row "The thread"). The first round had put them on the caller's thread. That `run_parallel` makes no call of `evaluate` on the caller's thread is promised from the first release on ("Compatibility"), and the documentation of `run_parallel`, of `Ga::run_parallel` and the guide say that the stack of a worker holds for the stated answers too.
- **`Debug` of an error** names the type with the variant, and a variant that only holds another error shows that error ("The errors"). The documentation of each error says that `Debug` shows the message, and how what the error holds is read.
- **Names:** `StatedAnswerWidth` for what was `AnswerWidth`, beside `AnswerFitnessWidth`, which holds the fitness that came back; `given` for the size of a batch in `BatchSizeDiffers`, as a number of 64 bits; `FaultCounts::zero()` for the public value of no faults.
- **The builder:** the number of parents of a variation is checked with the engine, in step 2; the limits of step 5 have a stated order; after `variation` an earlier part is not checked; and a conflict of `parents` with `population` names `population` where the variation is a crossover and a mutation, since no crossover could mend it.
- **`Search::tell`** says in its documentation that a driver tells an empty list to a search which gave an empty batch where one was due.

Three things that the same read proposed were not taken. One error for a fitness of another width in a batch and in a stated answer: in a batch the kernel's check stays the one check, and the search gives the batch again. A derived form of `Debug` behind the alternate flag: two forms of one trait would be one more thing to explain, and the fields are public. A second reader on `BuildError` for the other setting of a conflict: the message names it, the error can get the method later without breaking a program, and no caller has asked to match on it.

### What the check first found

Unit 01 tried the design of the drivers against working code, as the commit `5ec275a` has it, on Linux, macOS and Windows. No point of the design was found that cannot be built as written. What it found, and what was decided on it:

- **A scope does not wait for the end of its threads.** Each handle is joined ("Steps 5 and 6 on threads").
- **The item of a panic is known only where the panic is caught,** so a worker catches it around the evaluation, and the driver passes it on. The threads of a driver get names (the same place). The names were not part of what the unit tried.
- **The request that a system refuses** is the same on the three platforms, and the kind of the error is not ("Testing and verification").
- **Both arrangements of the second evaluations can be built,** and the one of the table stays ("The drivers").
- **The stack of a thread where no size is given** is 2 MiB on the three platforms, which is the provisional value of `WORKER_STACK`. A thread of gefe's states its size, so the variable `RUST_MIN_STACK` does not reach it.
- **The bounds of `run_parallel` hold:** a genotype that can be shared between threads and not sent to one is evaluated by the workers and by the thread of the stated answers.

Three measurements, on the builder's machine alone: an AMD Ryzen 9 9950X with 16 cores and 32 threads, under Linux, with other work beside it, on 2026-12-31. A figure is compared only with one that was taken beside it.

| Measured | Figure | What follows |
|---|---|---|
| The walk of the sample, for each candidate that it looks at | About 20 ns, nearly all of it the look at the stop request and at the clock. A walk that finds no candidate in a batch of 1,000 takes 20.6 µs, which is 6.8% of the engine's own time for a generation of that size; in a batch of 10,000, 205 µs and 6.3% | The rule stays: a look before each candidate. Such a batch evaluates nothing. The walk of a later batch in which one candidate in a hundred has a phenotype takes 4 µs |
| Starting and joining the threads of a batch | 17 µs for one thread, 80 µs for 8, 148 µs for 16, 372 µs for 32, 14.6 ms for 1,024: between 9 and 17 µs for each thread | Beside an evaluator that costs less than a microsecond this is more than the evaluations of a small batch: the engine's own time for a generation of 1,000 is 304 µs. A pool stays out of this milestone ("Scope"). The bounds that the unit tried give one more reason: in code that the code policies admit, threads that outlive a batch cannot borrow it, so a pool would copy each batch and ask that a genotype can be sent to a thread, where the workers of a batch ask only that it can be shared. Whether the signature asks for that now is under "Open questions". Criterion 15 measures from which cost of a batch a run on threads pays, and the guide says it |
| Criterion 14, a first reading: the pass that builds a report | 0.5% to 0.8% of the engine's own time for a generation, at 100, 1,000 and 10,000 | Under the target of 5%. Unit 10 measures it for the record |

Not tried by the unit: a floating-point environment that was really changed, which needs code that the code policies exclude; a system that is out of threads; and the measurements on macOS and on Windows.

## Outcome

Written by the architect when the milestone ends.
