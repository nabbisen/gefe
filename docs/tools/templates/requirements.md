# Requirements

*Established in stage S1, the initial investigation. Status: **baseline**, approved by the owner on 2026-12-14 (decision D-02 in [Open Decisions](open-decisions.md)). Rows that waited for a design question move when an ADR answers it; the notes name the ADR.*

This page lists every requirement found in the starting materials, together with the requirements the architect adds. Each row says who states the requirement and where it stands. Where a row comes from, which decisions it depends on and how it is verified is in the [Traceability Matrix](traceability.md).

Nothing on this page is a design. A row says what gefe has to be or do. The [Architecture](../design/architecture.md) says how.

## How to read this page

**Origin** says who states the requirement.

| Origin | Meaning |
|---|---|
| Owner | The owner's rules, direction and task prompts, or the owner's own words in SRC-A |
| A, B, C | A proposal in SRC-A (its answers), in SRC-B or in SRC-C |
| Architect | Added by the architect, not taken from any source |

"Owner, A" means that the owner states the requirement and SRC-A adds detail. The source identifiers are explained in the [Source Materials Review](source-materials.md).

**Status** says where the row stands.

| Status | Meaning |
|---|---|
| Binding | Owner direction. Only the owner changes it |
| Keep | Adopted from a proposal |
| Add | Added by the architect, and adopted |
| Change (ID) | The objective is kept. The means is replaced by the requirement named, or settled by the question named |
| Decide (ID) | Open. It waits for the decision or question named |
| Backlog | A candidate without commitment. It is in no milestone of the [Implementation Plan](implementation-plan.md), and enters one only by a decision |
| Decline | Not adopted. The note gives the reason |

The baseline is the rows marked Binding, Keep and Add: <<BASELINE>> of <<TOTAL>>.

<<COUNTS>>

"Proposal" counts the rows whose origin is A, B or C alone.

Three conventions:

- Rows are short on purpose. A row marked Keep adopts the requirement as worded here, not every detail of the source text.
- A row is written in the present tense, as a statement of what gefe is or does once the requirement is met.
- An identifier is never reused. A requirement that is withdrawn keeps its number and is marked.

## Users and use cases

The sources name these users. Grouping them is the architect's reading.

| User | Wants to | Named in |
|---|---|---|
| First-time user | Install gefe, run a bundled sample and read a result within minutes | A4q, A5q |
| Rust developer | Run a GA, GP or symbolic-regression search in a few lines. Later: bring their own representation, operators or evaluator | T4, A4, A5, B8 |
| Researcher | Compare representations, operators and strategies, and repeat any run exactly | A2, B4 |
| Analyst with their own data | Fit formulas to a data file from the command line, and judge the candidates | A5, A8 |
| Operator of governed jobs | Run searches under a policy: fixed limits, mandatory gates, an audit trail | A6, A7 |
| Reviewer: field staff or domain expert | Compare candidates, check their behavior, and adopt or reject with reasons | A9q, T7 |
| Owner of a receiving system | Take a validated artifact into an existing approval or configuration-management flow | A10q, T7 |
| Auditor | Find out later why a candidate was adopted, from which run, and under which conditions | A10, A11 |
| External client or agent | Start, watch and cancel jobs through an interface | A3 |
| Maintainer or contributor | Understand the design, and change it safely | RULES-G |

