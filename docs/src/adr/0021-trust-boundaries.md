# ADR-0021: Trust boundaries and the governed guarantee

- **Status:** Proposed
- **Date:** 2026-12-14
- **Decision owner:** Owner. A security boundary is the owner's to authorize, and the part on code that a user supplies follows decision D-08, which is open
- **Answers:** Q-24. Settles conflict X-13
- **Requirements:** PRN-15, EVL-04, EVL-06, JOB-08, INT-06, SAF-01, SAF-04, SAF-05, SAF-08, SAF-14, SAF-15, SAF-17, SAF-18, SAF-20, SAF-25, SAF-27, SAF-29, REV-26
- **Related:** D-04, D-08, D-12; [ADR-0002](0002-workspace-layout.md), [ADR-0008](0008-faults-and-errors.md), [ADR-0019](0019-entry-points-and-jobs.md), [ADR-0022](0022-limits.md), [ADR-0023](0023-policy.md), [ADR-0024](0024-validation-gates.md), [ADR-0025](0025-review-model.md), [ADR-0026](0026-audit-integrity.md), [ADR-0027](0027-handoff.md), [ADR-0029](0029-code-policies.md), [ADR-0030](0030-supply-chain.md), [ADR-0037](0037-evaluator-checks-and-isolation.md); [Threat Model](../design/threat-model.md)

## Context

SRC-A treats users and their job parameters as of limited trust. SRC-B trusts the user at the command line and the configuration files (conflict X-13). SRC-B also calls a user's fitness code untrusted, and takes it as a closure that runs inside the process (conflict X-12, which is decision D-08).

The [Threat Inventory](../project/threat-inventory.md) found six boundaries that no source draws: files that are read back, text that goes from data into output, the library boundary, the build, the reviewer, and the receiving system.

The owner asks for attention to evaluator isolation and to misuse of external interfaces, and requires that governed execution has no switch that relaxes a guardrail.

**Verified.** A process cannot stop one of its own threads. In an experiment with the standard library's scoped threads, a worker that panicked did not stop the others: they evaluated the remaining 199,999 of 200,000 items before the panic reached the caller ([Security and Reliability Review](../design/security-review.md#evidence), check 2).

## Decision

### Trust is stated for each boundary

| Boundary | Who or what is on the other side | Trust | What gefe does at the boundary |
|---|---|---|---|
| The Rust API | A developer's own program | Trusted. gefe guards against mistakes, not against intent | Checks every setting. Starts every search bounded. Checks what an evaluator returns |
| Code that a user supplies, at every extension point of the Rust API | The same developer | Trusted, and it runs inside the process (D-08, as proposed) | Checks what an evaluator returns, asks it twice for a sample of candidates, and checks the answers that the caller states ([ADR-0037](0037-evaluator-checks-and-isolation.md)). Cannot limit the time or the memory it takes, until evaluation in a worker process exists |
| The experiment command | A person at a terminal, with the rights of their account | The person is trusted. What they pass in is data | Caps that are compiled in. Strict readers for every file |
| Governed execution: the requester | Whoever writes the job file | Of limited trust | Admission against the policy. Nothing in a job file can widen a limit, or change a gate or the rows that a gate uses |
| Governed execution: the policy | Whoever writes the policy file | Trusted. gefe cannot know who that was | Takes a policy only together with its digest: when a job is started, when a review is opened, and when a bundle is checked on receipt |
| Governed execution: the invoker | Whoever starts the process and names the files | Trusted to name the policy that the organization approved | Takes no option that loosens anything. Records which policy was named |
| Evolved candidates | The search | Untrusted, like unverified input | Built only through checked constructors. Evaluated within a budget that is known beforehand |
| Any file that is read | Its last writer, who is unknown | Untrusted, also when gefe wrote it | Bounded, strict readers. Digests are checked before content is used |
| Text from data in output | Whoever named a column or wrote a note | Untrusted | Escaped for each kind of output, in one crate |
| The reviewer | A person who states a name | The name is recorded as stated, never verified | Authority stays with the receiving system |
| The receiving system | Another organization's software | Outside gefe | A bundle that cannot be read without its guard, and a check on receipt that takes what the receiving side expects: the digest of the bundle, the digest of the policy, and the date |
| The build | Dependencies, with their build scripts | Trusted once admitted | Admission by a recorded decision, and automated checks ([ADR-0030](0030-supply-chain.md)) |
| The account and the file system | The operating system | Trusted | Nothing. Whoever can write a directory can rewrite it |
| The process around a library call | A host program, and the other libraries in it | Trusted. It can change what gefe computes with | A run checks the floating-point environment at its start and in each worker, as far as safe code can see it ([ADR-0029](0029-code-policies.md)) |
| The clock | The operating system | Not trusted for any result | Used for time limits and for timestamps that are labeled as such. Never part of a compared value |

