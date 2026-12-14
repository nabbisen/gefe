# Threat Model

*Stage S3, security and quality foundations. Status: written against the architecture of stage S2. It replaces the [Threat Inventory](../project/threat-inventory.md) of stage S1 as the place to look; the inventory stays as the record of where each threat was found.*

This page says what gefe protects, where the boundaries are, what can go wrong at each, and what the design does about it. "Threat" is used widely, as in the inventory: an attack, and also a hazard of evolutionary computation itself, such as a search that runs away or a candidate that games its fitness function.

Facts about the design are **decided** in the ADR named. Statements about what remains are the architect's **assessment**.

## Scope

In scope: the fifteen crates of [ADR-0002](../adr/0002-workspace-layout.md), the four commands, the files they read and write, and the path of a result from a search to a receiving system.

Out of scope, because the owner decided that they are not built until scheduled (D-04): a daemon, a network listener, and several clients. The threats that concern them are listed and kept open.

Assumed, and not defended against: an attacker who already has the rights of the account that runs gefe; a compromised operating system, compiler or processor; and physical access.

## What is protected

| Asset | Lost when |
|---|---|
| Availability of the host | A run takes unbounded time, memory or disk |
| Integrity of a result | What is reported is not what the search found |
| Reproducibility of a run | The same input no longer gives the same result, unnoticed |
| The meaning of "validated" | A candidate carries the word without having passed the gates, or passed them on rows that it was chosen by |
| Integrity of review and audit records | A record is changed, removed or forged without trace |
| Integrity of the receiving system | A rule is applied outside its domain, or outside the approval flow |
| Confidentiality of the user's data | Rows of data leave through artifacts, logs or reports |

## Entry points and what crosses them

| Entry point | Crosses the boundary | Treated as | Checked by |
|---|---|---|---|
| Rust API | Settings; code at every extension point; data in memory | Settings are checked. Code is trusted, and what an evaluator returns is checked by the drivers (D-08, [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)) | The constructors of the core layer; the builders of `gefe` |
| Experiment command `gefe` | Options; a data file; a result file to show or repeat | Options are checked against caps. Files are untrusted | `gefe-cli`; the readers of `gefe-artifact` |
| Governed command `gefe-job` | A job file; a policy file with its digest; a data file; a held-out file; a request to stop; a directory to verify | The job file is of limited trust. The policy is trusted, and named by its digest. Files are untrusted. No code crosses | Admission; the readers; verification |
| Review command `gefe-review`, and later the viewer | A job directory; the digest of the expected policy; the data files; an edited expression; a name, a rationale, conditions; a date | Directories and files are untrusted. The name is recorded as stated | Verification of the job directory and of the review; the bounded reader of expressions; what must hold before a review is opened and before a verdict |
| Receipt: `gefe-check` | A bundle; the digest of the bundle as the receiving side was told it; the expected policy digest; a date | The bundle is untrusted. The three statements are the receiving side's own | Verification; the checks of [ADR-0027](../adr/0027-handoff.md) |
| Evolved candidates | Genotypes and programs made by the search | Untrusted, like input | Checked constructors; the cost known beforehand |
| Output | Text from data and from arguments into terminals and reports | Untrusted text | Escaping in `gefe-report` |
| The surrounding process | The floating-point environment; environment variables | Not relied on | A check at the start of a run and of each worker, as far as safe code can see; no variable reaches a result, also not when a command panics |
| The build | Dependencies | Trusted once admitted | [ADR-0030](../adr/0030-supply-chain.md) |

The trust statement for each boundary is in [ADR-0021](../adr/0021-trust-boundaries.md), together with the governed guarantee and its exclusions.

## Threats and answers

TH-01 to TH-39 are those of the inventory. TH-40 to TH-48 were added in this stage, and TH-49 in stage S4, with the design of CI. The inventory is kept as it was written, with its 39 threats, and points to this page.

### A run that takes too much

