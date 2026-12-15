# ADR-0009: Numerics

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-13, in part. The rest is in [ADR-0010](0010-expression-language.md)
- **Requirements:** EVL-01, EVL-05, REP-13, REP-14, QLT-05
- **Related:** D-03, D-06; [ADR-0018](0018-dependencies-and-features.md); [Representations and Evaluation](../design/representations.md#numbers)
- **Superseded in part by:** [ADR-0040](0040-nan-results.md): a result of `sqrt` or `ln` that is a NaN is compared as a NaN, and not by its bits. Every other result is compared bit for bit, as this record has it

## Context

The owner's reproducibility promise covers every supported platform (D-03), and it requires that math functions are computed in software (REP-14): the platform's functions gave different results in two builds on one machine (Initial Investigation, check 9).

The core layer builds without the standard library (D-06) and without `unsafe`.

**Verified.**

- Without the standard library, stable Rust offers no `sqrt`, `floor`, `trunc` or `powi` for `f64`, and no fused multiply-add. It offers `abs`, `copysign`, `is_finite`, `total_cmp` and `to_bits` ([Architecture](../design/architecture.md#evidence), check 1).
- The processor's square-root instruction cannot be reached without `unsafe` or a build setting (check 2).
- A square root computed in software took 7.1 ns against 1.4 ns for the processor's, and both gave the same results on every input of the test (check 8).
- Over whole evaluations, computing every function in software cost between 1.13 and 1.44 times the platform's functions, depending on the functions used. With arithmetic alone there was no difference (check 6).
- The `libm` crate, version 0.2.16, is under the MIT license, has a build script, and has 61 lines that mention `unsafe` (check 15).

## Decision

### The number type

Every number that takes part in a result is an `f64`. There is no generic float type and no `f32` variant.

### Operations

1. **Arithmetic is IEEE 754 double precision**: addition, subtraction, multiplication, division, comparison. Each has one exact result under that standard. The known exception among Rust's targets is named under Consequences.
2. **Every other function comes from `gefe-math`**: square root, rounding functions, exponential, logarithm, trigonometric and hyperbolic functions, power. They are computed in software, with integer and IEEE arithmetic only, so they give the same bits on every platform.
3. **Nothing is fused or reordered.** No fused multiply-add, and no build setting that lets the compiler change floating-point arithmetic.
4. **Sums are taken in a fixed order**, the order of the data. A sum is never split across threads.
5. **Minimum and maximum are one comparison each**, written out. The platform's functions leave the sign of a zero result open, and a comparison does not.

### `gefe-math`

- The crate carries its code. The functions are ported from the `libm` crate, which descends from the math libraries of musl and FreeBSD. They are rewritten where needed so that the crate contains no `unsafe`, no build script and no code that is chosen by platform.
- Every carried file keeps its copyright notice, and `NOTICE` names the origin. The license of each file is checked when it is taken in.
- The crate holds only the functions that gefe uses. The first set is about 2,300 lines in the crate they come from.
- Tests compare each function with the `libm` crate, pinned to an exact version as a development dependency, bit for bit, over special values and large sets of inputs.
- The same functions are public, so that a user's evaluator can stay inside the promise (REP-14).

The promise is "the same result everywhere". It is not "the correctly rounded result": like the libraries they come from, the functions can differ from the exact value in the last bit.

### Values that are not finite

1. **A fitness is finite** ([ADR-0007](0007-fitness-and-ordering.md)).
2. **Built-in evaluation is finite at every step.** The first value that is NaN or infinite ends the evaluation of the candidate with the fault `undefined` ([ADR-0010](0010-expression-language.md)).
3. **No operation is redefined to avoid this.** Division by zero is not given a value.

### Numbers as text

A number written to an artifact reads back to the same bits. gefe writes the shortest decimal form that does so, and never writes NaN or an infinity, because neither can occur in an artifact. A test checks the round trip for every format.

### Integers

A size, a count or an index that is computed from input uses checked or saturating arithmetic ([ADR-0029](0029-code-policies.md)). An index is computed in 64 bits where a result depends on it, so that 32-bit and 64-bit platforms agree.

## Options considered

For the math functions:

1. **The platform's functions, through the standard library.** Fastest, nothing to maintain. Results differ between platforms and builds, and the core layer cannot use the standard library.
2. **The `libm` crate as a dependency, pinned exactly.** Maintained by others. An exact pin in a library forces that version on every user, and fails to resolve when another crate in the user's build asks for a newer one. The crate also brings `unsafe` code and a build script into the core layer.
3. **The same crate, with a version range.** Resolves. A new version can then change gefe's results without gefe changing.
4. **Carried code.** Chosen. Results change only when gefe changes them. The cost is maintenance of the carried functions, and a second license in one crate.
5. **Functions written from scratch.** No second license. A large piece of numerical work with its own risk of error, for no gain in results.

For the square root: the processor's instruction gives the same result as software, since IEEE 754 fixes the result exactly, and it is five times faster. It cannot be used today within the rules of the core layer. It becomes available when the corresponding functions of `core` are stable, and results do not change when it is adopted.

For a second float type: a generic `f32`/`f64` design doubles the test surface of every numeric rule on this page. No requirement asks for it.

## Consequences

- Built-in evaluation is slower than it could be: up to 1.44 times in the measurement, for expressions made mostly of function calls. The owner's order of priorities puts reproducibility before performance.
- `gefe-math` is the one crate whose license expression is not Apache-2.0 alone. The project's license does not change.
- A platform where `f64` arithmetic itself is not IEEE 754 double precision, such as 32-bit x86 without SSE2, is not covered. The promise is published for a platform only when tests on it show the same results (D-03).
- A user's evaluator that calls the standard library's `sin` leaves the promise. The documentation of every entry point says so, and points to `gefe-math`.

## How it could be misread

- **"Computed in software" as "more accurate".** It means "the same everywhere". The documentation of `gefe-math` states the difference in its first paragraph.
- **A result that differs from another tool's in the last digits.** Expected: another tool uses another library. The reference documentation says which functions gefe uses.
- **Division by zero as a crash or a silent zero.** It is neither: the candidate is invalid, and counted as `undefined`.

## Open points

- The license expression of `gefe-math` is set when the crate is created. It is recorded as risk R-29 and reported to the owner, because the owner's rules name one license.
- Results were compared on x86-64 only. Other architectures are compared when CI has them (D-09).
