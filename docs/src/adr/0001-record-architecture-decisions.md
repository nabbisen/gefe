# ADR-0001: Record architecture decisions

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect. The owner requires that ADRs be kept; their form and place are a matter of documentation structure.
- **Related:** [ADR-0035](0035-rfcs-handoffs-and-reviews.md); [RFC 000](https://github.com/nabbisen/gefe/blob/main/rfcs/done/000-rfc-lifecycle-policy.md)

## Context

The owner requires the project to keep architecture decision records. The project also runs an RFC process. Its policy, RFC 000, leaves open whether RFCs double as decision records, and it warns against a second status system growing beside the RFC folders.

gefe will make many decisions that are not units of work: how randomness is seeded, how fitness is represented, where crate boundaries lie. Such a decision is made once, holds for years, and is relied on by many RFCs.

## Decision

Keep ADRs as a separate, small log in `docs/src/adr/`, one decision per record.

- An **RFC** proposes work: what will be built or changed, with scope and acceptance criteria. Its lifecycle ends when the work ships, or when the RFC is withdrawn.
- An **ADR** records a decision: the context, the options, the choice and its consequences. It has no work status. It is in force from acceptance until another ADR supersedes it.
- An RFC cites the ADRs it relies on. When writing an RFC requires a new architectural decision, that decision gets its own ADR.
- Each ADR names its decision owner: the owner, for matters reserved to the owner; otherwise the architect.
- An accepted ADR is not rewritten. A changed decision is a new ADR that supersedes the old one.

## Options considered

1. **RFCs double as ADRs.** One document type instead of two. But decisions would be scattered through work proposals and found only by reading RFCs that finished long ago, and changing a decision would mean editing a historical RFC.
2. **A separate ADR log.** Chosen. Decisions are short, easy to find, and independent of scheduling.
3. **Decisions only in the architecture description.** The current design would be clear, but the rejected alternatives and the reasons would be lost. RFC 000 describes the same loss for deleted RFCs.

## Consequences

- Architecture pages describe the design as it is and link to ADRs for the reasons.
- Two document types must be kept apart. One rule prevents a second status system: an ADR never carries work status, scheduling or handoffs.
- The index in the [ADR overview](README.md) is updated in the same commit as any ADR.
