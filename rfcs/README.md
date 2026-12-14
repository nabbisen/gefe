# gefe RFCs

An RFC proposes a change of substance to gefe: what will be built or changed, and why. The lifecycle of RFCs is defined by [RFC 000](done/000-rfc-lifecycle-policy.md). This project uses its **5-folder variant**.

## Layout

```
rfcs/
  README.md     this index
  proposed/     under review; implementation must not start
  accepted/     review complete; implementation may start
  done/         implemented
  archive/      withdrawn or superseded
  handoffs/     NNN-slug/ companion documents for implementation (created when first needed)
```

The folder an RFC lives in is the source of truth for its state. The `Status` field inside the file mirrors it and changes in the same commit as the move. The optional `draft/` folder of RFC 000 is not used.

## Project conventions

These supplement RFC 000 and do not replace any part of it.

- **Numbering.** RFCs are numbered from `001`. `000` is the lifecycle policy itself.
- **Acceptance.** An RFC moves from `proposed/` to `accepted/` when its design review is complete. It must fall within the roadmap the owner has authorized. A decision reserved to the owner (major scope, major architecture, a compatibility break, a security boundary) needs the owner's authorization first, and the RFC records it.
- **Release tags.** The status of an implemented RFC carries the release tag without a `v` prefix: `**Status.** Implemented (0.1.0)`.
- **Decisions.** An architectural decision that outlives the RFC is recorded as an [ADR](../docs/src/adr/README.md) and cited from the RFC.
- **Order and priority.** The planned order of RFCs is kept in the [roadmap](../ROADMAP.md).

## Index

### Proposed

None yet.

### Accepted

None yet.

### Implemented

| ID | Title | Shipped in |
|----|-------|------------|
| 000 | [RFC lifecycle policy](done/000-rfc-lifecycle-policy.md) | In effect since project initialization; precedes the first release |

### Archive

None yet.
