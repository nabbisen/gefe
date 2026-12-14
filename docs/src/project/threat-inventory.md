# Threat Inventory

*Stage S1, initial investigation. Status: an inventory, kept as it was written. This page is not the threat model. That is the [Threat Model](../design/threat-model.md) of stage S3, written against the architecture of stage S2. It takes up every threat listed here, answers the gaps, and adds nine threats, TH-40 to TH-48.*

This page collects every threat and safety requirement that the starting materials name, adds the threats that none of them names, and maps each one to the requirements that answer it. Stage S3 starts from here.

"Threat" is used as SRC-A uses it: not only an attack from outside, but also the hazards that are particular to evolutionary computation, such as a runaway search, a candidate that games its fitness function, or a result that cannot be reproduced.

Statements about what a source says are **stated**. The additions, the mappings and the assessments are the architect's.

## 1. What the sources contain

| Source | Content |
|---|---|
| Owner | The topics the security design must cover: evaluator isolation, runaway computation, memory and execution limits, unsafe arithmetic, concurrency, cancellation, reproducibility, external API misuse (SAF-04). The requirement of structural separation without a relaxation switch (SAF-01, SAF-02) |
| SRC-A, exchange 3 | A threat model: five trust zones, five categories of threat, mitigations by layer, and an order of work |
| SRC-A, exchanges 6, 10 and 11 | The threats of a loose mode beside production, of handoff, and of human edits and conditional adoption |
| SRC-B, sections 6 and 9 | Options for isolating evaluation, resource limits, a short statement of trust |
| SRC-C | No threat model. One security advisory about an ambient random generator, and a ban on `unsafe` |

## 2. Trust boundaries

### As the sources draw them

SRC-A names five zones (**stated**):

| Zone | Content | Trust |
|---|---|---|
| External clients, agents, users | Job parameters, custom expressions and constraints, tool calls, cancel and query requests | Untrusted, or of limited trust |
| External boundary and control plane | Authentication and authorization, schema validation, job state, control of time limits, cancellation and concurrency | Enforces |
| Core engine | Population, selection, variation, seeds, the generation loop | Trusted |
| Evaluator | Where evolved trees, instruction sequences and expressions are executed | Its input is untrusted: "candidates produced by evolution can be as dangerous as unverified input" |
| Output, artifacts, validation gates | Candidates, Pareto fronts, audit data, the downstream approval flow | Must be verifiable |

SRC-B states (**stated**): the engine and libraries are trusted; fitness or simulation code from the user, constraint definitions such as grammars, and data from integrations are untrusted; the command-line user and configuration files are trusted.

### Where they disagree

- **The operator.** SRC-A treats users and their parameters as of limited trust. SRC-B trusts the command-line user (conflict X-13). **Assessment:** both hold, at different entry points. A person at a local command line already has the rights of the account; checking their input is a matter of robustness, not of containment. A remote client is another case. Trust therefore has to be defined per entry point (question Q-24).
- **The user's own code.** SRC-B calls a user's fitness code untrusted, and takes it as a closure that runs in the process (conflict X-12). Code inside the process cannot be contained by the process. This is the owner's decision D-08.

### What the sources' boundaries leave out

**Assessment.** These boundaries exist, and no source draws them.

| Boundary | What crosses it |
|---|---|
| Files read by any gefe program | Data, grammars, configuration, and also artifacts and bundles that gefe wrote earlier or received from elsewhere. A file that gefe wrote is untrusted again when it is read back |
| Text taken from data into output | Column names, labels, notes and expressions that end up in reports, terminals and exports |
| The library boundary | A program that calls the engine directly is outside every governed guarantee (SAF-20) |
| The build | Dependencies, their build scripts and procedural macros run with the developer's rights |
| The reviewer | The identity behind a review record, which a local tool cannot verify |
| The receiving system | A bundle that leaves gefe, and what the receiver does with it |

## 3. What is protected

**Assessment.** The sources do not list assets. These are the ones the threats below are aimed at.

