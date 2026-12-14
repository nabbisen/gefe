# Open Decisions

*Stage S1, initial investigation. Status: the architect's list. Nothing on this page is decided.*

The investigation left three kinds of open item.

| Kind | What it is | Who settles it | Count |
|---|---|---|---:|
| Owner decision (D) | A matter the [charter](charter.md) reserves to the owner: scope, priorities, important technology choices, acceptance of significant risk | The owner | 11 |
| Design question (Q) | A matter of design within the owner's direction | The architect, through an ADR in the stage named. The owner sees every ADR and can reopen it | 41 |
| Conflicting assumption (X) | A point on which the sources disagree | The decision or question it is routed to | 38 |

The [Traceability Matrix](traceability.md) shows which requirements wait for each decision.

## Owner decisions at a glance

Priority 1 is needed before stage S2 can start. Priority 2 is needed during S2 or S3. Priority 3 is needed by S4 or later.

| Priority | ID | Decision | Recommendation in short | Needed by |
|---|---|---|---|---|
| 1 | D-01 | Precedence of the source materials | Confirm the proposed order | Start of S2 |
| 1 | D-02 | Requirements baseline and non-goals | Approve, with any changes named | Start of S2 |
| 1 | D-03 | The reproducibility promise | A tiered contract | First ADRs of S2 |
| 1 | D-04 | Governed execution and external interfaces: how far, and when | Library and CLI now. Listeners only when scheduled | S2 |
| 1 | D-05 | The six priorities as a tie-break | The order is the default tie-break | Start of S2 |
| 1 | D-06 | `no_std` and embedded targets | Not a requirement. Keep the option open | Start of S2 |
| 2 | D-07 | Names | `gefe` and `gefe-*`. Check availability | Workspace ADR in S2 |
| 2 | D-08 | Trust in user-supplied evaluators | Trusted code. Containment covers what gefe interprets | S3 |
| 3 | D-09 | Supported platforms and minimum Rust version | Decide with the CI design | S4 |
| 3 | D-10 | Viewer technology | Reports first. Choose the toolkit when the viewer is planned | Before step 4 |
| 3 | D-11 | Public policies | A vulnerability-reporting policy before the first release | First release |

Each decision below follows one form: the decision required, background, options with benefits and drawbacks, risks, effect on schedule and scope, recommendation, and the consequence of delay. The recommendations are the architect's. Where a recommendation rests on something that was not verified, the text says so.

## Priority 1: needed to start S2

### D-01: Precedence of the source materials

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

**Decision required.** Approve the proposed baseline of the [Requirements](requirements.md) page, and its non-goals, as a whole or with changes.

**Background.** This is the approval gate of the requirements phase: the owner approves major requirements and scope, and the architect then establishes them as the baseline. The proposal is the 252 rows marked Binding, Keep or Add, out of 297, and the non-goals N-01 to N-12.

Approval means that the architecture is designed against these rows. It does not mean that every row is built: the milestones of stage S4 decide the order, and whether a backlog row is built at all.

The owner need not read 297 rows to decide. The places where the architect departs from the sources are few:

- 27 rows added by the architect (status Add).
- 5 rows where the objective is kept and the means changed (status Change): EVL-03, GA-05, REP-08, SAF-11, SAF-13.
- 2 rows recommended against (status Decline): INT-09, VER-18.
- 6 non-goals proposed by the architect: N-07 to N-12.
- 18 rows held as backlog, most of them from SRC-C's catalog of algorithms.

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

**Decision required.** What exactly gefe promises when it says that a run can be reproduced.

**Background.** Reproducibility is the third of the owner's six priorities, ahead of performance. Every source says "same seed, same result", and none says across what. Four **verified** facts make the answer a real choice:

