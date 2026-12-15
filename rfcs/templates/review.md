# Review of unit NNN/NN — Title

*How to use this template: written by the architect for one review request. Its outcome enters the README of the handoff at once, and what lasts of it enters the outcome of the RFC. Remove the lines in italics.*

- **Request:**
- **Commit reviewed:**
- **Outcome:** one of: approved; conditionally approved; corrections required; design revision required; requirements clarification required; owner decision required

## What the reviewer ran

*The gates and the commands, with their output. Approval rests on these, and not on the output in the request.*

## Against the acceptance criteria

| Criterion | Holds | Evidence |
|---|---|---|

## Against the rules for every milestone

*The rules of the implementation plan that this unit touches, each with whether it holds.*

## Safety, determinism and error handling

*Looked at for every unit, whatever its criteria name. One line each, with what was read or run. "Not touched by this unit" is a statement.*

- **Safety:** what the unit does with a value it does not accept, with a limit, and with anything that comes from outside.
- **Determinism:** what the unit draws, in which order, and what could make two runs differ.
- **Error handling:** each error the unit can return, whether it says what to do, and whether a refused call leaves anything changed.

## Against the points for review

*The points that the record on code policies lists for review: each that applies, with what was found.*

## Findings

*One block for each finding.*

### 1. Title

- **Problem:**
- **Why it matters:**
- **Severity:**
- **Evidence:**
- **Action:** required, or recommended
- **State that is expected afterwards:**
- **Tests to add:**
- **Documents to change:**

## Conditions

*For "conditionally approved": each condition, and whether it becomes a correction, a unit, or debt that the roadmap shows.*

## For the outcome in the RFC

*The deviations from the approved design, each with its ADR; the debt; the risks that remain.*
