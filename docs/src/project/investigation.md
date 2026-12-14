# Initial Investigation

*Stage S1 of the [roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md). Status: complete. The owner approved the baseline and decided D-01 to D-06 on 2026-12-14. Date of the report: 2026-12-14.*

*This page and the three pages under it report the state before those decisions, and their numbers are those of the proposal. [Requirements](requirements.md), the [Traceability Matrix](traceability.md), [Open Decisions](open-decisions.md) and the [Risk Register](risk-register.md) are kept current.*

This page is the report of the stage and the way into its results. Nothing was implemented.

## Summary

All starting materials were inspected again in full. Everything they ask of gefe is now on record as 297 requirements, each with its origin, a proposed status, its sources, the decisions it waits for and the way it is verified. 252 of them form the proposed baseline.

The owner is asked for two things:

1. **Six decisions before stage S2 starts** (D-01 to D-06 in [Open Decisions](open-decisions.md)). Each comes with options and a recommendation.
2. **Approval of the baseline** (D-02). The owner need not read every row: the places where the architect departs from the sources are listed under D-02, and they are few.

## 1. What was asked, and where the answer is

| Asked for | Answer |
|---|---|
| Explicit requirements and design principles | [Requirements](requirements.md): principles, constraints and twenty further areas |
| Architectural proposals and their trade-offs | [Architectural Proposals](architecture-proposals.md) |
| Security threats and safety requirements | [Threat Inventory](threat-inventory.md); the areas SAF, GRD, JOB and EVL of the requirements |
| Testing and verification expectations | The area VER of the requirements; the Verify column of the [Traceability Matrix](traceability.md) |
| User experience, visualization and integration requirements | The areas CLI, API, VIS, REV and INT of the requirements; users and use cases on the same page |
| Unresolved questions and conflicting assumptions | [Open Decisions](open-decisions.md) |
| Source-derived requirements kept apart from recommendations | The Origin and Status columns of the requirements. Rows of origin "Architect" are recommendations |
| A project inventory | [Project Inventory](inventory.md) |
| A requirements traceability matrix | [Traceability Matrix](traceability.md) |
| A risk register | [Risk Register](risk-register.md) |
| A prioritized list of open decisions | [Open Decisions](open-decisions.md) |

## 2. Method

1. **Read.** The rules, the task prompts and the three exploratory sources were read in full again.
2. **Extract.** Every statement that asks something of gefe became a requirement row. Where several sources ask the same thing, there is one row, and the matrix names all of them.
3. **Classify.** Each row has an origin (the owner, a proposal, or the architect) and a proposed status (binding, keep, add, change, decide, backlog, decline).
4. **Trace back.** Every section of every source was accounted for: either a requirement cites it, or the matrix says where its content is recorded, or why it was left out.
5. **Check.** Claims that the requirements lean on were verified where a local check was possible (section 4).
6. **Cross-check.** The requirements page and the matrix were generated from one set of records. A script then checked every identifier, reference, citation key and count across all pages (section 5).

**Limits of the method.**

- One reader extracted the requirements. Another reader would cut some rows differently.
- SRC-A is a translation. The translation was used; the original was not compared line by line.
- The rows differ in size. Some bundle several items and are split when a milestone needs it.
- A status is a proposal by the architect, not a decision.

## 3. Results

### In numbers

| Item | Count | Where |
|---|---:|---|
| Requirements | 297 | Requirements |
| Proposed baseline | 252 | Rows marked Binding, Keep or Add |
| Binding | 74 | Owner direction |
| Keep | 151 | Proposals recommended for adoption |
| Add | 27 | The architect's additions |
| Change | 5 | Objective kept, means replaced |
| Decide | 20 | Waiting for a decision |
| Backlog | 18 | Candidates without commitment |
| Decline | 2 | Recommended against |
| From the owner | 77 | Origin |
| From a proposal only | 193 | Origin |
| Added by the architect | 27 | Origin |
| Requirements that cannot be tested as written | 16 | Requirements |
| Non-goals | 12 | Requirements |
| Owner decisions | 11 | Open Decisions |
| Design questions | 41 | Open Decisions |
| Conflicting assumptions | 38 | Open Decisions |
| Threats | 39 | Threat Inventory |
| Named by the sources | 24 | Threat Inventory, section 4 |
| Added | 15 | Threat Inventory, section 5 |
| Risks | 29 | Risk Register |
| Source sections traced | 105 | Traceability Matrix, backward table |

### Findings

Each finding is the architect's **assessment**.