The citation keys are defined in the [Project Inventory](inventory.md#citation-keys). No interface for an external client is built until one is scheduled (decision D-04).

<<CATALOG>>
## Non-goals

What gefe does not plan or promise. A non-goal can be reopened, by the owner.

From the owner's direction and the sources:

| ID | gefe does not | Basis |
|---|---|---|
| N-01 | Become a tool for symbolic regression only | Owner (TP) |
| N-02 | Adopt or deploy a result by itself. People decide, and deployment stays with the existing release flow | Owner (T7); A9§3, A10§1 |
| N-03 | Offer a switch, mode, flag, environment variable or configuration field that relaxes a guardrail in governed execution | Owner (T3) |
| N-04 | Rely on formal verification as its main means of assurance | Owner (A1q); A1§3 |
| N-05 | Require an external runtime, an external service or a special system library | A4§2 |
| N-06 | Let a user steer a running search interactively | B12 |

Added by the architect, and approved with D-02:

| ID | gefe does not | Reason |
|---|---|---|
| N-07 | Provide bindings for other languages | SRC-C names them only among the things it could not verify. No one asks for them |
| N-08 | Evolve neural networks | Only SRC-B mentions neural architectures, in passing. They are a field of their own, with other evaluators and other costs |
| N-09 | Distribute one run over several machines | No source asks for it. SRC-A names distributed control only as something a first use must not require |
| N-10 | Manage identities, authenticate users or hold approval authority | These belong to the receiving system (REV-26) |
| N-11 | Sandbox arbitrary user code inside its own process | A process cannot contain code that runs inside it. Isolation, where wanted, means a separate process (D-08) |
| N-12 | Run as a hosted service | No source asks for it. A listener for local or internal use is not built until one is scheduled (D-04) |

## Requirements that cannot be tested as written

These rows are kept, but their source wording cannot be turned into a test. Each needs the rewording or the definition named in the last column before it enters a milestone.

| Requirement | Source wording | Why it cannot be tested | Route |
|---|---|---|---|
| CLI-02 | "try within minutes" | No starting point, no machine and no path are defined | Defined in stage S4: the first-use path of the guide as a script, within an allowance of time, measured in CI (ADR-0032) |
| CLI-05 | "seconds to tens of seconds" | The time depends on the machine | Defined in stage S3: caps that are compiled into the experiment command (ADR-0022). Defined in stage S4: defaults that fit a stated allowance of time on the reference platform (ADR-0032). The values come with the milestone that introduces each limit |
| EVL-03 | A timeout of 50 ms per evaluation | A process has no means to interrupt its own computation | Replaced by EVL-09. The cost of an evaluation is known before it runs, and the clock limits the search (ADR-0022) |
| REP-02 | "same seed, same result" | It does not say across what: thread counts, platforms, versions | The reproducibility promise (D-03, REP-09) |
| SR-08 | "complexity" | No measure is defined. The example values are neither node counts nor operator counts | Defined in stage S2: the size of the expression written out in full (ADR-0010) |
| VIS-16 | "elbow point" | No definition | Define the rule, or drop the marker (Q-40) |
| SAF-13 | "never production data" | Software cannot tell what a file contains | A documented boundary plus an enforced size limit (SAF-06) |
| ART-08, REV-05 | "near-immutable", "append-only" | A file on a writable file system can always be rewritten | Defined in stage S3 as what can hold and be tested: gefe writes a file once, only adds records, and a change is detected (REV-25, ADR-0026) |
| PRN-11, QLT-04 | "lightweight", "minimal" | No measure | Defined in stage S2: the core layer has no third-party dependency and no standard library, and both are checked by tools (ADR-0002, ADR-0018) |
| QLT-01 | Performance as a priority | No source gives a number | Defined in stage S4: allowances of time and memory, four targets that a measurement can miss, and for each benchmark a measured baseline with a tolerance (QLT-03, ADR-0032) |
| TEL-01 | "diversity" | Each representation needs its own measure, and none is defined | Defined in stage S2 for every representation: the number of distinct fitness values (ADR-0016). Measures on genotypes are deferred |
| TEL-05 | "sensitive information" | Not defined | Defined in stage S2: what an artifact and a progress line never contain (ADR-0016, ADR-0017) |
| TEL-08 | "zero overhead" | Zero cannot be shown | Defined in stage S4: the pass that builds a generation report, as a share of the time that the engine itself takes, with a stated maximum (ADR-0032) |
| EVL-04, EVL-05 | Evaluators are pure and deterministic | gefe cannot inspect user code | True by construction for built-in evaluation. For a user's own code: a documented contract; for what it returns, the answers that the caller states and a sample that is evaluated twice (ADR-0037); and the reported candidates are measured again (D-08, ADR-0021) |
| REV-15 | The receiving system "must reject" | gefe does not control the receiver | Defined in stage S3: a bundle has no form of the rule without its guard, and a checker runs on the receiving side (ADR-0027) |
| PRN-02 | Interfaces "do not confuse users" | It is a judgment | Each ADR for something a user sees says how it could be misread and what prevents it (D-05). Review criteria for each interface, and first-use tests (S4) |

## Acceptance criteria

Acceptance is defined at three levels.

1. **Requirement.** Each row names how it is verified, in the Verify column of the [Traceability Matrix](traceability.md). A row that cannot be verified as written is listed in the section above.
2. **Milestone.** The owner asks for acceptance criteria for every milestone (VER-05). They are written in stage S4, from the rows assigned to each milestone.
3. **Release.** The release review verifies the nine items of VER-06, and a release candidate carries what CON-17 lists.

At every level, completion is accepted on actual output, never on a report alone (CON-12).

## Changing this page

The owner approved this page as the baseline on 2026-12-14. Since then:

- A Binding row changes only by the owner's decision.
- Any other row changes through an ADR or an RFC that names it. An answer in [Open Decisions](open-decisions.md) moves the rows that wait for it.
- The [Traceability Matrix](traceability.md) repeats every identifier and title, and changes together with this page. Both pages are generated from one set of records by the tools in `docs/tools`, so they cannot disagree.
