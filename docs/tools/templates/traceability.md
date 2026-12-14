# Requirements Traceability Matrix

*Established in stage S1, the initial investigation. The matrix covers all <<TOTAL>> rows of the [Requirements](requirements.md) page, with the same identifiers and titles.*

The matrix traces in two directions. Forward: from each requirement to its sources, to the stage that designs it, to the ADRs that design it, to the decisions it depends on, to the step that delivers it, and to the way it is verified. Backward: from each section of each source to the requirements taken from it, so that nothing in the sources is dropped without a record.

The ADR column was added in stage S2, and stage S3 filled it for the rows it designs. Later stages add the milestone and the RFC (S4), and the tests (implementation).

## How to read the matrix

| Column | Meaning |
|---|---|
| Sources | Citation keys, defined in the [Project Inventory](inventory.md#citation-keys). "from X" marks an addition by the architect that is derived from X. "S0 §n" is section n of the [Source Materials Review](source-materials.md). "—" marks an addition with no source |
| Design | The startup stage that designs or settles the requirement: S2 architecture, S3 security and quality, S4 planning. "—" is a standing rule that applies everywhere |
| ADR | The [architecture decision records](../adr/README.md) that design the requirement. The column is taken from the "Requirements" line of each record. "—" means that no record names the row yet: its stage has not designed it, or it is a standing rule or a backlog row |
| Decisions | The owner decisions (D) and design questions (Q) in [Open Decisions](open-decisions.md) that the requirement depends on |
| Step | The step of the roadmap's proposed development outline that first meets the requirement. "1+" means from step 1 on, growing with each step. "L" means later than the four steps. "—" means not tied to a step |
| Verify | How the requirement is verified; see the codes below. "—" means there is nothing to verify until the row's status is settled |

The steps are the architect's proposal: 1 GA foundation; 2 tree-based GP and symbolic regression; 3 more representations, and governance; 4 visualization and human review. Stage S4 turns them into milestones, and may split them.

<<VERIFY>>

## Forward: from requirement to source, design and verification

<<RTM>>
## Backward: from source to requirement

Every section of every source appears here. "Also in" names another page of this investigation that records the section's content. "Not carried" names what was left out, and why.

<<BACKWARD>>
## SRC-C identifiers

SRC-C numbers its own requirements and risks. This table maps each of them.

<<SRCC>>

## Load per step

How many rows each step of the proposed outline carries. A row marked "1+" or "2+" is counted once, at the step where it starts.

<<STEPLOAD>>

## Decisions and the requirements behind them

The reverse of the Decisions column: how many requirements depend on each decision or question, and where it stands.

<<DECISIONS>>

D-01 and D-02 concern every row. D-07, D-11, Q-01 and Q-38 are not tied to single rows.

## Gaps

- **Tests.** No test exists, so no row traces to a test yet. The Verify column states the intended method only.
- **ADRs.** The ADR column shows which records name a row. It does not show that a record covers every part of the row.
- **Milestones and RFCs.** The Step column is a proposal. No milestone and no RFC exists before stage S4.
- **Granularity.** Some rows bundle several items: GRD-02 lists seven kinds of gate, and VER-06 nine items of review. They are split when a milestone needs to verify the parts separately.
- **Sources.** SRC-A is a translation. The matrix cites the translation, and the original was not compared line by line.
