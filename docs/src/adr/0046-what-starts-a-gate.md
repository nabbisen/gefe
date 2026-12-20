# ADR-0046: A gate starts with an event that can change its result

- **Status:** Accepted
- **Date:** 2026-12-20
- **Decision owner:** Owner. Decided on 2026-12-20: the owner asked what a run by the calendar is for, and accepted the architect's proposal: no schedule; the long gates with every push to the main branch and by hand; the advisories by the calendar from the first release on; a record that changes ADR-0033. What this record says beyond that is the architect's, and the decision says which points those are
- **Requirements:** CON-18, VER-15
- **Supersedes in part:** [ADR-0033](0033-ci-and-gates.md): what starts the gates that are too long for every push, and with it the words "weekly", "on a schedule" and "scheduled" wherever that record has them; the weekly check of the advisories; the weekly trial of the latest stable compiler. [ADR-0028](0028-testing-strategy.md): the time "on a schedule", for the stress tests, fuzzing and the tests under the interpreter. [ADR-0032](0032-measurement-and-allowances.md): when an allowance is measured in CI, which that record puts on a schedule. [ADR-0034](0034-releases-and-distribution.md): the words "the scheduled ones" in the step of the candidate. [ADR-0036](0036-platforms-and-rust-version.md): the words "weekly schedule" for the stress tests. Everything else of these records stands
- **Related:** [ADR-0030](0030-supply-chain.md); [RFC 001](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md)

## Context

[ADR-0033](0033-ci-and-gates.md) put the gates of CI in two groups. The gates of the first group run with every push. The gates of the second take too long for that: the stress tests, the tests under the interpreter, the fuzz targets, the measurements against the allowances. The record gave the second group a weekly schedule, and put two more runs on that schedule: the check of the advisories, and the trial of the latest stable compiler. RFC 001 added the pass of the property tests with fresh seeds to the weekly run.

The owner asked what a run by the calendar is for. A check in CI is good in itself. But what starts a job has to follow from a stated purpose, and the design stated none for the week.

That is so. The week was an interval, chosen so that the long runs do not come with every push. It is no property of any gate. Gate by gate, this can change a result:

| Gate | What can change its result |
|---|---|
| The tests under the interpreter | A commit: the code, or a version in the file that names the versions |
| The stress tests; the measurements against the allowances | A commit, and the machine: a time is held against an allowance |
| The tests with fresh seeds; the fuzz targets | Nothing has to change: each run is one more sample. A commit brings new code to sample |
| The trial of the latest stable compiler | A commit, or a new release of the compiler |
| The check of the advisories | The database of advisories, without any commit |

The calendar is the right event for the last row alone: only there is somebody served by a look while nothing is pushed, and that is the user of a release.

- For the first row, a week without a commit repeats a result. For the second it repeats one, but for the noise of the machine.
- For the third, a run by the calendar is one more sample of code that every push samples anyway. Whoever wants a further sample starts the workflow by hand.
- For the fourth, a new compiler matters to whoever changes the code next, and that change is a push.
- For all of them, a week with ten commits gets one run, and its failure names none of the ten.

**Verified.** No workflow of gefe has run by the calendar, and no workflow file in the history of the repository holds a schedule. The workflow of the long gates was written without one, and was started by hand alone until this record (RFC 001). The hosted service runs standard machines for a public repository without a charge and without a limit of minutes, as it documented on 2026-12-15 (RFC 001).

**Not verified.** How long the stress runs take on the service: their program does not exist yet. How many jobs the service runs at a time for the repository, and how long a push to the main branch waits for a macOS machine once the long gates ask for machines too: a push waited between 12 and 22 minutes for one on 2026-12-16, with the gates of a push alone. Whether the service switches a schedule off in a repository without activity.

## Decision

**No gate starts by the calendar alone. A job starts with an event that can change its result, and each workflow says in its first lines what starts it and why.**

1. **The long gates start with every push to the main branch, and when started by hand.** They are the gates that [ADR-0033](0033-ci-and-gates.md) put on the weekly schedule, but for the advisories, and the pass that RFC 001 added to them: the stress tests, among them the stress runs at the ceilings, on each supported platform; the tests with fresh seeds, on each supported platform; the tests under the interpreter; the fuzz targets, 10 minutes each; the measurements against the allowances, on the reference platform; the trial of the latest stable compiler. One workflow holds them. It is named for what it holds, the long gates, and not for an interval. A start by hand is for the newest commit of a branch that is not the main branch, such as a unit under review.
2. **"Scheduled" reads "long".** Where an accepted record says of a gate that it runs weekly or on a schedule, or calls it scheduled, it means a long gate of this record. [ADR-0028](0028-testing-strategy.md) names two things in the same row that are no long gates: mutation testing, which the last paragraph of this decision names, and the checks of advisories and licenses, which point 3 names. What the records say of a scheduled gate stands for a long gate:
   - It does not block a push. Nobody waits for its hours before the next push.
   - It blocks a release. The candidate of a release is a commit on which every gate has passed, the long ones included ([ADR-0034](0034-releases-and-distribution.md)). That is now the run of the long gates on the commit of the candidate itself, and no longer the last run of a week.
   - Its failure is a defect, is recorded as one, and becomes a regression test before it is fixed. The architect reads the result of every run of the long gates on the main branch.
   - The trial of the latest stable compiler stays a notice.