- The random generators that the sources name are documented as non-portable ([Source Materials Review](source-materials.md), check 2).
- Named, portable generators exist, but the sampling routines built on a generator have changed their output between library versions ([Initial Investigation](investigation.md), check 4).
- The standard library leaves the precision of 31 `f64` functions unspecified, among them `sin`, `exp` and `powf`. Results can differ between platforms and between Rust versions (Source Materials Review, section 5).
- A random stream per thread makes a result depend on scheduling.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Same build only: one binary, one platform, one thread count | Cheapest. Needs little beyond an explicit generator | A result changes with the number of threads. Weak for a stated priority |
| b. A tiered contract (see below) | Honest about what can be held. Strong where it matters: any thread count, and a defined set of platforms | Costs design effort in the first step. Some speed is given up on the portable path |
| c. Identical everywhere: all platforms, all versions | The strongest promise | Every numeric routine is frozen for good; a fix to an algorithm becomes a breaking change. It may not be achievable at acceptable speed |

The tiered contract of option b:

1. **Guaranteed.** The same gefe version, target platform, configuration and data give identical results, for any number of threads.
2. **Goal, for a declared list of platforms.** Identical results across those platforms, when a run uses only portable primitives. This needs a named portable generator, sampling routines owned by gefe, and, for symbolic regression, math functions computed in software instead of taken from the platform.
3. **Not promised across gefe versions,** unless the release notes say so. A change that alters results is recorded in the changelog as reproducibility-breaking.

**Risks.** With option a, an adopted candidate may not be reproducible on a reviewer's machine. With option c, the promise may have to be withdrawn later, which costs more trust than never making it.

**Schedule and scope.** Option b adds to step 1: the choice of generator, gefe's own shuffle and selection sampling, and determinism tests across thread counts. It adds to step 2 a decision on math functions (Q-13).

**Recommendation.** Option b. The words "bit-identical" are used only for tier 1 until tier 2 is demonstrated by tests on the declared platforms.

**If delayed.** The questions on random numbers (Q-03), evaluation semantics (Q-13) and parallel evaluation (Q-16) cannot be closed. They sit at the bottom of the core design.

### D-04: Governed execution and external interfaces: how far, and when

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

**Recommendation.** Option a. HTTP and MCP stay possible later as thin adapters over the same job layer (INT-01).

**If delayed.** The threat model of S3 must be written for the widest option.

### D-05: The six priorities as a tie-break

**Decision required.** Whether the order in which the owner named the six priorities also decides when two of them conflict.

**Background.** The priorities are correctness, safety, reproducibility, maintainability, performance and minimal dependencies. Conflicts are already in sight: reproducibility against performance (software math functions; D-03), safety against performance (checked arithmetic, step counting), performance against minimal dependencies (a thread-pool crate), maintainability against performance (flat trees, recycled buffers).

| Option | Benefits | Drawbacks |
|---|---|---|
| a. The order is the default tie-break. An ADR may depart from it, and says why | Trade-offs are argued once, not in every ADR | A small gain in a higher priority can cost much in a lower one. The exception clause is there for that |
| b. No ranking | Each case on its merits | Every trade-off argues the ranking again |
| c. Another order | — | — |

**Risks.** Low either way.

**Schedule and scope.** None.

**Recommendation.** Option a.

**If delayed.** Each trade-off in S2 is argued from first principles.

### D-06: `no_std` and embedded targets

**Decision required.** Whether building without the standard library, for embedded targets or bare WebAssembly, is a goal.

**Background.** Only SRC-C requires it, with CI jobs for a WebAssembly and an embedded target. SRC-C was written without the requirements. SRC-A mentions `no_std` once, as a consideration in one of four proposals. The owner's direction does not mention it.

The cost is real. A `no_std` core cannot use the standard hash map, clock, threads or files, and **verified** on Rust 1.100.1: without the standard library, `f64` has no `sin`, `exp`, `ln`, `powf`, `sqrt` or `floor` ([Initial Investigation](investigation.md), check 8). An expression evaluator then needs math functions in software. Option b of D-03 needs the same for another reason, so the two decisions meet here.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Not a requirement. Keep the core free of needless `std` use | No cost now. The option stays open | Without a CI check, `std` use creeps in |
| b. A goal for the core crates, checked in CI from the start | Embedded and WebAssembly use | Constrains every core API from the first trait. More CI. A benefit no source material asks for |
| c. A stated non-goal | Simplest design | Closes the option |

**Risks.** Option a: the option closes silently. Mitigation: a build of the core for a `no_std` target as an informative check, not a gate. A WebAssembly target and an embedded target are installed in the development environment, so the check costs little.

