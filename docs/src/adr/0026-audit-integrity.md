# ADR-0026: Records and their integrity

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-29. Settles conflict X-32
- **Requirements:** JOB-07, JOB-09, ART-07, ART-08, REV-01, REV-05, REV-17, REV-22, REV-23, REV-24, REV-25, REV-26, SAF-03
- **Related:** D-04, D-09; [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0018](0018-dependencies-and-features.md), [ADR-0019](0019-entry-points-and-jobs.md), [ADR-0021](0021-trust-boundaries.md), [ADR-0025](0025-review-model.md), [ADR-0027](0027-handoff.md), [ADR-0034](0034-releases-and-distribution.md); [Safety Design](../design/safety.md#records)
- **Supersedes in part:** [ADR-0017](0017-artifacts-and-persistence.md): the form of the records of a review, what the manifest of a job directory names, and what a reader does with a file or a line that was cut short. [ADR-0019](0019-entry-points-and-jobs.md): the files of a job directory, how a stop request is looked for and placed and when it takes effect, which result files `repeat` refuses, which jobs `compare` compares, and what exit status 2 covers
- **Superseded in part by:** [ADR-0034](0034-releases-and-distribution.md): which jobs `gefe-job compare` compares. It compares two jobs of one version line. [ADR-0049](0049-the-validation-record-outside-a-job.md): verifying a job directory and verifying a review have one step more each, which holds the policy that a result and a validation record name against the policy of the first event

## Context

The owner requires an audit trail and append-only audit records (SAF-03, REV-05). SRC-A keeps artifact files with hashes; SRC-B proposes a ledger or a database with signed entries (conflict X-32). No source says who holds a signing key.

A file on a file system that someone can write can be rewritten by them. "Append-only" and "immutable" therefore describe a wish, not a property that a local tool can give ([Threat Inventory](../project/threat-inventory.md), section 6). What a tool can give is detection.

**Verified**, on one Linux machine ([Security and Reliability Review](../design/security-review.md#evidence), checks 1, 6, 8, 9, 10 and 11):

- The standard library creates a directory or a file only if it does not exist, tells a link from a regular file without following it, and offers file locks that end with their holder, all without `unsafe` code and without a crate (check 1). File locks are stable since Rust 1.89 (check 8).
- The library's documentation says of these locks that they may be advisory or mandatory, that their effect on reading and writing through another handle depends on the platform, and that on Windows a file which is opened only for appending cannot be locked (check 9). A lock therefore belongs on a file that nobody has to read.
- A prototype of a job directory, written for this review, behaved as this record says in fourteen cases (check 6). Among them: while a job ran, a second process found the lock held; after the process was killed, it found the lock free and read the job as `interrupted`, and the directory did not verify. A changed byte, an added file, a removed event, a file replaced by a link, and a changed outcome with a rewritten manifest were each found. A directory in which every link was rewritten consistently verified, under another digest of its manifest. The prototype held its lock on the records themselves, on a platform where a lock does not keep a reader out. It also reported a directory without a manifest as one that did not verify, where this record refuses such a directory before any verification.
- The locks as this record has them were tried afterwards, each with two processes. For a job: an exclusive lock of the runner on an empty file of its own, and shared attempts by readers, which fail only while the runner lives and do not mislead each other (check 10). For a review: of two commands that record at the same moment the second finds the lock held and is refused, and after a command was killed in the middle of an event the next one gets the lock and finds the file as it was cut short (check 11).

## Decision

### What is recorded

| Where | Form | Content |
|---|---|---|
| A job directory | `records.jsonl`: one line for each event | Admission with its checks; each change of state; the end of the search with its counts; the validation record of each candidate; a stop request, when it was seen; the terminal state with what ended the job, and for a job with a result the file digest of the result |
| A review directory | One file for each event, numbered | The events of [ADR-0025](0025-review-model.md) |
| A job directory, a bundle | `manifest.json` | Every file of the directory with its file digest, but for the lock file of a job directory. Written last |

[ADR-0017](0017-artifacts-and-persistence.md) named one form, JSON Lines, for the records of a job and of a review. The second row changes that for a review: each of its events is one JSON document in a file of its own, for the reason given under the options below. The third row leaves the lock file out of the manifest. Every point that this record changes in an earlier one is listed under "What this changes in earlier records".

### Links

- Every event names the digest of the one before it. The first event of a job names the digests of the request and of the policy. The first event of a review names the digest of the job's manifest.
- A manifest names every file that holds something. The **digest of the manifest** therefore stands for the whole directory. It is the one value that identifies a job or a bundle, and it is what a review, a bundle and a person refer to.
- A review directory has no manifest, because it can always take a further event. The digest of its last complete event stands for it.

### Write once

- A directory is created only if it does not exist. A file is created under its final name, by a call that fails if the name exists, and is then written and synchronized to the storage device ([ADR-0017](0017-artifacts-and-persistence.md)). gefe renames nothing and replaces nothing.
- `records.jsonl` and the progress file are the only files that are appended to, and only by the one process that runs the job. An event is written as one whole line and synchronized before the job goes on. The progress file is synchronized before the manifest is written.
- Only the runner writes inside a job directory.
- The manifest is written after every other file is synchronized. When it exists, nothing in the directory changes any more: gefe has no code that opens a finished file for writing.
- A review directory grows by whole files. It holds an empty file, `lock`, which the command that opens the review creates first. **Every command that records an event takes an exclusive lock on that file, without waiting, before it reads the review, and keeps it until it ends.** A command that finds the lock held is told that another command is recording, and ends with status 2: of two people who record at the same moment one succeeds, and the other looks at the review again. Each event is then created under the next number, by the same call that fails if the name exists. That call stays the barrier where locks do not work: a command that finds its number taken ends with status 2 as well.
- **An event of a review that was begun and not completed**, because the process ended, stays as a file that is not a valid document. It is not an event. A command that holds the lock knows that no other command is writing, so a file that is not whole was left behind, and is not one in progress. The next event takes the next number, names the complete event before it, and names every file that it passes over, each with its digest: one such file, or several where more than one write failed in a row. A review therefore goes on after a crash, and nothing was replaced or removed. A command that only reads takes no lock. It passes over a last file that is not whole, and says that a command is recording there or was interrupted.

### The stop request

A stop is requested by a file beside the job directory, named as the directory with `.cancel` added ([ADR-0019](0019-entry-points-and-jobs.md)).

- The runner asks only whether the name exists. It follows no link and opens nothing, so the request can be an empty file, and whatever else is put there has the same effect and no other.
- **One mechanism.** One thread of the runner asks at a fixed interval, and sets the stop request in memory when the name exists. The search and the validation read only the request in memory: before each batch, before each evaluation, and before each candidate of validation, the first included. **A request is seen when one of these reads finds it set**, and the job ends from that read. A request is therefore set within the interval, and then seen within the evaluations in progress or the one candidate whose gates are running, or not at all: after the read before the last candidate nothing reads the request, so one that is set later changes nothing, and the job ends as it would have. What the pages of this design say of a request, they say of the read that sees it, not of the moment at which the file was placed. The one exception is the start of a job, which asks for the name itself. The interval is a constant of the runner, and the documentation states it.
- A job does not start while a request for its directory exists: the command ends with status 2, and creates nothing.
- When a read sees the request, the runner records the fact as an event, and the job ends as `stopped` ([ADR-0024](0024-validation-gates.md)). A job that ends without having seen a request records none, also where the file was placed in its last moments. The request file itself is left where it is: gefe removes nothing.
- **`gefe-job cancel` places a request only where a job is at work**: the directory exists, has no manifest, and a runner holds its lock. `cancel` learns that as `status` does: by a shared attempt on the lock without waiting, which it gives up at once. Otherwise it places nothing, says why, and ends with status 2. A request that a person or a program creates by hand is checked by nobody. A mistyped name then keeps a later job of that name from starting, until someone removes the file, and the message of the refused start names it. Every request stays where it is until someone removes it, also one that `cancel` placed. `cancel` says that the request is in place, not that the job has stopped: the job ends at the read that sees the request, or as it would have if it ends first.
- A request that arrives after the job ended has no effect, and cannot disturb the finished directory, because it lies outside it (threat TH-42).
- **The stop request is the way to end a job early and keep what it has.** A supervising program uses it too. A process that is ended by a signal leaves an interrupted job: gefe installs no signal handler in the first design, because that needs platform code or `unsafe` ([Deferred Functionality](../design/deferred.md)).

### Interruption

- **A job directory without a manifest is not a result.** Every command but two refuses it, and says that a job is at work there or was interrupted. `gefe-job status` reads it, and `gefe-job cancel` places a request beside it where a job is at work. It is never continued; a new job needs a new directory (JOB-09).
- **Not a job directory.** A directory that holds neither a manifest nor the lock file was not made by a job. Every command says so, and ends with status 2.
- **At work or interrupted.** A job directory holds an empty file, `lock`, which the runner creates first. The runner takes an exclusive lock on it, with the call that waits, and keeps it for as long as it lives. No code of gefe but a runner holds that lock for longer than an instant, so the wait is short. Nobody reads that file, so the lock stands in nobody's way, whatever a platform makes of a lock. It is not a record: the manifest does not name it, and verification asks only that it is a regular file of no length. `gefe-job status` reads the state of the job from its last whole event, and tries a shared lock without waiting, which it gives up at once. A shared attempt fails only against the exclusive lock of a runner, so two readers at the same moment do not mislead each other. When the attempt fails, a runner is at work. When there is no manifest and the attempt succeeds, the job reads as `interrupted`. `status` does not guess from timestamps, and trying a lock changes nothing in the directory.
- **A line that is cut short** can only be the last line of the records or of the progress file, in a directory without a manifest: a job at work is writing it, or an interrupted one left it. `gefe-job status`, the one command that reads such a directory, passes over a last line that is not whole, and says that it did. After a write that failed, or that could not be synchronized, the runner writes nothing more, and no manifest. A manifest therefore never names a file whose last line is not whole.
- **A document that is cut short** is not valid in its format, and its reader refuses it. The one exception is a file of a review that was begun and not completed, as said above.

### Verification

`gefe-job verify`, and the same function before every review and export, checks a job directory:

1. that the manifest is a valid document of its format, and that the directory holds exactly the files it names and the lock file: no more, no fewer;
2. that every file is a regular file, and that every name is a plain file name;
3. that every file has the digest that the manifest gives, and that the lock file is empty;
4. that every file is a valid document of its format: the request, the policy, the records, the progress file and the result;
5. that the events are numbered without a gap, that each names the digest of the one before, and that the first names the digests of the request and of the policy as the directory holds them;
6. that the last event names a terminal state, and that the directory holds the files of that state;
7. for a job with a result: that the last event names the file digest of the result, and that the validation records in the result are those in the events.

| Terminal state | Files of the directory |
|---|---|
| `rejected` | The lock file, the request, the policy, the records, the manifest |
| `completed`, `stopped` | The same, with the progress file and the result |
| `failed` | As for `rejected`, with the progress file if the search had begun. Never a result |

**A directory verifies in each of these states.** Verification says that a directory is what its job left behind, whatever became of the job, and its output names the state. A review needs more: a job with a result ([ADR-0025](0025-review-model.md)).

**A directory without a manifest is not verified at all.** The command refuses it, says that a job is at work there or was interrupted, and ends with status 2. A manifest says what its directory is, a job directory or a bundle, and a command that is given the other kind refuses in the same way. So does a command that meets a document of a format version which this build does not list: it names the file and the version, and says nothing about the content. Status 4 is kept for a directory that has a manifest and does not agree with it: a step of the list fails. A manifest that is not a valid document is such a case, and so is a file that has the digest which the manifest gives and is not valid in its format (step 4). The steps run in their order, so a file that was changed fails by its digest before its content is read.

A reader computes the digest of the bytes it then parses. It does not open a file a second time. What a document says about itself is checked as well: a stored digest, identity or text that differs from the one computed is refused ([ADR-0017](0017-artifacts-and-persistence.md)).

**A review directory** has no manifest. It verifies when:

1. every file in it is a regular file: the lock file, which is empty, and files whose names are the numbers of events, without a gap;
2. every file is a valid event, or a file that was begun and not completed. Files of the second kind stand at the end of the directory, or the next complete event names each of them with its digest;
3. each complete event names the digest of the complete event before it;
4. the first event names a job by the digest of its manifest and a policy by its digest, and the job directory that is given with the review verifies and has that manifest and that policy.

Every command of `gefe-review` checks this before it does anything else.

**A directory without a first event is not a review.** Every command of `gefe-review` but the one that opens a review refuses it, and ends with status 2. Status 4 is kept for a review that has events and does not verify. A directory whose first event was begun and not completed holds no review: the job is reviewed in another directory.

### Another version of gefe

Reading and computing are held apart.

- **Reading and verifying depend on the versions of the formats.** A reader refuses a format version that it does not list ([ADR-0017](0017-artifacts-and-persistence.md)), and the command ends with status 2. `gefe-job verify`, `status` and `show`, and `gefe show`, need nothing more: they read what any gefe version made.
- **Comparing two jobs needs one gefe version for both.** A definition names the version that made it, and the result digest covers the definition, so the results of two versions never have the same digest. `gefe-job compare` verifies both directories and then compares the two versions: where they differ it refuses, names both, and ends with status 2. Its own version does not matter.
- **Computing again needs the gefe version that made the result, the job or the bundle.** The commands that compute compare that version with their own before they compute anything: `gefe repeat`, with the version in the definition of the result; every command of `gefe-review`, with the version in the definition of the job's result; and `gefe-check`, with the version in the evidence of the bundle. With another version they refuse, name both versions, and end with status 2. A difference that only the version explains would otherwise read as a fault or as tampering. Which versions count as the same for this purpose is fixed with the release rules of stage S4. Until those rules are decided, only the identical version does.
- **A review holds to one version.** It computes at several points: for an edit, for the gates, for the test vectors of an export. All of its commands therefore compare the version, also those that only print or record. A review and a bundle thus have no command that reads them with another version. Their files are documents of stated formats, and stay readable as such.
- **A directory is verified before a version is compared.** Verification needs the formats alone. Where a directory does not verify and another version made it, the command reports the mismatch, with status 4.

### A result file by itself

A result counts as the result of a job only inside a job directory that verifies ([ADR-0017](0017-artifacts-and-persistence.md)). The experiment command therefore shows and repeats a result that says `experiment` or `library`, and none that says `job`: `show` and `repeat` both refuse such a file, with status 2. `repeat` also refuses a definition with a setting above a cap of the command, as it refuses one with a custom part: such a run is repeated by the program that made it. A job is repeated by running it again under its policy, with the same gefe version, and `gefe-job compare` compares the two directories.

### What the links show, and what they do not

| Detected | Not detected |
|---|---|
| A file that was changed, added or removed after the manifest was written, for anyone who knows the digest of the manifest | A directory that was rewritten as a whole, with a new manifest, when nobody kept the old digest |
| An event that was changed, removed or put in another place | The last events of a review that were removed, or a last event that was cut short on purpose, when nobody kept a later digest |
| A result that does not belong to the records beside it; an outcome of a gate that was changed in the result alone | Who wrote a record, and whether the stated name and time are true |

The documentation and every output call the records **tamper-evident**. The words "tamper-proof", "immutable" and, without this qualification, "append-only" are not used for them (REV-25).

### The anchor is outside

Detection needs someone who kept a digest. gefe prints the digest of the manifest at the end of every job and every export, and the digest of the last event after every step of a review, as the value to keep. Where it is kept is the organization's choice: a ticket, a signed commit, a registry, a notarization service.

### No signatures and no ledger in gefe

- **gefe does not sign.** It holds no key, and a key that lies beside the data protects nothing. An organization signs the manifest with the tools and keys it already has. A signature file is kept beside the directory, not inside it. REV-22 is changed accordingly: the objective, a record whose origin can be checked, is met by a digest to sign and by authority that stays outside (REV-26).
- **gefe keeps no ledger across jobs.** There is no database and no file that every job appends to. A job is its directory. REV-24 goes to the backlog.

### What this changes in earlier records

[ADR-0017](0017-artifacts-and-persistence.md), in three points:

- **The form of the records of a review.** That record named JSON Lines for the records of a job and of a review. Each event of a review is a document in a file of its own.
- **What a manifest names.** It said that a manifest names every file of its directory. The manifest of a job directory names every file but the lock.
- **A file that was cut short.** It said that every reader refuses such a file, and that a last line which is cut short marks an interrupted job. Two exceptions are now named: `gefe-job status` passes over the last line of a directory without a manifest, and says that it did; and a review passes over an event that was begun and not completed, and names it in the next. A last line that is not whole belongs to a job at work as well as to an interrupted one, and the lock tells the two apart.

[ADR-0019](0019-entry-points-and-jobs.md), in five points:

- **The files of a job directory.** It also holds a lock file, and what a finished job holds depends on how it ended.
- **The stop request.** That record had the runner look for the file at three kinds of points. One thread looks at a fixed interval, and those points read the request in memory. That record ended a job by a request that arrives during validation: a request takes effect at the read that sees it, or not at all. And it let `cancel` place a request always: `cancel` places one only where a job is at work.
- **What `repeat` refuses.** Also a file that says `job`, a result of another gefe version, and a definition with a setting above a cap of the command.
- **What `compare` compares.** Two jobs of one gefe version.
- **Exit status 2.** The table of that record calls it "refused before anything ran". It covers every case in which a command did not do its work because what it was given does not allow it, also where the command found that out after it had read and verified a directory: a job without a result, a candidate that is not adopted, another gefe version, a second command that records in a review ([Execution](../design/execution.md#exit-status)).

Everything else in the two records stands.

## Options considered

For integrity:

1. **A database or a ledger service (SRC-B).** Central, and can be protected by its operator. It is a service to run and a dependency to admit, and the owner decided against a daemon for now (D-04).
2. **Signed records.** The strongest evidence of origin. It needs keys, their management and their revocation, which no source describes and which a local tool cannot do well.
3. **Linked digests, with the anchor outside.** Chosen. It needs nothing but a hash function, and it says exactly what it gives.

For the events of a review:

1. **One file that is appended to.** One file to read. A crash can leave a line cut short in a record that has to live on, and two writers can interleave.
2. **One file for each event.** Chosen. Every file is written once, and the file system decides between two writers.

For telling a job at work from an interrupted one: a process number in a file can belong to another process later, and a timestamp is a guess. A lock is released by the operating system when its holder ends.

For the file that carries the lock: the records are at hand, and the prototype locked them. Where a platform enforces locks, a lock on the records can keep `status` from reading them, and a file that is opened only for appending cannot be locked there at all. An empty file of its own has neither problem. It is the one file of a job directory that the manifest does not name: a verifier would otherwise have to read a file that a runner may still hold.

For an event of a review that a crash cut short:

1. **Refuse the review from then on.** Nothing to design. One crash ends a review that may hold weeks of notes and verdicts.
2. **Write to a temporary name and rename.** An event would be whole or absent. gefe renames nothing ([ADR-0017](0017-artifacts-and-persistence.md)), and a rename that fails when the name exists is not in the standard library for every platform.
3. **Pass over the file, and say so in the next event.** Chosen. Every file is still written once, and the event that passes over a file binds it by its digest.

For ending a job from outside:

1. **A signal handler.** What supervisors expect. The standard library has none, so it takes a crate with platform code, or `unsafe`.
2. **A file as the request.** Chosen for now. It works the same on every platform and from every tool.

For two commands that record in one review: the call that fails if the name exists lets only one of them take a number. It cannot tell an event that another command is still writing from one that a crash left behind, and a command that passes over the first breaks the links of the review. A lock on a file of the review tells the two apart, by the same means as for a job, and was tried (check 11). Asking the reviewer to state that the earlier command has ended would be a guess with a person's name on it.

## Consequences

- A job is found by its directory and identified by one digest. Organizing directories is left to the user.
- Without an anchor outside, the records detect accidents and careless changes, not a determined rewrite. This is stated wherever integrity is mentioned, and it is put to the owner as a residual risk (D-12).
- The governed command and `gefe-review` need Rust 1.89 or later, for file locks. This is an input to decision D-09.
- A lock is as reliable as the file system under it. Where locks do not work, as on some network file systems, `status` can report `interrupted` for a job that is at work, and `cancel` can then refuse to place a request. In a review, a second command can then pass over an event that another command is still writing. When that event is completed, the review no longer verifies, and every command refuses it with status 4: nothing was replaced, and the job is reviewed again in another directory. `status` and `cancel` use the lock of a job, and the commands that record use the lock of a review. Verification, the commands that only read, and the check on receipt use none.
- For the instant between the creation of a job directory and the taking of the lock, `status` reads a starting job as not a job directory or as `interrupted`, and `cancel` refuses and says why. Asking again gives the true answer.
- The locks were tried on Linux only, on a file system in memory: on the records by the prototype (check 6), and as this record has them by two probes (checks 10 and 11). The milestone that builds the runner, and the one that builds review, each start by trying its lock on every supported platform.
- A result, a job directory, a review or a bundle is computed again only with the gefe version that made it. Whoever keeps records for years keeps the means to build that version. A job directory and a lone result can also be read by a later version that lists their formats. A review and a bundle cannot: none of their commands reads without computing.
- A job that waits for its lock has not started. A program that is not gefe and holds that lock keeps the job waiting: nothing has run, and nothing exists but the directory and the empty file.
- A request that is set after the last read of a job changes nothing. The job ends as `completed`, or as its time limit ended it, and whoever placed the request learns the state from `status`.
- A long job that a supervisor ends by a signal is lost, and has to be run again. The operations guide names the stop request as the way to end a job.

## How it could be misread

- **"Tamper-evident" as "cannot be changed".** The table above is in the user documentation, and `verify` prints "verified against the manifest in this directory" together with the digest to compare with a copy that was kept elsewhere.
- **A verified directory as a true one.** Verification says that the files agree with each other. It says nothing about who made them.
- **The file digest of a result as the result digest.** See [ADR-0017](0017-artifacts-and-persistence.md).
- **`interrupted` as `failed`.** A failed job ended and says why. An interrupted one never ended. `status` uses the two words for the two cases, and `interrupted` is not a state that a job records: it is what a reader concludes.
- **The stop request as a pause.** A stopped job has ended. Running the same request again is a new job in a new directory.
- **A placed request as a stopped job.** `cancel` says that the request is in place, and that the job ends when a read sees it, or as it would have if it ends first. `status` gives the state.

## Open points

- The fields of each event are written with the milestone that builds governed execution, and those of review events with the milestone that builds review.
- A ledger across jobs is revisited when a daemon is scheduled (D-04).
- A signal handler is revisited when a supervisor is designed, by an ADR that admits what it needs.
