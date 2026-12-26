# Measurements

*Started with unit 001/10 of [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/accepted/001-kernel.md), on 2026-12-26. It holds the first measurements of gefe. A claim about speed rests on a benchmark of the repository, and on a result of it that this page records (QLT-03, [ADR-0032](../adr/0032-measurement-and-allowances.md)). No target is set yet: the first measurements are the baseline.*

## How they are taken

The benchmarks are the programs of the package `benches`. `python3 tools/gate.py bench` builds them in a release build and runs each. A workload is run 3 times to warm up, and then 11 times under the clock. The result is the median of the 11 times, and the spread is the lowest and the highest of them. The time of one operation is the median divided by the number of operations of a run: it is rounded up for code of gefe, and down for code of the platform that gefe is compared with.

| | |
|---|---|
| Commit | `e5503c8` |
| Date | 2026-12-26 |
| Compiler | rustc 1.100.1 |
| Machine | A desktop computer with an AMD Ryzen 9 9950X, of 16 cores and 32 threads, and about 60 GiB of memory; Linux on x86-64 |
| Conditions | Under the guard for heavy runs: at the lowest priority, on half of the processors. Started when no compiler ran and, over the ten seconds before, 2.4 of the 32 threads were busy; other programs stayed at work beside the run. No run was void, and the highest temperature of the processor was 78 °C |

## The generator

| Workload | Operations in a run | Median, ns | Lowest, ns | Highest, ns | ns per operation |
|---|---:|---:|---:|---:|---:|
| A 64-bit draw, `Rng::next_u64` | 10,000,000 | 36,213,315 | 36,060,984 | 36,336,062 | 3.622 |
| A bounded draw below 1,000, `Rng::below` | 10,000,000 | 58,064,298 | 57,224,515 | 58,352,128 | 5.807 |

## The square root and the logarithm

Every value goes through `black_box` before the function and after it, so that the compiler computes each by itself. The values are 4,096 numbers above 0 and at most 1,000, the same for all four.

| Workload | Operations in a run | Median, ns | Lowest, ns | Highest, ns | ns per operation |
|---|---:|---:|---:|---:|---:|
| `gefe_math::sqrt` | 1,048,576 | 5,892,113 | 5,842,900 | 6,238,420 | 5.620 |
| The square root of the platform | 1,048,576 | 1,595,114 | 1,425,660 | 1,723,395 | 1.521 |
| `gefe_math::ln` | 1,048,576 | 4,252,136 | 4,212,929 | 4,357,390 | 4.056 |
| The logarithm of the platform | 1,048,576 | 1,952,850 | 1,949,060 | 1,954,203 | 1.862 |

gefe's square root takes about 3.7 times as long as the platform's here, and its logarithm about 2.2 times, both rounded up. gefe calls neither of the platform's functions, because their results differ between platforms ([ADR-0009](../adr/0009-numerics.md)).

## The engine

The engine's own time for each individual and generation, with an evaluator that returns the first value of a genotype. The settings are the base of the stress runs: generational with one elite, a tournament of 2, real vectors of length 10, one-point crossover at a chance of 0.9 and Gaussian mutation at a chance of 0.1 for each position, with a `sigma` of 0.5. One timed run builds the engine and drives it with `step` through generations 0 to 10, and its time is divided by the number of evaluations of the run, so **the building of the engine and of the first population is in the figure.**

| Workload | Operations in a run | Median, ns | Lowest, ns | Highest, ns | ns per operation |
|---|---:|---:|---:|---:|---:|
| Population 100 | 1,090 | 285,666 | 279,210 | 634,208 | 262.079 |
| Population 1,000 | 10,990 | 3,144,593 | 3,053,305 | 3,676,124 | 286.133 |
| Population 10,000 | 109,990 | 36,108,091 | 34,211,122 | 37,438,904 | 328.286 |

## Against the measurements of stage S2

Stage S2 measured the generator and the square root ([Architecture](../design/architecture.md#evidence)). A first result that is worse than that by more than half is examined before the milestone is accepted.

| What | Stage S2 | Here | Here against S2 |
|---|---:|---:|---|
| A 64-bit value | 4.2 ns | 3.6 ns | Faster |
| A bounded draw | 4.0 ns | 5.81 ns | 46 % slower |
| The square root of gefe | 7.1 ns | 5.6 ns | Faster |
| The square root of the processor | 1.4 ns | 1.52 ns | 9 % slower |

None is worse by more than half. The bounded draw is the nearest to that line, and **the figure of stage S2 for it is no baseline.** It is the time of one loop of 20 million draws that ran once, without a warm-up, after the loop for the 64-bit values in the same program, on a machine under other load, with a bound of 1,000 that the compiler saw ([Architecture](../design/architecture.md#evidence), check 4). It gave 3.98 ns for a bounded draw and 4.16 ns for a 64-bit value. A bounded draw takes a 64-bit value first, and then multiplies and compares, so the figure is below the cost of a part of what it measures. The method of the bounded draw is the same today as then. **The baseline for a bounded draw is the first result here, 5.8 ns.**

Neither of two guesses at the difference changed the time of a bounded draw, which stayed at about 5.8 ns: hiding the bound from the compiler once for a run, in the place of once for each draw, and building with link-time optimization. The review of these measurements also drew with the bound in sight of the compiler, as stage S2 had it: 5.78 ns, beside 5.84 ns for the draw as the benchmark makes it, in the same run.

## The output

The lines of JSON of the run above, one for each workload, and the last line of the gate:

```text
{"benchmark":"engine","workload":"population_100","operations":1090,"runs":11,"median_ns":285666,"lowest_ns":279210,"highest_ns":634208,"ns_per_operation":262.079}
{"benchmark":"engine","workload":"population_1000","operations":10990,"runs":11,"median_ns":3144593,"lowest_ns":3053305,"highest_ns":3676124,"ns_per_operation":286.133}
{"benchmark":"engine","workload":"population_10000","operations":109990,"runs":11,"median_ns":36108091,"lowest_ns":34211122,"highest_ns":37438904,"ns_per_operation":328.286}
{"benchmark":"math","workload":"sqrt","operations":1048576,"runs":11,"median_ns":5892113,"lowest_ns":5842900,"highest_ns":6238420,"ns_per_operation":5.620}
{"benchmark":"math","workload":"sqrt_of_the_platform","operations":1048576,"runs":11,"median_ns":1595114,"lowest_ns":1425660,"highest_ns":1723395,"ns_per_operation":1.521}
{"benchmark":"math","workload":"ln","operations":1048576,"runs":11,"median_ns":4252136,"lowest_ns":4212929,"highest_ns":4357390,"ns_per_operation":4.056}
{"benchmark":"math","workload":"ln_of_the_platform","operations":1048576,"runs":11,"median_ns":1952850,"lowest_ns":1949060,"highest_ns":1954203,"ns_per_operation":1.862}
{"benchmark":"rng","workload":"next_u64","operations":10000000,"runs":11,"median_ns":36213315,"lowest_ns":36060984,"highest_ns":36336062,"ns_per_operation":3.622}
{"benchmark":"rng","workload":"below_1000","operations":10000000,"runs":11,"median_ns":58064298,"lowest_ns":57224515,"highest_ns":58352128,"ns_per_operation":5.807}
gate bench: PASSED | commit e5503c85499d | rustc 1.100.1 (20ddd0171 2026-11-25) | Linux x86_64 | heavy run: 0.6 s, peak temperature 70 °C | heavy run: 0.2 s, peak temperature 72 °C | heavy run: 1.3 s, peak temperature 78 °C | 3 benchmark programs
```
