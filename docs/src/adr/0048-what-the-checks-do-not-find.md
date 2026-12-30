# ADR-0048: The checks of an evaluator: one more thing that they do not find, and four readings

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decision owner:** Owner. Decided on 2026-12-30: the architect put five points to the owner, each with a proposal, four of them with [ADR-0047](0047-the-check-sample.md) and one with the RFC of the drivers. The owner accepted each as it was proposed, and asked that each be held once more against what a user can misread and against a mistake that passes without a sign. What that reading added is the architect's, and stands under "What goes with each point"
- **Requirements:** EVL-10, EVL-11
- **Supersedes in part:** [ADR-0037](0037-evaluator-checks-and-isolation.md): the list of what the checks do not find has one line more; "for whatever reason" holds where each evaluator in front says so; and "the bundled problems state theirs" holds from the release that brings bundled problems; and the sentence of a summary is worded for a run that completed no generation. Everything else of that record stands
- **Related:** [ADR-0047](0047-the-check-sample.md), [ADR-0008](0008-faults-and-errors.md); [Implementation Plan](../project/implementation-plan.md); [RFC 002](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)

## Context

[ADR-0037](0037-evaluator-checks-and-isolation.md) is the owner's record on the checks of a caller's evaluator. [ADR-0047](0047-the-check-sample.md) answered what the second of those checks needs, and found four places where its answer touches a sentence of that record or a criterion of the plan. An architect's record does not change an owner's, so it listed the four for the owner. The RFC of the drivers added a fifth: the plan asks that each bundled problem states an answer, one milestone before the bundled problems exist.

The owner decided the five on 2026-12-30, each as it was proposed.

**Not verified.** No driver is built. What this record says of one was read against the design and against the kernel, and not run.

## Decision

### The five points

1. **The list of what the checks do not find has one line more:**

   - An evaluator in front of another that does not pass `fault_in_front` on. The sample can then fall on a candidate for which the evaluator behind is not reached, and the second check sees less than its count says.

   "A candidate that is not evaluated, for whatever reason, is not chosen" holds where each evaluator in front names the fault that it gives by itself, as ADR-0047 has it. Those of gefe are built to. In one of a caller's own the method is provided and names nothing, so it can be forgotten, and that is now on the list.
2. **"From the seed" stays.** The candidate of a later batch is chosen from the seed and the generation, so that two runs of one search from two seeds can look at different places. A search therefore names its seed, as ADR-0047 decides.
3. **The two counts of a run that completed no generation.** Such a run states zero check evaluations, as ADR-0047 has it, also where it evaluated stated answers before it was stopped. The criterion of the plan that holds the calls of the evaluator against the two counts is for a run that completed a generation and was not stopped inside a batch, and the plan says so in its own text.
4. **The sentence of a summary,** "how many check evaluations gefe made". For a run that completed no generation it must not read as if the evaluator had not been called. The RFC of the milestone that builds the summary words it, and the plan's criterion on that sentence asks for it.
5. **"The bundled problems state theirs"** holds from the milestone that brings the bundled problems, and the plan holds it as a criterion there. Before it, each example of the library states an answer of its problem.

### What goes with each point

These are the architect's, from the reading that the owner asked for. Each closes a way in which a point above could mislead, or in which a mistake could pass without a sign.

| Point | What goes with it |
|---|---|
| 1 | The documentation of the trait `Evaluate`, and not only that of the method, says in its first lines that an evaluator in front of another passes the call on, and what follows where one does not. The first page about a fitness function of one's own carries the line with the list. What is forgotten is bounded: no report changes by it, of an outcome only the count of check evaluations can, and no error is raised that would not be one |
| 2 | A driver reads the seed of a search once, before it first asks the search, and keeps it for the run. The outcome states it. A search of a caller's own whose seed changes cannot move the sample by it, and the seed that an outcome shows is the one that the samples were drawn from |
| 3 | The first line of the documentation of the count says what a zero means, and that of the number of stated answers says that it counts what was stated. An outcome names no generation for these runs, and for no other |
| 4 | The plan's criterion names this record, so that the wording does not rest on a memory |
| 5 | The first example that a user reads, in the README, states an answer too: one line, with a value that nobody has to invent. No answer is required, as ADR-0037 has it |

## Options considered

The options are the architect's: those that were weighed for the proposals, and those that the reading afterwards added.

| Option | Outcome |
|---|---|
| `fault_in_front` without a provided form, so that nobody can forget it | Every evaluator that is written by hand would carry a line that says nothing, for good, and a newcomer would meet the term before the first search. With the provided form, what is forgotten weakens a check and makes no result wrong |
| Count the check evaluations that were made, also in a run that completed no generation | The number would say what happened. It would depend on the moment at which a stop was seen, where ADR-0037 asks for counts that the definition and the completed generations give. Every other count of evaluations in an outcome belongs to completed generations too |
| Evaluate the stated answers without a look at the stop request, so that their number is always whole | The count would be whole. A caller could not stop a run for as many evaluations as the ceiling of stated answers allows, with an evaluator of any cost |
| A sample from the generation alone | No method on a search. The places of a batch that are looked at would be the same for every seed |
| Leave the sentence on the bundled problems where it is, and read it as empty until they exist | Nothing to change. A criterion that nothing can meet when its milestone ends teaches that criteria are read loosely |
| **The five points as proposed, each with what goes with it (chosen)** | No sentence of the owner's record says more than the code does, and each reading stands where a user meets it |

## Consequences

- The list of ADR-0037 is read with the line of this record. The first page about a fitness function of one's own carries the whole list.
- Two criteria of the plan change their last sentence, and one of a later milestone gains two.
- Nothing of the kernel changes beyond ADR-0047.
- The outcome of a run gains the seed.

## How it could be misread

- **Zero check evaluations as "the evaluator was not called".** The count belongs to completed generations, like every count of evaluations in an outcome. A run that was stopped before its first generation was completed may have called the evaluator, and its outcome names no generation.
- **The new line as a fault of gefe's own evaluators in front.** They are built to pass the call on, and tests are to hold it. The line is about one that a caller writes.
- **"From the seed" as a promise that more seeds find every mistake.** The check samples. A repeated run remains the full comparison.
- **An example that states an answer as a rule that every search must.** No answer is required. The number of stated answers is in every outcome, also when it is zero.

## Open points

- The wording of the sentence of a summary, for a run that completed no generation: the RFC of the milestone that builds the summary.
