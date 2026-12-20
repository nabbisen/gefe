# ADR-0032: Measurement, allowances and sample data

- **Status:** Accepted
- **Date:** 2026-12-15
- **Decision owner:** Owner. Decided on 2026-12-15, with decision D-13, as the record was put
- **Answers:** Q-35. Settles conflict X-37
- **Requirements:** QLT-01, QLT-02, QLT-03, TEL-08, CLI-02, CLI-04, CLI-05, SR-09, SAF-13
- **Related:** D-13; [ADR-0018](0018-dependencies-and-features.md), [ADR-0022](0022-limits.md), [ADR-0028](0028-testing-strategy.md), [ADR-0029](0029-code-policies.md), [ADR-0030](0030-supply-chain.md), [ADR-0031](0031-milestones.md), [ADR-0033](0033-ci-and-gates.md), [ADR-0034](0034-releases-and-distribution.md); [Implementation Plan](../project/implementation-plan.md)
- **Superseded in part by:** [ADR-0036](0036-platforms-and-rust-version.md): where a stress run is made and the stress allowance is held. This record has every allowance on the reference platform, and the owner's decision D-09 asks for three platforms that are supported alike. [ADR-0046](0046-what-starts-a-gate.md): when an allowance is measured in CI. It is with every push to the main branch, and no longer on a schedule
- **Supersedes in part:** [ADR-0022](0022-limits.md): how the ceiling of a limit on an amount of work gets its value. It follows from the arithmetic, and is not measured

## Context

Performance is one of the owner's priorities, and its targets are to be set in planning and checked at each release review (QLT-01). No source gives a number. The requirements already hold the rule that the plan has to apply: a claim about speed rests on a benchmark in the repository, and a target is set from a measured baseline (QLT-03).

Three earlier decisions wait for this one.

- [ADR-0022](0022-limits.md) fixes every limit and its mechanism, and no value. A default, a cap and a ceiling are set from a measurement against an allowance of time and memory, and this stage sets the allowances.
- Two requirements cannot be tested as they are written: a first result "within minutes" (CLI-02), and a first run of "seconds to tens of seconds" (CLI-05).
- [ADR-0018](0018-dependencies-and-features.md) left the benchmark crate that the sources name to this record.

The sources disagree on sample data (conflict X-37). SRC-A asks for samples that need no external data. SRC-C names published benchmark sets.

