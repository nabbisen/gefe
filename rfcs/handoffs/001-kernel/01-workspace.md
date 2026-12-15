# Unit 001/01 — The workspace and the gates

## Purpose

The repository becomes a Cargo workspace with its rules, and every gate exists as a script. Afterwards each later unit adds code and tests, and changes no gate.

## Background

The repository holds documents and the tools of the documentation. No manifest and no code exists. The gates of the documentation exist as the scripts under `docs/tools/` and the build of the book.

## RFC and requirements

- RFC 001, sections "Crates and modules", "The workspace", "Tools and gates" and the first two points of "Tests, and how they are traced".
- Acceptance criterion 10 of M1, and rule E2.
- Requirement rows: PRN-11, CON-01, CON-02, CON-03, ARC-03, ARC-04, TEL-04, SAF-12, SAF-16, VER-04, QLT-04, QLT-05, QLT-07 to QLT-10.
- Threats: TH-32, TH-39, TH-49.
- Records: ADR-0002, ADR-0018, ADR-0029, ADR-0030, ADR-0033, ADR-0036.

## What changes

New: `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `deny.toml`, `.gitattributes`; `crates/gefe-math/`, `crates/gefe-core/`, `crates/gefe-engine/`, `crates/gefe-ga/`; `joint-tests/`; `benches/`; `tools/versions`, `tools/gate.py`, `tools/heavy.py`, `tools/child.py`, `tools/checks/`, `tools/hooks/pre-push`; `docs/src/project/development.md`.

Changed: `.gitignore`, `docs/src/SUMMARY.md` (the new page), `CHANGELOG.md`, and the two generated pages, for the trace lines of the self-tests.

**Reviewed before the main branch: yes.** The unit writes the lists of lints, of forbidden methods and of forbidden macros, and every script that a gate runs.

## What must not change

As in the README. This unit creates nothing under `.github/`: that is unit 02.

## Required implementation

1. **The manifest of the workspace.** The members, the shared settings of the table in "The workspace", and one table of lints with the starting set of the RFC, each at its level. The flag of the fresh pass, `gefe_fresh_seeds`, is declared to the compiler there, so that a misspelled flag is an error.
2. **The four crates, as empty libraries.** Each begins with `#![no_std]`, has the documentation of its crate, inherits the lints, and is not published. Their dependencies on each other are those of the table "Crates and modules": by path, and by the exact version. A manifest names one from the unit on whose code uses it, as the RFC has it: the compiler of the gates reports a dependency that nothing uses.
3. **`joint-tests` and `benches`**, as packages of the workspace that are not published and stand under its lints. `joint-tests` holds one test that exists only under the flag of the fresh pass.
4. **`clippy.toml`**: the forbidden methods and macros of the RFC, each with its reason as the message, and what code of tests may do.
5. **`deny.toml`**: advisories, licenses, sources and bans, as [ADR-0030](../../../docs/src/adr/0030-supply-chain.md) has them.
6. **`.gitattributes`**: every text file has line feeds on every platform.
7. **`tools/versions`**: the one place that names a version. Its form is yours to propose: plain text that the standard library of Python reads, and that a step of a workflow can read through `gate.py versions`.
8. **`tools/gate.py`**: every subcommand of the table of the RFC, and the five rules that hold for every gate: the compiler and the tools of `tools/versions`; `--locked`; a fixed list of variables that is passed on; a last line that names the gate, the result, the commit and the compiler; the peak of memory of one child process. What later units rely on, and this unit builds so that no script changes afterwards:
   - `stress` runs the program `stress` of `joint-tests` in a release build, once for each of the names `population`, `offspring`, `tournament`, `genotype-length` and `objectives`, each as a process of its own. It records the time and the peak of memory of each, and fails when a run fails, when one of the five did not run, or when a run is above the stress allowance of [ADR-0032](../../../docs/src/adr/0032-measurement-and-allowances.md) in time or in memory.
   - `miri` runs the tests of the four crates and the pinned runs of `joint-tests`.
   - `docs` runs the tests of the tools of the documentation first, as their page lists them.
   - The check of the pinned files looks at `joint-tests/pinned/`.
   - The check of the configuration of the property tests compares the files `src/property_config.rs` of the packages that have one, byte for byte.
9. **`tools/checks/`**: the checks of the RFC. Each check has fixtures that it has to refuse and fixtures that it has to accept, and `gate.py rules` runs these self-tests before the checks themselves.
10. **`tools/heavy.py`** and **`tools/hooks/pre-push`**, as the RFC describes them.

A gate that runs a named set fails when a member of the set is missing. On this workspace `stress` has no program and `bench` no workload: each ends with a status that is not 0, and says why. `test --fresh` fails without its marker. A gate that runs whatever tests exist passes on a workspace that has none yet: `test`, `msrv`, `miri`, `latest` and `mutants`.

