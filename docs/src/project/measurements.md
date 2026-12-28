# Measurements

*Started with unit 001/10 of [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/accepted/001-kernel.md), on 2026-12-26. It holds the first measurements of gefe. A claim about speed rests on a benchmark of the repository, and on a result of it that this page records (QLT-03, [ADR-0032](../adr/0032-measurement-and-allowances.md)). No target is set yet: the first measurements are the baseline.*

## How they are taken

The benchmarks are the programs of the package `benches`. `python3 tools/gate.py bench` builds them in a release build and runs each. A workload is run 3 times to warm up, and then 11 times under the clock. The result is the median of the 11 times, and the spread is the lowest and the highest of them. The time of one operation is the median divided by the number of operations of a run: it is rounded up for code of gefe, and down for code of the platform that gefe is compared with.

| | |
|---|---|
| Commit | `f88c399` |
| Date | 2026-12-27 |
| Compiler | rustc 1.100.1 |
| Machine | A desktop computer with an AMD Ryzen 9 9950X, of 16 cores and 32 threads, and about 60 GiB of memory; Linux on x86-64 |
| Conditions | Under the guard for heavy runs: at the lowest priority, on half of the processors. Started when no compiler ran and, over the ten seconds before, 2.2 of the 32 threads were busy; other programs stayed at work beside the run. No run was void, and the highest temperature of the processor was 83 °C |

## The generator

| Workload | Operations in a run | Median, ns | Lowest, ns | Highest, ns | ns per operation |
|---|---:|---:|---:|---:|---:|
| A 64-bit draw, `Rng::next_u64` | 10,000,000 | 36,422,523 | 36,109,264 | 36,794,348 | 3.643 |
| A bounded draw below 1,000, `Rng::below` | 10,000,000 | 57,772,984 | 57,476,328 | 58,348,293 | 5.778 |

## The square root and the logarithm

Every value goes through `black_box` before the function and after it, so that the compiler computes each by itself. The values are 4,096 numbers above 0 and at most 1,000, the same for all four.

| Workload | Operations in a run | Median, ns | Lowest, ns | Highest, ns | ns per operation |
|---|---:|---:|---:|---:|---:|
| `gefe_math::sqrt` | 1,048,576 | 6,027,118 | 6,005,364 | 6,273,819 | 5.748 |
| The square root of the platform | 1,048,576 | 1,663,376 | 1,498,380 | 1,752,200 | 1.586 |
| `gefe_math::ln` | 1,048,576 | 4,313,165 | 4,305,686 | 4,316,704 | 4.114 |
| The logarithm of the platform | 1,048,576 | 1,949,235 | 1,945,265 | 1,978,570 | 1.858 |

gefe's square root takes about 3.7 times as long as the platform's here, and its logarithm about 2.3 times, both rounded up. gefe calls neither of the platform's functions, because their results differ between platforms ([ADR-0009](../adr/0009-numerics.md)).

## The engine

The engine's own time for each individual and generation, with an evaluator that returns the first value of a genotype. The settings are the base of the stress runs: generational with one elite, a tournament of 2, real vectors of length 10, one-point crossover at a chance of 0.9 and Gaussian mutation at a chance of 0.1 for each position, with a `sigma` of 0.5. One timed run builds the engine and drives it with `step` through generations 0 to 10, and its time is divided by the number of evaluations of the run, so **the building of the engine and of the first population is in the figure.**

| Workload | Operations in a run | Median, ns | Lowest, ns | Highest, ns | ns per operation |
|---|---:|---:|---:|---:|---:|
| Population 100 | 1,090 | 280,707 | 275,022 | 307,725 | 257.530 |
| Population 1,000 | 10,990 | 3,114,939 | 3,065,595 | 3,323,123 | 283.434 |
| Population 10,000 | 109,990 | 35,440,401 | 34,753,702 | 36,422,493 | 322.215 |

## Against the measurements of stage S2

