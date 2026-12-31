# Open Decisions

*Started in stage S1, the initial investigation. Status: every owner decision on this page is taken. The owner decided D-01 to D-06 on 2026-12-14, each as recommended. Stage S2 answered the design questions Q-01 to Q-23 through ADRs, and stage S3 answered Q-24 to Q-33 and added decision D-12. Stage S4 answered Q-34 to Q-39, and added the decisions D-13 and D-14 and the questions Q-42 to Q-44. On 2026-12-15 the owner reviewed the design and the plan, decided D-07, D-09, D-10, D-11, D-13 and D-14, and sent D-08 and D-12 back. Each got a revised request, and the questions Q-45 and Q-46 came out of the first. The owner decided both on the same day, as then recommended, and confirmed the cut into phases and the rules for the platforms. A reading of the change that recorded those decisions led to question Q-47. On the same day the architect read the plan against the owner's staged tasks (TASKS), and asked whether the reports should come in the release that brings review. The owner decided so ([ADR-0039](../adr/0039-reports-with-review.md)): it is recorded with decision D-13. Question Q-47 is answered since 2026-12-30 ([ADR-0047](../adr/0047-the-check-sample.md)), and the questions Q-44 and Q-46 since 2026-12-31 ([ADR-0049](../adr/0049-the-validation-record-outside-a-job.md), [ADR-0050](../adr/0050-room-for-isolated-evaluation.md)). Five design questions are open.*

The investigation left three kinds of open item.

| Kind | What it is | Who settles it | Count |
|---|---|---|---:|
| Owner decision (D) | A matter the [charter](charter.md) reserves to the owner: scope, priorities, important technology choices, acceptance of significant risk | The owner | 14 |
| Design question (Q) | A matter of design within the owner's direction | The architect, through an ADR in the stage named. The owner sees every ADR and can reopen it | 47 |
| Conflicting assumption (X) | A point on which the sources disagree | The decision or question it is routed to | 38 |

All fourteen owner decisions are taken. They stay on this page, as the record of what was asked and what was decided. Of the 47 design questions, 39 are answered: the tables below name the ADR for each.

The [Traceability Matrix](traceability.md) shows which requirements depend on each decision.

## Owner decisions at a glance

Priority 1 was needed before stage S2 could start. Priority 2 was needed during S2 or S3. Priority 3 was needed by S4 or later. D-12, D-13 and D-14 came out of the stages themselves. The fourth column gives the decision.

| Priority | ID | Subject | In short | Status |
|---|---|---|---|---|
| 1 | D-01 | Precedence of the source materials | The proposed order is confirmed | Decided 2026-12-14 |
| 1 | D-02 | Requirements baseline and non-goals | Approved as proposed | Decided 2026-12-14 |
| 1 | D-03 | The reproducibility promise | One promise that holds by construction | Decided 2026-12-14 |
| 1 | D-04 | Governed execution and external interfaces: how far, and when | Library and CLI now. Listeners only when scheduled | Decided 2026-12-14 |
| 1 | D-05 | The six priorities as a tie-break | The order is the default tie-break. Clarity for users is a condition, not a trade-off | Decided 2026-12-14 |
| 1 | D-06 | `no_std` and embedded targets | A rule for the core layer. No embedded platform is promised | Decided 2026-12-14 |
| 2 | D-07 | Names | `gefe` and `gefe-*` | Decided 2026-12-15, with ADR-0002 |
| 2 | D-08 | Trust in user-supplied evaluators | Trusted, and guarded: two checks inside the process from the first release, and evaluation in a worker process as a milestone of its own. Governed execution takes no such code before that | Decided 2026-12-15, on the revised request, with ADR-0021 and ADR-0037 |
| 3 | D-09 | Supported platforms and minimum Rust version | Linux first. Through the 0.x versions, macOS and Windows equivalent, or as close as is possible. A minimum Rust version that is determined flexibly, and looked at again as things change | Decided 2026-12-15, in the owner's own terms. How it is carried out is ADR-0036, which the owner confirmed on the same day |
| 3 | D-10 | Viewer technology | Reports first. The toolkit is chosen by a trial, when the viewer is planned | Decided 2026-12-15 |
| 3 | D-11 | Public policies | A vulnerability-reporting policy before the first release. A contribution policy when the first crate exists | Decided 2026-12-15 |
| 2 | D-12 | Acceptance of the residual risks | Eight accepted as lasting and three for a time, kept in a ledger that the owner sees at every release | Decided 2026-12-15, on the revised request, with ADR-0038 |
| 2 | D-13 | The implementation plan | Authorized, with the allowances, the targets and the release rules. The owner suggested to break the plan down into phases a little more, and to define the phases more specifically | Decided 2026-12-15, with ADR-0032 and ADR-0034. The owner confirmed the cut into eight phases, ADR-0031, on the same day, and then moved the reports into the phase of review, ADR-0039. On a later question, the owner decided how a NaN result of a math function is compared, which narrows one criterion of the plan, ADR-0040. The owner then gave the word to start the first milestone, and decided that the architect builds it, ADR-0041. On 2026-12-20, on a question of the owner's own, the owner decided what starts the long gates, which changes the times in the plan's table of testing, ADR-0046. On 2026-12-31 the owner gave the word to start the second milestone, which the development team builds |
| 3 | D-14 | The review from outside | Before a release that the owner names later, and before version 1.0 at the latest. Until then every release that brings governed jobs says that the review has not taken place | Decided 2026-12-15 |

Each decision below follows one form: the decision required, background, options with benefits and drawbacks, risks, effect on schedule and scope, recommendation, and the consequence of delay. The recommendations are the architect's. Where a recommendation rests on something that was not verified, the text says so.

A decided entry opens with the decision. The text under it is the request as it was put, and it is not rewritten. A request names the milestones by the numbers of its day. Since the owner's decision on the reports ([ADR-0039](../adr/0039-reports-with-review.md)), the reports are M10, review and handoff is M11, and isolated evaluation is M12.

## Priority 1: needed to start S2

The owner decided all six on 2026-12-14, each as recommended.

### D-01: Precedence of the source materials

**Decided by the owner on 2026-12-14: option a.** The proposed order of precedence is confirmed.

**Decision required.** Confirm or correct the order in which the starting materials prevail when they disagree.

