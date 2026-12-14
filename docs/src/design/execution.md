# Execution

*Part of the [Architecture](architecture.md), stage S2. Status: proposed.*

This page describes the run layer: how a search is driven, observed and recorded, and through which entry points a person or a program reaches it. The crates are `gefe`, `gefe-artifact`, `gefe-gate`, `gefe-report`, `gefe-cli` and `gefe-job`.

The parts that concern trust, limits, policy, gates, records and review are designed in stage S3. This page says where they attach.

## Drivers

Decided in [ADR-0005](../adr/0005-engine-control.md) and [ADR-0015](../adr/0015-parallel-evaluation.md).

A driver is what calls `ask` and `tell` ([Core Model](core-model.md#the-search-protocol)). The core layer has the smallest one, `step`. The library `gefe` has the two that every entry point uses:

```rust
pub struct RunOptions {
    /// A limit on elapsed time, if any.
    pub time_limit: Option<Duration>,
    /// A handle through which the run can be stopped from outside, if any.
    pub stop: Option<Stop>,
    /// The history keeps the reports of the generations that are multiples of this.
    pub history_step: NonZeroU32,
}

/// Runs a search to a stop. Evaluates in sequence.
pub fn run<S, E, O>(
    search: &mut S,
    evaluator: &E,
    limits: &Limits,
    options: &RunOptions,
    observe: O,
) -> Result<Outcome, RunError>
where
    S: Search + ?Sized,
    E: Evaluate<S::Genotype> + ?Sized,
    O: FnMut(&GenerationReport);

/// The same, with each batch evaluated on several threads.
pub fn run_parallel<S, E, O>(
    search: &mut S,
    evaluator: &E,
    limits: &Limits,
    options: &RunOptions,
    threads: NonZeroUsize,
    observe: O,
) -> Result<Outcome, RunError>
where
    S: Search + ?Sized,
    S::Genotype: Sync,
    E: Evaluate<S::Genotype> + Sync + ?Sized,
    O: FnMut(&GenerationReport);
```

Only the parallel form asks that the evaluator and the genotypes can be shared between threads. The two forms give the same outcome.

### The loop

1. Before anything is evaluated, the driver compares the objectives of the evaluator with those of the search, and checks the limits against the search. A difference in the objectives, an evaluation limit below the size of the first batch, and a generation limit that would keep more reports than the history may hold are refused as configuration errors.
2. Before a batch: if a limit that the run counts holds, the run ends as `completed` with that reason. Otherwise, if a stop was requested, it ends as `stopped` with `cancelled`; otherwise, if the time limit has passed, as `stopped` with `time_limit`.
3. `ask` for the batch.
4. Evaluate the batch. In sequence: in order, and between two evaluations the driver looks at the stop request and the clock. On threads: each worker takes the next index from a shared counter and keeps its result with the index, and the driver then places every result by its index. Before taking an index, a worker looks at the stop request, at the clock, and at a flag of the driver's own.
5. If the batch was cut short, it is abandoned: the run ends as `stopped`, with the state of the last completed generation.
6. `tell` the evaluations. The report goes to the observer, and into the history if the history keeps it.

### What a driver guarantees

| Guarantee | By |
|---|---|
| The reports do not depend on the number of threads | Results are placed by index; nothing random and no shared sum in evaluation |
| The evaluation limit is never exceeded | The check before each batch counts the batch |
| A stop never leaves half a generation | An abandoned batch is never told |
| A time limit is overrun by at most the evaluations in progress | The check before each evaluation. What bounds one evaluation is the budget of built-in evaluation, and for a user's own code decision D-08 |
| A panic in an evaluator ends the run | In sequence, it passes through the driver. On threads, the worker that meets it raises the driver's flag, the other workers take no further work, all are joined, and the panic is passed on. The flag is not the caller's stop request, which the driver never sets |
| The history is bounded | The check of step 1 |

### The outcome

| Field | Meaning |
|---|---|
| `status` | `completed` or `stopped`. A run that a system fault ended returns an error, and has no outcome |
| `stop_reason` | One of the six identifiers |
| `generation` | The number of the last completed generation. Absent if the run was stopped before generation 0 was complete |
| `evaluations` | Evaluations in completed generations |
| `history` | The reports that were kept |

The history keeps the report of generation 0, of every generation whose number is a multiple of the history step, and of the last completed generation. The step is 1 unless it is set, and it is part of the definition of a run. The number of reports that a history may hold has a maximum, which is also the most that a result file may contain.

A stopped run is repeated exactly by running the same definition with the generation limit set to `generation`. A run that completed no generation has nothing to repeat.

The champion and the population are read from the search, which the caller still holds.

## Observation

Decided in [ADR-0016](../adr/0016-observation-and-telemetry.md).

| Need | Means |
|---|---|
| Follow a run | The observer of a driver receives the report of every generation |
| Inspect a run between generations | Drive the protocol directly; read the population and the champion |
| Keep statistics | The history in the outcome |
| Keep candidates that the population loses | A collector of the engine ([Core Model](core-model.md#the-standard-engine)) |
| Follow a run from another program | The progress file that the commands can write |
| Time | Measured by the driver: for the run and for each generation |

Libraries write nothing on their own. The commands write progress to standard error and results to standard output or to files.

## Artifacts

Decided in [ADR-0017](../adr/0017-artifacts-and-persistence.md).

### A result

```text
format, version
produced_by      library | experiment | job (with the digest of the policy)
definition       gefe version, generator, seed, problem, data digest, split,
                 representation, operators, engine settings, candidate limits,
                 history step
limits           generation, evaluation, stagnation, target, time
outcome          status, stop reason, last generation, evaluations, fault counts
history          the generation reports that were kept
candidates       the champion, or the front
validation       the gates that were run, and the record of each candidate
environment      target platform, threads, start time, durations
result_digest
```

Limits on a candidate, such as its maximum size, the maximum complexity and the budget of one evaluation, decide which candidates are valid. They belong to the definition. The limits of the run decide only how far it goes.

A part of a definition is either one that gefe ships, recorded by its identifier and its settings, or `custom`: code of the caller's own, recorded by the name the caller gave it. gefe cannot tell whether two custom parts of one name are the same code.

`produced_by` is what a file says about itself. It is not evidence: gefe signs nothing, and anyone can write a file. A result counts as the result of a job only inside a job directory that verifies (ADR-0026).

A candidate in a result:

| Field | Content |
|---|---|
| Identity | The digest of the canonical encoding of its form, without the names of inputs |
| Form | One of the forms below |
| Text | For an expression: its text form, for reading. The structured form is the one that counts, and a reader checks the text against it |
| Complexity | For an expression: that of its canonical form |
| Fitness | The values, by objective. For an expression they are those of its canonical form, so the complexity among them is the one above |
| Metrics | By set: training, validation, test |
| Provenance | The identifier, the generation of birth and the parents of the individual |

| Form | Content |
|---|---|
| `expression` | The instructions and the output of the canonical form, and the names of the inputs |
| `reals` | The values of a real vector |
| `integers` | The values of an integer vector |
| `bits` | The values of a bit string |
| `permutation` | The indices of a permutation |

A genotype type of the user's own has no form in the first design. Its run returns Rust values, and no result file is written for it ([Deferred Functionality](deferred.md)).

### Reading

A reader in `gefe-artifact` refuses a document when:

- it is larger than the limit for its format, nests deeper than the limit, or holds more items than the limit;
- it is not valid JSON, or repeats a key;
- its format name or version is not one the reader knows;
- it has a field, or an identifier in a closed list, that the format does not define;
- a required field is missing, or a value has the wrong type or is out of range;
- a digest, an identity or a text that it stores differs from the one that the reader computes from its content.

The error names the place in the document and the rule. It does not repeat the content.

### Writing

- A file is created under its final name by a call that fails if the name exists. It is written, and synchronized to the storage device.
- gefe never replaces a file. A file that was cut short is not valid in its format, and every reader refuses it.
- The two JSON Lines files of a job are appended to while the job runs, one whole line at a time. A last line that is cut short marks an interrupted job.
- A directory of artifacts is complete when its manifest exists. The manifest is written last, after every other file is synchronized, and nothing in the directory changes afterwards.

### The canonical encoding

Digests of content are taken over an encoding of values, not over text.

| Value | Encoded as |
|---|---|
| Unsigned integer | 8 bytes, low byte first |
| Signed integer | 8 bytes in two's complement, low byte first |
| Float | Its 64 bits, low byte first |
| Truth value | 1 byte |
| Text | Its length in bytes as an integer, then its UTF-8 bytes |
| Identifier of a closed list | As text |
| List | The number of items as an integer, then the items |
| Record | Its fields, in the order that the reference of the format gives |
| Optional value | 1 byte for present or absent, then the value if present |
| One of several forms | The identifier of the form, then the form |

The result digest covers the definition, the last generation, the evaluations and the fault counts of the outcome, the history and the candidates. It does not cover how the run was produced, the run's limits, the status, the stop reason, validation, or the environment.

In JSON, an integer of 64 bits is written as a string of decimal digits, so that no reader in another language rounds it. Smaller integers and floats are JSON numbers, and a float is written so that it reads back to the same bits.

### Rendering

`gefe-report` turns an artifact into text for people: the summary on the terminal, and static reports. Text that comes from a file or from a caller, such as a column name or a note, becomes text for people in this crate, which escapes it for each output.

The summary of a run, on one screen:

1. How the result was produced; status and stop reason.
2. Seed, last generation, evaluations; elapsed time and threads, set apart.
3. The limits in effect and the fault counts.
4. The candidates in rank order, with their metrics by set.
5. The outcome of the gates.
6. The result digest, as the value to compare for a repeated run.

## Entry points

Decided in [ADR-0019](../adr/0019-entry-points-and-jobs.md).

| | Rust API | Experiment command | Governed execution |
|---|---|---|---|
| Crate | `gefe` | `gefe-cli` | `gefe-job` |
| Command | — | `gefe` | `gefe-job` |
| Bounds set by | The caller | Caps compiled into the command | A policy file |
| Configured by | Rust values | Options | A job file |
| Seed | Required argument | Shown default, or given, or random on request | Required field |
| Result says | `library` | `experiment` | `job` |

### The experiment command

| Command | Does |
|---|---|
| Run a sample | Runs a bundled problem with presets. GA and each GP representation have samples |
| Fit | Symbolic regression on a data file: target column, feature columns, representation, limits, seed, threads, output |
| Show | Prints the summary of a result file. It refuses a file that says `job`: the result of a job is shown from its directory, by `gefe-job` |
| Repeat | Runs the definition of a result file again, to the same generation and without a time limit, and compares the result digests. It refuses a definition with a custom part: such a run is repeated by the program that made it |

The names of the commands and options are fixed with the first milestone that ships them.

### Exit status

One list for every command.

| Status | Meaning |
|---:|---|
| 0 | The command did what it was asked, and what it found is positive |
| 1 | A system fault, after the start |
| 2 | Refused before anything ran: the command line, a file, a setting, an invalid configuration. A job: `rejected` |
| 3 | The command ran to its end, and there is nothing to use |
| 4 | A comparison or a verification found a difference |

What 0, 3 and 4 mean for each command:

| Command | 0 | 3 | 4 |
|---|---|---|---|
| `gefe`: run a sample, fit | At least one valid candidate | No valid candidate | — |
| `gefe`: show | The summary was printed | — | — |
| `gefe`: repeat | The result digests are equal | The repeat was stopped before the generation of the original; nothing was compared | The result digests differ |
| `gefe-job`: run | At least one candidate passed every gate (ADR-0024) | No candidate passed every gate | — |
| `gefe-job`: preview | The request would be admitted | — | — |
| `gefe-job`: draft | The job file was written | — | — |
| `gefe-job`: cancel | The stop request is in place | — | — |
| `gefe-job`: status | The state was read and printed, whatever it is | — | — |
| `gefe-job`: verify | Every digest and every link matches | — | A mismatch |
| `gefe-job`: show | The directory verifies, and the summary was printed | — | A mismatch |
| `gefe-job`: compare | Both directories verify, and their result digests are equal | — | A mismatch, or different result digests |

Statuses 1 and 2 mean the same for every command. A preview of a request that would be rejected ends with status 2, as the run would.

## Jobs

Decided in [ADR-0019](../adr/0019-entry-points-and-jobs.md). Policy, admission, gates and records are designed in stage S3.

### States

```text
rejected
admitted -> running -> validating -> completed
                                  -> stopped
(any state after admitted)        -> failed
```

| State | Meaning |
|---|---|
| `rejected` | The request did not pass admission. Nothing ran. The reasons are recorded |
| `admitted` | The request is within the policy |
| `running` | The search is going |
| `validating` | The search has ended; the gates are running |
| `completed` | The search ended by a limit that it counts, and every candidate has its validation record |
| `stopped` | The job was ended from outside, by its time limit or by a stop request, during the search or during validation. What it had finished is recorded |
| `failed` | A system fault |

### The job directory

```text
request.json     the job file, as read
policy.json      the policy file, as read
records.jsonl    the events of the job, linked by digests
progress.jsonl   the generation reports that the history keeps, as they arise
result.json      the result
manifest.json    every file above with its file digest; written last
```

- The directory must not exist when the job starts. The runner creates it, and only the runner writes in it.
- A directory without a manifest belongs to a job that is running, or to one that was interrupted. The two are told apart by a lock that a running job holds (ADR-0026). An interrupted job is never continued.
- A stop is requested by creating a file beside the job directory, named as the directory with `.cancel` added. The runner looks whether that file exists, and never opens it: after each generation, between two evaluations, and between two candidates during validation. A job does not start while a request for its directory exists.
- Status is read from the records and the progress file. Reading changes nothing.

### Commands

| Command | Does |
|---|---|
| Run | Admission, search, validation, records, in one process |
| Preview | Admission only: says whether the request would be admitted, and if not, why. Nothing runs |
| Draft | Writes a job file from the definition of a result file |
| Cancel | Places the stop request for a job directory |
| Status | Reads the state and the progress of a job directory |
| Verify | Checks the manifest, the file digests and the links of the records |
| Show | Verifies a job directory, then prints the summary of its result |
| Compare | Verifies two job directories, then compares their result digests |

## Data input

Decided in [ADR-0020](../adr/0020-data-input.md).

| Route | Form | Identified by |
|---|---|---|
| Rust API | Named columns of `f64` in memory | The digest of the canonical encoding of the columns used, and their names |
| Commands | A CSV file, read by the strict reader of `gefe-artifact` | The file digest of the file, and the names of the columns used |

The reader accepts one small, specified dialect of CSV and refuses everything else with the line, the column and the rule. It reads regular files only, and counts what it reads against its limits on file size, lines, columns and field length, which are set with the limits of stage S3.

### Column names

A column that is used has a name that is an identifier: an ASCII letter, then ASCII letters, digits and underscores, up to a maximum length. The identifier of an operation, `true` and `false` are refused as names. The rule is the same for a file and for the Rust API.

The rule keeps a name from being read as part of a formula. A name cannot contain an operator, a space or a character that looks like another one, and it cannot be taken for a call or for a definition ([Representations and Evaluation](representations.md#text)).
