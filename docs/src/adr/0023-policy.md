# ADR-0023: Policy and admission

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-26. Settles conflict X-17
- **Requirements:** JOB-03, JOB-04, JOB-05, JOB-06, JOB-10, JOB-11, GRD-07, GRD-08, SAF-02, SAF-09, SAF-10, INT-03
- **Related:** [ADR-0019](0019-entry-points-and-jobs.md), [ADR-0021](0021-trust-boundaries.md), [ADR-0022](0022-limits.md), [ADR-0024](0024-validation-gates.md), [ADR-0026](0026-audit-integrity.md); [Safety Design](../design/safety.md#policy-and-admission)
- **Supersedes in part:** [ADR-0019](0019-entry-points-and-jobs.md): the inputs of a job, what gefe can say about who wrote a policy, and from when a job can fail

## Context

SRC-A says in one place that a request beyond the policy is "rejected or clamped", and in another that it is "clamped" (conflict X-17). The owner requires that governed execution has no field that disables validation or guardrails, and that limits can only be tightened (JOB-05).

The [Threat Inventory](../project/threat-inventory.md) adds what no source names: limits that only tighten mean nothing if the policy file is as writable as the job request (TH-35).

The second review of the architecture added two cases ([Security and Reliability Review](../design/security-review.md#the-second-review)). A requester who starts a job with a policy of their own gets a result that reads as governed. And a requester who chooses the seed of a split, after many trials, chooses the rows on which the result is then checked.

## Decision

### Two documents, two authors

| | Job file | Policy file |
|---|---|---|
| Written by | The requester | Someone the organization charges with it |
| Says | What to search: the problem with its target and inputs, the data by its digest, the seed and the split seed, every setting of the search, the limits it asks for, the number of threads | What is allowed and what is required: the maxima of rule 4; the permitted representations and operations; the inputs with the interval of each, which is the declared domain; the gates with their parameters, among them the range of the output and the domain rules; the held-out rows, by the digest of their file |
| Can widen a limit | No | It sets them |
| Can remove or weaken a gate | No. It has no field about gates, about the domain or about held-out rows | It sets them |

Both are JSON documents, read by the strict reader ([ADR-0017](0017-artifacts-and-persistence.md)).

**Everything a gate uses comes from the policy**, except the candidate and the data of the run: the declared domain, the range, the domain rules, the held-out rows and the bounds. A request reaches validation in two ways, and in no other. Its search finds the candidates. And three gates read its data. `defined` and `range` read its rows beside the policy's, which can add a failure and never remove one. The second bound of `holdout` compares with the measure of error on its training set, so a request can move what that bound allows. The first bound of `holdout` depends on nothing that a request holds: a policy that needs a bound which no request can move has it there ([ADR-0024](0024-validation-gates.md)).

### Rules

1. **A request beyond the policy is rejected. Nothing is reduced.** A job that was quietly made smaller is not the job that was asked for, and its requester would be misled about what ran.
2. **A rejection lists every violation**, each with the field, the value asked for and the maximum. It does not stop at the first.
3. **A job file has no defaults.** Every field is required: every setting of the search, every limit, and the number of threads. A stop rule that a job does not use, such as a target or a stagnation limit, is stated as not used, in so many words. A field that is left out is an error. What ran can then be read from the request alone, and a default that changes between versions cannot change a job. `gefe-job` drafts a complete job file from an experiment's result ([ADR-0019](0019-entry-points-and-jobs.md)).
4. **A policy has no "unlimited".** It gives a maximum for every limit on a candidate and on a run, for the time limit, for the threads, for the estimate of memory and for the cost of validation ([ADR-0022](0022-limits.md)). Every maximum is required, and is a number within the ceilings of the implementation. A policy that leaves one out is refused. A job always has a generation limit and a time limit. The evaluations that a request can make, by its own limit or by its generations and its batch, are held against the policy's maximum. A target and a stagnation limit only end a search sooner, so a policy has no maximum for them.
5. **A policy names its gates with their versions and parameters** ([ADR-0024](0024-validation-gates.md)). A policy that names a gate or a version that this build does not know, or a gate that does not apply to the problem, is refused. The gates that are built in run whether a policy names them or not.
6. **A policy for a problem with data names the held-out rows**, by the digest of their file, and sets the gate that measures error on them. The rows that decide whether a candidate is validated are therefore named by the policy, and not by the request. That the two are written by different people is what the design is made for, and gefe cannot check it.
7. **The problem of a job is the problem of its policy.** The target and the inputs that a job file names are those of the policy, with the same names in the same order. Admission compares them.
8. **Documents hold digests, not paths.** A job file names its data by digest, and a policy names its held-out rows by digest. Where the files are is said on the command line. Each file is read once, its digest is compared, and what was read is used from then on, so a file that changes afterwards changes nothing (threat TH-41). No path reaches an artifact ([ADR-0017](0017-artifacts-and-persistence.md)).
9. **Admission checks everything that can be known before the run**, so that a job does not fail late for a reason that was visible at the start: the request against each maximum, the estimates of memory and of validation cost, that every row of both files lies within the declared domain, and that each gate has what it needs.
10. **Nothing outside the two documents changes a job.** `gefe-job` has no option that touches a limit or a gate, and its code reads no environment variable ([ADR-0029](0029-code-policies.md)). Its arguments name the documents, the digest of the policy, the data files and the directory, and every one of them is required when the problem needs it.

### A policy is always named together with its digest

gefe cannot know who wrote a file. It can make sure that whoever names a policy says which one they mean.

- **The digest of a policy is the SHA-256 of the bytes of its file.** Any standard tool computes it. An organization can therefore publish the digest of an approved policy without gefe, in the place where it keeps such approvals.
- **When a job is started or previewed**, the digest is a required argument beside the file. If the file has another digest, nothing runs. A script or a pipeline of the organization holds the digest, where a requester cannot change it. A person who starts a job by hand copies it from where the organization published it.
- **When a review is opened**, the reviewer states the digest of the policy they expect. A job that ran under another policy is not opened ([ADR-0025](0025-review-model.md)).
- **When a bundle is checked on receipt**, the receiving side states the digest ([ADR-0027](0027-handoff.md)).
- **In every summary** of a governed result, the digest of the policy is printed in full. The name that a policy gives itself stands beside it, labeled as that: it is text that the author chose, and it identifies nothing.
- **In the records**: the digest is in the first event of a job, in the result and in the manifest, and the job directory keeps the policy as it was read.

There is no form of any of these commands without the digest. A change to a policy is a new file with a new digest, and no change "in place" is possible that a record would not show.

### What this changes in an earlier record

[ADR-0019](0019-entry-points-and-jobs.md) gave a job three inputs: a job file, a policy file and a directory. A job now also takes the digest of its policy and the data files that the two documents name, each as a required argument (rules 8 and 10, and the section above). That record also said that a policy is written by someone other than the requester. The design is made for two authors, and gefe cannot check that there were two: it checks that everyone who relies on a result names the same policy. And the diagram of that record let a job fail only after it was admitted. The job directory is created before the request is checked (step 2 below), so a system fault ends a job as `failed` from the moment its directory exists. Everything else in that record stands.

### Admission

1. **The inputs are read**: the two documents, and the data files that the problem needs. If one of them cannot be read, is not a valid document of its format, or does not have the digest that was stated for it, the command ends with exit status 2. So it does when the directory exists already, and when a stop request for it exists ([ADR-0026](0026-audit-integrity.md)). No job exists yet, and nothing is created.
2. **The job directory is created.** It must not exist. From here on, every outcome is recorded, and ends with a manifest. The one exception is a write that fails: the runner then writes nothing more, and the directory, without a manifest, reads as interrupted ([ADR-0026](0026-audit-integrity.md)).
3. **The request is checked against the policy**, the estimates are computed, and the needs of the gates are checked.
4. **The outcome is a state.** If anything failed, the state is `rejected`, the records hold every reason, and the exit status is 2. Otherwise the state is `admitted`.

`gefe-job preview` performs steps 1 and 3 without creating a directory, and prints the result.

### Changes to the two formats

A field of the job format or the policy format is added, changed or removed only through an ADR. A test holds the list of fields of both formats against a reviewed list, so that a new field cannot arrive unnoticed ([ADR-0029](0029-code-policies.md)).

## Options considered

For a request beyond the policy:

1. **Reduce it to the maximum.** The job runs. The requester gets something other than what they asked for.
2. **Reject it.** Chosen.

For defaults in a job file: defaults make a job file short. They also hide what ran, and tie its meaning to a version. A command that drafts the file gives the shortness without the hiding.

For protecting the policy:

1. **A fixed location that only an administrator can write.** Familiar. It makes gefe depend on the layout and the permissions of one kind of system, and still proves nothing afterwards.
2. **A signed policy.** Strong, if someone manages keys. gefe has no keys ([ADR-0026](0026-audit-integrity.md)).
3. **A minimum compiled into gefe: maxima that no policy can exceed, and gates that no policy can leave out.** Chosen as far as it means something: the ceilings of [ADR-0022](0022-limits.md), the built-in gates, and the held-out rows. A minimum cannot make a policy strict, because a bound can be set so wide that it never fails.
4. **A digest that is recorded and shown, and that can be given when a job is started.** Close to what is chosen. An argument that can be left out has a second, weaker way of running, and that way would be the common one.
5. **A digest that has to be stated wherever a policy is named.** Chosen. Whoever relies on a result says which policy they rely on, and a result under another policy does not pass them.

For the held-out rows:

1. **A part of the request's own data, chosen by a seed in the request.** Nothing more to provide. Whoever chooses the seed, after trials, chooses the rows that judge the result.
2. **Rows that the policy names.** Chosen. Trials cannot move them. They can still wear them out, as the consequences say.

For the declared domain: in the job file it would be a field of the request that changes what the gates check. In the policy it is part of what an acceptable rule is, with the range and the domain rules that refer to it.

For gates in a job file: letting a requester add gates only tightens. It also gives two places where gates come from. The first design has one. A stricter set of gates is a new policy.

## Consequences

- A policy belongs to a problem: it names the inputs, their intervals and the held-out rows. An organization writes one for each problem, and a sample policy with its explanation ships with the command.
- Whoever writes a policy for a problem with data has to hold rows that the requesters do not use for their searches. gefe cannot tell whether they do.
- **Held-out rows judge freshly only as long as nobody chooses by them.** Many jobs under one policy, of which the one that passed is passed on, are a choice on those rows. So is a reviewer's pick among the candidates of a front by what these rows show. gefe records each job and each review, links none of them, and counts nothing. An organization that needs more keeps rows that no policy names.
- The design is made for a policy that someone other than the requester wrote. gefe cannot check who wrote a file. It checks that everyone who relies on a result names the same policy.
- A job file is long. People draft it with the command and edit it.
- Starting a job needs the digest of the policy. This is one more argument, and it is the point of the rule.
- A job fails at admission for anything that could be known then. Failing late is left for what only the run can show.
- Whoever can start `gefe-job` with a policy of their own choice gets a job under that policy. A reviewer or a receiving system that states the approved digest does not accept its result.

## How it could be misread

- **"Admitted" as "approved".** Admission says that the request is within the policy. The state has its own word, and the glossary defines it.
- **A policy as a configuration file with defaults.** It has none. Its documentation calls every entry a maximum or a requirement.
- **The digest argument as a formality.** It is the statement of which policy is meant. The first lines of every output repeat the digest.
- **The name of a policy as its identity.** Two policies can carry one name. Every output prints the digest in full, and labels the name as what the file says about itself.
- **"No defaults" as "everything is used".** A job can leave a stop rule unused. It says so in its file, where a reader sees it.
- **A rejected job as an error of the tool.** The exit status is 2, not 1, and the message lists the fields to change.
- **A held-out file as proof that nobody looked at it.** gefe knows which rows a gate used. Who has seen them is the organization's matter, and the guarantee says so ([ADR-0021](0021-trust-boundaries.md)).

## Open points

- The field lists of the two formats are written with the milestone that builds governed execution, as reference documentation with sample files.
- Whether a job may add gates is revisited when users ask for it.
