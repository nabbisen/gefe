# gefe RFCs

An RFC proposes a change of substance to gefe: what will be built or changed, and why. The lifecycle of RFCs is defined by [RFC 000](done/000-rfc-lifecycle-policy.md). This project uses its **5-folder variant**.

## Layout

```
rfcs/
  README.md     this index
  proposed/     under review; implementation must not start
  accepted/     review complete; work starts on the owner's word
  done/         implemented
  archive/      withdrawn or superseded
  handoffs/     NNN-slug/ companion documents for implementation
  templates/    the forms of an RFC, a handoff, a unit of work, a review request and a review
```

The folder an RFC lives in is the source of truth for its state. The `Status` field inside the file mirrors it and changes in the same commit as the move. The optional `draft/` folder of RFC 000 is not used.

## Project conventions

These supplement RFC 000 and do not replace any part of it.

- **Numbering.** RFCs are numbered from `001`. `000` is the lifecycle policy itself.
- **Acceptance.** An RFC moves from `proposed/` to `accepted/` when its design review is complete. It must fall within the roadmap the owner has authorized. A decision reserved to the owner (major scope, major architecture, a compatibility break, a security boundary) needs the owner's authorization first, and the RFC records it.
- **Release tags.** The status of an implemented RFC carries the release tag without a `v` prefix: `**Status.** Implemented (0.1.0)`.
- **Decisions.** An architectural decision that outlives the RFC is recorded as an [ADR](../docs/src/adr/README.md) and cited from the RFC.
- **Order and priority.** The planned order of RFCs is kept in the [roadmap](../ROADMAP.md).
- **One RFC for each milestone.** An RFC carries the title of its milestone in the [implementation plan](../docs/src/project/implementation-plan.md), and every acceptance criterion of that milestone. A change of substance outside a milestone gets an RFC of its own.
- **Handoffs.** One handoff for each RFC: `handoffs/NNN-slug/README.md` is the entry point, and each unit of work is a file `NN-slug.md` beside it. A unit is written as `NNN/NN`. Work on a handoff starts on the owner's word.
- **Before a release exists.** An RFC whose work is complete moves to `done/` with `**Status.** Implemented (unreleased)`, and gets the release tag when the release exists.
- **Forms.** The parts of an RFC, a handoff, a unit, a review request and a review are fixed by [ADR-0035](../docs/src/adr/0035-rfcs-handoffs-and-reviews.md). The templates are in [`templates/`](templates/).

## Index

### Proposed

| ID | Title | State |
|----|-------|-------|
| 002 | [Library](proposed/002-library.md) | Milestone M2. Proposed on 2026-12-30, with its handoff in [`handoffs/002-library/`](handoffs/002-library/README.md). The owner decided the five points that it listed for the owner on 2026-12-30. The development team read it and named nine points, which it decides since 2026-12-30. It is accepted when the team has confirmed that nothing stops a unit. Work starts on the owner's word |

### Accepted

None.

### Implemented

| ID | Title | Shipped in |
|----|-------|------------|
| 000 | [RFC lifecycle policy](done/000-rfc-lifecycle-policy.md) | In effect since project initialization; precedes the first release |
| 001 | [Kernel](done/001-kernel.md) | Unreleased. Milestone M1, which ended on 2026-12-29: the RFC has its outcome, and [`handoffs/001-kernel/`](handoffs/001-kernel/README.md) the outcome of each review |

### Archive

None yet.
