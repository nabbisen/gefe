# ADR-0041: The architect builds the first foundation

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Owner. Decided on 2026-12-15: the architect builds the first foundation and codebase of the project, in the place of the development team. How a unit is then reviewed, and when its RFC is accepted, follows from that and is the architect's proposal, which the owner can change
- **Requirements:** CON-12, CON-14, CON-16
- **Related:** D-13; [ADR-0029](0029-code-policies.md), [ADR-0033](0033-ci-and-gates.md), [ADR-0035](0035-rfcs-handoffs-and-reviews.md); [Project Charter](../project/charter.md)
- **Supersedes in part:** [ADR-0035](0035-rfcs-handoffs-and-reviews.md), for a unit that the architect builds: who builds it, who reviews it, who writes its review request, and what the acceptance of its RFC waits for

## Context

The [charter](../project/charter.md) and [ADR-0035](0035-rfcs-handoffs-and-reviews.md) divide the work: the architect designs, the development team builds, the architect reviews. Two conditions rest on that division. An RFC is accepted when the development team has read it and its questions are answered. A unit is approved by a reviewer who did not build it.

When the first RFC and the draft of its handoff were ready, the owner decided otherwise for the start. In the owner's words: the architect is to "build the first foundation and codebase of the project, instead of dev team".

The first foundation is where a fault costs most. The gates, the lists of lints, the generator of random numbers and the order of a ranking are inherited by everything later. The one who designed them knows what each rule is for, which serves the building. The same person is the worst reader of the result: the one who wrote a rule reads into the code what the rule meant. The division of roles existed to prevent exactly that, so this record has to put something in its place.

## Decision

1. **The architect builds the units of the first handoff, in their order,** as the development team would have: to the handoff, one unit at a time, with the evidence that the unit asks for.
2. **How far.** The architect reads "the first foundation and codebase" as the first milestone. The owner can hand the remaining units to the development team at the end of any unit, and can say that less or more was meant. The README of the handoff says who built each unit.
3. **Design still comes first.** The architect builds what the RFC says. Where the design cannot be built as written, the RFC is changed first, in a commit of its own that says why, and then the code. Nothing differs from the design silently (CON-14). The builder does not use the knowledge of the design to skip a required test.
4. **The one who builds does not review.** A unit that the architect built is read by a second reviewer who did not build it. That reviewer is given the unit, the RFC and the code, and not the builder's account of them. The findings are taken up or answered one by one, and the outcome in the handoff names who built the unit, who read it, and how many findings there were.
5. **The owner is the reviewer of last resort.** The review request of each unit goes to the owner, in the form that [ADR-0035](0035-rfcs-handoffs-and-reviews.md) fixes, with its evidence. The owner can review any unit, and can reopen one.
6. **A change that is reviewed before it reaches the main branch** ([ADR-0029](0029-code-policies.md), [ADR-0033](0033-ci-and-gates.md)) is read by the second reviewer before it reaches the main branch.
7. **The gates are the same.** No gate, no required test and no piece of evidence is dropped because the designer is the builder.
8. **The RFC of a milestone that the architect builds is accepted** when a second reviewer has read it together with its handoff, the findings are taken up, no open question blocks a unit, and the owner has said that the work may start. The reading by the development team is no condition of it.
9. **Everything else of [ADR-0035](0035-rfcs-handoffs-and-reviews.md) stands,** and holds as written for every unit that the development team builds.

## Options considered

- **The architect builds, and a second reviewer reads.** Chosen. It keeps the one thing that the division of roles was for.
- **The architect builds and reviews.** A review by the builder is no review. It would also make the rule of [ADR-0029](0029-code-policies.md) on changes that need a second look empty for the very changes that it names: the gates and the lists of lints.
- **The architect builds, and every unit waits for the owner's review.** The safest, and it makes the owner read every line of code. The owner keeps that right in point 5 without the duty.
- **Keep the division for the first milestone too.** It is what the records had. The owner decided otherwise.

## Consequences

- The first milestone is built by the one who designed it. Questions that a builder would have asked in writing are settled by changing the RFC, and each such change is a commit that can be read.
- A reading of the design by a builder who did not write it does not happen before the code exists. The second reviewer's reading of the RFC and of the handoff took its place, and found a defect that such a builder would have met: an error type that another crate could not have raised.
- The development team meets a codebase that exists. What it reads first changes, and the team's first unit is the one that the owner hands to it.
- The outcome column of the handoff names two parties for these units, and the review of the milestone says which units were built by whom.

## How it could be misread

- **As a lasting change of roles.** It is a decision for the first foundation. The charter stands.
- **As leave to design while building.** Point 3 forbids it: a change of design is a change of the RFC, made first and in the open.
- **As a lighter review.** The second reviewer's findings are recorded with their number, and none is dropped without an answer.
- **As the architect's approval of the architect's work.** The outcome says who read the unit. Where nobody but the builder read it, it says that, and the unit is not approved.

## Open points

- Where the development team begins is the owner's to say.
