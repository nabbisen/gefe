# Unit 001/03 — `gefe-math`

## Purpose

The square root and the natural logarithm in software, and the check of the floating-point environment. Afterwards the generator can draw a normal value with functions whose bits are the same on every platform.

## Background

`gefe-math` exists as an empty library. It depends on nothing. The functions are carried from the `libm` crate, which is also their reference in the tests.

This is the first unit with tests. It sets up the configuration of the property tests that every later unit copies, and it is the first to run the generator of the documentation for its trace lines.

**The review of this unit waits for the owner's answer to one open question of the RFC:** whether a result that is a NaN is compared as a NaN. The RFC proposes it, and this unit is written to the proposal. Work on the unit does not wait.

## RFC and requirements

- RFC 001, sections "`gefe-math`", "The workspace" for the dependencies, and "Tests, and how they are traced".
- Acceptance criteria 1 and 2 of M1. Rule E4.
- Requirement rows: REP-14, REP-15, SAF-22, QLT-08, VER-20, VER-22.
- Records: ADR-0009, ADR-0018, ADR-0028, ADR-0029, ADR-0030.
- Threats: TH-43, TH-48.

## What changes

`crates/gefe-math/`: the modules `sqrt`, `ln` and `float_environment`, each with its tests; `CARRIED.md`; the manifest, with `libm` and `proptest` as dependencies of development. `Cargo.lock`. `NOTICE`. The page for contributors: the entry of each of the two dependencies. `CHANGELOG.md`.

Reviewed before the main branch: no.

## What must not change

As in the README.

## Required implementation

1. **`pub fn sqrt(x: f64) -> f64`** and **`pub fn ln(x: f64) -> f64`**, ported from `libm` at the exact version that the manifest pins. The port has no `unsafe`, no code that is chosen by platform, and no method of the forbidden list. It keeps the structure of its origin, so that the two can be read side by side.
2. **`pub fn float_environment_is_default() -> bool`**, from two private functions: one computes five results from values that pass through `core::hint::black_box`, and one decides from five results.
3. **`CARRIED.md`**: for each carried file its origin, the version, the license and the date. Each carried file keeps its notices, and `NOTICE` names the origin.
4. **The dependencies of development**: `libm` at an exact version, and `proptest`, each without its default features and with the features that are used named one by one. Propose the newest version of each that builds with the minimum Rust version.
5. **The configuration of the property tests**: one test-only module, `property_config` in `src/property_config.rs`, that sets every value itself, with a fixed seed for each test, the fresh seed under the flag `gefe_fresh_seeds`, a stated number of cases, a lower stated number under the interpreter, and no file of earlier failures. Under the flag, the seed is the library's own random one, and nothing of gefe reads a clock for it. Every package that has property tests holds this file as the same text, and the check of unit 01 compares the copies.

## Required tests

- **Regression, against `libm`, bit for bit** (`// trace: REP-14 TH-43`): each function on a fixed table of special values. For both: zero of both signs, the infinities, a NaN, the smallest and the largest subnormal, the smallest and the largest normal number, 1, and the neighbors of 1. For `sqrt`: negative numbers, perfect squares, and values whose root is rounded up and down. For `ln`: negative numbers, powers of two, and values next to 1 on both sides.
- **Property, against `libm`, bit for bit:** each function on generated arguments, whose number the test states.
- **The generator of numbers** (`// trace: VER-20`): a test counts what it produces, and fails without zero of both signs, the smallest and the largest magnitudes, values next to a boundary of the domain, the infinities and a NaN.
- **The decision of the environment check, with given values** (`// trace: REP-15 TH-48`): the five results of the default environment give `true`; each set of five in which one result is another gives `false`.
- **The check itself** returns `true`, in a debug and in a release build.

Each expected value names `libm` as its reference. A result that is a NaN is compared as a NaN: the reference returns a NaN too. Every other result is compared bit for bit. The RFC gives the reason under "`gefe-math`".

## Required documentation

The API documentation of the three items: for each function, what it returns for each kind of argument, in a table: for `sqrt`, a zero of either sign gives itself, a number below zero a NaN, positive infinity itself; for `ln`, a zero of either sign gives negative infinity, a number below zero a NaN, positive infinity itself; and a NaN gives a NaN for both. A result that is a number is the same bits on every platform. The sign and the payload of a NaN are not promised. For the check: what it can show, and what it cannot.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 1. Each function of `gefe-math` returns the bits of its pinned reference, on a table of special values and on generated arguments whose number the test states. A NaN is compared as a NaN, as the RFC reads this criterion | `python3 tools/gate.py test` |
| 2. The check of the floating-point environment passes, in a debug and in a release build. Its decision is tested with given values | `python3 tools/gate.py test`. On the three platforms once unit 02 is approved |
| The crate still builds without the standard library and without a dependency at run time | `python3 tools/gate.py nostd`, `rules` |

## Prohibited shortcuts

As in the README, and: no comparison within a tolerance, and no result but a NaN that is compared otherwise than by its bits; no call of a math function of the platform, in the crate or as a reference; no change of the environment in a test.

## Modules and boundaries

As in the README. The two private functions of the check stay private: the tests beside the code reach them.

## Compatibility

As in the README. The bits of the two functions are part of the reproducibility promise.

## Security

Threats TH-43 and TH-48.

## Known risks

- Whether `proptest` can be kept from reading the environment was not tried. In the copy of version 1.12.0 that the architect read, a configuration takes its defaults from variables named `PROPTEST_…`, it has a setting `rng_seed` that is random or a fixed number, and the crate states the minimum Rust version 1.88. Confirm each for the version that is proposed, and report it: the gates pass a fixed list of variables on in any case.
- In the copy of `libm` 0.2.16 that the architect read, the default feature `arch` lets the crate use routines of the processor. The reference is taken without default features for that reason.
- A comparison of NaN results by their bits would fail on some platform or in some build, and would then tempt a tolerance elsewhere. The rule above is the whole exception: it holds for a NaN, and for nothing else.
- A fused multiply-add would change a result. The port has none, and the lint that recommends one stays off.

## Required evidence

As in the README, and: the two generated pages as the generator wrote them; the versions of `libm` and `proptest` that are proposed, with the features and the tree of packages that each brings; the number of generated arguments; what was found about `proptest` and the environment.

## Form of the review request

As in the README.