**Background.** The [Source Materials Review](source-materials.md#precedence) proposed this order: rules, roles and RFC 000; the task prompts; the owner's questions in SRC-A; the answers in SRC-A; SRC-B; SRC-C. The owner has not confirmed it yet. The requirements page already applies it. Six of the 38 conflicts below are settled by it (X-03, X-14, X-16, X-18, X-19, X-38).

The last of these shows the order at work. The owner's prompts in SRC-A speak of a tool for genetic programming and symbolic regression. The task prompts, written later, ask for a general-purpose framework with GA first. Under the proposed order the task prompts prevail.

The order settles what was asked for. It does not settle which design is better: where a lower-ranked source has the better technical idea, an ADR can still adopt it.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Confirm the order | Conflicts settle without a question to the owner each time. It matches how the task prompts name the documents: SRC-A is "the original requirements document", the others "research results" | None found |
| b. Another order | — | The rows that were settled by the order are reviewed again |
| c. No order | Each conflict is judged on its own | Every conflict comes to the owner |

**Risks.** A wrong order puts wrong rows in the baseline. The damage is contained, because every row cites its sources.

**Schedule and scope.** None for option a.

**Recommendation.** Option a.

**If delayed.** S2 would rest on an assumption, and its ADRs would have to be revisited if the order changed.

### D-02: Requirements baseline and non-goals

**Decided by the owner on 2026-12-14: option a.** The baseline and the non-goals are approved as proposed. The rows that waited for D-03, D-04 and D-06 moved with those decisions, and the baseline was 256 of 298 rows:

- REP-09 states the promise of D-03, and REP-14 is added for math functions in software.
- QLT-09 is narrowed to the core layer, and is kept.
- Of the four rows that waited for D-04, INT-02 and INT-05 are kept as conditions on a listener, INT-04 waits for Q-41, and INT-07 goes to the backlog.

[Requirements](requirements.md) carries the current state. Since the approval, answers to design questions have moved the rows that waited for them, and each such row names the ADR. The numbers in the request below are those of the proposal.

**Decision required.** Approve the proposed baseline of the [Requirements](requirements.md) page, and its non-goals, as a whole or with changes.

**Background.** This is the approval gate of the requirements phase: the owner approves major requirements and scope, and the architect then establishes them as the baseline. The proposal is the 252 rows marked Binding, Keep or Add, out of 297, and the non-goals N-01 to N-12.

Approval means that the architecture is designed against these rows. It does not mean that every row is built: the milestones of stage S4 decide the order, and whether a backlog row is built at all.

The owner need not read 297 rows to decide. The places where the architect departs from the sources are few:

- 27 rows added by the architect (status Add).
- 5 rows where the objective is kept and the means changed (status Change): EVL-03, GA-05, REP-08, SAF-11, SAF-13.
- 2 rows recommended against (status Decline): INT-09, VER-18.
- 6 non-goals proposed by the architect: N-07 to N-12.
- 18 rows held as backlog, most of them from SRC-C's catalog of algorithms.

If D-03 and D-06 are decided as recommended, three rows change with them: REP-09 states the single promise; a row is added for math functions in software; QLT-09 moves from Decide to Keep, narrowed to the core layer.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Approve as proposed | S2 starts from a fixed base | — |
| b. Approve with changes | The same, with the owner's corrections | — |
| c. Approve the Binding and Keep rows only | The architect's additions are each argued in an ADR before they count | S2 and S3 take longer; the additions carry most of the safety and reproducibility detail |
| d. Do not approve | — | S1 is reworked; S2 waits |

**Risks.** A baseline approved unread. The list of departures above is meant to prevent that.

**Schedule and scope.** The baseline is the scope of S2. Approval does not freeze it: a later change goes through an ADR or an RFC.

**Recommendation.** Option a or b.

**If delayed.** S2 has no base to design against. The architect can prepare analysis, but cannot establish the baseline.

### D-03: The reproducibility promise

**Decided by the owner on 2026-12-14: option d.** gefe makes one promise, and the design holds it by construction: a run is determined by the gefe version, the configuration, the data and the seed (REP-09).

**Decision required.** What exactly gefe promises when it says that a run can be reproduced.

**Background.** Reproducibility is the third of the owner's six priorities, ahead of performance. Every source says "same seed, same result", and none says across what. Six **verified** facts make the answer a real choice:

- The random generators that the sources name are documented as non-portable ([Source Materials Review](source-materials.md), check 2).
- Named, portable generators exist, but the sampling routines built on a generator have changed their output between library versions ([Initial Investigation](investigation.md), check 4).
- The standard library leaves the precision of 31 `f64` functions unspecified, among them `sin`, `exp` and `powf` (Source Materials Review, section 5).
- This is not a remote possibility. One program, built for two Linux targets on one machine, gave different results for nine of eleven math functions. A software implementation gave identical results in both builds, and in a WebAssembly build as well (Initial Investigation, check 9).
- A dependency can change a result in an update that counts as compatible. Two such versions of one math crate gave different results for `cbrt` (Initial Investigation, check 11).
- A random stream per thread makes a result depend on scheduling.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Same build only: one binary, one platform, one thread count | Cheapest. Needs little beyond an explicit generator | A result changes with the number of threads. Weak for a stated priority |
| b. A tiered contract: guaranteed on one platform for any thread count; a goal across platforms, for runs that use only portable primitives | Honest about what can be held | The user has to track its conditions, and they are easy to misread: "the same platform" would have to exclude a build for the same machine with another C library. It also keeps two evaluation paths, a portable one and a faster one |
| c. Identical everywhere: all platforms, all versions | The strongest promise | Every numeric routine is frozen for good; a fix to an algorithm becomes a breaking change |
| d. One promise that holds by construction (see below). No faster path exists that would weaken it | One sentence, with no condition for the user to track. One evaluation path to build, test and explain | Math functions are computed in software. In a first measurement against GNU libc, `pow` cost four to five times as much per call, `exp` 2.7 times, `ln` and `tanh` 1.5 times, and the other seven functions about the same. Every supported platform needs a CI job that compares results |

The promise of option d:

1. **A run is determined by four things:** the gefe version, the configuration, the data and the seed. With the same four, the result is the same on every supported platform and for any number of threads.
2. **Code that the user supplies has to be deterministic itself.** gefe offers its portable math functions for that purpose.
3. **A run that the clock stops** reports the counts at which it stopped, and can be repeated with them (REP-12).
4. **Another gefe version may give other results.** The release notes say when.

Behind the promise stand rules for the design, not conditions for the user:

- a named generator, and sampling routines that gefe owns;
- random streams per logical unit;
- orderings that are total;
- math functions in software;
- fixed-width types wherever a result depends on them;
- every dependency that takes part in computing a result pinned to an exact version, or its code carried by gefe.

**Risks.** The cost of option d is measured for single function calls only, on one machine. Its cost on a whole run is not known yet. The agreement of results is shown for three builds on one machine; other processor families are not tested yet. A later speed-up of a math function that changes one bit of one result is a result-changing release. With option a, an adopted candidate may not be reproducible on a reviewer's machine. With option c, the promise may have to be withdrawn later, which costs more trust than never making it.

**Schedule and scope.** Option d adds to step 1: the choice of generator, gefe's own sampling, total orderings, and determinism tests across thread counts and platforms. It adds to step 2 the math functions in software, from a dependency or from gefe's own code (Q-13, Q-20).

**Recommendation.** Option d. It replaces an earlier recommendation of option b. The check named above showed how much "the same platform" would have to exclude, and a promise with such conditions invites misunderstanding (PRN-02). The promise is published for a platform only when tests on that platform demonstrate it.

**If delayed.** The questions on random numbers (Q-03), evaluation semantics (Q-13) and parallel evaluation (Q-16) cannot be closed. They sit at the bottom of the core design.

### D-04: Governed execution and external interfaces: how far, and when

**Decided by the owner on 2026-12-14: option a.** The boundary is designed now. Governed execution is built as a library and a local command line. No daemon and no listener is built until the owner schedules one, and a listener is then a crate and a binary of its own.

**Decision required.** Which parts of governed execution gefe builds itself, and when: governed job execution as a library with a command line; a daemon; HTTP and MCP listeners.

**Background.** SRC-A describes a job layer, a daemon and listeners for HTTP and MCP. The owner asks that responsibilities for "production integrations and external interfaces" be defined (T2), and places governance in the later part of the implementation order (T4). No direction names a listener.

A listener brings three things that nothing else in the project needs. Authentication and authorization, which SRC-A names and no source specifies (INT-04). A server or an async runtime, against the priority of minimal dependencies. And the widest attack surface of the project (threats TH-09, TH-10 and TH-17 in the [Threat Inventory](threat-inventory.md)).

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Design the boundary now. Build governed execution as a library and a local command line. No daemon and no listener until the owner schedules one | The safety work goes into the part every user needs. The core and its dependencies stay small | A later listener may expose gaps in the job model |
| b. Option a, plus a local daemon that takes jobs from files, without a network | Unattended batch operation | A long-running process to operate and secure, before anyone has asked for it |
| c. Daemon and listeners are in the roadmap from the start | Matches SRC-A's fullest picture | Access control, a server stack and a second threat model, before the engine exists |

**Risks.** Option a: the job model is designed without a real remote client. Mitigation: design requests and states as if one existed, with repeatable requests and explicit states (JOB-01, JOB-02). Option c: scope and security load at the wrong time.

**Schedule and scope.** Option a keeps step 3 at guardrails, gates, job execution and audit artifacts. Option c adds a body of work of its own.

**Recommendation.** Option a. HTTP and MCP stay possible later as thin adapters over the same job layer (INT-01). A listener, if one is built, is a crate and a binary of its own, never a feature of an existing binary: what a program can do stays visible from which program it is.

**If delayed.** The threat model of S3 must be written for the widest option.

### D-05: The six priorities as a tie-break

**Decided by the owner on 2026-12-14: option a, with the addition recommended.** The order of the six priorities is the default tie-break; an ADR may depart from it, and says why. Clarity for users is not ranked among them. It is a condition that every decision on something a user sees has to meet (PRN-02).

**Decision required.** Whether the order in which the owner named the six priorities also decides when two of them conflict.

**Background.** The priorities are correctness, safety, reproducibility, maintainability, performance and minimal dependencies. Conflicts are already in sight: reproducibility against performance (software math functions; D-03), safety against performance (checked arithmetic, step counting), performance against minimal dependencies (a thread-pool crate), maintainability against performance (flat trees, recycled buffers).

| Option | Benefits | Drawbacks |
|---|---|---|
| a. The order is the default tie-break. An ADR may depart from it, and says why | Trade-offs are argued once, not in every ADR | A small gain in a higher priority can cost much in a lower one. The exception clause is there for that |
| b. No ranking | Each case on its merits | Every trade-off argues the ranking again |
| c. Another order | — | — |

**Risks.** Low either way.

**Schedule and scope.** None.

**Recommendation.** Option a, with one addition. The six priorities do not name what the design principles put beside them: that APIs and interfaces do not confuse users or invite misunderstanding (PRN-02). The architect proposes not to rank it as a seventh priority, which could then be traded against performance or dependencies. It is a condition that every user-facing decision has to meet, as correctness is: an interface that is misread produces wrong results as surely as a defect does. In practice, every ADR that defines something a user sees answers one question: how could this be misread, and what prevents it?

**If delayed.** Each trade-off in S2 is argued from first principles.

### D-06: `no_std` and embedded targets

**Decided by the owner on 2026-12-14: option d.** The core layer builds with `no_std` and `alloc`, and one CI job builds it for a target that has no standard library (QLT-09). No embedded platform is promised.

**Decision required.** Whether gefe builds without the standard library, and what that is to mean.

**Background.** Only SRC-C requires it, with CI jobs for a WebAssembly and an embedded target. SRC-C was written without the requirements. SRC-A mentions `no_std` once, as a consideration in one of four proposals. The owner's direction does not mention it.

The question has two parts, and they are better kept apart.

- **A promise to users:** embedded or bare WebAssembly targets are supported platforms. The owner's direction does not ask for it.
- **A rule for the design:** the lowest layer builds without the standard library. This is worth having for a reason that has nothing to do with embedded use. A crate built for a target without the standard library cannot open a file, read an environment variable, read the clock or start a thread: the compiler refuses (**verified**, [Initial Investigation](investigation.md), check 10). The standard hash map is absent too, and its order of iteration changes from one run to the next (**verified**, check 12). The pure core (ARC-03), the ban on switches in the core (SAF-12) and part of the rule against hidden inputs (REP-13) then stop being rules that reviewers watch. They become properties that the build checks, for the core and for everything it depends on. One way around remains: a foreign function called through `unsafe` code. SAF-16 forbids that in the core's own code, and the few dependencies of the core are reviewed for it.

The cost is real. A `no_std` crate cannot use the standard hash map, clock, threads or files, and **verified** on Rust 1.100.1: without the standard library, `f64` has no `sin`, `exp`, `ln`, `powf`, `sqrt` or `floor` (check 8). Math functions then come from software. Option d of D-03 needs the same for another reason, so that cost is paid once.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Not a requirement. Keep the core free of needless `std` use | No cost now. The option stays open | The purity of the core rests on review. Without a gate, `std` use creeps in |
| b. Supported platforms: the core crates build for embedded and WebAssembly targets, tested in CI (SRC-C) | Embedded and WebAssembly use | A promise nobody has asked for, with a test matrix of its own |
| c. A stated non-goal | Simplest design | Closes the option. Purity rests on review |
| d. A rule for the core layer only: engine, representations and built-in evaluation build with `no_std` and `alloc`, and one CI job builds them for a target that has no standard library. No embedded platform is promised | The compiler enforces the pure core. Fewer ways to lose determinism by accident. Other targets stay possible at no further cost | Every API of that layer avoids `std` types. The clock and the threads are supplied by the layer above. Maps need thought, because the standard hash map is not available. Contributors meet a constraint |

**Risks.** Option d: friction in daily work, and the temptation to promise embedded support because the build happens to work. The documentation says plainly which platforms are tested (D-09). Option a: the option closes silently.

**Schedule and scope.** Option d constrains the first trait and costs one CI job. Option b adds to every step.

**Recommendation.** Option d. It replaces an earlier recommendation of option a, for the reason given in the background: the rule is the cheapest check of a property that the design needs anyway. If a capability proves too costly without the standard library, an ADR records the exception, and a lint takes the place of the build check for that crate.

**If delayed.** The core's error, collection and time types cannot be closed. Adding the rule afterwards is expensive.

## Priority 2: needed during S2 or S3

### D-07: Names

**Decided by the owner on 2026-12-15: option a.** The crates are `gefe` and `gefe-*`, and the commands are `gefe`, `gefe-job`, `gefe-review` and `gefe-check`. [ADR-0002](../adr/0002-workspace-layout.md) is accepted with it. Reserving the names is decided when the first crate exists: it means publishing, and needs the owner's authorization for that route.

**Decision required.** The names of crates and commands.

**Background.** Every name in the sources is a placeholder: `gp-*` and `evosr` in SRC-A, `evo_core` and `repr_*` in SRC-B, `evo-*` in SRC-C. A name that says only GP, or only symbolic regression, contradicts the scope. Proposed: `gefe` for the facade crate and the command, `gefe-*` for member crates.

**Checked by the owner:** the names are free on crates.io, as the owner reported on 2026-12-14. The architect has not looked them up.

**From stage S2.** [ADR-0002](../adr/0002-workspace-layout.md) makes the list concrete. Crates: the library `gefe`, and `gefe-math`, `gefe-core`, `gefe-engine`, `gefe-ga`, `gefe-expr`, `gefe-gp`, `gefe-sr`, `gefe-artifact`, `gefe-gate`, `gefe-report`, `gefe-cli`, `gefe-job`, `gefe-review` and `gefe-viewer`. Commands: `gefe`, `gefe-job` and `gefe-check`. The list of member crates is newer than the owner's check.

**From stage S3.** [ADR-0025](../adr/0025-review-model.md) adds one command, `gefe-review`, in the crate of that name. The commands are now four: `gefe`, `gefe-job`, `gefe-review` and `gefe-check`.

**From stage S4.** The names are written into the first manifest, so the plan needs this decision before the RFC of its first milestone is accepted. The plan does not reserve the names: the first route to users is the repository at a tag, and publishing on the package registry is asked for by itself, at the review of the first release ([ADR-0034](../adr/0034-releases-and-distribution.md)).

| Option | Benefits | Drawbacks |
|---|---|---|
| a. `gefe` and `gefe-*` | Consistent with the project's name. The names are free | — |
| b. Another scheme | — | — |

A separate matter is whether to reserve the names early. Reserving means publishing, which is irreversible and needs the owner's explicit authorization.

**Risks.** A free name is held only once a crate is published under it. A name that is taken before then costs a rename, and the cost grows with every document and crate.

**Recommendation.** Option a. Decide on reserving when the first crate exists.

**If delayed.** Stage S2 used the names provisionally. ADR-0002 cannot be accepted before the names are, so the two are decided together. Every further document that uses a name raises the cost of changing it.

### D-08: Trust in user-supplied evaluators

**Decided by the owner on 2026-12-15: option b, on the revised request below.** Code that a user supplies is trusted, and guarded. From the first release of the library, every search checks its evaluator inside the process: the answers that the caller states, and a sample of candidates that is evaluated twice, each counted and stated in every result. Evaluation in a worker process is a milestone of its own, after governed execution and review. Governed execution takes no code of the user's own before that. [ADR-0021](../adr/0021-trust-boundaries.md) and [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md) are accepted with the decision. What it does not make safe is listed under "Risks" below, and is entry 1 of the ledger of [Residual Risks](residual-risks.md).

*Revised on 2026-12-15. The first request recommended to say plainly that such code is trusted, and to defer isolation. The owner asked: "Is it safe enough? Guards, validation and so on sometimes work well. Human can make mistakes and we should consider to care for it." The answer is that it was not, and the first recommendation is withdrawn.*

**Decision required.** How gefe treats fitness functions and observers that a user writes in Rust: what it trusts, what it checks, and whether it builds a process boundary for them.

**Background.** SRC-B lists user-supplied fitness code as untrusted and proposes a sandbox, while its own API takes a closure that runs inside the process. SRC-A wants evaluators without side effects and without access to network or files. A Rust closure compiled into the user's program can do whatever the program can, and gefe cannot restrict it. The owner asks for attention to "evaluator isolation" and to "memory and execution limits" (T3).

The first request treated this as one question: trusted or not. It is two, and they have different answers.

| What a mistake in an evaluator does | Can gefe see it from inside the process? | What answers it |
|---|---|---|
| It returns something that contradicts itself or its contract: a value that is not finite, a wrong number of values, a different value for the same candidate, a value that depends on the thread or on the order | Yes, most of it | Checks that gefe makes itself, in every run |
| It is wrong in the same way every time: a sign, an index, the direction of better | No. Only the author knows the right answer | The author states answers that they know, and gefe checks them before the run |
| It takes what it should not: it never returns, or it uses up memory | It can be seen, and not ended. A thread that does not cooperate cannot be stopped, and a process cannot cap the memory of one call | A boundary between processes |
| It does what it should not: it reads files, or uses the network | No | Nothing in gefe. The rights of the process are the user's to set |

A user who makes one of these mistakes is not an attacker. They are the person gefe is for, and the commonest of the mistakes, a fitness function that is not a pure function of its candidate, is silent: the run ends, and its result is wrong and cannot be repeated. A statement in the documentation does not help someone who does not know that they made a mistake.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Trusted, and said plainly. Isolation deferred. The first recommendation | Small. No dependency | Nothing catches a mistake. The reproducibility promise, which is gefe's first, fails silently for whoever makes the commonest one |
| b. Trusted, and guarded. Checks inside the process from the first release: answers that the caller states, a sample of candidates that is evaluated twice, and the checks on values that the design already has. Evaluation in a worker process is planned as a milestone of its own, after governed jobs. Governed execution takes no such code before that | The mistakes that can be seen are caught from the first release, by default and without a switch. The ones that cannot are answered by a boundary that has a place in the plan. "Governed" keeps one meaning | A second evaluation for a few candidates. One more milestone and one more release. A hang is ended only in a run that uses workers, and only from that milestone on |
| c. A process boundary for every evaluation, from the first release | The strongest answer at once | The boundary would be designed before gefe has a result format, a job or a measured cost of an evaluation. A fitness function as a closure, in fifteen lines, would not be possible as designed |
| d. A WebAssembly sandbox | Strong isolation inside one process | A heavy dependency. Users must compile their evaluators for it. Rejected in stage S2 for candidates, for the same reasons |

**Risks.** Option b does not make a user's own code safe. What remains is entry 1 of the ledger of [Residual Risks](residual-risks.md), and the record lists it:

- An evaluator that never returns cannot be ended inside the process. Isolated evaluation ends it for a run that uses workers. A run inside the process stays as it is, also afterwards.
- A function that is wrong in the same way every time passes every check, unless its author states an answer that shows it.
- The second evaluation samples, and stays inside one process. It does not find a difference on a candidate that was not chosen, one that shows only between two processes, or one that an evaluator's own cache hides. A repeated run finds the first two.
- The checks ask the evaluator. An operator or a mapping of the user's own that draws its own random numbers is found only by a repeated run.
- **The limit on memory may not be reachable.** Ending a process needs only the standard library. Limiting its memory needs `unsafe` code or a dependency at run time, and gefe's rules exclude both today. The design of isolation has to choose among a limit set from outside, an exception that the owner decides, and no limit on a platform.

The checks are a help against a mistake. They are not a defense against someone who wants to pass them.

**Schedule and scope.** Option b adds four criteria to milestone M2 and one to M3, and one milestone, M11, with a release of its own. The checks cost a second evaluation for a fixed, small number of candidates: some at the start of a run, and one in each later batch. The RFC of M2 names the number, and M2 measures what it costs as a share of the time of a run. Two questions of design follow. Q-46 asks what the formats have to leave room for, and is answered before the result format is built, so that isolation adds to the formats later and reverses nothing. Q-45 is the mechanism, and is answered before the RFC of M11.

**Recommendation.** Option b. Its design is [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md), and [ADR-0021](../adr/0021-trust-boundaries.md) is revised to agree with it. Both are proposed, and are decided together with this decision. The record changes one point of two accepted records, and says so: the evaluation limit bounds the evaluations of the search, and the check evaluations are counted and stated beside them.

What the first recommendation got wrong: it counted the cost of the checks and of the boundary, and not the cost of a silent wrong result over the life of the project. A framework whose first promise is that a run can be repeated has to notice when the user's own function breaks that promise.

Three points of the design are choices that the owner may want to see:

1. **The checks have no switch.** A check that can be turned off is turned off where it is needed most, and a result would then have to say which kind it is. The cost is bounded instead.
2. **A difference ends the run.** It is not a warning. A run whose evaluator gave two values for one candidate has no result that means anything.
3. **Stated answers are asked for, and not required.** A run without them starts. Every result states how many were stated, also when it is none, and the summary of a result with a user's own evaluator says it in a sentence. Requiring them would make the first search longer than the fifteen lines that the owner's requirements ask for, and an author who has to invent an answer learns nothing from it.
4. **The check evaluations are counted by themselves.** Counting them as evaluations of the search would make a run differ from the same search driven by hand, and a limit on evaluations would buy fewer than it says.

**Not verified.** No code exists. Whether a second evaluation on another thread finds the common mistakes, and whether it can be made without a step in sequence after each batch, is checked against working code at the start of milestone M2. What each platform offers to limit the memory of a process has not been looked at: it is part of question Q-45.

**If delayed.** The RFC of milestone M2 cannot be written, because its criteria depend on the answer. Milestone M1 does not depend on it.

**What stays from the first request.** Governed execution takes no code of the user's own until a boundary exists: a job that runs such code in its process cannot promise its limits, its gates or its records. A GA with a fitness function of the user's own runs through the Rust API, and its result says `library`. Symbolic regression and the bundled problems are available as governed jobs. The second review proposed a second kind of governed result, marked as "configuration governed only", for a job with user code. The architect still recommends against it: two kinds of result under one word invite the misreading that the separation exists to prevent (D-05). With isolated evaluation in the plan, the reason for that second kind is also weaker than it was.

## Priority 3: needed by S4 or later

### D-09: Supported platforms and minimum Rust version

**Decided by the owner on 2026-12-15, in the owner's own terms and not as recommended.** Starting with Linux is a good approach. During the development of the 0.x versions it is essential to ensure support for Windows and macOS that is equivalent, or as close to equivalent as possible. The minimum Rust version need not be set in stone: it is determined flexibly, by reassessing the situation and seeking the best answer as things evolve. This is the decision. How it is carried out is [ADR-0036](../adr/0036-platforms-and-rust-version.md). The owner confirmed that record on the same day, with the four points at which it goes beyond these words: which three pairs of system and processor are supported; what stays on Linux alone, which is the deciding measurements and the gates that examine the code; that the minimum version starts at 1.89; and that it never changes within a version line. The recommendation below gave macOS and Windows a lesser role, and it does not stand.

**Decision required.** The platforms gefe supports, and the oldest Rust version it builds with.

**Background.** SRC-C sets the minimum at 1.85, the first version with the 2024 edition. Stable Rust is 1.100.1. The CI matrix (VER-15) and the platform list of the reproducibility promise (D-03) depend on the answer.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. 1.85, the floor of the edition | Widest reach | Every dependency and language feature is held to it |
| b. A recent stable version at the first release, with a stated update policy | Freedom to use the current language | Narrower reach |
| c. No promise before 1.0 | No constraint | Users cannot plan |

**From stage S2.** The crates admitted by [ADR-0018](../adr/0018-dependencies-and-features.md) set a floor of their own. In the versions looked at, `clap` needs Rust 1.85, and the test tools `proptest` and `sha2` need 1.88. Option a can therefore hold for building gefe, but not for running its tests.

**From stage S3.** The lock that tells a job at work from an interrupted one is in the standard library since Rust 1.89 ([ADR-0026](../adr/0026-audit-integrity.md)), so the governed command and `gefe-review` need at least that. The file facilities and the check of the floating-point environment were tried on Linux on x86-64 only ([Security and Reliability Review](../design/security-review.md#evidence), checks 1, 6 and 7). For Windows, the library's documentation says that a file which is opened only for appending cannot be locked (check 9). The design locks an empty file of its own, and that lock was tried on Linux alone (checks 10 and 11). A platform is named as supported once the comparison of whole runs has passed on it ([ADR-0028](../adr/0028-testing-strategy.md)).

**From stage S4.** The design of CI is [ADR-0033](../adr/0033-ci-and-gates.md). It tests the platforms that this decision names, and the plan assumes the three of the recommendation. Its gates run with one stable version, which a file in the repository names, and one job builds and tests with the minimum version. Nothing about the hosted service was verified: this stage had no network access.

**Recommendation.** Option b, in this form. Rust 1.89 is the minimum for every crate: it is one number, it is the lowest that the commands of governed execution and of review can have, because they use the file locks of the standard library, and every test runs with it. It is eleven releases behind the stable version of today, 1.100. It rises only in a minor release, and the changelog names it ([ADR-0034](../adr/0034-releases-and-distribution.md)). The platforms: Linux on x86-64 as the reference, with macOS on aarch64 and Windows on x86-64 beside it. macOS and Windows are named as supported once the comparison of whole runs has passed there. With option d of D-03, "supported" has an exact meaning: a platform on which CI shows the same results as on the reference platform. State only what CI tests.

**If delayed.** The RFC of the first milestone cannot be accepted: its manifests and its CI state the minimum version and the platforms.

### D-10: Viewer technology

**Decided by the owner on 2026-12-15: option a.** Reports without a display come first. The toolkit of the viewer is chosen by a trial against the GUI rules, when the viewer is planned. The request below names the milestones by their numbers of that day: the reports were M12 after the owner's review of the plan and are M10 today, and the viewer is M13.

**Decision required.** The technology of the interactive viewer: a native toolkit, or a web or hybrid one.

**Background.** The owner's GUI rules apply to either kind. They require several languages, and hooks for automated tests: a window size set at launch, redirectable directories, theme and locale fixed by the application's own configuration file, and actions reachable through the accessibility interface (VIS-05 to VIS-07). These rules narrow the choice more than the sources do. SRC-A leaves the choice open, because the artifact schema is the contract and the viewer is replaceable.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Static reports first, without a GUI toolkit. Choose the toolkit when the viewer is planned | The choice is made with current facts and a working artifact format | Interactive review comes last |
| b. Choose a native toolkit now | Early prototypes | A choice made years before use |
| c. Choose a web or hybrid toolkit now | The same | The same |

**From stage S4.** The plan follows option a. Reports without a display are milestone M11. The viewer is M12, which is planned in detail after this decision and after the design of the viewer (Q-40).

**Recommendation.** Option a. S2 fixes only the artifact contract and the headless reports (VIS-10). The toolkit is chosen with a trial against the GUI rules.

**If delayed.** Nothing before milestone M12, as long as artifacts carry what the views need (ART-05).

### D-11: Public policies

**Decided by the owner on 2026-12-15: option a.** A policy for reporting vulnerabilities is in the repository before the first release. A contribution policy is written when the first crate exists.

**The contribution policy exists since 2026-12-16:** the file `CONTRIBUTING.md` at the top of the repository. The owner approved its draft on 2026-12-15, with four points, and asked that each be checked once more. The text follows the draft. The check added that a carried file is not changed by a pull request and that a first run waits for a maintainer, and made the sentences on tests and on vulnerabilities say exactly what holds today. What is accepted now: reports, questions and small corrections, and a larger change only after a word, inside an accepted RFC. A contribution is under the license of the project by section 5 of that license, with no further signature. Conduct is three plain sentences, and a full code is adopted when the project has contributors. A vulnerability is to be reported through the private reporting of the host, which is not switched on yet: until then the policy asks for an issue without any detail. The policy for reporting vulnerabilities is still to come, before the first release.

**Decision required.** Whether and when the repository gets a contribution policy and a policy for reporting vulnerabilities.

**Background.** Neither exists. The owner's rules keep the public contribution policy apart from internal working arrangements. A project that promises safety should say how to report a vulnerability before its first release.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. A vulnerability-reporting policy before the first release. A contribution policy when the first crate exists | Each arrives when it is needed | — |
| b. Both now | Early clarity | Policies for code that does not exist |
| c. Neither before 1.0 | No effort | Reports have no channel |

**From stage S4.** The plan needs the policy for reporting vulnerabilities before release 0.1.0, and before anything is published on a package registry ([ADR-0034](../adr/0034-releases-and-distribution.md)). A contribution policy is needed before the first pull request from outside can arrive. CI gives such a request no more than read access ([ADR-0033](../adr/0033-ci-and-gates.md)).

**Recommendation.** Option a.

**If delayed.** Nothing before the first release.

## Added in stage S3

### D-12: Acceptance of the residual risks

**Decided by the owner on 2026-12-15: option b, on the revised request below.** The owner accepts the eleven residual risks as the ledger of [Residual Risks](residual-risks.md) holds them: eight as lasting, and three for a time, which are the risks of a user's own code, of memory that is not capped, and of a job that is lost when it is interrupted. Accepted risks are kept in that ledger, by the rules of [ADR-0038](../adr/0038-residual-risk-ledger.md), which is accepted with the decision. The terms of entry 12 are confirmed with it.

*Revised on 2026-12-15. The first request recommended to accept the eleven risks as stated. The owner asked for a careful review against what the owner wants of the design, and whether accepted risks should be documented and managed in a schedule or a ledger. The first recommendation is withdrawn.*

**Decision required.** Whether the owner accepts the residual risks that remain after the design, in the form in which the ledger of [Residual Risks](residual-risks.md) holds them: eight as lasting, three for a time, and every one with a point at which it is looked at again. And whether accepted risks are kept in that ledger, by the rules of [ADR-0038](../adr/0038-residual-risk-ledger.md).

**Background.** The charter reserves the acceptance of significant risk to the owner. Stage S3 designed the safeguards and reviewed them ([Security and Reliability Review](../design/security-review.md)). Eleven risks remained, each stated where it arises ([Threat Model](../design/threat-model.md#residual-risks)).

The review of 2026-12-15 asked three things of each. Can a design remove it, at a cost that is worth it over the life of the project, and not only at the start? If not, what keeps it small, and is that enough? Would a user be confused or misled if nobody told them?

| # | What remains | Can a design remove it? | Result of the review |
|---:|---|---|---|
| 1 | Code that a user supplies can hang, use up memory, break its contract, or do what it should not with files and the network | Partly, inside the process. For time, by a process boundary, in a run that uses it. For memory, perhaps not on every platform | **For a time, in part.** Checks from the first release, and isolated evaluation as a milestone (D-08). What then remains becomes a lasting entry, and is put to the owner then. The first request accepted all of it for good, and that was too early |
| 2 | Memory is bounded by settings and estimated at admission. It is not capped | Perhaps: by a limit that a supervising process sets, where the platform offers one and gefe's own rules allow the call | **For a time.** The design of isolated evaluation says whether gefe sets such a limit (Q-45). The owner decides again with that design, and may then accept the risk as lasting |
| 3 | A candidate that passes every gate can still be wrong for its purpose | No. A gate checks what someone wrote, at a finite number of points | **Lasting.** It is the reason for human review and for the check on receipt |
| 4 | Whoever starts a job names its policy. gefe cannot know who has seen the held-out rows, nor how often they were used to choose | Not without identities and a register of jobs, which D-04 keeps out until a listener is scheduled | **Lasting**, and looked at again with the design of a listener (Q-41) |
| 5 | A consistent rewrite of records is not found without a digest kept outside. A reviewer's name is not verified | Signed records would need keys and their management. An unverified signature would claim more than it shows | **Lasting**, and looked at again before version 1.0 |
| 6 | A receiving system can drop a guard, skip the check, or compute the rule with another math library | No. gefe does not control the receiver | **Lasting** |
| 7 | A bundle that has left is not reached by a later verdict | No. A file can be copied | **Lasting** |
| 8 | A job that a signal, a crash or a power failure ends is lost, and is run again | Yes: a signal handler in platform code, or checkpoints, which are in the backlog | **For a time.** What is lost is time, and never a wrong result. The owner decides again at the release review that follows the first release with governed jobs, when jobs have been run with a release, and before version 1.0 at the latest |
| 9 | The reproducibility promise is shown only where the comparison ran, and it assumes a process whose floating-point environment nobody changed | No. Evidence exists per platform | **Lasting, and smaller than it was:** the comparison runs on three platforms from the first milestone (D-09) |
| 10 | Carried code can hold a defect that its reference does not reveal | No | **Lasting** |
| 11 | Tests do not show the absence of defects | No | **Lasting** |

**One risk was missing from the list.** Governed jobs are released before anyone outside the project has reviewed the governed path. The owner accepted that with D-14, for a time. It is entry 12 of the ledger. The risk is not part of this decision. The terms of the entry are, like those of every other entry: what reopens it, and where a user is told.

**Why risk 8 is not removed now.** Ending a job in order on a signal needs platform code in the one program that writes records, and checkpoints need a format for the state of a search. Neither changes what a result is: a lost job is repeated bit for bit. And nothing is known yet about how long jobs run in use. Deciding it with that knowledge costs nothing meanwhile, as long as the point of the decision is fixed and cannot be forgotten. If the owner wants it removed before governed jobs are first released, it is a body of work in the milestone that builds jobs.

**The ledger.** The owner asked the architect to consider whether accepted risks should be documented and managed in a schedule or some kind of ledger. They should. A risk that is accepted and then forgotten is the danger. The first request tied each risk to the risk register, which holds every risk of the project, of every kind, and nothing brought one of them back to the owner. The ledger is one page with only these risks. Its rules are a record of their own, [ADR-0038](../adr/0038-residual-risk-ledger.md), because they change the release procedure: only the owner accepts, with a date; an entry is lasting or for a time; each is looked at again at every release review, and the release report gives its state; each names what reopens it at once; each names where a user is told, and the release review checks that the page says it; a new residual risk enters through a milestone and is put to the owner by the next release; nothing is deleted. The entries for a time are also in the [roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md), with the point at which each comes back.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Accept the eleven as stated. The first recommendation | Nothing is added | Three risks are accepted for good that a design can reduce or end. Nothing brings any of them back to the owner |
| b. Accept as the ledger has them: eight as lasting, three for a time, each with its review and its trigger | Each risk is accepted for what it is. The three that can be reduced have a point of decision. The owner sees all of them at every release | A step at every release review. One page to keep true |
| c. As b, and remove risk 8 before governed jobs are first released | No job is lost to a signal | Platform code in the runner, built before anything is known about how long jobs run |
| d. Do not accept one or more | No implementation on a basis the owner rejects | The design of the part concerned is reopened, and the plan is revised for it |

**Risks.** Under option b the ledger can become a form that is filled in. Two things work against that: the release report cannot be complete without the state of every entry, and an entry for a time names the milestone or the decision that ends it, so that a milestone which is moved shows in the entry. Risks 1, 4 and 6 are those a user most easily overlooks, because each lies just outside what the software can see.

**Schedule and scope.** Option b adds nothing to a milestone beyond what D-08 adds. It adds a step to every release review. Under option c the milestone that builds jobs grows. Under option d the design of the part concerned is reopened.

**Recommendation.** Option b. **Not verified:** the recommendation rests on a design. No code exists, and the reviews of stage S3 share one method ([Security and Reliability Review](../design/security-review.md#limits-of-this-review)).

**If delayed.** Work on the first milestone cannot start without this decision, because it would be implementation on risks that nobody accepted. The RFC of the first milestone can be written.

## Added in stage S4

### D-13: The implementation plan

**Decided by the owner on 2026-12-15: option a.** The plan is authorized, with the allowances and targets of [ADR-0032](../adr/0032-measurement-and-allowances.md) and the release rules of [ADR-0034](../adr/0034-releases-and-distribution.md), which are accepted with it as they were put. The owner added: "It's generally good, but it might be a good idea to break it down into phases a little more and define the phases more specifically." The architect proposes eight phases in the place of five, each with rules that cut it and seven points that define it ([ADR-0031](../adr/0031-milestones.md), [Implementation Plan](implementation-plan.md)). That cut is the architect's answer to the suggestion. The owner confirmed it on the same day, and [ADR-0031](../adr/0031-milestones.md) is accepted. Later on that day the architect read the plan against the owner's staged tasks (TASKS), which name visualization and human review together, and asked whether the views of a result should come in the release that brings review, with the recommendation that they should. The owner decided so: the reports are built in the phase of governed execution, before review, that phase holds four milestones, and the phases are seven ([ADR-0039](../adr/0039-reports-with-review.md)). The request below is as it was put: it speaks of twelve milestones in five phases.

**Decision required.** Whether the owner authorizes the plan of work: twelve milestones in five phases, the criteria by which each is accepted, the allowances and targets, a release at the end of each phase, and what a version of gefe means. Three records are decided with it: [ADR-0031](../adr/0031-milestones.md) on the milestones, [ADR-0032](../adr/0032-measurement-and-allowances.md) on measurement, allowances and targets, and [ADR-0034](../adr/0034-releases-and-distribution.md) on releases and distribution. The decision authorizes the plan. It does not start implementation.

**Background.** The charter reserves the roadmap, the major milestones and every release to the owner. Stage S4 turned the architecture and the safety design into an order of work ([Implementation Plan](implementation-plan.md)). The owner names three groups of work and their order: a working GA foundation; tree-based GP and symbolic regression; further representations and the capabilities of governance. The plan keeps the order. It cuts the third group in two, the further representations and then governed execution with review, and puts visualization after them. The plan gives sizes and no dates, because no pace has been measured.

Eight parts of the plan are choices of the architect, and do not follow from an earlier decision:

| Part | What is proposed | Record |
|---|---|---|
| The cut | The whole path of an experiment first. Phase 1 ends with a search that is defined, run, validated, recorded, summarized and repeated from the command line, for a GA. Phases 2 and 3 widen each stage. Governed execution and review are built in phase 4, and so meet code last | [ADR-0031](../adr/0031-milestones.md) |
| The releases | One at the end of each phase. Jobs and their review are released together, in the fourth release. Review computes again, and that works only within a version line: jobs that were released alone could never be reviewed. Reports come one release later. Whether a report can show the views that evaluate a candidate for a result or a job of an earlier line is part of question Q-42 | [ADR-0031](../adr/0031-milestones.md), [ADR-0034](../adr/0034-releases-and-distribution.md) |
| The first sets | Four GA genotypes, tournament selection and three schemes of the engine; the tree operators that GP-09 names; problems that are defined by formulas. What the sources list beyond that stays in the backlog, and an RFC takes nothing out of a first set without the owner's decision. Four backlog rows wait for this decision: GA-03, GA-06, SR-09 and VER-17 | [ADR-0031](../adr/0031-milestones.md) |
| Two rows of the baseline that are scheduled in part | CLI-09: every algorithm is reachable from the command line through samples and fits, and a choice of operators and levels of verbosity are not scheduled. CLI-12: the repository at a tag, and the package registry on an authorization of its own; prebuilt programs and container images are not scheduled | [ADR-0031](../adr/0031-milestones.md), [ADR-0034](../adr/0034-releases-and-distribution.md) |
| Operators that the accepted records do not list | Hoist mutation for trees. Uniform reset for real vectors. Uniform reset and step for integer vectors. ADR-0031 changes [ADR-0011](../adr/0011-tree-gp.md) and [ADR-0013](../adr/0013-ga-genotypes-and-operators.md) in these points | [ADR-0031](../adr/0031-milestones.md) |
| What a version means | Releases with the same first two numbers compute the same results. A result names that version line, and a build between two releases carries a version that says so. Only the latest line gets fixes. Every later release reads and verifies the results and the job directories that an earlier one wrote. A review and a bundle are read only by a release of their own line. Requirement REP-16 waits for this. ADR-0034 changes one point of [ADR-0017](../adr/0017-artifacts-and-persistence.md) and one of [ADR-0026](../adr/0026-audit-integrity.md) | [ADR-0034](../adr/0034-releases-and-distribution.md) |
| The allowances | A run with default settings: 10 seconds on one thread, and 256 MiB. The experiment command at its caps: 10 minutes, and 1 GiB. Each first-use path: 5 minutes. A stress run: 30 minutes, and 8 GiB. No run is ended by an allowance. The allowances decide the defaults, the caps of the experiment command and the ceilings of sizes, and through them the largest settings that gefe accepts: the largest population is one at which a stress run of two generations ended within its allowance. ADR-0032 changes one point of [ADR-0022](../adr/0022-limits.md): the ceiling of a limit on an amount of work, such as a number of generations, follows from the arithmetic and is not measured | [ADR-0032](../adr/0032-measurement-and-allowances.md) |
| The targets | Four that a measurement can miss. Each bundled sample solves its problem from its shown seed. Math in software takes at most 1.5 times the time of the platform's functions. The check of intermediate values costs at most 1.6 times for arithmetic alone, and 1.1 times with function calls. Building a generation report takes at most 5% of the engine's own time. A milestone with a missed target is not accepted until the target is met, or the owner has changed it. The owner sets a target for each benchmark at the release review of its phase | [ADR-0032](../adr/0032-measurement-and-allowances.md) |

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Authorize the plan as proposed | The RFC of the first milestone can be written at once. The whole way is visible, and the plan is reviewed at the end of each phase | Twelve milestones are a long commitment, made before any pace is known. Governed execution and review, which no prototype covers beyond the life of a job directory, are tried in code last, and reach users only with the fourth release |
| b. Authorize phase 1 now, and each later phase at the release before it | The least commitment. Each phase is decided with what the one before taught | The later phases stay proposed, and their order can be reopened each time |
| c. Authorize with changes | The owner's order, cut, first sets or values. Three such changes were weighed, and are not proposed: an early, small part of governed execution in phase 1 or 2; a smaller first milestone, with the workspace, CI, the math and the vocabulary alone; and a release of jobs before review exists | The plan is revised before the RFC of the first milestone. An early part of governed execution would be built around GA candidates, for which one gate exists, and built again for expressions. A smaller first milestone would end with nothing that runs a search, and with the traits of the core accepted before an engine and a genotype had used them: the first milestone is cut into units instead, each reviewed by itself. Jobs that are released before review exists could never be reviewed |
| d. Do not authorize | Nothing is built on a plan that the owner does not want | No implementation |

**Risks.** No pace is known (R-35). Formats are used from the third milestone on, and an early mistake is carried (R-19). What an older version line made is computed again only by the last release of that line, which gets no fixes (R-36). The full set of tests exists only on a hosted service, whose properties and cost were not verified (R-37). The run and review layers have no prototype beyond the life of a job directory (R-31), which is why eight milestones start by reading their records against working code, and M13 does when it is planned. Three points of the design are open, and each is answered by an ADR before the RFC that needs it: Q-42, Q-43 and Q-44.

**Schedule and scope.** Options a and b begin with the same work. Under option b, the owner decides again at each of four releases. Authorizing the plan does not start implementation: the architect then writes the RFC of the first milestone and its handoff, and work starts on the owner's word ([ADR-0035](../adr/0035-rfcs-handoffs-and-reviews.md)).

**Recommendation.** Option a. The plan is reviewed at the end of every phase, together with the release, so the owner decides at each of those points in any case. **Not verified:** the sizes are estimates, and the allowances and targets are proposals. No code exists, and nothing in the plan was measured beyond what the checks of stages S2 and S3 measured. How the plan was read, and by whom, is in its last section ([Implementation Plan](implementation-plan.md#how-this-plan-was-reviewed)).

**If delayed.** No RFC is written, and nothing is implemented. The other open decisions can still be taken.

### D-14: The review from outside

**Decided by the owner on 2026-12-15: option b.** The review from outside takes place before a release that the owner names later, and before version 1.0 at the latest. Until it has taken place, the README and the notes of every release that brings governed jobs say so. Each release review of such a release asks the owner again. The request below speaks of phase 4 and of release 0.4.0: governed jobs are first released at the end of phase 5 today, as 0.5.0.

**Decision required.** Before which release someone outside the project reviews the governed path, and who that is.

**Background.** The review of stage S3 recommends the step to planning with three conditions. The third: before a release on which other people rely for governed results, the design and the code of the governed path are reviewed by someone outside the project ([Security and Reliability Review](../design/security-review.md#recommendation)). The review gives the reason. The design was read five times, by readers who worked from the same pages with the same kind of tools, and every reading found faults in the answers to the reading before it. Such readers can share blind spots. The plan carries the condition, and cannot meet it by itself: finding a reviewer, and agreeing anything with one, is the owner's.

The governed path is admission, the policy, the gates, the job directory with its records, review, the bundle and the check on receipt. Phase 4 builds it, and the release that closes phase 4 is the first that brings it, as a whole.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Before the release that closes phase 4, the first with governed execution | No release brings governed execution without the review. One review covers the whole path | The release waits for a party that the project does not control |
| b. Before a release that the owner names later, and before version 1.0 at the latest. Until then every release that brings governed execution says, in its notes and in the README, that nobody outside the project has reviewed it | Work and releases go on. The owner names the release when a reviewer is found. A reader of a release is told what has not been done | A statement can be overlooked, and somebody may rely on governed results before the review |
| c. No review from outside. The owner accepts the risk | No dependence on another party | The limit that the review of stage S3 names stays. A relying party has the project's own word, and nothing else |

**Who reviews.** Someone who took no part in the design or in the code, and who can read Rust and a threat model. The reviewer is given the design pages of stage S3, the [Threat Model](../design/threat-model.md), the code of the governed path, and the release report with its evidence. Each finding is answered, in an ADR or in the code, before the release that the review is for. The architect prepares the material and answers the findings. The choice of the reviewer, and any agreement with them, is the owner's.

**Risks.** Tests and reviews of one kind miss what that kind cannot see (R-28). Under options b and c, a user can rely on governed results that nobody outside the project has examined. Under option a, a release has no date that the project can set.

**Schedule and scope.** No option changes a milestone. Option a puts a step outside the project before a release.

**Recommendation.** Option b, with the question put to the owner again at the release review of phase 4 and at each one after it, together with what was built by then. **Not known to the architect:** whether a reviewer is at hand, and what a review costs. Where one is at hand, option a is the safer choice, and the architect would recommend it.

**If delayed.** Nothing before the release of phase 4. That release then says that the review has not taken place, as under option b.

## Design questions

Each question becomes one or more ADRs in the stage named. "Conflicts" lists the conflicting assumptions that the question settles. "Answer" names the ADRs that answer the question. An answered question is closed, and the owner can reopen it.

### S2: foundations

| ID | Question | Starting points in the sources | Conflicts | Answer |
|---|---|---|---|---|
| Q-01 | **Glossary.** Individual, genotype, phenotype, candidate, fitness, score, objective | The sources use the terms inconsistently. SRC-C calls the record of genotype, fitness and age a "phenotype" | — | [0003](../adr/0003-vocabulary.md) |
| Q-02 | **Core abstraction.** Genotype, phenotype, the mapping between them, operators, evaluator | A names the parts. B has an `Individual` that varies and scores itself. C has `Gene`, `Chromosome`, `Genotype`, `Codec` | X-04, X-05 | [0004](../adr/0004-core-abstraction.md) |
| Q-03 | **Random numbers.** Generator, seed width, streams, sampling routines | B: one generator, passed around. C: child generators per worker or individual. Depends on D-03 | X-08 | [0006](../adr/0006-random-numbers.md) |
| Q-04 | **Fitness model.** Direction, validity, one or several objectives, ordering | B: a bare `f64`. C: validated, scaled and vector types. A: error metrics and complexity | X-29 | [0007](../adr/0007-fitness-and-ordering.md) |
| Q-05 | **Fault model and errors.** Candidate faults and system faults; error types | A contains candidate faults. B aborts. C raises an engine error | X-06 | [0008](../adr/0008-faults-and-errors.md) |
| Q-06 | **Engine control.** Stepwise or to completion; strategies; replacement; stop conditions and stop reasons | A: a job with progress. B: a state machine. C: a pull-based iterator | X-07, X-09, X-30, X-33 | [0005](../adr/0005-engine-control.md) |
| Q-07 | **Workspace.** Crates, dependency direction, facade | See [Architectural Proposals](architecture-proposals.md) | X-02, X-36 | [0002](../adr/0002-workspace-layout.md) |

### S2: representations

| ID | Question | Starting points in the sources | Conflicts | Answer |
|---|---|---|---|---|
| Q-08 | **Tree GP.** Storage, typing, limits, primitive sets | B: a boxed tree. C: a flat postfix array with type tables | X-26 | [0011](../adr/0011-tree-gp.md) |
| Q-09 | **Linear GP.** Instruction set, registers, virtual machine | A and B name it. No source details it | — | [0012](../adr/0012-linear-grammar-graph-gp.md) |
| Q-10 | **Grammar GP.** Grammar format, mapping, validity | A and B name it. B leaves the format open | — | [0012](../adr/0012-linear-grammar-graph-gp.md) |
| Q-11 | **Graph GP.** Its form, and whether a graph library is used | B: general graphs on a graph library. C: Cartesian GP on a node grid | X-27 | [0012](../adr/0012-linear-grammar-graph-gp.md) |
| Q-12 | **GA genotypes and operators.** The first set; how invalid pairings are excluded | C details five genotype families and marker traits | — | [0013](../adr/0013-ga-genotypes-and-operators.md) |

### S2: evaluation

| ID | Question | Starting points in the sources | Conflicts | Answer |
|---|---|---|---|---|
| Q-13 | **Evaluation semantics of built-in interpreters.** Protected operators or invalid results; arithmetic; math functions; budgets | A: safe arithmetic and step budgets. B: a sandbox. C: in-process evaluation | X-11 | [0009](../adr/0009-numerics.md), [0010](../adr/0010-expression-language.md) |
| Q-14 | **Symbolic regression.** Constants, the complexity measure, the front of accuracy against complexity, data split, metrics | A shows the output it wants. No source defines the measure or the fitting of constants | — | [0014](../adr/0014-symbolic-regression.md) |
| Q-15 | **Simplification.** Rules that stay correct in floating point; raw and simplified forms | A requires that meaning is preserved. No source says what "the same" means for floats | — | [0010](../adr/0010-expression-language.md) |

### S2: surroundings

| ID | Question | Starting points in the sources | Conflicts | Answer |
|---|---|---|---|---|
| Q-16 | **Parallel evaluation.** Where it lives, whether it is on by default, how it stays deterministic | A: in the runner, opt-in. B: in the core. C: in the engine layer, on by default | X-23 | [0015](../adr/0015-parallel-evaluation.md) |
| Q-17 | **Observation and telemetry.** Hooks or events; statistics; logging | A and C: hooks and observers. B: logging and metrics crates in the core | X-24 | [0016](../adr/0016-observation-and-telemetry.md) |
| Q-18 | **Artifacts and formats.** Content, schema, versioning, canonical form, what an artifact may contain | A describes the content. No source defines versioning or a canonical form | — | [0017](../adr/0017-artifacts-and-persistence.md) |
| Q-19 | **Persistence.** Serialization, checkpoint and resume | A, B and C all name checkpoints. C details them | — | [0017](../adr/0017-artifacts-and-persistence.md) |
| Q-20 | **Dependencies and Cargo features.** Which dependencies, in which crate; which features exist | B and C name about fifteen crates | X-28, X-35 | [0018](../adr/0018-dependencies-and-features.md) |
| Q-21 | **Experiment and governed entry points.** Binaries, configuration types, presets, default seed, promotion | A: separate binaries and types. B: one command line | X-15, X-34 | [0019](../adr/0019-entry-points-and-jobs.md) |
| Q-22 | **Job layer.** States, records, cancellation, synchronous or asynchronous | A: asynchronous job management. Depends on D-04 | X-25 | [0019](../adr/0019-entry-points-and-jobs.md) |
| Q-23 | **Data input.** Formats, size limits, parsing | A: CSV and JSON. No source sets limits | — | [0020](../adr/0020-data-input.md) |

### S3: security and quality

| ID | Question | Starting points in the sources | Conflicts | Answer |
|---|---|---|---|---|
| Q-24 | **Trust boundaries.** Who and what is trusted | A: users and job parameters are of limited trust. B: the command-line user is trusted | X-13 | [0021](../adr/0021-trust-boundaries.md) |
| Q-25 | **Limits and their enforcement.** Each limit, and the mechanism that holds it | A and B: timeouts per evaluation. Neither names a mechanism that works | X-10 | [0022](../adr/0022-limits.md) |
| Q-26 | **Policy.** Reject or reduce; where a policy lives; who may change it | A says both "rejected" and "clamped" | X-17 | [0023](../adr/0023-policy.md) |
| Q-27 | **Validation gates.** The set, the order, behavior on failure | A lists the kinds | X-16 | [0024](../adr/0024-validation-gates.md) |
| Q-28 | **Review and adoption model.** States, records, conditions | A, exchanges 9 to 11 | X-19, X-20 | [0025](../adr/0025-review-model.md) |
| Q-29 | **Audit integrity.** Hash links, signatures, identity, ledger | A: artifact files with hashes. B: a ledger with signed entries | X-32 | [0026](../adr/0026-audit-integrity.md) |
| Q-30 | **Handoff.** Bundle format, the check on receipt, the order of the patterns | A: three patterns | — | [0027](../adr/0027-handoff.md) |
| Q-31 | **Testing strategy and tools.** | A, exchange 1; B; the owner's five kinds of test (T3) | — | [0028](../adr/0028-testing-strategy.md) |
| Q-32 | **Code policies.** `unsafe`, panics, lints, numeric conversions | C forbids `unsafe` in core and representation crates | — | [0029](../adr/0029-code-policies.md) |
| Q-33 | **Supply chain.** Advisories, licenses, review of new dependencies | C: a clean advisory check in CI | — | [0030](../adr/0030-supply-chain.md) |

### S4: planning

| ID | Question | Starting points in the sources | Conflicts | Answer |
|---|---|---|---|---|
| Q-34 | **Milestones.** Contents, order, acceptance criteria | The owner's order (T4). The phase plans of A, B and C | X-22 | [0031](../adr/0031-milestones.md) |
| Q-35 | **Benchmarks, performance targets, sample data.** Including the licenses of third-party data | C names benchmark sets. No source gives a target | X-37 | [0032](../adr/0032-measurement-and-allowances.md) |
| Q-36 | **CI.** Matrix, gates, what runs locally | B and C; the owner's rules on local runs | — | [0033](../adr/0033-ci-and-gates.md) |
| Q-37 | **Release cycle** and versioning before 1.0 | The owner's rules on tags and release duties | — | [0034](../adr/0034-releases-and-distribution.md) |
| Q-38 | **Formats and locations** of handoffs and review requests | The charter defers this to S4 | — | [0035](../adr/0035-rfcs-handoffs-and-reviews.md) |
| Q-39 | **Distribution routes.** | A: `cargo install`, binaries, containers. Each needs the owner's authorization | — | [0034](../adr/0034-releases-and-distribution.md) |

### Later

| ID | Question | Starting points in the sources | Conflicts | Answer |
|---|---|---|---|---|
| Q-40 | **Viewer design.** Views, levels of detail, languages, reports, live progress. Follows D-10 | A, exchanges 8 and 9; the owner's GUI rules | X-31 | Open |
| Q-41 | **External listeners.** Surface, access control, robustness. Follows D-04 | A, exchange 3 | — | Open |

### Left open by stage S4

Stage S4 found the first three, the owner's review of 2026-12-15 led to the next two, and a reading of the design pages after decision D-08 led to the last. Each is needed by a milestone, and an ADR answers it before the RFC of that milestone is written. Q-47 was needed first, and is answered since 2026-12-30. Q-44 and Q-46 came next, and are answered since 2026-12-31. Then come Q-43, then Q-45, then Q-42.

| ID | Question | Starting points in the sources | Conflicts | Answer |
|---|---|---|---|---|
| Q-42 | **Reports.** The command and its arguments, the format of a report, the exit statuses, the content of each view, and what a report shows for a result that holds no expression. Also what a report can show for a result of an earlier version line: three views evaluate a candidate, and computing again stays within a line ([ADR-0034](../adr/0034-releases-and-distribution.md)). The reports come with the release that first brings jobs ([ADR-0039](../adr/0039-reports-with-review.md)), so every job has a release of its own line that makes every view. And what a report shows of a candidate that a review added by an edit, which is in the records of the review and not in the job directory. Needed before the RFC of the milestone that builds reports | A, exchanges 8 and 9. The design so far names the crate and the seven views, and nothing more | — | Open |
| Q-43 | **Bundled problems in a job.** How a job names a bundled problem, how a policy permits one, and what its maxima, its gates and its validation are without inputs and without data. Needed before the RFC of the milestone that builds policy and admission | The design itself. It promises governed jobs on the bundled problems ([ADR-0021](../adr/0021-trust-boundaries.md)), and the policy and the job file have no field for them ([ADR-0023](../adr/0023-policy.md)). Found by a reading of the plan | — | Open |
| Q-44 | **The validation record outside a job.** What the record names as its producer, and in the place of a policy, when the experiment command or the library made it. Needed before the RFC of the milestone that builds the result format | The record knows a job or a review, and the digest of a policy ([ADR-0024](../adr/0024-validation-gates.md)). A result names the entry point that made it ([ADR-0017](../adr/0017-artifacts-and-persistence.md)). Found by a reading of the plan | — | [0049](../adr/0049-the-validation-record-outside-a-job.md) |
| Q-45 | **Isolated evaluation: the mechanism.** How a program offers its evaluator to a worker process; the protocol between the two; the limits on time and memory, what each supported platform offers for them, and how a limit on memory is set within the code policies and the dependency rules, or by which exception to them; whether the runner of a governed job runs under the same supervisor; and what a governed job with an evaluator of the user's own promises, and says about itself. Since the owner's decision of 2026-12-31 ([ADR-0051](../adr/0051-an-evaluation-that-was-ended.md)) also: whether a job whose search an ended evaluation stopped validates anything, and with which exit status its command ends; where an outcome names the candidate whose evaluation was ended, and the limit; what a result says of a limit on memory on each platform; the event of a job that says where its evaluator ran, with what verification holds against it; what survives of an isolated run through the library that ended with an error; and the sentences that a summary, an error message and the guide owe by that decision. Its answer changes what the trust record says governed execution takes, so the owner decides it. Needed before the RFC of the milestone that builds it | The owner's question on D-08, and [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md). A and B: timeouts per evaluation, and B a sandbox | — | Open |
| Q-46 | **Room for isolated evaluation.** What the formats and the words have to leave room for, so that isolated evaluation adds to them later and reverses nothing that a release fixed: a stop reason and a status, what a result says about where its evaluator ran, what a policy can permit, and what a job records when code of the user's own ran. Needed before the RFC of the milestone that builds the result format, and read again before the one that builds the policy and the job file | [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md), and the reading of 2026-12-15: the phase of isolation follows the releases of every format that it touches | — | [0050](../adr/0050-room-for-isolated-evaluation.md) |
| Q-47 | **The check sample.** What the second check of an evaluator needs that the design pages do not give: how a driver comes by the seed of the run; the stream from which the sample is drawn, which is a new purpose beside those of [ADR-0006](../adr/0006-random-numbers.md); how a driver tells a fault of a mapping from a fault of the evaluator, since a candidate whose mapping gave a fault is not chosen; and the number of check evaluations that an outcome states for a run that was stopped among the stated answers. Needed before the RFC of the milestone that builds the drivers | [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md), and the reading of 2026-12-15 after the owner's decision D-08 | — | [0047](../adr/0047-the-check-sample.md) |

### Positions that follow from the design principles

**Assessment.** For some questions the first two principles leave little choice: a design that ends up clean, safe and robust (PRN-01), and interfaces that do not invite misunderstanding (PRN-02). Stage S2 adopted them for its questions, in the ADRs named above. Stage S3 adopted the position on Q-26 in [ADR-0023](../adr/0023-policy.md), and the review vocabulary of Q-28 in [ADR-0025](../adr/0025-review-model.md).

| Position | Reason | Questions |
|---|---|---|
| A request beyond the policy is rejected, and the reason is given. It is never reduced silently | A user who asked for one thing and was quietly given another has been misled | Q-26 |
| A failed evaluation makes the candidate invalid. It is not given a penalty value | A penalty number can pass for a score | Q-04, Q-05 |
| The formula shown is the function computed. No operator is quietly redefined, as a "protected" division would be, and a simplified form is validated itself | A reader takes `a / b` to mean division | Q-13, Q-15 |
| One word has one meaning in the API, the command line, the artifacts and the viewer. There is one vocabulary for stop reasons and one for review states | The sources use three vocabularies for stop reasons alone | Q-01, Q-06, Q-28 |
| Every result says how it was produced: as an experiment, or under a policy, and under which | An experiment's result must not pass for a governed one | Q-18, Q-21 |
| Every ordering is total: ties are broken by an explicit key | Otherwise a result can depend on the sorting routine of the Rust version in use | Q-04 |

## Conflicting assumptions

"A", "B" and "C" stand for SRC-A, SRC-B and SRC-C. The [Source Materials Review](source-materials.md) discusses the larger ones in its section 4. This table is the complete list, with the route by which each is settled.

| ID | Topic | Positions | Settled by |
|---|---|---|---|
| X-01 | Names | A: `gp-*`, `evosr`. B: `evo_core`, `repr_*`. C: `evo-*`, marked provisional | D-07 |
| X-02 | Workspace split | A: four proposals, then a chain of five crates. B: nine crates. C: six crates in four layers | Q-07 |
| X-03 | GP representations | A, B: tree, linear, grammar, graph. C: tree and Cartesian only | Owner direction (T2): all four |
| X-04 | What an individual is | A: genotype, phenotype mapper, evaluator. B: an object that varies and scores itself. C: genotype, codec, fitness | Q-02 |
| X-05 | The mapping from genotype to phenotype | A: can fail, and says so. B: trivial. C: cannot fail | Q-02 |
| X-06 | A failed evaluation | A: an invalid individual; the run goes on. B: the run aborts. C: an engine error | Q-05 |
| X-07 | Cancellation | A, and C in its section 4.5: a stop with results. C in its section 4.1: an error | Q-06 |
| X-08 | Random streams | B: one generator. C: one per worker or per individual. Both name non-portable generators | Q-03, D-03 |
| X-09 | Seeds and time limits | "Same seed, same result" against runs that the clock stops | Q-06 |
| X-10 | Time limits per evaluation | A, B: a timeout per evaluation. A process cannot enforce one on itself | Q-25 |
| X-11 | Containment | A: budgets and safe arithmetic. B: a sandbox. C: in-process, no `unsafe` | Q-13, D-08 |
| X-12 | User fitness code | B, section 6: untrusted. B, section 8, and C: a closure in the process | D-08 |
| X-13 | The operator | A: of limited trust. B: trusted | Q-24 |
| X-14 | A proof-of-concept mode | A, exchange 4: a mode. A, exchanges 6 and 7: none | Owner direction (T3): none |
| X-15 | Command lines | A: separate binaries for experiments and governed jobs. B: one for everything | Q-21 |
| X-16 | Skipping validation | A, exchanges 6 and 7: never. A, exchange 10: "if exceptionally permitted" | Owner direction (T3): never. Q-27 |
| X-17 | A request beyond the policy | A: "rejected or clamped" in one place, "clamped" in another | Q-26 |
| X-18 | Visualization | B: optional, perhaps out of scope. Owner: it matters | Owner direction (A8q, T7) |
| X-19 | Conditional adoption | A, exchange 11: a structured guard. B: "accepted for testing" with a fallback | Owner direction (T7): structured. Q-28 |
| X-20 | Review vocabulary | A, exchange 9: four states. A, exchange 10: three verdicts | Q-28 |
| X-21 | `no_std` | C: required. A: a consideration. B: not mentioned | D-06 |
| X-22 | Breadth of algorithms | C: a large catalog. Owner: GA first, then tree GP and symbolic regression | Q-34 |
| X-23 | Where parallelism lives | A: the runner, opt-in. B: the core. C: the engine layer, on by default | Q-16 |
| X-24 | Observability | A, C: hooks and observers. B: logging and metrics crates in the core | Q-17 |
| X-25 | Async and network | A: asynchronous jobs, later listeners. B: async timeouts, exporters. C: none | Q-22, D-04 |
| X-26 | Tree storage | B: boxed nodes. C: a flat postfix array | Q-08 |
| X-27 | The form of graph GP | B: general graphs, neural architectures. C: Cartesian GP | Q-11 |
| X-28 | Cargo features | B: the core switches on representation crates. C: additive features, yet bounds that depend on a feature | Q-20 |
| X-29 | The fitness type | B: `f64`. C: validated, scaled and vector types. A: metrics and complexity | Q-04 |
| X-30 | Engine control | A: a job with progress. B: runs to completion. C: a pull-based iterator | Q-06 |
| X-31 | Live progress | A: progress snapshots in the viewer. B: batch only | Q-40 |
| X-32 | Where the audit trail lives | A: artifact files with hashes. B: a ledger or database with signed entries | Q-29 |
| X-33 | Stop reasons | A uses three vocabularies: in its code example, its summary and its viewer | Q-06 |
| X-34 | The default seed | A, exchange 4: a fixed preset seed. A, exchange 5: the effective seed is reported | Q-21 |
| X-35 | Dependencies | B and C name about fifteen crates. Owner: minimal dependencies | Q-20 |
| X-36 | Where the engine lives | A, B: in the core, below the representations. C: in a crate above them, which depends on them | Q-07 |
| X-37 | Sample data | A: self-contained samples. C: third-party benchmark sets | Q-35 |
| X-38 | Scope | A, the owner's prompts included: a tool for GP and symbolic regression. Task prompts: a general-purpose framework, GA first | Owner direction (T0, TP) |
