# Unit 001/04 — Random streams

## Purpose

Seeds, keys, streams and the sampling routines, with the type of a chance and the error type of settings. Afterwards every random choice of gefe has one explicit source, held word for word to a reference.

## Background

`gefe-math` has `sqrt` and `ln`, which `normal` needs. `gefe-core` is an empty library that depends on `gefe-math`.

The construction is part of the reproducibility promise. Changing any line of it changes every result that gefe will ever compute, so it is built exactly as the tables define it, and reviewed before it reaches the main branch.

## RFC and requirements

- RFC 001, sections "Random streams" and "Errors". Core Model, section "Random streams" with its three tables.
- Acceptance criterion 3 of M1. Rule E4.
- Requirement rows: REP-03, REP-04, REP-10, REP-11, REP-13, ENG-14, ENG-15, SAF-22, VER-20, VER-22.
- Records: ADR-0006, ADR-0008, ADR-0009.
- Threat: TH-23.

## What changes

`crates/gefe-core/`: the modules `rng`, `purpose`, `probability` and `error`, each with its tests; the test-only module with the configuration of the property tests; the manifest, with `gefe-math` as its dependency, and with `chacha20` and `proptest` as dependencies of development. `Cargo.lock`. The page for contributors: the entry of `chacha20`. `CHANGELOG.md`.

**Reviewed before the main branch: yes.** The unit builds the generator.

## What must not change

As in the README. `gefe-math` is not changed.

## Required implementation

Data structures first.

1. **`Seed`**: `pub struct Seed(pub u64)`, written `Seed(42)`.
2. **`RootKey`** and **`Key`**: 256 bits each. `RootKey`: `from_seed`, `from_digest`, `for_purpose(&self, purpose)`; it has no stream and no child by a number. `Key`: `derive(&self, label)`, `stream(self)`. Neither is `Clone` or `Copy`.
3. **`Rng`**: a key, a block counter and one buffered block. Neither `Clone` nor `Copy`. The routines `next_u64`, `below`, `index`, `pick`, `unit`, `chance`, `normal` and `shuffle`, each as its row of the table "Sampling" defines it.
4. **The block function**: ChaCha with 8 rounds, private, with the layout of its sixteen input words as the Core Model gives it. The four domain values are constants with names: of a stream, of a child, of the root key of a seed, of the root key of a digest.
5. **`Purpose`**: an enumeration with the six purposes, not exhaustive, with the labels of the RFC as the numbers of its variants: `as u64` gives the label of a purpose, and not the place of its variant in the list. No number converts to a purpose.
6. **`Probability`**: `ZERO`, `HALF`, `ONE`, `new`, `get`. `Copy`.
7. **`ConfigError`**: the eight variants of the RFC. The enumeration and each variant are non-exhaustive. `Display`, with a message that says what to do, and `core::error::Error`. One function for each variant builds it, named like the variant in lower case with underscores, with the fields in their order: another crate cannot build such a variant otherwise.
8. **The two conversions** that the RFC names under "Where a lint is silenced", in `index` and in `unit`: each with `#[expect]` and its reason, on the one expression.

What holds for every public type of the RFC holds here: `Debug` for each, and `#[must_use]` where a value is returned and nothing else is done.

## Required tests

