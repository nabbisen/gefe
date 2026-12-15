# Residual Risks

*Started on 2026-12-15, after the owner's review of the design. Status: **in force**. The owner accepted the twelve entries on 2026-12-15: the first eleven with decision D-12 of [Open Decisions](open-decisions.md), and the risk of the twelfth with decision D-14. The rules are those of [ADR-0038](../adr/0038-residual-risk-ledger.md), which is accepted. No release has been made yet, so no entry has been looked at again.*

A residual risk is one that remains after the design has done what it can. Accepting it is reserved to the owner by the [charter](charter.md). This page is the ledger of those risks: what each is, what keeps it small, where a user is told, when it is looked at again, and what would end or change it.

The [Risk Register](risk-register.md) holds every risk of the project, with its mitigation. The [Threat Model](../design/threat-model.md#residual-risks) shows where each of these arises in the design. This page holds only what the owner has accepted, or is asked to accept.

## Rules of the ledger

The rules are those of [ADR-0038](../adr/0038-residual-risk-ledger.md), in short:

1. Only the owner accepts, closes, or changes the kind of an entry. An entry without a date of acceptance is proposed.
2. An entry is accepted as lasting, or for a time. An entry for a time names what reduces or ends it, and the [roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md) shows it.
3. Every release review looks at every entry, and the release report gives the state of each.
4. Every entry names what reopens it at once, without waiting for a release.
5. Every entry names where a user is told, and the milestone from which that page has to exist. From then on, the release review checks that the page says it.
6. A new residual risk enters through a milestone, and is put to the owner at the latest with the next release.
7. Nothing is deleted.

## Overview

| No. | What remains | Kind | Accepted |
|---:|---|---|---|
| 1 | Code that a user supplies can hang, use up memory, break its contract, or do what it should not with files and the network | For a time, in part | 2026-12-15, by decisions D-08 and D-12 |
| 2 | Memory is bounded by settings and estimated at admission. It is not capped | For a time | 2026-12-15, by decision D-12 |
| 3 | A candidate that passes every gate can still be wrong for its purpose | Lasting | 2026-12-15, by decision D-12 |
| 4 | Whoever starts a job names its policy. gefe cannot know who has seen the held-out rows, nor how often they were used to choose | Lasting | 2026-12-15, by decision D-12 |
| 5 | A consistent rewrite of records is not found without a digest kept outside. A reviewer's name is not verified | Lasting | 2026-12-15, by decision D-12 |
| 6 | A receiving system can drop a guard, skip the check, or compute the rule with another math library | Lasting | 2026-12-15, by decision D-12 |
| 7 | A bundle that has left is not reached by a later verdict | Lasting | 2026-12-15, by decision D-12 |
| 8 | A job that a signal, a crash or a power failure ends is lost, and is run again | For a time | 2026-12-15, by decision D-12 |
| 9 | The reproducibility promise is shown only where the comparison ran, and it assumes a process whose floating-point environment nobody changed | Lasting | 2026-12-15, by decision D-12 |
| 10 | Carried code can hold a defect that its reference does not reveal | Lasting | 2026-12-15, by decision D-12 |
| 11 | Tests do not show the absence of defects | Lasting | 2026-12-15, by decision D-12 |
| 12 | Governed jobs are released, and can be relied on, before anyone outside the project has reviewed the governed path | For a time | 2026-12-15, by decision D-14, and the terms of the entry with decision D-12 |

## The entries

### 1. Code that a user supplies

- **What keeps it small.** By decision D-08: from the first release, the values that an evaluator returns are checked, a sample of candidates is evaluated twice, and the answers that the caller states are checked before the run ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)). Governed execution takes no such code.
- **Where a user is told.** The first page about a fitness function of one's own, with the library. It lists what the checks do not find. From M2.
- **Looked at again.** Every release. The design of isolated evaluation (questions Q-45 and Q-46).
- **Reopened at once when** a user reports a run that could not be ended, or a wrong result that the checks let through.
- **Ends or changes when** isolated evaluation is released. A run that uses workers is then ended when its evaluator does not return. The risk does not end there. What remains becomes a lasting entry of its own, and is put to the owner then: a run inside the process, which still cannot be ended; a function that is wrong in the same way every time; and what an evaluator does besides returning a value.

### 2. Memory is not capped

- **What keeps it small.** A ceiling on every count. The estimate of admission is held against a measured peak when it is built. A limit of the operating system, set by whoever runs the job.
- **Where a user is told.** The table of limits, with the experiment command, from M3. The operations guide, with jobs, from M9.
- **Looked at again.** Every release. The design of isolated evaluation, which says whether a job and a worker run under a limit that gefe sets (Q-45).
- **Reopened at once when** a run takes more memory than its estimate.
- **Ends or changes when** that design is decided. Either gefe sets a limit, on the platforms where its own rules and the platform allow one, or the owner accepts the risk as lasting, with the differences between the platforms stated. A limit on the memory of a process needs a call that the standard library does not offer, so the second may be the outcome ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)).

### 3. A candidate that passes every gate can still be wrong

- **What keeps it small.** Held-out rows, a declared domain, human review, the check on receipt. A bundle calls itself a decision aid.
- **Where a user is told.** The page on what "validated" says, with the gates on a fit, from M6. The reviewer's guide, from M11.
- **Looked at again.** Every release. The review from outside (D-14).
- **Reopened at once when** a candidate that passed every gate is found wrong in use.

