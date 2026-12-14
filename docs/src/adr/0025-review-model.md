# ADR-0025: Review and adoption

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-28. Settles conflicts X-19 and X-20
- **Requirements:** REV-01, REV-02, REV-03, REV-07, REV-08, REV-09, REV-10, REV-11, REV-12, REV-13, REV-16, REV-21, REV-23, REV-27, SAF-03, SAF-27
- **Related:** D-10; [ADR-0002](0002-workspace-layout.md), [ADR-0003](0003-vocabulary.md), [ADR-0010](0010-expression-language.md), [ADR-0021](0021-trust-boundaries.md), [ADR-0023](0023-policy.md), [ADR-0024](0024-validation-gates.md), [ADR-0026](0026-audit-integrity.md), [ADR-0027](0027-handoff.md); [Safety Design](../design/safety.md#human-review)

## Context

The owner requires that people decide: review notes and adoption records are kept, a candidate that a person changed gets a new identity and is validated afresh, and conditional adoption uses structured conditions, a fallback and a deadline (REV-01 to REV-03).

SRC-A describes review in two exchanges with two vocabularies: four states in one, three verdicts in the other (conflict X-20). SRC-B speaks of "accepted for testing" with a fallback, where the owner asks for structure (conflict X-19).

The [Threat Inventory](../project/threat-inventory.md) adds that a deadline trusts the clock (TH-39), and that a reviewer's name is whatever was typed (TH-34).

Stage S2 placed review in the library `gefe-review`, with the interactive viewer as its interface. The technology of the viewer is the owner's decision D-10, which is open.

## Decision

### One vocabulary

A review consists of events. A **verdict** is one kind of event, and it is one of four:

| Verdict | Meaning | Needs |
|---|---|---|
| `adopted` | The candidate is accepted for the declared domain | A validated candidate; a rationale |
| `adopted_with_conditions` | The candidate is accepted for a narrower domain, until a date | A candidate validated for that domain; the conditions; a rationale |
| `sent_back` | The candidate is not accepted as it is. The rationale says what a next search should do differently | A rationale |
| `declined` | The candidate is not accepted | A rationale |

The **review state** of a candidate is not stored. It is read from the events: `unreviewed` when there is no verdict, otherwise the last verdict. For `adopted_with_conditions` it is `expired` once the date has passed.

SRC-A's state "pending" is not kept: a file-based tool cannot know that someone is looking. A reviewer who wants to leave a trace writes a note.

The fourth verdict is `declined`, not "rejected": `rejected` already names a job that did not pass admission ([ADR-0019](0019-entry-points-and-jobs.md)). One word for two things would mislead.

### Events

| Event | Content |
|---|---|
| `opened` | The job that is reviewed, by the digest of its manifest; the policy, by the digest that the reviewer stated |
| `note` | A remark on one candidate or on several, such as the result of a comparison |
| `edited` | A new candidate that a person derived: the identity of its parent, its form, the difference, the reason |
| `gates_run` | A validation record that the review produced, with the candidate and the domain it is for |
| `verdict` | The candidate, the verdict, the validation record it rests on, the rule as it will leave: `applies_when`, `otherwise` and `review_by`, with the memo if any; the rationale |
| `exported` | An export wrote the files of a bundle and goes on to write its manifest; the digest of that manifest ([ADR-0027](0027-handoff.md)) |

Every event carries its number, its kind, the time, and the name of the reviewer as stated. Each event is a file of its own, written once and linked to the one before by a digest. An event that a crash cut short is passed over and named by the next one ([ADR-0026](0026-audit-integrity.md)). A later verdict does not remove an earlier one: the history stays (REV-17).

A decision is thereby linked to everything it rests on (REV-09): the job with its seed and versions through the manifest, the candidate through its identity, the data and the policy through their digests, and the validation record as it was when the verdict was given.

### Opening a review

A review is opened on a job directory, with the digest of the policy that the reviewer expects. It is opened only when:

1. the job directory verifies ([ADR-0026](0026-audit-integrity.md));
2. the job ran under the policy whose digest the reviewer stated ([ADR-0023](0023-policy.md));
3. the job has a result: its state is `completed` or `stopped`;
4. its candidates are expressions;
5. the job was made by the gefe version that reviews it ([ADR-0026](0026-audit-integrity.md)).

A job directory without a manifest is not verified at all: a job is at work there or was interrupted, and the command ends with status 2 ([ADR-0026](0026-audit-integrity.md)). Where the directory has a manifest and 1 or 2 does not hold, it is not what it claims or not what the reviewer expects, and the command ends with status 4. Where 3, 4 or 5 does not hold, there is nothing that this command reviews: it says which, and ends with status 2.

The directory of the review is created by this command, and must not exist yet. Where it exists, nothing is opened, and the status is 2. The command creates the lock file of the review first, and then the event `opened` ([ADR-0026](0026-audit-integrity.md)).

A lone result file is never reviewed, whatever it says about its origin (SAF-27).

**Review and handoff are for expressions.** A rule that leaves gefe is an expression with the conditions under which it applies, and every part of a review serves that: the edit as text, the gates on a domain, the conditions, the test vectors. A job whose candidates have another form, such as the vectors and permutations of a genetic algorithm, is verified, shown and compared by `gefe-job`. It has no review and no bundle in this design, and its candidates carry the outcome of the gate `structure` alone ([Deferred Functionality](../design/deferred.md)).

**gefe keeps no register of reviews.** Two reviews of one job, in two directories, know nothing of each other, and each can adopt. Where one review is meant to be the only one, the organization keeps it so.

### What must hold before a verdict

The library `gefe-review` enforces these, and no interface can go around them (REV-16).

1. For `adopted`: the candidate is in the result or in an `edited` event of this review, and it has a validation record for the declared domain in which every gate of the job's policy passed.
2. For `adopted_with_conditions`: the same, with a validation record for exactly the domain that `applies_when` names, and the conditions complete ([ADR-0024](0024-validation-gates.md)).
3. For `adopted`, no condition is given: `applies_when` is the declared domain, `otherwise` is `no_answer`, and there is no date. A verdict `adopted` that names a fixed value or a date is refused. For `adopted_with_conditions`, `otherwise` is `no_answer`, or a fixed value that is finite and, where the policy sets the gate `range`, within that range.
4. The reviewer's name and the rationale are not empty.
5. The review so far verifies.

Where one of 1 to 4 does not hold, the verdict is refused: the command names the reason, and ends with status 2. Nothing is recorded "for later". A review that does not verify ends every command with status 4 ([ADR-0026](0026-audit-integrity.md)).

A verdict `sent_back` or `declined` needs the reviewer's name and a rationale, and nothing else. gefe carries nothing from a review into a next search: a person reads the rationale and writes the next request.

**One rule for validation in a review.** A verdict of adoption needs a validation record of that candidate, for that domain, under the job's policy. Where the job has none, the review produces one, as a `gates_run` event: for an edited candidate, for a narrower domain, and for a candidate that the job did not reach before it was stopped. The record says that a review produced it. The gates, their parameters and the held-out rows are those of the policy in every case.

Running gates needs the data: the data of the run, and the held-out rows. The review reads each file once and compares its digest with the one in the job or in the policy, and refuses when they differ, with status 2.

A gate that cannot be run for the domain asked for, such as too few held-out rows inside a narrow one, produces no record: the command names the gate and what it lacks, and ends with status 2. A record that the review produces and in which a gate failed is an event like any other, and the command that produced it ends with status 3. Where the metrics of a candidate of the search differ when the review computes them again, or a check inside gefe fails, that is a system fault: the command ends with status 1, and records nothing ([ADR-0024](0024-validation-gates.md)).

### Edited candidates

A candidate that a person changes is a new candidate (REV-02).

- It is given as text, read by the bounded reader, and brought into canonical form. Its identity is the digest of that form, so any change of an operation, a constant or the structure gives another identity ([ADR-0010](0010-expression-language.md)). An "edit" whose canonical form is that of its parent is not an edit: it is the same candidate. So is one whose canonical form is that of another candidate which the job or the review already holds. Either is refused with status 2, the command names the candidate that has this form, and nothing is recorded.
- Its origin is `edited`, where a candidate from a search has the origin `search`. Every output shows the origin. An edited candidate names its parent, the difference, the editor, the time and the reason (REV-10).
- It has no fitness and no rank from the search. Its metrics are computed on the job's data and recorded as computed by the review. The parent's metrics are shown beside them, labeled as the parent's (REV-12).
- The gates of the job's policy run on it. Until they have, it cannot be adopted (REV-11).

### Conditions

Every adopted candidate is adopted as a rule that answers for every input: with the value of the expression where the rule applies, and otherwise with what the rule says.

| Field | `adopted` | `adopted_with_conditions` |
|---|---|---|
| `applies_when`: for each input, an interval | The declared domain of the policy | Intervals inside the declared domain, chosen by the reviewer |
| `otherwise`: what the rule gives where it does not apply | `no_answer` | A fixed value, or `no_answer` |
| `review_by`: a date | None | Required. After it the adoption counts as `expired` |
| `memo`: text for people | Optional | Optional. It carries no meaning for a machine |

1. **`otherwise` covers two cases**: an input outside `applies_when`, and an input inside it at which the expression is undefined or gives a value that is not finite. A rule therefore never gives a value that gates did not look for.
2. **`no_answer` is an answer.** It says that the rule gives no value here, and that the receiving system goes on as it did before the rule. The memo says for people what that is (REV-20).
3. **The structured fields are mandatory** for a conditional adoption, and the memo is separate from them (REV-03, REV-13).

### Dates and names

- **A deadline is judged against a date that the caller gives.** The functions that export or check take the date as an argument, and print it with their result. They do not read the clock to decide (REV-27). An interface shows the date it uses.
- **A date is a calendar day.** An adoption is in force up to and including its `review_by`.
- **A timestamp is what the clock said.** Records label it so. No decision of gefe depends on it.
- **A name is what was stated.** gefe authenticates nobody. Who may approve is decided where approval authority lives, in the receiving system (REV-23, REV-26).

### What a reviewer is shown

The library produces a **review sheet** for a candidate: how the result was produced; the policy, by its digest in full, with the name that the file gives itself, labeled as that; the state of the job with what ended it, and the status of its run with its stop reason; the formula in canonical form, its origin and its complexity; the metrics for each set and on the held-out rows; the outcome and the report of every gate, and the gates that the policy does not set; the fault counts of the run; and the digests of the data, of the held-out rows and of the result.

Beside the numbers on the held-out rows the sheet says what they are for: they judge one candidate, and a choice between candidates that is made by them is no longer judged by them ([ADR-0024](0024-validation-gates.md)).

The function that records a verdict takes the sheet as its argument. No interface can therefore record a verdict without having produced the sheet. Whether a person read the sheet is beyond what software can ensure.

### Two interfaces, one library

- **The command `gefe-review`** gives the library to a person at a terminal: open a review, print a sheet, record an event from a document that the reviewer wrote, run the gates, and export a bundle. It takes positional arguments and documents, and reads its arguments by hand, like `gefe-check` ([ADR-0027](0027-handoff.md)). Its names are fixed with the milestone that builds review.
- **The viewer**, when it is built, is a second interface to the same library (D-10). It adds comfort, and no capability: every rule above is in the library.

`gefe-review` is the fourth command that users meet, one for each role: `gefe` for trying, `gefe-job` for governed runs, `gefe-review` for reviewing, `gefe-check` for receiving. [ADR-0002](0002-workspace-layout.md) is amended accordingly.

### What a review never does

It deploys nothing, and it changes nothing outside its own directory (REV-07). The only thing that leaves a review is a bundle ([ADR-0027](0027-handoff.md)).

## Options considered

For the vocabulary:

1. **States and verdicts as two lists (SRC-A).** Close to how people speak. Two lists that have to be kept in step, with "adopted" in both.
2. **Verdicts as events, and the state derived.** Chosen. One list, and nothing that can disagree with the history.

For conditions:

1. **Free text (SRC-B's "accepted for testing").** Easy to write. No machine can apply it, and it is the first thing lost in a handoff.
2. **Structured fields.** Chosen, as the owner requires.

For what a rule gives where it does not apply:

1. **Another expression.** The most expressive. It needs a validation of its own, a domain of its own, and an answer for where it is undefined in turn.
2. **A fixed value, or no answer.** Chosen. Both can be checked completely.

For deadlines: reading the clock is convenient. The check then gives different answers on different machines, cannot be tested, and trusts whatever the clock says. An explicit date makes the check a function of its arguments.

For the place of review records: inside the job directory they would change a directory that is complete. A directory of their own, bound to the job by a digest, leaves the job untouched.

For the interface:

1. **The viewer only.** One place to review. Governed results could then not be reviewed until a toolkit is chosen and a viewer built, and the review rules could be tested only through a graphical interface.
2. **A command now, the viewer later, both on one library.** Chosen.

## Consequences

- A review needs the job directory, and the data files wherever gates run.
- A person cannot adopt a candidate that failed a gate, also not "at their own risk". The way forward is a new policy, an edit, or conditions under which the gates pass.
- The whole path from a job to a checked bundle exists without a graphical interface, and can be tested end to end.
- A verdict can be followed by another. Who reads a review reads the last verdict, and sees the earlier ones.
- A review covers one job. Candidates of several jobs are compared outside it, and a note records the result.
- A job of a genetic algorithm ends with a verified directory, and with nothing that a person adopts through gefe.
- A review is computed with the gefe version that made the job. A review that is opened is finished with that version: every command of `gefe-review` compares the two versions before it does its work, and refuses another version with status 2 ([ADR-0026](0026-audit-integrity.md)).

## How it could be misread

- **`adopted` as "deployed".** Nothing is deployed. Outputs say "adopted in review", and a bundle calls itself a decision aid.
- **`adopted` as "valid everywhere".** Every adoption names where the rule applies, and a bundle cannot be read without it.
- **`sent_back` and `declined` as the same.** One says what a next search or an edit should do differently, the other ends the candidate. gefe carries nothing into a next search by itself. The glossary defines both.
- **An edited candidate as a result of the search.** Its origin is shown wherever the candidate is, and it has no rank.
- **The reviewer's name as a signature.** Records call it "stated by". The documentation says that gefe authenticates nobody.
- **`expired` as "declined".** It says that the date has passed. The summary shows the date beside it.
- **`no_answer` as an error.** It is what the rule says for that input. Test vectors contain such inputs, and the checker expects exactly this answer for them.
- **The held-out rows as a way to choose.** They judge a candidate. Whoever picks among candidates by what these rows show has used them up for that pick. The sheet says so beside the numbers.
- **One review as the only review.** gefe keeps no register. A bundle names the review it came from, and nothing says that there is no other.
- **A job without a review as an unfinished job.** A job of another form than an expression is complete with its verified directory.

## Open points

- The layout of the views is designed with the viewer (Q-40).
- The names of the commands and the fields of each event are fixed with the milestone that builds review.