| ID | Threat | Answer | Remains |
|---|---|---|---|
| TH-01 | Bloat | Limits on size and depth hold by construction; an operator returns a copy when it finds no valid child; a configuration under which no candidate fits is refused ([ADR-0011](../adr/0011-tree-gp.md), [ADR-0022](../adr/0022-limits.md)) | A search that fills up with candidates at the limit. It is slow, not unbounded |
| TH-02 | An evaluation that does not end | A program has no loop. Its cost is known before it runs, and a program over budget is not evaluated ([ADR-0010](../adr/0010-expression-language.md)) | An evaluator of the user's own (D-08) |
| TH-03 | Job flooding | One job in one process, and no listener (D-04). Each job is bounded by its policy | Whoever can start processes can start many. The operating system limits that, not gefe |
| TH-25 | Stack overflow from recursion over a candidate | Every representation is stored flat, and no operation on a candidate recurses. Readers use explicit stacks. Threads get a stack of a fixed size | A recursion in a dependency. The reader of documents has a limit on nesting |
| TH-26 | Memory exhaustion that a limit per candidate does not prevent | Every collection is bounded by a setting: population, history, archive, records. Admission estimates the total and refuses above the policy's maximum ([ADR-0022](../adr/0022-limits.md)) | The estimate is not a cap. A cap needs the operating system |
| TH-45 | Output that fills the disk, or a write that fails halfway | What a run writes is bounded by its limits, and by what its own reader accepts. A file is created once under its final name, and a manifest is written only after every file is synchronized. A failed write is a system fault ([ADR-0026](../adr/0026-audit-integrity.md)) | A disk that others fill. gefe sets no quota |

### A result that is not what was computed

| ID | Threat | Answer | Remains |
|---|---|---|---|
| TH-04 | A crash or undefined behavior during evaluation | No `unsafe` code. Arguments are validated when a program is built. A value that is not finite makes the candidate invalid ([ADR-0009](../adr/0009-numerics.md), [ADR-0029](../adr/0029-code-policies.md)) | A defect in gefe's own checks |
| TH-23 | An ambient or unsound random generator | A generator of gefe's own, seeded explicitly, with streams by label ([ADR-0006](../adr/0006-random-numbers.md)) | TH-43 |
| TH-24 | A NaN fitness breaks an ordering | A fitness is finite or does not exist. The order is total ([ADR-0007](../adr/0007-fitness-and-ordering.md)) | — |
| TH-29 | A panic in code that a user supplies | It is a system fault and ends the run. It is not turned into a candidate fault. The other workers stop before their next evaluation ([ADR-0008](../adr/0008-faults-and-errors.md), [ADR-0021](../adr/0021-trust-boundaries.md)) | The run is lost. That is intended |
| TH-30 | Determinism lost without notice | Results placed by index; math in software; fixed order of sums; no hash order, clock or environment in a result; one version for all crates. A repeated run is compared by one digest, across threads, builds and platforms. `repeat`, a review and a check on receipt compute only with a release of the version line that made what they are given ([ADR-0017](../adr/0017-artifacts-and-persistence.md), [ADR-0026](../adr/0026-audit-integrity.md), [ADR-0028](../adr/0028-testing-strategy.md), [ADR-0034](../adr/0034-releases-and-distribution.md)) | A platform on which nobody ran the comparison |
| TH-31 | Integer truncation or overflow | Checked operations and checked conversions for every size, count and index that comes from input. Numbers that a result depends on have a width that no platform changes, and are written as text where another reader would round them ([ADR-0029](../adr/0029-code-policies.md)) | A place where the rule was not applied and no lint saw it |
| TH-37 | Simplification or display changes the function | Exact rules only. The canonical form is the one that is evaluated, validated, shown and exported. Text is for reading; the structured form counts, and a reader checks the text against it ([ADR-0010](../adr/0010-expression-language.md)) | An exact rule that is wrong. Each is tested against the raw form |
| TH-43 | A defect in carried code changes results or digests | Each piece is small, without `unsafe`, and tested against a reference that is pinned ([ADR-0018](../adr/0018-dependencies-and-features.md), [ADR-0028](../adr/0028-testing-strategy.md)) | A defect that the reference shares, or an input that no test reached |
| TH-48 | The surrounding process changes what a run computes with: a rounding direction, the treatment of small numbers, a variable that a library reads | A check of the floating-point environment at the start of a run and of each worker. Threads with an explicit stack size, and a panic hook of each command's own, so that no variable reaches a run ([ADR-0029](../adr/0029-code-policies.md)) | A change during a run that is undone before the next check. The variable that the standard library reads while a process ends for lack of memory: it changes what is printed, and no result exists then. And the check itself: Rust assumes the default environment, so a program that changed it is outside what the language defines, and the check is a help against a mistake, not a guarantee |