**Schedule and scope.** Option b adds to every step.

**Recommendation.** Option a.

**If delayed.** The core's error, collection and time types cannot be closed. Adding `no_std` support afterwards is expensive.

## Priority 2: needed during S2 or S3

### D-07: Names

**Decision required.** The names of crates and commands, and whether their availability may be checked.

**Background.** Every name in the sources is a placeholder: `gp-*` and `evosr` in SRC-A, `evo_core` and `repr_*` in SRC-B, `evo-*` in SRC-C. A name that says only GP, or only symbolic regression, contradicts the scope. Proposed: `gefe` for the facade crate and the command, `gefe-*` for member crates.

**Not verified:** whether these names are free on crates.io. The check sends the project's name to an outside service, and the architect does not do that without the owner's word.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. `gefe` and `gefe-*`. The owner checks availability, or authorizes the architect to | Consistent with the project's name | — |
| b. Another scheme | — | — |

A separate matter is whether to reserve the names early. Reserving means publishing, which is irreversible and needs the owner's explicit authorization.

**Risks.** A name that turns out to be taken costs a rename, and the cost grows with every document and crate.

**Recommendation.** Option a. Check now. Decide on reserving when the first crate exists.

**If delayed.** S2 can use the names provisionally.

### D-08: Trust in user-supplied evaluators

**Decision required.** Whether fitness functions and observers that a user writes in Rust count as trusted code.

**Background.** SRC-B lists user-supplied fitness code as untrusted and proposes a sandbox, while its own API takes a closure that runs inside the process. SRC-A wants evaluators without side effects and without access to network or files. A Rust closure compiled into the user's program can do whatever the program can, and gefe cannot restrict it. A containment guarantee can therefore cover only what gefe itself interprets: the evolved candidates, run by gefe's own interpreters.

The owner asks for attention to "evaluator isolation" and to "memory and execution limits" (T3). Within one process, a thread that does not cooperate cannot be stopped, and memory cannot be capped per evaluation. So this decision is also the acceptance of a risk, which is the owner's to make.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Say it plainly: user-supplied Rust code is trusted and runs in the process. gefe's guarantee covers evolved candidates and built-in interpreters. Process isolation is deferred, with the boundary reserved | Honest and small. No dependency | A user's evaluator that hangs or exhausts memory takes the run with it |
| b. Process isolation for evaluators in the governed layer: worker processes under operating-system limits | Real limits on time and memory, for any code | Serialization of candidates and data, code per platform, a real cost per evaluation |
| c. A WebAssembly sandbox | Strong isolation inside one process | A heavy dependency. Users must compile their evaluators for it |

**Risks.** Option a leaves the residual risk named in its drawback. It is stated in the documentation, not hidden.

**Schedule and scope.** Option b adds a body of work to step 3.

**Recommendation.** Option a. The job runner is designed so that a governed job can later run in a child process without a change to the job model.

**If delayed.** S3 cannot state the containment guarantee.

## Priority 3: needed by S4 or later

### D-09: Supported platforms and minimum Rust version

**Decision required.** The platforms gefe supports, and the oldest Rust version it builds with.

**Background.** SRC-C sets the minimum at 1.85, the first version with the 2024 edition. Stable Rust is 1.100.1. The CI matrix (VER-15) and the platform list of the reproducibility contract (D-03) depend on the answer.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. 1.85, the floor of the edition | Widest reach | Every dependency and language feature is held to it |
| b. A recent stable version at the first release, with a stated update policy | Freedom to use the current language | Narrower reach |
| c. No promise before 1.0 | No constraint | Users cannot plan |

**Recommendation.** Decide in S4 together with the CI design. State only what CI tests. Linux on x86-64 is the reference platform; macOS and Windows are built and tested.

**If delayed.** Nothing before S4.

### D-10: Viewer technology

**Decision required.** The technology of the interactive viewer: a native toolkit, or a web or hybrid one.

