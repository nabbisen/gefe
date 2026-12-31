# ADR-0024: Validation gates

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-27. Settles conflict X-16
- **Requirements:** GRD-02, GRD-03, GRD-04, GRD-05, GRD-07, GRD-08, ART-12, SAF-03, SAF-10, REV-11, REV-14, SR-11
- **Related:** [ADR-0003](0003-vocabulary.md), [ADR-0005](0005-engine-control.md), [ADR-0006](0006-random-numbers.md), [ADR-0008](0008-faults-and-errors.md), [ADR-0010](0010-expression-language.md), [ADR-0014](0014-symbolic-regression.md), [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0019](0019-entry-points-and-jobs.md), [ADR-0021](0021-trust-boundaries.md), [ADR-0022](0022-limits.md), [ADR-0023](0023-policy.md), [ADR-0025](0025-review-model.md), [ADR-0027](0027-handoff.md); [Safety Design](../design/safety.md#validation-gates)
- **Superseded in part by:** [ADR-0044](0044-a-search-that-ends.md): the table of how a job ends. A search that ended because it had no further generation is read where the table names a limit that the search counts. [ADR-0049](0049-the-validation-record-outside-a-job.md): what a validation record names as its producer, and beside it. A record of the library or of the experiment command names no policy
- **Supersedes in part:** [ADR-0008](0008-faults-and-errors.md): when a gate that cannot be run is a system fault. [ADR-0014](0014-symbolic-regression.md): which rows the gates measure on. [ADR-0019](0019-entry-points-and-jobs.md): what is validated after a stop

## Context

SRC-A lists the kinds of gate and says that they run in a defined order. In one exchange it allows validation to be skipped "if exceptionally permitted" (conflict X-16). The owner's direction excludes that: mandatory gates cannot be skipped (GRD-05), and a governed route fails closed (SAF-10).

A gate answers the threats that a search cannot answer by itself: a candidate that exploits the fitness function, that overfits, or that breaks a domain rule. A gate checks only what someone wrote down.

Stage S2 fixed what gates build on. The candidate that is validated is the canonical form ([ADR-0010](0010-expression-language.md)). An artifact holds no row of the user's data ([ADR-0017](0017-artifacts-and-persistence.md)). The outcome of a gate is `pass`, `fail` or `not_run`. Validation is recorded in a result and is not part of its result digest, because the same search can be validated under different gates.

## Decision

### What a gate is

A gate is a named, versioned check of one candidate. It is a pure function of the candidate, the rows it is given, the declared domain and its parameters. It returns an outcome and a report.

| Outcome | Meaning |
|---|---|
| `pass` | The gate ran, and found no violation |
| `fail` | The gate ran, and found at least one |
| `not_run` | The gate did not run, because a gate it depends on did not pass. The record names that gate |

A candidate is **validated** when it has a validation record in which every gate has the outcome `pass`. `not_run` is not a pass, and a candidate without a record is not validated.

### The gates

They run in this order.

| Gate | Checks | Reads | Parameters | Depends on | In a policy |
|---|---|---|---|---|---|
| `structure` | The recorded form is valid: for an expression, a program of the permitted operations, within the limits on a candidate; for a GA candidate, a genotype in its search space. The identity is the digest of the form | The candidate alone | None | — | Built in |
| `defined` | The result is a finite number | Every row of the data of the run, every held-out row, and every domain point | The number of domain points | `structure` | Built in |
| `range` | The result lies within the range of the output | The same rows and points | The range | `defined` | As the policy sets |
| `rules` | Each domain rule holds: the sign of the result; a result that does not decrease, or does not increase, as one input grows; a bound on the result within a part of the domain | The domain points | The domain rules | `defined` | As the policy sets |
| `holdout` | The named measure of error is at most a given value, and at most a given multiple of its value on the training set | The held-out rows; the training set, for the comparison | The measure, the two bounds, the least number of held-out rows | `defined` | Required for a problem with data |
| `outliers` | The largest absolute error of a row is at most a given value, and at most a given share of the rows has an absolute error above a given value | The held-out rows | The bounds | `defined` | As the policy sets |
| `extrapolation` | The result is finite and within a given range | Points on a margin around the declared domain | The width of the margin, the number of points, the range | `structure` | As the policy sets |

**The data of the run** is every row that the run was given: the training set, the validation set, and the test set where there is one. In a job it is the file that the job file names. The held-out rows of a policy are not part of it.

Which gates apply depends on the form of the candidate ([ADR-0017](0017-artifacts-and-persistence.md)):

| Form | Gates that apply |
|---|---|
| `expression` | All seven |
| `reals`, `integers`, `bits`, `permutation` | `structure` |

No policy can leave a built-in gate out, and no command has an option that does. Of the built-in gates, those that apply to the form of a candidate run for every candidate that the experiment command or a job reports. The Rust API runs no gate by itself: a caller who asks for validation gets the built-in gates first, and cannot leave them out either. A policy that names a gate which does not apply to its problem is refused ([ADR-0023](0023-policy.md)).

Four points of design:

1. **The declared domain.** For each input, the interval in which the result is meant to be used. In governed execution the policy declares it, and admission checks that every row of the data and of the held-out file lies within it. An experiment has no policy: its preset takes the smallest and the largest value of each input in the data, and its output says so.
2. **Domain points.** A gate that checks the declared domain checks it at a finite set of points, the domain points of the candidate. They always hold the two ends of every input's interval. The others are drawn with gefe's generator, from a stream that is derived from the candidate's identity ([ADR-0006](0006-random-numbers.md); the construction is in the [Core Model](../design/core-model.md#random-streams)). The points are therefore the same on every platform and at every repeat, and a candidate that someone edits meets other points than its parent did. The points on the margin of `extrapolation` are drawn from the same stream, after the domain points, so the check on receipt meets the same ones.
3. **Held-out rows.** `holdout` and `outliers` check rows that the search never used.

   | Entry point | The held-out rows are |
   |---|---|
   | Governed execution | The rows of the file whose digest the policy names. Nothing in the request chooses them |
   | Experiment command, Rust API | The test set of the split ([ADR-0014](0014-symbolic-regression.md)) |

   **No gate measures error on the validation set**: it has already served to choose the recommended candidate. `defined` and `range` read its rows like all others, for a property that this choice cannot have bent: whether the result is finite there, and within the range.

   gefe chooses nothing by the held-out rows. People can: a reviewer who picks among the candidates of a front by what these rows show, or a requester who runs many jobs and passes on the one that passed, has chosen on them, and the measure of error on them then flatters the choice. gefe records every job and every review, and does not count them ([ADR-0021](0021-trust-boundaries.md)).
4. **Before any gate, the metrics are computed again.** If the metrics of a reported candidate differ from those the search recorded, that is not a failed gate. It is a system fault: a job ends as `failed`, and a review that runs gates on such a candidate ends with status 1 and records nothing ([ADR-0008](0008-faults-and-errors.md)).

### The validation record

For each candidate, one record: the identity of the candidate; who produced the record, a job or a review; the digest of the policy; the domain that was used; the digest of the held-out rows; and for each gate its version, its parameters, its outcome, how many rows and points were checked, how many violated, and up to a fixed number of examples.

An example names what was broken, a bound or a domain rule, and the value that broke it. A domain point is given in full, because it comes from the declared domain. A row of data is given by its number in its file, never by its content (ART-12).

The record is stored with the candidate, and it is bound to the candidate's identity (GRD-04, REV-11). **A record is whole or absent.** There is no record with some gates missing.

### Fail closed

1. **No gate can be skipped, by anyone.** No field, option or state exists for it. A candidate either has a record with the outcome of every gate of the policy, or has no record.
2. **A gate that cannot be run never counts as passed.** Examples: a parameter is outside what the gate accepts, or the held-out rows are fewer than the gate requires. What follows depends on the entry point, and in none of them is a record produced. In a job it is a system fault, and the job ends as `failed`: admission has checked what every gate needs, so the case shows a defect. In a review, where a person chooses a narrower domain, it is a refusal: the command names the gate and what it lacks, and ends with status 2. In the experiment command the case does not arise for the held-out rows: a fit always sets a test set aside, and a data file with too few rows for its split is refused before anything runs, with status 2. In the Rust API, the call that validates returns an error. A check inside gefe that fails is a defect, and a system fault at every entry point ([ADR-0029](0029-code-policies.md)). The outcome `not_run` is used only for a dependency that did not pass.
3. **What a gate needs is checked at admission** ([ADR-0023](0023-policy.md)): the held-out rows, the declared domain, the parameters.
4. **A candidate that changes is a new candidate.** Its identity changes with it, and no validation record refers to it. The gates run again, under the same policy ([ADR-0025](0025-review-model.md)).
5. **Candidates are validated in a fixed order**: the recommended candidate first, then the others in the order of the front. The stop request is read before each candidate, the first included. From the read that sees one, the candidates have no record, and every output shows them as not validated, with the reason ([ADR-0022](0022-limits.md)).
6. **A stop request ends the whole job, from the read that sees it.** A request is seen when a read of the search or of validation finds it set ([ADR-0026](0026-audit-integrity.md)). Seen in the search, it ends the search, and the job validates nothing. Where a limit ended the search and the request is set by the time validation begins, the read before the first candidate sees it: no candidate is validated, and the run keeps the status that its limit gave it. That is `completed` where a limit that the search counts held at the same check. Seen before a later candidate, the request leaves the candidates before it with their records. A request that is set after the read before the last candidate is not seen: the job ends as it would have, and records no request. A job whose search was ended by its time limit, with no request seen, is validated in full: the time limit bounds the search alone.

### The state of a job and the status of its run

The result of a job holds the status and the stop reason of its **run**: how the search ended ([ADR-0005](0005-engine-control.md)). A stop request that is seen during validation does not change them. The **state of the job** is in its records, and the last event says what ended the job.

| The search ended by | Validation | The run, in the result | The job, in its records |
|---|---|---|---|
| A limit that it counts | Complete | `completed`, with that reason | `completed` |
| Its time limit | Complete | `stopped`, `time_limit` | `stopped`, by `time_limit` |
| A stop request | None | `stopped`, `cancelled` | `stopped`, by `cancelled` |
| A limit that it counts, or its time limit | Ended by a stop request, before the first candidate or between two | As the search ended | `stopped`, by `cancelled` |

A job that is `stopped` by `time_limit` has every validation record. A job that is `stopped` by `cancelled` has the records of the candidates before the point at which the request was seen, which can be none. Every summary of a job prints two lines: the job with what ended it, and the search with its stop reason.

### What this changes in earlier records

- [ADR-0008](0008-faults-and-errors.md) listed a gate that could not be run among the system faults, without a condition. It is one in a job, where admission has checked what every gate needs. In a review it is a refusal, and the experiment command excludes the case before a run starts (rule 2 above).
- [ADR-0014](0014-symbolic-regression.md) said that the validation rows are used to choose within the front and by the gates, and the test rows once, to report. The gates now measure on held-out rows: the test set, or in governed execution the rows that the policy names. The validation set chooses the recommended candidate, and no gate measures error on it (point 3 above).
- [ADR-0019](0019-entry-points-and-jobs.md) said that a job whose search was stopped is validated on the result it has. That holds for a search which its time limit ended. A stop request that the search sees ends the whole job (rule 6 above), which goes from `running` to `stopped` and validates nothing: the request stays set, so a validation that followed would see it as well ([Security and Reliability Review](../design/security-review.md#evidence), check 6).

Everything else in the two records stands.

### At the three entry points

| | Rust API | Experiment command | Governed execution |
|---|---|---|---|
| Built-in gates | Run when the caller validates | Always run | Always run |
| Other gates | Those the caller sets: gefe's gates with the caller's parameters, and gates of the caller's own | Fixed, with preset parameters | Those of the policy, every one mandatory |
| Outputs say | The outcome of each gate | "Passed the preset gates", and the outcome of each | "Validated under policy", with the digest of the policy in full and the name that the file gives itself, labeled as that, and the outcome of each |

The word "validated" without a policy is not used in any output.

A gate of the caller's own is code, like an evaluator of the caller's own ([ADR-0021](0021-trust-boundaries.md)). It exists in the Rust API only, and a result records it as `custom`. The experiment command and governed execution run gefe's gates and no others.

### The exit status of a job

`gefe-job run` ends with status 0 only when at least one candidate in the result is validated. A job that ended as `completed` or `stopped` without one ends with status 3 ([ADR-0019](0019-entry-points-and-jobs.md)). A rejected job ends with status 2, and a failed one with status 1. A script that tests the status therefore cannot pass on a result in which nothing is validated.

### Conditional adoption

When a reviewer adopts a candidate for a narrower domain ([ADR-0025](0025-review-model.md)), the gates run again with that domain. The domain points are drawn from it, `extrapolation` runs on its margin, and every gate that reads rows reads those that lie inside it: of the data of the run, of the training set, and of the held-out rows. Where the narrower domain leaves a gate without what it needs, such as too few held-out rows, no record is produced (rule 2 above), and the reviewer chooses another domain.

What the rule gives elsewhere is not a matter for a gate: it is a fixed value or `no_answer`, and nothing is evaluated for it. The library checks it when the verdict is recorded, and the check on receipt checks it again ([ADR-0027](0027-handoff.md)). `no_answer` is always acceptable. A fixed value has to be finite and, where the policy sets the gate `range`, within that range (REV-14).

### Where the code lives

A check is a pure function in the crate that owns the thing it checks: for expressions, `gefe-sr`. The crate `gefe-gate` runs the checks in order and writes the validation record ([ADR-0002](0002-workspace-layout.md)). For a candidate of a genetic algorithm the one gate is `structure`. `gefe-gate` runs it on the recorded form of the candidate and on the space that the definition names, by a check of its own, because it does not depend on `gefe-ga`. A test holds that check equal to the one of the space itself. The fitness of such a candidate is computed again by the caller that holds the problem, as for every reported candidate.

## Options considered

For the order after a failure:

1. **Stop at the first failed gate.** Cheap. A reviewer sees one reason where there are three.
2. **Run every gate whose dependencies passed.** Chosen. The cost is bounded and was admitted.

For skipping: SRC-A's "if exceptionally permitted" is a switch. The owner excludes it, and no exception is designed.

For a stop during validation:

1. **Mark the remaining gates `not_run`.** One record for every candidate. `not_run` would then have two meanings, of which one says nothing about the candidate.
2. **Whole records or none.** Chosen. `not_run` keeps its one meaning.

For examples of violations: listing rows of data makes a report vivid. It also copies data into an artifact that travels further than the data does. A row number serves a reviewer who has the file.

For the domain:

1. **Take it from the data.** Nothing to declare. The claim "valid where the data was" is then never stated, and a rule would leave gefe without its range.
2. **Declare it.** Chosen for governed execution. It is the range that the handoff carries as a guard ([ADR-0027](0027-handoff.md)).

For the domain points:

1. **The same points for every candidate.** Candidates are compared on equal points. A formula can be adjusted by hand until it passes on points that are known.
2. **Points derived from the candidate's identity.** Chosen. An adjusted formula is another candidate, and meets other points.

For the gate on held-out rows: leaving it to the policy keeps all gates alike. A result called "validated" on a regression problem, without any row that the search did not see, would say less than the word suggests. With the gate required, every validation record of such a problem holds a measure of error on rows that the request did not choose, whatever bound the policy sets.

## Consequences

- A governed job on data needs a policy with a declared domain and a held-out file. Both are asked for at admission.
- A check at points is not a proof. A formula can be undefined, or break a domain rule, between two domain points. The reports say how many points were checked, and the documentation states this limit.
- Gates cost evaluations after the search. Admission bounds them.
- A gate that changes its meaning gets a new version, and old policies are refused until someone has looked at them.
- For a GA candidate, "validated" says little: the genotype lies in its space, and its fitness was computed again. Outputs list the one gate that ran.

## How it could be misread

- **"Validated" as "correct" or "safe".** It means that the named gates passed. The policy is always named with it, and the summary lists the gates, also those that the policy does not set.
- **`not_run` as harmless.** A candidate with a gate that did not run is not validated. Summaries show `not_run` with the gate that caused it, in the same place as a failure.
- **A candidate without a record as a failed candidate.** It was not checked. Outputs say "not validated: the job was stopped before this candidate", and a review can run the gates on it.
- **"Passed the preset gates" as validation under a policy.** The two phrases differ in every output, and only a verified job directory is accepted for review.
- **A passed `defined` gate as "defined everywhere".** The report says "on all rows and on N domain points".
- **The validation set as validation.** See [ADR-0014](0014-symbolic-regression.md).
- **Exit status 0 as "adopted".** It says that a validated candidate exists. Adoption is a person's verdict ([ADR-0025](0025-review-model.md)).
- **The state of a job as the status of its run.** A job can be `stopped` after a search that `completed`: a stop request ended its validation. The two words stand on two lines of every summary, each with its reason, and the glossary keeps the two lists apart.
- **A measure of error on the held-out rows as what to expect in use.** It is that for a candidate that nobody chose by it. The review sheet says so beside the numbers.

## Open points

- The parameters of each gate, and the number of domain points and examples, are fixed with the milestone that builds the gate.
- A proof that an expression is defined on a whole domain, by evaluating it on intervals, is a candidate for later work. It is listed in [Deferred Functionality](../design/deferred.md).
