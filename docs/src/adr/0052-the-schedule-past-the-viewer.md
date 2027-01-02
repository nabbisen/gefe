# ADR-0052: The schedule past the viewer, and version 1 by the owner's decision

- **Status:** Proposed
- **Date:** 2027-01-02
- **Decision owner:** Owner. The first paragraph of point 1 is the owner's word of 2027-01-02. Everything else is proposed by the architect, and waits for the owner
- **Requirements:** PRN-12, PRN-15, CON-08, CON-09, CON-13, VER-06, REP-09
- **Supersedes in part, once it is accepted:** [ADR-0031](0031-milestones.md): the cut does not end with the viewer; seven phases follow it as proposed, and each enters the plan by a decision of its own. Everything else of that record stands, and so does all of [ADR-0034](0034-releases-and-distribution.md)
- **Related:** D-04, D-09, D-11, D-13, D-14; [ADR-0033](0033-ci-and-gates.md), [ADR-0036](0036-platforms-and-rust-version.md), [ADR-0038](0038-residual-risk-ledger.md), [ADR-0039](0039-reports-with-review.md); [Implementation Plan](../project/implementation-plan.md), [Deferred Functionality](../design/deferred.md), [Requirements](../project/requirements.md), [Residual Risks](../project/residual-risks.md), [Charter](../project/charter.md)

## Context

The plan that the owner authorized ends with the viewer: seven phases, six releases with a number, and one that the plan calls "later". Of what follows it says one sentence: when the milestones of the plan are done, the architect reports that, and owner and architect plan the next stretch together.

On 2027-01-02 the owner asked for more:

- a more detailed schedule, which also considers release 0.10.0 and the releases after it;
- structures and designs that are fit for long-term development and operation;
- and the owner said of the first number of a version: the step from version 0 to version 1 is not determined mechanically. It requires the owner's clear confirmation and decision.

**Verified,** by reading the plan, the charter, the requirements, the ledger of residual risks and the page of deferred functionality as the main branch has them:

- **The charter is wider than the plan.** Its mission names several evolutionary strategies, and its scope names integrations with other systems. The thirteen milestones build one engine and no listener. Sixteen rows of the requirements have the status Backlog, and the page of deferred functionality lists more than fifty items, each with what keeps it possible. None of them has a place in an order.
- **Six things are due before a version 1.0, or with it, by records that stand.** They are listed under point 1. Five of them name that version as their latest point, and a version without a place in a schedule is no latest point in time. For two of the five this record proposes something: the review from outside (decision D-14), and a second decision on a job that is interrupted (entry 8 of the ledger). The other three stay bound to the decision on version 1 alone: the ledger has one of them looked at with every release, phase 8 of the stretch takes up the second, and the third is a decision about that version itself.
- **The rules of a version line were decided for seven releases.** Only the latest line gets fixes, and a review or a bundle is read only by a release of its own line ([ADR-0034](0034-releases-and-distribution.md)). Every phase adds a line.
- **The numbers of the releases are the lowest that can come.** A release that has to change a result between two phases takes the next number, and the later ones move up.
- **One pace is measured, and it gives no duration.** The first milestone took fifteen days from the owner's word to its last change on the main branch. The roadmap says of it that one milestone is one point, and that a date derived from it has little basis. The plan says that sizes are not durations.

**Not verified.** Nothing of the stretch below is designed. Each of its items is a row of the requirements or of the page of deferred functionality, and what is known of it is what those pages say. No size was estimated for any of it.

## Decision

### 1. Version 1

**The owner's word of 2027-01-02:** the step from version 0 to version 1 is not determined mechanically. It requires the owner's clear confirmation and decision.

**After 0.9.0 comes 0.10.0,** then 0.11.0, and so on: the owner's request names that release, and the rules of a version that stand say the same. A minor release changes the second number, which has no ceiling ([ADR-0034](0034-releases-and-distribution.md)). Reaching a number means nothing for the first.

The rest of this point is the architect's proposal of what goes with that word.

- **No schedule holds version 1.** No roadmap, plan, RFC, handoff or changelog names a release as version 1, or as the one before it. The architect may recommend it, as for any decision that is reserved to the owner ([ADR-0034](0034-releases-and-distribution.md)): in a request of its own, and never as a row of a schedule.
- **The decision is on record,** in a record with the owner as its decision owner.
- **What the records make due before a version 1, or with it, stays due.** The owner's word says that nothing makes the step by itself. It does not take away what has to be settled first. The six are below. That all of them are settled makes no release a version 1: each is necessary by its record, and no number of them is sufficient.

