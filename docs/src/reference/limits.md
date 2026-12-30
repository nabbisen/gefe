# Table of Limits

This page lists the limits of what gefe can do today: what each one is, how it is held, its value, and what set that value (SAF-21). How limits work in gefe is decided in [ADR-0022](../adr/0022-limits.md).

## The limits

A **ceiling** is the largest value of a setting that the code supports. A setting above it is refused where it is made.

| Limit | Kind | Mechanism | Value | Set by |
|---|---|---|---:|---|
| Population | Size | By construction: `Engine::new` refuses a larger one | 1,048,576, `gefe_engine::MAX_POPULATION` | A stress run |
| Offspring in one generation | Size | By construction: `Engine::new` refuses more | 1,048,576, `gefe_engine::MAX_OFFSPRING` | A stress run |
| Size of a tournament | Size | By construction: `Tournament::new` refuses a larger one | 65,536, `gefe_engine::MAX_TOURNAMENT_SIZE` | A stress run |
| Length of a GA genotype | Size | By construction: `RealSpace` and `BitSpace` refuse a longer one | 1,048,576, `gefe_ga::MAX_GENOTYPE_LENGTH` | A stress run |
| Number of objectives | Size | By construction: `Objectives::new` refuses more | 16, `gefe_core::MAX_OBJECTIVES` | A stress run |
| Generations | Amount of work | At a check: after each report | 4,294,967,295 | The arithmetic: the range of 32 bits |
| Evaluations | Amount of work | At a check: before the first batch, and after each report, which counts the next batch in advance. A sum that does not fit counts as above the limit | 18,446,744,073,709,551,615 | The arithmetic: the range of 64 bits |
| Stagnation | Amount of work | At a check: after each report | 4,294,967,295 | The arithmetic: the range of 32 bits |

The checks of the limits on an amount of work are those of `Limits` in `gefe-engine`, which a caller asks: **a loop that does not ask is not held by them.** Every `Limits` has a limit on the generations, because none is built without one, so a loop that asks one after each report does not go on for ever. A limit of this kind has no default ceiling below the range of its type: no larger value can be written.

**Each ceiling holds alone. A run at two ceilings is not thereby supported.** A population at its ceiling whose genotypes are at the ceiling of their length passes every constructor, and needs more memory than any machine has. gefe does not bound what two sizes need together. That memory is bounded by settings and not capped is [entry 2 of the Residual Risks](../project/residual-risks.md#2-memory-is-not-capped).

## The limits that the library adds

The milestone that builds the library adds the limits below ([RFC 002](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)). **None of them is built yet, and each value is provisional:** a stress run on each platform, the measurement that the last column names, or the arithmetic sets it before the first release. Each moves into the table above with its value when it is set.

| Limit | Kind | Provisional value | Set by |
|---|---|---:|---|
| Threads of a run | Size | 1,024 | A stress run |
| Reports that a history holds | Size | 65,536 | A stress run, with as many generations as fill it |
| Stated answers of a run | Size | 1,024 | A stress run |
| Time limit of a run | Amount of work | The largest count of nanoseconds in 64 bits | The arithmetic |
| Stack of a worker thread, and of the thread of the stated answers | Size | 2 MiB | The stress run at the ceiling of threads. No setting changes it |
| Candidates evaluated a second time in the first batch of a run | Amount of work | 8 | The RFC, and a measurement of what the checks cost |

The length of an integer vector and of a permutation is held by the ceiling of a GA genotype, above.

## The stress runs

A stress run sets one limit to its ceiling and every other setting to a base: a population of 100, generational with one elite, a tournament of 2, real vectors of length 10 within -5 and 5, one-point crossover at a chance of 0.9 with Gaussian mutation at a chance of 0.1 for each position and a `sigma` of 0.5, on the quadratic problem. The run for the offspring uses `Plus`, and the run for the objectives gives each of its objectives the value of the problem. Each run is driven through generations 0, 1 and 2, in a release build, as a process of its own.

A value stays where its run ends within the **stress allowance**, 30 minutes and 8 GiB of memory ([ADR-0032](../adr/0032-measurement-and-allowances.md)), on each of the three platforms. **All five values held, and none was lowered.** Each cell below is the time of a run and its peak of memory.

| Run | Linux | macOS | Windows |
|---|---|---|---|
| Population | 3.0 s, 0.55 GiB | 4.5 s, 0.54 GiB | 4.5 s, 0.49 GiB |
| Offspring | 1.8 s, 0.35 GiB | 2.1 s, 0.32 GiB | 2.6 s, 0.35 GiB |
| Size of a tournament | 0.2 s, 0.02 GiB | 0.3 s, under 0.01 GiB | 0.4 s, under 0.01 GiB |
| Length of a genotype | 4.1 s, 1.60 GiB | 6.3 s, 1.59 GiB | 6.1 s, 1.61 GiB |
| Number of objectives | under 0.1 s, 0.02 GiB | under 0.1 s, under 0.01 GiB | under 0.1 s, under 0.01 GiB |

Taken with `python3 tools/gate.py stress --ci` on the commit `f88c399`, on 2026-12-27, by [run 52019311949 of `long.yml`](https://github.com/nabbisen/gefe/actions/runs/52019311949), on `ubuntu-26.04`, `macos-26` and `windows-2025`. The same five runs on the machine of [Measurements](../project/measurements.md), through the guard, stayed within the allowance too.

On Linux a peak that is read is never below the peak of the script that started the program, which is some megabytes, so a small figure says little more than that the run is small.

**These runs show that a run at one ceiling ends, on these machines, in the time and memory named. They do not show how long a run takes with a real evaluator, or with other settings.**
