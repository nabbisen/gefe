# ADR-0044: A search that has no further generation ends its run with a reason

- **Status:** Accepted
- **Date:** 2026-12-16
- **Decision owner:** Architect
- **Requirements:** PRN-02, ENG-07, ENG-08
- **Supersedes in part:** [ADR-0005](0005-engine-control.md): the table of stop reasons, which gets a seventh, and the meaning of the status `completed`. Everything else of that record stands. [ADR-0024](0024-validation-gates.md): the table of how a job ends, in which a search that ended by itself is read where a limit that the run counts is named
- **Related:** [ADR-0003](0003-vocabulary.md), [ADR-0041](0041-architect-builds-the-foundation.md); [Core Model](../design/core-model.md#how-a-run-ends); [Glossary](../reference/glossary.md#stop-reasons); [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)

## Context

[ADR-0005](0005-engine-control.md) gave a run six stop reasons. Four are counted by the run: the target, and the limits on generations, evaluations and stagnation. Two come from outside. A pure function of the last generation report gives the reason that holds.

The protocol of a search lets a search end by a plan of its own: it gives a next batch of 0 in the report of its last generation, and from then on `ask` returns an empty batch and `tell` is refused. The standard engine ends this way in one case only, after the generation with the largest number, and there the generation limit always holds. A search of a caller's own can end earlier: one that tries every candidate of a small space, or one with a fixed plan of generations.

**By reading** the design, in the review of the unit that builds the protocol: for the last report of such a search none of the four limits holds. The generation limit is not reached, and the evaluations plus a next batch of 0 pass no limit. So the loop that drives the search goes on: it asks, is given an empty batch, tells, and is refused. The run ends with an error, and a run that ends with an error has no status, no stop reason and no result. The search did nothing wrong, and the caller gets nothing.

Every run ends with an explicit stop reason (ENG-08). None of the six says that the search has finished.

## Decision

1. **A seventh stop reason, `search_ended`:** the search has no further generation. It holds for a report with a next batch of 0, which is the one sign of a last generation.
2. **It is counted by the run**, like the limits: the function that reads the last report gives it. Its status is `completed`.
3. **It is the second in the order**, after `target_reached` and before `generation_limit`. When several conditions hold at once, the first in the table is the reason, as before.
4. **For a job it is like a limit that the run counts.** Every candidate is validated, the run is `completed` with this reason, and the job is `completed`. A stop request that is seen during validation ends the job as `stopped` and leaves the run as the search ended it, as for every other reason.

| Stop reason | Counted by | Checked |
|---|---|---|
| `target_reached` | The run | After each generation |
| `search_ended` | The run | After each generation |
| `generation_limit` | The run | After each generation |
| `evaluation_limit` | The run | After each generation, before the next batch |
| `stagnation` | The run | After each generation |
| `cancelled` | Outside | After each generation, and between two evaluations |
| `time_limit` | Outside | After each generation, and between two evaluations |

| Status | Meaning |
|---|---|
| `completed` | The run ended by itself: by a limit that it counts, or because its search had no further generation |
| `stopped` | The run was ended from outside: `time_limit` or `cancelled` |

## Options considered

- **No new reason: `generation_limit` for a next batch of 0.** The list stays as it was. A caller who set a limit of 1,000 generations and reads `generation_limit` after generation 7 is told something that is not so, and would raise a limit that was never reached.
- **No new reason: the documentation tells a loop to end at such a report.** Every loop would have to know, and would still have no reason to put in its result.
- **A new reason, after the limits in the order.** A run whose search ends in the generation of its limit would read `generation_limit`. That is true, and says less: after `search_ended`, no larger limit lets the run go on, and that is what a caller wants to know before running it again.
- **A new reason, second in the order,** as decided. The target stays first: a run that reached its target in its last generation did what it was run for.

## Consequences

- The closed list of stop reasons has seven identifiers. Nothing was released with six.
- A run whose search ended in the generation in which its target was reached ends with `target_reached`: the reason says that the search has no further generation only where nothing before it in the order holds.
- The states of a job stay the five that they were. The state `completed` now also covers a search that ended by itself.
- A run of the standard engine that completes the generation with the largest number ends with `search_ended`, where it would have ended with `generation_limit`. No run of that length is made.
- A loop that drives any search under limits ends without an error, also where the search ends first. The rule that a run under limits never asks an ended search needs no further check.
- The enumeration of the reasons is not exhaustive for code outside gefe, so a later reason breaks no caller.

## How it could be misread

- **As a sign that the search found the best candidate.** It is none. The search ran what it had planned.
- **As an error.** It is a reason like the others, and the run returns its result.
- **As a reason that a driver sets.** The function of the limits gives it, from the report alone, so a run that is repeated ends with it at the same generation.