- **Regression, against `chacha20`, word for word** (`// trace: REP-10 TH-23`): the stream of a key equals the output of the reference, for many keys and over long streams. The numbers of keys and of words are stated in the test.
- **The derivation, against its definition:** the root key of a seed and of a digest, the key of a purpose, and `derive`, each computed a second time in the test from the block function of the reference. The test writes the four domain values and the six labels as numbers of its own: it takes none of them from the code that it tests.
- **Known answers** (`// trace: REP-10`): words that are written out in the test. The block of a key of zeros, which is the published vector of the function with 8 rounds; and for one seed the root key, the first draws of a stream, and the first draws of a stream three levels down. They were computed by an implementation that is neither the code nor the reference, and say what the promise is in numbers: a change of the reference, or of both together, cannot move them.
- **A seed and a digest give different keys:** the digest that holds the bytes of a seed does not give the key of that seed, and the digest that holds the words of a key gives no child of that key.
- **Each sampling routine against its definition**, computed a second way in the test:
  - `next_u64`: two words, the first as the low half.
  - `below`: with bounds above 32 bits, with the largest bound, and with bounds that force a draw to be repeated. The result is below the bound, for every bound.
  - `index`: equals `below`, computed in 64 bits.
  - `pick`: nothing for an empty slice, and then nothing is drawn.
  - `unit`: in the half-open interval, from the upper 53 bits.
  - `chance`: never for 0, always for 1, and one draw in every case; decided by "strictly below", also for a probability that lies between two values that `unit` can give, and for the smallest one above 0.
  - `normal`: the polar method with the functions of `gefe-math`, one value for each call; a pair is taken at the largest sum of squares below 1.
  - `shuffle`: a permutation, by the stated order of swaps.
- **Properties** (`// trace: REP-11`): a derived stream depends on its label only; two keys from different labels give different streams; deriving the same label twice gives the same stream.
- **The generator of seeds, labels and bounds** (`// trace: VER-20`): a test counts what it produces, and fails without values above 32 bits, the largest value, and bounds for which a draw is refused and repeated. It also holds the spread of what a class gives, as the tests of `gefe-math` do: a class that is lost fails, and so does one that is narrowed to a few values or to a part of its range.
- **`Probability`** (`// trace: ENG-15`): each row of the table of refusals that concerns it, with the variant and the field; 0 and 1 are accepted; a NaN, an infinity, a value below 0 and one above 1 are refused.
- **`ConfigError`**: each variant has a message, and no message is empty. Each function that builds a variant gives that variant, with the fields as they were passed.
- **`Send` and `Sync`**: the one test of the crate, with the public types of this unit.
- **What the types refuse:** a test that asks the compiler shows that `RootKey`, `Key` and `Rng` are neither `Clone` nor `Copy`. Examples that must not compile, each beside a twin that compiles: a key that is used after its stream was made; a match on `Purpose` and one on `ConfigError` without a last arm; a variant of `ConfigError` that is written out.
- **From another crate:** each purpose as a number is its label.
- **Under the interpreter**, the numbers of keys and of words are lower, and the test states them.

## Required documentation

The API documentation of every item. For `Key`: that a key makes one stream, and how a run is repeated. For each routine: its definition in one sentence, and how many draws it takes where that is fixed. For `Probability`: why a chance is a type.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 3. The generator returns the words of its pinned reference, for many keys and over long streams. Each sampling routine is tested against its definition, with bounds above 32 bits and with bounds that force a draw to be repeated | `python3 tools/gate.py test`: the tests of the module `rng`, and the test of the generator of bounds |
| The rows of the table of refusals for a probability | `python3 tools/gate.py test` |
| The crate builds without the standard library and without a dependency at run time | `python3 tools/gate.py nostd`, `rules` |

## Prohibited shortcuts

As in the README, and: no generator from a crate at run time; no global, no thread-local and no seed from a clock; no modulo in the place of the rule of `below`; no second way to make a stream.

## Modules and boundaries

As in the README. `Probability` and `ConfigError` are in modules of their own, because later units of this crate use them.

## Compatibility

As in the README. Every line of this unit is part of the reproducibility promise.

## Security

Threat TH-23. A seed is no secret. Nothing here reads a clock, the environment or a thread.

## Known risks

- A test of a stream past the first 2^32 blocks cannot run in reasonable time. The carry into the second counter word is then tested on the block function with a given counter, and the request says so.
- The trial of stage S3 left mutants of the generator alive in the branch that repeats a draw, with a weak generator of bounds. The generator of bounds of this unit is built against that.

## Required evidence

As in the README, and: the version of `chacha20` that is proposed, with its features and its tree of packages; the numbers of keys and words that were compared.

## Form of the review request

As in the README. The request names a commit that the main branch does not hold yet.
