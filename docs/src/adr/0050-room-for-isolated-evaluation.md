# ADR-0050: Room for isolated evaluation: what the formats and the words mean until it exists

- **Status:** Accepted
- **Date:** 2026-12-31
- **Decision owner:** Architect. Three points of it touch what the owner decided on isolated evaluation, and are listed under "Open points" for the owner
- **Answers:** Q-46
- **Superseded in part by:** [ADR-0051](0051-an-evaluation-that-was-ended.md), the owner's decision on the three open points: in rule 2, "for good" and "no later design" give way to four conditions under which a later design may come; rules 3 and 4 hold with additions; rule 6 names one place more; and the meaning of `stopped` is worded anew
- **Requirements:** EVL-06, JOB-08, ART-10, REP-09, SAF-21
- **Related:** [ADR-0005](0005-engine-control.md), [ADR-0008](0008-faults-and-errors.md), [ADR-0015](0015-parallel-evaluation.md), [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0021](0021-trust-boundaries.md), [ADR-0023](0023-policy.md), [ADR-0026](0026-audit-integrity.md), [ADR-0037](0037-evaluator-checks-and-isolation.md); [Core Model](../design/core-model.md#how-a-run-ends); [Execution](../design/execution.md#a-result)

## Context

[ADR-0037](0037-evaluator-checks-and-isolation.md) gives evaluation in a worker process a milestone of its own, after governed jobs and their review exist. Its third point says that isolation must not reverse what earlier releases fixed. Question Q-46 asks what the formats and the words have to leave room for: a stop reason and a status, what a result says about where its evaluator ran, what a policy can permit, and what a job records when code of the user's own ran.

Every format that isolation touches is released before it: the result first, then the policy, the job file and the records.

**Adding is always possible.** A format has a version, a version changes with any change, and a reader refuses what it does not know ([ADR-0017](0017-artifacts-and-persistence.md)). A later version can hold a new field, a new identifier and a new kind of event.

**What cannot be taken back is what a released version means:** what an identifier says, what a missing thing implies, to which part of a result a fact belongs, and what a word names. Where a release fixes one of these by accident, isolation has to contradict it. So this record fixes them on purpose.

What isolation brings is decided by the owner, in [ADR-0037](0037-evaluator-checks-and-isolation.md): a worker process that exceeds its time for one evaluation is ended, "and the run ends in order, with a reason of its own"; a worker process runs under a limit on memory, as far as each platform allows one; one that crashes does not take the records of the run with it, and "The run ends in order and says why"; and it is a driver that a caller chooses. Whether governed execution then takes code of the user's own is the owner's to decide, with the record that answers question Q-45.

**Not verified.** Nothing in this record was tried in code. No mechanism of isolation is designed, and this record decides none.

## Decision

Seven rules. Rules 1 to 4 and 7 bind the first version of the result format. Rules 5 and 6 concern the policy, the job file and the records, and are read again before the RFC of the milestone that builds those.

### 1. No field is reserved

No format holds a field, an identifier or a kind of event today for something that only isolation would use. A field with one possible value says nothing, and its form would be a guess at a design that does not exist.

A later reader reads an earlier version exactly, without a guess: **behind a document of a version before isolated evaluation, no driver of gefe evaluated outside the process that ran the search, and no worker process of gefe took part.** The reference of each format says this sentence from its first version on. It is a sentence about gefe. What an evaluator of the caller's own did by itself, a result cannot say.

### 2. Time, memory and a crash are never the fault of a candidate

**A fault is to follow from the candidate and the definition alone.** The same candidate under the same definition has the same fault or the same fitness, on every machine and at every speed. This is what makes two runs of one definition equal ([Core Model](../design/core-model.md#invariants), "Replay"). gefe's own parts keep it by construction. An evaluator of the caller's own is trusted to keep it, and the second evaluation of a sample checks a part of that ([ADR-0037](0037-evaluator-checks-and-isolation.md)).

So an evaluation that is ended, because it took too long or too much memory or because its process died, never makes its candidate invalid, and no kind of fault is ever added for it. It ends the run, as the owner's record has it: "the run ends in order". The fault `budget` stays what it is: a bound on the counted cost of one evaluation, which the definition fixes.

What this excludes, for good: a search that passes over a candidate whose evaluation was too slow, and goes on. Whoever wants a candidate refused for its cost bounds the cost that is counted, which is the same on every machine.

This is the rule of [ADR-0008](0008-faults-and-errors.md), by which what is not the candidate's is never made the fault of a candidate, said for a case that does not exist yet and that would invite it.

### 3. A run has two statuses, and keeps two

| Status | Meaning |
|---|---|
| `completed` | The run ended by itself: by a limit that it counts, or because its search had no further generation |
| `stopped` | The run was ended from outside. Its result is valid as far as it goes |

- **Whatever isolation ends with an outcome is `stopped`,** with a stop reason of its own. The list of stop reasons can grow: in Rust the type is not exhaustive, and in a file a new reason is a new version of the format. Each reason has one of the two statuses.
- **Whatever ends without an outcome is an error,** as today: a run that a system fault ended has no status, no stop reason and no result.
- **What is an error inside the process is an error isolated.** A panic of an evaluator and a broken contract end a run with an error and without a result, because the other results of such an evaluator cannot be trusted ([ADR-0008](0008-faults-and-errors.md)). That holds in a worker process as in the process. The driver that a caller chose never decides whether a run whose evaluator panicked or broke its contract leaves a result.
- **Where the cause is not known, the stricter rule holds.** A worker process can end without gefe having ended it, and a supervisor cannot always tell a panic from another end. Such a run ends with an error. A run that isolation ended leaves a result only where the design can show that a limit of isolation ended the evaluation, and not a failure of the evaluator.
- **The Rust type of the status stays exhaustive.** A status answers one question, whether the run ended by itself, and a caller who matches on it cannot leave a case out.
- The owner's record says of an evaluation that exceeded its time: "the run ends in order, with a reason of its own". This record reads that as a stop reason of the status `stopped`, with the result as far as the run went. Of a worker process that crashed it says: "The run ends in order and says why". By the two rules before, such a run ends with an error that names the reason, unless the design can show that a limit of isolation was the cause. No third status, and no result of a failed run, is added for either.

The glossary defines the two statuses by these meanings, and names the stop reasons of each as the reasons of today.

### 4. Where an evaluator ran is how a run was carried out

It is no part of what was computed.

| Fact | Part of a result | Compared |
|---|---|---|
| Whether the evaluator ran in the process of the search or in worker processes | Environment, beside the number of threads | No |
| The limits that isolation adds: on the time of one evaluation, on the memory of a worker process | Limits: how far the run was allowed to go | No |
| The entry point | Produced by. It keeps its three identifiers: isolation is a driver, and no entry point | No |
| The evaluator of the caller's own | Definition, as a custom part, as today | Yes |

**The same definition gives the same reports and the same result digest, in the process or isolated, for two runs that completed the same generation.** Isolated evaluation is a driver that a caller chooses ([ADR-0037](0037-evaluator-checks-and-isolation.md)), and the reports of a run do not depend on its driver ([Core Model](../design/core-model.md#invariants), "Independence of the driver"). A user can therefore compare an isolated run with one in the process by one value.

This binds the design of isolated evaluation. Where that design cannot keep it, its record reopens this one, before a format is changed.

### 5. Code of the user's own is read from the definition, and not from the entry point

Today a job has no custom part: a job file cannot name code, and `gefe-job` has no function that takes any ([ADR-0021](0021-trust-boundaries.md)). **No output and no check concludes that from the word `job`.** Where an output says that only gefe's own parts took part in a run, it reads the definition, which names every custom part.

A reader that refuses a document of a job with a custom part, or a record of a job with a gate of the caller's own, does read what the document names. Such a refusal is a rule of one format version, and a later version can change it.

So when a later policy can permit code of the user's own, nothing that reads a result has to unlearn that a job means gefe's own code. The glossary's entry for governed execution and point 4 of the governed guarantee say what holds today. The record that answers question Q-45 changes them, if the owner decides so, and no earlier.

### 6. A policy permits by naming, and silence permits nothing

A policy and a job file already have no defaults, and their reader refuses what it does not know ([ADR-0023](0023-policy.md)). For what isolation may add:

- **A later version of the policy format that can permit code of the user's own adds a field for it.** A policy of an earlier version permits none, whichever release reads it. No release reads a missing permission as given, and no default grants one.
- **The same holds for whatever else a policy may later say about isolation:** a maximum for one of its limits, or that a job must run isolated. Each is a field of a later version, and no earlier version sets or requires any.
- **An event that isolation adds is a new kind of event,** in a new version of the format of the records. The state `failed` stays what it is: a system fault ended the job.
- **A job with code of the user's own says so in three places,** each of which exists from the first version of its format: the definition names the custom part, the policy that permitted it is named by its digest, and the records hold the events of the job.

### 7. The words

| Word | Rule |
|---|---|
| Isolated evaluation | The name of the thing, in every text and every identifier. No other feature is called isolated, and none is called a sandbox: isolation is designed against mistakes ([ADR-0037](0037-evaluator-checks-and-isolation.md)) |
| Worker | A thread that evaluates a part of a batch, in the driver on threads ([ADR-0015](0015-parallel-evaluation.md)). The glossary gets the entry |
| Worker process | A process of isolated evaluation. In a public name, an identifier, an output, the guide and the reference it is written in both words, and never shortened to "worker". Where the owner's record, the plan, the page of decisions and the ledger of residual risks say "a worker" in a passage on isolated evaluation, they mean a worker process, and stand as they are |
| Threads | The number of threads in the environment part of a result is the number on which the driver evaluated, in the process that ran the search. A number of worker processes is a field of its own |
| Time limit, budget | The time limit is that of a run. A limit on the time of one evaluation has the word "evaluation" in its name, and is never called a budget: the budget is a counted cost, the same on every machine |
| Estimate of memory | What a policy bounds is an estimate that admission computes ([ADR-0023](0023-policy.md)). A limit that is enforced is called a limit on memory, and no text calls the estimate one |
| Inside the process | What documentation says about an evaluation that gefe cannot end is said of a run inside the process, in these words, and never of gefe as a whole |
| Exit statuses | None is reserved. The design of isolated evaluation says with which status of the one list a command ends, and the meanings of the five do not change |

## Options considered

| Option | Outcome |
|---|---|
| Reserve fields and identifiers now, such as a field that says "in the process" in every result | A later version would add nothing visible. Every file would carry a statement with one possible value, and the form would be fixed before the design that it serves. The version of a format already says what a file can hold |
| A reader that passes over what it does not know, so that old tools read new files | It reverses the rule of strict reading: a tool could show a result and miss the one field that says how it ended ([ADR-0017](0017-artifacts-and-persistence.md)) |
| A fault of its own for an evaluation that was ended, so that the run goes on | A run would survive a slow evaluation. The same definition would then give other reports on a slower machine, and the result digest would compare nothing |
| A third status, for a run that isolation ended | One more word for "ended early". A result with a status that says failure would blur the rule that a failed run has no result. With two statuses a caller handles every case |
| Isolation as a fourth way in which a result was produced | One field fewer. The entry point and the driver are two questions: a search through the Rust API can run isolated, and so may a job |
| Where the evaluator ran as a part of the definition | A reader would see it among what determines a run. An isolated run and one in the process would then have two result digests for one computation, and could not be compared |
| Decide nothing before the design of isolation | No guess at all. The first result format would then fix these meanings by whatever its RFC happened to write |
| **Fix the meanings, and reserve nothing (chosen)** | The formats stay as small as they are. Isolation adds a version of each, and contradicts no sentence of an earlier one |

## Consequences

- The glossary: the two statuses are defined by their meaning; the list of fault kinds says what a fault is to follow from; the worker and the worker process get an entry each.
- The [Core Model](../design/core-model.md#how-a-run-ends) and [Execution](../design/execution.md#a-result) say rules 2 to 4 where they describe how a run ends and what the parts of a result hold.
- Nothing changes in code. The type of the status is exhaustive and the type of the stop reason is not, as the first milestone built them.
- The RFC of the milestone that builds the result format writes the sentence of rule 1 into the reference, and takes rule 4 for the parts of a result.
- The design of isolated evaluation is bound by rules 2 to 4: an evaluation that is ended ends its run; a run ends with one of two statuses or with an error, and what is an error in the process is an error isolated; and an isolated run computes what a run in the process computes.

## How it could be misread

- **Room as reserved fields.** Nothing is reserved. The room is in what the released versions do not say.
- **`stopped` as "a person stopped it".** It says that the run was ended from outside. The stop reason says by what.
- **Equal result digests as equal protection.** They say that the same was computed. Whether an evaluation could have been ended is said by two parts of a result that are not compared: the environment, and the limits.
- **This record as the design of isolated evaluation.** It decides no mechanism, no limit and no promise of a governed job. Question Q-45 does, and the owner decides its record.
- **Rule 5 as a statement that jobs take code of the user's own.** They do not. The rule says where that is read from.

## Open points

For the owner, because they bind the design of what the owner decided in [ADR-0037](0037-evaluator-checks-and-isolation.md):

1. **Rule 2.** An evaluation that isolation ends always ends its run, and never makes its candidate invalid. The owner's record says that the run ends. This record adds that no later design lets such a run go on without that candidate, because the same definition would then give other results on a slower machine.
2. **Rule 3.** The reading of the owner's words: a run that was ended because an evaluation exceeded its time has the status `stopped` and a stop reason of its own, and no third status is added. The plan's criterion for that case says "with a status and a reason of its own", and is read so. And a panic of an evaluator ends a run with an error in a worker process too, as does every end of a worker process whose cause is not known: the owner's record says of a crash that the run "says why", and this record reads that as an error that names the reason, with the records of the run kept.
3. **Rule 4.** A run in worker processes and a run in the process have the same result digest for the same definition, where both completed the same generation. Where the evaluator ran, and the limits that isolation held, are stated in the environment part and in the limits of a result, which are shown and not compared. Two results with one digest can therefore differ in whether an evaluation could have been ended, and a reader sees that in those two parts alone.

Others:

- The design of isolated evaluation: question Q-45, before the RFC of its milestone.
- Rules 5 and 6 are read again before the RFC of the milestone that builds the policy and the job file, as the question asks.
