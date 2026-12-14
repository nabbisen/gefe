# Handoff for RFC NNN — Title

*How to use this template: copy it to `rfcs/handoffs/NNN-slug/README.md`, with the number and the slug of the RFC. A handoff has no state of its own: it follows its RFC. Remove the lines in italics.*

**RFC.** The path of the RFC, and the commit at which this handoff was written.

A handoff says how to build and verify what the RFC decided. It decides nothing. Where it disagrees with the RFC, the RFC holds. Work on it starts on the owner's word.

## What to read first

*The sections of the RFC, the design pages and the records that the team reads before the work. The page for contributors, with the gate before a push.*

## What holds for every unit

*The parts that are the same for every unit of this handoff. A unit refers to them, and does not repeat them.*

- **What must not change:**
- **Prohibited shortcuts:**
- **Modules and boundaries:**
- **Compatibility:**
- **Security:**
- **Commits:** each commit names its unit in its message, as `NNN/NN`
- **Gates:** the gate before a push passes for every commit that is pushed
- **Required evidence:** for each check, the command as it was run and its output. A check that was not run is listed as not run, with the reason
- **Form of the review request:** the template `rfcs/templates/review-request.md`

## When to stop and ask

Stop that part of the work, and ask the architect in writing, when:

- a requirement is unclear, or contradicts another;
- the design cannot be built as written;
- a public item would change that the unit does not name;
- there is a concern about security;
- data or compatibility could be lost;
- the change grows far beyond the unit;
- a required test cannot be run;
- a defect elsewhere blocks the work;
- several reasonable ways differ in design;
- a cost or a risk is much higher than expected.

## Units

*In their order. The architect fills in the outcome at once after the review of each unit, with any condition. Where the plan asks for a check first, it is unit 01, and no other unit starts before it is approved. Its review request holds the records that were read, the code that tried them, and each difference that was found, or the statement that none was.*

| Unit | File | Depends on | Outcome of the review |
|---|---|---|---|
