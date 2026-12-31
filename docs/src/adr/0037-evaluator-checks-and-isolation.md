# ADR-0037: Checks on a caller's evaluator, and isolated evaluation

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Owner. Decided on 2026-12-15, with decision D-08 and with [ADR-0021](0021-trust-boundaries.md), as the record was put
- **Requirements:** EVL-04, EVL-05, EVL-06, EVL-07, EVL-10, EVL-11, JOB-08
- **Related:** D-08, D-12; [ADR-0004](0004-core-abstraction.md), [ADR-0005](0005-engine-control.md), [ADR-0006](0006-random-numbers.md), [ADR-0008](0008-faults-and-errors.md), [ADR-0015](0015-parallel-evaluation.md), [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0021](0021-trust-boundaries.md), [ADR-0018](0018-dependencies-and-features.md), [ADR-0022](0022-limits.md), [ADR-0029](0029-code-policies.md), [ADR-0031](0031-milestones.md), [ADR-0036](0036-platforms-and-rust-version.md), [ADR-0038](0038-residual-risk-ledger.md), [ADR-0050](0050-room-for-isolated-evaluation.md), which answers question Q-46; [Residual Risks](../project/residual-risks.md)
- **Supersedes in part:** [ADR-0005](0005-engine-control.md) and [ADR-0022](0022-limits.md): what the evaluation limit bounds, and what a result states about evaluations. The limit bounds the evaluations of the search. A run calls its evaluator more often than that, by its check evaluations, which are counted and stated by themselves
- **Superseded in part by:** [ADR-0051](0051-an-evaluation-that-was-ended.md): the two sentences on a run that "ends in order" are read as a result with the status `stopped` where an evaluation exceeded its time, and as an error that names the reason where a worker process crashed. [ADR-0048](0048-what-the-checks-do-not-find.md): the list of what the checks do not find has one line more; "for whatever reason" holds where each evaluator in front says so; and "the bundled problems state theirs" holds from the release that brings bundled problems

## Context

[ADR-0021](0021-trust-boundaries.md) was written on the first recommendation for D-08: code that a user supplies is trusted, it runs in the process, the documentation says so plainly, and isolation in a process of its own is deferred.

The owner asked on 2026-12-15 whether that is safe enough. Guards and validation often work well, people make mistakes, and the design should care for that.

The answer of this record is that it was not enough. "Trusted" says where a guarantee ends. It protects nobody from their own mistake. A fitness function is the code that a user of gefe writes first and tests least, and its typical mistakes are quiet ones:

| Mistake | What happens without a guard |
|---|---|
| The function is wrong: a sign, an index, the direction of better | The search optimizes something else, and reports success |
| It keeps state between calls, or draws random numbers of its own | Results differ from run to run. The reproducibility promise is broken without a sign, and a comparison of two runs means nothing |
| It returns a value that is not a finite number | Already found: the candidate is invalid, and counted ([ADR-0008](0008-faults-and-errors.md)) |
| It panics | Already found: the run ends as a system fault ([ADR-0008](0008-faults-and-errors.md)) |
| It never returns, or takes hours for one call | The run cannot end. Nothing inside the process can stop it |
| It takes more memory than the machine has | The operating system ends the process, and the run with it |

What the design had so far: the number of values and their finiteness are checked; the metrics of the reported candidates are computed again at the end; and a repeated run shows a difference after the fact.

