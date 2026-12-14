# ADR-0030: Supply chain

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-33
- **Requirements:** QLT-07, QLT-08, CON-04
- **Related:** D-09, D-11; [ADR-0009](0009-numerics.md), [ADR-0018](0018-dependencies-and-features.md), [ADR-0028](0028-testing-strategy.md), [ADR-0029](0029-code-policies.md), [ADR-0033](0033-ci-and-gates.md), [ADR-0034](0034-releases-and-distribution.md); [Threat Model](../design/threat-model.md)

## Context

A dependency runs with the rights of whoever builds and whoever runs gefe. Its build script and its procedural macros run at build time. SRC-C asks for a clean advisory check in CI. The [Threat Inventory](../project/threat-inventory.md) lists the supply chain as a threat that the sources name only in passing (TH-32).

Stage S2 kept the exposure small: no third-party code in the core layer, two crates at run time outside the library's default build, and four pieces of carried code ([ADR-0018](0018-dependencies-and-features.md)).

**Verified.** The tools for the checks are installed on the development machine: `cargo-deny` 0.20.2 and `cargo-audit` 0.22.2. Neither was run against gefe, because gefe has no code yet.

## Decision

1. **Admission.** A dependency enters through an ADR that states the need, the alternatives, the license, the state of maintenance, and what the crate brings: packages, build scripts, procedural macros, `unsafe` code (QLT-08). The ADR holds the dependency tree at the admitted version.
2. **The lock file is committed**, and every build in CI and for a release uses it as it is.
3. **Automated checks**, with one tool and one configuration file in the repository:
   - advisories: no known vulnerability, and no crate that is marked as unmaintained without a recorded decision;
   - licenses: an allow-list. A license outside it fails the check;
   - sources: the public registry only. No dependency from a repository or a path outside the workspace;
   - bans: no two versions of one crate without a recorded reason, and no version requirement that accepts anything.
4. **An update is a change like any other.** It is reviewed with the crate's notes of changes, and with a look at what its build script does where it has one. An update that adds a package to the tree needs the same information as an admission.
5. **Default features are off** for every dependency (QLT-07). Each feature that is switched on is named with its reason.
6. **The features of an admitted crate are checked in the built tree**, not only in gefe's own manifests. Cargo gives a crate the union of the features that any crate of a build asks for. A test reads the features that each admitted crate has in the build of every gefe command, and fails when one is active that the admission does not name. This holds in particular for a feature that changes how a crate behaves: `serde_json` with `arbitrary_precision` hands numbers to gefe's reader in another form ([ADR-0018](0018-dependencies-and-features.md)).
7. **gefe's crates require each other by exact version** ([ADR-0018](0018-dependencies-and-features.md)). A check of the manifests fails on any other requirement between them, so that "the gefe version" in a result names one set of code.
8. **Reference crates for tests are pinned to exact versions.** They are oracles: a silent update would change what "correct" means ([ADR-0028](0028-testing-strategy.md)).
9. **Carried code has a record.** For each carried file: where it came from, at which version, under which license, and when it was taken. The file keeps its notices, and `NOTICE` names the origin. A change to carried code that changes a result is announced as a change of results ([ADR-0009](0009-numerics.md)).
10. **gefe's own crates have no build script and no procedural macro** ([ADR-0029](0029-code-policies.md)).
11. **Tools that run but are not linked** are listed with their versions in the documentation for contributors: the checker of advisories and licenses, the fuzzing driver, the mutation tool, the interpreter, the book builder. A tool is not a dependency of any crate.

### Licenses

The project's license is Apache-2.0 (CON-04). The allow-list holds the licenses of the admitted crates and of the carried code: Apache-2.0 and MIT. A further license is added only by an ADR.

`gefe-math` contains code under the MIT license. Its license expression names both licenses, and the notices are kept. This is the one place where a gefe crate is not under Apache-2.0 alone; it is reported to the owner (risk R-29).

### What a build is

A result names the version of gefe that produced it. Whether a program is the build that was released is not something the program can show about itself. What a release contains beyond the source, such as checksums of built programs or a statement of how they were built, is decided with the release cycle (Q-37). How a vulnerability is reported is decision D-11.

## Options considered

For the checks: two tools are installed that check advisories. One of them also checks licenses, sources and bans, from one configuration file. Using that one avoids two lists of exceptions that drift apart.

For updates: automatic updates keep a tree fresh. They also bring code that nobody looked at into a project whose point is that someone did. Updates stay a reviewed change.

For reviews of dependency code by third parties: a shared record of audits would help with a large tree. With the tree that stage S2 admits, reading the changes is feasible, and one tool less is needed.

For features: a check of gefe's own manifests is simple, and it would have passed while another crate of the same build switched a feature on. The built tree is what runs.

## Consequences

- An advisory against an admitted crate blocks merges until someone decides. That is the purpose.
- The checks need the advisory database, which comes from the network. They run in CI, and locally with the copy that the tool keeps.
- Adding a dependency is slow on purpose.
- The check of features covers the builds that gefe makes. A program of the user's own that links gefe together with other crates can still switch a feature on; the documentation of the library names the features that must stay off.

## How it could be misread

- **A clean check as "no vulnerability".** It means that none is known to the database on that day. Outputs of the check carry the date of the database.
- **"Few dependencies" as "no third-party code".** The commands link `clap`, and reading artifacts links `serde_json`. The documentation lists the tree for each binary.
- **The version in a result as proof of the build.** It is what the program says. See the section above.

## Open points

- The configuration of the checks is written with the first milestone, when there is a manifest to check.
- The toolchain that CI pins, and the oldest one it tests, follow decision D-09.
