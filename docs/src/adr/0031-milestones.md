# ADR-0031: How the work is cut into milestones

- **Status:** Proposed
- **Date:** 2026-12-15
- **Decision owner:** Owner. Major milestones and their order are reserved to the owner. The record is decided together with decision D-13
- **Answers:** Q-34. Settles conflict X-22
- **Requirements:** PRN-12, PRN-15, CON-13, CON-16, GA-01, GA-02, GA-03, GA-06, GP-02, GP-09, EVL-08, VIS-03, VIS-04, CLI-09, CLI-12, API-05, VER-04, VER-05, VER-14, VER-17, DOC-01, DOC-02, DOC-03
- **Related:** D-13; [ADR-0002](0002-workspace-layout.md), [ADR-0011](0011-tree-gp.md), [ADR-0013](0013-ga-genotypes-and-operators.md), [ADR-0022](0022-limits.md), [ADR-0024](0024-validation-gates.md), [ADR-0028](0028-testing-strategy.md), [ADR-0032](0032-measurement-and-allowances.md), [ADR-0034](0034-releases-and-distribution.md), [ADR-0035](0035-rfcs-handoffs-and-reviews.md); [Implementation Plan](../project/implementation-plan.md)
- **Supersedes in part:** [ADR-0011](0011-tree-gp.md): the list of tree mutations. Hoist mutation is added. [ADR-0013](0013-ga-genotypes-and-operators.md): the list of mutations. Uniform reset is added for real vectors, and uniform reset and step for integer vectors

## Context

The owner asks for an order: a working GA foundation first, then tree GP and symbolic regression, then the other representations and governance, with a thin Rust API and a quick-start command line that do not weaken production safety. The owner also asks for acceptance criteria for every milestone, for a first implementation that is not over-engineered, and for paths of expansion that stay clear. Every milestone has to be a whole, integrated state of the project (CON-13).

The sources disagree on breadth (conflict X-22). SRC-C lists a large catalog of algorithms and operators. The owner's order starts small.

Four facts from the earlier stages bear on the cut:

- The first step of the outline carries the largest share of the requirements, because seeds, limits and tests start there ([Traceability Matrix](../project/traceability.md)).
- The core layer was sketched and run. The run layer and the review layer were designed and not sketched (risk R-31).
- The review of stage S3 attaches three conditions to the plan: a milestone that builds a crate of the run or review layer first reads its records against working code; every limit gets its number by measurement; the governed path is reviewed from outside before others rely on it ([Security and Reliability Review](../design/security-review.md#recommendation)).
- The experiment command runs the built-in gates that apply to the form of a candidate, for every candidate that it reports ([ADR-0024](0024-validation-gates.md)). The first command that writes a result therefore needs the gate `structure` and the validation record, even for a GA.

This record decides how the work is cut and ordered. Which milestones there are, what each delivers and how it is accepted is in the [Implementation Plan](../project/implementation-plan.md), which the owner authorizes with this record. The state of each milestone is in the roadmap, and nowhere in a record.

## Decision

### What a milestone is

A milestone is a state of the main branch that is whole: it builds, it is tested and documented, and it delivers something that a person can use or check by itself. It has acceptance criteria that are checked by commands with their output, one RFC, and a review by the architect.

### Rules of the cut

1. **The owner's order is the order of the phases.** The owner names three groups: a GA foundation; tree GP and symbolic regression; further representations and governance (GA-01, GP-02). The third is cut in two, and visualization follows it, so that there are five phases: the other representations; governed execution with review; visualization. Each phase ends in something that can be released as a whole. Review is built in the same phase as the jobs that it reviews: a release never brings jobs that no release of its line can review ([ADR-0034](0034-releases-and-distribution.md)).
2. **The whole path of an experiment first.** The first phase ends when a search is defined, run, validated, recorded, summarized and repeated from the command line, for the simplest kind of candidate. The second phase widens each of these stages for expressions. Governed execution and review are other paths, and are built after it, as the owner's order has them.
3. **Below before above.** The core before the run layer, the library before a command, admission before the runner. A milestone depends only on earlier ones.
4. **Nothing is built ahead.** A crate is created by the milestone that gives it its first content ([ADR-0002](0002-workspace-layout.md)), and a type likewise. The plan lists what each milestone leaves out.
5. **Safety work follows its own order, and starts at once** (PRN-15). "Does not break, does not hang" is part of the first milestone: seeds, limits, checked construction, fail-closed errors. "Does not pass bad solutions" starts with the first result and its gate. "Safe to operate" comes with jobs and records.
6. **A limit gets its number where it is introduced**, from a measurement against an allowance ([ADR-0022](0022-limits.md)). One class is proposed as an exception: the ceiling of a limit on an amount of work follows from the arithmetic ([ADR-0032](0032-measurement-and-allowances.md)).
7. **A milestone that builds a format, or the first code of a crate of the run or review layer, begins by reading its records against working code.** What the check finds changes the records through an ADR, before the milestone builds on them.
8. **Every representation has the same standing.** GA and each of the four GP forms get the same kinds of test, problems with known answers, and a sample of their own. Each can be run from the library, from the experiment command, and as a job. Symbolic regression is an application beside them (PRN-10): for each GP form, one problem with a known answer is not a regression, and has a fitness function that the test itself gives.
9. **One RFC for each milestone, and no milestone without acceptance criteria** (VER-05, VER-14).

### The phases

| Phase | Content |
|---|---|
| 1. GA foundation | The kernel on which reproducibility rests; the library; results, their validation and the experiment command |
| 2. Tree GP and symbolic regression | The expression language; trees and the search for formulas; fitting a data file from the command line |
| 3. More representations | The linear, the grammar and the graph form |
| 4. Governed execution and review | Policy, gates and admission; jobs and their records; review and handoff |
| 5. Visualization | Reports without a display; the interactive viewer |

The plan cuts each phase into milestones. The viewer waits for the owner's decision D-10, and is planned in detail then.

### The gate crate moves to the first phase

[ADR-0002](0002-workspace-layout.md), which is still proposed, left the order in which crates are created to this stage. The plan gives it. One crate comes earlier than the architecture first proposed: `gefe-gate` is created in the first phase, with the gate `structure` for GA candidates, because of rule 2.

### The first sets

The sources' catalog is not followed (X-22). The first sets are small, and each further item enters by an RFC when there is a reason for it.

| Requirement | Scheduled | Left in the backlog or deferred |
|---|---|---|
| GA-03 Standard genotypes | Real vectors, bit strings, integer vectors, permutations | Bounds of mixed kind in one genotype; finite alphabets |
| GA-06 Selection and survival | Tournament selection; the schemes generational with elites, parents plus offspring, and offspring only | Roulette wheel and rank selection; age; crowding; pressure on size |
| GP-09 Tree operators | Grow, full and ramp; subtree crossover; subtree, point, hoist and constant mutation | — |
| EVL-08 Common metrics | The four metrics of the design, with the mean squared error as the training error | Another training error; fitness functions for other kinds of problem |
| VER-17 Standard problems | For GA: problems with a known optimum over each of the four genotypes | The sets for several objectives, which wait for an engine that selects by dominance (GA-09) |
| SR-09 Benchmark sets | For symbolic regression: a fixed set of formulas, with data generated from a seed ([ADR-0032](0032-measurement-and-allowances.md)) | Boolean synthesis and classification; any data set from a third party |
| VIS-03 Views | The seven views, as a report file that needs no display | The same views in an interactive viewer |
| VIS-04 Comparison and summaries | Candidates side by side and a summary of validation: in the summary of a result, in the review sheet and in the report | The same in an interactive viewer |
| CLI-09 All algorithms from the command line | A sample for each GA genotype and for each GP form, and a fit with each GP form. Options for the seed, the population, the limits on generations, evaluations and time, the threads, the result file and the form of the output | A choice of operators, and levels of verbosity beyond progress on or off. The command is for trying, and the Rust API offers every operator |
| CLI-12 Distribution | The repository at a tag. The package registry, on an authorization of its own ([ADR-0034](0034-releases-and-distribution.md)) | Prebuilt programs and container images |

GA-03, GA-06, VER-17 and SR-09 were backlog rows whose first set this stage had to choose. Each now waits for the owner's decision on the plan (D-13): its objective is kept, and the content that is proposed is the narrower set above. What the sources list beyond that set stays out, until a decision brings it in. CLI-09 and CLI-12 are rows of the baseline, and the plan schedules a part of each: what is left out is put to the owner with the same decision. VIS-03 and VIS-04 are the owner's rows. The report delivers every view and comparison that they name, as a file. The viewer shows them again, for exploring. How a report is made is not designed yet (question Q-42).

### What this changes in earlier records

- [ADR-0011](0011-tree-gp.md) lists the tree operators without hoist mutation, and GP-09 names it. **Hoist mutation is added.** It puts a subtree in the place of a subtree that contains it, of the same sort. Its result is always a valid tree and never a larger one, so it needs no further try.
- [ADR-0013](0013-ga-genotypes-and-operators.md) lists Gaussian mutation for real vectors, and no mutation for integer vectors. The design page of the representations names more, and the plan schedules them: **uniform reset for real vectors, and uniform reset and step for integer vectors.** Uniform reset draws a gene afresh within its bounds. Step moves an integer gene to a neighboring value, and stays within its bounds. Both go through the space, as every operator of these genotypes does.

Everything else in the two records stands.

### No dates

The plan has an order and relative sizes, and no dates. No pace has been measured: there is no code, and the team has not worked on this code base. The first milestone gives a pace. The roadmap gets dates after it, if the owner wants them.

### Changing the cut

The order of work inside a milestone is the architect's. A criterion is dropped or weakened, a milestone is added or removed, or content moves from one phase to another, only by the owner's decision.

## Options considered

| Option | What it is | Assessment |
|---|---|---|
| A. Four milestones, one for each step of the outline | Each step is built and accepted as one | The first acceptance comes late, and the first step alone carries the largest share of the requirements. Nothing whole exists for a long time |
| B. Layer by layer | The whole core layer for every representation; then the whole run layer; then the commands | Formats, drivers and commands meet real candidates last. The owner's order by representation is lost |
| C. One representation at a time, each to the end | GA through to governed jobs and review; then the same for trees | Governed execution and review would be tried in code early, which risk R-31 speaks for. They would be built around GA candidates, for which one gate applies and no review exists, and built again for expressions. The owner's order puts governance third |
| A smaller first milestone | The workspace, CI, the math and the vocabulary first; the engine and the first genotypes after | The first acceptance would come earlier. Nothing would run a search at its end, and the traits of the core would be accepted before an engine and a genotype had used them. The first milestone is cut into units instead, each reviewed by itself, and its first units are these |
| Jobs in one release, and review in the next | Governed execution is released when jobs run, and review follows with a later phase | Feedback on jobs comes one release earlier. No job of that release could ever be reviewed: review computes again, and computing again stays within a version line ([ADR-0034](0034-releases-and-distribution.md)) |
| **D. The path of an experiment first, then wider, in the owner's order (chosen)** | Phases and rules as above | The path of an experiment runs at the end of the first phase, and each later milestone of that path widens something that exists. The cost: formats are used early and extended later, and governed execution and review are tried in code last |

## Consequences

- At the end of the first phase the whole path of an experiment has run on real output, for the candidates of a GA. Mistakes in formats, drivers and the command surface show there, where they are cheap.
- **Governed execution and review meet code last.** They are the layers without a prototype (risk R-31). Rule 7 is the answer: each of their milestones begins by reading its records against working code, and changes them through an ADR first. This is put to the owner with decision D-13 as the main drawback of the cut.
- The result format is used from the first phase and extended in the later ones. Formats are marked unstable before version 1.0, and a change of format is a minor release ([ADR-0034](0034-releases-and-distribution.md)).
- The experiment command exists before symbolic regression does. Its first users see GA samples only.
- Governed execution is not released before review exists. A user waits for the whole of the fourth phase to run a job with a release, and can then review it with the same release.
- Five phases mean five releases before the viewer, each with its review.
- Reports come one release after governed execution. What a report can show for a result or a job of an earlier version line is part of question Q-42: a view that evaluates a candidate may count as computing again, which stays within a line ([ADR-0034](0034-releases-and-distribution.md)).
- The first milestone is large: it carries the workspace, CI and the code policies besides four crates. Its RFC cuts it into units of work, each reviewed by itself.
- The traceability matrix names the milestone of each requirement, in place of the step of the outline.

## How it could be misread

- **A milestone is not a release.** A release closes a phase, on the owner's approval ([ADR-0034](0034-releases-and-distribution.md)).
- **"Large" is not a duration.** Sizes compare milestones with each other.
- **A row that is "kept" with a narrower content is not met in full.** The table of first sets says what is left out, and the note of each row repeats it.
- **"The whole path of an experiment" is not every layer.** Policy, jobs, records, review and handoff are not on that path, and are first run in the fourth phase.

## Open points

- The pace, and with it any date. After the first milestone.
- The detail of the viewer. After decision D-10 and question Q-40.
- The design of reports: question Q-42, answered by a record before the milestone that builds them.