| Due | When, by the record | Where |
|---|---|---|
| The review from outside of the governed path has taken place, and its findings are answered | Before a release that the owner names, and before version 1.0 at the latest | Decision D-14; entry 12 of the ledger |
| The owner decides again on a job that is lost when it is interrupted | At the release review that follows the first release with governed jobs, and before version 1.0 at the latest | Entry 8 of the ledger |
| Records that can be rewritten consistently are looked at again, with the question of signed records | Before version 1.0 | Entry 5 of the ledger |
| A check of API compatibility between releases is decided | Before version 1.0 | [ADR-0033](0033-ci-and-gates.md), [ADR-0034](0034-releases-and-distribution.md) |
| The owner decides which platforms and which version policy hold from version 1.0 on | Before that version | [ADR-0036](0036-platforms-and-rust-version.md) |
| What a version line is from version 1.0 on | With that version | [ADR-0034](0034-releases-and-distribution.md) |

Two sentences hold only for as long as the first number is 0: formats are unstable, and the three platforms are supported alike (decision D-09). Neither has an end that a schedule names.

The roadmap keeps this list, so that it is at hand when the owner looks at the question, and not collected then.

### 2. The schedule has three parts

| Part | What it holds | Who changes it |
|---|---|---|
| Authorized | The seven phases of the plan, with their milestones and criteria | The owner |
| Proposed | The stretch of point 3: seven more phases, each with its theme and what it needs. No milestone, no criterion and no size | The owner, by taking a phase into the plan |
| No place | What the requirements decline, and the non-goals | The owner, by reopening one |

