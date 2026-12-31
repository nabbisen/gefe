# Safety Design

*Stage S3, security and quality foundations. Status: decided by the architect in [ADR-0022](../adr/0022-limits.md) to [ADR-0030](../adr/0030-supply-chain.md), and by the owner on 2026-12-15 in [ADR-0021](../adr/0021-trust-boundaries.md), on the trust boundaries, and [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md), on the checks of an evaluator and on isolated evaluation. Nothing on this page is built yet.*

This page says how gefe behaves when something is wrong, too large, too slow, or not allowed. The [Threat Model](threat-model.md) says what it defends against. The [Security and Reliability Review](security-review.md) says how the architecture of stage S2 was examined, and what was found.

## In brief

1. **Fail closed.** When a check cannot be made, or fails, gefe stops and says why. It never goes on in a weaker way.
2. **Experiments and governed execution are separate programs**, in separate crates, with separate types. Governed execution has nothing that relaxes a guardrail: no option, no field, no variable, no build setting.
3. **Governed execution takes no code.** A job is described by documents and data, and nothing but gefe's own code runs in it.
4. **Every limit names its mechanism.** A limit holds by construction, at a check, at admission, or not by gefe at all, and the documentation says which.
5. **Evolved candidates are untrusted input.** They are built through checked constructors, and the cost of evaluating one is known before it runs.
6. **A result is whole or absent.** A stop, a failure or an interruption never leaves something that reads as complete.
7. **"Validated" names its gates and its policy.** No gate can be skipped, a gate that could not run never counts as passed, and the rows that judge a result are not the requester's to choose.
8. **A policy is always named together with its digest**: when a job is started, when a review is opened, and when a bundle is received. A bundle is received together with its own digest as well, as the receiving side was told it.
9. **Records are tamper-evident.** They show a change to anyone who kept a digest. They are not called more than that.
10. **People decide.** gefe adopts nothing and deploys nothing. A rule leaves gefe only with the domain in which it applies, and with what it gives elsewhere.
11. **What cannot be guaranteed is said.** The exclusions of the guarantee, the limits that gefe does not hold, and the limits of testing are part of the user documentation.

## Fail closed

| Situation | What happens | Never | Requirement |
|---|---|---|---|
| A setting is invalid | The run does not start. The error names the field and the reason | A corrected or default value in its place | ENG-15 |
| A request is beyond the policy | The job is rejected, with every violation listed | A reduced job | JOB-04, SAF-10 |
| A file is malformed, too large, of an unknown version, or has an unknown field | The file is refused, with the place and the rule | A partial read | ART-10, JOB-06, SAF-24 |
| A file is not a regular file | It is not opened | A read that waits, or follows a link | SAF-22 |
| A candidate cannot be mapped, is undefined, is over its budget, or lies outside its search space | The candidate is invalid and counted. The run goes on | A penalty value, or a protected result | ENG-12, GP-05, SAF-19 |
| A value that is not finite appears in a fitness | The same | A fitness that is not finite | ENG-11, ENG-12 |
| No candidate can fit the limits of a configuration | The configuration is refused | A search that looks for one without end | ENG-15, SAF-22 |
| A gate cannot be run | No record is produced. In a job, a system fault: the job ends as `failed`. In a review, a refusal: the command names the gate and what it lacks. In the Rust API, the call that validates returns an error. A fit refuses, before it runs, a data file with too few rows for its split | A candidate that counts as validated | GRD-05, SAF-10, SAF-19 |
| A gate's dependency did not pass | The gate is `not_run`. The candidate is not validated | A pass | GRD-05, SAF-10 |
| A job is stopped before a candidate's gates ran | The candidate has no validation record, and is shown as not validated | A record with some gates missing | GRD-04, JOB-09, REV-16 |
| The metrics of a candidate differ when they are computed again | A system fault | A result with either set of numbers | EVL-05, EVL-11, SAF-19 |
| A write fails, or the disk is full | A system fault. The runner writes nothing more, and no manifest: the directory reads as interrupted | A directory that reads as complete | JOB-09, SAF-19 |
| The process is ended while a job runs | The directory has no manifest, and reads as interrupted | A continued job | JOB-09 |
| A digest does not match | A file that a command was given is refused. A directory or a bundle does not verify | Use of the content | ART-07, REV-25, SAF-27 |
| A job directory has no manifest | It is not verified, shown, compared or reviewed. The command says that a job is at work there, or was interrupted | A reading of what is there so far as a result | JOB-09, SAF-27 |
| A bundle is not the one whose digest the receiving side stated | The check fails | A check of whatever arrived | REV-28 |
| A result, a job or a bundle was made by a release of another version line, and the command would have to compute | The command refuses, and names both versions | A difference that reads as a fault or as tampering | ART-10, REP-16 |
| An event of a review was cut short | The file is passed over, and the next event names it with its digest | A review that is lost, or a file that is replaced | REV-05, REV-25 |
| The policy is not the one whose digest was stated | Nothing runs; the review is not opened; the check of the bundle fails | A warning | JOB-10 |
| A deadline has passed on the given date | The export is refused, and the check on receipt fails | Use with a note | REV-03, REV-27 |
| A candidate was changed | It is a new candidate, without a validation record | A status that is carried over | REV-02, REV-11 |
| The check of the floating-point environment sees a difference | A system fault. The run gives no result | Results from an environment that was seen to be changed | REP-15 |
| The system refuses a thread | A system fault, with a message | A panic, or a run on fewer threads than was asked | SAF-19 |
| A panic | The command ends with the status of a system fault | A run that goes on | SAF-19, SAF-25, SAF-28 |

