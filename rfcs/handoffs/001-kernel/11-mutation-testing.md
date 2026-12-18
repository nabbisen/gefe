# Unit 001/11 — Mutation testing

## Purpose

The tests of the four crates are tested themselves: each small change to the code is tried, and a change that no test notices is a gap. Afterwards every such gap has a test, or a written reason why no test can tell the change from the original.

## Background

The four crates, their tests, the joint tests and the measurements are complete. `gate.py mutants` exists since unit 01, and runs `cargo-mutants` at the version of `tools/versions`, through the guard.

## RFC and requirements

- RFC 001, section "Testing and verification", its last two paragraphs.
- Rule E5 of the milestone.
- Requirement rows: VER-04, VER-08, VER-20.
- Records: ADR-0028.

## What changes

Tests in the four crates and in `joint-tests`, where a mutant survived. `docs/src/project/measurements.md`: a section on mutation testing. `CHANGELOG.md`.

Reviewed before the main branch: no.

## What must not change

As in the README. This unit adds tests. Where a surviving mutant shows a defect in the code, and not a gap in the tests, the defect gets a regression test and is fixed, and the request names it as a correction to the unit that built the code. Where the fix would change a public item, an order of draws or a result, stop and ask.

## Required implementation

1. Run `python3 tools/gate.py mutants` on the four crates, through the guard.
2. For each mutant that survives: a test that fails with it, beside the code that it changes, with its trace line.
3. For a mutant that no test can tell from the original: the reason, in words that a reviewer can check. A branch that cannot be reached, and returns `BrokenInvariant`, is such a case, and is listed with it. One is known from the review of unit 07: in `Engine`, the second return of the check of the selection, for a further parent. The population has individuals there, since the first parent was chosen from it just before. So that return is reached only by a selection that answers for the first parent and then, for a further one, with a rank that is not of this ranking: one that goes around the compiler's check of lifetimes, which no test of gefe writes. The check exists for that selection, and it is no dead code; it is a line that no test reaches.
4. Name each such mutant in the configuration of the tool, `.cargo/mutants.toml`, with its reason in a comment beside it. `gate.py mutants` passes only where the tool missed no mutant, so a survivor without a test and without its line there fails the gate.
5. Run the gate again, until it passes.

## Required tests

The tests of step 2. Each is a test of the design, and not of the mutant: it names the invariant, the limit, the row or the threat that the changed line serves. If none can be named, that is a question to the architect.

## Required documentation

In the page of measurements, a section "Mutation testing": the commit, the date and the duration of the last whole run; the numbers of mutants that were made, caught and not caught, and of those that could not be built or ran out of time; and the list of the mutants that survive, each with its place and its reason.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| E5. Mutation testing has run on the code that the milestone built, in the crates of the core layer. A surviving mutant has a test, or a written reason why it changes nothing | The last lines of `python3 tools/gate.py mutants`; the section "Mutation testing" of the page of measurements |
| The workspace is whole with the added tests | `python3 tools/gate.py prepush`, and the run of `push.yml` on the three platforms |

## Prohibited shortcuts

As in the README, and: no mutant that is left out by a setting of the tool without its reason in the list; no test that asserts what the code does today without naming what it should do; no reason of the kind "unlikely" or "not important".

## Modules and boundaries

As in the README.

## Compatibility

As in the README.

## Security

As in the README. The code that enforces is where a surviving mutant matters most: the order, the limits and their comparisons, the check of a batch, the builders of a report, the rule of `below`.

## Known risks

- A whole run takes long. It is a heavy run: one at a time, through the guard, with its duration and its peak temperature in the request.
- A mutant that runs out of time is not caught. It is listed, and examined: a loop that no longer ends is often a caught mutant, and sometimes a missing bound.

## Required evidence

As in the README, and: the summary of the first whole run and of the last; the duration and the peak temperature of each.

## Form of the review request

As in the README.
