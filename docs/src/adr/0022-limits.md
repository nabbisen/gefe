# ADR-0022: Limits and their enforcement

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-25. Settles conflict X-10
- **Requirements:** EVL-02, EVL-03, EVL-09, GP-04, GRD-01, JOB-02, JOB-03, ENG-20, ART-13, SAF-06, SAF-07, SAF-13, SAF-21, SAF-24, GRD-06
- **Related:** D-08; [ADR-0005](0005-engine-control.md), [ADR-0010](0010-expression-language.md), [ADR-0015](0015-parallel-evaluation.md), [ADR-0019](0019-entry-points-and-jobs.md), [ADR-0021](0021-trust-boundaries.md), [ADR-0023](0023-policy.md), [ADR-0024](0024-validation-gates.md), [ADR-0029](0029-code-policies.md), [ADR-0032](0032-measurement-and-allowances.md); [Safety Design](../design/safety.md#limits)
- **Superseded in part by:** [ADR-0032](0032-measurement-and-allowances.md): how the ceiling of a limit on an amount of work gets its value. It follows from the arithmetic, and is not measured. [ADR-0037](0037-evaluator-checks-and-isolation.md), which is proposed: what the evaluation limit bounds. It bounds the evaluations of the search, and a run also makes check evaluations, which are counted and stated by themselves

## Context

The owner asks for attention to runaway computation and to limits on memory and execution. SRC-A and SRC-B propose a timeout for each evaluation and a cap on memory (conflict X-10). Neither names a mechanism that works: a process cannot interrupt its own computation, and cannot cap the memory of one of its parts ([Threat Inventory](../project/threat-inventory.md), section 6).

SAF-21 therefore asks that every limit is listed with the mechanism that holds it.

**Verified.**

- A cost that is computed with checked 64-bit arithmetic gave the same value, and the same refusal on overflow, on a 64-bit little-endian, a 64-bit big-endian and a 32-bit target ([Security and Reliability Review](../design/security-review.md#evidence), check 4).
- In the standard library, starting a thread through a scope panics when the system refuses the thread, and reads an environment variable for the stack size when none is given. Starting it through a builder with a stack size returns an error and reads no variable (check 8 of the same review).

## Decision

### Four kinds of mechanism

Every limit is held in one of four ways, and the documentation says which.

| Kind | Meaning | Strength |
|---|---|---|
| By construction | The quantity cannot exceed the bound, because of how the thing is built or because the cost is known before work starts | Holds always |
| At a check | gefe compares a count or the clock with the bound at stated points | Holds at those points. Between them, work in progress is finished |
| At admission | A worst case is computed from the request before anything runs, and a request above the bound is refused | Holds as far as the computation of the worst case is right |
| Outside | gefe cannot hold the bound. The operating system can | Not provided by gefe |

No limit is described as held when it is only measured.

### The limits

Limits on a candidate. They decide which candidates are valid, and are part of a run's definition.

| Limit | Kind | Where | When reached |
|---|---|---|---|
| Size: nodes, instructions or grid cells | By construction | Constructors refuse a larger candidate. Initializers and operators try a fixed number of times, then return a copy of a parent | Never exceeded |
| Depth of a tree | By construction | The same | Never exceeded |
| Tries of an operator | By construction | A fixed count in the operator | The copy is returned |
| A setting under which no candidate fits | By construction | The smallest candidate of a symbol set or a grammar is computed when the search is configured ([ADR-0011](0011-tree-gp.md), [ADR-0012](0012-linear-grammar-graph-gp.md)) | The configuration is refused |
| Cost of one evaluation: instructions times rows | By construction | Computed before the evaluation, with checked arithmetic | The candidate is invalid, with the fault `budget`. Nothing was evaluated |
| Complexity of an expression | By construction | Computed before the evaluation | The candidate is invalid, with the fault `limit`. No candidate with a fitness exceeds it |

Limits on a run.

| Limit | Kind | Where | When reached |
|---|---|---|---|
| Population, offspring | By construction | Fixed when the engine is built | A larger setting is refused |
| Settings of the standard parts: the size of a tournament, the number of elites, a rate | By construction | Checked constructors ([Core Model](../design/core-model.md#the-standard-engine)) | The setting is refused |
| Generations | At a check | Before each batch. This limit is always present | The run ends as `completed` |
| Evaluations | At a check | Before each batch, counting the batch | The run ends as `completed`. The count is never exceeded |
| Stagnation, target | At a check | Before each batch | The run ends as `completed` |
| Elapsed time of the search | At a check | Before each batch and before each evaluation, on a clock that cannot go backwards | The batch is abandoned, and the run ends as `stopped`. The limit is overrun by at most the evaluations in progress |
| A stop request | At a check | The same points. In a job, also before each candidate of validation, the first included | Seen during the search: the same, with the reason `cancelled`. Seen during validation: the job ends as `stopped`, and the status of its run stays as the search left it. A request that no check sees has no effect ([ADR-0024](0024-validation-gates.md), [ADR-0026](0026-audit-integrity.md)) |
| Threads | By construction | Fixed when the run starts. Each thread gets a stack of a fixed size | A larger setting is refused. A thread that the system refuses is a system fault |
| Cost of validation | By construction, and at admission | Known before the run, from the largest possible number of candidates, the gates, the rows and the domain points. Admission compares it with the policy's maximum | A job above the maximum is refused. Validation has no clock |
| History | By construction | The reports that the history step keeps. Their number follows from the generation limit, and is computed before the run | A run that would keep more than the maximum is refused |
| What a collector keeps: the archive of a front | By construction | One entry for each complexity, up to the maximum complexity | Bounded by that limit |

Limits on input and output.

| Limit | Kind | Where | When reached |
|---|---|---|---|
| The kind of a file | By construction | Only a regular file is opened. A link is not followed where gefe verifies a directory | Anything else is refused |
| Size of a file | By construction | Counted while reading. The size that the file system reports is not relied on | The file is refused |
| Nesting, number of items, length of a text, in a document | By construction | Counted by the reader before it allocates | The document is refused |
| Lines, columns, cells, length of a field, in a data table | By construction | The same | The file is refused |
| Length of a name: a column, a file in a manifest | By construction | The same | The file is refused |
| Length and nesting of an expression or a grammar in text form | By construction | The same | The text is refused |
| Size of a result, of a progress file, of the records of a job | By construction | Bounded by the limits above: one report and one progress line for each generation that the history keeps, a fixed number of events for each job and each candidate | — |
| Examples in the report of a gate | By construction | A fixed maximum | Further violations are counted, not listed |
| Events of a review | By construction | Counted before an event is written. A file that was begun and not completed counts as one | A review at its maximum takes no further event, the event of an export included: the command ends with status 2. A further review of the job is opened in another directory |

Limits that gefe does not hold by itself.

| Limit | Kind | What gefe does | What it takes to hold it |
|---|---|---|---|
| Memory of the process | At admission, and outside | Computes an upper estimate from the request and refuses a job above the policy's maximum | A limit set by the operating system on the process |
| Time of one evaluation by a user's own code | Outside | Nothing (D-08) | A separate process that can be ended |
| Space on the disk | Outside | Treats a failed write as a system fault. A file is complete, or no reader accepts it | A quota |
| The number of jobs | Outside | One job is one process, and gefe starts no other | The tools of the operating system |

### Rules

1. **Every limit on a size always has a value, and every run has a generation limit.** A limit on a candidate, on a population, on the threads, on the history, on a file or on a document is never absent. There is no "unlimited", and no zero that means "off". The other limits, which can end a search, are each used or not used: a number of evaluations, stagnation, a target, the time. In the Rust API and in the experiment command, one that is not given is not used. A job always has a time limit as well ([ADR-0019](0019-entry-points-and-jobs.md)), and its file says of every limit either its value or that it is not used. An absent field is an error there, never a default ([ADR-0023](0023-policy.md)).
2. **Who sets a value.** In the Rust API, the caller, starting from a bounded default. In the experiment command, the user, up to a cap that is compiled in (SAF-06, SAF-07). The command sets a time limit only when its option is given, and that option has a cap too. Without it, a run ends by a count, the same on every machine. In a job, the request, up to the policy's maximum.
3. **Ceilings of the implementation.** Each limit also has a largest value that the code supports. A setting above it is refused everywhere, also in a policy. The caps of the experiment command are fixed, and lie below the ceilings.
4. **Arithmetic on limits is checked.** A cost or a size is computed in 64 bits with checked operations. An overflow counts as above the limit, never as a small number.
5. **No timeout for one evaluation.** What bounds an evaluation is its cost, known beforehand. The clock bounds the search (EVL-03 is changed into EVL-09).
6. **Time never changes a result.** A run that the clock stopped reports the generation it completed, and is repeated by that number (REP-12). Elapsed time is read from the monotonic clock of the standard library and compared with the limit. No point in time is computed, so no sum of a time and a limit can overflow.
7. **Validation is bounded by its cost, not by the clock.** Admission has checked the cost against the policy's maximum, so the time limit applies to the search alone. A stop request is honored during validation too, before each candidate: each candidate then has a whole validation record or none ([ADR-0024](0024-validation-gates.md)).
8. **What gefe writes, gefe reads.** The most that a run can write of each thing is the limit of the reader of that format, and this is checked before the run starts. A run never produces a file that gefe's own reader refuses for its size (ART-13).
9. **Threads are started with a fixed stack size**, through the call that returns an error when the system refuses. No environment variable then reaches a run, and a refusal is a system fault with a message, not a panic ([ADR-0029](0029-code-policies.md)).
10. **The data of an experiment is bounded by size.** Software cannot tell what a file contains. The experiment command has a cap on the size of a data file, and its documentation says what it is meant for (SAF-13).
11. **Each command shows the limits in effect.** The help of the experiment command lists its caps. `gefe-job preview` prints the maxima of a policy beside the values of a request. A test compares the table in the documentation with both.

### The estimate of memory

Admission computes an upper estimate of what gefe's own data can take, from numbers that are fixed before the run:

- the population and one batch of offspring, each individual at the largest size a candidate may have;
- the data, as rows times columns, for the data of the run and for the held-out rows;
- the working memory of evaluation, and the stack, for each thread;
- what the collector keeps, at its largest;
- the history, at its maximum;
- the candidates and their records in the result, and the working memory of validation.

The formula is part of the reference documentation, and a stress test compares it with the peak that the operating system reports. The estimate does not cover memory that a user's own code takes.

### Values

This record fixes the limits and their mechanisms. It does not fix numbers. The value of each default, cap and ceiling is set in the milestone that introduces the limit, from a measurement on the reference platform against a stated allowance of time and memory. The RFC of the milestone names the limit and the measurement, and its outcome records the value. Stage S4 sets these allowances. The word budget is kept for the bound on the cost of one evaluation.

## Options considered

For runaway evaluation:

1. **A timeout for each evaluation (SRC-A, SRC-B).** What users expect. It cannot be built inside one process: the computation goes on after the timeout fires.
2. **A watchdog thread that ends the process.** It works. It loses the whole run for one slow candidate, and makes results depend on the speed of the machine.
3. **A cost known beforehand, and a clock on the search.** Chosen. A slow candidate is refused before it runs, the same on every machine.

For memory:

1. **A cap inside the process, by a counting allocator.** A real number. It needs `unsafe` code, and it turns a full memory into a failure at an arbitrary allocation.
2. **Bounds on counts and sizes, with an estimate at admission.** Chosen. It refuses before the run, and names the setting to lower.
3. **A limit of the operating system.** The only real cap. It is the operator's tool, and the operations guide describes it.

For the time limit and validation:

1. **The clock ends validation too.** A job has a hard end. It then produces results of which a part was validated and a part not, by the speed of the machine.
2. **Validation cannot be stopped at all.** Every result is validated in full. An operator who has to end a job can then only end the process, and loses everything.
3. **The clock bounds the search; the cost bounds validation; a stop request ends either.** Chosen. What a stop leaves is whole records, and every output says which candidates have none.

For the history of a long run: keeping every report makes a run with many cheap generations hold more reports than a result file may contain. A step that the definition names keeps the history bounded and the result readable, and the report of the last generation is always kept ([ADR-0005](0005-engine-control.md)).

## Consequences

- A formula that would be slow on the given data is invalid, with the fault `budget`, whatever the machine.
- A time limit is honored to within the evaluations in progress. With built-in evaluation that is a known amount: the budget of one evaluation for each thread. With a user's own evaluator it is whatever that evaluator takes.
- A job can take longer than its time limit, by the bounded cost of validation. `gefe-job` prints both numbers at admission.
- The memory estimate is an upper bound and can refuse a job that would have fitted. The message names each term.
- A long run with a history step of 1 can be refused before it starts. The message names the step that would fit.

## How it could be misread

- **"Memory limit" as a cap.** The policy field is named as an estimate, and the admission report says "estimated upper bound of gefe's own data".
- **"Time limit" as the longest time a job can take.** It limits the search. The admission report prints the bound for validation beside it.
- **A `budget` fault as an error.** It is a property of the candidate on this data. The summary counts it under faults, with the budget in effect.
- **A cap of the experiment command as a setting.** No option raises it. The message of a refused request says so, and names the Rust API and a job as the ways to go further.
- **A ceiling as a recommendation.** It is the most that the code supports. A policy sets its maxima for its own purpose, far below.
- **"Every limit on a size has a value" as "every limit is in use".** A search can run without an evaluation limit, a stagnation limit or a target, and outside a job without a time limit. It always has a generation limit. Every summary lists the limits in effect, and those that are not used.
- **A limit of time or memory for gefe's own tests as a limit of a run.** The first is an allowance, set in stage S4 for measurements. It bounds nothing that a user runs.

## Open points

- Numbers: with each milestone, by measurement (stage S4).
- A cap by the operating system on a child process is part of D-08.