The last column names the requirement rows that a row of this table serves. A test of such a row names one of them in the line above it, so the tests of a row are found by name on the page of [Traced Tests](../project/traced-tests.md). A requirement row can serve several rows of this table: the page shows that it has tests, and whether one of them holds a given row is read from the test.

## Structural separation

The owner requires that casual experiments are structurally separate from governed execution, and that governed execution has no switch that relaxes a guardrail (SAF-01, SAF-02).

| Separate in | How | Checked by |
|---|---|---|
| Programs | Four commands, one for each role: `gefe` for trying, `gefe-job` for governed runs, `gefe-review` for reviewing, `gefe-check` for receiving | The workspace |
| Crates | `gefe-cli` has no library target and does not depend on `gefe-job`. The review layer does not depend on the engine or on either of the first two commands | The dependency rules of [ADR-0002](../adr/0002-workspace-layout.md), with a tool |
| Types | An experiment's options have no field for a policy. A job request has no field that loosens anything. The two share no configuration type | A test that holds the fields of each format against a reviewed list |
| Inputs | The experiment command reads options and data. The governed command reads a job file and a policy file, and no code | The same test. The public functions of `gefe-job` take no code |
| Outputs | Only `gefe-job` writes a job directory. Only `gefe-review` writes a review and a bundle | The dependency rules |
| Evidence | Review and handoff accept a verified job directory, never a result file by itself | Tests of `gefe-review` |

There is no experiment "mode" of the governed command, and no governed "mode" of the experiment command. The experiment command is not looser: its caps are compiled in, and lie below the most that a policy can allow. It is narrower in scope.

**Every way to influence a governed job**, as a closed list:

| Influence | Can it relax a guardrail? |
|---|---|
| The job file | No. It has no field about gates, about the domain or about held-out rows, and its values are checked against the policy |
| The policy file | It defines the guardrails. It is taken only together with its digest, which is recorded and shown, and which a reviewer and a receiver state again |
| Arguments of `gefe-job` | No. They name the documents, the digest of the policy, the data files and the directory. All are required |
| The data file | It is named by its digest in the job file. No bound that the policy alone feeds can be moved by it. One bound compares with it: the second bound of `holdout`, which allows a multiple of the measure of error on the training set. A policy that needs a bound which no request can move has it in the first bound of that gate ([ADR-0023](../adr/0023-policy.md)) |
| The held-out file | No. It is named by its digest in the policy |
| Environment variables | No. gefe reads none, and none reaches a result through the standard library: threads get an explicit stack size, and each command has a panic hook of its own. When memory cannot be allocated, the library reads one to decide how much it prints while the process ends ([ADR-0029](../adr/0029-code-policies.md)) |
| Features and build settings | None changes a limit or a check ([ADR-0018](../adr/0018-dependencies-and-features.md)) |
| A stop request | It can end the job early. The job then says `stopped`, by `cancelled`, and a candidate whose gates did not run is not validated |
| The clock | The time limit can end the search early. The clock decides nothing else: a timestamp in a record or in a progress file is labeled as one, and is no part of a compared value |

A program that calls the libraries directly is outside this list, and outside the guarantee ([ADR-0021](../adr/0021-trust-boundaries.md)).

## Limits

Decided in [ADR-0022](../adr/0022-limits.md). Every limit is held in one of four ways.

