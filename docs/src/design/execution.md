# Execution

*Part of the [Architecture](architecture.md), stage S2. Status: proposed.*

This page describes the run layer: how a search is driven, observed and recorded, and through which entry points a person or a program reaches it. The crates are `gefe`, `gefe-artifact`, `gefe-gate`, `gefe-report`, `gefe-cli` and `gefe-job`.

The parts that concern trust, limits, policy, gates, records and review were designed in stage S3, and are described as a whole in the [Safety Design](safety.md). This page says where they attach.

## Drivers

Decided in [ADR-0005](../adr/0005-engine-control.md) and [ADR-0015](../adr/0015-parallel-evaluation.md). The checks that the two drivers of the library make on an evaluator are decided in [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md), and what they need of a search and of an evaluator in [ADR-0047](../adr/0047-the-check-sample.md). The program design of the two drivers is [RFC 002](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md), the RFC of the milestone that builds them. Where this section is more exact than those records, it is so since that RFC was accepted.

A driver is what calls `ask` and `tell` ([Core Model](core-model.md#the-search-protocol)). The core layer has the smallest one, `step`. The library `gefe` has the two that every entry point uses:

```rust
#[derive(Debug, Clone)]
#[non_exhaustive]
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
    answers: &[StatedAnswer<S::Genotype>],
    observe: O,
) -> Result<Outcome, RunError<S::Genotype>>
where
    S: Search + ?Sized,
    S::Genotype: Clone + Debug,
    E: Evaluate<S::Genotype> + ?Sized,
    O: FnMut(&GenerationReport);

/// The same, with each batch evaluated on several threads.
pub fn run_parallel<S, E, O>(
    search: &mut S,
    evaluator: &E,
    limits: &Limits,
    options: &RunOptions,
    answers: &[StatedAnswer<S::Genotype>],
    threads: NonZeroUsize,
    observe: O,
) -> Result<Outcome, RunError<S::Genotype>>
where
    S: Search + ?Sized,
    S::Genotype: Clone + Debug + Sync,
    E: Evaluate<S::Genotype> + Sync + ?Sized,
    O: FnMut(&GenerationReport);
```

Only the parallel form asks that the evaluator and the genotypes can be shared between threads. The two forms give the same outcome, but for its times.

A caller can also give a run **stated answers**: what the evaluator has to return for a candidate that the caller names, exactly or within a tolerance that is stated with it, or which of two candidates has to be the better. They are an argument of their own, a slice of `StatedAnswer`, and no field of the options: the options know nothing of a genotype, so one value of them serves runs of different searches. Their number has a ceiling ([Table of Limits](../reference/limits.md)). A genotype is `Clone` and `Debug` because the error of a run holds the candidate that it is about, and prints it.

### The loop

1. Before anything is evaluated, the driver reads the seed that the search names, once, and refuses what it cannot run. In this order, and the first that holds is the error: a search that has already completed a generation; a floating-point environment that the check sees as changed, which is a system fault ([ADR-0029](../adr/0029-code-policies.md)); objectives of the evaluator that differ from those of the search, which is an error of the protocol, as `step` has it; a time limit of zero or above its ceiling; a number of threads above its ceiling; a generation limit that would keep more reports than the history may hold; more stated answers than their ceiling; a stated answer with another number of values than the evaluator has objectives; a first batch that is empty; and an evaluation limit below the size of the first batch. The environment is checked before the search is first asked, because asking for the first batch draws it. Each worker checks it again before its first evaluation, and so does the thread of the stated answers. A started search is refused because a driver could not hold the limits for it: a search does not give its last report. It is still the caller's, and `step` drives it on.
2. The stated answers are evaluated and compared, one after another. The driver that evaluates in sequence does it on the caller's thread. The driver that evaluates on threads starts one thread for them as it starts a worker of a batch, and joins it before the first batch is evaluated: it makes no call of `evaluate` on the caller's thread, so that an evaluator which depends on its thread is checked where the work is done. A candidate with a fault in front is evaluated like any other, and its answer is compared like any other. When one differs, the run does not start, and the error shows the candidate, what was stated and what came back. An answer differs also where the evaluator gives a fault for a candidate of it, and a pair where either of its candidates has one. A fitness with another number of values than the evaluator has objectives is an error of its own, since no `tell` sees these evaluations. The time limit holds over these evaluations as over any other: the driver looks at the stop request and the clock before each. A run that is stopped here ends as `stopped`, and has completed no generation.
3. Before a batch: if a limit that the run counts holds, or the search has no further generation, the run ends as `completed` with that reason. Otherwise, if a stop was requested, it ends as `stopped` with `cancelled`; otherwise, if the time limit has passed, as `stopped` with `time_limit`.
4. `ask` for the batch. After generation 0 the driver compares its size with the next batch that the last report announced, before anything of it is evaluated, and ends the run with an error where they differ: the evaluation limit was checked against the announced size, and a search with that defect would pass it. A batch that is empty where one is due is an error too. The driver tells such a search an empty list: where the search answers with a broken invariant, that is the error, and otherwise the error names the empty batch. The error that names the empty batch and the error for a batch of another size are the driver's own. Those of the protocol for the same defects speak of a call that the caller of a driver never made. A run never returns an outcome with the status `completed` and no generation.
5. Evaluate the batch. In sequence: the candidates of the sample of step 6 first, then those a second time, then the others in the order of the batch, and before each evaluation the driver looks at the stop request and the clock. So the driver that evaluates in sequence does not call the evaluator in the order of the batch either, and its documentation says so in its first lines, for an evaluator that prints or counts. On threads: the threads of a batch are started for that batch and joined before it is told, as many as were asked for, or as many as the batch has evaluations to make where that is fewer. The driver's own thread evaluates nothing. Each worker makes the evaluations of the sample that belong to it, then takes the next index from a shared counter, and keeps each result with its index; the driver then places every result by its index. Before each evaluation, a worker looks at the stop request, at the clock, and at a flag of the driver's own.
6. Evaluate a sample of the batch a second time, as part of the batch. The sample is taken among the candidates for which the evaluator is reached: a candidate that an evaluator in front answers alone, because its mapping has no phenotype for it or because it lies outside its space, is not taken, and the driver learns that from `fault_in_front` and not from an answer. In the first batch of a run the sample is the first such candidates in the order of the batch, up to a fixed, small number, which is 8 as a provisional value. In each later batch it is one: an index is drawn from the stream of the check sample for that generation, which is derived from the seed that the search names, and the candidate at that index is taken, or the next after it for which the evaluator is reached, the first of the batch following its last. A batch in which the evaluator is reached for no candidate has no second evaluation. The stop request and the clock are looked at before each candidate that this choice looks at. A candidate with a fault in front has to have that fault as its evaluation: another answer is a broken contract. With two or more threads the second evaluation runs on another thread than the first, and with one thread on the same. The driver chooses the sample before the workers start, and gives the two evaluations of a candidate to two workers by its place in the sample, so this does not depend on the scheduler. The stop request and the clock are looked at before it as before any evaluation. The whole answer is compared: every value bit for bit, or the same fault. A difference is a broken contract: the run ends with an error that shows the candidate and both answers, and that says how an evaluator which needs randomness derives it from the candidate. A panic in a check evaluation is a panic like any other. The fixed number is the same for every run of a version line, and the reference documentation states it.
7. When a batch does not end as usual, the driver decides after every worker is joined, and the first of these that holds is what the run returns: a panic of an evaluator, which is passed on; a thread that the system refused; a floating-point environment that a worker saw as changed; an answer that differs, also in a batch that was cut short, for every candidate that has both of its answers; and a batch that was cut short, which is abandoned: the run ends as `stopped`, with the state of the last completed generation. Nothing of an outcome depends on the scheduler.
8. `tell` the evaluations. The report goes to the observer, and into the history if the history keeps it.

The evaluations of steps 2 and 6 are **check evaluations**. They are not evaluations of the search: no report counts them, and they change nothing that the search computes. The driver counts them by themselves. The checks have no switch, and they make no difference between an evaluator of the caller's and one of gefe's own. `step`, the driver of the core layer, makes none: whoever drives a search by hand also checks by hand.

Four points of the two checks were open as question Q-47, and [ADR-0047](../adr/0047-the-check-sample.md) decides them. A driver comes by the seed of the run from the search, which names it: no driver takes a seed. The sample has a stream of its own, of the purpose `CheckSample` in the [Core Model](core-model.md#who-draws-from-which-stream). A driver tells a fault of a mapping from a fault of the evaluator by asking the evaluator that it was given for the fault in front of a candidate, and reads no kind of fault for it. And a run that completed no generation states zero check evaluations, whatever was evaluated before it was stopped. That record also lists what it leaves to the RFC of the drivers: the name of `fault_in_front`, whether a stated answer can name a candidate with a fault in front, where the choice of the sample is made and how a second evaluation is handed to another thread, whether a driver takes a search that has already completed a generation, and what a driver does with a first batch that is empty. [RFC 002](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md) decides each, and the steps above and the [Core Model](core-model.md#the-parts-of-a-search) have what it decided. And the record lists four points for the owner, where it touches ADR-0037 or a criterion of the plan, which the owner decided ([ADR-0048](../adr/0048-what-the-checks-do-not-find.md)).

### What a driver guarantees

| Guarantee | By |
|---|---|
| The reports do not depend on the number of threads | Results are placed by index; nothing random and no shared sum in evaluation |
| The evaluations of the search never exceed the evaluation limit | The check before each batch counts the batch. Check evaluations are not evaluations of the search. Their number is bounded before the run starts: the stated answers, the fixed number of the first batch, and one for each later generation |
| An evaluator that does not give a stated answer starts no run | Step 2 |
| An evaluator that answers differently for a candidate of the sample ends the run, and no outcome is produced | Step 6. The sample finds what it meets, and nothing else: the list of what the checks do not find is part of [ADR-0037](../adr/0037-evaluator-checks-and-isolation.md), with one line more from [ADR-0048](../adr/0048-what-the-checks-do-not-find.md) |
| The number of check evaluations that an outcome states does not depend on the number of threads or on timing | The sample is chosen from the seed, the generation and the batch, so the threads change nothing. The outcome counts the check evaluations of completed generations, as it counts the evaluations of the search, so a batch that was cut short changes nothing. Those of the stated answers are counted with the first generation that the run completes, so a run that completed none states zero ([ADR-0047](../adr/0047-the-check-sample.md)) |
| A stop never leaves half a generation | An abandoned batch is never told |
| The limits are held for the whole run, and a caller cannot forget a check of them | The loop makes the check of the first batch and the check after each report itself |
| A time limit is overrun by at most the evaluations in progress | The check before each evaluation, and before each candidate that the choice of the sample looks at. What bounds one evaluation is the budget of built-in evaluation. Nothing bounds one evaluation of a user's own code inside the process: that needs isolated evaluation, which is planned as a milestone of its own ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)) |
| A panic in an evaluator ends the run | In sequence, it passes through the driver. On threads, the worker that meets it catches it at that evaluation, so that the item is known, and raises the driver's flag; the other workers take no further work, every worker is joined by its handle, and the panic is passed on with what it carried. The flag is not the caller's stop request, which the driver never sets |
| The history is bounded | The check of step 1 |
| A thread that the system refuses is an error, and no environment variable reaches a run | Threads are started through the builder, with a stack size that gefe sets ([ADR-0022](../adr/0022-limits.md)) |
| A floating-point environment that the check sees as changed ends the run with a system fault, and no result is produced | The check of step 1, in the driver and in each worker. It is a help against a mistake, and no guarantee ([ADR-0029](../adr/0029-code-policies.md)) |

### The outcome

| Field | Meaning |
|---|---|
| `status` | `completed` or `stopped`. A run that a system fault ended returns an error, and has no outcome |
| `stop_reason` | One of the seven identifiers |
| `seed` | The seed that the search named when the run started, as the driver read it. For a search of gefe, which draws from the seed that it names, it is with the definition what repeats the run |
| `generation` | The number of the last completed generation. Absent if the run was stopped before generation 0 was complete |
| `evaluations` | Evaluations of the search in completed generations |
| `faults` | The fault counts of the same evaluations, by kind: the sum over every report, also where the history keeps fewer |
| `check_evaluations` | The check evaluations of the stated answers and of the completed generations. A check evaluation is a call of `evaluate`, on the evaluator that the driver was given, that is made for a check. Present also when it is zero. Like `evaluations`, it counts nothing of a batch that was abandoned, and it is zero for a run that completed no generation, also where stated answers were evaluated before the stop ([ADR-0047](../adr/0047-the-check-sample.md)) |
| `stated_answers` | The number of answers that the caller stated. Present also when it is zero |
| `history` | The reports that were kept, and beside each the elapsed time of the run when it was made |
| `elapsed` | The time from the start of the run to its end, by the driver's clock |

The history keeps the report of generation 0, of every generation whose number is a multiple of the history step, and of the last completed generation. The step is 1 unless it is set, and it is part of the definition of a run. The number of reports that a history may hold has a maximum, which is also the most that a result file may contain.

A stopped run is repeated exactly by running the same definition with the generation limit set to `generation`. A run that completed no generation has nothing to repeat.

The times are no part of what two runs are compared by: two runs of one definition agree in everything but the times. They are kept beside the reports and never in one, and an outcome has no comparison of its own, which would have to leave them out without a sign or to call two equal runs different.

Every count of evaluations in an outcome belongs to completed generations, and the documentation of each count says in its first line what a zero means: a run that was stopped before its first generation was complete states none, although it may have called the evaluator.

The champion and the population are read from the search, which the caller still holds.

### The error of a run

A run that gives no outcome returns an error, or passes on the panic of an evaluator. An error that is about a candidate holds it, and its message prints it, cut after 200 characters: a genotype can be a million numbers long. The message says what to do. `Debug` of an error names its type and its variant and shows its message, and no field by its name, because that is the form which a program prints that returns its error from `main`.

In the words of [ADR-0008](../adr/0008-faults-and-errors.md), each error of a run is a system fault, of one of these kinds:

| The error | Kind |
|---|---|
| A setting of the run that is refused in step 1 | Invalid configuration |
| What the builder of a GA search refuses before a run. It is an error of its own type, and no error of a run | Invalid configuration |
| A search that has completed a generation | Misuse of the protocol |
| An error of the protocol that the driver passes on | The kind of that error |
| A stated answer that differs, or whose fitness has another number of values; a second answer that differs; a fault in front that the evaluation does not give | Broken contract, of the evaluator |
| A batch that is empty where one is due, or of another size than was announced | Broken contract, of the search |
| A thread that the system refuses, `ThreadRefused`; a floating-point environment that the check sees as changed, `FloatEnvironment` | System faults of the run layer, which that record's table does not list and which have these names |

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
outcome          status, stop reason, last generation, evaluations, fault counts,
                 check evaluations, number of stated answers
history          the generation reports that were kept
candidates       the champion, or the front
validation       the gates that were run, and the record of each candidate
environment      target platform, threads, start time, durations
result_digest
```

Releases with the same first two numbers, a *version line* such as `0.3`, compute the same results ([ADR-0034](../adr/0034-releases-and-distribution.md)). The definition names the version line, and the environment part names the full version. `repeat`, a review and a check on receipt compute on what a release of their own line made, and `gefe-job compare` compares two jobs of one line.

Limits on a candidate, such as its maximum size, the maximum complexity and the budget of one evaluation, decide which candidates are valid. They belong to the definition. The limits of the run decide only how far it goes.

How a run was carried out belongs to the environment part, which is shown and not compared: the number of threads, and where the evaluator ran once isolated evaluation exists. Two runs of the same definition that completed the same generation have the same result digest, however their batches were evaluated. No field is reserved for isolated evaluation: behind a result of a format version before it, gefe called the evaluator in the process that ran the search, and no worker process of gefe took part ([ADR-0050](../adr/0050-room-for-isolated-evaluation.md)).

Whatever says that two results have the same result digest also says where the two differ in two parts that the digest does not cover: the environment part, and the limits of the run. In the environment part those are the full version of gefe, the target platform, the number of threads and, once it exists, where the evaluator ran with the limits that isolation held. The start time and the durations differ between any two runs, and are not listed as differences. A command that sets one of these itself, as `repeat` sets the limits of the run that it makes, says what it set, and lists the rest. Such a difference changes no exit status ([ADR-0051](../adr/0051-an-evaluation-that-was-ended.md)).

A part of a definition is either one that gefe ships, recorded by its identifier and its settings, or `custom`: code of the caller's own, recorded by the name the caller gave it. gefe cannot tell whether two custom parts of one name are the same code.

`produced_by` is what a file says about itself. It is not evidence: gefe signs nothing, and anyone can write a file. The same holds for every part of a result: the result digest shows that the parts which it covers agree with each other, and nothing else ([ADR-0051](../adr/0051-an-evaluation-that-was-ended.md)). A result counts as the result of a job only inside a job directory that verifies ([ADR-0026](../adr/0026-audit-integrity.md)). Whether code of the caller's own took part in a run is read from the definition, which names every custom part, and never from this field.

A validation record names its producer in the same words, and in a result it is the producer of the result. A record of a job names the policy by its digest. A record of the library or of the experiment command names no policy, and nothing stands in that place ([ADR-0049](../adr/0049-the-validation-record-outside-a-job.md)).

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
- a digest, an identity or a text that it stores differs from the one that the reader computes from its content;
- a validation record in a result names another producer than the result, or another policy; holds other gates, versions or parameters than the validation part lists; lacks a built-in gate that applies to the form of its candidate; holds a gate of the caller's own where the library did not produce it; or, in a format version that has the fields, names a domain or held-out rows where it holds no gate that reads them, or lacks what a gate that it holds reads ([ADR-0049](../adr/0049-the-validation-record-outside-a-job.md)).

The error names the place in the document and the rule. It does not repeat the content.

### Writing

- A file is created under its final name by a call that fails if the name exists. It is written, and synchronized to the storage device.
- gefe never replaces a file. A document that was cut short is not valid in its format, and its reader refuses it. The one exception is an event of a review that was begun and not completed, which is passed over and named by the next ([ADR-0026](../adr/0026-audit-integrity.md)).
- The two JSON Lines files of a job are appended to while the job runs, one whole line at a time. A last line that is not whole belongs to a job that is at work, or to one that was interrupted: the lock tells the two apart, and `gefe-job status` passes over such a line.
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

The result digest covers the definition, the last generation, the evaluations and the fault counts of the outcome, the history and the candidates. It does not cover how the run was produced, the run's limits, the status, the stop reason, the two counts of the checks, validation, or the environment. A run has the same digest whether or not answers were stated ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)).

In JSON, an integer of 64 bits is written as a string of decimal digits, so that no reader in another language rounds it. Smaller integers and floats are JSON numbers, and a float is written so that it reads back to the same bits.

### Rendering

`gefe-report` turns an artifact into text for people: the summary on the terminal, and static reports. Text that comes from a file or from a caller, such as a column name or a note, becomes text for people in this crate, which escapes it for each output.

The summary of a run, on one screen:

1. How the result was produced; status and stop reason.
2. Seed, last generation, evaluations; the check evaluations and the number of stated answers; elapsed time and threads, set apart.
3. The limits in effect and the fault counts.
4. The candidates in rank order, with their metrics by set.
5. The outcome of the gates.
6. The result digest, as the value to compare for a repeated run.

For a result with an evaluator of the caller's own, part 2 says in one sentence how many check evaluations gefe made, how many answers were stated, also when it was none, and that gefe did not check whether the values are right beyond those answers ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)). For a run that completed no generation the sentence says that, and does not say that no check evaluation was made: the outcome of such a run states zero whatever was evaluated ([ADR-0047](../adr/0047-the-check-sample.md)).

## Entry points

Decided in [ADR-0019](../adr/0019-entry-points-and-jobs.md).

| | Rust API | Experiment command | Governed execution |
|---|---|---|---|
| Crate | `gefe` | `gefe-cli` | `gefe-job` |
| Command | — | `gefe` | `gefe-job` |
| Limits set by | The caller | Caps compiled into the command | A policy file |
| Configured by | Rust values | Options | A job file |
| Seed | Required argument | Shown default, or given, or random on request | Required field |
| Result says | `library` | `experiment` | `job` |

### The experiment command

| Command | Does |
|---|---|
| Run a sample | Runs a bundled problem with presets. GA and each GP representation have samples |
| Fit | Symbolic regression on a data file: target column, feature columns, representation, limits, seed, threads, output. A fit always sets a test set aside, for the gates that measure on held-out rows, and refuses a file with too few rows for its split |
| Show | Prints the summary of a result file. It refuses a file that says `job`: the result of a job is shown from its directory, by `gefe-job` |
| Repeat | Runs the definition of a result file again, to the same generation and without a time limit, and compares the result digests. It refuses a definition with a custom part, and one with a setting above a cap of the command: such a run is repeated by the program that made it. It refuses a file that says `job`, and a result of another version line, of which it names both versions ([ADR-0026](../adr/0026-audit-integrity.md), [ADR-0034](../adr/0034-releases-and-distribution.md)) |

The names of the commands and options are fixed with the first milestone that ships them.

### Exit status

One list for every command.

| Status | Meaning |
|---:|---|
| 0 | The command did what it was asked, and what it found is positive |
| 1 | A system fault, after the start |
| 2 | Refused: the command did not do its work. The command line, a file, a setting, an invalid configuration, or something that the command was given and cannot work on. A job: `rejected` |
| 3 | The command ran to its end, and there is nothing to use |
| 4 | A comparison or a verification found a difference |

**Refused, or found different.** Statuses 2 and 4 answer two questions, and every command keeps them apart in the same way.

- **2: the command did not do its work**, because what it was given does not allow it. Beyond the command line, that is: a file that the command was given to work with, such as a job file, a policy file, a data file or a result file, which cannot be read, is not valid in its format, or is not the one whose digest was stated; a directory that is not what the command works on, such as a job directory without a manifest, or a bundle where a job directory is expected; a document of a format version that this build does not list; and a result, a job or a bundle of another gefe version where the command would have to compute or to compare ([ADR-0026](../adr/0026-audit-integrity.md)). Nothing is said about the content.
- **4: the command did its work and found a difference.** The directory under examination, with every file in it and the digests that were stated for it, is not what it claims to be or not what the caller stated to expect: a job directory, a review or a bundle. A manifest that is not a valid document is such a difference. Or two things that were compared differ. A command that verifies a directory and compares a version verifies first, so a mismatch is reported before a difference of versions.

What the statuses mean for each command. The column for 2 lists what a command refuses beyond its command line and files that it cannot read:

| Command | 0 | 2 | 3 | 4 |
|---|---|---|---|---|
| `gefe`: run a sample, fit | At least one valid candidate | A setting above a cap. A data file with too few rows for the split | No valid candidate | — |
| `gefe`: show | The summary was printed | A file that says `job` | — | — |
| `gefe`: repeat | The result digests are equal | A definition with a custom part, or with a setting above a cap. A file that says `job`. A result of another version line | The repeat was stopped before the generation of the original; nothing was compared | The result digests differ |
| `gefe-job`: run | At least one candidate is validated ([ADR-0024](../adr/0024-validation-gates.md)) | The job is `rejected`. Or nothing was created: the directory exists, or a stop request for it | The job is `completed` or `stopped`, and no candidate is validated: the search left no valid candidate, every candidate failed a gate, or the job was stopped before one was validated | — |
| `gefe-job`: preview | The request would be admitted | The request would be rejected | — | — |
| `gefe-job`: draft | The job file was written | A definition with a custom part: a job takes no code | — | — |
| `gefe-job`: cancel | The stop request is in place | No job is at work in the directory | — | — |
| `gefe-job`: status | The state was read and printed, whatever it is | Not a job directory | — | — |
| `gefe-job`: verify | The directory agrees with its manifest, in whatever state the job ended | No manifest: a job is at work there, or was interrupted. Not a job directory | — | A mismatch. A manifest that is not a valid document is one |
| `gefe-job`: show | The directory verifies, and the summary was printed: of the result, or for a job without one, its state and the reasons | As `verify` | — | A mismatch |
| `gefe-job`: compare | Both directories verify, and their result digests are equal | A directory without a manifest, a job without a result, or two jobs of different gefe versions | — | A mismatch, or different result digests |
| `gefe-review`: open a review | The review was opened | The job directory has no manifest. The directory of the review exists already. The job has no result, its candidates are not expressions, or a release of another version line made it | — | The job directory does not agree with its manifest, or the job ran under another policy than the one stated |
| `gefe-review`: each command below, before anything else | — | The job directory has no manifest. The directory given holds no review. A release of another version line made the job | — | The job directory does not agree with its manifest, or the review does not verify |
| `gefe-review`: print a sheet, record a note, an edit or a verdict | The sheet was printed, or the event was recorded | What must hold does not hold: the command says what ([ADR-0025](../adr/0025-review-model.md)). An edit that changes nothing. Another command is recording in the review, or has taken the number. The review is at its maximum | — | As in the row above |
| `gefe-review`: run the gates | A validation record was recorded, and every gate passed | A data file is not the one that the job or the policy names. A gate cannot be run for the domain asked for. Another command is recording in the review. The review is at its maximum | A gate failed. The record is recorded all the same | As in the row above |
| `gefe-review`: export a bundle | The bundle was written | The candidate is not adopted, or its date has passed on the given date. The directory of the bundle exists already. Another command is recording in the review. The review is at its maximum | — | As in the row above |
| `gefe-check` | Every check of the bundle passed ([ADR-0027](../adr/0027-handoff.md)) | Not a bundle: a directory without a manifest, or a job directory. A format version that this build does not list. A bundle that is whole, and that a release of another version line made | — | A check failed: the bundle is not the one expected, is not whole, or does not hold what it claims |

Status 1 means the same for every command. A preview of a request that would be rejected ends with status 2, as the run would.

**Which status says something about a job.** Only `gefe-job run` says by its status whether a job has a validated candidate. `status`, `verify` and `show` say that they could report, and for the last two that the directory is whole. Each prints the state of the job in its first line.

## Jobs

Decided in [ADR-0019](../adr/0019-entry-points-and-jobs.md). The policy and admission are decided in [ADR-0023](../adr/0023-policy.md), the gates in [ADR-0024](../adr/0024-validation-gates.md), and the records in [ADR-0026](../adr/0026-audit-integrity.md).

### States

```text
rejected
admitted -> running -> validating -> completed
                    |             -> stopped
                    +-> stopped
(from the moment the directory exists) -> failed
```

| State | Meaning |
|---|---|
| `rejected` | The request did not pass admission. Nothing ran. The reasons are recorded |
| `admitted` | The request is within the policy |
| `running` | The search is going |
| `validating` | The search has ended; the gates are running |
| `completed` | The search ended by itself: by a limit that it counts, or because it had no further generation. Every candidate has its validation record |
| `stopped` | The job was ended by its time limit, or on a stop request. The last event says which |
| `failed` | A system fault |

A job whose search a stop request ended goes from `running` to `stopped`, and validates nothing. A job whose search `completed`, or was ended by `time_limit`, enters `validating`, where the request is read before each candidate, the first included. A system fault ends a job as `failed` from the moment its directory exists, also before admission is complete.

The state of a job is not the status of its run. The result holds the status and the stop reason of the run, which say how the search ended ([Core Model](core-model.md#how-a-run-ends)). The records hold the state of the job. A stop request that is seen during validation ends the job as `stopped` and leaves the run as the search ended it ([ADR-0024](../adr/0024-validation-gates.md)).

| The search ended by | Validation | The run, in the result | The job, in its records |
|---|---|---|---|
| A limit that it counts, or its own end | Complete | `completed`, with that reason | `completed` |
| Its time limit | Complete | `stopped`, `time_limit` | `stopped`, by `time_limit` |
| A stop request | None | `stopped`, `cancelled` | `stopped`, by `cancelled` |
| A limit that it counts, its own end, or its time limit | Ended by a stop request, before the first candidate or between two | As the search ended | `stopped`, by `cancelled` |

A request that is set by the time validation begins is seen before the first candidate, and no candidate is validated: the last row. A request that is set after the read before the last candidate is not seen: the job ends by the first or the second row, and its records hold no request. Every summary of a job prints the job with what ended it on one line, and the search with its stop reason on the next.

### The job directory

```text
lock             empty, and not named in the manifest; the runner keeps it locked
request.json     the job file, as read
policy.json      the policy file, as read
records.jsonl    the events of the job, linked by digests
progress.jsonl   the generation reports that the history keeps, as they arise
result.json      the result
manifest.json    every file above but the lock, with its file digest; written last
```

- The directory must not exist when the job starts. The runner creates it, and only the runner writes in it.
- Which files a finished job has depends on how it ended. A rejected job has no progress file and no result. A failed job has a progress file if its search had begun, and never a result ([ADR-0026](../adr/0026-audit-integrity.md)).
- A directory without a manifest belongs to a job that is at work, or to one that was interrupted. The two are told apart by the lock, which the operating system releases when the runner ends. Nobody reads the lock file, so the lock keeps no reader from the records. An interrupted job is never continued.
- A stop is requested by a file beside the job directory, named as the directory with `.cancel` added. One thread of the runner asks at a fixed interval whether that name exists, never opens it, and sets the stop request in memory. The search reads the request before each batch and before each evaluation, and validation before each candidate. A request is seen when such a read finds it set, and takes effect then. The file stays where it is until someone removes it. A job does not start while a request for its directory exists.
- Status is read from the records and the progress file, and from a shared attempt on the lock, which fails only while a runner holds it. A last line that is still being written is passed over. Reading changes nothing.

### Commands

| Command | Does |
|---|---|
| Run | Admission, search, validation, records, in one process. Takes the job file, the policy file with its digest, the data files that the two name, and the directory |
| Preview | Admission only: says whether the request would be admitted, and if not, why. Nothing runs. Takes what `run` takes, without the directory |
| Draft | Writes a job file from the definition of a result file |
| Cancel | Places the stop request for a directory in which a job is at work. Elsewhere it places nothing, and says why |
| Status | Reads the state and the progress of a job directory, and says whether a runner is at work there |
| Verify | Checks the manifest, the file digests, the links of the events, and that the files are those of the state in which the job ended. Its first line names that state |
| Show | Verifies a job directory, then prints the summary of its result. For a job without a result, it prints the state and the reasons |
| Compare | Verifies two job directories that each have a result, then compares their result digests |

### Review and receipt

Decided in [ADR-0025](../adr/0025-review-model.md) and [ADR-0027](../adr/0027-handoff.md).

| Command | Does |
|---|---|
| `gefe-review`: open a review | Verifies a job directory against the digest of the policy that the reviewer states, and creates the directory of the review. Only for a job with a result whose candidates are expressions, and which the same gefe version made |
| `gefe-review`: print a sheet | Prints what a reviewer is shown for one candidate |
| `gefe-review`: record | Records a note, an edited candidate or a verdict, from a document that the reviewer wrote |
| `gefe-review`: run the gates | Produces a validation record in the review: for an edited candidate, for a narrower domain, or for a candidate that the job did not reach |
| `gefe-review`: export a bundle | Writes the bundle of one adopted candidate, on a date that the caller gives, and prints the digest of its manifest |
| `gefe-check` | Checks a bundle on receipt. Takes the bundle, the digest of its manifest as the receiving side was told it, the digest of the policy, and the date |

Every command of `gefe-review` verifies the job directory and the review before it does anything else, and then compares the version line of the release that made the job with its own ([ADR-0034](../adr/0034-releases-and-distribution.md)). A command that records holds the lock of the review while it works ([ADR-0026](../adr/0026-audit-integrity.md)). The names of the commands are fixed with the milestone that builds them.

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
