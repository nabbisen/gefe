# ADR-0042: The reference of the generator is the `chacha20` crate

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Architect
- **Requirements:** QLT-04, QLT-08, REP-10
- **Related:** [ADR-0006](0006-random-numbers.md), [ADR-0018](0018-dependencies-and-features.md), [ADR-0030](0030-supply-chain.md); [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)
- **Supersedes in part:** [ADR-0018](0018-dependencies-and-features.md): the row of the table "Admitted for development only" that names `rand_chacha` as the reference for the generator

## Context

gefe carries its own generator, and its tests hold it word for word to a published implementation ([ADR-0006](0006-random-numbers.md)). [ADR-0018](0018-dependencies-and-features.md) admitted the `rand_chacha` crate for that, for tests only, at an exact version.

The unit that builds the generator added that crate, and looked at what it brings. With the versions of 2026-12-15:

- `rand_chacha` 0.10.0 brings three packages that are built: itself, `ppv-lite86`, and `zerocopy`. `zerocopy` names a procedural macro, with the three packages that such a macro needs, for a platform that does not exist. Nothing builds those four, and the lock file names them all the same. Eight further lines of the lock file in all.
- The crate for property tests, which was admitted by the same table and is in use, already brings the `chacha20` crate, with the generators of that crate switched on. `chacha20` has the same generator: ChaCha with 8 rounds, a 64-bit block counter and a 64-bit stream number, with the same layout of the sixteen input words.

**Verified,** on one machine, with a program outside the repository: the generators with 8 rounds of `rand_chacha` 0.10.0 and of `chacha20` 0.10.2 gave the same 2,400,000 words, for 300 keys, four stream numbers and five positions in the stream, among them positions past the first 2^32 blocks and at the end of the counter. What was verified against the first crate therefore holds against the second.

## Decision

1. **The reference of the generator is `chacha20`**, at an exact version, without its default features, with its feature `rng` and no other. For tests only.
2. **`rand_chacha` is not admitted.** No package of gefe depends on it.
3. The rule of the references stands: a reference is pinned to an exact version, and a change of that version is reviewed like a change of the code that it is the reference for ([ADR-0030](0030-supply-chain.md)).

## Options considered

- **`chacha20`.** Chosen. It adds no package: every package that it needs is in the tree already. The lock file names no procedural macro.
- **`rand_chacha`, as admitted.** It is the crate that the prototype was compared with. It adds three packages that are built and compiled on every platform of CI, one of them large and full of `unsafe`, and four more that only the lock file names. A reader of the lock file meets a procedural macro and has to find out that nothing builds it.
- **Both.** Two references that agree with each other show nothing that one does not, and cost the packages of the second.
- **Known answers only,** from the published test vectors of the algorithm, without a crate. The published vectors are for the cipher with 20 rounds and another layout of counter and nonce. The few that exist for 8 rounds would hold a handful of blocks, and not many keys over long streams.

## Consequences

- The exact version of `chacha20` binds the version that the crate for property tests can bring with it. An update of that crate which needs a newer `chacha20` moves the reference in the same change, and is reviewed as such. That is intended.
- If the crate for property tests stops using `chacha20`, the reference stays a dependency of its own, with the packages that it needs: fewer than `rand_chacha` needs today.
- The reference and the tool that generates test cases now share one implementation. Neither checks the other, so nothing follows from that.
- The check of the dependency rules and the check of the manifests name `chacha20` where they named `rand_chacha`.
- The evidence of [ADR-0006](0006-random-numbers.md) stands as it was taken: against `rand_chacha` 0.10.0.

## How it could be misread

- **As a dependency of the generator.** It is none. The generator of gefe is its own code, and no crate of gefe has a dependency at run time. The reference is used by tests.
- **As trust in the reference.** The tests hold that two implementations by different authors agree. A defect that both share would not be seen. The algorithm is published, and the block function is a few lines that a reviewer reads against it.
