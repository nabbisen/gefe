# Security and Reliability Review

*Stage S3, security and quality foundations. Status: a review of the architecture of stage S2, done on 2026-12-14. It is a review of a design. gefe has no code yet, so nothing on this page is a test of gefe.*

The owner asked for a detailed review of security and reliability, with attention to eight topics: evaluator isolation, runaway computation, memory and execution limits, unsafe arithmetic, concurrency, cancellation, reproducibility, and misuse of external interfaces. This page reports how the review was done, what it found, what was decided, and what it could not show.

Each statement is marked by its kind. **Verified** means that a check was run and its output read. **Decided** names the ADR. **Assessment** is the architect's judgment. **Open** needs the owner.

## In brief

1. **The core of the architecture holds.** Evaluation is bounded by construction, a fitness is finite or absent, results do not depend on threads, and candidates are data that gefe's own interpreter runs. The review found defects at the edges of these rules, and no reason to change the rules.
2. **The run and review layers needed the most work.** Stage S2 had left trust, limits, policy, gates, review, records and handoff to this stage. They are now decided in [ADR-0021](../adr/0021-trust-boundaries.md) to [ADR-0027](../adr/0027-handoff.md).
3. **44 findings**, of which 12 are rated high. Every one is answered: by a decision of this stage, or by a correction to a record of stage S2. All twelve of the high findings came from the second review.
4. **A third reader then read the pages of this stage against each other**, and reported 18 further findings, two of them blockers: a rejected or failed job could never verify, and two pages gave different outcomes for one stop request. All 18 are answered in the records of this stage. A fourth reader read those answers, and reported 30 more, four of them blockers; they are answered as well. A fifth reader read those answers in turn, and reported 33 points, three of them blockers. They are answered too, and those last answers were read by nobody but their author. See "The consistency review".
5. **Eleven residual risks remain** that no design removes. They are put to the owner in decision D-12.
6. **One decision of this stage is the owner's:** the trust boundaries of [ADR-0021](../adr/0021-trust-boundaries.md), together with D-08. Its main cost is that a genetic algorithm with a fitness function of the user's own cannot be a governed job in the first design.
7. **Recommendation: go** to stage S4, the implementation plan, with three conditions that the plan has to carry. No implementation is authorized by this.

## Method

| Step | What was done |
|---|---|
| By flow | Every entry point of the architecture was followed from its input to its output: what crosses, how it is checked, and what happens when the check fails. The result is the [Threat Model](threat-model.md) |
| By topic | The owner's eight topics were taken one at a time against the pages of stage S2. The result is the section "Findings by topic" below |
| Second reader | A second reviewer, who took no part in the design and was given only the pages and the owner's topics, audited the same material. The findings are in the same section, and the reviewer's own conclusion is in "The second review" |
| Third reader | When the pages of this stage were written, a third reviewer, who had taken part neither in the design nor in the second review, read them against each other and against the pages of stage S2: for contradictions, for cases without an outcome, and for words with two meanings. The findings are in "The consistency review" |
| Fourth and fifth reader | Each set of answers was itself read. A fourth reviewer read the pages as they stood after the answers to the third, and a fifth read the answers to the fourth. Neither had taken part in what came before, and neither changed anything. The findings are in "The consistency review" |
| By experiment | Where a claim could be checked with the tools at hand, it was. The results are in the section "Evidence" |
| By lens | The design was rated from four sides: functional, business, operational, security |

## Evidence

Every check ran on one machine: x86-64 Linux, Rust 1.100.1 stable. The interpreter and the mutation tool are named with their versions. Nothing was sent to a network. The probes are throwaway programs. They are not part of gefe, and they are not in the repository.