**Background.** The owner's GUI rules apply to either kind. They require several languages, and hooks for automated tests: a window size set at launch, redirectable directories, theme and locale fixed by the application's own configuration file, and actions reachable through the accessibility interface (VIS-05 to VIS-07). These rules narrow the choice more than the sources do. SRC-A leaves the choice open, because the artifact schema is the contract and the viewer is replaceable.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. Static reports first, without a GUI toolkit. Choose the toolkit when the viewer is planned | The choice is made with current facts and a working artifact format | Interactive review comes last |
| b. Choose a native toolkit now | Early prototypes | A choice made years before use |
| c. Choose a web or hybrid toolkit now | The same | The same |

**Recommendation.** Option a. S2 fixes only the artifact contract and the headless reports (VIS-10). The toolkit is chosen with a trial against the GUI rules.

**If delayed.** Nothing before step 4, as long as artifacts carry what the views need (ART-05).

### D-11: Public policies

**Decision required.** Whether and when the repository gets a contribution policy and a policy for reporting vulnerabilities.

**Background.** Neither exists. The owner's rules keep the public contribution policy apart from internal working arrangements. A project that promises safety should say how to report a vulnerability before its first release.

| Option | Benefits | Drawbacks |
|---|---|---|
| a. A vulnerability-reporting policy before the first release. A contribution policy when the first crate exists | Each arrives when it is needed | — |
| b. Both now | Early clarity | Policies for code that does not exist |
| c. Neither before 1.0 | No effort | Reports have no channel |

**Recommendation.** Option a.

**If delayed.** Nothing before the first release.

## Design questions

Each question becomes one or more ADRs in the stage named. "Conflicts" lists the conflicting assumptions that the question settles.

### S2: foundations

| ID | Question | Starting points in the sources | Conflicts |
|---|---|---|---|
| Q-01 | **Glossary.** Individual, genotype, phenotype, candidate, fitness, score, objective | The sources use the terms inconsistently. SRC-C calls the record of genotype, fitness and age a "phenotype" | — |
| Q-02 | **Core abstraction.** Genotype, phenotype, the mapping between them, operators, evaluator | A names the parts. B has an `Individual` that varies and scores itself. C has `Gene`, `Chromosome`, `Genotype`, `Codec` | X-04, X-05 |
| Q-03 | **Random numbers.** Generator, seed width, streams, sampling routines | B: one generator, passed around. C: child generators per worker or individual. Depends on D-03 | X-08 |
| Q-04 | **Fitness model.** Direction, validity, one or several objectives, ordering | B: a bare `f64`. C: validated, scaled and vector types. A: error metrics and complexity | X-29 |
| Q-05 | **Fault model and errors.** Candidate faults and system faults; error types | A contains candidate faults. B aborts. C raises an engine error | X-06 |
| Q-06 | **Engine control.** Stepwise or to completion; strategies; replacement; stop conditions and stop reasons | A: a job with progress. B: a state machine. C: a pull-based iterator | X-07, X-09, X-30, X-33 |
| Q-07 | **Workspace.** Crates, dependency direction, facade, features | See [Architectural Proposals](architecture-proposals.md) | X-02, X-28, X-36 |

### S2: representations

| ID | Question | Starting points in the sources | Conflicts |
|---|---|---|---|
| Q-08 | **Tree GP.** Storage, typing, limits, primitive sets | B: a boxed tree. C: a flat postfix array with type tables | X-26 |
| Q-09 | **Linear GP.** Instruction set, registers, virtual machine | A and B name it. No source details it | — |
| Q-10 | **Grammar GP.** Grammar format, mapping, validity | A and B name it. B leaves the format open | — |
| Q-11 | **Graph GP.** Its form, and whether a graph library is used | B: general graphs on a graph library. C: Cartesian GP on a node grid | X-27 |
| Q-12 | **GA genotypes and operators.** The first set; how invalid pairings are excluded | C details five genotype families and marker traits | — |

### S2: evaluation

| ID | Question | Starting points in the sources | Conflicts |
|---|---|---|---|
| Q-13 | **Evaluation semantics of built-in interpreters.** Protected operators or invalid results; arithmetic; math functions; budgets | A: safe arithmetic and step budgets. B: a sandbox. C: in-process evaluation | X-11 |
| Q-14 | **Symbolic regression.** Constants, the complexity measure, the front of accuracy against complexity, data split, metrics | A shows the output it wants. No source defines the measure or the fitting of constants | — |
| Q-15 | **Simplification.** Rules that stay correct in floating point; raw and simplified forms | A requires that meaning is preserved. No source says what "the same" means for floats | — |