3. **The advisories are checked with every push, as before, and by the calendar only from the first release on.** A new advisory can come without a commit. That matters where somebody uses a tree that no push touches any more: a released version. Before the first release there is none, and the check with every push reads the only tree that anyone builds. From the first release on, one workflow runs by the calendar. It is named for its purpose, and it checks the dependencies of each supported release against the advisories. The licenses, the sources and the bans, which the same tool checks, change with a commit alone, and stay with every push. Its period, what exactly it reads, and how a finding reaches those who act on it are designed with the RFC of the milestone that cuts the first release ([ADR-0030](0030-supply-chain.md), [ADR-0034](0034-releases-and-distribution.md)). It is the one run by the calendar that the design has.
4. **The trial of the latest stable compiler runs with the long gates.** A new release of the compiler is an event outside the repository, and no event of the service tells of it. The notice is for whoever changes the code next, and that change is a push: the first push to the main branch after a new compiler tries it. When the version of the gates is moved ([ADR-0033](0033-ci-and-gates.md), "Toolchains"), the gates of a push run with the new compiler by themselves, so a trial at that time alone would say nothing new.
5. **A push of several commits starts one run, on the last of them.** No run is ended for a newer one: each run that starts names its commit and comes to its end.
6. **No filter by the files that changed.** The long gates start for every push to the main branch, also for one that changes a document alone.

Points 1 to 3 are what the owner accepted, but for the trial of the compiler in the list of point 1. That trial and points 4 to 6 are the architect's, and the owner can overrule each. On point 4, the proposal that the owner saw named two times for the trial: when the version of the gates is moved, and a release candidate. The point says why the trial runs with the long gates.

Mutation testing and the benchmarks are not touched. They run on a developer's machine, at the end of a milestone and before a release ([ADR-0033](0033-ci-and-gates.md)).

## Options considered

| Option | Assessment |
|---|---|
| A weekly schedule ([ADR-0033](0033-ci-and-gates.md)) | The least machine time that needs nobody to remember. But the week is no property of a gate. A fault is found up to a week late, in a run that names none of the week's commits. A run repeats where nothing changed. And whether the service switches a schedule off in a quiet repository was not verified: a schedule that does not run fails nothing |
| By hand only, at the end of a unit and before a release | The least machine time of all. It rests on somebody remembering, and a run that was forgotten is found at the release |
| With every push to every branch | Every commit of a unit under work would run for hours on three platforms, most of them commits that the next one replaces, and the result would come after the work has moved on |
| With every push to the main branch, where files changed that a gate reads | Exact in principle: a change to a document cannot change a test. But a filter that is wrong leaves a run out, and a run that did not start fails nothing. The list of paths would be one more thing to keep true, to save machine time that costs nothing today |
| **With every push to the main branch, and by hand (chosen)** | A result for every state of the main branch that a push made. The event is one that everybody knows, and nobody has to remember it. The cost is machine time, and a longer wait for machines |

## Consequences

- A fault that a commit brings, and that the stress tests or the tests under the interpreter find, is found on the push that brought it to the main branch, some hours after it, and no longer up to a week later. Where a push held several commits, it is one of those. For the other long gates a run that failed does not name its commit as the cause: see "How it could be misread".
- The candidate of a release no longer waits for a round of a schedule. Its commit has a run of its own.
- The release commit, which changes the version ([ADR-0034](0034-releases-and-distribution.md)), is a push to the main branch and starts a run of the long gates like every other. The steps of that record wait for the gates of a push before the tag, and not for this run. This record does not change them: the run is read like every other, and whether the tag should wait for it is an open point below.
- Every push to the main branch asks for the machines of the long gates on three platforms, beside those of the gates of a push. Machines for macOS are scarce on the service. If the wait holds the gates of a push back, or the service starts to charge, this record is looked at again (risk R-37).
- Nothing runs while nothing is pushed. Before the first release, an advisory that comes in such a time is seen with the next push.
- The consequence of [ADR-0033](0033-ci-and-gates.md) that a scheduled gate finds a defect up to a week late, and that a release waits for one full round, no longer holds.
- The check of the workflows knows one filter of an event: the main branch, for a push. A schedule is no event of its list until the workflow of point 3 is designed.

## How it could be misread

- **"Long" is not "optional".** A long gate blocks a release, as a scheduled gate did.
- **Two workflows report on one commit of the main branch.** That the gates of a push passed there does not say that the long gates did. A commit claims only what was checked on it ([ADR-0033](0033-ci-and-gates.md)).
- **A run of the long gates that failed does not say that its commit brought the fault.** The pass with fresh seeds and the fuzz targets draw new cases in every run, the trial of the compiler can meet a new compiler, and a time can miss its allowance on a slow machine. Each can fail on a commit that changed nothing it reads. Where new cases found it, the fault is real all the same: it was there before.
- **No schedule does not mean that advisories are left alone.** They are checked with every push, and by the calendar from the first release on.

## Open points

- The workflow of point 3: designed with the RFC of the milestone that cuts the first release. One question of that design is known now: a run by the calendar is for a repository in which nothing is pushed, and that may be the very state in which the service stops a schedule. What keeps the run going, or what shows that it stopped, is part of the design.
- Whether the tag of a release waits for the run of the long gates on the release commit: decided with the same RFC, by the owner, whose record [ADR-0034](0034-releases-and-distribution.md) is.
- What the long gates take on the service, the stress runs above all: recorded from their first runs, and told to the owner with the cost of the service ([ADR-0032](0032-measurement-and-allowances.md)).