This settles X-13: both sources are right, at different boundaries. SAF-15 is changed accordingly. The person at the experiment command is trusted, and the requester of a governed job is not.

### Governed execution takes no code

Governed execution runs gefe's own code only.

- The command `gefe-job` loads no plug-in, no script and no library at run time.
- The library `gefe-job` has no function that takes an evaluator, an operator, a mapping, a selection, a collector, an observer or a gate of the caller's own. Its inputs are documents and files.
- A problem is given by data and by declarations: a data file, a closed set of operations, a declared domain, domain rules that gates check, or the name of a bundled problem.

For governed execution, the question of isolating an evaluator therefore does not arise: there is no foreign evaluator. Evaluation is bounded by construction ([ADR-0010](0010-expression-language.md), [ADR-0022](0022-limits.md)).

A search with code of the user's own runs through the Rust API, and its result says `library`. It cannot be a governed job in the first design. Offering that needs evaluation in a worker process, which [ADR-0037](0037-evaluator-checks-and-isolation.md) proposes as a milestone of its own, because none of the guarantees below can be given for code that gefe cannot bound.

### Code that a user supplies

This part follows D-08. It is written for the option that is proposed there since the owner's review of 2026-12-15: such code is trusted, gefe guards against the mistakes in it that it can see, and isolation in a worker process is a milestone of its own ([ADR-0037](0037-evaluator-checks-and-isolation.md)).

Code that a user supplies is trusted. It runs in the process, with the rights of the process. These are all the places where it can enter:

| Extension point | What the code does | What gefe checks |
|---|---|---|
| `Init`, `Crossover`, `Mutate`, `Vary` | Makes genotypes | For a genotype type of gefe's own: that the genotype lies in its search space or within its limits. One that does not is not evaluated ([ADR-0013](0013-ga-genotypes-and-operators.md)) |
| `Mapping` | Turns a genotype into a phenotype | Nothing beyond the type: it returns a phenotype or a fault |
| `Evaluate` | Gives a fitness | The number of values, and that each is finite. Its objectives are compared with those of the search. In the drivers of the library: a sample of candidates is evaluated twice, and the answers that the caller states are checked before the run ([ADR-0037](0037-evaluator-checks-and-isolation.md)) |
| `Select` | Chooses a parent | Nothing is needed: it can only return a rank of the population it was given ([ADR-0005](0005-engine-control.md)) |
| `Collect` | Sees every evaluated individual | Nothing. It returns nothing to the search |
| An observer | Sees every report | Nothing. It returns nothing to the search |
| A `Gate` of the user's own | Checks a candidate after the search | Nothing. Its outcome is recorded under the name that the caller gave it |
| A `Search` of the user's own | Carries out the whole protocol | The driver checks every call against the protocol |
| A genotype type of the user's own | Is data that gefe moves | Nothing |

What gefe can and cannot do about such code:

| gefe checks | gefe cannot check or prevent |
|---|---|
| The number of values an evaluator returns, and that each is finite | That the values are right, beyond the answers that the caller stated as known |
| That an evaluator gives the same values when a candidate of the sample is evaluated a second time | That it gives the same answer every time, for the candidates outside the sample |
| That a genotype of gefe's own types is valid | How much memory it uses |
| The metrics of the reported candidates, by computing them again | That the code is free of side effects |
| Whether a repeated run gives the same result digest | That it returns at all, or within any time |