1. **The owner's direction is short, and it decides the most.** 77 rows carry it. It settles six conflicts, among them the two points on which SRC-B strays furthest from the owner's words: whether visualization matters, and what conditional adoption means.

2. **The sources agree on objectives and differ on means.** Most of the 38 conflicts are about how, not about what. None blocks the baseline: each is routed to a decision or a question.

3. **No proposal can serve as the architecture.** SRC-A has the structure for trust and safety and almost none for algorithms. SRC-B has the breadth of representations and the weakest technical base. SRC-C has the algorithmic detail and nothing of governance. They complement each other ([Architectural Proposals](architecture-proposals.md), section 3).

4. **Coverage is uneven.** Symbolic regression, review and governance are specified in detail, by SRC-A. GA is specified only by SRC-C, which was written without the requirements. Linear and grammar GP are named by two sources and detailed by none. Graph GP has two readings that do not fit together. The design effort of S2 is therefore largest where the sources are thinnest.

5. **Reproducibility is asked for everywhere and defined nowhere.** The facts verified so far show that the sources' wording cannot be promised as it stands. This is decision D-03, and the core design waits for it.

6. **Several safety measures in the sources do not hold as written.** A timeout per evaluation, a memory cap, blocked access for code in the process, "append-only" files ([Threat Inventory](threat-inventory.md), section 6). The objectives stand and the means change. More than half of the architect's 27 additions fall in three areas: six in safety, five in reproducibility, three in verification.

7. **Sixteen requirements cannot be tested as their sources word them.** "Within minutes", "lightweight", "append-only" and others. Each has a route to a testable form.

8. **The first development step is the heaviest.** 80 of the 252 baseline rows start at step 1 of the proposed outline, because every cross-cutting foundation starts there: reproducibility, the fault model, limits, artifacts. "GA foundation" is not a small step, and stage S4 should split it.

9. **Fifteen threats are named by no source.** Stack overflow, hostile files, injection through data-derived text, and loss of determinism are among them. Six have no requirement yet and are handed to S3.

10. **Symbolic regression could bend the framework.** Every example in SRC-A is symbolic regression, all its names say GP, and the owner's own prompts there speak of a GP and symbolic-regression tool. The task prompts widen the scope to a general-purpose framework (conflict X-38), and the risk register carries the point (R-16).

One correction to the [Source Materials Review](source-materials.md): it says that SRC-B proposes a sandbox for evaluation. SRC-B also lists a third approach, a checked interpreter written in Rust, for evaluation that is purely mathematical. That approach is the one the architect recommends for built-in evaluation.

## 4. Checks performed

All **verified** on 2026-12-14 in the development environment. They add to the eight checks of the Source Materials Review.

| # | Claim or question | In | Check | Result |
|---|---|---|---|---|
| 1 | A workspace of 2024-edition crates must declare `resolver = "3"` in its root manifest | SRC-C | Built a virtual workspace without the key, with Cargo 1.100.1 | Confirmed. Cargo warns that it falls back to resolver 1 |
| 2 | The standard generator is `rand::StdRng`, and seeding it makes runs reproducible | SRC-B | rand 0.10.4 source | The type is `rand::rngs::StdRng`. It wraps a ChaCha generator with 12 rounds, and its documentation calls it non-portable |
| 3 | A fix in rand 0.10.4 makes it safe to checkpoint generator state | SRC-C | rand changelog | The fix exists. It concerns a deserialized distribution, not generator state. The conclusion does not follow |
| 4 | Is a portable generator available, and is naming one enough? | — | rand 0.10.4 documentation and changelog | Generators named after their algorithm carry a reproducibility guarantee: ChaCha with 8, 12 or 20 rounds, and two Xoshiro variants. Naming one is not enough: the changelog records reproducibility-breaking changes to shuffling, choosing, index sampling and uniform ranges |
| 5 | A fitness value of type `isize` behaves alike on every target SRC-C requires | SRC-C | Compile-time assertions on the size of `isize`, for a WebAssembly and an embedded target | False. `isize` has 4 bytes on both and 8 on the 64-bit host |
| 6 | The example output in exchange 5 defines the complexity measure | SRC-A | Counted the nodes and operators of the three expressions shown | No. The stated values are 7, 5 and 3. The node counts are 11, 9 and 7, the operator counts 5, 4 and 3 |
| 7 | Which tools are at hand, and is there CI? | — | Version queries; repository listing | See the [Project Inventory](inventory.md). The repository has no CI |
| 8 | Floating-point math functions are available without the standard library | SRC-C | Compiled calls for an embedded target with Rust 1.100.1 | No. On `f64`, `sin`, `exp`, `ln`, `powf`, `sqrt`, `floor` and `mul_add` are missing |
| 9 | The platform's math functions give the same results everywhere | D-03 | Built one program for two Linux targets on one machine, with GNU libc and with musl, and for WebAssembly. Compared the results of eleven functions for 1,000,000 inputs each | False. Between the two Linux builds, nine functions gave different results: `sin`, `cos`, `tan`, `exp`, `ln`, `tanh`, `atan`, `cbrt`, `powf`. For `sin`, 30,933 results differed in the last bit. Only `sqrt` and `floor` agreed. A software implementation, the `libm` crate 0.2.16, gave identical results in all three builds for all eleven. Its cost per call, against GNU libc's: four to five times for `pow`, 2.7 times for `exp`, 1.5 times for `ln` and `tanh`, about the same for the other seven. The cost was measured on one machine under other load, and is indicative only |
| 10 | A crate without the standard library cannot reach the operating system, and can still compute | D-06 | Compiled, for an embedded target, a `no_std` crate that reads an environment variable. Built a `no_std` crate with software math, with `libm` and `rand_core` as dependencies, for an embedded target and for WebAssembly | Confirmed. The first does not compile: `std` cannot be found. The second builds for both targets |
| 11 | A compatible update of a dependency leaves results unchanged | D-03 | Ran the program of check 9 with versions 0.2.11 and 0.2.16 of the `libm` crate, which Cargo treats as compatible | False. The results of `cbrt` differ. The crate's changelog records a new algorithm for it in 0.2.12. The other ten functions agree |
| 12 | The standard hash map iterates in a stable order | D-06 | Ran one binary three times. It fills a map with twelve keys and prints them | False. Three runs gave three orders |

