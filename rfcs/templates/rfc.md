# RFC NNN — Title

**Status.** Proposed
**Tracks.** The milestone of the implementation plan, or the change of substance, that this RFC covers.
**Touches.** The crates, commands, formats and documents that change.

*How to use this template: copy it to `rfcs/proposed/NNN-slug.md`, with the next free number. Keep every heading. Under a heading that does not apply, write "None", with one line that says why. Remove the lines in italics.*

## Summary

*What is built, in a few sentences, and what a user can do afterwards.*

## Motivation

*The problem, and why it is solved now. The entry of the roadmap that this belongs to.*

## Scope

*What is included. What is left out, and where it goes instead.*

## Requirements and constraints

*The requirement rows that this RFC meets, by ID. The ADRs and design pages that it relies on. The decisions of the owner that bind it.*

## Design

*Data structures first: the types, their invariants and the formats. Then the public items, with their names and signatures. Then behavior, errors and limits. For each limit: its kind, a size or an amount of work; the measurement that sets its value, or the reason from the arithmetic; and a provisional value to build with. The value that results is recorded in the outcome.*

## Alternatives

*The options that were compared, and why each of the others was not chosen.*

## Compatibility

*What changes for existing users: the API, file formats, results, the minimum Rust version.*

## Security and operation

*The threats that this work answers or opens, by ID. What fails closed, and how. What an operator has to know.*

## Testing and verification

*The tests by kind: property-based, regression, deterministic, smoke, stress. Generators and reference values. The measurements, with the allowance or the target that each is held against. What cannot be tested, and what is done about it.*

## Acceptance criteria

*Every criterion of the milestone from the implementation plan, each with the test or the command that shows it. A criterion is dropped or weakened only by the owner's decision.*

| # | Criterion | Shown by |
|---|---|---|

## Units of work

*The units in their order. Each can be reviewed by itself, and leaves the project whole. Where the plan asks for a check first, it is unit 01: the records are read against working code, and no other unit starts before it is approved.*

| Unit | Content | Depends on | Criteria covered |
|---|---|---|---|

## Dependencies and risks

*Other RFCs, open decisions, third-party crates. Risks, by ID where the register has them.*

## Open questions

*Each with who decides it. None may block a unit when the RFC is accepted. The architect accepts an RFC when the development team has read it and the owner has decided what is reserved to the owner.*

## Outcome

*Written by the architect when the milestone ends.*

- **Delivered:**
- **Deviations from the approved design:** each with its ADR
- **Technical debt:** each item with the milestone that resolves it, or the reason why it stays
- **Limits:** each value, with the measurement or the reason that set it
- **Targets:** each that the milestone measured, with the result
- **Risks that remain, and next steps:**
- **Evidence:** the commit, and the commands that were run, with their results in short
- **Reviews:** the units, each with the outcome of its review