What a run promises therefore depends on what it is made of:

| Property | A run of gefe's parts only | A run with a part of the user's own |
|---|---|---|
| Every evaluation ends | Yes, by construction | If the part returns |
| The cost of an evaluation is known before it runs | Yes | No |
| Memory is bounded by counts and sizes | Yes, for gefe's own data | Not what the part takes |
| The search touches no file and no network | Yes | The part can do what the process can |
| The same definition gives the same result digest | Yes | If the part is deterministic |
| A time limit and a stop request are honored | To within the evaluations in progress | If every call returns |

A result shows which kind it is: a part of the caller's own is recorded as `custom` in the definition ([ADR-0017](0017-artifacts-and-persistence.md)).

- A panic in such code ends the run as a system fault ([ADR-0008](0008-faults-and-errors.md)). When one worker panics, the others stop before their next evaluation ([ADR-0015](0015-parallel-evaluation.md)).
- The time limit of a run holds only if every evaluation returns. A run whose evaluator never returns cannot be stopped from inside the process, and has to be ended from outside. Evaluation in a worker process ends that ([ADR-0037](0037-evaluator-checks-and-isolation.md)).
- The contract for such code is documented with the traits: pure, deterministic, and bounded in time and memory.

EVL-06 and JOB-08, isolation in a separate process, are open with D-08. As proposed, they get a milestone of their own ([ADR-0037](0037-evaluator-checks-and-isolation.md)). The job model does not change for it: a job is described completely by its directory, so a supervising process can start the runner as a child under operating-system limits.

### The governed guarantee

The guarantee is about one thing: a job directory that `gefe-job` wrote, that passes verification, and that holds a result, so that its state is `completed` or `stopped` ([ADR-0026](0026-audit-integrity.md)). A directory that verifies in the state `rejected` or `failed` says that the job ended so, and why, and nothing more. For a directory with a result:

1. **Limits.** The search ran within the limits of the policy whose digest is recorded. No option, file, environment variable or build setting of `gefe-job` could have widened them.
2. **Gates.** Every gate of the policy ran on every candidate that has a validation record, on exactly the candidate that is recorded, and the outcome of each gate is recorded. A candidate is called validated only when each of these gates passed. A candidate without a record is not validated.
3. **Held-out rows.** The rows on which the gates `holdout` and `outliers` judged a candidate are those of the file whose digest the policy names. The request did not choose them. Of what a request holds, only its training set reaches a bound, in the comparison that `holdout` makes with it ([ADR-0024](0024-validation-gates.md)).
4. **No foreign code.** Nothing but gefe's own code took part in the search and in the validation.
5. **Repeatable.** The result can be computed again from its definition, by the gefe version that made it, and compared by its result digest.
6. **No silent failure.** A job that was stopped, that failed or that was interrupted cannot be read as one that completed.

The guarantee does **not** say:

- that the policy was the right one, or was written by the right person;
- that a validated candidate is fit for its purpose. A gate checks the domain rules and the bounds that someone wrote down, on the rows and points it was given;
- that the requester had never seen the held-out rows. gefe knows which rows a gate used, not who has looked at them;
- that the held-out rows judged this candidate freshly. Whoever ran many jobs and kept one, or picked a candidate among several by what these rows show, has chosen on them. gefe records each job and each review, and counts neither;
- that the directory comes from where it is said to come from. A directory that verifies agrees with itself. Running the job again with the same gefe version and comparing the result digests shows that the result follows from the request;
- anything about a program that calls the libraries directly;
- that nobody rewrote the directory as a whole. Records are tamper-evident. They are not tamper-proof without an anchor outside gefe;
- that a reviewer is who the record says;
- that the program which ran is the one that was released. That is a matter of how a build is obtained ([ADR-0030](0030-supply-chain.md)).

These exclusions are printed with the guarantee wherever the documentation states it.

### Experiments and governed execution stay apart

