# Unit 002/12 — Mutation testing

## Purpose

The tests of the milestone are tested: mutation testing runs on what the milestone built or changed, and each mutant that survives gets a test or a written reason. Afterwards the tests of the kernel's changes, of the two new genotypes and of the enforcing code of the library are shown to notice a small change of that code, and the configuration of the tool names each mutant of the milestone that no test is asked to catch.

## Background

`python3 tools/gate.py mutants` makes small changes to the code, one at a time, and runs the tests of the changed crate against each. Since unit 02 it runs on `gefe` beside the four crates of the core layer. It passes only where the tool missed no mutant. It builds in a folder of its own, calls the guard for heavy runs by itself, refuses a second call in the same working copy while the first is at work, and judges again, in a pass of its own, a mutant that ran out of time in a run that the guard had paused.

`.cargo/mutants.toml` names the mutants of the first milestone that no test is asked to catch, each with its reason, and a line with their number, 69, which the gate holds against what the file leaves out. The section "Mutation testing" of `docs/src/project/measurements.md` records the run of the first milestone: 921 mutants, in 7 hours and 54 minutes, of which the guard had the run paused for more than six.

The tests beside the code judge a mutant, and the joint tests do not: a pinned run would catch most mutants and say of none what it broke (RFC 001, "Testing and verification").

The lines changed on purpose, which each unit tried by hand, were the first pass of this work.

## RFC and requirements

- RFC 002, section "Tools and gates": the rows G2 and G4. "Acceptance criteria", the row E5, which says why the gate runs on the whole of `gefe`. RFC 001, "Testing and verification", for what judges a mutant.
- Rule E5 of the milestone: mutation testing on the code that the milestone built or changed in the core layer, and on the code of `gefe` that enforces: the loop of the drivers with its refusals and its limits, the two checks, the placing of results, `InSpace`, and the checks of the builder. The gate runs on the whole of `gefe`, which is more than the rule asks.
- Requirement rows: VER-04, VER-08, VER-20, and each row that an added test names.
- Records: [ADR-0028](../../../docs/src/adr/0028-testing-strategy.md), [ADR-0033](../../../docs/src/adr/0033-ci-and-gates.md).

## What changes

Tests beside the code, in the five crates, where a mutant survived. `.cargo/mutants.toml`: the mutants of this milestone that are left out, each with its reason, and the line of their number (G4). `docs/src/project/measurements.md`: the section "Mutation testing", by the record of this run. `CHANGELOG.md`.

**Reviewed before the main branch: the whole unit.** It changes the configuration that a gate reads (G4). The request names a commit that the main branch does not hold yet.

## What must not change

As in the README. This unit adds tests. Where a surviving mutant shows a defect in the code, and not a gap in the tests, the defect gets a regression test and is fixed, and the request names it as a correction to the unit that built the code. Where the fix would change a public item, an order of draws or a result, stop and ask. No pattern of the first milestone is removed or widened without its reason being read again. `tools/gate.py` is not changed.

## Required implementation

1. Run `python3 tools/gate.py mutants`, through the guard that it calls.
2. For each mutant that survives: a test that fails with it, beside the code that it changes, with its trace line. That holds for the whole of `gefe`, as for the four crates: the gate passes only where no mutant is missed.
3. For a mutant whose tests do not end: it is not caught. Where the code lacks a bound that it should have, the code gets the bound, with a regression test, and the request names it as a correction. Where the code is right and only the mutant runs without end, the mutant is named as step 4 says, with that reason.
4. For a mutant that no test can tell from the original: the reason, in words that a reviewer can check, in `.cargo/mutants.toml` beside its pattern. A branch that cannot be reached, and returns `BrokenInvariant`, is such a case. What the RFC names under "What cannot be tested", a changed floating-point environment and, on a platform without a request that the system refuses, a refused thread, is examined like any other code, and gets a pattern only where no test can reach the mutant. The line of the number changes with every pattern.
5. Run the gate again, until it passes.

## Required tests

The tests of step 2. Each is a test of the design, and not of the mutant: it names the invariant, the limit, the row or the threat that the changed line serves. If none can be named, that is a question to the architect.

A test of code with threads orders its threads by what they share, as in unit 07. A mutant that only shows by the timing of a machine is not caught by a test that waits.

## Required documentation

In the page of measurements, the section "Mutation testing", beside the record of the first milestone, which stays as it is: the commit, the date and the duration of the last whole run, the commit named as the README says of records; the compiler and the tool; the numbers of mutants that were made, left out, tested, caught and not caught, and of those that could not be built or ran out of time; the last line of the gate; and the list of the mutants of this milestone that are left out, each with its place and its reason: those that change nothing, and apart from them those that only run without end.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| E5. Mutation testing has run on the code that the milestone built or changed in the core layer, and on the code of `gefe` that enforces. A surviving mutant has a test, or a written reason why it changes nothing | The last line of `python3 tools/gate.py mutants`; the section "Mutation testing" of the page of measurements, with the record of this run beside that of the first milestone |
| The number that the configuration states is the number that it leaves out | `python3 tools/gate.py mutants`, which fails otherwise |
| The workspace is whole with the added tests | `python3 tools/gate.py prepush`, and the run of `push.yml` on the three platforms |

## Prohibited shortcuts

As in the README, and: no mutant that is left out by a setting of the tool without its reason in the list; no pattern that is wider than the mutants that were examined; no test that asserts what the code does today without naming what it should do; no reason of the kind "unlikely" or "not important"; no source that holds the word `mutants`; no second run beside the first.

## Modules and boundaries

As in the README. A test that catches a mutant is in the crate of the mutated code. A joint test catches none.

## Compatibility

As in the README. The unit changes no behaviour, but for a defect that it finds.

## Security

As in the README. The code that rule E5 names is the code that fails closed: a mutant that survives in a refusal, in a check or in the placing of a result is a way in which the library could stop holding a limit without a test noticing.

## Known risks

- The gate runs on the whole of `gefe`, also on code that rule E5 does not name: a message, a `Debug` form, a reading method. A mutant there has a test or a pattern with its reason like any other. Where a test for it would hold nothing of the design, that is a question to the architect, as "Required tests" has it.
- The run is long. That of the first milestone took most of eight hours on four crates, with the guard pausing it, and this one has a fifth crate with threads. Plan it as one run, started when the machine is free, and report the duration, the pauses and the peak temperature.
- A mutant in code with threads can hang a test. The tool ends a test after a time of its own, and the gate judges a mutant again that ran out of time under a pause. A mutant that ends in neither way is reported, and is not waved through.
- A pattern names a file, a column, a change and a function, and leaves out the line. A pattern that is written for one mutant can meet another that nobody examined: the number is what holds that, so count before and after each pattern.

## Required evidence

As in the README, and: the last line of the gate, with the numbers of mutants; for each mutant that survived the first pass, the test that now catches it or the pattern with its reason; the number that the configuration stated before and states now; the duration, the pauses and the peak temperature of each run.

## Form of the review request

As in the README. The request names a commit that the main branch does not hold yet.
