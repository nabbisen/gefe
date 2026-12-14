# Architecture Decision Records

An architecture decision record (ADR) captures one decision that shapes gefe's architecture: the context, the options considered, the choice, and its consequences.

## ADRs and RFCs

gefe keeps both. They answer different questions.

| | RFC | ADR |
|---|---|---|
| Answers | What will we build or change, and why? | Which option did we choose, and why? |
| Unit | A theme of work, with scope and acceptance criteria | One decision |
| States | Proposed, Accepted, Implemented, Withdrawn, Superseded | Proposed, Accepted, Rejected, Superseded |
| Ends | When the work ships, or the RFC is withdrawn | Never. It stays in force until another ADR supersedes it |
| Lives in | [`rfcs/`](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md) | `docs/src/adr/` |

An RFC cites the ADRs it relies on. An ADR never carries work status, scheduling or handoffs; those belong to RFCs. The reasoning is in [ADR-0001](0001-record-architecture-decisions.md).

## Conventions

- **File name.** `NNNN-short-title.md`, four digits, numbered in order of creation. Numbers are never reused.
- **Status.** `Proposed`, `Accepted`, `Rejected`, or `Superseded by ADR-NNNN`.
- **Decision owner.** Each ADR names who decides: the owner, for matters reserved to the owner; otherwise the architect.
- **No rewriting.** An accepted ADR is changed only in its status and links. A changed decision is a new ADR that supersedes the old one.
- **Index.** The table below is updated in the same commit as any ADR.

New ADRs start from the [template](template.md).

## Index

| ADR | Title | Status | Decision owner |
|---|---|---|---|
| [0001](0001-record-architecture-decisions.md) | Record architecture decisions | Accepted | Architect |