- The experiment command is a crate without a library target, and it does not depend on `gefe-job` ([ADR-0002](0002-workspace-layout.md)). It cannot write a job directory, a record or a bundle (SAF-08).
- A result says how it was produced. That statement alone is not evidence: review and handoff accept a candidate only from a verified job directory, never from a result file by itself ([ADR-0025](0025-review-model.md)).
- No external route exists. When one is built, it starts governed jobs and nothing else (INT-06, D-04).

### The order of the work

PRN-15 orders safety work: first "won't break, won't hang", then "won't pass bad solutions", then "safe to operate from outside". The boundaries above are built in that order: candidates, files and limits with the first representations; gates and review next; and an external route last, if the owner schedules one.

## Options considered

For the statement of trust:

1. **One statement for all entry points: the user is trusted (SRC-B).** Simple. It leaves a governed job without a requester to bound.
2. **Everyone is untrusted (SRC-A).** Nothing is assumed. A person at their own terminal can already do what their account can, so checks against them protect nothing and cost clarity.
3. **Trust for each boundary.** Chosen.

For code in governed execution:

1. **Plug-ins or scripts in the command.** Flexible. The command would execute code that nobody can bound.
2. **Code through the library `gefe-job`, with a second kind of result that says so.** A governed job with a fitness function of the user's own becomes possible. It would carry the word "job" while its limits, its repeatability and its records all depend on code that gefe cannot hold to anything. Two kinds of governed result, of which one promises little, invite the misreading that this record exists to prevent.
3. **Data and declarations only.** Chosen. The guarantee is then one statement for everything that is called a job.

For the scope of the guarantee:

1. **Anything that uses gefe.** Not achievable: a caller of a library can do anything.
2. **Verified job directories.** Chosen. It is something a tool can check.

## Consequences

- Governed execution covers the problems that can be declared. In the first design these are symbolic regression on a data file, and the bundled problems.
- Review and handoff cover expressions. A governed job on a bundled problem of a genetic algorithm ends with a directory that verifies, and with no review and no bundle ([ADR-0025](0025-review-model.md)).
- **A genetic algorithm with a fitness function of the user's own is not available as a governed job.** It runs through the Rust API, bounded by the caller. This is the main cost of the decision, and it lasts until evaluation in a worker process is built ([ADR-0037](0037-evaluator-checks-and-isolation.md)).
- A user's evaluator that hangs takes the run with it, until evaluation in a worker process is built. The documentation says so on the first page about an evaluator, and the risk is put to the owner (D-12).
- Whoever controls the invocation names the policy. The digest makes the choice visible to everyone who reviews or receives the result, and they state the digest that they expect. Nothing prevents a job under a weak policy from being run.

## How it could be misread

- **"Governed" as "safe to adopt".** The guarantee is about limits, gates and records. Its exclusions are printed with it, and a bundle carries the words "decision aid" in its summary ([ADR-0027](0027-handoff.md)).
- **"Trusted" as "checked".** Trusted means that gefe relies on it and cannot check it. The table uses the word in that sense only, and the glossary defines it.
- **The experiment command as the unsafe one.** Its caps are fixed, and lie below the most that a policy can allow. See [ADR-0019](0019-entry-points-and-jobs.md).
- **A result that says `job` as proof of governance.** Proof is a verified job directory. Tools that review or hand over refuse a lone result file.
- **A verified directory as a successful job.** A rejected or failed job leaves a directory that verifies too. `verify` names the state in its first line, and only a directory with a result carries the guarantee.
- **"No foreign code" as a statement about the Rust API.** It holds for governed execution. A program that uses the library `gefe` supplies code at every extension point of the table above.

## Open points

- D-08 decides the part on code that a user supplies, together with [ADR-0037](0037-evaluator-checks-and-isolation.md). When evaluation in a worker process is designed (question Q-45), a new record says what a governed job with an evaluator of the user's own promises.
- Trust for remote clients is designed when a listener is scheduled (Q-41). INT-02, INT-04 and INT-05 wait for it.
