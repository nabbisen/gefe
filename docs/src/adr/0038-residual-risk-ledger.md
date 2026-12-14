# ADR-0038: A ledger of residual risks

- **Status:** Proposed
- **Date:** 2026-12-15
- **Decision owner:** Owner. The acceptance of significant risk is reserved to the owner, and how accepted risks are kept is part of decision D-12, which is open. The record is decided together with it
- **Requirements:** CON-13, CON-17, VER-06, VER-12
- **Related:** D-08, D-12, D-14; [ADR-0001](0001-record-architecture-decisions.md), [ADR-0021](0021-trust-boundaries.md), [ADR-0034](0034-releases-and-distribution.md), [ADR-0035](0035-rfcs-handoffs-and-reviews.md), [ADR-0037](0037-evaluator-checks-and-isolation.md); [Residual Risks](../project/residual-risks.md), [Risk Register](../project/risk-register.md), [Threat Model](../design/threat-model.md#residual-risks)
- **Supersedes in part:** [ADR-0034](0034-releases-and-distribution.md): what a release review looks at, and what the release report holds. The review looks at every entry of the ledger, and the report gives the state of each

## Context

Stage S3 left eleven risks that no design removes, and put them to the owner in one list, to accept or to send back (decision D-12). The list was tied to the risk register, which holds every risk of the project.

The owner sent the request back on 2026-12-15: the risks are to be reviewed carefully against what the owner wants of the design, and if all or some are accepted, the architect is to consider whether they should be documented and managed in a schedule or in some kind of ledger.

What was missing is plain once it is asked for. An accepted risk had no owner's date, no point at which anyone looks at it again, no statement of what would end it, and no check that a user is told. Three of the eleven can be reduced or ended by a design, and the first request accepted them for good. Nothing would have brought any of them back to the owner.

**Verified.** Nothing. This record is a procedure, and no release has been made by it.

## Decision

**The residual risks are kept in one ledger, [Residual Risks](../project/residual-risks.md), and the release procedure carries it.**

1. **Only the owner accepts, closes, or changes the kind of an entry.** An entry carries the date of its acceptance and the decision that gave it. An entry without one is proposed, and nothing is built on it as if it were accepted.
2. **An entry is accepted as lasting, or for a time.** Lasting: no design removes it, and it is managed for as long as gefe exists. For a time: the entry names the milestone or the decision that reduces or ends it, and the roadmap shows it.
3. **Every release review looks at every entry.** The release report gives the state of each: unchanged, changed or closed, with the reason, and proposed where the owner has not accepted it. This is the point at which the record changes [ADR-0034](0034-releases-and-distribution.md): the nine areas of the review and the content of the report stand, and the ledger is added to both. The owner approves a release with that state in view.
4. **Every entry names what reopens it at once.** When that happens, the architect puts the entry to the owner without waiting for a release.
5. **Every entry names where a user is told,** in the words a user needs at the moment of deciding, on the first page of what it concerns, and the milestone from which that page has to exist. From the release that follows that milestone, the release review checks that the page exists and says it.
6. **A new residual risk enters through a milestone.** The outcome of its RFC names it ([ADR-0035](0035-rfcs-handoffs-and-reviews.md)). It is put to the owner at the latest with the next release, and the notes of that release name it whether it is accepted by then or not.
7. **Nothing is deleted.** A closed entry stays, with the date and the reason. The page has a history.
8. **The ledger is a page of the documentation,** changed like any other page. Its entries have numbers, which are never used again.

The risk register stays what it is: every risk of the project, with its mitigation, reviewed at every stage gate and release. The ledger holds only what the owner is asked to accept.

## Options considered

| Option | Outcome |
|---|---|
| The list in the decision request, tied to the risk register (the first request) | Nothing new to keep. A decision request is not rewritten once it is decided, so the list could not change, and the register does not say what the owner accepted, or when |
| A column in the risk register | One page. The register has every kind of risk, and most of its rows are not residual. What the owner accepted would be hard to find among them |
| Dates in the roadmap only | Visible where the plan is. A lasting risk has no date, and would fall out |
| **A ledger of its own, carried by the release procedure (chosen)** | One page for what the owner accepted. A release cannot be reported without it |

## Consequences

- Each release review has one more step, and each release report one more table.
- A milestone that is moved shows in the ledger, because an entry for a time names it.
- The ledger can become a form that is filled in. What works against that: the triggers of rule 4, and the check of rule 5, which reads a page and not the ledger.
- The decision request D-12 points to the ledger, and is decided once. Later acceptances are recorded in the ledger, with their date.

## How it could be misread

- **An accepted risk as a risk that is dealt with.** Acceptance says that the owner knows it and takes it. The entry says what keeps it small.
- **"For a time" as a promise of a date.** The plan has no dates. The entry names what ends it, and the point at which the owner decides again.
- **The ledger as the list of every risk.** That is the risk register.

## Open points

- The form of the ledger's table in a release report: the first release review.
