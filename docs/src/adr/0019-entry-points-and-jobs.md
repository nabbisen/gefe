# ADR-0019: Entry points and the job layer

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-21, Q-22. Settles conflicts X-15, X-25 and X-34
- **Requirements:** PRN-07, API-01, API-02, API-03, API-04, CLI-01, CLI-03, CLI-07, CLI-09, CLI-10, CLI-13, REP-05, ENG-16, JOB-01, JOB-02, JOB-07, SAF-09, INT-07
- **Related:** D-04, D-08; [ADR-0002](0002-workspace-layout.md), [ADR-0005](0005-engine-control.md), [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0021](0021-trust-boundaries.md), [ADR-0023](0023-policy.md), [ADR-0024](0024-validation-gates.md), [ADR-0026](0026-audit-integrity.md), [ADR-0034](0034-releases-and-distribution.md); [Execution](../design/execution.md#entry-points)
- **Superseded in part by:** [ADR-0023](0023-policy.md): the inputs of a job, and from when a job can fail. The inputs include the digest of the policy and the data files. That a policy is written by someone other than the requester is what the design is made for, and gefe cannot check it. A system fault ends a job as `failed` from the moment its directory exists. [ADR-0024](0024-validation-gates.md): what is validated after a stop. A stop request ends the whole job, and only a search that its time limit ended is validated on the result it has. [ADR-0026](0026-audit-integrity.md): the files of a job directory, the stop request, and three points of the commands. The directory also holds a lock file, and what a finished job holds depends on how it ended. One thread of the runner looks for the request at a fixed interval, a request takes effect at the read that sees it or not at all, and `cancel` places it only where a job is at work. `repeat` also refuses a result of another gefe version, a result that says `job`, and a definition above a cap of the command. `compare` compares two jobs of one gefe version. Exit status 2 covers every case in which a command did not do its work, also after it read and verified what it was given. [ADR-0029](0029-code-policies.md): what "reads no environment variable" covers. gefe's own code reads none, and the standard library reads one while a process ends for lack of memory

## Context

The owner asks for a thin Rust API and a quick-start command line that do not weaken production safety, and for casual experiments to be structurally separate from governed execution, with no switch that relaxes a guardrail.

SRC-A ends at separate binaries and separate configuration types; SRC-B has one command for everything (conflict X-15). SRC-A speaks of asynchronous job management and SRC-B of asynchronous timeouts (conflict X-25); the owner decided that no daemon and no listener is built until one is scheduled (D-04). SRC-A gives the quick-start a fixed seed in one place and a reported seed in another (conflict X-34).

## Decision

### Three entry points

| | Rust API | Experiment command | Governed execution |
|---|---|---|---|
| What | The library `gefe` | The command `gefe`, from the crate `gefe-cli` | The command and library `gefe-job` |
| For | Building a search into a program | Trying gefe, and fitting one's own data, in minutes | Runs whose results other people will rely on |
| Who sets the bounds | The caller, in code | The command: fixed caps | A policy, written by someone other than the requester |
| Configuration | Rust values | Options on the command line | A job file and a policy file |
| Seed | An argument of the call | A fixed default that is shown; or given; or `random` on request | A field of the job file, required |
| A request beyond a bound | Not applicable | Refused | Refused ([ADR-0023](0023-policy.md)) |
| Validation by gates | When the caller asks | Run and shown | Mandatory ([ADR-0024](0024-validation-gates.md)) |
| Records | None | None | Linked records ([ADR-0026](0026-audit-integrity.md)) |
| A result says | `library` | `experiment` | `job`, and the digest of the policy |

The three are separate crates ([ADR-0002](0002-workspace-layout.md)). They share no configuration type: an experiment's options have no field for a policy, and a job request has no field that loosens anything (SAF-09). No entry point reads an environment variable.

### The Rust API

The facade offers a builder for each kind of search, over the traits of the core layer, which stay available for those who need them (API-02).

```rust
use gefe::prelude::*;

let space = RealVector::new(10, -5.0..=5.0)?;
let sphere = minimize(|x: &Vec<f64>| x.iter().map(|v| v * v).sum::<f64>());

let result = Ga::new(space, sphere)
    .generations(200)
    .run(Seed(42))?;

match result.champion() {
    Some(best) => println!("{:?}", best.fitness()),
    None => println!("no valid candidate"),
}
```

1. **The seed is an argument of `run`.** It has no default: a program that loops over runs without setting a seed would otherwise repeat one run and take the copies for a sample.
2. **Every builder starts bounded.** The generation limit and every size limit have a default, and none can be removed (API-04).
3. **A result always carries** the seed, the stop reason, the number of the last completed generation, the evaluations and the fault counts. Its champion can be absent: a run that saw no valid candidate has none, and the type makes the caller say what happens then.
4. **Stepping** is the same builder with `start` in place of `run`: it returns the search, and the caller drives the protocol ([ADR-0005](0005-engine-control.md)).
5. **Stopping from outside** uses a handle that the caller creates and passes in. Requesting a stop twice is harmless (ENG-16).
6. **Threads** are asked for through a second method beside `run`, which takes their number. The plain `run` evaluates in sequence and asks nothing of the evaluator ([ADR-0015](0015-parallel-evaluation.md)).

The names above illustrate the shape. The final names are set in the RFC of the first milestone, with a review against the glossary.

### The experiment command

- **Few commands, no configuration file.** Run a bundled sample; fit a data file; show a result file; repeat a run from its result file and compare the result digests. `show` refuses a file that says it was produced by a job, and `repeat` refuses a result whose definition names code of the caller's own ([ADR-0017](0017-artifacts-and-persistence.md)).
- **Zero configuration for a first run** (CLI-03): every option has a preset, including the seed. The summary shows the seed and marks it as the default.
- **Caps.** Population, generations, evaluations, time, data size and candidate size each have a maximum that is compiled into the command. No option, file or variable raises one. A request beyond a cap is refused with the cap and with the way to go further: the Rust API, or a job.
- **GA from the command line** is reachable through the bundled problems. A fitness function of the user's own is code, and needs the Rust API (CLI-09).
- **Output.** The summary goes to standard output, progress to standard error. An option writes the result file; another prints the result as JSON in place of the summary.
- **Stopping.** A time limit is an option. While a run is going and the input is a terminal, pressing Enter stops it after the current evaluations and keeps the result so far, with the stop reason `cancelled`. Interrupting the process ends it without a result file: a result is written whole or not at all.

### Exit status

One list for every command.

| Status | Meaning |
|---:|---|
| 0 | The command did what it was asked, and what it found is positive |
| 1 | A system fault, after the start |
| 2 | Refused before anything ran: the command line, a file, a setting, an invalid configuration. For a job: `rejected` |
| 3 | The command ran to its end, and there is nothing to use |
| 4 | A comparison or a verification found a difference |

For a run of the experiment command, "positive" is at least one valid candidate. For a job it is more: at least one candidate that passed every gate ([ADR-0024](0024-validation-gates.md)). A job whose candidates all failed a gate ends with status 3, whatever its state. A repeat that was stopped before it reached the generation of the original has compared nothing, and ends with status 3 as well. The meaning for each command is in [Execution](../design/execution.md#exit-status).

### Governed execution

`gefe-job` runs one job in one process, synchronously. There is no queue, no daemon and no network (D-04).

- **Inputs**: a job file, a policy file, and a directory that does not exist yet. Both files are JSON, read by the bounded reader that reads every artifact.
- **Admission.** The request is checked against the policy before anything runs. An admitted job runs exactly what it asked for; a job that asks for more than the policy allows is refused ([ADR-0023](0023-policy.md)).
- **States** (JOB-01):

  ```text
  rejected
  admitted -> running -> validating -> completed
                                    -> stopped
  (any state after admitted)        -> failed
  ```

  `completed` and `stopped` follow the run statuses of [ADR-0005](0005-engine-control.md), and cover validation as well. A job whose search was stopped is validated on the result it has. A stop request that arrives during validation ends the job as `stopped`, and each candidate then has a whole validation record or none.
- **The job directory** holds the request and the policy as they were read, the records, the progress file, the result, and last the manifest. Only the runner writes in it. A directory without a manifest belongs to a running job or to an interrupted one, and a lock tells the two apart ([ADR-0026](0026-audit-integrity.md)). An interrupted job is never continued, and a new job gets a new directory (JOB-09).
- **Cancel** is a request file beside the job directory, named as the directory with `.cancel` added. The `cancel` command places it, and so can a supervising program or a person. The runner looks whether it exists, without opening it: after each generation, between two evaluations, and between two candidates during validation. Placing it twice is harmless (JOB-02), and a job does not start while a request for its directory exists.
- **Status** is read from the records and the progress file, by the `status` command. Reading changes nothing.
- **Time limit.** A job has one, for its search. Validation afterwards is bounded by construction ([ADR-0022](0022-limits.md)).
- **A panic** in the run is recorded as `failed`, where the process can still write ([ADR-0008](0008-faults-and-errors.md)).
- **Commands.** Run; preview, which is admission alone; draft a job file; cancel; status; verify; show; and compare two job directories by their result digests ([Execution](../design/execution.md#commands)). No command of `gefe-job` shares its name with the check on receipt, `gefe-check`.

### Promotion

A trial is promoted by writing a job file. The search section of a job file has the same fields as the definition part of a result, so `gefe-job` can draft a job file from a result file (API-03). The draft passes admission like any request. Nothing else is carried over: an experiment's result is not evidence in a job.

## Options considered

For the entry points:

1. **One command with modes (SRC-B, and SRC-A's early answers).** One thing to install. A mode is a switch, and the owner excludes switches that relax guardrails.
2. **Separate crates and binaries, separate types.** Chosen.

For the seed:

1. **A random seed when none is given.** Every run differs, as many expect. A run then depends on something the user did not choose, and has to be read from the output to be repeated.
2. **A fixed default everywhere.** Reproducible with no effort. In a library, silently identical runs corrupt statistics.
3. **Required in code and in jobs; a fixed, visible default in the experiment command.** Chosen.

For jobs:

1. **An asynchronous job manager.** Many jobs, progress queries, remote control. None of it is needed for a local command, and it would bring an asynchronous runtime.
2. **One synchronous job per process, with files as the interface.** Chosen. A later daemon is a crate that starts such jobs (D-04).

For stopping an experiment: catching the interrupt signal needs a crate with platform code, or `unsafe`. Reading a line from the terminal needs neither.

For the stop request of a job: a file inside the job directory would be a second writer in a directory that is evidence, and the runner would have to open what a stranger put there. A file beside the directory is looked at by its name alone.

For job and policy files: TOML is pleasant to write and allows comments. JSON is read by the reader that already exists, bounded and strict, and a note field carries explanations.

## Consequences

- The experiment command cannot run long or large searches. That is its scope, and the message of a refused request says where to go.
- A library user writes one more argument than strictly needed, the seed.
- Governed execution has no notion of several jobs. Whoever needs a queue uses the operating system's tools, or waits for the daemon.
- `gefe-job` trusts the files it is given no further than the reader and admission allow ([ADR-0021](0021-trust-boundaries.md)).

## How it could be misread

- **The experiment command as "the unsafe one".** Its limits are tighter than a job's, not looser. The documentation calls it bounded by scope, and never calls it a mode.
- **A job as "an experiment with a config file".** A job has a policy that the requester does not write, mandatory gates and records. The first page of its documentation shows the table above.
- **The default seed as random.** The summary prints "seed 1 (default)". Running twice gives the same result, and the guide says so in the first example.
- **Enter and interrupt.** One keeps the result, the other does not. The progress line says "Enter: stop and keep the result".
- **Exit status 0 as "a good model was found".** For an experiment it means that the run ended with a valid candidate. For a job it means that a candidate passed every gate that the policy sets. That is still not "good": the gates say what was checked, and a review decides on adoption ([ADR-0024](0024-validation-gates.md), [ADR-0025](0025-review-model.md)).

## Open points

- Trust in a user's evaluator, and whether a job can run in a child process, is the owner's decision D-08. The job runner is written so that it can.
- The values of the caps are set with the first milestone ([ADR-0022](0022-limits.md)).