### A candidate that is called validated and should not be

| ID | Threat | Answer | Remains |
|---|---|---|---|
| TH-06 | Reward hacking | Held-out rows that the search never used; gates on the domain; human review ([ADR-0024](../adr/0024-validation-gates.md), [ADR-0025](../adr/0025-review-model.md)) | Never removed. It is put to the owner as a residual risk |
| TH-07 | A candidate that breaks a domain rule | The gates `range` and `rules`, with examples of each violation | A domain rule that nobody wrote; a violation between two domain points |
| TH-08 | Overfitting and fragile edges | The gates `holdout` and `outliers`, on rows that the request did not choose, and `extrapolation`, on points around the declared domain | Data that does not represent the use |
| TH-13 | An unverified candidate taken for a validated one | "Validated" is derived from the validation record, which is bound to the candidate's identity. Adoption and export are refused without it | A receiving system that does not check (TH-20) |
| TH-15 | A guardrail switched off by a flag, a variable or a default | None exists. Every influence on a job is in a closed list ([Safety Design](safety.md#structural-separation)) | A change to the code that adds one. A test holds the fields of the formats, and such a change needs review |
| TH-16 | A bypass made for an experiment survives into production | The experiment command and the governed command are different crates that do not depend on each other | The same |
| TH-17 | A loose mode reachable from an external route | No external route exists. One that is built starts governed jobs only | Open until a listener is designed (Q-41) |
| TH-18 | An edited formula passes as found by the search | An edit is a new candidate with the origin `edited`, without rank, validated again | — |
| TH-35 | The policy is changed or chosen by whoever submits the job | A policy is taken only together with its digest. The reviewer and the receiver each state the digest they expect, and a result under another policy does not pass them ([ADR-0023](../adr/0023-policy.md)) | An invoker who runs a job under a weak policy. The result shows it, and nobody who states the approved digest accepts it |
| TH-38 | A candidate changes between validation and export | A candidate is its identity. Export reads the validated form from a verified directory and checks the identity again | — |
| TH-40 | A result that no governed job produced passes for one | What a result says about its origin is not evidence. Review and handoff accept a verified job directory only, and the experiment command does not show a file that says `job` ([ADR-0021](../adr/0021-trust-boundaries.md)) | A whole directory made by hand. See TH-14 |
| TH-46 | A status, a summary or an exit status is read as more than it says | Exit status 0 of `gefe-job run` means that a validated candidate exists. Only 0 is success. The commands that report, `status`, `verify` and `show`, print the state of the job in their first line. Summaries name the policy by its digest and the gates with the word "validated", and print the state of a job and the status of its run on two lines ([Execution](execution.md#exit-status)) | A reader who stops at the first line. A script that takes the status of `verify` for that of `run` |
| TH-47 | The request chooses the rows that judge its result: a seed is tried until the measure of error on the held-out rows looks good | In governed execution the held-out rows are those of a file that the policy names. No field of the request reaches them, and the split of the request's own data has a seed apart from the seed of the search ([ADR-0023](../adr/0023-policy.md), [ADR-0024](../adr/0024-validation-gates.md)) | A requester who has seen the held-out file. Many jobs under one policy, of which the best is shown: the records of each job exist, and nothing links them. A reviewer who picks among candidates by what the held-out rows show. And the second bound of `holdout`, which compares with the training set that the request supplies: the bound that no request can move is the first |

### Records, review and handoff

| ID | Threat | Answer | Remains |
|---|---|---|---|
| TH-11 | A result that cannot be traced | A result carries its definition, seed, versions, limits, stop reason, data digest and validation ([ADR-0017](../adr/0017-artifacts-and-persistence.md)) | — |
| TH-12 | Records lost or cut short | A directory without a manifest is not a result, and is not verified. A document that was cut short is refused by its reader, with two exceptions that are named: `status` passes over the last line of a job that is at work or was interrupted, and a review passes over an event that was begun and not completed. A lock on a file of its own tells a job at work from an interrupted one. Such an event is named by the next, and the lock of the review tells it from one that is being written ([ADR-0026](../adr/0026-audit-integrity.md)) | The work of the interrupted job. A job that a signal ends is lost. On a file system where locks do not work, a job at work can read as interrupted, and a review in which two commands record at once can lose its links and has to be opened again |
| TH-14 | Artifacts or records are tampered with | Linked digests and a manifest: a change is found by anyone who kept the digest of the manifest. The check on receipt takes that digest from the receiving side | A rewrite of the whole directory, or a directory made by hand, where nobody kept the digest. Tamper-evident, not tamper-proof |
| TH-19 | A conditional adoption applied without its condition | A bundle has no form of the rule without where it applies and what it gives elsewhere ([ADR-0027](../adr/0027-handoff.md)) | A receiving system that ignores the guard on purpose |
| TH-20 | A validation accepted downstream without a check | `gefe-check`, with the digest of the expected bundle and of the expected policy: the rule is held against the verdict and its validation record, every test vector is evaluated, and the gates that need no data run again | A receiving side that does not run it, or that takes the digest from the bundle at hand. The checks that need data are read, not made again. That a job and a review took place is read as well |
| TH-21 | An action in the viewer changes production | gefe writes to the file system only, and a bundle is the only thing that leaves a review | — |
| TH-33 | Replay or stale reuse of a record or a bundle | A deadline is judged against a given date. A bundle is identified by one digest, which the receiver states to the check and records | A verdict that was given after the bundle left |
| TH-34 | A self-asserted identity; records that can be rewritten | The name is recorded as stated. Authority stays with the receiving system | Everything that authentication would give |
| TH-39 | Dependence on the clock | No decision about a deadline reads the clock, and no result depends on it. Deadlines use a given date; elapsed time uses a clock that cannot go backwards; a timestamp is labeled as what the clock said | A wrong date that someone passes in |
| TH-41 | A file is changed between its check and its use | A file is read once, and the digest is taken from the bytes that are parsed. No code of gefe but the runner writes in a job directory, and a finished directory is verified before every use that relies on it: by `verify`, `show` and `compare`, by a review and by an export. `status` reads without verifying | Whoever has the account's rights and acts while the job runs |
| TH-42 | A late stop request or a second process disturbs a job | A directory is created only if it does not exist. A stop request is a name beside the directory, which the runner never opens. `gefe-job cancel` places one only where a job is at work | A request that still lies under the name of a later job: every request stays until someone removes it. That job does not start, and the refusal names the file |
| TH-44 | The receiving system computes the rule with another math library | Stated in the bundle's documentation. `gefe-expr` can be embedded as it is. The vectors show a difference at the points they hold | The receiver's decision. A branch that flips at a point no vector holds |

### Input and output

| ID | Threat | Answer | Remains |
|---|---|---|---|
| TH-22 | Malicious or malformed input | One strict, bounded reader for each format; unknown content is refused; only regular files are opened ([ADR-0017](../adr/0017-artifacts-and-persistence.md), [ADR-0020](../adr/0020-data-input.md)) | A defect in a reader. Readers are fuzzed |
| TH-27 | A hostile file opened by a command, the viewer or the checker | The same readers. A manifest accepts plain file names only, and verification fails on anything that is not a regular file | The same |
| TH-28 | Injection through text from data | A column that is used has a name that is an identifier. All output passes through `gefe-report`, which escapes for each kind of output. A message about a file does not repeat its content ([ADR-0020](../adr/0020-data-input.md), [ADR-0029](../adr/0029-code-policies.md)) | A new kind of output |
| TH-36 | Data disclosed through artifacts | No row of data in any artifact, record or bundle. Reports of gates name rows by number. Test vectors come from the domain | Text that a person writes into a note, a rationale or a memo is recorded as written, and travels in a bundle. A formula and its measures of error say something about the data by their nature. Domain points and the declared domain say where the data lies |

### Around gefe

| ID | Threat | Answer | Remains |
|---|---|---|---|
| TH-05 | Evaluators that reach the network, files or tools | Built-in evaluation cannot: it interprets a closed set of pure operations. Governed execution takes no code | A user's own evaluator in the Rust API (D-08) |
| TH-09 | Unintended actions of a client or an agent | No listener exists | Open (Q-41) |
| TH-10 | A disconnect or a retry that leaves inconsistent state | No listener exists. A local job is a directory that is complete or interrupted | Open (Q-41) |
| TH-32 | Supply chain | No third-party code in the core layer; two crates at run time; admission by a recorded decision; automated checks; the features of the built tree are checked ([ADR-0030](../adr/0030-supply-chain.md)) | A vulnerability that is not yet known. A build that is not the released one |
| TH-49 | The service that builds and tests gefe reports a failing change as passed: through a changed workflow, an action that it uses, or the machine itself | Each gate is a script in the repository, and a workflow only calls it. A workflow can read the repository and nothing more, holds no secret and publishes nothing. Actions come from the host alone, each pinned to a commit. A change to a workflow or to a script of a gate is reviewed. The release review runs the gates again on the reference platform, on a machine of the project ([ADR-0033](../adr/0033-ci-and-gates.md)) | The host itself. macOS and Windows are checked by the service alone |

## The six gaps of the inventory

The inventory left six threats without an answer. Each has one now.

| ID | Gap | Answer |
|---|---|---|
| TH-29 | What a panic in a user's code does | A system fault. The run ends; nothing is caught and continued |
| TH-31 | Integer truncation and overflow | Checked arithmetic and conversions, with lints as errors |
| TH-33 | Replay of a record or a bundle | A given date for deadlines; one digest to identify a bundle. A later verdict does not reach a bundle that left: a residual risk |
| TH-35 | The policy changed by the requester | A policy is named together with its digest: at the start, in review and on receipt |
| TH-36 | Data disclosed through artifacts | No row of data in any artifact that gefe writes by itself. A note, a rationale or a memo holds what a person wrote |
| TH-39 | Dependence on the clock for deadlines | A date that the caller gives |

## Misuse, by entry point

Concrete cases, and what happens.

| Someone | Does | What happens |
|---|---|---|
| A developer | Calls a core crate directly, with a generation limit of four thousand million | It runs as asked, if the history it would keep fits; otherwise the run is refused and the message names a history step. The Rust API bounds by default, and a developer can widen. This is outside the governed guarantee |
| A developer | Passes an evaluator that returns a not-a-number | The candidate is invalid, and the fault is counted |
| A developer | Passes an evaluator that sometimes panics | The run ends as a system fault |
| A developer | Runs gefe inside a program that has changed the rounding direction | Where the check sees the change, the run ends with a system fault that says why, and gives no result. Such a program is outside what Rust defines, so the check is a help and no promise |
| A user | Gives the experiment command a data file of several gigabytes | Refused, with the cap |
| A user | Names a pipe or a device as the data file | Refused: not a regular file |
| A user | Names a column `rate - 1` | Refused: a name is an identifier |
| A user | Edits a result file to say `job`, and offers it for review | Review refuses a lone result. A result is not a job directory |
| A requester | Asks for more generations than the policy allows | The job is rejected with the list of violations. Nothing is reduced |
| A requester | Starts the job with a policy of their own, and its digest | It runs. The result shows that policy. A reviewer who states the approved digest cannot open it, and a receiver who states it refuses the bundle |
| A requester | Tries seeds until the measure of error on the held-out rows is small | The held-out rows of a job are the policy's. A seed does not move them. Many tries still wear them out: each job has its records, and gefe does not count jobs |
| A requester | Replaces the data file after admission | The job uses what it read. The digest in the job file had to match what was read |
| Someone | Creates the stop request twice, or after the job ended | No effect on that job, and its directory is not touched. `gefe-job cancel` refuses where no job is at work. A request stays until someone removes it, and keeps a later job of that name from starting |
| An operator | Places the stop request during validation | If a read before a candidate sees it: the job ends as `stopped`, by `cancelled`. The candidates that were checked have their records, the others are shown as not validated, and the status of the run stays as the search ended it. If it is set only after the read before the last candidate: nothing changes, and the job ends as it would have |
| An operator | Places the stop request while the search is in its last generation | What follows depends on the read that sees it. Before an evaluation of the batch: the batch is abandoned, the run says `stopped`, `cancelled`, with the generation before, and no candidate is validated. Before the first candidate of validation: the run says what its limit gave it, such as `completed`, the job ends as `stopped`, by `cancelled`, and no candidate is validated. Before a later candidate: the same, and the candidates before it have their records |
| An operator | Places the stop request in the last moments of a job, after the read before its last candidate or less than one interval before it | The request is not seen. The job ends as it would have, with every candidate checked, and its records hold no request. `cancel` said that the request is in place, not that the job has stopped. The file stays, and keeps a later job of that name from starting until someone removes it |
| A supervisor | Ends the process with a signal | No manifest. The directory reads as interrupted, and nothing can be reviewed. The job has to be run again |
| A reviewer | Tries to adopt a candidate with a failed gate | Refused, with the gate |
| A reviewer | Changes a constant in the formula and adopts it | The edit is a new candidate. It has to pass the gates first, on other domain points, and it is shown as edited everywhere |
| Two reviewers | Record a verdict at the same moment | One succeeds. The other finds the lock of the review held, or its number taken, and is told to look at the review again |
| A reviewer | Records after a colleague's command was killed in the middle of an event | The command gets the lock, passes over the file that was cut short, and names it in its own event |
| A reviewer | Opens a second review of the same job, in another directory | It opens. gefe keeps no register of reviews, and each of the two can adopt |
| A reviewer | Picks among five candidates by what the held-out rows show | gefe cannot tell. The sheet says beside those numbers that the rows judge a candidate and are not for choosing |
| A reviewer | Opens the job of a genetic algorithm for review | Refused: review and handoff are for expressions. The job is shown and compared by `gefe-job` |
| A reviewer | Records a verdict while a colleague exports a bundle | The verdict is refused while the export holds the lock of the review, and can be recorded afterwards. It does not reach the bundle that has left (TH-33) |
| Someone | Changes an event or a file after the manifest was written | Verification fails for anyone who uses the directory |
| Someone | Rebuilds the whole directory with new digests | Not detected inside gefe. Detected by whoever kept the old digest of the manifest |
| A receiver | Uses the formula's text and drops the rest | gefe cannot prevent it. The bundle has no document that holds a formula alone |
| A receiver | Checks a bundle after its date to review by | The check fails |
| A receiver | Computes the digest of the bundle at hand, and gives it to the check | The check passes for whatever arrived. The digest is meant to come from the reviewing side, and the documentation of the command says so |
| A receiver | Checks a bundle with a newer gefe | Refused, with both versions named. Nothing is computed |
| Someone | Puts a bundle together by hand, with events that agree | It passes for a receiver who states its digest and its policy. Nothing inside gefe shows that no job ran |
| A script | Treats any exit status of `gefe-job run` but 0 as failure | Correct. Status 0 means that a validated candidate exists; it does not mean that anyone adopted it |
| A script | Takes status 0 of `gefe-job verify` for a job with a validated candidate | Wrong. `verify` says that the directory is whole, also for a rejected or a failed job. Its first line names the state |

## Residual risks

What remains after the design, in one place. The list is as stage S3 wrote it. The owner accepted these risks on 2026-12-15, with decision D-12, as the ledger of [Residual Risks](../project/residual-risks.md) holds each of them: as lasting or for a time, with what keeps it small, when it is looked at again and what would close it. For the first two, [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md) adds checks from the first release, and a process boundary as a milestone of its own.

1. Code that a user supplies can hang, exhaust memory, or break its contract, and gefe cannot stop it (D-08).
2. Memory is bounded by settings and estimated at admission. It is not capped.
3. A candidate that passes every gate can still be wrong for its purpose. Gates check written domain rules and bounds, at a finite number of points.
4. Whoever starts a governed job names its policy. gefe cannot know who has seen the held-out rows, nor how often they were used to choose: among the candidates of a review, or among many jobs. The policy and the rows are visible afterwards; none of this is prevented.
5. Records are tamper-evident. Without a digest kept outside, a consistent rewrite is not found, and a directory or a bundle that someone put together by hand agrees with itself. A reviewer's name is not verified, and gefe keeps no register of jobs or reviews.
6. A receiving system can ignore a guard, skip the check, or compute the rule with another math library.
7. A bundle that has left cannot be recalled by a later verdict.
8. A job that a signal, a crash or a power failure ends is lost, and has to be run again.
9. The reproducibility promise is shown only on the platforms where the comparison ran, and it assumes a process whose floating-point environment nobody changed. gefe looks for a change, and cannot promise to see one.
10. Carried code can hold a defect that its reference does not reveal.
11. Tests do not show the absence of defects ([Testing Strategy](testing.md#the-limits-of-testing)).