### S2: surroundings

| ID | Question | Starting points in the sources | Conflicts |
|---|---|---|---|
| Q-16 | **Parallel evaluation.** Where it lives, whether it is on by default, how it stays deterministic | A: in the runner, opt-in. B: in the core. C: in the engine layer, on by default | X-23 |
| Q-17 | **Observation and telemetry.** Hooks or events; statistics; logging | A and C: hooks and observers. B: logging and metrics crates in the core | X-24 |
| Q-18 | **Artifacts and formats.** Content, schema, versioning, canonical form, what an artifact may contain | A describes the content. No source defines versioning or a canonical form | — |
| Q-19 | **Persistence.** Serialization, checkpoint and resume | A, B and C all name checkpoints. C details them | — |
| Q-20 | **Dependencies.** Which, in which crate, with which features | B and C name about fifteen crates | X-35 |
| Q-21 | **Experiment and governed entry points.** Binaries, configuration types, presets, default seed, promotion | A: separate binaries and types. B: one command line | X-15, X-34 |
| Q-22 | **Job layer.** States, records, cancellation, synchronous or asynchronous | A: asynchronous job management. Depends on D-04 | X-25 |
| Q-23 | **Data input.** Formats, size limits, parsing | A: CSV and JSON. No source sets limits | — |

### S3: security and quality

| ID | Question | Starting points in the sources | Conflicts |
|---|---|---|---|
| Q-24 | **Trust boundaries.** Who and what is trusted | A: users and job parameters are of limited trust. B: the command-line user is trusted | X-13 |
| Q-25 | **Limits and their enforcement.** Each limit, and the mechanism that holds it | A and B: timeouts per evaluation. Neither names a mechanism that works | X-10 |
| Q-26 | **Policy.** Reject or reduce; where a policy lives; who may change it | A says both "rejected" and "clamped" | X-17 |
| Q-27 | **Validation gates.** The set, the order, behavior on failure | A lists the kinds | X-16 |
| Q-28 | **Review and adoption model.** States, records, conditions | A, exchanges 9 to 11 | X-19, X-20 |
| Q-29 | **Audit integrity.** Hash links, signatures, identity, ledger | A: artifact files with hashes. B: a ledger with signed entries | X-32 |
| Q-30 | **Handoff.** Bundle format, the check on receipt, the order of the patterns | A: three patterns | — |
| Q-31 | **Testing strategy and tools.** | A, exchange 1; B; the owner's five kinds of test (T3) | — |
| Q-32 | **Code policies.** `unsafe`, panics, lints, numeric conversions | C forbids `unsafe` in core and representation crates | — |
| Q-33 | **Supply chain.** Advisories, licenses, review of new dependencies | C: a clean advisory check in CI | — |

### S4: planning

| ID | Question | Starting points in the sources | Conflicts |
|---|---|---|---|
| Q-34 | **Milestones.** Contents, order, acceptance criteria | The owner's order (T4). The phase plans of A, B and C | X-22 |
| Q-35 | **Benchmarks, performance targets, sample data.** Including the licenses of third-party data | C names benchmark sets. No source gives a target | X-37 |
| Q-36 | **CI.** Matrix, gates, what runs locally | B and C; the owner's rules on local runs | — |
| Q-37 | **Release cycle** and versioning before 1.0 | The owner's rules on tags and release duties | — |
| Q-38 | **Formats and locations** of handoffs and review requests | The charter defers this to S4 | — |
| Q-39 | **Distribution routes.** | A: `cargo install`, binaries, containers. Each needs the owner's authorization | — |

### Later

| ID | Question | Starting points in the sources | Conflicts |
|---|---|---|---|
| Q-40 | **Viewer design.** Views, levels of detail, languages, reports, live progress. Follows D-10 | A, exchanges 8 and 9; the owner's GUI rules | X-31 |
| Q-41 | **External listeners.** Surface, access control, robustness. Follows D-04 | A, exchange 3 | — |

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
| X-28 | Cargo features | B: the core switches on representation crates. C: additive features, yet bounds that depend on a feature | Q-07 |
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