**Verified.** A process cannot stop one of its own threads, and a worker that panicked did not stop the others before they had finished their work ([Security and Reliability Review](../design/security-review.md#evidence), check 2).

**Not verified.** Nothing in this record was tried in code. What the two checks cost in a real run is an estimate from their counts. Whether a second evaluation can be made on another thread without a step in sequence was not tried. What each platform offers to limit the memory of a process was not looked at.

## Decision

Two things, on two sides of one line. **A mistake in what an evaluator returns is caught inside the process, as far as gefe can see it, from the first release of the library. A mistake in what it consumes, time and memory, needs a process boundary, and that boundary gets a milestone of its own.**

### Checks inside the process

They are made by the two drivers of the library, in every search. They have no switch, and they make no difference between an evaluator of the caller's and one of gefe's own.

1. **Stated answers.** A caller can state what the evaluator has to give: a candidate with its value, compared exactly or within a tolerance that the caller states with it; or two candidates of which one has to be the better. The run evaluates them before its first generation. When an answer differs, the run does not start, and the error shows the candidate, what was stated and what came back. It is the one check on whether an evaluator is *right*, and it checks only what the caller stated. The bundled problems state theirs, and the guide opens the chapter on a fitness function of one's own with it.
2. **Asked twice.** The driver evaluates a fixed, small number of candidates a second time, and compares the whole answer: every value bit for bit, or the same fault.
   - *Which.* In the first batch, the first candidates that are evaluated, up to the fixed number, so that a broken evaluator is found at once. In each later batch, one, chosen from the seed and the generation alone among the candidates that are evaluated. A candidate that is not evaluated, for whatever reason, is not chosen: one that lies outside its space, or one whose mapping gave a fault. A batch in which nothing is evaluated has no second evaluation.
   - *Where.* With two or more threads, on another thread than the first evaluation. With one thread, on the same.
   - *When.* As part of its batch. The driver looks at the stop request and at the time limit before a second evaluation as before any other, and a run that is stopped there ends as it does when it is stopped anywhere else in a batch ([ADR-0005](0005-engine-control.md)).
   - *A difference* is a broken contract ([ADR-0008](0008-faults-and-errors.md)): the run ends, gives no result, and the error shows the candidate and both answers.
3. **What it returns.** As before: the number of values, and that each is finite.
4. **A panic.** As before: it ends the run, and the other workers stop before their next evaluation ([ADR-0015](0015-parallel-evaluation.md)). A panic in a check evaluation is a panic like any other.

### Check evaluations are counted, and stated

The evaluations of rules 1 and 2 are **check evaluations**.

- **They are not evaluations of the search.** No generation report counts them, and they change no value that the search computes: the reports, the outcome and the result digest are what they would be without them, but for the two counts below.
- **They have a count of their own.** The outcome of a run and its result state the number of check evaluations, and the number of answers that were stated, also when that number is zero. Both are determined by the definition and by the generations that were completed. They do not depend on threads or on timing.
- **They are outside the result digest.** The digest covers what the search computed. The two counts and the stated answers describe how the run was checked, so a run has the same digest whether or not answers were stated.
- **The evaluation limit bounds the evaluations of the search.** This is the point at which the record changes [ADR-0005](0005-engine-control.md) and [ADR-0022](0022-limits.md), which say that the count is never exceeded. It is not, for what the search counts. The evaluator is called more often: by the check evaluations, whose number is bounded before the run starts by the stated answers, the fixed number at the start, and one for each generation.
- **A policy's maximum of evaluations bounds the evaluations of the search,** like the limit itself. Admission compares as before. The check evaluations of a job are bounded by its generation limit, which a policy also bounds, and the result of the job states their number.
- **The time limit holds over them.** They take time like any evaluation.
- For an evaluator of gefe's own they are tests of gefe, and they cost the same.
- `step`, the smallest driver, calls no evaluator. Whoever drives a search by hand evaluates by hand, and the documentation of `step` says that these checks are then the caller's.
- An evaluator that needs randomness derives it from the candidate ([ADR-0006](0006-random-numbers.md)). One that draws its own is exactly what the second check finds, and the error says how to do it instead.
- The fixed number of rule 2 is the same for every run of a version line, and the reference documentation states it.

### What the checks do not find

The checks are a help against a mistake. This list is part of the decision, and the documentation carries it:

- A function that is wrong in the same way every time, where no stated answer shows it.
- A difference that shows only between two processes: something that is fixed when a process starts. Only a repeated run finds it.
- An evaluator that remembers its answers. The second call gets the remembered value, and the check says nothing.
- A difference on candidates that were not chosen. The check samples.
- An operator, a mapping or a search of the caller's own that draws random numbers of its own. The checks ask the evaluator, and nothing else. A repeated run finds these too.
- What an evaluator does besides returning a value: with files, with the network, with time and with memory.

### What a summary says

A result with a custom evaluator says so already ([ADR-0017](0017-artifacts-and-persistence.md)). Every result, of any evaluator, carries the two counts. Wherever gefe prints a summary of a result with a custom evaluator, one sentence follows: how many check evaluations gefe made, how many answers the caller stated, also when it was none, and that gefe did not check whether the values are right beyond those answers.

### Isolated evaluation

Evaluation in a worker process is designed and built as a milestone of its own, after governed jobs and their review exist ([ADR-0031](0031-milestones.md)). It is the answer to the last two rows of the table above:

- A worker that exceeds its time for one evaluation is ended by the process that supervises it, and the run ends in order, with a reason of its own.
- A worker runs under a limit on memory, as far as each supported platform and gefe's own rules allow one, and each difference between the platforms is stated ([ADR-0036](0036-platforms-and-rust-version.md)).
- A worker that crashes does not take the records of the run with it. The run ends in order and says why.

Three things about it are stated now, because they bear on the decision:

1. **It is a driver that a caller chooses.** A search inside the process stays possible, and stays as it is. There, an evaluator that does not return still cannot be ended.
2. **The two halves are not equally certain.** Ending a process needs only the standard library. A limit on the memory of a process needs a call to the operating system that the standard library does not offer: `unsafe` code, or a dependency at run time. The code policies exclude the first in every crate, and no such dependency is admitted ([ADR-0029](0029-code-policies.md), [ADR-0018](0018-dependencies-and-features.md)). The design has to choose among a limit that whoever starts the program sets from outside, an exception to one of the two rules in one small crate, and no limit on a platform. An exception is a record of its own, which the owner decides.
3. **It must not reverse what earlier releases fixed.** What the formats and the words have to leave room for is settled before the first of those formats is built: a stop reason, what a result says, what a policy can permit, and what a job records when code of the user's own ran. This is question Q-46. The mechanism is question Q-45: how a program of the user's offers its evaluator to a worker; the protocol between the two processes, which is a new boundary with input that is not trusted; the limits on each platform, within the code policies and the dependency rules or by a stated exception; whether the runner of a governed job itself runs under such a supervisor, which would bound the memory of a job; and what a governed job with an evaluator of the user's own then promises. An ADR answers each question before the RFC that needs it is written.

Until that milestone is accepted:

- governed execution takes no code of the user's own, as [ADR-0021](0021-trust-boundaries.md) has it. Whether and how it takes such code afterwards is decided by the record that answers question Q-45, which changes that point of ADR-0021 and is the owner's to decide;
- a search through the Rust API whose evaluator does not return cannot be ended from inside, and the documentation of the evaluator says so on its first page, with what to do: end the process, and state an answer that would have shown the mistake.

## Options considered

| Option | Outcome |
|---|---|
| Trusted, and said plainly. Isolation deferred, with the boundary reserved (the first recommendation) | Honest, and small. It leaves a user alone with the commonest mistakes, and one of them breaks gefe's own promise without a sign |
| Checks with a switch to turn them off | Nothing is paid by whoever does not want them. A result would then need to say whether they ran, and a reader would have to look. With a fixed number, a result says the same thing every time |
| Count the check evaluations as evaluations of the search | One count, and the evaluation limit bounds every call. The reports of a run would then differ from those of the same search driven by hand, and a limit on evaluations would buy fewer of them than it says |
| Require a stated answer | No run without a check of rightness. An author who has to invent an answer learns nothing from it, and the first search would be longer than the owner's requirements allow. The count of stated answers is in every result instead, also when it is zero |
| Catch a panic and count the candidate as invalid | A run survives a bug. A panic says that the code is wrong, and its other answers cannot be trusted ([ADR-0008](0008-faults-and-errors.md)) |
| End a slow evaluation from inside the process, by leaving its thread behind | A run would return. The thread keeps running and holds its data, every later run in the process is slower, and the evaluator would have to own everything it uses. A guard that leaves damage behind is not one |
| A notice when an evaluation is slow | It needs a second thread to notice, so it is absent in a run with one thread, and it can stop nothing. A partial guard under a general name misleads |
| Isolation at once, for every evaluator, before the first release | The strongest protection from the start. Every user would pay for a process boundary to minimize a sphere function, and the first release would wait for the hardest part of the design |
| A WebAssembly sandbox | Strong isolation inside one process. A heavy dependency, and users must compile their evaluators for it |
| **Checks inside the process now, and isolation as a milestone of its own (chosen)** | The quiet mistakes that gefe can see are caught from the first release. The loud ones, a hang and a loss of memory, are named until the boundary exists, and then ended by it where a caller uses it |

## Consequences

- A search calls its evaluator a few more times than its settings say: a fixed number at the start, and one for each generation. For a population of 100 that is about one call in a hundred. In time it is the same share only if the second evaluations are items of their batch, and not a step in sequence after it: the milestone that builds the drivers tries this in code first, and measures the cost on one thread and on several.
- An evaluator that is random on purpose does not run. Noisy evaluation stays deferred ([Deferred Functionality](../design/deferred.md)), and when it is designed it gets its randomness from gefe, so that the second check still holds.
- An evaluator that keeps a cache runs, and the second check says nothing about it. The documentation says so.
- The traits and the documentation of the evaluator, the outcome and the result with their two counts, the invariant on bounded evaluations of the [Core Model](../design/core-model.md), and [Execution](../design/execution.md) are completed when this record is decided.
- The plan gains one milestone and one phase. Governed jobs on a problem of the user's own become possible with it, if the answer to question Q-45 allows them, which [ADR-0021](0021-trust-boundaries.md) named as the main cost of its decision.
- Two of the residual risks that the owner is asked to accept change their kind: from lasting to accepted for a time ([Residual Risks](../project/residual-risks.md)). Neither ends with isolation for a run inside the process.

## How it could be misread

- **"Checked" as "correct".** The checks find an evaluator that contradicts itself or the caller's own statements. They do not find one that is consistently wrong. Every summary of a custom result says so.
- **"Asked twice" as a test of the whole run.** It samples, it asks the evaluator only, and it stays inside one process. A repeated run remains the full comparison.
- **The evaluation limit as a bound on every call.** It bounds the evaluations of the search. The check evaluations are stated beside them.
- **Isolation as a sandbox against intent.** It bounds time, and memory where it can, and contains a crash. It is designed against mistakes. What it holds against a program that means harm is stated by its own record, and not assumed here.
- **Isolation as the end of the risk.** It protects a run that uses it.
- **A run that passed the checks as a governed run.** Governed execution stays what [ADR-0021](0021-trust-boundaries.md) says it is.

## Open points

- What the formats have to leave room for: question Q-46, before the RFC of the milestone that builds the first result format.
- The design of isolated evaluation: question Q-45, before the RFC of its milestone.
- The fixed number of the second check. The RFC of the milestone that builds the drivers names it, within "a fixed, small number".
- The form in which a caller states an answer: the same RFC.
