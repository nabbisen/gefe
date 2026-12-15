# ADR-0039: The reports come with the release that brings review

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Owner. Decided on 2026-12-15, as the architect recommended: the views of a result come in the release that brings review, and the reports are built before review
- **Requirements:** VIS-01, VIS-03, VIS-04, VIS-10
- **Related:** D-13; [ADR-0025](0025-review-model.md), [ADR-0031](0031-milestones.md), [ADR-0034](0034-releases-and-distribution.md), [ADR-0035](0035-rfcs-handoffs-and-reviews.md); [Implementation Plan](../project/implementation-plan.md)
- **Supersedes in part:** [ADR-0031](0031-milestones.md): the number of phases and the place of visualization in rule 1 of the cut; rule 3 of "What a phase is"; the table of phases with the paragraph under it; and what its consequences say about the number of releases and about the release of the reports

## Context

[ADR-0031](0031-milestones.md) cuts the work into eight phases. Review is built in the fifth, in one release with the jobs that it reviews. The seven views of a result, as a report file, are the seventh phase: two releases later, after isolated evaluation.

The owner's staged tasks (TASKS) name visualization and human review together, as one stage of work. On 2026-12-15 the architect read the plan against those tasks. This was the one point at which the plan is cut differently from them, and the architect put it to the owner with a recommendation.

What bears on it:

- **What a reviewer sees.** Under the cut as it was, a reviewer of the two version lines before the reports decides from the review sheet and the records of the gates: numbers and text. The views show what those do not show at a glance: the predictions of a candidate against the data, its residuals, and its behavior outside the range of the data. The owner's requirements say that visualization is part of verifying results (VIS-01).
- **What a verdict is.** An adoption is the last decision of a person before a rule leaves gefe in a bundle ([ADR-0025](0025-review-model.md)). A mistake there is the most costly one that a user of gefe can make.
- **What the reports need.** A report is made from a result file or from a verified job directory. It needs jobs, and nothing of review. So it can be built before review.
- **Version lines.** Three views evaluate a candidate. Whether that counts as computing again, which stays within a version line ([ADR-0034](0034-releases-and-distribution.md)), is open (question Q-42). If it does, then under the cut as it was no job of the two lines before the reports would ever get those views.
- **The rules of the cut do not decide it.** Rule 2 of "What a phase is" asks that a release is whole. Review can be used as it is described without the views, so the rule does not force them into one phase. And rule 3 allows three milestones in a phase, where this would make four. The question is one of judgment, and the plan is the owner's.

## Decision

1. **The reports are part of the fifth phase.** They are built after jobs and before review, and the release of that phase brings the views together with review. From the first release with governed jobs on, a reviewer has the views of a candidate at hand.

2. **There are seven phases.**

   | Phase | Content | What it first shows |
   |---|---|---|
   | 1. GA from Rust | The kernel on which reproducibility rests; the library with its drivers | The Rust API |
   | 2. Experiments from the command line | Results, their validation, and the experiment command | The result format, and a command |
   | 3. Tree GP and symbolic regression | The expression language; trees and the search for formulas; fitting a data file | The text form of an expression, and the reading of a data file |
   | 4. More GP representations | The linear, the grammar and the graph form | The format of a grammar |
   | 5. Governed execution and review | The policy, the further gates and admission; jobs and their records; the seven views of a result, as a file; review and handoff | The policy file and the job file; the job directory and its records; the report; the bundle |
   | 6. Isolated evaluation | Evaluation in a worker process, which can be ended | The boundary between two processes |
   | 7. Viewer | The interactive viewer | The interface |

   Against the first cut, which had five phases: its first phase is two, so that the first release comes after the second milestone; isolated evaluation is new; the reports moved from visualization into the phase of governed execution and review; and the viewer is a phase of its own.

3. **Rule 3 of "What a phase is" stands, with one exception.** A phase holds at most three milestones. The fifth phase holds four, by this decision. A further exception is a change of the cut, and so the owner's.

4. **The order inside the fifth phase** is: the policy with admission; jobs with their records; the reports; review and handoff. The reports come before review so that review is built, tested and documented with the views at hand. The guide for the reviewer leads through the report of a job beside the review sheet.

5. **Nothing else changes.** Every milestone keeps its content and its criteria. The milestone of the reports and the milestone of review each still begin by reading their records against working code. Isolated evaluation follows review, and the viewer comes last, as before. The plan numbers its milestones in the order of work, so three of them change their number, and the plan says which.

## Options considered

| Option | What it is | Assessment |
|---|---|---|
| A. As it was | Review in the fifth phase, the reports as the seventh | The earliest release of governed jobs, and no phase above three milestones. Two version lines in which a reviewer adopts a rule from numbers and text. If a view that evaluates a candidate counts as computing again, the jobs of those lines never get three of the views |
| **B. The reports in the fifth phase, before review (chosen)** | As decided above | A reviewer has the views from the first release with governed jobs. Every job has a release of its own line that makes every view. One release and one version line fewer. The cost: the release of the fifth phase waits for one more milestone, of medium size; the design of the reports is needed earlier; and the phase holds four milestones, three of them large |
| C. The reports as the sixth phase, isolated evaluation as the seventh | The two phases change places | No phase grows, and the views follow review by one release. One version line is still left in which a reviewer decides without them, and whose jobs may never get three of the views |
| D. The reports in the fifth phase, after review | The same release as under B | The release is the same. Review would be built and documented without the views, and the guide for the reviewer would be written twice |

## Consequences

- **Seven phases mean six releases before the viewer,** each with its review. The first cut had five, and the cut of [ADR-0031](0031-milestones.md) seven. There is one version line fewer than under that cut (risk R-36).
- **The fifth phase is the largest.** It holds four milestones, three of them large, and shows the most at once: two input formats, the job directory, the report, the records of a review and the bundle. Its release comes one milestone later than it did, and governed jobs reach users later by that much. No pace is known, so nothing is claimed about how long that is (risk R-35).
- **A reviewer is never without the views.** No release brings review without them.
- **Every job has a release of its own line that makes every view,** whatever question Q-42 decides about computing again. The point remains for a result file of an earlier line, which the experiment command wrote before any release had reports.
- **The design of the reports is needed earlier:** before the milestone that builds them, which is now in the fifth phase. That phase then needs two answers and not one: to question Q-43 for bundled problems in a job, and to question Q-42 for the reports.
- **The sentence of [ADR-0034](0034-releases-and-distribution.md) on the last phase** is read as [ADR-0031](0031-milestones.md) reads it: a release closes each phase. The viewer is the last phase and has its release. The reports have no release of their own any more.
- **[ADR-0031](0031-milestones.md) stands in everything else:** what a milestone is, the nine rules of the cut, but for the count of phases and the place of visualization in rule 1, the other four rules of a phase, the first sets, and who changes the cut.

## How it could be misread

- **A report is not a condition of a verdict.** The rules of adoption are those of [ADR-0025](0025-review-model.md), and the library enforces them as before. This record decides what a release brings, and adds no rule to review.
- **The report is not the viewer.** The report shows the views as a file. Exploring a result in an interface is the last phase.
- **The exception is not a new rule.** The limit is three milestones in a phase. Four is what this decision allows for the fifth phase, and for no other.

## Open points

- The design of the reports: question Q-42. With this decision it has one more point to answer: what a report shows of a candidate that a review added by an edit. Such a candidate is in the records of the review, and not in the job directory from which a report is made.