The [roadmap](https://github.com/nabbisen/gefe/blob/main/ROADMAP.md) shows all three, and marks the second as proposed for as long as it is. A row of the second part schedules nothing, also in the sense of decision D-04: no daemon and no listener is built until the owner schedules one.

### 3. The stretch after the viewer

Seven phases, in the order that the architect recommends. Each is the work up to one release, as every phase is.

| Phase | Theme | What it brings | What it first shows | Needs before it starts |
|---|---|---|---|---|
| 8 | Version lines in use | A line that keeps getting fixes. A way to take a review or a bundle from the line that made it to a newer one, or the stated reason why there is none. A comparison of results across lines. What is promised to stay from one line to the next while the first number is 0, for each format and for the API, and when a reader of an old format number is retired. A check of API compatibility between releases. A schema of each format in a schema language | What gefe promises to someone who stays on an older line | The owner's decision on what a maintained line is, on what stays from line to line, and on which lines the policy for reporting vulnerabilities covers: the rules that it changes are the owner's |
| 9 | Runs that survive an interruption | A run and a job are saved at a generation and go on from there. A job that a signal ends is stopped in order where the platform allows it. Past runs are listed | The format of a saved state | A record on how a signal is handled within the code policies, or by a stated exception |
| 10 | Search by dominance | A second engine behind the search protocol, which selects by non-dominated sets, with problems of several objectives that have a known front | The protocol with two engines of gefe, and how a definition and a result name an engine | A record on how a definition and a result name an engine |
| 11 | Stronger formulas | Coefficients that are fitted, further measures of error, sorts of a user's own in trees, more of the graph form, a rewriting step that makes a derived candidate, more ways to read data, and data sets of third parties, each with its license | What a candidate is, where a part of it was fitted | The measured rates at which the first searches find a known formula, and a record on what a fitted candidate is in a result and in a review |
| 12 | Further search methods | Evolution strategies, differential evolution, hill climbing and exhaustive search, and a search of several islands. Further schemes of selection and survival. Adaptive rates and resets of a population, each only with a measurement that shows its gain | What a generation of the protocol is for a search that has no population of one size | A record on what a generation, a limit on work, the key of a stream and a saved state are for each such method |
| 13 | Observation | Measured memory, diversity, a bounded lineage, a ledger across jobs, live progress in the viewer, and backends for telemetry that write a file or send, and do not listen | The ledger, and the fields of telemetry | A record on which backends, on their dependencies, and on a backend that sends: the libraries are silent by decision, and it would be the first connection that gefe opens to another system. The owner's decision on entry 4 of the ledger, which a ledger across jobs reopens |
| 14 | Service interfaces | A daemon with a queue of jobs, and thin adapters over the job layer for HTTP and MCP. No client can relax a limit | A listener on a network | The owner's word that a daemon and a listener are built, which decision D-04 keeps for the owner. The answer to question Q-41, which has to say how access control stands beside the non-goal that gefe manages no identities. A threat model of the listener. The review from outside of point 5 |

Why this order. These are the architect's reasons, and the order is the owner's:

- **Phase 8 first,** because its subject does not wait for the stretch. From the first release with governed jobs on, people hold reviews and bundles of a line that gets no fixes once the next line exists. It is also the phase that a long row of 0.x releases needs most: what is promised to someone who does not take every release. **The architect recommends that the owner looks at it at the review of the first release with governed jobs, and decides there whether it comes before the phases that are still ahead.**
- **Phase 9 next,** because it is what ends a risk that the owner accepted for a time: a job that is interrupted is lost. It brings a format, and a format gets its first users early. Phase 14 builds on it: a daemon starts jobs again.
- **Phase 10 before phase 12,** because the search protocol has one engine until then. A second engine shows whether the protocol holds for an engine that it was not written beside, before the further methods rely on it. It also serves symbolic regression, whose candidates are a front of error against size.
- **Phase 11 between the two** is a judgement, and the weakest point of the order. It waits for evidence, which the third and the fourth release give. Symbolic regression is the application that most users meet first, and the charter asks that gefe does not become a tool for it alone. The owner may want phase 12 first.
- **Phase 13 before phase 14,** and without a listener of its own. A backend that answers requests from a network is a listener, and belongs to phase 14 with its needs.
- **Phase 14 last,** because a listener is the largest new surface for an attack, and the order of safety work puts "safe to operate from outside" last (PRN-15). By then a job goes on after a restart, an older line gets fixes, and what runs can be observed.

**The stretch is not everything.** Items of the backlog and of the page of deferred functionality that no phase above names stay there, without an order: among them the review and handoff of a candidate that is not an expression, signatures, further GA genotypes, a second expression where a rule does not apply, and a proof that a rule is defined on its whole domain. The end of the stretch is no statement that gefe is complete.

### 4. How a phase of the stretch enters the plan

- **By the owner's decision,** at the review of the plan that ends a phase, or at any other time. One phase or several. The order of point 3 is a recommendation, and the owner can take another.
- **With the decision, the phase gets what every phase has** by [ADR-0031](0031-milestones.md): its seven points, its milestones, at most three, each with acceptance criteria, and a check of its design against working code where it builds a format or the first code of a crate. The rows of the requirements that it builds get their milestone, and its items leave the page of deferred functionality.
- **Nothing of the stretch is designed ahead.** No crate, type or format is built for a phase that is not in the plan. The design keeps each item possible, and the page of deferred functionality says by what.

### 5. The review from outside gets a second bound, and entry 8 a named way to end

The bound "version 1.0 at the latest" stays for both, as point 1 has it. The first gets a second bound beside it, which a schedule can reach. The second gets no further bound: its review is told what would end it. Each is proposed, and each is the owner's to decide, because the sentence that it adds to is the owner's.

| What | Bound today | Added |
|---|---|---|
| The review from outside of the governed path (decision D-14; entry 12 of the ledger) | Before a release that the owner names, and before version 1.0 at the latest. Asked at every release review of a release with governed jobs | **And before the first release with a listener on a network,** if one is ever built. Whichever of the three comes first |
| A job that is interrupted is lost (entry 8 of the ledger) | The owner decides again at the release review that follows the first release with governed jobs, and before version 1.0 at the latest | **And phase 9 is named there as what would end the entry,** so that the owner decides on the two together |

Neither addition moves a bound to a later point, and neither takes one away.

### 6. Numbers, and time

- **A release is named by its phase first.** A number beside it is the lowest that can come.
- **For the viewer the lowest number is 0.7.0,** where the plan says "later". For the stretch the lowest numbers are 0.8.0 to 0.14.0, if every phase is taken, in the order of point 3, and no other release comes between. The roadmap states them as that, and not as expected releases.
- **The schedule states no dates, and derives no duration.** One milestone is measured. A first range of dates, for the first release, is put to the owner when the second milestone has ended, if the owner wants dates.

### 7. Routes of distribution are no phase

Programs that are built beforehand, container images and a hosted copy of the book are routes, and not content. Each comes by a record on how it is made and checked, and by an authorization of the owner's for that route, at whichever release the owner wants it ([ADR-0034](0034-releases-and-distribution.md)). The roadmap lists them beside the schedule.

## Options considered

**How far the schedule reaches.**

| Option | Outcome |
|---|---|
| As today: the plan ends with the viewer, and the next stretch is planned when it is reached | Nothing is stated that is not designed. Whoever reads the roadmap sees no place for a further search method or for an integration, which the charter names, and can read the release after the viewer as the last before version 1 |
| More releases from the same content: a release after every milestone | The numbers pass 0.10 without anything new. [ADR-0031](0031-milestones.md) looked at it and declined it: several milestones deliver nothing that a user can run as it is described, and a job would be released without its review |
| Every phase of the stretch in full now: milestones, criteria and sizes | It reads as the most detailed. The criteria would be written long before the code that they hold, against designs that do not exist, and the first measurement would overturn them. It is what the charter calls over-engineering at the start |
| **A stretch of named phases, proposed, each entering the plan by a decision (chosen)** | The order and the needs of each phase are on record, and a decision that a phase waits for is asked early. The cost: seven rows that are no commitment, and that have to be read as such |

**What bounds the review from outside.**

| Option | Outcome |
|---|---|
| Leave "version 1.0 at the latest" as the only latest point | Without a planned version 1 the review has no latest point in time, and each release with governed jobs says again that it has not taken place |
| Put an event of the schedule in its place | The review would no longer be due before a version 1, and the event may never come: whether a listener is built is open |
| A number: before release 0.10.0, say | A number moves whenever a release between two phases changes a result |
| **Keep the bound, and add the first release with a listener (chosen, proposed)** | Nothing that is due today is taken away. From that release on a request can reach a governed job from another machine, and the review is due before it. The owner can still name an earlier release |

**What the schedule says about time.**

| Option | Outcome |
|---|---|
| The sizes of the milestones ahead, multiplied by the time of the first | A figure that reads as a date. The first milestone was built in large part by the architect and the ones ahead are built by the development team; its reviews set its pace, and not its size; and the second milestone, of a smaller size, has more units than the first |
| **The measurements, and no figure derived from them (chosen)** | The roadmap says what was measured and why it gives no duration. Whether it gets dates stays the owner's question, at the end of the second milestone |

## Consequences

- **The roadmap gets a schedule** with the three parts of point 2, the steps that every phase goes through, what each release waits for, and the list of point 1.
- **The plan is unchanged.** Its seven phases, thirteen milestones and criteria stand. Its sentence on the next stretch is carried out by point 4.
- **No requirement changes its status by this record.**
- **Phase 8 touches rules that the owner decided:** that only the latest line gets fixes, and that a review and a bundle are read by a release of their own line. Nothing of them changes until the owner takes the phase into the plan and decides its record.
- **The question that decision D-04 left for later has a place where it is asked.** Whether a daemon and a listener are built decides whether phase 14 exists.
- **The order within the stretch will be wrong somewhere.** It is written before the first release, from pages and not from use. The review of the plan at the end of each phase is where it is corrected.

## How it could be misread

- **The stretch as a promise.** It is a recommended order of work that nobody has authorized. A row of it can be moved, changed or dropped by the owner without a cost, because nothing is built for it.
- **The last row as the release before version 1.** No release is. The owner may declare version 1 before the stretch ends, after it, or long after.
- **The list of point 1 as a checklist for version 1.** It says what has to be settled first. That all of it is settled decides nothing.
- **A lowest number as an expected one.** The number of a release is known when its candidate is named.
- **"Proposed" in the roadmap as "planned".** "Planned" is the word of the roadmap for a milestone that is authorized and not started.
- **A row of the schedule as "scheduled" in the sense of decision D-04.** A listener is scheduled when the owner says so.

## Open points

For the owner:

- Whether the stretch of point 3 is the right one, and in the right order: above all the place of phase 8, and the order of the phases 11 and 12.
- The two additions of point 5, and what goes with the owner's word in point 1.
- Whether the release of the viewer stays the seventh. None of the phases 8 to 12 needs the viewer, and the viewer waits for a trial of toolkits (decision D-10): the owner can put one of them before it.
- Whether the roadmap gets dates, and from when (point 6).