| Asset | Lost when |
|---|---|
| Availability of the host | A run takes unbounded time, memory or disk |
| Integrity of a result | What is reported is not what the search found |
| Reproducibility of a run | The same input no longer gives the same result, unnoticed |
| The meaning of "validated" | A candidate carries the status without having passed the gates |
| Integrity of review and audit records | A record is changed, removed or forged without trace |
| Integrity of the receiving system | Production configuration is changed outside its own approval flow |
| Confidentiality of the user's data | Rows of data leave through artifacts, logs or reports |

## 4. Threats named by the sources

| ID | Threat | Named in | Mitigation the sources propose | Requirements | Assessment |
|---|---|---|---|---|---|
| TH-01 | Bloat: trees, programs and graphs grow, and evaluation cost with them | A3§2, C1.5 | Limits on depth, nodes and instructions; complexity penalties; removal of oversized individuals | GP-03, GP-04, GRD-01 | Holds for one candidate. The total is TH-26 |
| TH-02 | Evaluation that does not end | A3§2, B6 | Step counters; a timeout per evaluation; a timeout per job; cooperative cancellation | EVL-02, EVL-09, JOB-02, ENG-16 | Step budgets hold. A timeout per evaluation does not (section 6) |
| TH-03 | Job flooding: many or oversized jobs exhaust the host | A3§2 | Concurrency limits; clamped parameters; worker isolation | JOB-03, JOB-04, INT-03 | Applies in full only with a listener (D-04) |
| TH-04 | A crash or undefined behavior during evaluation: division by zero, non-finite values, overflow, access out of bounds | A3§2, B6 | Safe arithmetic; a failed evaluation becomes an invalid individual | EVL-01, ENG-12, GP-14, SAF-16, SAF-19 | Sound |
| TH-05 | Evaluators or hooks that reach the network, files or tools | A3§2 | Pure functions; least privilege; blocked access; a separate process | EVL-04, SAF-18, EVL-06 | Holds by construction for built-in evaluators. Not enforceable for code in the process (D-08) |
| TH-06 | Reward hacking: a candidate scores well by exploiting a flaw in the fitness function or the test cases | A3§2 | Several test cases; held-out data; constraint checks; human review | SR-05, GRD-02, REV-01 | Reduced, never removed. A residual risk by nature |
| TH-07 | A candidate that scores well and violates domain rules: ranges, signs, monotonicity, forbidden conditions | A3§2 | Constraint checks in a validation gate | GRD-02, GRD-03, GRD-05 | Sound, as far as the rules are written down |
| TH-08 | Overfitting, and fragile behavior at and beyond the edges of the data | A3§2 | Held-out validation; extrapolation checks | SR-05, GRD-02, VIS-13 | Sound |
| TH-09 | Unintended actions of a client or an agent: wrong parameters, excessive limits, cancelling or reading the jobs of others | A3§2 | Strict schema; explicit limits and approval boundaries | INT-02, INT-03, INT-04, JOB-06 | Access control is named and not specified. Depends on D-04 |
| TH-10 | A disconnect or a retry that leaves duplicate jobs, inconsistent state or orphaned workers | A3§2 | Repeatable cancel and query; asynchronous jobs | INT-05, JOB-02 | Depends on D-04 |
| TH-11 | A result that cannot be traced to its seed, operators, data version and validation | A3§2 | Record seed, configuration, versions, stop reason and validation results | REP-05, REP-07, TEL-07, ART-01 | Sound |
| TH-12 | Records lost or cut short by a cancellation or a crash | A3§2 | "Near-immutable" artifact output | JOB-09, ART-08 | The sources name the problem, not a means. JOB-09 is added |
| TH-13 | An unverified candidate is taken for a validated one | A3§2 | Validation results attached to each candidate | GRD-04, REV-11, REV-16 | Sound |
| TH-14 | Artifacts or logs are tampered with | A3§2, B9 | Hashes; write-once output; signatures | ART-07, ART-08, REV-25 | Tamper-evident at best (section 6) |
| TH-15 | A guardrail is switched off by a flag, an environment variable or a default | A6§1 | No relaxation switch; separate configuration types; fail closed | SAF-02, SAF-09, SAF-10, SAF-12, JOB-05 | Sound. The owner's direction requires it |
| TH-16 | A temporary bypass made for an experiment survives into production | A6§1 | Structural separation | SAF-01, SAF-08 | Sound |
| TH-17 | A loose mode can be reached from an external route | A6§1 | Separate binaries | INT-06, SAF-08 | Sound |
| TH-18 | A formula edited by a person passes as found by the search and validated | A11§1 | A new identity; validation revoked; recorded lineage | REV-02, REV-10, REV-11, REV-12 | Sound |
| TH-19 | A conditional adoption is applied without its condition | A11§2 | Conditions as structured fields, handed over with the expression as one definition | REV-03, REV-13, REV-14, REV-15 | gefe cannot enforce what the receiver does (section 6) |
| TH-20 | A validation shown in the viewer is accepted downstream without a check | A10§4 | Validation again on receipt | REV-19 | Sound. It needs a checker that the receiving side can run (Q-30) |
| TH-21 | An action in the viewer changes production | A10§1 | The viewer never writes production configuration | REV-04, REV-07 | Sound. The owner's direction requires it |
| TH-22 | Malicious or malformed input from outside: data, grammars, constraint definitions, job requests | A3§1, B6 | Schema validation; safe parsers; logging of unexpected behavior | SAF-14, SAF-22, SAF-24, JOB-06, GP-16 | The sources stop at "safe parsers". Limits on size and nesting are added |
| TH-23 | An ambient random generator that is unsound or not deterministic | C1.3, C1.5 | No ambient generator in library code | REP-03, REP-04 | Sound. The advisory is confirmed (Source Materials Review, check 5) |
| TH-24 | A NaN fitness breaks an ordering, and with it selection | A3§3, C4.1 | A validated fitness type | ENG-11, EVL-01 | Sound |

