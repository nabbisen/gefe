# ADR-0031: How the work is cut into milestones

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Owner. Decided on 2026-12-15: the owner confirmed the cut into eight phases, as the record was put. The plan itself was authorized on the same day, with decision D-13
- **Answers:** Q-34. Settles conflict X-22
- **Requirements:** PRN-12, PRN-15, CON-13, CON-16, GA-01, GA-02, GA-03, GA-06, GP-02, GP-09, EVL-08, VIS-03, VIS-04, CLI-09, CLI-12, API-05, VER-04, VER-05, VER-14, VER-17, DOC-01, DOC-02, DOC-03
- **Related:** D-08, D-10, D-13; [ADR-0002](0002-workspace-layout.md), [ADR-0011](0011-tree-gp.md), [ADR-0013](0013-ga-genotypes-and-operators.md), [ADR-0022](0022-limits.md), [ADR-0024](0024-validation-gates.md), [ADR-0028](0028-testing-strategy.md), [ADR-0032](0032-measurement-and-allowances.md), [ADR-0034](0034-releases-and-distribution.md), [ADR-0035](0035-rfcs-handoffs-and-reviews.md), [ADR-0037](0037-evaluator-checks-and-isolation.md); [Implementation Plan](../project/implementation-plan.md)
- **Superseded in part by:** [ADR-0039](0039-reports-with-review.md): the reports are part of the fifth phase and are built before review, so there are seven phases and not eight; the fifth phase holds four milestones, as the one exception to rule 3 of "What a phase is"; and the reports have no release of their own
- **Supersedes in part:** [ADR-0011](0011-tree-gp.md): the list of tree mutations. Hoist mutation is added. [ADR-0013](0013-ga-genotypes-and-operators.md): the list of mutations. Uniform reset is added for real vectors, and uniform reset and step for integer vectors

## Context

The owner asks for an order: a working GA foundation first, then tree GP and symbolic regression, then the other representations and governance, with a thin Rust API and a quick-start command line that do not weaken production safety. The owner also asks for acceptance criteria for every milestone, for a first implementation that is not over-engineered, and for paths of expansion that stay clear. Every milestone has to be a whole, integrated state of the project (CON-13).

The sources disagree on breadth (conflict X-22). SRC-C lists a large catalog of algorithms and operators. The owner's order starts small.

Four facts from the earlier stages bear on the cut:

- The first step of the outline carries the largest share of the requirements, because seeds, limits and tests start there ([Traceability Matrix](../project/traceability.md)).
- The core layer was sketched and run. The run layer and the review layer were designed and not sketched (risk R-31).
- The review of stage S3 attaches three conditions to the plan: a milestone that builds a crate of the run or review layer first reads its records against working code; every limit gets its number by measurement; the governed path is reviewed from outside before others rely on it ([Security and Reliability Review](../design/security-review.md#recommendation)).
- The experiment command runs the built-in gates that apply to the form of a candidate, for every candidate that it reports ([ADR-0024](0024-validation-gates.md)). The first command that writes a result therefore needs the gate `structure` and the validation record, even for a GA.

This record decides how the work is cut and ordered. Which milestones there are, what each delivers and how it is accepted is in the [Implementation Plan](../project/implementation-plan.md), which the owner authorized with decision D-13. The state of each milestone is in the roadmap, and nowhere in a record.

## Decision

### What a milestone is

A milestone is a state of the main branch that is whole: it builds, it is tested and documented, and it delivers something that a person can use or check by itself. It has acceptance criteria that are checked by commands with their output, one RFC, and a review by the architect.

### Rules of the cut

1. **The owner's order is the order of the phases.** The owner names three groups: a GA foundation; tree GP and symbolic regression; further representations and governance (GA-01, GP-02). Visualization follows them. Each group is cut into phases by the rules of "What a phase is" below, and there are eight. Review is built in the same phase as the jobs that it reviews: a release never brings jobs that no release of its line can review ([ADR-0034](0034-releases-and-distribution.md)).
2. **The whole path of an experiment first.** The first two phases end when a search is defined, run, validated, recorded, summarized and repeated from the command line, for the simplest kind of candidate. The third phase widens each of these stages for expressions. Governed execution and review are other paths, and are built after it, as the owner's order has them.
3. **Below before above.** The core before the run layer, the library before a command, admission before the runner. A milestone depends only on earlier ones.
4. **Nothing is built ahead.** A crate is created by the milestone that gives it its first content ([ADR-0002](0002-workspace-layout.md)), and a type likewise. The plan lists what each milestone leaves out.
5. **Safety work follows its own order, and starts at once** (PRN-15). "Does not break, does not hang" is part of the first milestone: seeds, limits, checked construction, fail-closed errors. "Does not pass bad solutions" starts with the first result and its gate. "Safe to operate" comes with jobs and records.
6. **A limit gets its number where it is introduced**, from a measurement against an allowance ([ADR-0022](0022-limits.md)). One class is an exception: the ceiling of a limit on an amount of work follows from the arithmetic ([ADR-0032](0032-measurement-and-allowances.md)).
7. **A milestone that builds a format, or the first code of a crate of the run or review layer, begins by reading its records against working code.** What the check finds changes the records through an ADR, before the milestone builds on them.
8. **Every representation has the same standing.** GA and each of the four GP forms get the same kinds of test, problems with known answers, and a sample of their own. Each can be run from the library, from the experiment command, and as a job. Symbolic regression is an application beside them (PRN-10): for each GP form, one problem with a known answer is not a regression, and has a fitness function that the test itself gives.
9. **One RFC for each milestone, and no milestone without acceptance criteria** (VER-05, VER-14).

### What a phase is

A phase is the work up to one release. The first cut had five phases, each defined by its title. The owner suggested to break the plan down "a little more", and to define the phases more specifically. These are the rules:

1. **A phase is cut so that what is costly to change gets its first users early:** an API, a file format, a command, a boundary between processes. What a phase shows of that kind is released before a later phase builds on it.
2. **A phase ends in a release** ([ADR-0034](0034-releases-and-distribution.md)), and what is released is whole: nothing in it needs a later phase in order to be used as it is described. Where two things are of no use without each other, they are one phase.
3. **A phase holds at most three milestones.**
4. **Every phase is defined by the same seven points:** its purpose; what it first shows; what it needs before it starts, which are decisions of the owner and answers to open questions; its milestones; what a user can do at its end; its release; and what it leaves out. The [Implementation Plan](../project/implementation-plan.md#the-phases) has them for each phase.
5. **A phase ends with a review of the plan.** The owner approves the release or does not, and decides what the next phase needs.

### The phases

| Phase | Content | What it first shows |
|---|---|---|
| 1. GA from Rust | The kernel on which reproducibility rests; the library with its drivers | The Rust API |
| 2. Experiments from the command line | Results, their validation, and the experiment command | The result format, and a command |
| 3. Tree GP and symbolic regression | The expression language; trees and the search for formulas; fitting a data file | The text form of an expression, and the reading of a data file |
| 4. More GP representations | The linear, the grammar and the graph form | The format of a grammar |
| 5. Governed execution and review | The policy, the further gates and admission; jobs and their records; review and handoff | The policy file and the job file; the job directory and its records; the bundle |
| 6. Isolated evaluation | Evaluation in a worker process, which can be ended | The boundary between two processes |
| 7. Reports | The seven views of a result, as a file | The report |
| 8. Viewer | The interactive viewer | The interface |

What changed against the first cut: its first phase is two, so that the first release comes after the second milestone; visualization is two phases, one for each of its releases; and isolated evaluation is new. The other phases are as they were.

The plan cuts each phase into milestones. Two phases wait for something:

- **Isolated evaluation** is proposed with decision D-08 ([ADR-0037](0037-evaluator-checks-and-isolation.md)). It is part of the cut if the owner decides D-08 so. Its place is after governed execution, because its main use is a governed job on a problem of the user's own, if the design of isolation allows such a job.
- **The viewer** is planned in detail when its toolkit has been chosen by a trial (decision D-10).

The fifth phase is the one that shows most at once. Rule 2 keeps it together: a job is reviewed only by a release of the version line that ran it, and a policy is of no use before a job can run under it.

### The gate crate comes early

[ADR-0002](0002-workspace-layout.md) left the order in which crates are created to this stage. The plan gives it. One crate comes earlier than the architecture first proposed: `gefe-gate` is created in the second phase, with the gate `structure` for GA candidates, because of rule 2.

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

GA-03, GA-06, VER-17 and SR-09 were backlog rows whose first set this stage had to choose. The owner decided them with the plan (D-13): the objective of each is kept, and its content is the narrower set above. What the sources list beyond that set stays out, until a decision brings it in. CLI-09 and CLI-12 are rows of the baseline, and the plan schedules a part of each: what is left out was put to the owner with the same decision. VIS-03 and VIS-04 are the owner's rows. The report delivers every view and comparison that they name, as a file. The viewer shows them again, for exploring. How a report is made is not designed yet (question Q-42).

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
| Five phases | The first cut: a GA foundation; tree GP and symbolic regression; the other representations; governed execution and review; visualization | The fewest releases and version lines. The first release came only after the third milestone, the last phase had two releases, and a phase was defined by its title alone |
| Nine phases | As chosen, with the policy and admission as a phase of their own, released before jobs | The policy file and the job file would be released before jobs are built on them. Nobody can run a job under that release, so the formats would get readers and no use. It would ship a command for jobs that runs none, and add a version line |
| A release after every milestone | Thirteen phases | The smallest steps. Several milestones deliver nothing that a user can run as it is described: the expression language without a search, jobs without their review |
| **D. The path of an experiment first, then wider, in the owner's order, in eight phases (chosen)** | Phases and rules as above | The path of an experiment runs at the end of the second phase, and each later milestone of that path widens something that exists. The cost: formats are used early and extended later, governed execution and review are tried in code last, and there are more releases to review |

## Consequences

- At the end of the second phase the whole path of an experiment has run on real output, for the candidates of a GA. Mistakes in formats, drivers and the command surface show there, where they are cheap.
- **Governed execution and review meet code last.** They are the layers without a prototype (risk R-31). Rule 7 is the answer: each of their milestones begins by reading its records against working code, and changes them through an ADR first. It was put to the owner with decision D-13 as the main drawback of the cut, and the owner accepted the plan with it.
- The result format is used from the second phase and extended in the later ones. Formats are marked unstable before version 1.0, and a change of format is a minor release ([ADR-0034](0034-releases-and-distribution.md)).
- The experiment command exists before symbolic regression does. Its first users see GA samples only.
- Governed jobs are not released before review exists. A user waits for the end of the fifth phase to run a job with a release, and can then review it with the same release.
- Eight phases mean seven releases before the viewer, each with its review. The first cut had five. The first comes after two milestones, and the pace is known earlier. There are also more version lines, and computing again stays within one (risk R-36).
- [ADR-0034](0034-releases-and-distribution.md) says that the last phase has a second release, for the viewer. That describes the first cut. Its rule stands, a release closes each phase, and the two releases are the same under this cut: one after the reports and one after the viewer, each the release of a phase of its own.
- Reports come two releases after governed execution. What a report can show for a result or a job of an earlier version line is part of question Q-42: a view that evaluates a candidate may count as computing again, which stays within a line ([ADR-0034](0034-releases-and-distribution.md)).
- The first milestone is large: it carries the workspace, CI and the code policies besides four crates. Its RFC cuts it into units of work, each reviewed by itself.
- The traceability matrix names the milestone of each requirement, in place of the step of the outline.

## How it could be misread

- **A milestone is not a release.** A release closes a phase, on the owner's approval ([ADR-0034](0034-releases-and-distribution.md)).
- **"Large" is not a duration.** Sizes compare milestones with each other.
- **A row that is "kept" with a narrower content is not met in full.** The table of first sets says what is left out, and the note of each row repeats it.
- **"The whole path of an experiment" is not every layer.** Policy, jobs, records, review and handoff are not on that path, and are first run in the fifth phase.

## Open points

- The pace, and with it any date. After the first milestone.
- The detail of the viewer. After the trial of toolkits that decision D-10 asks for, and question Q-40.
- The design of reports: question Q-42, answered by a record before the milestone that builds them.
- The design of isolated evaluation: question Q-46 for what the formats have to leave room for, answered before the first result format is built, and question Q-45 for the mechanism, answered before the milestone that builds it.
