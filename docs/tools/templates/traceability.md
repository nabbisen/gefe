# Requirements Traceability Matrix

*Established in stage S1, the initial investigation. The matrix covers all <<TOTAL>> rows of the [Requirements](requirements.md) page, with the same identifiers and titles.*

The matrix traces in two directions. Forward: from each requirement to its sources, to the stage that designs it, to the ADRs that design it, to the decisions it depends on, to the milestone that first meets it, and to the way it is verified. Backward: from each section of each source to the requirements taken from it, so that nothing in the sources is dropped without a record.

The ADR column was added in stage S2, and stage S3 filled it for the rows it designs. Stage S4 put the milestone of the [Implementation Plan](implementation-plan.md) in the place of the step of the first outline. The Tests column was added with the first milestone, and is filled from the tests themselves as they are written.

## How to read the matrix

| Column | Meaning |
|---|---|
| Sources | Citation keys, defined in the [Project Inventory](inventory.md#citation-keys). "from X" marks an addition by the architect that is derived from X. "S0 §n" is section n of the [Source Materials Review](source-materials.md). "—" marks an addition with no source |
| Design | The startup stage that designs or settles the requirement: S2 architecture, S3 security and quality, S4 planning. "Later" is a row whose design waits for a decision that follows the startup: the viewer (D-10, Q-40) or a listener (Q-41). "—" is a standing rule that applies everywhere |
| ADR | The [architecture decision records](../adr/README.md) that design the requirement. The column is taken from the "Requirements" line of each record. "—" means that no record names the row yet: its stage has not designed it, or it is a standing rule or a backlog row |
| Decisions | The owner decisions (D) and design questions (Q) in [Open Decisions](open-decisions.md) that the requirement depends on |
| Milestone | The milestone of the [Implementation Plan](implementation-plan.md) that first meets the requirement. "M3+" means from M3 on, growing with later milestones. "L" means later than the thirteen milestones: a backlog row, or a row that waits for a decision. "—" means not tied to a milestone: a standing rule, or a row that is not adopted as it stands |
| Verify | How the requirement is verified; see the codes below. "—" means there is nothing to verify until the row's status is settled |
| Tests | How many tests name the row in a trace line. [Traced Tests](traced-tests.md) lists them, and says what a trace line is. "—" means that no test names the row |

The owner authorized the plan with decision D-13 on 2026-12-15, and confirmed its cut into phases. A row moves only together with the plan.

<<VERIFY>>

## Forward: from requirement to source, design and verification

<<RTM>>
## Backward: from source to requirement

Every section of every source appears here. "Also in" names another page of this investigation that records the section's content. "Not carried" names what was left out, and why.

<<BACKWARD>>
## SRC-C identifiers

SRC-C numbers its own requirements and risks. This table maps each of them.

<<SRCC>>

## Load per milestone

How many rows each milestone carries. A row marked with a plus sign is counted once, at the milestone where it starts. The numbers say where requirements are first met. They do not measure effort: the sizes of the milestones are in the plan.

<<MSLOAD>>

## Decisions and the requirements behind them

The reverse of the Decisions column: how many requirements depend on each decision or question, and where it stands.

<<DECISIONS>>

D-01 and D-02 concern every row. D-07, D-11, D-12, D-14, Q-01 and Q-38 are not tied to single rows.

## Gaps

- **Tests.** No test exists yet, so no row traces to one. The Verify column states the intended method. The Tests column counts the tests that name a row. It does not show that they cover every part of the row: that is read in the review of each unit of work.
- **ADRs.** The ADR column shows which records name a row. It does not show that a record covers every part of the row.
- **Milestones and RFCs.** The Milestone column follows the plan that the owner authorized (D-13). No RFC exists yet, so no row traces to one.
- **Granularity.** Some rows bundle several items: GRD-02 lists seven kinds of gate, and VER-06 nine items of review. They are split when a milestone needs to verify the parts separately.
- **Sources.** SRC-A is a translation. The matrix cites the translation, and the original was not compared line by line.