### 4. gefe does not know who approved a policy, or who has seen the held-out rows

- **What keeps it small.** The digest of the policy, stated by whoever relies on the result. The review sheet says what the rows are for.
- **Where a user is told.** The guide to writing a policy, from M8. The reviewer's guide, from M11.
- **Looked at again.** Every release. The design of a listener, if one is scheduled (question Q-41).
- **Reopened at once when** gefe gets identities or a register of jobs.

### 5. Records can be rewritten consistently

- **What keeps it small.** The digest of a manifest, kept where approvals are kept, and stated to the check on receipt. Authority stays with the receiving system.
- **Where a user is told.** The operations guide, from M9. The guide for the receiving side, from M11.
- **Looked at again.** Every release. Before version 1.0, with the question of signed records.
- **Reopened at once when** records are found rewritten in use.

### 6. A receiving system can drop a guard

- **What keeps it small.** A bundle has no form of the rule that lacks its guard. Test vectors. The check on receipt.
- **Where a user is told.** The guide for the receiving side, from M11.
- **Looked at again.** Every release.
- **Reopened at once when** a receiving system is found to use a rule without its guard.

### 7. A bundle that has left is not reached by a later verdict

- **What keeps it small.** A date to review by. One digest that identifies the bundle.
- **Where a user is told.** The guide for the receiving side, from M11.
- **Looked at again.** Every release.
- **Reopened at once when** a withdrawn candidate is found in use.

### 8. An interrupted job is lost

- **What keeps it small.** A directory without a manifest is never a result. The stop request ends a job in order. A job can be repeated bit for bit, so what is lost is time, and never a result that is wrong.
- **Where a user is told.** The operations guide, with jobs, from M9.
- **Looked at again.** Every release. The owner decides again at the release review that follows the first release with governed jobs, when jobs have been run with a release, and before version 1.0 at the latest.
- **Reopened at once when** jobs run for hours in use, or a user loses one to a signal.
- **Ends or changes when** a job ends in order on a signal or resumes from a checkpoint, or the owner accepts the risk as lasting.

### 9. The reproducibility promise holds where it was shown

- **What keeps it small.** The comparison of whole runs is made on Linux, macOS and Windows from the first milestone (decision D-09). The promise is published per platform. A check of the floating-point environment at the start of a run and of each worker.
- **Where a user is told.** The page on what reproducibility promises, with the library, from M2.
- **Looked at again.** Every release.
- **Reopened at once when** two supported platforms give different results.

### 10. Carried code can hold a defect

- **What keeps it small.** Pinned references, fuzzing, mutation testing.
- **Where a user is told.** The documentation of the crate that carries the code, from M1.
- **Looked at again.** Every release. The review from outside (D-14).
- **Reopened at once when** a defect is found in carried code.

### 11. Tests do not show the absence of defects

- **What keeps it small.** The table of what tests cannot show, and what answers each limit ([Testing Strategy](../design/testing.md)).
- **Where a user is told.** The release report, from the first release.
- **Looked at again.** Every release.
- **Reopened at once when** a defect reaches a release that a kind of test should have found.

### 12. Governed jobs before the review from outside

- **What keeps it small.** The README and the notes of every release that brings governed jobs say that the review has not taken place ([ADR-0034](../adr/0034-releases-and-distribution.md)).
- **Where a user is told.** The README, the release notes, and the first page of the operations guide, from the first release with governed jobs, which follows M11.
- **Looked at again.** Every release review of a release with governed jobs asks the owner to name the release before which the review is needed (decision D-14).
- **Reopened at once when** someone is found to rely on a governed result for a decision that matters.
- **Ends when** the review from outside has taken place and its findings are answered. Version 1.0 at the latest.

## What the review of 2026-12-15 changed

The first request for D-12 proposed to accept eleven risks as stated. The owner asked for a careful review against what the owner wants of the design, and asked the architect to consider whether accepted risks should be documented and managed in a schedule or a ledger. The review asked of each risk: can a design remove it, at a cost that is worth it over the life of the project; if not, what keeps it small; and would a user be misled if nobody said so.

- **Three are no longer proposed as lasting:** 1, 2 and 8. For 1, checks are added now and a process boundary is planned. For 2 and 8, a point is named at which the owner decides again, with more known.
- **One became smaller:** 9, by the owner's decision on platforms.
- **Seven stay as they were**, each with what reopens it.
- **One was missing:** 12. It was in the plan, and not in the list.
- **Every entry now names where a user is told.** The first request asked that only for three of them.

## History

| Date | Entry | What happened |
|---|---|---|
| 2026-12-15 | 1 to 11 | Entered as proposed, with decision D-12 as revised |
| 2026-12-15 | 12 | Entered. The owner decided D-14: the review from outside takes place before a release that the owner names later, and before version 1.0 at the latest. The terms of the entry are proposed with decision D-12 |
| 2026-12-15 | 1 to 12 | Accepted by the owner. 1 to 11 with decision D-12, on the revised request: eight as lasting, and 1, 2 and 8 for a time. Entry 1 also rests on decision D-08, which was taken on the same day. The terms of entry 12 were confirmed with them |
| 2026-12-15 | 3 to 7, and 12 | The milestone from which a page has to exist is named anew: review and handoff is M11, after the owner's decision that the reports come in the release that brings review ([ADR-0039](../adr/0039-reports-with-review.md)). No entry changed in what it says |