## 5. Threats no source names

**Assessment.** Each row is the architect's addition. "Gap" in the Requirements column means that no requirement answers the threat yet; the question named has to.

| ID | Threat | Why it matters here | Requirements |
|---|---|---|---|
| TH-25 | Stack overflow from recursion over a candidate | A deep tree ends the whole process, and the failure cannot be caught. Evaluation is only one of the recursive operations; dropping, copying, comparing, saving and printing are others | GP-21 |
| TH-26 | Memory exhaustion that a limit per candidate does not prevent | Population size times candidate size, archives, histories, lineage and caches all grow | ENG-20, JOB-03, SAF-21 |
| TH-27 | A hostile or malformed file opened by the command line, the viewer or the checker on receipt | Oversized input, deep nesting, invalid encoding, an archive that expands without end, a path inside a bundle that points outside it | SAF-22, SAF-24, ART-10 |
| TH-28 | Injection through text that comes from data | A column name or a note becomes markup in an HTML or SVG report, a control sequence in a terminal, a formula in a spreadsheet export, or a line in a generated configuration snippet | SAF-23, ART-11 |
| TH-29 | A panic in an evaluator or observer supplied by the user | Whether it ends the run, is contained as a candidate fault, or poisons shared state is undefined | Gap: Q-05, D-08 |
| TH-30 | Determinism lost without notice | Iteration order of a hash map, thread scheduling, math functions that differ by platform, a stop by the clock, a dependency upgrade that changes a random stream | REP-09 to REP-13, VER-19 |
| TH-31 | Integer truncation or overflow in sizes, indices and counters | SRC-C stores subtree lengths and node indices in 16 bits. A silent wrap corrupts a tree without a crash | Gap: Q-32 |
| TH-32 | Supply chain: a vulnerable, unsound or malicious dependency; a license conflict | The fewer dependencies, the smaller the exposure. The sources name about fifteen | QLT-07, QLT-08, VER-15 |
| TH-33 | Replay or stale reuse of a decision record or a bundle | An old adoption is presented again, or a bundle is applied after its review deadline | REV-03, REV-09. Gap for replay: Q-29, Q-30 |
| TH-34 | A self-asserted reviewer identity, and records that can be rewritten | A local tool records what is typed in. A file on a writable file system is never append-only | REV-25, REV-26 |
| TH-35 | The policy is changed by whoever submits the job | Limits that "only tighten" mean nothing if the policy file is as writable as the job request | JOB-04, JOB-05. Gap for protection: Q-26 |
| TH-36 | Data disclosed through artifacts, logs and reports | Evaluation points are rows of the user's data. A report that is shared shares them | TEL-05. Gap: Q-18 |
| TH-37 | Simplification or display changes the function that was validated | The simplified form is what people read and adopt. In floating point, an algebraic identity can change a result | SR-07, SR-11 |
| TH-38 | A candidate changes between its validation and its export | Time of check and time of use differ | ART-07, REV-11, REV-16 |
| TH-39 | Dependence on the clock | Review deadlines, timestamps in records and time limits all trust the system clock | REP-12, REP-13. Gap for deadlines: Q-28 |

