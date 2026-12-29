# ADR-0043: A root key and a purpose are types of their own

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Architect
- **Requirements:** REP-03, REP-10, REP-11
- **Supersedes in part:** [ADR-0006](0006-random-numbers.md): points 3 and 4 of "Seed, keys and streams", as far as they hold for a root key. A root key has no child by a number and no stream
- **Superseded in part by:** [ADR-0047](0047-the-check-sample.md): a seventh purpose, of the check sample, with the label 7
- **Related:** [ADR-0006](0006-random-numbers.md), [ADR-0041](0041-architect-builds-the-foundation.md); [Core Model](../design/core-model.md#random-streams); [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)

## Context

[ADR-0006](0006-random-numbers.md) decided the generator and its tree of keys: a root key from a seed, child keys by label, one stream for each key, and one key for each purpose below the root. It left the exact construction to the Core Model. There, the root key of a seed and of a digest was the child with label 0 of a key that holds the seed or the digest, and the six purposes were six numbers. A root key and every other key were one type.

The review of the unit that builds the streams found three things. The second and the third need no defect in the code: the design allowed them.

**Verified,** with the code of that unit:

- The digest whose first byte is 42 and whose other bytes are zero gave the same eight words as the seed 42. A seed and a digest are different things, and gave one key by construction.
- For any key, the digest made of the bytes of its words gave the child of that key with label 0.

**By reading:**

- A caller who wants a stream of their own, and writes `root.derive(1)`, gets the key from which the engine creates its first individuals. The number 1 says nothing. Only a sentence of the documentation told the caller to derive below the label 4.
- A root key had a stream, like every key. That stream belongs to no purpose, and the examples of the documentation drew from it.

Inside gefe none of this does harm today: gefe makes digests with a hash, and names its purposes by constants. The first use by a caller is where it goes wrong, and it goes wrong without a word: two streams that should not depend on each other hold the same numbers.

## Decision

1. **A root key is a type of its own, `RootKey`.** It is made from a seed or from a digest. It has no stream, and no child by a number. It gives one thing: the key of a purpose.
2. **A purpose is an enumeration, `Purpose`**, with the six purposes of the Core Model. `root.for_purpose(Purpose::Variation)` is the key of that purpose. The labels behind the six stay 1 to 6, and are part of the reproducibility promise. Each label is the number of its variant, so that a purpose which is converted to a number gives its label. The public module of six numbers is not built.
3. **A root key is made in a domain of its own**: one domain for a seed and another for a digest, beside the domain of a stream and the domain of a child. No seed and no digest give the same key by construction, and no child of any key is a root key by construction.
4. **`Key` stays what it was below the root**: `derive(label)` for a child, with a 64-bit label, and `stream()` for its one stream.

## Options considered

- **The types as they were, and a warning in the documentation.** No code changes. The mistake stays possible, and nothing shows it when it is made. gefe's interfaces are built so that a wrong use does not compile where that can be had, and here it can.
- **Another label for the root of a digest, in the domain of children.** It separates a seed from a digest. A digest made of the words of a key would still give a child of that key.
- **A root key with domains of its own, and purposes as numbers.** It closes the first two findings and leaves the one that a caller is most likely to meet.
- **Both, as decided.** The cost is one more type, one enumeration, and one more call in the code of a caller: `RootKey::from_seed(seed).for_purpose(Purpose::Caller)`.

## Consequences

- A stream cannot be made without naming a purpose. A caller can still name a purpose of the engine, and then its name stands in the code.
- Every key and every stream differs from what the earlier construction gave. Nothing was released with it. The block function is unchanged, and so is its comparison with the reference; the evidence of [ADR-0006](0006-random-numbers.md) is about that function and stands.
- The construction now has four domain values. Each is a constant with a name, and a test writes each as a number of its own.
- A later purpose is a new variant with a new label. The enumeration is not exhaustive for code outside gefe, so adding one breaks no caller.
- The units that derive streams write `for_purpose` where the design wrote `derive(purpose)`.

## How it could be misread

- **As a protection against a hostile caller.** It is none. A seed is no secret and a key is none. The types keep an honest caller from a mistake.
- **As a rule that a caller may use one purpose only.** The types do not say that. The documentation of `Purpose` says which purpose is for a caller's own code, and why the others are named: so that a result can be repeated by someone who reads how gefe draws.
- **"Independent" as a proof.** Keys of different domains and labels are outputs of the block function for different inputs. That they do not depend on each other rests on the algorithm, as it does for every stream of gefe.