Checks 9 to 12 were added after the first version of this report, when decisions D-03 and D-06 were examined again. Two recommendations changed with them; [Open Decisions](open-decisions.md) gives the reasons.

**Not checked:**

- Whether the names `gefe` and `gefe-*` are free on crates.io: not checked by the architect, because the check would send the project's name to an outside service. The owner has checked since, and the names are free (decision D-07).
- The features that SRC-C attributes to other libraries, the performance figures it quotes, and its academic citations.
- The original of SRC-A against its translation.
- Anything that needs running code: no performance number and no test result exists, because no code exists.

## 5. Gates run for this stage

| Gate | Result |
|---|---|
| Consistency of identifiers, references, citation keys and counts across the pages | Passed. The 297 rows agree between the requirements page and the matrix. Every identifier and citation key resolves. Every count stated in the pages equals the computed one |
| Links and heading anchors in all Markdown files | Passed. No broken link or anchor in 20 files |
| Build of the documentation with mdBook 0.5.4 | Passed. Exit status 0, no warning |

These gates were run by hand. The repository has no CI yet (risk R-26).

## 6. What the owner is asked to decide

Going from stage S0 to this stage was not taken as approval of the proposals of S0. They are carried here as D-01, D-05, D-06 and D-07.

| ID | Decision | Recommendation in short |
|---|---|---|
| D-01 | Precedence of the source materials | Confirm the proposed order |
| D-02 | Requirements baseline and non-goals | Approve, with any changes named |
| D-03 | The reproducibility promise | One promise that holds by construction |
| D-04 | Governed execution and external interfaces: how far, and when | Library and CLI now. Listeners only when scheduled |
| D-05 | The six priorities as a tie-break | The order is the default tie-break. Clarity for users is a condition, not a trade-off |
| D-06 | `no_std` and embedded targets | A rule for the core layer. No embedded platform is promised |

Five more decisions can wait: D-07 and D-08 until S2 and S3 are under way, D-09 to D-11 until S4 or later. All are in [Open Decisions](open-decisions.md).

The owner decided all six on 2026-12-14, each as recommended.

## 7. Carried forward

**To S2, architecture.** The 23 design questions Q-01 to Q-23, each as one or more ADRs. A comparison of complete workspace layouts against the yardstick in Architectural Proposals. A glossary first: the sources do not agree on their terms.

**To S3, security and quality.** The questions Q-24 to Q-33. The threat model, written against the S2 architecture and starting from the Threat Inventory. The six threats without a requirement. The residual risks R-05 and R-07, for the owner's acceptance.

**To S4, planning.** The questions Q-34 to Q-39. A split of the development steps into milestones, the first step above all. CI before the first code milestone. Whether requirement records should be kept as data, so that the pages cannot drift apart.