| Kind | Limits |
|---|---|
| By construction | The size and depth of a candidate; the cost of one evaluation; the tries of an operator; population, offspring and threads; history and archive; everything a reader reads; everything a job writes; the cost of validation, which follows from counts that are fixed before the run |
| At a check | Generations, evaluations, stagnation and target, before each batch. Elapsed time and a stop request, before each batch and each evaluation. A stop request also before each candidate of validation |
| At admission | The estimate of memory, and the cost of validation, each against the policy's maximum |
| Not by gefe | A cap on the memory of the process. The time of an evaluation by a user's own code. Space on the disk. The number of jobs |

A limit on a size always has a value, and a run always has a generation limit. The other limits, which can end a search, are each used or not used, and a job file says which in so many words. A job always has a time limit.

The last row is the honest part of the table. gefe says what bounds its own data and what does not, and the operations guide describes the limits that an operating system can set around a process.

## Runaway computation

Every loop and every growth whose size depends on input or on a candidate, with what bounds it.

| Loop or growth | Bound |
|---|---|
| Evaluating a program | Instructions times rows, known before it starts. A program has no loop and no jump |
| Evaluating a population | The size of a batch; the evaluation limit over the run, which bounds the evaluations of the search |
| Checking an evaluator | The answers that the caller stated, a fixed number in the first batch, and one in each later generation: a number that is known before the run starts. A policy's maximum of evaluations bounds the evaluations of the search, and admission compares as before. The check evaluations of a job are bounded by its generation limit, which a policy also bounds, and the result of the job states their number ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)) |
| An operator that looks for a valid child | A fixed number of tries, then a copy |
| Building a random candidate | The limits on size and depth. A configuration under which the smallest candidate does not fit is refused |
| Mapping a genotype to a program | One pass over the genotype |
| Bringing a program into canonical form | One pass in a fixed order, over a program of bounded size ([Representations and Evaluation](representations.md#canonical-form)) |
| The generations of a run | The generation limit, which is always present |
| The history | The reports that the history step keeps, with a maximum that is checked before the run |
| The archive of a front | One entry for each complexity, up to the maximum complexity |
| The non-dominated set | The number of candidates given, squared |
| Reading a document, a table, an expression or a grammar | The limits of the reader, checked before allocation and counted while reading |
| Drawing a bounded random number | A draw is repeated with a probability below one half each time. The number of repeats has no fixed bound, and a long sequence is as unlikely as a key guessed at random |
| Validation | Candidates times gates times rows and points, known before the run. For a job, admission holds it against the policy's maximum |
| Rendering a result | The size of the result, which is bounded |
| A review | A maximum number of events |
| A search that makes no progress | Stagnation, if set; otherwise the generation limit |
| An evaluator of the user's own | None that gefe holds inside the process. What it returns is checked, by the answers that the caller states and by a sample that is evaluated twice. For a run that uses isolated evaluation, when that exists, an evaluation that does not return is ended, and memory is limited as far as each platform and gefe's own rules allow, which is not certain (D-08, [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)) |

## Arithmetic

Decided in [ADR-0009](../adr/0009-numerics.md) and [ADR-0029](../adr/0029-code-policies.md).

| Hazard | Rule |
|---|---|
| A value that is not a number, or an infinity | Checked after every step of evaluation. The candidate is invalid, with the fault `undefined`. A fitness is finite or does not exist |
| Negative zero | Normalized in a fitness and in a constant. No operation of the expression language tells the two zeros apart by a finite result |
| Division by zero, a logarithm of a negative number | Undefined. No operator is redefined to return something |
| The smaller or the larger of two numbers | Taken by a comparison that the language defines. The functions of the standard library are not used, because their result for two zeros is not fixed |
| Overflow of a size, a count or a cost | Checked operations. An overflow counts as above the limit |
| A conversion that loses a value | Checked conversions only |
| 32 bits against 64 | Every number that a result depends on has a width that no platform changes: 64 bits, and 32 for the number of a generation |
| The order of a sum | Fixed |
| Fused multiply-add, math functions of the platform | Not used. Functions come from `gefe-math` |
| Comparison of floats | By the total order, in every ranking |
| A rounding direction or a treatment of small numbers that a host program changed | Looked for at the start of a run and of each worker. Where the check sees it, the run ends with a system fault and gives no result. Rust assumes the default environment, so the check is a help against a mistake and no guarantee ([ADR-0029](../adr/0029-code-policies.md)) |
| A sum of a time and a limit | Not computed. Elapsed time is compared with the limit |

## Concurrency

Decided in [ADR-0015](../adr/0015-parallel-evaluation.md).

- Only evaluation runs in parallel. Workers share the batch and the evaluator, both read-only, one counter, the stop request, and one flag of the driver.
- A worker keeps its results with their indices. The driver places them by index, so nothing depends on which worker was first.
- No random number is drawn in a worker.
- **Threads are started through a builder, with a fixed stack size.** A thread that the system refuses is a system fault with a message. The other way of starting a thread panics in that case, and takes its stack size from an environment variable ([Security and Reliability Review](security-review.md#evidence), check 8).
- **A panic in one worker stops the others before their next evaluation.** A worker that unwinds raises the driver's flag, which every worker reads before it takes the next item. Without this, the others finish the whole batch before the panic is seen (check 2 of the same review). The caller's stop request is not touched: a panic is not a request to stop.
- **A worker that never returns cannot be stopped.** With built-in evaluation this cannot happen, because every evaluation is bounded. With a user's own evaluator it can. The owner asked on 2026-12-15 whether this is safe enough, and decided the answer on the same day (D-08, [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)). From the first release, the two drivers of the library check what an evaluator returns: the answers that the caller states, before the first generation, and a sample of candidates that is evaluated twice ([Execution](execution.md#the-loop)). They find a mistake in what an evaluator returns, as far as it shows there, and nothing about what it consumes. An evaluation that does not return is ended only by isolated evaluation, a driver that the caller chooses and a milestone of its own. A run inside the process stays as it is, and so the risk is entry 1 of the ledger of [Residual Risks](../project/residual-risks.md).
- A request to stop a job reaches the workers through the stop request in memory. One thread of the runner asks at a fixed interval whether the request file exists, and sets the request in memory. Workers never touch the file system.

## Cancellation and interruption

| How a run is ended | Seen | State afterwards | Result |
|---|---|---|---|
| A count limit holds | Before the next batch | The last generation is complete | Status `completed`, with the reason. A job is validated in full, unless a stop request was seen |
| The time limit | Before the next batch and the next evaluation | The batch in progress is abandoned; the state is that of the last completed generation | Status `stopped`, reason `time_limit`. A job is validated in full, unless a stop request was seen: the time limit bounds the search alone |
| A stop request: a handle in the Rust API, Enter at the experiment command, a request file for a job | The same points. For a job, also before each candidate of validation, the first included | The same. For a job, the candidates from that point on have no validation record | Seen during the search: status `stopped`, reason `cancelled`. Seen during the validation of a job: the run keeps the status that the search gave it, and the job ends as `stopped`, by `cancelled` |
| A second stop request, or one that no read sees: after the run ended, or in a job after the read before its last candidate | — | No effect | — |
| A system fault | Where it occurs | The run ends | No result. A job ends as `failed`, with a manifest. After a write that failed nothing more is written, and the directory reads as interrupted |
| The process is ended from outside, or the machine stops | — | An experiment leaves nothing. A job leaves a directory without a manifest | None. The directory reads as interrupted |

Rules:

1. **A count limit wins over a stop, for the run.** When a count limit holds at the same check as a stop request or the time limit, the run is `completed`. The order of the reasons is fixed ([ADR-0005](../adr/0005-engine-control.md)). In a job, a request that is set at that check is seen by the read before the first candidate: the job ends as `stopped`, with no candidate validated.
2. **A stopped run is not a lesser kind of result.** It is the result of a run with a smaller generation limit, and can be repeated as one.
3. **A stop request ends the whole job; the time limit ends the search.** Whoever wants a search of bounded time with full validation sets the time limit. Whoever places a stop request wants the job to end. The state of a job says how the job ended, and the status of its run says how the search ended: the two are printed on two lines ([ADR-0024](../adr/0024-validation-gates.md)).
4. **A validation record is whole or absent.**
5. **Only the runner writes inside a job directory.** A request to stop is a file beside it, and the runner asks only whether it exists.
6. **A job is never continued.** A new attempt is a new job in a new directory.
7. **A job at work and an interrupted one are told apart by a lock**, not by a guess. A review has such a lock as well, which tells an event that is being written from one that was left behind. Each lock is on a file of its own, which nobody reads ([ADR-0026](../adr/0026-audit-integrity.md)).
8. **The stop request is the way to end a job and keep what it has.** gefe handles no signal in the first design: a process that a signal ends leaves an interrupted job.
9. **`gefe-job cancel` places a request only where a job is at work.** A request stays where it is until someone removes it. It keeps a later job of that name from starting, and the refusal names the file.
10. **A request takes effect when it is seen**: when a read of the search or of validation finds it set. One thread looks for the file at a fixed interval and sets the request in memory, and the next read sees it, within the evaluations in progress or the one candidate whose gates are running. A request that is set after the read before the last candidate is not seen, and the job ends as it would have.

## Reproducibility

Decided by the owner in D-03, and designed in ADR-0006, ADR-0009, ADR-0015 and ADR-0017.

| What could make two runs differ | Why it does not |
|---|---|
| The number of threads | Results are placed by index; no random number in a worker |
| The platform's math library | Not used |
| Word size, byte order | Fixed widths; an encoding that names its byte order. Checked for a 32-bit and a big-endian target |
| The compiler, and the kind of build | Only operations that IEEE 754 defines exactly, in a fixed order. A debug and a release build are compared |
| A dependency update | No third-party code computes a result |
| The order of a hash map | Not iterated where a result depends on it |
| The clock | Never part of a result. A run that the clock stopped is repeated by the number of its last generation |
| The environment | No code of gefe reads a variable, and none reaches a result ([ADR-0029](../adr/0029-code-policies.md)) |
| The floating-point environment | Looked for at the start of a run and of each worker. A run ends with a system fault, and gives no result, where the check sees a change. The check is a help against a mistake, and no guarantee |
| The split of the data | It has a seed of its own, which the definition records |
| A user's own evaluator | Not excluded. In every run of the library's drivers, the second evaluation of a sample finds an evaluator that answers differently, where the sample meets it. Beyond that it is found by computing metrics again and by repeating the run |
| The version of gefe | Allowed, and announced. The version is part of the definition, and all crates of gefe have one version. Releases with the same first two numbers compute the same, and count as one version: `repeat`, a review and a check on receipt compute only with a release of the line that made what they are given ([ADR-0026](../adr/0026-audit-integrity.md), [ADR-0034](../adr/0034-releases-and-distribution.md)) |

What a repeated run shows: an equal result digest means the same computation, as far as SHA-256 distinguishes. It does not mean a good result.

## Policy and admission

Decided in [ADR-0023](../adr/0023-policy.md).

- A job file says what to do. A policy file says what is allowed and what is required. The design is made for two authors, which gefe cannot check: it checks that everyone who relies on a result names the same policy.
- Everything a gate uses comes from the policy, except the candidate and the data of the run: the declared domain, the range, the domain rules, the held-out rows and the bounds.
- A request beyond the policy is rejected, never reduced. Every violation is listed.
- A job file has no default and no absent field: a limit that it does not use is stated as not used. A policy has a maximum for every limit, and no "unlimited". Documents hold digests, not paths.
- Admission checks everything that can be known before the run.
- A policy is named together with its digest wherever it is named. There is no form of a command without it.

## Validation gates

Decided in [ADR-0024](../adr/0024-validation-gates.md).

- Seven gates in a fixed order: `structure`, `defined`, `range`, `rules`, `holdout`, `outliers`, `extrapolation`. The first two are built in, and `holdout` is required for a problem with data.
- An outcome is `pass`, `fail` or `not_run`. A candidate is validated when it has a validation record in which every gate passed.
- A record names who produced it: the library, the experiment command, a job or a review. Only a record of a job or of a review names a policy, by its digest, and an output takes the word "validated" from such a record alone ([ADR-0049](../adr/0049-the-validation-record-outside-a-job.md)).
- No gate can be skipped. A gate that cannot be run never counts as passed: in a job it is a system fault, in a review a refusal. A record is whole or absent.
- Each gate reads stated rows and points, and the record of the gates names them. No gate measures error on the validation set.
- The held-out rows of a governed job are those of the file that the policy names. They judge a candidate. Whoever chooses between candidates or between jobs by them has used them for that choice, and gefe counts neither jobs nor reviews.
- A report gives counts and examples. A row of data is named by its number, never copied.
- Gates check the declared domain at domain points, which are drawn from the candidate's identity. A check at points is not a proof, and the report says how many points it covered.

## Records

Decided in [ADR-0026](../adr/0026-audit-integrity.md). This is the audit trail.

- A job records its admission, every change of state, the end of the search, the validation of each candidate, a stop request, and its terminal state. A review records every note, edit, run of gates, verdict and export.
- Every event names the digest of the one before. A manifest names every file but the lock of a job directory. The digest of the manifest stands for the directory.
- Files are created once, under their final name, and never replaced. A directory without a manifest is not a result, and is not verified.
- A job directory verifies in each state in which a job can end: `rejected`, `completed`, `stopped` or `failed`. Verification names the state, and only a directory with a result carries the governed guarantee.
- A review has no manifest. Its events are linked, the first names the job and the policy, and an event that a crash cut short is passed over and named by the next. A command that records holds the lock of the review, so a file that is not whole was left behind, and is not being written.
- A file is read by its format version. A result, a job or a bundle is computed again only by a release of the version line that made it, and two jobs are compared only where one line made both ([ADR-0034](../adr/0034-releases-and-distribution.md)). A review and a bundle have no command that reads them with a release of another line.
- The records show a change to anyone who kept the digest of the manifest. Keeping it somewhere else is the organization's part.
- gefe signs nothing and authenticates nobody. A name and a time in a record are what was stated and what the clock said.

## Human review

Decided in [ADR-0025](../adr/0025-review-model.md). The owner asks for human-review requirements; these are of two kinds.

**For a result, before it leaves gefe:**

1. No candidate is exported without a verdict of adoption, recorded with a name and a rationale. gefe never gives a verdict itself.
2. A review is opened only on a job directory that verifies, and only with the digest of the policy that the reviewer expects. The job has a result, its candidates are expressions, and the same gefe version made it.
3. A verdict of adoption can be recorded only for a validated candidate. This is enforced in the library, not only in a screen.
4. The reviewer is given the review sheet: how the result was produced, the policy by its digest, the state of the job and the status of its run, the formula with its origin and complexity, the metrics for each set and on the held-out rows, every gate with its report, the gates that the policy does not set, and the fault counts. Beside the numbers on the held-out rows it says that these rows judge, and are not for choosing.
5. A candidate that a person changed is a new candidate, shown as edited, and validated again before it can be adopted.
6. Every adoption says where the rule applies and what it gives elsewhere. A conditional adoption adds the date to review by. What the rule gives elsewhere is checked when the verdict is recorded.
7. Who is allowed to approve is decided in the receiving system. gefe records the name it is given.

**For a change to gefe itself:**

1. A change to a format, a reader, a gate, admission, verification, a digest, the canonical form or the generator is reviewed by the architect and names the ADR or RFC it rests on ([ADR-0029](../adr/0029-code-policies.md)).
2. A new dependency, or an update that adds a package, needs a recorded decision ([ADR-0030](../adr/0030-supply-chain.md)).
3. A matter reserved to the owner, such as a security boundary or the acceptance of a risk, is decided by the owner.

## Handoff

Decided in [ADR-0027](../adr/0027-handoff.md).

- The one form is a bundle: a directory with a manifest. gefe talks to no other system.
- Review and handoff are for expressions. A job of another form ends with its verified directory.
- A bundle holds the rule, the decision, the evidence, the policy, test vectors and the events of the review. It shows the policy and the whole review to whoever receives it.
- A rule answers for every input: with the value of the expression where it applies, and otherwise with a fixed value or with `no_answer`. There is no form of the rule without these parts.
- The receiving side runs a checker with four arguments, all required: the bundle, the digest of the bundle as it was told it, the digest of the policy it relies on, and a date. It reports what it checked again and what it only read.
- A passed check shows that the bundle is the one expected, and that it agrees with itself and with the policy. It does not show that a job and a review took place: that rests on who stated the digest.
- The validated function is the one that gefe's evaluator computes. Another implementation can differ in the last bits where math functions are used, and by more where the expression compares or chooses.

## What users are told

The documentation of each release states, in plain words and in one place:

- the governed guarantee with its exclusions;
- the table of limits with the mechanism of each, and the limits that gefe does not hold;
- that code a user supplies is trusted, what that means for time and memory, and that governed execution takes none;
- that "validated" means the named gates passed on the rows and points checked;
- that records are tamper-evident, and what that needs from the organization;
- that a job is ended by a stop request, and that a signal loses it;
- that only `gefe-job run` says by its exit status whether a job has a validated candidate;
- that held-out rows judge a candidate, and are used up by whoever chooses by them;
- that a result, a job or a bundle is computed again only by a release of the version line that made it;
- the limits of testing ([Testing Strategy](testing.md#the-limits-of-testing)).
