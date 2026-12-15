# ADR-0035: RFCs, handoffs and review requests

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Architect. The owner's rules fix the roles and what each document has to contain. This record fixes the form and the place
- **Answers:** Q-38
- **Requirements:** CON-07, CON-12, CON-13, CON-14, CON-16
- **Related:** D-11, D-13; [ADR-0001](0001-record-architecture-decisions.md), [ADR-0022](0022-limits.md), [ADR-0028](0028-testing-strategy.md), [ADR-0029](0029-code-policies.md), [ADR-0031](0031-milestones.md), [ADR-0032](0032-measurement-and-allowances.md), [ADR-0033](0033-ci-and-gates.md), [ADR-0034](0034-releases-and-distribution.md); [RFC 000](https://github.com/nabbisen/gefe/blob/main/rfcs/done/000-rfc-lifecycle-policy.md); [Project Charter](../project/charter.md)
- **Superseded in part by:** [ADR-0041](0041-architect-builds-the-foundation.md), for a unit that the architect builds by the owner's decision: who builds it, who reviews it, who writes its review request, and what the acceptance of its RFC waits for

## Context

The [charter](../project/charter.md) describes how work moves: the architect writes an RFC and, once it is accepted, a handoff; the development team implements and returns a review request with its evidence; the architect reviews. It left the form and the place of handoffs and review requests to this stage, to be fixed before the first implementation task.

What is fixed already:

- The owner's rules (ROLES) list what an RFC, a handoff and a review request have to contain, and name the outcomes of a review.
- RFC 000 gives RFCs their folders and states, and gives handoffs a place beside them: one directory for each RFC, without a state of its own.
- The work is managed through files. The owner is told the path of one entry point, not a list of files.
- Completion is shown by actual output (CON-12). A milestone is a whole state of the project with a short report (CON-13). Nothing differs from the approved design silently (CON-14). Roadmap, RFCs, handoffs, code, tests and releases can be traced to each other (CON-16).

[ADR-0001](0001-record-architecture-decisions.md) separates the two kinds of record: an RFC proposes work and has a state; an ADR records a decision and has none.

This record refers to records that the owner decides: on milestones, and on measurement and allowances. Where it does, it follows the owner's decision there.

## Decision

### The chain

```text
milestone --> RFC --> handoff --> unit --> commits --> review request --> review
                                                                           |
            release <-- roadmap, changelog, matrix <-- outcome in the RFC <-+
```

Each link names its neighbors, so that the chain can be followed in both directions.

| Document | Names |
|---|---|
| RFC | Its milestone; the requirement rows it meets; the ADRs it relies on |
| Unit of a handoff | Its RFC; the acceptance criteria it covers |
| Commit | Its unit, in the message |
| Review request | Its unit; the commit to be reviewed and the commit it started from |
| Outcome in the RFC | The units, their reviews, the deviations, the debt, the values of the limits and the targets that were measured |
| [Traceability Matrix](../project/traceability.md) | For each requirement row: its milestone, and the tests once they exist |
| Release report | The RFCs that the release ships |

A unit is written as the number of its RFC and its own number: `001/03`.

### The RFC

1. **One RFC for each milestone**, with the milestone's title ([ADR-0031](0031-milestones.md)). A change of substance that belongs to no milestone gets an RFC of its own.
2. **Written one milestone ahead.** The first RFC is written when the plan is authorized. Each later one is written while the milestone before it is under review. Numbers are given when an RFC is written (RFC 000), so the roadmap lists the planned RFCs by milestone.
3. **Its parts are fixed**, in a template in the RFC directory: summary; motivation; scope and what is left out; requirements and constraints; design; alternatives; compatibility; security and operation; testing and verification; acceptance criteria; units of work; dependencies and risks; open questions; outcome.
4. **It is the program design of its milestone.** It fixes what the plan leaves open: the names of public items, the data structures, the lists of samples. Data structures come first. For each limit it names what sets the value, and a provisional value to build with. The value that results enters the table of limits, and the outcome of the RFC records it. Setting it is no change of the design ([ADR-0022](0022-limits.md), [ADR-0032](0032-measurement-and-allowances.md)).
5. **It cannot weaken the plan.** Every acceptance criterion of its milestone appears in it, each with the test or the command that shows it. A criterion is dropped or weakened only by the owner's decision.
6. **It is accepted** by the architect, when the development team has read it, its questions are answered, and no open question blocks a unit. A matter reserved to the owner is decided by the owner first, and the RFC records the decision. The owner sees every RFC, and can reopen it.

### The start of work

1. The owner authorizes the plan (decision D-13). That authorizes no implementation yet.
2. The architect writes the RFC of a milestone and, once it is accepted, its handoff.
3. **Work on a milestone starts on the owner's word**, which is asked for when the handoff is ready. No handoff is worked on before it.
4. The first such word is the authorization of implementation.
5. The use of a service outside the project needs an authorization of its own. It is asked for together with the word for the milestone that first uses the service, with what is known by then about the service and its cost ([ADR-0033](0033-ci-and-gates.md)).
6. Before the first handoff is worked on, the owner names the place where review requests and reviews are exchanged.

### The handoff

1. **Place.** `rfcs/handoffs/NNN-slug/`, with the number and the slug of its RFC. It has no state of its own (RFC 000).
2. **Entry point.** `README.md` names the RFC, lists what to read before the work, says what holds for every unit, and lists the units with their order and what each depends on. The architect records the outcome of each review there at once, with any condition.
3. **One file for each unit**, `NN-slug.md`. A unit is a change that can be reviewed by itself and leaves the project whole: it builds, and every test passes.
4. **The parts of a unit are fixed**, in a template: title; purpose; background; RFC and requirements; what changes; what must not change; required implementation; required tests; required documentation; acceptance criteria; prohibited shortcuts; modules and boundaries; compatibility; security; known risks; required evidence; form of the review request. A part that is the same for every unit is written once in the README, and the unit refers to it. No part is left out without a word.
5. **A handoff does not decide.** Where it disagrees with its RFC, the RFC holds. When the work shows that the design cannot be built as written, the RFC is changed first, and the handoff after it.
6. **When to stop and ask.** The README of every handoff carries the same list: an unclear or contradictory requirement; a design that cannot be built as written; a change to a public item that the unit does not name; a concern about security; a possible loss of data or of compatibility; a change far outside the unit; a required test that cannot be run; a defect elsewhere that blocks the work; several reasonable ways that differ in design; a cost or a risk that is much higher than expected. The development team then stops that part, and asks the architect in writing.
7. **A check comes first where the cut asks for one.** Where a milestone begins by reading its records against working code ([ADR-0031](0031-milestones.md)), that reading is the first unit of the handoff. Its review request holds the records that were read, the code that tried them, and each difference that was found, or the statement that none was. The code stays in the repository as tests where it can. A difference changes the record through an ADR, and the RFC after it. No other unit of the milestone starts before this unit is approved.

### What this record does not fix

How the members of the team share the repository while a unit is in work is fixed by the owner's rules for the team (RULES), and is not repeated here. A contribution from outside follows the public policies (D-11). This record fixes what a review request names, which is a commit, and what holds at the end of a milestone: every unit is approved, and every gate of a push has passed on the commit that the outcome names ([ADR-0033](0033-ci-and-gates.md)).

One kind of change is reviewed earlier. A change to one of a few named things is reviewed by the architect before it reaches the main branch. [ADR-0029](0029-code-policies.md) lists them: among them the formats, the readers, the gates and the lists of lints. [ADR-0033](0033-ci-and-gates.md) adds the workflows of CI and the scripts that a gate runs. A unit that changes one of them says so, and its request names a commit that the main branch does not hold yet.

### The review request

1. **One request for each unit**, written by the development team when the unit is complete in their judgment.
2. **Its parts are fixed**, in a template. The head: the unit, the commit to be reviewed, the commit it started from. Then eleven parts: summary of the implementation; requirements addressed; files changed; important decisions; differences from the approved design; tests executed; test results; results of the build and of static analysis; unresolved issues; known limitations; what the review should focus on.
3. **Evidence is output.** For each check: the command as it was run, and its output. A check that was not run is listed as not run, with the reason. Nothing is reported as passed that was not executed (CON-12).
4. **A request names a whole state.** It points to a commit at which the project builds and passes its gates, never to a patch.
5. **A request is not edited after it is handed over.** A further round is a new request that names the one before.
6. **Requests and reviews are working papers.** They are exchanged outside the repository, in a place that the owner arranges. What lasts of them enters the repository: the outcome of each review in the README of the handoff, and the outcome of the milestone in the RFC.

### The review

1. **The architect reviews** against the acceptance criteria of the unit, the rules that hold for every milestone, and the points that [ADR-0029](0029-code-policies.md) lists for review.
2. **The reviewer runs the gates.** The output in a request is evidence of what the team did. Approval rests on what the reviewer has run.
3. **The outcome is one of six**, in the owner's terms: approved; conditionally approved; corrections required; design revision required; requirements clarification required; owner decision required.
4. **A finding states** the problem, why it matters, its severity, the evidence, the action that is required or recommended, the state that is expected afterwards, the tests to add, and whether a document has to change.
5. **Passing tests are not enough for approval**, and a difference from what the reviewer expected is no reason to return work that conforms to the design and the requirements.
6. **A correction that touches the approved design is not a correction.** It is a change, and follows the rule below.

### Changing an approved design

A design that was approved changes through an ADR, which states what a change request has to state: the reason, the present design, the proposed one, the alternatives, and the effect on users, implementation, tests, compatibility, security and schedule. The RFC is then brought into line, with a line that says what changed and by which record. The owner decides a change that materially affects scope, major requirements, compatibility, the timing of a release, security risk, or the direction of the project.

### The end of a milestone

When every unit is approved, the architect checks the milestone as a whole, against its acceptance criteria and against the rules that hold for every milestone. The architect then:

1. writes the **outcome** into the RFC: what was delivered; the deviations, each with its ADR; the debt, each item with the milestone that resolves it or the reason it stays; the values of the limits, each with what set it; the targets that were measured, with their results; the risks that remain and the next steps; a summary of the evidence, with the commit (CON-13);
2. moves the RFC to `done/`. Its status names the release that ships it, and reads "unreleased" until that release exists;
3. updates the roadmap, the changelog, and the test column of the matrix;
4. reviews the roadmap: what the milestone taught about pace, risks and the milestones ahead;
5. reports to the owner, with the path of the RFC.

Debt that is open is listed in the roadmap until it is resolved.

### What the owner is told

| Event | Entry point |
|---|---|
| A handoff is ready | The README of the handoff. The owner's word then starts the work on it. Where the milestone first uses a service outside the project, what is known about the service and its cost comes with it |
| A unit is to be reviewed | The review request |
| A milestone has ended | The RFC, with its outcome |
| A release is proposed | The release report ([ADR-0034](0034-releases-and-distribution.md)) |
| A decision is needed | The entry in [Open Decisions](../project/open-decisions.md) |

## Options considered

Where review requests are kept:

| Option | Assessment |
|---|---|
| In the repository, beside the handoff | Everything in one place. RFC 000 keeps that directory for current documents that help to implement, and asks that review notes stay out of it. Each round of each unit would stay in the history for good, with output that is long and soon of no use |
| In the repository, in a directory of their own | The same weight, and a second place that has to be kept consistent with the RFCs |
| **Working papers outside the repository, with the outcome in the RFC (chosen)** | The repository holds what lasts: the decision, the deviations, the debt, and where the evidence was taken. The cost: the full output of a review is not in the public history. A release has its own report, which is |

How large a handoff is:

| Option | Assessment |
|---|---|
| One document for a milestone | It cannot be reviewed in parts, and the first review comes when everything is built |
| **One file for each unit, with the common parts written once (chosen)** | Each unit is reviewed by itself. The README keeps the units from repeating each other |

## Consequences

- Before any code is written for a milestone, three documents exist, and the owner has said that work may start: the plan's criteria, the RFC, and the handoff. That is the cost of design before implementation, and it is paid on purpose.
- The architect writes the RFC and reviews the work against it. An error in the RFC is therefore found by the development team's questions, by the tests that are written from the design, and by the owner. The team reads a proposed RFC before it is accepted.
- The public history shows commits and outcomes, and not the rounds of review between them.
- The matrix gains its test column with the first milestone that has tests, and the generator of the pages has to read it from the code or from a list. That is decided in the first RFC.

## How it could be misread

- **"Accepted" and "approved" are different words on purpose.** An RFC and an ADR are accepted. A unit of work is approved, by a review.
- **A handoff as a second design.** It says how to build and verify what the RFC decided. It decides nothing.
- **A request's output as proof.** It shows what was run. The reviewer runs the gates again.
- **"Conditionally approved" as approved.** The conditions are listed, and each becomes a correction, a unit, or debt that the roadmap shows.

## Open points

- How the matrix takes the names of tests: in the first RFC.
- How a contribution from outside the team is handed in and reviewed: with the owner's decision on public policies (D-11).