**Verified.** In the version in the local registry cache, 0.8.2, the benchmark crate `criterion` has fourteen direct dependencies that are not optional, one of them `serde` with its derive macro, and needs Rust 1.86. No measurement was taken in this stage. The measurements of stage S2 were taken on a machine under other load, and are indications ([Architecture](../design/architecture.md#evidence), checks 4, 6 to 8 and 10).

## Decision

### Allowances

An allowance is the time and the memory that a measurement of gefe itself may take: a kind of run with stated settings, on a stated machine, with the release build that CI makes. Limits and defaults are then chosen so that the run fits. **No run is ended by an allowance.** The allowances decide the defaults, the caps of the experiment command and the ceilings of sizes, and through them the largest settings that gefe accepts. The word budget is kept for the bound on the cost of one evaluation ([ADR-0022](0022-limits.md)).

| Allowance | Time | Memory | Applies to |
|---|---|---|---|
| Default | 10 seconds on one thread | 256 MiB | A run with default settings: every bundled sample, and a fit on the data file of the guide |
| Cap | 10 minutes | 1 GiB | A run of the experiment command with every option but the time at its cap. It ends as `completed`, and the cap on time is at most this allowance |
| First use | 5 minutes | — | Each first-use path, from a fresh copy of the repository to its first summary, the build included. A fresh copy is a new clone in which nothing was built and no package was cached |
| Stress | 30 minutes | 8 GiB | One stress run at the ceiling of one size |

1. **Defaults fit the default allowance.** The presets of the library and of the experiment command are chosen so that a run with them ends within it. This is the measurable form of CLI-05.
2. **Caps fit the cap allowance.** The experiment command is for trying. A run that needs more goes through the library, where the caller sets the bounds, or through a governed job, where a policy does ([ADR-0022](0022-limits.md)).
3. **What a ceiling is depends on what the limit bounds.** The two lists below decide the kind of a limit, and the table of limits in the reference documentation names it for each limit, with the run or the reason that set its ceiling. [ADR-0022](0022-limits.md) sorts limits in another way, by whether one can be absent: the cost of one evaluation and the tries of an operator are never absent there, and are amounts of work here.
   - **A limit on a size** bounds what is held or built at once: a population with its offspring, a tournament, a candidate, the threads, the history, a file, a document, a data table, the events of a review. Its ceiling is a value at which a stress run has ended within the stress allowance, in the milestone that introduces the limit. Nothing of this kind is supported that was never run.
   - **A limit on an amount of work** bounds how long something goes on: generations, evaluations, stagnation, the time, the tries of an operator, the cost of an evaluation, the cost of validation. Nobody runs the largest number of generations. Its ceiling is the largest value for which the arithmetic on it is exact: the range of the type that holds it, or a smaller stated value. It is tested where the setting is made: accepted at the value, and refused one beyond where a value beyond can be stated. The comparison that the limit rests on is tested with numbers near that value. Such a ceiling says that the arithmetic holds. It claims no run of that length.
   - **The largest estimate of memory that a policy may allow** is a limit on a size. Its stress run is a run whose estimate reaches it: through the library in the milestone that builds admission, and as a job in the milestone that first runs one. In both, the peak that the operating system reported stayed below the estimate.
4. **A stress run sets one limit to its ceiling, and every other setting to its default.** Where a limit is reached only when another setting is large, as the history is only with as many generations, that setting gets the least value that reaches it. For a limit of a search, the run is a search on a problem whose evaluation is cheap, for at least two generations after the first evaluation, so that every part of the engine has worked at that size. For a limit of a thing that is built and not searched, such as a program, a grammar or the events of a review, the run builds one of that size and puts it through every operation that takes one. For a limit of a reader, it reads one input of that size, and writes one where gefe writes the thing. Each ceiling is run by itself. A run at several ceilings together is not thereby supported: the table of limits says so, and a combination that someone needs is run before it is promised.
5. **The first-use path is a script** with the commands of the guide. The script runs with every change, to show that the commands work, and its time is measured against the allowance. This is the measurable form of CLI-02.
6. **The allowances bound gefe's own work, in gefe's own measurements.** A fitness function of the user's own takes the time it takes (D-08).
7. **A check of an allowance is a measurement, and not a test.** It depends on the speed of a machine, and for the first-use path on the network, which no test of gefe may ([ADR-0028](0028-testing-strategy.md)). It runs on a schedule and before a release, and is not a gate of a push ([ADR-0033](0033-ci-and-gates.md)). A run above its allowance is run once more. A run that is above it twice is a finding: the defaults or the caps are changed, or the owner changes the allowance.

### Where a measurement counts

| Kind | Machine | Read as |
|---|---|---|
| An allowance | The reference platform, on the machine of CI ([ADR-0033](0033-ci-and-gates.md)) | Within the allowance or above it. Everyone sees the same result. Memory is the peak that the operating system reports for the process |
| A baseline | A development machine, described with the record: processor, cores, operating system, compiler | A number that is compared only with numbers from the same machine |
| A target that is a ratio | A development machine, described with the record. Both sides of the ratio are measured in one run, one after the other | Met or missed. A ratio that misses is measured once more, and a target that misses twice is missed |

A measurement on a developer's machine is a heavy run. It follows the owner's rules for such runs: throttled, one at a time, and reported with its duration (CON-18).

### Benchmarks

1. **Benchmarks are programs in the repository**, in one package that is not published. It is a member of the workspace, and stands under its lints and its lists of forbidden methods. Its harness reads the monotonic clock in one place of its own, exempted by a reviewed line: the benchmark programs are tools around the code, and no result of gefe depends on them ([ADR-0029](0029-code-policies.md)). Their first results, and the results at each release, are recorded on a page of the documentation with the machine they were taken on.
2. **No benchmark crate is admitted.** The package has a small harness of its own: it runs a workload a fixed number of times after a warm-up, and reports the median and the spread, as a table for people and as a line of JSON for comparison. The workloads are whole operations that take milliseconds or more, such as a run, an evaluation over a table or the reading of a file. A simple harness measures those well enough.
3. **Each milestone adds the benchmarks of what it builds.** The [Implementation Plan](../project/implementation-plan.md#benchmarks) lists them by milestone. Their kinds:

| Kind | Measures |
|---|---|
| The kernel | The generator; the first math functions beside the platform's; the engine's own time for each individual and generation, at three sizes of population |
| The drivers | Parallel evaluation against evaluation in sequence, for evaluators of three stated costs; the pass that builds a generation report, as a share of the engine's own time |
| Results | Writing and reading a result; SHA-256; the first-use path |
| Expressions | Evaluation of expressions over a table: arithmetic alone and with functions, with and without the check of intermediate values; gefe's math functions beside the platform's; bringing a program to canonical form |
| Tree GP and symbolic regression | Making children, by size of tree; evaluations per second over whole runs; how many of thirty seeds recover each formula of the problem set |
| Fitting a file | Reading a data file; running the gates for one candidate |
| The other GP forms | The same as for trees, for the three other forms, side by side with trees |
| Policy and admission | Admission; the gates of a policy against the cost that admission computed |
| Jobs | A job beside the same search through the library |
| Review and handoff | Verifying a job directory and a bundle |

### From a measurement to a target

1. **A baseline for each benchmark.** Its first measurement is recorded. Where stage S2 measured the same thing, the two are compared, and a first result that is worse by more than half is examined before the milestone is accepted.
2. **No silent slowdown.** At a release review, each benchmark is run for the release and for the release before it, on one machine, one after the other. A slowdown above 10% is fixed, or is in the changelog with its reason.
3. **Overhead is published, not promised.** The time that the engine and the driver take for each individual and generation is measured (QLT-02). The guide says for which cost of an evaluation that time stays below 5% of a run.
4. **Observation.** The pass that builds a generation report is measured as a share of the engine's own time for a generation, at three sizes of population. This is the measurable form of TEL-08, which asks that the cost cannot be measured: a search that nobody observes still builds its report, and nothing else is done for an observer that does nothing. The share has a target, in the table below.
5. **No claim without a benchmark.** A sentence about speed in the documentation names the benchmark behind it (QLT-03).
6. **Quality of search is measured too.** How often a search recovers a known formula says more to a user than evaluations per second. The rates are published as they are, with no target, so that later improvements are decided on evidence (risk R-32).

### Targets that can be missed

An allowance and a tolerance alone would let a slow first implementation pass. Four targets are therefore stated before anything is built. Each is the architect's proposal.

| Target | Value | Rests on |
|---|---|---|
| A sample solves its problem | Each bundled sample states what counts as solved, and reaches it from its shown seed, with its presets. A test holds this with every change, and that the run fits the default allowance is measured | The requirement that a first run shows a result (CLI-05) |
| Math in software | At most 1.5 times the platform's functions, over a whole evaluation | Stage S2 measured 1.13 to 1.44 ([Architecture](../design/architecture.md#evidence)) |
| The check of intermediate values | At most 1.6 times the unchecked evaluation for arithmetic alone, and 1.1 times with function calls | Stage S2 measured 1.5 and 1.05 |
| Building a generation report | At most 5% of the engine's own time for a generation, at each of three sizes of population | The requirement that observing costs nothing that can be measured (TEL-08). Nothing was measured yet |

A target is checked in the milestone that first measures it, and at each release review. A milestone with a missed target is not accepted until the target is met, or the owner has changed it. At a release review, a missed target is a finding of the review: it is met before the release, or the owner changes it.

At the release review of each phase, the owner sets a target for each benchmark of that phase from its recorded baseline (QLT-01). Such a target is then checked like the four above.

### Sample data and problems

1. **gefe bundles no data from a third party.** Every sample, test problem and benchmark problem is defined by a formula, or generated from a seed, by code in the repository (CLI-04). A data file that the guide uses is of this kind: code in the repository generates it from a formula and a seed, and a test holds the file against its generator.
2. **A published problem enters as its definition, not as a file.** The problems that the sources name for symbolic regression are formulas, and data for them is generated (SR-09). Classification sets and sets for several objectives stay in the backlog.
3. **A name is earned.** A problem carries the name of a published benchmark only after its definition was compared with the publication, and the code cites the publication. Until then it has a name of gefe's own. A definition that was typed from memory is the kind of mistake that the rule on reference values exists for ([ADR-0028](0028-testing-strategy.md)).
4. **A data set from a third party** enters only by an ADR that states its license.
5. **The experiment command is not for production data.** Software cannot tell what a file contains. The cap on the size of a data file, and the words of the documentation, are what can be done (SAF-13).

### What this changes in an earlier record

[ADR-0022](0022-limits.md) says that the value of each default, cap and ceiling comes from a measurement against an allowance. **For the ceiling of a limit on an amount of work this record says otherwise:** it follows from the arithmetic, as rule 3 has it, and no measurement sets it. For defaults, for caps and for the ceilings of sizes, the earlier record stands. Until the owner has decided this record, the earlier one holds as it is.

## Options considered

How targets are set:

| Option | Assessment |
|---|---|
| Absolute numbers now, such as evaluations per second | There is nothing to derive them from. An invented number is either missed or meaningless |
| Relative rules only | A slow first implementation would pass every later comparison |
| **Allowances for what a user waits for, four targets that can be missed, and baselines with a tolerance for the rest (chosen)** | The allowances come from the requirements' own words. The targets can be missed. The baselines are held against the measurements that the design rested on, and the owner sets a target from each at the release of its phase |

The benchmark harness:

| Option | Assessment |
|---|---|
| `criterion` | Careful statistics, and widely used. It brings a tree of packages into every development build, a procedural macro among them, for a precision that workloads of milliseconds do not need |
| The harness of the compiler | Not available on stable Rust |
| **A harness of gefe's own, without dependencies (chosen)** | A few dozen lines. It is not suited to operations of a few nanoseconds, and the plan measures those inside loops |

Sample data:

| Option | Assessment |
|---|---|
| Bundle published data sets | Each needs a license check, and the files grow the repository (risk R-29) |
| **Formulas and seeds (chosen)** | No license question, nothing to download, and every sample is reproducible from the repository alone |

## Consequences

- The values of the defaults, caps and ceilings are not in this record. Each is set in the milestone that introduces its limit: from a measurement, or for the ceiling of a limit on an amount of work from the arithmetic. The RFC of the milestone names the measurement and a provisional value to build with, and its outcome records the value that was measured ([ADR-0022](0022-limits.md)).
- The 10 minutes of the cap allowance shape what the experiment command is: a tool for trying. Whoever wants a long search writes a few lines of Rust or a job. The guide has to say so where a user meets the cap.
- Allowances are checked on a shared machine of CI, whose speed varies. An allowance is therefore set with room, and a run near its allowance is a finding. Whether that machine has the memory and the time of the stress allowance was not verified.
- Each ceiling of a size costs up to one stress allowance in every scheduled run, and the number of such ceilings grows with the milestones. What the runs really take is recorded from the first of them, and the owner is told it with the cost of the hosted service ([ADR-0033](0033-ci-and-gates.md)).
- Baselines depend on one machine. A change of that machine starts a new series, and the record says so.
- The rate at which searches recover formulas will be public, also where it is low.

## How it could be misread

- **An allowance is not a speed, and not a limit of a run.** "Within 10 seconds" says how the defaults are chosen. It says nothing about a run with other settings, or with a fitness function of the user's own, and no run is ended by it.
- **"It bounds nothing that a user runs"**, as [ADR-0022](0022-limits.md) says of an allowance, is true of a run and not of a setting. No run is ended by an allowance. A setting above a cap or a ceiling is refused, and the allowances decided where the caps and the ceilings of sizes lie.
- **A cap is not a limit of gefe.** It is a limit of the experiment command. The library and governed jobs have ceilings, which are far higher. The message that refuses an option above its cap names the two other ways.
- **A baseline is not a promise for another machine.** Each published number stands beside the machine it was taken on.

## Open points

- The values of all defaults, caps and ceilings: in the milestones that introduce them.
- Whether the machine of the hosted service can run the stress runs within their allowance. Tried in the milestone that sets up CI; if not, they run on a machine of the project, and the record of each run says where.
- Whether a later milestone needs benchmarks of single operations in nanoseconds, and with them another harness. Decided when such a need is measured.
