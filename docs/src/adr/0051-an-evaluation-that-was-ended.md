# ADR-0051: An evaluation that was ended: what stays possible, what the run says, and what holds the claim

- **Status:** Accepted
- **Date:** 2026-12-31
- **Decision owner:** Owner. Decided on 2026-12-31: [ADR-0050](0050-room-for-isolated-evaluation.md) listed three points for the owner. The owner asked that each be held against what a user can misread, against a mistake that passes without a sign, and against the long term. That reading changed the first point and added to the other two, and the owner accepted the three as it left them
- **Requirements:** EVL-06, JOB-08, ART-10, REP-09, SAF-21
- **Supersedes in part:** [ADR-0050](0050-room-for-isolated-evaluation.md): in rule 2, "for good" and "no later design"; rules 3 and 4 hold with the additions of this record; rule 6 names one place more; and the meaning of `stopped` is worded anew. [ADR-0037](0037-evaluator-checks-and-isolation.md): how its two sentences on a run that "ends in order" are read. Everything else of those records stands
- **Related:** [ADR-0008](0008-faults-and-errors.md), [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0023](0023-policy.md), [ADR-0026](0026-audit-integrity.md); [Core Model](../design/core-model.md#how-a-run-ends); [Execution](../design/execution.md#a-result); [Deferred Functionality](../design/deferred.md#search); [Implementation Plan](../project/implementation-plan.md)

## Context

[ADR-0050](0050-room-for-isolated-evaluation.md) fixes what the formats and the words mean until isolated evaluation exists. Three of its rules touch what the owner decided in [ADR-0037](0037-evaluator-checks-and-isolation.md), and it listed them for the owner:

1. Rule 2: an evaluation that isolation ends always ends its run, and no later design lets the run go on without that candidate.
2. Rule 3: a run has two statuses and keeps two. A run that ended because an evaluation exceeded its time is `stopped`, with a stop reason of its own. A panic, and an end whose cause is not known, is an error.
3. Rule 4: a run in worker processes and a run in the process have the same result digest.

The three were read twice against the owner's questions, once by the architect and once by a second reader who had not written the record and was not given its author's conclusion. The pages that the second reader relied on were then checked. Three things were found:

- **Rule 2 closes a guarded way and leaves the unguarded one open.** An evaluator that calls a simulator or a solver of another's making cannot always count its cost, and some candidates never return. With isolated evaluation, such a run ends at the same generation every time, because the same definition brings the same candidate back. The user's way out is then a clock inside their own evaluator, which returns a fault after some seconds. That makes a fault depend on the speed of the machine, and nothing of gefe sees it: the second evaluation of a sample gives the same answer where the loop is certain.
- **A run that ended because an evaluation was ended would be taken for a harmless stop.** As the pages stand, a job whose search ended otherwise than on a stop request validates its candidates, and its command ends with the status that says a candidate was validated ([Execution](../design/execution.md#exit-status)).
- **Nothing holds the statement that a run was isolated against anything.** The result digest does not cover the environment part or the limits of a run. A file can say "isolated" of itself, and the pages say "It is not evidence" of one field alone.

**Not verified.** Nothing in this record was tried in code: no mechanism of isolated evaluation exists. What a job or a program would do is read from the pages.

## Decision

### 1. A run that goes on past an ended evaluation is deferred, under four conditions

**What stands of rule 2.** An evaluation that is ended, because it took too long or too much memory or because its process died, ends its run. It never makes its candidate invalid under a kind of fault that exists, and `budget` stays a counted cost. That is all that the first versions of the formats know, and it stays the rule where a caller chooses nothing else.

**What changes.** The rule said that this is excluded for good. It is not: it is deferred, and has a row in [Deferred Functionality](../design/deferred.md#search). A later design may let a run go on past a candidate whose evaluation was ended, only by a record that the owner decides, and only where all four hold:

1. **The caller chooses it, and the definition names it.** A run with it and a run without it have two result digests.
2. **It has a name of its own.** It is never counted under a kind of fault that exists today.
3. **The result records each candidate that was passed over,** so that a reader sees them, and a repeat can be held against the list.
4. **The result says that it cannot be repeated from its definition alone.** Every summary says so, in one sentence.

A fault of the kinds of today still follows from the candidate and the definition alone, on every machine.

**Until then,** an evaluator of the caller's own that reads a clock to refuse a candidate breaks the rule of a fault, and no check finds it. Such a clock can be written from the first release on. So the guide says it from its first page about a fitness function of one's own: an evaluator does not decide an answer by a clock, and a candidate is refused for its cost by a cost that is counted.

### 2. What a run says when an evaluation was ended

**What stands of rule 3.** Two statuses, and no third. Whatever isolation ends with an outcome is `stopped`, with a stop reason of its own. A panic of an evaluator, and every end of a worker process whose cause is not known, is an error without a result. The owner's two sentences are read as that record reads them: "the run ends in order, with a reason of its own" is a result with the status `stopped`, and "The run ends in order and says why" is an error that names the reason. Where the cause is not known, the reason is what gefe saw: that the worker process ended, and that gefe did not end it.

**The case that was weighed.** A panic leaves no result, and an evaluation that never returns leaves one, though each can be a defect of the evaluator. The difference stands. An exceeded time cannot be told from a slow machine, and every evaluation before it returned a whole answer. Such a result must not be taken for more than it is, and five additions care for that:

1. **This stop reason is not the time limit of a run, and no rule holds for it by likeness.** A rule that reads a stop reason names the ones that it holds for. For a job, the record that answers question Q-45 says whether such a job validates anything, and with which exit status its command ends. The proposal that the owner saw: it validates nothing, and its command never ends with status 0.
2. **The outcome names the candidate whose evaluation was ended, and the limit that ended it.** Where an outcome holds that, the design says.
3. **A summary of such a run says, in one sentence,** that a run of the same definition which goes on past the last generation of this result evaluates the same candidate next. Whether it then passes depends on the limit and on the machine. The command `repeat` ends at that generation, and does not reach the candidate.
4. **Time and memory can differ, and the difference is said.** A limit on memory that is set from outside gefe cannot be shown as the cause of an end. By the stricter rule, such a run ends with an error and without a result, where an exceeded time leaves a result. The error says what gefe saw, and that a limit on memory from outside is one cause of it. The guide says the difference.
5. **What survives where there are no records.** A run through the library has no records: those are the events of a job. For an isolated run through the library, the design says what the owner's sentence means. At the least, the error of such a run says how far the run had come, and the reports that the caller's observer was given stay with the caller. Nothing of this changes an error of today.

**The meaning of `stopped`, worded anew.** "Ended from outside" can be read as "by a person", and the plan uses the same words of a worker process that something else than gefe ended, which is an error.

| Status | Meaning |
|---|---|
| `completed` | The run ended by itself: by a limit that it counts, or because its search had no further generation. Where it ends follows from its definition and its counted limits alone |
| `stopped` | gefe ended the run before its search ended: on a stop request, or by a limit that the run does not count, such as a limit on time. Where it ends does not follow from the definition and the counted limits alone: a request, or a limit that is not counted, decides it. Its result is valid as far as it goes |

**Three criteria of the plan are worded so that they have one reading.** The owner decided each:

| Criterion of isolated evaluation | Was | Is |
|---|---|---|
| The first | "with a status and a reason of its own" | "with the status `stopped` and a stop reason of its own" |
| The third | "The run ends in order and says why" | "The run ends with an error that names the reason, and gives no result" |
| The third | "No job directory is left in a state that verifies as complete" | "No job directory is left in the state `completed`, or with a result": a job directory verifies in each of its states |

### 3. What holds the statement that a run was isolated

**What stands of rule 4.** The same definition gives the same result digest in the process and isolated, for two runs that completed the same generation. Where the evaluator ran is how a run was carried out.

Four additions:

1. **In a job, it is also an event.** Where the evaluator ran, and the limits that isolation held, are an event of the records of a job, and verification holds three things against each other: the result, that event, and the policy where a policy says something on isolation. Rule 6 of [ADR-0050](0050-room-for-isolated-evaluation.md) names three places for code of the user's own. This is a fourth place, for isolation. No version of the records holds such an event before isolated evaluation: the version that isolated evaluation brings adds it, and the record that answers question Q-45 designs it. Before the RFC of the milestone that builds the records, this point is read again with rules 5 and 6, so that nothing there stands in its way.
2. **Every part of a result is what a file says about itself, and no evidence.** The pages said that of `produced_by` alone, and a reader could take the other parts for more. The result digest shows that the parts which it covers agree with each other, and nothing else. The reference of the result format says this from its first version on. A result counts as that of an isolated run only where something holds it: a job directory that verifies.
3. **Whatever says that two results have the same result digest also says where they differ in two parts that the digest does not cover,** from the first command that compares two digests: the environment part, and the limits of the run. In the environment part those are the full version of gefe, the target platform, the number of threads and, once it exists, where the evaluator ran with the limits that isolation held. The start time and the durations differ between any two runs, and are not listed as differences. A command that sets one of these itself, as `repeat` sets the limits of the run that it makes, says what it set, and lists the rest. Such a difference changes no exit status: the status of a comparison follows the digests.
4. **A limit that gefe did not set is not stated as absent.** Where a limit on memory is set from outside, gefe cannot know it. A result then says that gefe set no limit on memory, and never that there was none.

## Options considered

| Option | Outcome |
|---|---|
| Rule 2 as it was: excluded for good | The run ends the same way on every machine, and nothing has to be designed. The need stays, and is met by a clock in the user's own code, which nothing guards and no result shows |
| Decide now that a run may go on past an ended evaluation | It would be a design of something whose mechanism does not exist, and the first formats need nothing for it: a later version adds a name and a list |
| **Deferred, with the conditions under which it may come (chosen)** | Nothing is added to a format today. The conditions keep what the rule protected: a reader always sees that such a result is another computation, and which candidates were passed over |
| A third status for a run that isolation ended | The status would say the cause, which the stop reason says. With two statuses a caller handles every case, and the status says what a result can be used for |
| An ended evaluation as an error, as a panic is | No result that could be taken for more than it is. A slow machine would then cost the whole run, and the plan asks for a whole number of generations |
| Where the evaluator ran as a part of the result digest | A false statement would change the digest. So would a true one: an isolated run and one in the process would no longer compare, and the digest of a file is no evidence either |
| **The digest as it is, and an event, a comparison and a sentence beside it (chosen)** | One value still says that the same was computed. What a file says about how is held where something can hold it, and is called a statement elsewhere |

## Consequences

- [Deferred Functionality](../design/deferred.md#search) has the row of point 1. The row of question Q-45 in [Open Decisions](../project/open-decisions.md) names what its record has to say for points 2 and 3.
- The glossary and the [Core Model](../design/core-model.md#how-a-run-ends) define `stopped` by the new words. The state `stopped` of a job is worded without "from outside". [Execution](../design/execution.md#jobs) names the ends of a search after which a job validates, and no longer says "every other".
- The guide's first page about a fitness function of one's own says the sentence on a clock of point 1. The program design of the milestone that writes that page has it.
- [Execution](../design/execution.md#a-result) says points 2 and 3 of the third decision where it describes the parts of a result.
- The [Implementation Plan](../project/implementation-plan.md) has the three criteria in their new words.
- The RFC of the milestone that builds the result format takes points 2 and 3 of the third decision: the sentence in the reference, and what a comparison of two digests shows.
- Nothing changes in code.

## How it could be misread

- **Point 1 as a feature that is planned.** It is in no milestone. An item enters the plan by a decision of the owner.
- **Point 1 as leave for a clock in an evaluator.** A fault that depends on a clock breaks what makes two runs equal. The conditions are for a later design of gefe's own, in which the result shows what was done.
- **`stopped` as "nothing went wrong".** It says that the result is valid as far as it goes. The stop reason says what ended the run, and for an ended evaluation the summary says that a run which goes on meets the same candidate next.
- **An event of a job as proof against whoever wrote the directory.** gefe signs nothing ([ADR-0026](0026-audit-integrity.md)). The event makes a statement that verification can hold against the result and the policy; it does not show who made it.

## Open points

- The record that answers question Q-45 says: whether a job whose search an ended evaluation stopped validates anything, and its exit status; where an outcome names the candidate and the limit; what a result says of a limit on memory on each platform; what survives of an isolated run through the library that ended with an error; and the sentences that a summary, an error message and the guide owe by the second decision. The owner decides that record.
- The event of point 1 of the third decision, and what verification holds against it: the record that answers question Q-45. It is read again before the RFC of the milestone that builds the records.
- Whether an output that compares two digests also shows where the status, the stop reason, the two counts of the checks and the producer differ, which the digest does not cover either: with the RFC that builds each such command. This record decides it for the environment part and the limits alone.
- A run that goes on past an ended evaluation: [Deferred Functionality](../design/deferred.md#search), by a decision of the owner.