Stage S2 measured the generator and the square root ([Architecture](../design/architecture.md#evidence)). A first result that is worse than that by more than half is examined before the milestone is accepted.

| What | Stage S2 | Here | Here against S2 |
|---|---:|---:|---|
| A 64-bit value | 4.2 ns | 3.643 ns | Faster |
| A bounded draw | 4.0 ns | 5.778 ns | 46 % slower |
| The square root of gefe | 7.1 ns | 5.748 ns | Faster |
| The square root of the processor | 1.4 ns | 1.586 ns | 14 % slower |

None is worse by more than half. The bounded draw is the nearest to that line, and **the figure of stage S2 for it is no baseline.** It is the time of one loop of 20 million draws that ran once, without a warm-up, after the loop for the 64-bit values in the same program, on a machine under other load, with a bound of 1,000 that the compiler saw ([Architecture](../design/architecture.md#evidence), check 4). It gave 3.98 ns for a bounded draw and 4.16 ns for a 64-bit value. A bounded draw takes a 64-bit value first, and then multiplies and compares, so the figure is below the cost of a part of what it measures. The method of the bounded draw is the same today as then. **The baseline for a bounded draw is the first result here, 5.8 ns.**

Neither of two guesses at the difference changed the time of a bounded draw, which stayed at about 5.8 ns: hiding the bound from the compiler once for a run, in the place of once for each draw, and building with link-time optimization. The review of these measurements also drew with the bound in sight of the compiler, as stage S2 had it: 5.78 ns, beside 5.84 ns for the draw as the benchmark makes it, in the same run.

## The output

The lines of JSON of the run above, one for each workload, and the last line of the gate:

```text
{"benchmark":"engine","workload":"population_100","operations":1090,"runs":11,"median_ns":280707,"lowest_ns":275022,"highest_ns":307725,"ns_per_operation":257.530}
{"benchmark":"engine","workload":"population_1000","operations":10990,"runs":11,"median_ns":3114939,"lowest_ns":3065595,"highest_ns":3323123,"ns_per_operation":283.434}
{"benchmark":"engine","workload":"population_10000","operations":109990,"runs":11,"median_ns":35440401,"lowest_ns":34753702,"highest_ns":36422493,"ns_per_operation":322.215}
{"benchmark":"math","workload":"sqrt","operations":1048576,"runs":11,"median_ns":6027118,"lowest_ns":6005364,"highest_ns":6273819,"ns_per_operation":5.748}
{"benchmark":"math","workload":"sqrt_of_the_platform","operations":1048576,"runs":11,"median_ns":1663376,"lowest_ns":1498380,"highest_ns":1752200,"ns_per_operation":1.586}
{"benchmark":"math","workload":"ln","operations":1048576,"runs":11,"median_ns":4313165,"lowest_ns":4305686,"highest_ns":4316704,"ns_per_operation":4.114}
{"benchmark":"math","workload":"ln_of_the_platform","operations":1048576,"runs":11,"median_ns":1949235,"lowest_ns":1945265,"highest_ns":1978570,"ns_per_operation":1.858}
{"benchmark":"rng","workload":"next_u64","operations":10000000,"runs":11,"median_ns":36422523,"lowest_ns":36109264,"highest_ns":36794348,"ns_per_operation":3.643}
{"benchmark":"rng","workload":"below_1000","operations":10000000,"runs":11,"median_ns":57772984,"lowest_ns":57476328,"highest_ns":58348293,"ns_per_operation":5.778}
gate bench: PASSED | commit f88c399af750 | rustc 1.100.1 (20ddd0171 2026-11-25) | Linux x86_64 | heavy run: 0.5 s, peak temperature 82 °C | heavy run: 0.2 s, peak temperature 83 °C | heavy run: 1.3 s, peak temperature 82 °C | 3 benchmark programs
```

## Mutation testing

*Unit 001/11 of RFC 001.* `python3 tools/gate.py mutants` makes small changes to the four crates, one at a time, and runs the tests of the changed crate against each ([ADR-0028](../adr/0028-testing-strategy.md)). The joint tests judge no mutant. A mutant that survives has a test, or stands in `.cargo/mutants.toml` with its reason.

| | |
|---|---|
| Commit | `3808c4d` |
| Date | 2026-12-28 to 2026-12-29 |
| Compiler and tool | rustc 1.100.1, cargo-mutants 27.1.0 |
| Duration | 7 h 54 min, of which the guard had the run paused for 6 h 26 min |
| Highest temperature of the processor | 100 °C |

| Mutants | |
|---|---:|
| Made | 921 |
| Left out, and listed below | 69 |
| Tested | 852 |
| Caught | 618 |
| Not caught | 0 |
| Could not be built | 234 |
| Ran out of time | 0 |

19 mutants ran out of time in the first pass, which the guard had paused. The gate judged them again, in a pass of their own, and each was caught. The table counts that judgement.

The last line of the gate:

```text
gate mutants: PASSED | commit 3808c4d72992 | rustc 1.100.1 (20ddd0171 2026-11-25) | Linux x86_64 | cargo-mutants 27.1.0 | heavy run: 28202.2 s, peak temperature 100 °C, paused for 23115.0 s | mutants found: 852 | out of time in a run that the guard paused, and judged again: 19 | heavy run: 266.1 s, peak temperature 91 °C, paused for 34.1 s
```

### Mutants that change nothing

No test can tell any of these fifteen from the code as it is.

| Place | Change | Why it changes nothing |
|---|---|---|
| `gefe-core`, `report.rs` 356, `median` | `<` to `<=` | The values are those of fitnesses, which hold no negative zero and no number that is not finite: two that compare as equal are the same bits |
| `gefe-core`, `rng.rs` 306, `Rng::next_u64` | `\|` to `^` | The two words are in different halves of 64 bits: no bit is set in both |
| `gefe-core`, `rng.rs` 325, `Rng::below` | The first `<` to `<=` | Where the low half equals the bound, the threshold is below it, and the loop does not run |
| `gefe-math`, `float_environment.rs` 144, `float_environment_is_default` | Always `true` | No test can change the floating-point environment, which is outside the language (RFC 001, "What cannot be tested") |
| `gefe-math`, `ln.rs` 121, `ln` | `<` to `<=` | The smallest normal numbers, taken as subnormal, are scaled by 2^54 and give the same reduced argument and exponent, bit for bit |
| `gefe-math`, `ln.rs` 136, `ln` | `<<` to `>>` in the shortcut for 1 | 1 takes the general path, which gives positive zero too |
| `gefe-math`, `ln.rs` 145, `ln` | `\|` to `^` | The two parts share no bit |
| `gefe-math`, `sqrt.rs` 69, the mask of the exponent | `\|` to `^` | The two masks share no bit |
| `gefe-math`, `sqrt.rs` 126, `sqrt` | `>` to `>=` | Positive infinity, the one value at the boundary, has returned before |
| `gefe-math`, `sqrt.rs` 208 to 212, `sqrt` (five mutants) | `==` to `!=` at 208; `\|=` to `&=`, and `^` to `\|` and to `&`, at 210; `+` to `-` at 212 | Each changes `t`, which the last line adds to the root `y`, or the sign of that addition. `t` is zero, 2^-1022 or -2^-1022, and `y` is at least 2^-537: rounded to nearest, `y + t` and `y - t` are `y` |
| `gefe-math`, `sqrt.rs` 282, `goldschmidt` | `<` to `>` | The only call that reaches the comparison has two rounds, and there both forms are false in the second |

### Mutants that only run without end

All are of the generator. Two of its routines draw until a draw is accepted, `below`, with `index`, `pick`, `shuffle` and `choose` through it, and `normal`. Neither has a bound, and the code needs none. With one of these 54 changes the draws are never accepted, or so rarely that a test does not end. Under most of them other tests fail, and the program of the tests still waits for the ones that do not end, so the tool cannot count the mutant as caught.

| Place in `gefe-core` | Mutants | Why no draw is accepted |
|---|---|---|
| `rng.rs` 289 and 290, `Rng::next_word` | Returns 0; returns 1; `+=` to `*=` | The stream gives one word for ever |
| `rng/block.rs` 60, `block` | All words 0; all words 1 | The stream gives one word for ever |
| `rng/block.rs` 111, `quarter_round` | The 16 results of four words that are each 0 or 1 | A block no longer mixes its words, and from one block to the next only the counter changes |
| `rng/block.rs` 124, `halves` | The 4 results of two words that are each 0 or 1 | The counter does not enter a block: a stream repeats its first block |
| `rng.rs` 304 and 306, `Rng::next_u64` | Returns 0; returns 1; `\|` to `&`; `<<` to `>>` | A draw is 0 or 1, or has the bits of its low word alone, so `normal` accepts no pair |
| `rng.rs` 433 and 445, `low_half` and `two_halves` | `low_half` returns 0 or 1; `two_halves` the 4 pairs of 0 and 1 | `below` reads a low half that does not depend on the draw |
| `rng.rs` 327, `Rng::below` | `<` to `>` in the loop | It draws again while the low half is above the threshold, which nearly every one is |
| `rng.rs` 328, `Rng::below` | `*` to `/` in the repeated draw | The low half is the draw divided by the bound, which stays below the threshold for a large bound |
| `rng.rs` 367 and 373, `Rng::unit` | Returns 0, 1 or -1; `*` to `+` and to `/`; `>>` to `<<` | One number, or numbers far above 1: `normal` accepts no pair, or with `<<` about one in five million |
| `rng.rs` 401 and 402, `Rng::normal` | `-` to `+`, twice; `*` to `+` and to `/`, at both | One coordinate of the pair is never below 1 |
| `rng.rs` 403, `Rng::normal` | `*` to `/`, twice | One square of the sum is 1 |
| `rng.rs` 404, `Rng::normal` | `>` to `==` and to `<`; `<` to `==` | A pair is taken only where its sum of squares is 0 or exactly 1, or never |

The two places that RFC 001 names as beyond a test, the guard of `draw` in `gefe-ga` and the second return of the engine's check of its selection, gave no mutant that survives: the tool makes none that takes either of them away.
