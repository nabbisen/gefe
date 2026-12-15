# ADR-0040: A NaN result of a math function is compared as a NaN

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Owner. Decided on 2026-12-15, as the architect recommended: a NaN result of `sqrt` and `ln` is compared as a NaN, and every other result bit for bit
- **Requirements:** REP-14, VER-22
- **Related:** D-03, D-13; [ADR-0009](0009-numerics.md), [ADR-0028](0028-testing-strategy.md); [Representations and Evaluation](../design/representations.md#numbers); [Implementation Plan](../project/implementation-plan.md)
- **Supersedes in part:** [ADR-0009](0009-numerics.md): the sentence that the tests of `gefe-math` compare each function with its reference bit for bit, as far as it concerns a result that is a NaN

## Context

[ADR-0009](0009-numerics.md) has gefe compute its math functions in software, so that a result is the same on every platform. It has the tests compare each function with the crate that the code is carried from, bit for bit. The plan made that an acceptance criterion of the milestone that builds the first two functions: each "returns the bits of its pinned reference".

For one kind of result this cannot be held. For some arguments a function returns a NaN: the square root and the logarithm of a number below zero, and either function of a NaN. A NaN has a sign and a payload, and so many bit patterns. Three facts make those bits unfit for a comparison:

- Rust does not promise the bits of a NaN that an operation makes. The compiler may compute an expression when it compiles, and the result can differ in those bits from what the processor computes when the program runs.
- Processors differ. The NaN that an invalid operation makes has its sign bit set on one family of the supported platforms, and cleared on another.
- The interpreter that runs the tests for other byte orders and word sizes may vary these bits.

So a test that compares the bits of a NaN can fail on one platform, or in one kind of build, while the function is right. The danger of such a test is larger than the test: a comparison that fails without a defect invites a tolerance, and a tolerance spreads to results where it hides one.

The wording of a criterion is the owner's. The architect put the question when the first handoff was written, with a recommendation.

## Decision

1. **A result of `sqrt` or `ln` that is a NaN is compared as a NaN.** The test holds that the reference returns a NaN for the same argument, and nothing about its bits.
2. **Every other result is compared bit for bit**, as before: every number, a zero of either sign, and an infinity of either sign.
3. **Whether a result is a NaN is part of the reproducibility promise. Which NaN it is, is not.** The documentation of each function says so.
4. **This is the whole exception.** It holds for a result that is a NaN, and for nothing else. No test of `gefe-math` compares within a tolerance.
5. **A function that is added later** meets the same three facts, and the architect recommends the same rule for it. The criterion of the milestone that adds a function is the owner's as well: the rule holds for that function when the owner has confirmed it with that criterion. Until then the criterion stands as it is written.

## Options considered

- **Compare a NaN as a NaN.** Chosen. It is what can be held on every platform and in every build, and it loses nothing that a result carries.
- **Compare the bits of a NaN on each platform with the reference on the same platform.** It holds for a processor, and not for the compiler or the interpreter, which may give the function and its reference different bits in one run.
- **Make the NaN canonical:** each function returns one fixed NaN where its origin returns any. The bits of a result would then be fixed in every case. The reference still returns what its platform gives, so the comparison with it needs the same exception. The carried code would differ from its origin for a value that nothing reads.
- **Leave the criterion, and let the unit meet it as it can.** The first failure on another platform would be settled under pressure, by whoever met it.

## Consequences

- Nothing of a result is lost. No NaN reaches a fitness, a report or an artifact: `Fitness::new` refuses it, built-in evaluation ends at the first one with the fault `undefined`, and no number that is written is a NaN ([ADR-0009](0009-numerics.md)).
- A user's own evaluator that calls these functions gets a NaN where the origin gives one, on every platform. Code that reads the bits of that NaN can see a difference between platforms. The documentation of the functions says that these bits are not promised.
- The first acceptance criterion of the milestone that builds `sqrt` and `ln` carries the exception in its text.
- The sentence of [ADR-0009](0009-numerics.md) on the tests stands for every result that is a number.

## How it could be misread

- **As a tolerance.** It is none. A number is compared by its bits, and two numbers that differ in the last bit are different.
- **As "a NaN may be anything".** The test holds that the function returns a NaN exactly where its reference does. A function that returned a number there, or a NaN where the reference returns a number, fails.
- **As a rule for every function already.** The owner decided it for the first two. Point 5 says how it reaches the others.

## Open points

None.