## Required tests

- **The self-tests of the checks** (`# trace: TH-32` on those of the manifests, the built tree and the lock file; `# trace: TH-49` on those of the workflows), with the standard library of Python only. For each rule of each check, at least one fixture that breaks that rule alone. Among them: an edge that a dependency rule forbids, of each of the three kinds; a default feature; a build script; a package that does not inherit the lints; an action that is not pinned to a commit; a workflow that states a version; a workflow step that checks something without `gate.py`; a changed pinned file without a line in the changelog; two copies of the configuration of the property tests that differ.
- **The lists of lints and of forbidden methods and macros** (`# trace: TH-39` on the clocks, `# trace: TEL-04` on the printing macros): a self-test makes a package in a temporary folder, with the lints of the workspace and its `clippy.toml` as they are, and with one line for each rule that breaks it. It holds that each such line is reported. A twin without those lines passes. This keeps the third point below as a test, and not as a trial that is made once.
- **The reading of the peak of memory:** a child process that allocates a stated amount is measured, and the reading lies between that amount and twice it. A second child that is smaller, run after it, is not reported with the peak of the first.
- **The gate before a push:** it refuses a tree with a change that is not committed; a change under `tools/` counts as a change to every package; with no changed package it still runs `fmt`, `rules` and `docs`.
- **What holds for every gate:** with a compiler of another version, the first line says so and the status is not 0; a variable of the caller, such as flags for the compiler, does not reach the build.
- **The fresh pass:** `gate.py test --fresh` fails when the test that exists only under the flag did not run.

The two points that the RFC lists as not tried are tried here, and a third that this handoff adds. Each is reported with what was seen:

1. Whether a forbidden path that does not exist in a crate without the standard library is accepted by the tool.
2. How far the allowances for tests reach: a test function, a test module, a helper of an integration test, an example.
3. Each lint of the starting set: that it exists under its name, and that it fires on a line written to break it.

A rule that cannot be enforced as written is reported. It is not dropped, and not replaced by another.

## Required documentation

`docs/src/project/development.md`, the page for contributors: how to build and test; each gate, with what it checks and when it runs; the gate before a push and how the hook is switched on; heavy runs and the guard; the tools with their versions ([ADR-0030](../../../docs/src/adr/0030-supply-chain.md)), shown by including `tools/versions` itself in the page, so that no number is written a second time; the tools that have to be installed, and that none is installed with the rights of an administrator; for each dependency of development that a later unit adds, the place of its entry.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| 10. The four crates build for a target without the standard library, have no third-party dependency at run time, forbid `unsafe`, and have no build script and no procedural macro | `python3 tools/gate.py nostd`, `rules`, `lint` |
| E2. The dependency rules, the checks of the manifests and of the built tree, and the checks of advisories, licenses and sources pass | `python3 tools/gate.py rules`, `deny` |
| The workspace is whole | `python3 tools/gate.py fmt`, `test`, `msrv`, `docs`, `prepush` |
| Every other subcommand exists, and does what the RFC says of it on a workspace without code | `test --fresh`, `miri`, `latest`, `versions`, `mutants`, `stress`, `bench`: each with its output |

## Prohibited shortcuts

As in the README, and: no gate of a named set that passes when a member of the set did not run; no version stated outside `tools/versions`; no check that only prints a warning.

## Modules and boundaries

As in the README. The scripts use the standard library of Python only, from version 3.11 on, and run unchanged on the three platforms. A script names no path outside the repository.

## Compatibility

As in the README.

## Security

Threats TH-32, TH-39 and TH-49 of the RFC. A gate takes nothing from the caller's environment but the fixed list. No script fetches anything from a network.

## Known risks

- Whether the tool can be run on a package in a temporary folder with the lists of the workspace, without a network, was not tried. If it cannot, report what can be done in its place: the rule that the lists are tested stays.
- The names of the lints and of the options of `clippy.toml` are from reading. Two readings confirmed that each lint exists, and nothing more.
- The branches of `gate.py` for macOS and Windows cannot run on the machine of this unit: the list of variables, and the reading of the peak of memory. They first run in unit 02, and a correction there is reviewed like this unit.
- `cargo-mutants` and the interpreter on a workspace without code may end otherwise than expected. Report what each does.

## Required evidence

As in the README, and: the output of the self-tests; the report on the three points that were tried; the list of variables that a gate passes on, for Linux, with the reason for each; the proposed date of the nightly toolchain; the proposed form of `tools/versions`.

## Form of the review request

As in the README. The request names a commit that the main branch does not hold yet.
