# ADR-0018: Dependencies and Cargo features

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-20. Settles conflicts X-28 and X-35
- **Requirements:** QLT-04, QLT-05, QLT-06, QLT-07, QLT-08, ARC-07, ARC-08, ARC-09, ARC-11, CLI-11
- **Related:** D-03; [ADR-0002](0002-workspace-layout.md), [ADR-0030](0030-supply-chain.md), [ADR-0032](0032-measurement-and-allowances.md), [ADR-0034](0034-releases-and-distribution.md); [Architecture](../design/architecture.md#dependencies-and-features)
- **Superseded in part by:** [ADR-0042](0042-reference-of-the-generator.md): which crate is the reference for the generator. It is `chacha20`, and `rand_chacha` is not admitted

## Context

The sources name about fifteen third-party crates (conflict X-35), several of them for the core. The owner asks for minimal dependencies, and the baseline requires a recorded decision for each one (QLT-08).

SRC-B lets the core switch on representation crates through features, and SRC-C lets a feature change trait bounds (conflict X-28).

**Verified**, from the manifests in the local registry cache on 2026-12-14 ([Architecture](../design/architecture.md#evidence), check 15). The versions are those found there, not necessarily the newest.

| Crate | Version | License | What it brings |
|---|---|---|---|
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 | `serde_core`, `itoa`, `memchr`, `zmij`. Build scripts in three of the five. No procedural macro |
| `serde` with `derive` | 1.0.230 | MIT OR Apache-2.0 | `serde_core`, `serde_derive`, `proc-macro2`, `quote`, `syn`, `unicode-ident`. Procedural macros |
| `clap`, builder API, no default features | 4.6.10 | MIT OR Apache-2.0 | `clap_builder`, `clap_lex`, `anstyle`, `strsim`. No build script, no procedural macro. Needs Rust 1.85 |
| `toml`, parsing only | 1.2.3 | MIT OR Apache-2.0 | `serde_spanned`, `toml_datetime`, `toml_parser`, `winnow` |
| `csv` | 1.2.2 | Unlicense/MIT | `csv-core`, `itoa`, `ryu`, `serde` |
| `sha2` | 0.11.3 | MIT OR Apache-2.0 | Eight further packages, among them processor detection. Needs Rust 1.88 |
| `libm` | 0.2.16 | MIT | A build script; 61 lines that mention `unsafe` |
| `proptest` | 1.12.0 | MIT OR Apache-2.0 | Many packages. Needs Rust 1.88 |

## Decision

### Rules of admission

1. **A dependency is admitted by an ADR** that states the need, the alternatives, the license, and what the crate brings: packages, build scripts, procedural macros, `unsafe` code (QLT-08).
2. **The core layer has none.**
3. **Code that takes part in computing a result is gefe's own**, or carried ([ADR-0006](0006-random-numbers.md), [ADR-0009](0009-numerics.md)). A third-party crate is not pinned to an exact version at run time, because an exact pin in a library breaks its users' builds.
4. **A dependency is taken without its default features**, with the features that are used named one by one (QLT-07).
5. **Where a small, fully specified algorithm is all that is needed, gefe carries it and tests it against a reference implementation.** The reference is a development dependency, pinned exactly.
6. **Automated checks** of advisories, licenses and sources run in CI ([ADR-0030](0030-supply-chain.md)).
7. **One version for all crates.** The crates of the workspace carry the same version, are released together, and depend on each other by that exact version. "The gefe version" in a result therefore names one set of code.

### Admitted at run time

| Crate | Used by | For | Features |
|---|---|---|---|
| `serde_json`, with `serde_core` | `gefe-artifact` | Reading and writing JSON | `std`, `float_roundtrip` |
| `clap` | `gefe-cli`, `gefe-job` | Arguments, help, error messages | `std`, `help`, `usage`, `error-context`, `suggestions` |

Ten packages in all. Neither is reached from the library `gefe` unless its feature `artifact` is on.

`gefe-artifact` reads JSON into a value type of its own, through a visitor that it writes itself. It uses no derive macro. The visitor refuses a repeated key and counts what it builds, which the stock value type does not do ([ADR-0017](0017-artifacts-and-persistence.md)).

### Admitted for development only

| Crate | For |
|---|---|
| `proptest` | Property-based tests |
| `rand_chacha`, exact version | Reference for the generator |
| `libm`, exact version | Reference for `gefe-math` |
| `sha2`, exact version | Reference for SHA-256 |

Tools that are run but not linked, such as the advisory checker, are named in [ADR-0030](0030-supply-chain.md).

### Not admitted

| Crate, as named by the sources or considered | Decision |
|---|---|
| `rand` | Own generator and sampling ([ADR-0006](0006-random-numbers.md)) |
| `rayon` | Scoped threads of the standard library ([ADR-0015](0015-parallel-evaluation.md)) |
| `log`, `tracing`, `metrics`, OpenTelemetry | The libraries are silent ([ADR-0016](0016-observation-and-telemetry.md)) |
| `thiserror` | Error types are written out ([ADR-0008](0008-faults-and-errors.md)) |
| `smallvec` | No measured need |
| `petgraph` | The graph form needs an array ([ADR-0012](0012-linear-grammar-graph-gp.md)) |
| `tokio` | No asynchronous code and no network (D-04) |
| `wasmtime` | No sandbox in the first design (D-08) |
| `serde` with `derive` | Formats are read by explicit code, which gives errors that name the field |
| `toml` | Job and policy files are JSON, so that one reader, with one set of limits, handles every governed input ([ADR-0019](0019-entry-points-and-jobs.md)) |
| `csv` | Own strict reader ([ADR-0020](0020-data-input.md)) |
| `libm` at run time | Carried code ([ADR-0009](0009-numerics.md)) |
| `sha2` at run time | Carried code, below |
| A signal-handling crate | Stopping needs none ([ADR-0019](0019-entry-points-and-jobs.md)) |
| A date and time crate | UTC timestamps are formatted by a short function of gefe's own |
| `criterion` | Decided with the benchmarks (Q-35) |

### SHA-256 as carried code

The usual advice is not to write one's own cryptography. gefe departs from it here, for stated reasons:

- SHA-256 is a fixed function with published test values. It has no key and no secret, so the timing concerns that make cryptographic code hard do not arise.
- gefe uses it for identity and for evidence of change, and makes no secrecy claim.
- The crate that offers it would add nine packages to every build that writes a result.
- The carried code is about a hundred lines of safe Rust. Tests hold it to the published values and to the reference crate on tens of thousands of inputs.

It is six times slower than the crate in the measurement, which does not matter at the sizes gefe hashes. If the judgment changes, replacing the code with the crate changes no digest.

### Cargo features

1. **Only the library `gefe` has a feature**, and it has one: `artifact`. It is off by default, and adds result files, summaries and validation records, with `serde_json` and the packages it is built on: five in all.
2. **No other crate has a feature.** What a user needs is chosen by depending on a crate, not by switching a flag.
3. **Every feature only adds.** No feature removes an item or changes a bound (ARC-08).
4. **No feature and no build setting relaxes a limit or a check** ([ADR-0021](0021-trust-boundaries.md)).

The facade exports a prelude and the three representations' crates without any feature: they have no third-party dependency, so there is nothing to opt out of (ARC-11).

## Options considered

For JSON:

1. **`serde` with derive.** The standard way. Six packages with procedural macros, which run code at build time, and error messages that are harder to shape.
2. **`serde_json` alone, with explicit reading code.** Chosen. A mature parser, five packages, no macro.
3. **A parser of gefe's own.** No dependency at all. The parser would be new code on the path of every governed input; correctness and maintainability rank before minimal dependencies in the owner's order.

For the argument parser:

1. **Reading arguments by hand.** No dependency. Help texts, error messages and suggestions would be written and kept consistent by hand, in two commands.
2. **`clap` without default features.** Chosen: clear messages matter for the first minutes of a new user. `gefe-check`, which takes a few positional arguments and no option, reads them by hand.

For features: a feature for each representation would let a user compile less. It would also multiply the combinations that have to be tested, for crates that are small and have no dependencies.

## Consequences

- `cargo add gefe` gives a library with no third-party dependency.
- gefe carries four pieces of code that are usually taken from crates: a generator, math functions, SHA-256, and a CSV reader. Each is small and specified. The first three are held to a reference implementation by tests. The reader is held to its rules, which are few and written down ([ADR-0020](0020-data-input.md)): tests from the table of rules, files made by a generator, and a fuzzer. They are gefe's to maintain.
- Cargo joins the features that all crates of a build ask of a dependency, so a user's other dependency can switch on a feature of `serde_json` that gefe did not ask for. One of them, `arbitrary_precision`, changes how numbers reach a reader. The reader has to fail closed then, and a test that builds this combination checks it ([ADR-0030](0030-supply-chain.md)).
- QLT-06 is changed into QLT-08: every crate that the sources name has a decision above.
- The minimum Rust version is bounded from below by the admitted crates: 1.85 at run time, and 1.88 for the tests. The owner's decision D-09 takes this as input.

## How it could be misread

- **`artifact` as "serialization for my own types".** It adds gefe's result files. The feature's documentation says what it adds, crate by crate.
- **"No dependencies" as a claim about the commands.** It holds for the library by default. The commands have ten packages, and the README says so where it mentions the count.

## Open points

- The versions at admission are those current when each crate is created. The lock file is committed ([ADR-0030](0030-supply-chain.md)).