## 6. Mitigations that do not hold as written

**Assessment.** The sources propose these. Each has to be replaced or restated before a requirement can rest on it.

| Mitigation | In | Why it does not hold | What takes its place |
|---|---|---|---|
| A timeout per evaluation | A3§3, B6 | A process cannot interrupt its own computation. The means SRC-B names either do not exist or leave the computation running ([Source Materials Review](source-materials.md), section 3) | Evaluation bounded by construction, and a clock on the job (EVL-09, Q-25) |
| Blocking network and file access of evaluators | A3§3 | Code in the process has the rights of the process | True by construction for built-in evaluators. For other code: decision D-08 |
| A memory cap | A3§3, B6 | Within one process, memory cannot be capped per evaluation | Bounds on counts and sizes (ENG-20). A real cap needs a separate process under operating-system limits (SAF-21) |
| Abort on any violation | B6 | A failing candidate is routine in GP. Aborting turns it into a denial of service against the run | Two classes of fault (SAF-19) |
| A WebAssembly sandbox for candidates | B6 | gefe's candidates are data, executed by gefe's own interpreter. A sandbox adds a heavy dependency and no protection that a checked interpreter lacks. SRC-B itself lists the checked interpreter as a third approach | The checked interpreter (EVL-09). Isolation is considered for foreign evaluators only (EVL-06) |
| "Near-immutable" artifacts, "append-only" records | A3§3, A11§4 | A file can be rewritten by whoever can write it | Detection: hash-linked records, described as tamper-evident (REV-25) |
| Signatures | A10§3, B9 | No source says who holds the key. In a local tool the key lies beside the data | Question Q-29. Authority stays with the receiving system (REV-26) |
| The receiver "must reject" what it cannot interpret | A11§2 | gefe does not control the receiver | A format in which a guard cannot be dropped unnoticed, and a checker (Q-30) |

## 7. Left for S3

- A systematic pass over the data flows of the S2 architecture, entry point by entry point. This inventory is organized by source, not by flow.
- A trust statement per entry point (Q-24), and the exact wording of the governed guarantee (SAF-20).
- A list of every limit with the mechanism that holds it (SAF-21, Q-25).
- Answers for the gaps of section 5: TH-29, TH-31, TH-33, TH-35, TH-36, TH-39.
- The residual risks that remain after mitigation, for the owner's acceptance. The [Risk Register](risk-register.md) holds the current list.

**Done in stage S3.** The pass by flow and the residual risks are in the [Threat Model](../design/threat-model.md). The trust statements and the governed guarantee are in [ADR-0021](../adr/0021-trust-boundaries.md), and the limits in [ADR-0022](../adr/0022-limits.md). The six gaps are answered in the threat model, in its section on them. The residual risks are put to the owner as decision D-12 in [Open Decisions](open-decisions.md).