| # | Question | How | Result |
|---:|---|---|---|
| 1 | Can the standard library alone give what job directories need: creation that fails if the thing exists, a way to tell a link from a file, and a lock that ends with its holder? | A program of 70 lines, without `unsafe` and without a crate | Yes. A second `create_dir`, and a second file creation with `create_new`, each gave `AlreadyExists`. While one handle held an exclusive lock, a second handle's attempt gave `WouldBlock`; after the first was dropped, the second got the lock. `symlink_metadata` reported a link as a link |
| 2 | When one worker of a scope panics, do the others stop? | Eight scoped threads over 200,000 items, one of which panics on the first item; once as the standard library provides it, once with a guard that sets a shared flag when a worker unwinds | No, unless told. Without the guard the other workers evaluated the remaining 199,999 items before the panic reached the caller. With the guard they evaluated between 10 and 345 items, in seven runs |
| 3 | Do the lints and the lists of forbidden calls that the code policies name exist, and does each catch its case? | A crate with one case for each of sixteen lints and for the ban on `unsafe`; two crates with lists of forbidden methods and macros, fourteen forbidden calls in all; `clippy` 0.1.100, with the lints as errors | Yes. Seventeen cases, each reported: `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, `unimplemented!`, indexing, unchecked arithmetic, four kinds of lossy cast, `==` on floats, a loop over a hash map, printing to either stream, and an `unsafe` block. The fourteen forbidden calls were each reported: a fused multiply-add, two math functions of the platform, a read of the environment, a read of each clock, the minimum and the maximum of two floats, both ways of starting a thread without a stack size, a rename, a creation that truncates, and the two printing macros that end a line. The allowed forms beside them were not reported. One lint, `suboptimal_flops`, is off unless it is enabled; when it is on, it **recommends** fused multiply-add for `a * b + c` |
| 4 | Do the generator, the sampling routines, arithmetic in a fixed order, a canonical encoding and a checked cost give the same values on a 32-bit and on a big-endian target? | A probe crate of 250 lines that prints nine lines of digests and values; run natively, and under Miri 0.1.0 (nightly of 2026-12-12) for `s390x-unknown-linux-gnu` and `i686-unknown-linux-gnu` | Yes. The three outputs are identical, byte for byte. Each interpreted run took 12 seconds |
| 5 | What does mutation testing show about a test that looks thorough? | `cargo-mutants` 27.1.0 on the generator of the probe, against one test that compares the whole output with a reference | 59 mutants in 122 seconds: 34 caught, 5 ended by the time limit, 4 did not compile, 16 survived. Of the survivors, 2 showed that no seed or counter above 32 bits was used, 8 that the branch which repeats a biased draw was never taken, 5 that one function was never called, and 1 was equivalent |
| 6 | Does a job directory behave as designed when a job runs, is stopped, is killed, or is changed afterwards? | A prototype of 365 lines: the standard library only, no `unsafe`, a SHA-256 of its own that agreed with the system's tool. A runner that creates the directory, holds a lock on the records, appends linked events, looks for the stop request by name, and writes the manifest last; a status reader; a verifier. Fourteen cases, driven by a script | As designed, in every case. A second job into the same directory, and a start while a stop request existed, were refused, also when the request was a link to nothing. While the job ran, a second process read it as `running`, and the directory did not verify. A stop request during the search ended the job as `stopped` with exit status 3; one during validation, as `stopped` with status 0 and 36 of 40 validation events. After `kill -9`, the directory had no result and no manifest, read as `interrupted`, and did not verify. Verification found a changed byte, an added file, a removed event, a file replaced by a link, and an outcome changed from `fail` to `pass` with the manifest made again. A directory in which every link was rewritten verified, under another digest of its manifest |
| 7 | Can safe code notice a floating-point environment that is not the default? | A function that computes five results and compares their bits, from inputs behind the standard library's barrier against optimization. A probe that changes the control word of the processor, with `unsafe` code in the probe only; a release and a debug build | Yes, on this machine. The check passed in the default environment and failed in each of five changed ones: three rounding directions, results flushed to zero, small inputs read as zero. It also failed in a thread that was started under a changed environment. Both builds gave the same output |
| 8 | What does the standard library do where the design relies on it? | Reading the library's source for Rust 1.100.1. Nothing was run | Starting a thread through a scope is the builder's call followed by `expect("failed to spawn thread")`. The stack size is taken from the variable `RUST_MIN_STACK` only when none is given. For two inputs that compare equal, such as zeros of different sign, the minimum and the maximum of two floats may return either. The printing macros panic when the write fails. File locks are marked stable since 1.89 |
| 9 | What does the standard library say and do in four places that the third reader questioned? | Reading the library's source and its documentation for Rust 1.100.1. Nothing was run | File locks: the documentation says that a lock may be advisory or mandatory, that its effect on reading and writing through another handle depends on the platform, and that on Windows a file which is opened only for appending cannot be locked. The floating-point environment: the documentation of the function that sets the control register of x86 calls a change of the rounding mode, of the exception masks or of the treatment of subnormal numbers undefined behaviour, because the compiler assumes the default state and optimizes on it. The variable `RUST_BACKTRACE` is read in three places: by the panic hook that the library installs, by its handler for a failed allocation, and when a backtrace is captured by a call. Printing: `print!`, `println!`, `eprint!` and `eprintln!` end in one function, which panics when the write fails |
| 10 | Do a runner and its readers get along on a lock file of its own, when the readers try a shared lock? | A program of 91 lines, the standard library only, without `unsafe`, as two processes: a runner that takes an exclusive lock on an empty file with the call that waits, and readers that try a shared lock without waiting | Yes, on this machine. While the runner lived, two readers both found the lock held. After it was killed, both found it free, the second while the first still held its shared lock. A reader that took an exclusive lock made a second reader see the lock as held, which is why readers do not take one. A runner that started while a reader held its lock waited, and had the lock when the reader let go. The file stayed empty. The file system was one in memory |
| 11 | Does a lock on a file of its own keep two commands apart that record in one review, and does it tell an event that is being written from one that was left behind? | A program of 104 lines, the standard library only, without `unsafe`, as several processes. Each takes an exclusive lock on an empty file without waiting, finds the next number, creates the file of its event with the call that fails if the name exists, and writes it in two parts | While one command was in the middle of event 2, a second found the lock held, ended with status 2, and created nothing. The first then completed its event. After a command was killed in the middle of event 3, the next one got the lock, found the file as it was cut short, passed over it, and wrote event 4 whole. The lock file stayed empty. The file system was one in memory |

Tools found on the machine and not run against gefe, because there is nothing to run them against: `cargo-deny` 0.20.2, `cargo-audit` 0.22.2, `cargo-fuzz` 0.13.2, `cargo-hack` 0.6.45.

### Not verified

- Anything about the code of gefe, which does not exist. Checks 1 to 11 are about the tools, the library and small probes.
- The same values on real hardware of another architecture. An interpreter runs the compiler's intermediate form, not the machine code of a target.
- Locks on a network file system, and the file facilities on Windows and macOS. Checks 1 and 6 ran on Linux, on a local file system, and checks 10 and 11 on Linux, on a file system in memory.
- What a job directory looks like after a power failure. Check 6 ended a process; it did not end a machine.
- The check of the floating-point environment on another processor architecture.
- In check 6, the comparison of each validation record in the result with its event. The prototype compared the result as a whole with the last event.
- The locks on Windows and macOS. Checks 10 and 11 tried them as the design now has them, each on an empty file of its own, on Linux alone. The prototype of check 6 locked the records.
- The verification of a rejected and of a failed job; the verification of a review; a review that goes on after one or several events were cut short; an export that is interrupted; the thread that looks for the stop request at an interval; `status` on a directory whose last line is being written; and the comparison of versions. The prototype covered the life of a job with a result, and looked for the stop request itself. These were designed after it, and nothing was run for them.
- By the library's own words, the probe of check 7 ran outside what the language defines once it had changed the environment. Its output is an observation on one machine and one compiler, not a property.
- The estimate of memory, and every number that a limit will get.
- Fuzzing. The tool is installed; no run was made.
- That the five readings found everything. See "Limits of this review".

## Findings by topic

A finding says what the architecture of stage S2 would have done if it had been built as it stood before this review. Severity is the architect's assessment: **high** for a wrong or unsafe result that a user would not notice, or for a run that nothing bounds; **medium** for a failure that is noticed, or a guarantee that is weaker than it reads; **low** for a point of clarity or a rare case.

"Source" says who found it: the architect's passes by flow, topic and experiment; the second review; or the consistency review of the pages of stage S2, which the [Architecture](architecture.md#review) page reports. "Where" names the record that holds the answer.

### 1. Evaluator isolation

*After this review, on 2026-12-15, the owner asked whether the answer to this topic is safe enough. It was not: the review had looked at what a user's own code can do to a governed job, and not at what a user's own mistake does to a user's own run. [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md) has the answer, which the owner decided with D-08 on the same day. The findings below are as the review made them.*

| # | Finding | Severity | Source | Answer | Where |
|---:|---|---|---|---|---|
| 1 | No page said how code of the user's own could enter a governed job, or what the word `job` would then promise. With one such part, none of the properties of a run can be given | High | Second review | Governed execution takes no code. Every extension point of the Rust API is listed, with what a run promises with and without a part of the user's own | [ADR-0021](../adr/0021-trust-boundaries.md) |
| 2 | A panic in one worker did not stop the others: they finished the batch first (check 2) | Medium | Architect | A flag of the driver, raised by a worker that unwinds | [ADR-0015](../adr/0015-parallel-evaluation.md) |
| 3 | An evaluator had no way to say that it cannot go on. Only a panic was left, and a page excluded panics | Medium | Second review | The panic is the one channel, and is said to be | [ADR-0008](../adr/0008-faults-and-errors.md) |
| 4 | What gefe cannot check of supplied code was not listed in one place | Low | Architect | The two tables of the trust record | [ADR-0021](../adr/0021-trust-boundaries.md) |

### 2. Runaway computation

| # | Finding | Severity | Source | Answer | Where |
|---:|---|---|---|---|---|
| 5 | An initializer could be asked for a tree that no limit allows. A grammar of 25 chained rules, each the product of the next with itself, passes every check and has a smallest tree of tens of millions of nodes | High | Second review | The smallest candidate is computed when a search is configured, and a configuration that it does not fit is refused | [ADR-0011](../adr/0011-tree-gp.md), [ADR-0012](../adr/0012-linear-grammar-graph-gp.md) |
| 6 | History, progress and archive were bounded in name only: one report for each generation, under a generation limit of 32 bits. A long run of cheap generations would have written a result that gefe's own reader refuses | High | Second review | A history step in the definition, and a maximum that is checked before the run. What gefe writes, gefe reads | [ADR-0005](../adr/0005-engine-control.md), [ADR-0022](../adr/0022-limits.md) |
| 7 | The loops whose length depends on input or on a candidate were not listed in one place | Medium | Architect | The table of the safety design | [Safety Design](safety.md#runaway-computation) |

### 3. Memory and execution limits

| # | Finding | Severity | Source | Answer | Where |
|---:|---|---|---|---|---|
| 8 | Validation was outside the time limit, could not be stopped, and had no maximum of its own | High | Second review | Its cost is checked at admission against the policy. A stop request is looked for before each candidate, and leaves whole records or none | [ADR-0022](../adr/0022-limits.md), [ADR-0024](../adr/0024-validation-gates.md) |
| 9 | Several quantities had no limit in any list: threads, the size of a tournament, the history, the archive, the bytes actually read, the cells of a table, the length of a name | Medium | Second review | Each has a row, a mechanism and a ceiling | [ADR-0022](../adr/0022-limits.md) |
| 10 | The sources' "memory cap" and "timeout for each evaluation" name mechanisms that do not exist inside one process | Medium | Architect | Four kinds of mechanism, and a table of what gefe does not hold | [ADR-0022](../adr/0022-limits.md) |
| 11 | A reader compared the size of a file before reading it. A pipe reports the size zero | Low | Second review | Only regular files are opened, and the bytes are counted while they are read | [ADR-0020](../adr/0020-data-input.md), [ADR-0022](../adr/0022-limits.md) |

### 4. Unsafe arithmetic

| # | Finding | Severity | Source | Answer | Where |
|---:|---|---|---|---|---|
| 12 | Values that are not finite could reach a report and an artifact: the mean of a population, a gene of a real vector. The encoding had no signed integers | Medium | Second review | The mean is absent when its sum is not finite. A genotype outside its space is not evaluated. Signed integers have an encoding | [ADR-0013](../adr/0013-ga-genotypes-and-operators.md), [ADR-0017](../adr/0017-artifacts-and-persistence.md) |
| 13 | The minimum and the maximum of two zeros of different sign were not fixed (check 8) | Medium | Second review | Both are defined by a comparison, and the library's functions are forbidden | [ADR-0009](../adr/0009-numerics.md), [ADR-0029](../adr/0029-code-policies.md) |
| 14 | No page mentioned the floating-point environment. A host program that changes it changes results without a word | Medium | Second review | A check at the start of a run and of each worker (check 7) | [ADR-0029](../adr/0029-code-policies.md) |
| 15 | Integer overflow and truncation had no rule | Medium | Architect | Checked operations and conversions, with lints as errors (check 3) | [ADR-0029](../adr/0029-code-policies.md) |
| 16 | A sum of a time and a limit can panic | Low | Second review | Elapsed time is compared with the limit. No point in time is computed | [ADR-0022](../adr/0022-limits.md) |
| 17 | Readers in other languages round integers of 64 bits in JSON | Low | Second review | Such integers are written as text | [ADR-0017](../adr/0017-artifacts-and-persistence.md) |

### 5. Concurrency

| # | Finding | Severity | Source | Answer | Where |
|---:|---|---|---|---|---|
| 18 | Nothing in the protocol carried evaluated candidates to the archive of a front. It would have gone behind shared, mutable state in the evaluator, filled in the order of the threads | Medium | Second review | Collectors of the engine, offered every evaluated individual in batch order | [ADR-0005](../adr/0005-engine-control.md) |
| 19 | The number of threads had no maximum. A thread that the system refuses was a panic, and the library read an environment variable for the stack size (check 8) | Medium | Second review | A ceiling; threads started through a builder, with a stack size | [ADR-0022](../adr/0022-limits.md), [ADR-0029](../adr/0029-code-policies.md) |
| 20 | The driver that evaluates in sequence asked that the evaluator can be shared between threads | Low | Consistency review | Two drivers; only the parallel one asks | [ADR-0015](../adr/0015-parallel-evaluation.md) |
| 21 | A page said that working memory is kept from one candidate to the next. An evaluator is called through a shared reference, and the core layer has no means to share such memory between threads | Low | Both reviews | Memory is obtained for each evaluation. Keeping it waits for a measurement, and would come as a second evaluator trait | [Representations and Evaluation](representations.md#evaluation) |

### 6. Cancellation

| # | Finding | Severity | Source | Answer | Where |
|---:|---|---|---|---|---|
| 22 | A job could not be ended safely or read reliably: a dead job read as a running one, a rename could replace a file, nothing was synchronized, and a stop request inside the directory was a second writer | High | Second review | A lock held by the runner, since the third reading on a file of its own; files created once under their final name and synchronized; the manifest last; the stop request beside the directory, asked for by name only (check 6) | [ADR-0017](../adr/0017-artifacts-and-persistence.md), [ADR-0026](../adr/0026-audit-integrity.md) |
| 23 | A stop request stays in place. The rule that a stopped search is validated on what it has could therefore not hold for a request: validation sees the same request (check 6) | Medium | Architect | A stop request ends the whole job. The time limit ends the search, and validation then runs in full | [ADR-0024](../adr/0024-validation-gates.md), [ADR-0019](../adr/0019-entry-points-and-jobs.md) |
| 24 | A run that is stopped before its first generation has no generation number to report | Low | Second review | The number is absent then, and the type says so | [ADR-0005](../adr/0005-engine-control.md) |

### 7. Reproducibility

| # | Finding | Severity | Source | Answer | Where |
|---:|---|---|---|---|---|
| 25 | The result digest covered validation records, and the definition did not cover the gates. The same search under two policies had two digests | High | Second review | Validation is recorded in a result and is not compared | [ADR-0017](../adr/0017-artifacts-and-persistence.md) |
| 26 | "The gefe version" was not one thing: fifteen crates could be resolved to different versions | Medium | Second review | One version for all crates, exact requirements between them, and a check | [ADR-0018](../adr/0018-dependencies-and-features.md), [ADR-0030](../adr/0030-supply-chain.md) |
| 27 | The split of the data followed the seed of the run, so runs with different seeds worked on different rows | Medium | Second review | A split seed of its own | [ADR-0014](../adr/0014-symbolic-regression.md) |
| 28 | No test compared a debug build with a release build | Low | Architect | A deterministic test | [ADR-0028](../adr/0028-testing-strategy.md) |
| 29 | A feature of a dependency that another crate of a build switches on changes what gefe's reader receives | Low | Second review | The features of the built tree are checked | [ADR-0030](../adr/0030-supply-chain.md) |
| 30 | One rule made any difference between the measures of a candidate and those of its canonical form a system fault. Another said that the canonical form can have a lower complexity | Low | Second review | The measure of error is compared, bit for bit. The complexity is that of the canonical form | [ADR-0010](../adr/0010-expression-language.md) |
| 31 | A governed job had no command to repeat it and compare | Low | Second review | A request is run again into a new directory. `compare` verifies both directories and compares their result digests | [ADR-0019](../adr/0019-entry-points-and-jobs.md) |

### 8. Misuse of external interfaces

| # | Finding | Severity | Source | Answer | Where |
|---:|---|---|---|---|---|
| 32 | The requester could choose the policy. Nothing bound a job to a policy that someone else approved | High | Second review | A policy is taken only together with its digest: at the start, when a review is opened, and on receipt. Ceilings, built-in gates and held-out rows cannot be left out | [ADR-0023](../adr/0023-policy.md) |
| 33 | The requester's seed chose the held-out rows. A seed tried until the result looks good passes the gate on rows that chose it | High | Second review | In governed execution the held-out rows are those of a file that the policy names, and the gate on them is required | [ADR-0023](../adr/0023-policy.md), [ADR-0024](../adr/0024-validation-gates.md) |
| 34 | `job` was a label that a file gave itself, and a stored text could differ from the structure beside it | High | Second review | What a result says about its origin is a claim. Evidence is a job directory that verifies. A reader checks what it can compute | [ADR-0017](../adr/0017-artifacts-and-persistence.md), [ADR-0021](../adr/0021-trust-boundaries.md) |
| 35 | A job whose candidates all failed a gate ended with exit status 0 | High | Second review | Status 0 only with a validated candidate. Only 0 is success. The printing macros that panic are forbidden | [ADR-0019](../adr/0019-entry-points-and-jobs.md), [ADR-0029](../adr/0029-code-policies.md) |
| 36 | A column name could be read as part of a formula: a column named `rate - 1` turns a product into a difference in the text | High | Second review | A column that is used has a name that is an identifier. A message about a file does not repeat its content | [ADR-0020](../adr/0020-data-input.md) |
| 37 | The adopted formula is not the function that a receiver computes with another math library, and a formula can be undefined at a point that neither a row nor a domain point held | High | Second review | A rule answers for every input, with `otherwise` where the expression is undefined. Test vectors. A statement of which function was validated. A proof over a whole domain is deferred, and said to be | [ADR-0025](../adr/0025-review-model.md), [ADR-0027](../adr/0027-handoff.md) |
| 38 | Parts of the API accepted wrong input silently: objectives that were given twice and never compared, settings in public fields | Medium | Second review | The driver compares the objectives. Checked constructors, and no public fields | [ADR-0005](../adr/0005-engine-control.md) |
| 39 | A deadline trusted the clock, and a reviewer's name is whatever is typed | Medium | Architect | A date that the caller gives. A name recorded as stated, with authority left outside | [ADR-0025](../adr/0025-review-model.md) |
| 40 | A bundle could be used after its date, or after a later verdict | Medium | Architect | The date is checked on receipt. One digest identifies a bundle. A later verdict does not reach it: a residual risk | [ADR-0027](../adr/0027-handoff.md) |
| 41 | Gates existed for expressions only, so a governed GA job had none to pass | Low | Second review | `structure` applies to every form, and outputs list the gates that ran | [ADR-0024](../adr/0024-validation-gates.md) |
| 42 | One record said that a reader accepts a kind it does not know, another that unknown means refused | Low | Second review | Unknown is refused. A new kind is a new version of the format | [ADR-0008](../adr/0008-faults-and-errors.md) |

### Separation of experiments and governed execution

Both reviews looked for a switch, a flag, a field or a variable inside `gefe-job` that relaxes a limit or a gate. **None was found.** The ways around the guardrails lay outside the program: the policy that is named (finding 32), the label of a result (34), and code (1). One environment variable reached a run through the standard library (19).

| # | Finding | Severity | Source | Answer | Where |
|---:|---|---|---|---|---|
| 43 | One of the seven dependency rules cannot be checked with the tool that was named for it | Medium | Second review | Said so. Six rules are checked now, and the seventh when the first adapter exists | [ADR-0002](../adr/0002-workspace-layout.md) |
| 44 | Review had the viewer as its only interface, and the technology of the viewer is undecided | Medium | Architect | A command on the same library, so that the path from a job to a checked bundle needs no graphical interface | [ADR-0025](../adr/0025-review-model.md) |

## The second review

The second reviewer reported 18 findings, several of them with more than one part, and gave ratings and a recommendation of their own. The tables above hold every part. This section records the reviewer's conclusion as it was given, and how it was answered.

**The reviewer's ratings**, for the architecture as stage S2 had left it:

| Lens | Rating | The reviewer's reason, in short |
|---|---|---|
| Functional | Medium | The core rules are precise, and pages contradicted each other at the edges (5, 12, 18, 25) |
| Business | High | Everything a relying party needs was a claim: the policy, the label, the validation outcomes, status 0, the held-out rows (25, 32 to 35, 37) |
| Operational | High | The usual way to stop a process destroyed a job, a dead job read as running, validation could not be stopped, and the history had no real bound (6, 8, 22). The run layer had no prototype |
| Security | High | Containment of evolved candidates had mechanisms. The integrity of records had none, and a grammar could hang initialization |

The reviewer rated two findings above high, as critical: the policy (32) and the label (34). This page uses three levels, and counts them as high.

**The reviewer's recommendation** was a conditional go: go for planning the core layer and the experiment path; no go for planning governed execution and review until its second and third conditions were met.

| Condition | Met by |
|---|---|
| 1. Before any milestone is planned, correct the accepted records for the defects that change core signatures and the result format | The pages of stage S2 were corrected before they were recorded. See "Changes to the architecture of stage S2" |
| 2. Stage S3 answers the findings on the policy, the label, the held-out rows, the exit status, validation, code in a job, stopping, column names and the adopted formula, each with a mechanism and a test | Findings 1, 8, 22 and 32 to 37. The tests are in the [Testing Strategy](testing.md): the properties of `gefe-job`, `gefe-gate` and `gefe-review`, and the smoke and stress tests of the commands. The reviewer added that the owner decides D-08 with the two kinds of run in view: [ADR-0021](../adr/0021-trust-boundaries.md) sets them out, and is put to the owner with D-08 |
| 3. A prototype of the job runner exists: directory, lock, stop, crash, verify | Check 6 |
| 4. The version of gefe and the numeric details enter the testing strategy and the design of CI | Findings 13, 14, 16, 19 and 26. CI is designed in stage S4 (Q-36), which takes them as inputs |

**Where the architect decided otherwise than the reviewer proposed.** Each is an assessment, and each is open to the owner. Where the reviewer offered two ways, as for a signal handler or the stop file, the choice is in the finding's answer.

| The reviewer proposed | Decided | Reason |
|---|---|---|
| A second kind of governed result for a job with code of the user's own, marked as such | No code in governed execution | Two kinds of result under one word invite the misreading that the stage exists to prevent ([ADR-0021](../adr/0021-trust-boundaries.md)) |
| A minimum of gates compiled into the command | Built-in gates, and the gate on held-out rows required. No further minimum | A bound can be set so wide that it never fails. What cannot be faked is which rows were used, and which policy a relying party states |
| A stop during validation marks the remaining gates `not_run` | Whole records, or none | `not_run` keeps one meaning: a dependency did not pass |
| A proof of definedness over the domain by interval evaluation, before adoption | Deferred. A rule answers `otherwise` where its expression is undefined | The proof is a body of work of its own. Until it exists, the reports say on how many points a check ran |
| A check on receipt that runs every gate again under the receiver's policy | The gates that need no data run again. The others are reported as read | The receiving side often has no data. A second form of one command would make two checks with one exit status |
| A running digest of all reports, and a fixed number of reports in the result | A history step in the definition | One rule that a reader can follow: generation 0, the multiples of the step, the last generation |
| Governed runs refuse builds that were not released | Not built | A program cannot show that about itself. It is a matter of how a build is obtained ([ADR-0030](../adr/0030-supply-chain.md)) |
| A digest of its own for validation | Each validation record is an event of the job, and verification compares the result with the events | One chain of records is the evidence. A second digest would be a second value to compare, and to mistake for the first |
| A column name that is not an identifier is quoted | It is refused | One form of a name, and nothing to escape inside a formula |
| Separate exit statuses for "none validated" and "stopped" | One status, 3, for "nothing to use". The state says how a job ended | A script asks one question: is there something to use. A stopped job that validated a candidate has something |
| The environment part of a result names the compiler and the build profile | Not recorded | A crate learns its compiler only from a build script, and gefe's crates have none ([ADR-0029](../adr/0029-code-policies.md)). No result is meant to depend on either, and a test compares a debug build with a release build |

## The consistency review

The third reader was given the pages of this stage as they stood after the second review, and the pages of stage S2. The reader changed nothing and reported 18 findings, rated in the reader's own terms: a **blocker** where two pages decide one case in two ways or a stated case has no outcome, **major** where a guarantee reads wider than its mechanism, **minor** for a wrong number, a loose word or a line that can mislead. These findings are about the pages of this stage, not about the architecture of stage S2, and they are counted apart from the 44 above. Where a claim of the reader rested on the standard library, the library was read in its source and its documentation before the claim was accepted, in four places (check 9).

| # | Finding | Rating | Answer | Where |
|---:|---|---|---|---|
| C1 | A rejected or a failed job has a manifest and no result. Verification required a result, so such a directory could never verify, and no page said what it holds | Blocker | Verification depends on the state in which a job ended. Each state has its files, a directory verifies in each, and the output names the state. A directory without a manifest is refused, not verified | [ADR-0026](../adr/0026-audit-integrity.md) |
| C2 | Two pages gave two outcomes for a stop request that arrives beside a limit, and "status" meant the run in one place and the job in another | Blocker | The result holds the status of the run, and the records hold the state of the job with what ended it. A stop request is looked for before each candidate of validation, the first included. One table gives every case | [ADR-0024](../adr/0024-validation-gates.md), [Execution](execution.md#states) |
| C3 | The gates did not say which rows each reads. "The validation set is never used by a gate" contradicted "on every row of every set". "At every entry point" was wider than what the Rust API does | Major | A column names what each gate reads. No gate measures error on the validation set; two gates read its rows for finiteness and range. The Rust API runs no gate by itself | [ADR-0024](../adr/0024-validation-gates.md), [ADR-0023](../adr/0023-policy.md) |
| C4 | For a conditional adoption, the check of what a rule gives elsewhere belonged to no gate and to no record, and a gate that cannot run for a narrow domain would have failed a review as a system fault | Major | The value is checked when the verdict is recorded, and again on receipt. In a review, a gate that cannot be run is a refusal with its reason, and no record | [ADR-0024](../adr/0024-validation-gates.md), [ADR-0025](../adr/0025-review-model.md) |
| C5 | Exit statuses 2 and 4 were used differently by different commands, and several cases had none | Major | One rule: 2 when a command did not do its work because of what it was given, 4 when it did its work and found a difference. One table, by command | [Execution](execution.md#exit-status) |
| C6 | "Every limit always has a value" contradicted the limits that a run may leave unused | Major | The rule is about limits on a size, and about the generation limit. The other limits are used or not used, and a job file says which in so many words | [ADR-0022](../adr/0022-limits.md), [ADR-0023](../adr/0023-policy.md) |
| C7 | The runner held its lock on the records, which every reader has to read. Where a platform enforces locks, a reader would be kept out, and on Windows a file that is opened only for appending cannot be locked | Major | The lock is on an empty file of its own, which nobody reads. The first milestone of governed execution starts by trying it on every supported platform | [ADR-0026](../adr/0026-audit-integrity.md) |
| C8 | A review directory had no verification of its own, a crash while an event was written would have ended the review, and the order of an export left a review and a bundle that could disagree | Major | Verification of a review is defined. An event that was cut short is passed over, and named by the next. An export records its event after the files and before the manifest | [ADR-0026](../adr/0026-audit-integrity.md), [ADR-0027](../adr/0027-handoff.md) |
| C9 | The check on receipt did not hold the rule against the verdict, and a bundle that someone put together by hand would pass | Major | The check compares the rule with the verdict and with its validation record, field by field. It takes a fourth required argument: the digest of the bundle, as the receiving side was told it. What a passed check does not show is said in its output | [ADR-0027](../adr/0027-handoff.md) |
| C10 | "Rows that chose no candidate" is true of gefe and not of people: a reviewer can pick by the held-out rows, and a requester can run many jobs | Major | Said in the glossary, in the guarantee's exclusions, on the review sheet, and in residual risk 4. gefe counts neither jobs nor reviews | [ADR-0021](../adr/0021-trust-boundaries.md), [ADR-0023](../adr/0023-policy.md), [Threat Model](threat-model.md#residual-risks) |
| C11 | Nothing said what a review or a check on receipt does with a job or a bundle of another gefe version, whose results may differ | Major | Reading goes by format version. Computing again is refused for another version, with both named, before anything is computed. Which versions count as the same is fixed with the release rules of stage S4 | [ADR-0026](../adr/0026-audit-integrity.md) |
| C12 | Review, conditions and the bundle are written for expressions, and governed jobs also run genetic algorithms | Major | Review and handoff are for expressions, in so many words. A job of another form ends with its verified directory. A review of other forms is deferred | [ADR-0025](../adr/0025-review-model.md), [Deferred Functionality](deferred.md) |
| C13 | Two claims about the platform were stronger than the platform allows: that a changed floating-point environment is noticed, and that no environment variable is read | Minor | Rust assumes the default environment, so the check is a help against a mistake and no guarantee, and its inputs are hidden from the compiler. Each command installs a panic hook of its own. The one read that stays, on a failed allocation, is named | [ADR-0029](../adr/0029-code-policies.md) |
| C14 | The stop request was described as two mechanisms, and `cancel` could leave a request that blocks a later job | Minor | One mechanism: one thread asks at a fixed interval, and everything else reads memory. `cancel` places a request only where a job is at work | [ADR-0026](../adr/0026-audit-integrity.md) |
| C15 | The contents of a bundle differed between pages, and the test vectors named points that a gate "reported", which do not exist for a candidate that passed | Minor | One list of what a bundle holds, with the events of the review, and a statement of what it discloses. The vectors are points inside, on the border of and outside the domain | [ADR-0027](../adr/0027-handoff.md) |
| C16 | Wrong numbers and references in six places: the threats listed in the inventory, the check that showed a fact, a missing macro, "64 bits" for a number that has 32, the dependencies of two crates, and whether validation is bounded by construction or at admission | Minor | Each corrected where it stood | [ADR-0022](../adr/0022-limits.md), [ADR-0027](../adr/0027-handoff.md), [ADR-0029](../adr/0029-code-policies.md), [Threat Model](threat-model.md) |
| C17 | Six words with two meanings: rule, record, running, checkpoint, budget, and "the error" for a measure | Minor | A domain rule is what a gate checks, and a rule is what a bundle hands over. An event is one entry, and records are the events together. A limit holds "at a check". An allowance is what a measurement of gefe may take, and a budget bounds an evaluation. A measure of error is named | [Glossary](../reference/glossary.md) |
| C18 | Four lines that can mislead: a policy's name beside its digest, "written by someone other than the requester", an exit status "of `gefe-job`", and a test that "finds any change" | Minor | The digest identifies a policy, and its name is labeled as what the file says. The two authors are what the design is made for, and gefe cannot check them. The status is that of `gefe-job run`. A change to a manifest is found by a digest that was kept | [ADR-0023](../adr/0023-policy.md), [Testing Strategy](testing.md) |

**What changed for users through these answers**, beyond wording:

- `gefe-check` takes four required arguments in place of three.
- A job directory holds one more file, the lock.
- A rejected and a failed job can be verified and shown.
- `gefe-job cancel` refuses where no job is at work.
- Review and handoff are stated to be for expressions only.
- A review and a check on receipt refuse a job or a bundle of another gefe version.

**The reader also reported what agreed**: the counts of findings and of requirements, the eleven residual risks in the same order on both pages that list them, the seven gates, the four commands, the closed lists of the glossary against the records, and that the accepted records of stage S2 were changed only in their links and header lines.

**Not read by the third reader**: ten records of stage S2 (ADR-0001, 0003, 0004, 0006, 0007, 0009, 0011, 0012, 0013 and 0016), the traceability matrix, and most of the requirements, the open decisions and the threat inventory. The answers above were written after the reading, and a fourth reader then read them.

### The fourth reading

A fourth reader was given the pages as they stood after the answers to the third, with fourteen topics to hold against each other, and changed nothing. The reader reported 30 findings in the same terms: 4 blockers, 8 major and 18 minor. The answers to C2, C5, C8, C11 and C14 had each opened a new gap, and the answers to C13, C17 and C18 had left the old wording on other pages.

| # | Finding | Rating | Answer | Where |
|---|---|---|---|---|
| F1 | `gefe-review` on a job directory without a manifest ended with status 4 on one page and with 2 on two others. A directory that holds no review had no status | Blocker | Status 2 for both, as with every command: such a directory is not verified at all. Status 4 is for a job directory that has a manifest, or a review that has events, and does not verify | [ADR-0025](../adr/0025-review-model.md), [ADR-0026](../adr/0026-audit-integrity.md), [Execution](execution.md#exit-status) |
| F2 | A verdict `adopted` with a fixed value for `otherwise` could be recorded by one rule, and did not exist by another | Blocker | `adopted` carries no condition: no fixed value and no date. The verdict refuses them, and the check on receipt holds a bundle to it | [ADR-0025](../adr/0025-review-model.md), [ADR-0027](../adr/0027-handoff.md) |
| F3 | A stop request during the last generation left the run `completed` on one page and `stopped` on three | Blocker | A request that is seen while a batch is evaluated abandons the batch. One that is seen only when the search has ended leaves the run as it ended. Both end the job as `stopped`, with nothing validated | [Threat Model](threat-model.md#misuse-by-entry-point), [Testing Strategy](testing.md) |
| F4 | A last line that was cut short was to be reported by verification, which never reads a directory without a manifest | Blocker | `status` is the one command that reads such a directory. It passes over a last line that is not whole, and says so | [ADR-0026](../adr/0026-audit-integrity.md) |
| F5 | "A request in place when the search ends validates nothing" was wider than a thread that looks at an interval | Major | Every statement is about the moment at which a request is seen. That is within the interval, and then within the evaluations or the one candidate in progress | [ADR-0024](../adr/0024-validation-gates.md), [ADR-0026](../adr/0026-audit-integrity.md) |
| F6 | A second failed write ended a review for good, and a bundle had no rule for a file that was passed over | Major | An event names every file that it passes over. A bundle holds the files of its review as they are | [ADR-0026](../adr/0026-audit-integrity.md), [ADR-0027](../adr/0027-handoff.md) |
| F7 | The order of an export did not make review and bundle agree "whatever interrupts" | Major | The order ensures one direction: no bundle without an event that names it. An event can name a bundle that was never completed, and says no more than that an export reached that step | [ADR-0027](../adr/0027-handoff.md), [ADR-0025](../adr/0025-review-model.md) |
| F8 | The check of the floating-point environment still stood among the guarantees of a driver, and five lines said that a run "does not start" | Major | It is listed as a help, in the words of its record. A run in which the check sees a change ends with a system fault, and gives no result | [Execution](execution.md#what-a-driver-guarantees), [Safety Design](safety.md) |
| F9 | The rule on another gefe version was general, the table of exit statuses was not, and `repeat` had no outcome | Major | Every command that computes compares the version first: `repeat`, each command of `gefe-review`, and `gefe-check`. The record says where each reads it | [ADR-0026](../adr/0026-audit-integrity.md), [Execution](execution.md#exit-status) |
| F10 | A manifest that is present and not valid had status 2 by one sentence, and 4 by another | Major | Status 2 is for a file that a command was given to work with, and for a directory that is not what the command works on. Status 4 is for the directory under examination, and a manifest that is not valid is a mismatch | [Execution](execution.md#exit-status), [ADR-0026](../adr/0026-audit-integrity.md) |
| F11 | The kind of a reader's attempt on the lock was not stated, and two readers could mislead each other | Major | The runner takes an exclusive lock, and waits for it. Readers try a shared lock, which fails only against a runner. Tried on Linux (check 10) | [ADR-0026](../adr/0026-audit-integrity.md) |
| F12 | A gate that cannot be run had no outcome in the experiment command and in the Rust API | Major | A fit always sets a test set aside, and refuses a file with too few rows before it runs. In the Rust API, the call that validates returns an error | [ADR-0024](../adr/0024-validation-gates.md) |

The 18 minor findings were of five kinds. Several of them named more than one place, so the lists below hold more than 18 items. Each is corrected where it stood:

- **Counts and lists**: the rows that are met more narrowly, the probes of this stage, what was designed after the prototype, the conditions for opening a review, and what `gefe-review` does.
- **Words**: "rule" for a domain rule, "record" for one event or for a whole directory, "running" for at work, "error" without its measure, "bound" beside "limit", and "refused" for a check that fails.
- **Sentences wider than their mechanism**: "no decision reads the clock", "the environment is not read", "no row of data" beside the text that people write, "every outcome ends with a manifest", and a lock that was said to keep a writer out.
- **Cases without an outcome**: a job without a valid candidate, a second writer of an event, a review at its maximum, an edit that changes nothing, `repeat` of a file that says `job`, a failed check inside gefe during a review, the margin points of `extrapolation`, and two paths that the diagram of states lacked.
- **Accepted records**: three sentences of stage S2 that this stage qualifies, and whose records did not say so in their headers. The headers of ADR-0017 and ADR-0019 now name them.

**What changed for users through these answers**, beyond wording:

- `gefe-review` ends with status 2, not 4, for a job that has no manifest yet.
- A verdict `adopted` takes no fixed value and no date.
- `repeat` refuses a result of another gefe version, and a file that says `job`.
- Every command of `gefe-review` refuses a job that another gefe version made.
- A fit refuses a data file with too few rows for its split.
- `status` reads a job at work whose last line is being written.
- A request file stays until someone removes it, also one that `cancel` placed.
- An edit that leaves the candidate as it was is refused, with status 2.
- A review at its maximum takes no further event, and the command ends with status 2.
- A review is not opened in a directory that exists.
- A manifest that is not a valid document is a mismatch, with status 4.

**The architect's own late findings.** Two more points were found while the plan of stage S4 was drafted, and are corrected with these. A pinned result digest has to leave the gefe version out, or every release would change it. And until the release rules are decided, only the identical version counts as "the same" where a command computes again.

**Not read by the fourth reader**: the bodies of most records of stage S2, the requirements, the matrix, the threat inventory and the tools of the repository.

### The fifth reading

A fifth reader was given the answers to the fourth: the twelve rows above, the minor findings, and the pages that they had changed. The task was narrower than before: to say of each answer whether it closed its finding, and what it had opened. The reader changed nothing, and reported 33 points: 3 blockers, 11 major and 19 minor. Of the twelve answers, five had closed their finding: F1, F2, F6, F7 and F12. Three had closed it and opened something new: F3, F9 and F10. Three had not closed it: F4, F5 and F8. One had closed it in part: F11.

| | Point | Rated | Answer | Where |
|---|---|---|---|---|
| G1 | One row of the threat model was still keyed on the moment at which a request is placed, and gave one outcome where the mechanism gives two | Blocker | "Seen" has one meaning: a read of the search or of validation finds the request set. Every statement is keyed on that read | [ADR-0024](../adr/0024-validation-gates.md), [ADR-0026](../adr/0026-audit-integrity.md), [Threat Model](threat-model.md) |
| G2 | Two pages still said that every reader refuses a file that was cut short, and that a line cut short marks an interrupted job. An accepted record said the same, and its header did not name the point | Blocker | The two exceptions are named on every page, and in the headers of ADR-0017 and ADR-0026 | [ADR-0026](../adr/0026-audit-integrity.md), [Execution](execution.md) |
| G3 | A second command could pass over an event that a first was still writing. When the first completed it, the review no longer verified | Blocker | A review has a lock on a file of its own, as a job has. A command that records holds it, so a file that is not whole was left behind. Tried with several processes (check 11) | [ADR-0026](../adr/0026-audit-integrity.md), [ADR-0027](../adr/0027-handoff.md) |
| G4 | A request that is set after the last read had no outcome, and ten sentences denied the case | Major | It is not seen: the job ends as it would have, and records no request. `cancel` says that a request is in place, not that a job has stopped | [ADR-0024](../adr/0024-validation-gates.md), [ADR-0026](../adr/0026-audit-integrity.md), [Safety Design](safety.md) |
| G5 | The result digest covers the gefe version, so a comparison of two jobs of different versions could only end as "different" | Major | `compare` refuses two jobs of different versions, with status 2. Running a job again to compare it needs the version that made it | [ADR-0026](../adr/0026-audit-integrity.md), [ADR-0021](../adr/0021-trust-boundaries.md) |
| G6 | The experiment command was said to work on the results of experiments alone, while it also shows and repeats a result of the library | Major | It shows and repeats both, and `repeat` refuses a definition above a cap of the command | [ADR-0026](../adr/0026-audit-integrity.md), [Execution](execution.md) |
| G7 | "Read by format version, whatever made it" held for a job directory only | Major | A review and a bundle have no command that reads them with another version. This is said, and listed as deferred | [ADR-0026](../adr/0026-audit-integrity.md), [Deferred Functionality](deferred.md) |
| G8 | A file with the right digest and a content that is not valid was said to fail a step, and no step read the request, the policy or the progress file | Major | Verification has a step for it, and holds the first event to the request and the policy | [ADR-0026](../adr/0026-audit-integrity.md) |
| G9 | A format version that a build does not list had two statuses, and nothing said whether a version or a mismatch is reported first | Major | Status 2, with the file and the version named. A directory is verified before a version is compared, also by the check on receipt | [ADR-0026](../adr/0026-audit-integrity.md), [ADR-0027](../adr/0027-handoff.md) |
| G10 | "Every command but `status` refuses a directory without a manifest" left out `cancel`, which works beside one | Major | Both are named, and so is the way in which `cancel` learns that a runner is at work | [ADR-0026](../adr/0026-audit-integrity.md) |
| G11 | The old wording about the floating-point environment stood in four places | Major | The check ends a run where it sees a change, and is no guarantee. Said in each place | [Execution](execution.md), [Safety Design](safety.md), [ADR-0029](../adr/0029-code-policies.md) |
| G12 | "Nothing else reads the clock" was wider than the design, which also writes timestamps | Major | The clock decides nothing but the time limit, and a timestamp is no part of a compared value | [Safety Design](safety.md) |
| G13 | "A finished directory is verified before every use" left out `status`, which reads without verifying | Major | The uses that rely on a directory are listed, and `status` is named as the one that does not verify | [Threat Model](threat-model.md) |
| G14 | "A verdict that arrives during an export stops it" held only until the event of the export was recorded | Major | The export holds the lock of the review from its first step to its last. A verdict is recorded before it, or after it | [ADR-0027](../adr/0027-handoff.md) |

The 19 minor points were of five kinds:

- **Evidence**: three lines that still said the lock file was never tried, the checks that a record cites, and the words for what the prototype did with a directory without a manifest.
- **Cases without an outcome**: how `cancel` learns that a runner is at work; a second command while the gates of a review run; a directory of a bundle that exists; a manifest of the other kind of directory; an adoption with conditions that lacks its date, in the check on receipt; a review whose first event was cut short; an edit that equals another candidate; and a manifest after a write that failed.
- **Words**: the glossary on `sent_back`, on a job, on `stopped` and on the recommended candidate; three terms that carry rules and had no entry; and residue of the words that the fourth reading had listed.
- **Accepted records**: sentences of stage S2 that this stage qualifies without a header that says so, and records of this stage that named fewer points in their text than in their header. The headers of ADR-0008, ADR-0017 and ADR-0019 now name the points, and each record that changes an earlier one lists the points in a section of its own.
- **This page**: the table of the method, the count of the minor findings, and the list of what changed for users.

**Left as they are**, of the minor points: a runner waits for its own lock without a bound, because no code of gefe holds that lock for longer than an instant, and the case of a foreign program is named as a consequence in [ADR-0026](../adr/0026-audit-integrity.md). And some uses of "record", "bound" and "error" that the reader listed were kept, where the sentence leaves no doubt about what is meant.

**What changed for users through these answers**:

- A review directory has a lock file, and a command that records while another one does is refused, with status 2.
- `gefe-job compare` refuses two jobs of different gefe versions.
- `repeat` refuses a definition with a setting above a cap of the command.
- The check on receipt verifies a bundle before it compares the version, and reports a mismatch first.
- A format version that a build does not list is refused with status 2, by every command.
- An edit that equals a candidate which the review already holds is refused.
- A request that is set after the last read of a job changes nothing, and `cancel` says that a request is in place, not that a job has stopped.

**Not read by the fifth reader**: most design and project pages in full, the bodies of the records of stage S2 beyond the lines in question, ADR-0030, and the tools of the repository.

**The answers to the fifth reading were read by nobody but the architect who wrote them.** They include one new mechanism, the lock of a review. A probe tried it (check 11), and no reader has held the pages that describe it against each other.

## Changes to the architecture of stage S2

**Corrected before the pages of stage S2 were recorded.** The answers to these findings are part of the architecture as it was recorded: 2, 3, 5, 6, 11, 12, 13, 17, 18, 20, 21, 24 to 27, 30, 31, 34 to 36, 38, 42 and 43. Where such an answer also names a record of this stage, that part was added now. The [Architecture](architecture.md#review) page reports the consistency review that ran beside this one, with the corrections that changed the design.

**Changed by this stage.** An accepted record is not rewritten ([ADR-0001](../adr/0001-record-architecture-decisions.md)). Where this stage changes one point of such a record, the new record says what it changes, and the earlier one names it in its header. The design pages were brought up to date.

| Record or page | Change |
|---|---|
| [ADR-0002](../adr/0002-workspace-layout.md), [Architecture](architecture.md) | Four commands in place of three: `gefe-review` is added, for the reviewer (finding 44). The record is still proposed, so its text was changed |
| [ADR-0008](../adr/0008-faults-and-errors.md) | Superseded in one point by [ADR-0024](../adr/0024-validation-gates.md): a gate that cannot be run is a system fault in a job, and a refusal in a review (finding F12) |
| [ADR-0014](../adr/0014-symbolic-regression.md) | Superseded in one point by [ADR-0024](../adr/0024-validation-gates.md): the gates measure on held-out rows, and never on the validation set (finding 33) |
| [ADR-0017](../adr/0017-artifacts-and-persistence.md) | Superseded in three points by [ADR-0026](../adr/0026-audit-integrity.md): each event of a review is a document of its own, the manifest of a job directory does not name the lock file, and two files that were cut short are passed over and named, where that record had every reader refuse them (findings C7, C8 and G2) |
| [ADR-0019](../adr/0019-entry-points-and-jobs.md) | Superseded in part by four records. By [ADR-0023](../adr/0023-policy.md): a job is started with the digest of its policy and with its data files, gefe cannot check who wrote a policy, and a job can fail from the moment its directory exists (findings 32, 33 and C18). By [ADR-0024](../adr/0024-validation-gates.md): a stop request ends the whole job, and only a search that its time limit ended is validated in full (finding 23). By [ADR-0026](../adr/0026-audit-integrity.md): the files of a job directory, how a stop request is looked for and placed and when it takes effect, which result files `repeat` refuses, which jobs `compare` compares, and what exit status 2 covers (findings C1, C7, C14, F9, G4 and G5). By [ADR-0029](../adr/0029-code-policies.md): what "reads no environment variable" covers (finding C13) |
| [Core Model](core-model.md#random-streams) | Two streams whose root key is the identity of a candidate: the domain points of the gates, and the test vectors of a bundle |
| [Representations and Evaluation](representations.md#data-and-sets), [Execution](execution.md#jobs) | The sets of a split, the states and commands of a job, and the exit statuses of the two further commands, as the records above decide |
| [Glossary](../reference/glossary.md) | The words of this stage, and the closed lists of gates, verdicts, review states, review events, origins of a candidate, and answers of a rule |
| [Deferred Functionality](deferred.md) | Code in governed execution; a proof over a domain; a second expression where a rule does not apply; the measure of error on held-out rows computed again on receipt; review and handoff of a candidate that is not an expression; computing a record again with another gefe version; signatures, a ledger and a register of reviews |

## Requirements moved by this stage

The [Requirements](../project/requirements.md) page and the [Traceability Matrix](../project/traceability.md) carry the new status of each row and the record that designs it. The baseline is now 277 of 314 rows.

Three rows that waited for a question of this stage are settled:

| Row | Was | Is | By |
|---|---|---|---|
| SAF-15 Trusted operator | Decide | Change: trust is stated for each boundary, and not for a person | [ADR-0021](../adr/0021-trust-boundaries.md), which the owner decided on 2026-12-15 |
| REV-22 Signatures | Decide | Change, into REV-26: gefe signs nothing, and gives one digest that an organization signs with its own keys | [ADR-0026](../adr/0026-audit-integrity.md) |
| REV-24 Run ledger | Decide | Backlog: a job is its directory, and a ledger across jobs waits for a daemon | [ADR-0026](../adr/0026-audit-integrity.md) |

Sixteen rows are added. Each is the architect's, and each is named by the record that designs it:

| Row | Says, in short | Answers |
|---|---|---|
| ART-12 No data in artifacts | No row of the user's data in any artifact, record or bundle | TH-36 |
| ART-13 Readable by its own reader | Whatever gefe writes, its own reader accepts | Finding 6 |
| GRD-07 Declared domain | A policy declares the interval of each input | Finding 37 |
| GRD-08 Held-out rows from the policy | Nothing in a request chooses the rows that gates measure on | TH-47, finding 33 |
| JOB-10 Policy identity | A policy is named together with its digest | TH-35, finding 32 |
| JOB-11 No defaults in governed files | Every setting and every maximum is stated | Finding 32 |
| REP-15 Floating-point environment | A run ends with a system fault, and gives no result, where the check sees a changed environment | TH-48, finding 14 |
| REV-27 Given dates | A deadline is judged against a date that the caller gives | TH-39 |
| REV-28 Bundle identity | One digest identifies a bundle | TH-33 |
| REV-29 Test vectors | A bundle carries inputs with the exact answers | TH-44, finding 37 |
| SAF-25 Panic in supplied code | A system fault, and the other workers stop | TH-29, finding 2 |
| SAF-26 Checked sizes | Checked operations and conversions | TH-31, finding 15 |
| SAF-27 Evidence is a job directory | Review and handoff accept a verified directory only | TH-40, finding 34 |
| SAF-28 Exit status fails closed | Only 0 is success, and for the command that runs a job it means a validated candidate | TH-46, finding 35 |
| SAF-29 No code in governed execution | Governed execution runs gefe's own parts only | Finding 1. Decided with ADR-0021 on 2026-12-15 |
| VER-22 Reference values | An expected value comes from an independent reference | The architect's own mistake in stage S2 |

Fourteen rows are met more narrowly than their text, and each says so in its note. The rows of the first two bullets are the owner's:

- **REV-05 Append-only audit.** gefe only adds records, and has no code that changes one. It cannot hold that against a user who can write the files. A change is detected by whoever kept a digest ([ADR-0026](../adr/0026-audit-integrity.md)).
- **REV-01 Records**, and with it the owner's rows REV-02, REV-03 and REV-06. Review and handoff are designed for expressions, which are what leaves gefe as a rule. A governed job of a genetic algorithm ends with its verified directory, and has no review in this design ([ADR-0025](../adr/0025-review-model.md)).
- **JOB-03 Parameter limits.** Memory is estimated at admission and bounded by counts. It is not capped ([ADR-0022](../adr/0022-limits.md)).
- **JOB-04 Policy and request.** A request beyond the policy is rejected. It is never reduced ([ADR-0023](../adr/0023-policy.md)).
- **REV-08 States and verdicts.** Four verdicts, and a state that is read from the events. "Pending" is not kept ([ADR-0025](../adr/0025-review-model.md)).
- **REV-18 Handoff patterns.** The bundle is built. A pull request or a ticket is made from it by the organization ([ADR-0027](../adr/0027-handoff.md)).
- **REV-19 Re-validation on receipt.** The gates that need no data run again. The others are read from the events, and the output says which.
- **REV-20 Fallback handed over.** What a rule gives where it does not apply is a fixed value, or no answer. A second formula is deferred.
- **JOB-02 Time limit and cancellation.** The time limit bounds the search. Validation is bounded by its cost, which admission holds against the policy ([ADR-0022](../adr/0022-limits.md)).
- **REV-15 Guarded handoff.** gefe cannot make a receiving system reject what it cannot interpret. A bundle has no form of the rule without its guard ([ADR-0027](../adr/0027-handoff.md)).
- **REV-21 Send-back notes.** The notes are the rationale of the verdict. A person carries them into the next request ([ADR-0025](../adr/0025-review-model.md)).

Three rows that the matrix assigns to this stage were not designed: INT-02, INT-04 and INT-05. They concern a listener, and none exists (D-04). They wait for question Q-41.

## Four lenses

A rating says how much risk remains in the design after this stage: low, medium or high. It is the architect's assessment, and it rates a design, not a product.

| Lens | Question | Rating | Reasons |
|---|---|---|---|
| Functional | Does the design do what the requirements ask, also when something goes wrong? | Medium | The pages agree with each other as far as five readings found, and every failure that was thought of has a stated outcome. Above the core layer the design has met code only in one prototype of 365 lines (risk R-31). The formats, the gates and the review exist on paper |
| Business | Does it serve the people it is for, and can they misread what it promises? | Medium | What a relying party needs now has a mechanism: the policy they state, rows that the request did not choose, a status that means a validated candidate. Two things stay. "Validated" can still be read as "right" (risk R-05). And governed execution does not cover a genetic algorithm with a fitness function of the user's own |
| Operational | Can it be run, watched, stopped and repaired? | Medium | A job can be stopped, read and verified, and a prototype showed it. A job that a signal or a crash ends is lost. No limit has a number yet, and the estimate of memory is a formula that nothing has measured |
| Security | Do the boundaries hold, and is what does not hold said? | Medium | Evolved candidates are contained by construction. Files, text and limits have mechanisms. Integrity is detection with an anchor outside gefe. Code that a user supplies is trusted (D-08). Nobody outside the project has reviewed the design |

### Recommendation

**Go** to stage S4, for all layers. The conditions of the second review are met, and no finding of the five readings is left without an answer.

Three conditions go with it. The plan of stage S4 has to carry them.

1. **Each milestone that builds a crate of the run or review layer starts by reading its records against working code.** A change found then is made through an ADR, before the code is built on it.
2. **Every limit gets its number by measurement, in the milestone that introduces it.** A limit with a careless value protects little.
3. **Before a release on which other people rely for governed results, the design and the code of the governed path are reviewed by someone outside the project.** Five readers with one method share blind spots.

The owner's decisions that this stage waits for are in [Open Decisions](../project/open-decisions.md): [ADR-0021](../adr/0021-trust-boundaries.md) with D-08, and the acceptance of the residual risks in D-12. Stage S4 states which of them its plan assumes.

## Limits of this review

- **It is a review of documents.** A design can be sound and its implementation wrong. Every rule of this stage names what will check it in code ([ADR-0029](../adr/0029-code-policies.md), [Testing Strategy](testing.md)).
- **The run and review layers have one small prototype.** It covers the life of a job directory. Admission, gates, review and the bundle were not prototyped (risk R-31).
- **Five readers, one method.** The second, the third, the fourth and the fifth reader worked from the same pages with the same kind of tools as the first. They can share blind spots. This is not an audit by an outside party, and it does not replace one.
- **The last answers.** The answers to the fifth reading were written by the architect and read by no one else. They change wording in many places, and add one mechanism: the lock of a review directory. Every reading so far has found faults in the answers to the reading before it, so these answers are likely to hold some as well. The first condition of the recommendation is where they are met: each milestone reads its records against working code before it builds on them.
- **The second review found the larger part.** All twelve findings rated high came from it. For one of them, the policy, the gap was known since stage S1, and the answer that had been drafted for it was too weak. A design that needed a second reader to find this much may hold more. The third reading bore that out: it found 18 further points, in the pages that had answered the second. The fourth found 30 more, in the pages that had answered the third, and the fifth 33, in the pages that had answered the fourth. Every reading so far has found something, and the count has not fallen.
- **Threats are those that were thought of.** The [Threat Model](threat-model.md) grew by nine entries in this stage. It will grow again.
- **No numbers.** Limits have mechanisms and no values yet.
