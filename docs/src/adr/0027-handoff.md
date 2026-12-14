# ADR-0027: Handoff to a receiving system

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-30
- **Requirements:** REV-04, REV-06, REV-07, REV-15, REV-18, REV-19, REV-20, REV-28, REV-29, ART-09, ART-12
- **Related:** D-04; [ADR-0002](0002-workspace-layout.md), [ADR-0006](0006-random-numbers.md), [ADR-0009](0009-numerics.md), [ADR-0010](0010-expression-language.md), [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0023](0023-policy.md), [ADR-0025](0025-review-model.md), [ADR-0026](0026-audit-integrity.md); [Safety Design](../design/safety.md#handoff)

## Context

The owner requires that a viewer never changes production configuration, and that validated handoff artifacts are provided for the approval and configuration-management systems that an organization already has (REV-04, REV-06). SRC-A names three patterns: a pull request to configuration management, a change request or ticket, and a self-contained bundle with a checksum (REV-18).

SRC-A also says that a receiving system that cannot interpret a condition "must reject" the rule (REV-15). gefe does not control a receiving system. What it controls is the form of what it hands over, and a tool that the receiving side can run.

The [Threat Inventory](../project/threat-inventory.md) adds the reuse of an old bundle, or of one whose deadline has passed (TH-33).

## Decision

### One form: the bundle

gefe hands over a **bundle**: a directory with a manifest, which needs no other system. A pull request and a ticket are things an organization builds from a bundle, by committing it or attaching it. gefe talks to no such system (D-04, N-02).

`gefe-review` writes a bundle for one candidate whose review state is `adopted` or `adopted_with_conditions`, from a job directory and a review that both verify, on a date that the caller gives. Nothing else can be exported. An adoption whose date has passed is not exported: the command says so, and ends with status 2.

A candidate is an expression: a review opens no job of another form ([ADR-0025](0025-review-model.md)). A job of a genetic algorithm therefore has no bundle in this design.

**How a bundle is written.** The order makes sure that no bundle exists without an event of its review that names it, whatever interrupts the export:

1. The directory of the bundle is created, and every file but the manifest is written into it. Among them are the files of the review as they stand.
2. The manifest is computed, and its digest with it.
3. The event `exported`, with that digest, is recorded in the review under the next number.
4. The manifest is written into the bundle.

The export holds the lock of the review from before step 1 until after step 4 ([ADR-0026](0026-audit-integrity.md)). No other command records in between: a verdict is recorded before the export, which then reads it, or after the export has ended. The directory of the bundle must not exist: where it does, nothing is written, and the command ends with status 2. Where locks do not work and another event has taken the number of step 3, the export ends there, without a manifest.

A directory without a manifest is not a bundle, and no reader takes it for one. An export that was interrupted is made again, into a new directory. An interruption between steps 3 and 4 leaves an event `exported` whose bundle was never completed: the event says that an export reached that step, with the digest that the manifest would have had. A bundle holds the events of its review up to its own export, and the event `exported` names it from outside.

### What a bundle holds

| Part | Content |
|---|---|
| The rule | The expression in its structured, canonical form, with the names of its inputs; where it applies; what it gives elsewhere. One definition, in one document |
| The decision | The verdict, the date to review by if there is one, the rationale, the memo, the reviewer as stated, the origin of the candidate |
| The evidence | The validation record that the verdict rests on; the digests of the job's manifest, of the data, of the held-out rows and of the result; the version of gefe |
| The policy | The policy file, as the job read it |
| Test vectors | Inputs with the answer that the rule gives for each |
| The events of the review | Every file of the review up to the export but its lock file, each as it is: the events, and any file that was begun and not completed. The event after such a file names it, or it stands at the end ([ADR-0026](0026-audit-integrity.md)) |
| The manifest | Every file of the bundle with its file digest. Written last |

**A bundle discloses more than the rule.** It carries the policy, and every event of its review: the notes, the edits, and the verdicts on other candidates of the same job. Whoever passes a bundle on passes these on.

### The rule answers for every input

A rule is one definition with three fields that are always present: the expression, `applies_when` and `otherwise` ([ADR-0025](0025-review-model.md)). For an input, the rule gives:

1. the value of the expression, if the input lies in `applies_when` and the expression gives a finite number there;
2. in every other case, `otherwise`: a fixed value, or `no_answer`.

**A bundle has no form of the rule without these fields**, and a reader that does not find all three refuses the document. This holds for an unconditional adoption too: it applies in the declared domain of the policy, and gives `no_answer` elsewhere (REV-15, REV-20).

A receiving system can still ignore the guard. What gefe provides is that it cannot do so by accident: there is no field that holds a formula alone.

### Test vectors

- Each vector is an input and the expected answer: the exact bits of a number, or `no_answer`.
- The inputs are points inside `applies_when`, on its border, and outside it. They are drawn with gefe's generator from a stream that is derived from the candidate's identity ([ADR-0006](0006-random-numbers.md)), so a rule with the same expression and the same `applies_when` always has the same vectors.
- They contain no row of the user's data (ART-12).

### The check on receipt

The command `gefe-check` is what the receiving side runs before it uses a bundle (REV-19). It takes four arguments, all required:

| Argument | What the receiving side states with it |
|---|---|
| The bundle | The directory to check |
| The digest of the bundle's manifest | Which bundle it expects: the value that the reviewing side printed at the export and passed on by a way of its own |
| The digest of the policy | Which policy it relies on |
| The date | The day against which a date to review by is judged |

Before any check, the command refuses, with status 2: arguments that are not as required; a directory that has no manifest, which is not a bundle; the manifest of a job directory; and a document of a format version that this build does not list ([ADR-0026](0026-audit-integrity.md)). Then it checks:

1. **The bundle is the one expected, and whole.** The manifest is a valid document of its format, and has the stated digest. The directory holds exactly the files that the manifest names, each a regular file with the digest given, and among them every part of the table above, each a valid document of its format. The events of the review verify as a review does: numbered, linked, and opened on the job and the policy that the evidence names ([ADR-0026](0026-audit-integrity.md)).
2. **The policy is the one expected.** The policy in the bundle has the stated digest, and the validation record names it.
3. **The rule is the candidate that was judged.** The identity of the rule is the digest of its canonical form. Its inputs are those of the policy, by name and in order. The validation record and the verdict are for that identity.
4. **The rule is what the verdict says.** The verdict is the last verdict on that candidate among the events, and it is an adoption. `applies_when`, `otherwise` and the date to review by are those of the verdict. The validation record is the one that the verdict names, it is for the domain `applies_when`, and every gate of the policy passed in it. `applies_when` lies within the declared domain of the policy. For `adopted` it is that domain, `otherwise` is `no_answer`, and there is no date to review by. For `adopted_with_conditions`, there is a date to review by, and `otherwise` is `no_answer`, or a finite value within the range where the policy sets the gate `range`.
5. **The date.** The date to review by, if there is one, has not passed on the given date.
6. **The vectors.** Every test vector gives its answer, bit for bit, with gefe's own evaluator.
7. **The gates that need no data** pass again on the rule, with the parameters of the policy and on the domain `applies_when`: `structure`; `defined` and `range` on the domain points; `rules`; `extrapolation`.

**The version, after check 1.** Before it computes anything, the command compares the gefe version in the evidence with its own. With another version it refuses, names both versions, and ends with status 2: the bundle is the one expected and whole, and this build says nothing more about it ([ADR-0026](0026-audit-integrity.md)).

It prints the digest of the bundle, and two lists: what it checked again, and what it only read from the events. The measure of error on the held-out rows is in the second list, because it cannot be computed without those rows. So is everything about the job: that it ran, and what it found.

| Exit status | Meaning |
|---:|---|
| 0 | Every check passed |
| 1 | A system fault |
| 2 | Refused: the arguments, a directory that is not a bundle, a format version that this build does not list, or, after check 1, another gefe version |
| 4 | A check failed. The bundle is not the one expected, is not whole, or does not hold what it claims |

Only 0 allows use. `gefe-check` reads its arguments by hand. It is a command of the crate `gefe-review` and links no code of a search: neither the engine, nor a representation, nor `gefe-job` ([ADR-0002](0002-workspace-layout.md)). It writes nothing but its output.

**What a passed check does not show.** That a job ran, that a person reviewed it, or who did. All of that is read from the events, and a careful forger can write events. Two things hold a bundle to its origin, and both lie outside gefe: the digest of the manifest, which the receiving side was told by the people it trusts, and the way by which it was told.

### Which function was validated

The function that was validated is the one that gefe's evaluator computes, with gefe's math functions ([ADR-0009](0009-numerics.md)). A receiving system has two ways to use it:

- **Run gefe's evaluator.** The crate `gefe-expr` depends on `gefe-math` and on nothing else, and neither needs the standard library. The results are then the validated ones, bit for bit.
- **Implement the expression itself.** With another math library, a result can differ in its last bits where the expression uses a function such as a sine or an exponential. Where the expression compares two values or chooses between them, such a difference can change which branch is taken, and then the result differs by more than its last bits. The test vectors show a difference at the points they hold, and at no other.

Whether a second implementation is acceptable is the receiving side's decision, and the validation does not cover it. The bundle's documentation says this in its first section.

### What gefe never does

It writes to no system other than the file system, applies no rule, and opens no connection. Recording an adoption and exporting a bundle deploy nothing (REV-04, REV-07).

### Reuse of a bundle

- The digest of a bundle's manifest identifies it (REV-28). The export prints it, the receiving side states it to `gefe-check`, and the check prints it again as the value to record, so that the same bundle is recognized when it arrives again.
- A deadline is checked against the given date.
- A verdict that was given after the export, such as a later `declined`, does not reach a bundle that already left. This cannot be solved inside gefe. Dates to review by, and the receiving system's own change management, are the answer; it is stated as a residual risk.

## Options considered

For the patterns:

1. **Build all three (SRC-A).** Complete. Two of them need a client for someone else's system, credentials, and a network.
2. **The bundle, and leave the other two to be built on it.** Chosen.

For the guard:

1. **A formula, with the conditions in a second file or in a memo.** Simple for a receiver that wants only the formula. The conditions are then the first thing to be lost.
2. **One definition that cannot be read without where it applies.** Chosen.

For the test vectors:

1. **Rows of the data with their results.** Realistic points. It copies data into a bundle.
2. **Points drawn from the domain.** Chosen.

For the gate parameters in a bundle: a copy of the parameters that the checker needs is smaller than the policy. A copy can differ from the policy whose digest the receiver states. The policy file itself cannot.

For the arguments of the checker: taking only the bundle is the least to type. A check that does not know which bundle to expect, which policy to expect, or which day it is, cannot say what it claims to say. A bundle that somebody put together by hand agrees with itself as well as a genuine one does. Requiring all three leaves no way to run the check and learn less than it seems.

For the order of an export: writing the manifest first would let a bundle exist that its review does not know, where the export is interrupted before its event is recorded, and such a bundle could be handed over. Recording `exported` before any file is written would name a bundle of which nothing exists. The order chosen leaves the smaller gap: an event that names a bundle which lacks its manifest, and which no reader takes for a bundle.

For the checks that need data: the receiving side may hold the held-out rows, and could compute the measure of error again. A further argument that some callers give and others leave out would make two checks under one name and one exit status. The first design has one check. A receiver who wants more runs the job again, with the gefe version that made it, and compares the result digests ([ADR-0019](0019-entry-points-and-jobs.md)).

## Consequences

- The receiving side needs a build of `gefe-check`, or its own implementation of the checks. The format, the vectors and the checks are documented so that either is possible.
- A bundle is self-contained for everything except the data. Checks that need the data are reported as recorded, not as checked again.
- A bundle shows the policy and the whole review to whoever receives it. An organization that treats its policies or its review notes as confidential treats its bundles alike.
- The receiving side needs the digest of the bundle from the reviewing side, by a way other than the bundle. Without it, there is no check.
- The check on receipt is run with the gefe version that made the bundle.
- An organization that wants a pull request or a ticket writes that step itself, around a directory.

## How it could be misread

- **A bundle as a deployment.** Its summary starts with the words "decision aid", and says that nothing was applied.
- **A passed check on receipt as a new validation.** The output separates "checked again" from "read from the events".
- **A passed check as proof that a job and a review took place.** It shows that the bundle is the one whose digest was stated, and that it agrees with itself and with the stated policy. The output says so in these words.
- **The digest argument as something to copy from the bundle.** It is the receiving side's statement of what it was told to expect. A digest that is computed from the bundle at hand states nothing, and the documentation of the command says where the value comes from.
- **The formula's text as the rule.** The text is for reading. The structured form with where it applies is the rule, and the documentation shows them side by side.
- **Bit-exact vectors as a promise for any implementation.** They are exact for gefe's evaluator. The section above is repeated in the bundle's documentation.
- **`no_answer` as a failure of the rule.** It is the rule's answer outside its domain. A receiving system that cannot go on without a value has to say what it uses then, and the memo names it.

## Open points

- The field list of the bundle format, and the number of test vectors, are written with the milestone that builds review.
- A form of the rule for a particular receiving system, such as a configuration snippet, is not designed. If one is built, it is generated from the bundle, carries its guard, and is escaped for its target.
- A check on receipt that computes the measure of error on the held-out rows again is listed in [Deferred Functionality](../design/deferred.md).
