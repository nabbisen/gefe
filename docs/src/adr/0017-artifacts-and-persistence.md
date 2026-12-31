# ADR-0017: Artifacts and persistence

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-18, Q-19
- **Requirements:** PRN-16, ART-01, ART-02, ART-03, ART-04, ART-05, ART-06, ART-07, ART-09, ART-10, ART-11, REP-01, REP-07, REP-09, GRD-04, GRD-06, SR-04, GP-06, ENG-18, VIS-09, VIS-10, VIS-19, CLI-06, CLI-08
- **Related:** D-03; [ADR-0003](0003-vocabulary.md), [ADR-0010](0010-expression-language.md), [ADR-0018](0018-dependencies-and-features.md), [ADR-0022](0022-limits.md), [ADR-0024](0024-validation-gates.md), [ADR-0026](0026-audit-integrity.md), [ADR-0027](0027-handoff.md), [ADR-0034](0034-releases-and-distribution.md), [ADR-0049](0049-the-validation-record-outside-a-job.md), [ADR-0050](0050-room-for-isolated-evaluation.md); [Execution](../design/execution.md#artifacts)
- **Superseded in part by:** [ADR-0026](0026-audit-integrity.md): the form of the records of a review, what a manifest names, and a file that was cut short. Each event of a review is a document of its own. The manifest of a job directory names every file but the lock. A last line that is not whole is passed over by `gefe-job status`, and an event of a review that was begun and not completed is passed over and named by the next command that records. [ADR-0034](0034-releases-and-distribution.md): what a definition records as the gefe version. It records the version line, and the environment part records the full version

## Context

The side that searches emits structured artifacts, and the sides that visualize, verify and operate consume them (PRN-16). SRC-A describes what a result contains. No source defines a version rule, an identity, or a form that can be compared between two runs.

The reproducibility promise (D-03) needs something to compare. Two result files of the same run differ in their timestamps, so comparing files does not work.

**Verified.** A SHA-256 implementation in safe Rust, written for this check, agreed with the `sha2` crate, version 0.11.3, on 20,301 inputs and with four published values computed by a system tool. It hashed 429 MiB per second against 2,631 for the crate ([Architecture](../design/architecture.md#evidence), check 10).

## Decision

### Formats

| Format | Encoding | Content |
|---|---|---|
| Result | JSON, one document | One run: how it was produced, its definition, limits, outcome, history, candidates, environment |
| Progress | JSON Lines | One line for each report that the history keeps, while a run is going. For tools that follow a run |
| Records | JSON Lines | Events of a job and of a review, linked by digests ([ADR-0026](0026-audit-integrity.md)) |
| Manifest | JSON, one document | The files of a directory with their digests. Written last |
| Data table | CSV | Input only ([ADR-0020](0020-data-input.md)) |

All text is UTF-8. There is no binary format.

### Rules for every format

1. **Name and version.** A document starts with the name of its format and an integer version.
2. **Unknown means refused.** A reader refuses a format name, a version, a field or an identifier that it does not know. It never reads "as much as it can".
3. **Bounded reading.** A reader has limits on size, nesting and counts, and checks them before it allocates ([ADR-0022](0022-limits.md)).
4. **Fixed identifiers.** Every value that a machine reads is an identifier of the glossary ([ADR-0003](0003-vocabulary.md)). Numbers are written without regard to locale, and times in UTC (ART-11).
5. **Numbers keep their value** ([ADR-0009](0009-numerics.md)). A float is written so that it reads back to the same bits. An integer of 64 bits is written as a string of decimal digits, because readers in other languages round large numbers: a seed, an identifier, a count of evaluations, a complexity.
6. **A version changes with any change to the format.** A reader lists the versions it reads.
7. **What a reader can compute, it checks.** A document whose stored digest, identity or text differs from the one computed from its content is refused.

The reference documentation describes every field. Sample files in the repository are the test vectors of each version, and the types of `gefe-artifact` are the reference implementation (ART-04).

### The parts of a result

| Part | Content | Compared |
|---|---|---|
| Produced by | The entry point: `library`, `experiment` or `job`. For a job, the digest of its policy | No |
| Definition | Everything that determines what is computed: gefe version, generator, seed, problem, digest of the data, split, representation, operators, engine settings, candidate limits, history step | Yes |
| Limits | How far the run was allowed to go | No |
| Outcome | Status, stop reason, number of the last completed generation, evaluations completed, fault counts | Generation and counts only |
| History | The generation reports that were kept | Yes |
| Candidates | The champion, or the front: each with its form, identity, provenance and metrics | Yes |
| Validation | The gates that were run, with their settings, and the validation record of each candidate ([ADR-0024](0024-validation-gates.md)) | No |
| Environment | Target platform, number of threads, start time, durations | No |

A part of the definition is either one that gefe ships, recorded by its identifier and its settings, or it is `custom`: code of the caller's own, recorded by the name the caller gave it. gefe cannot tell whether two custom parts of one name are the same code.

Validation is not compared. The gates and their settings are not part of what a search computes: the same run can be validated under different gates.

A candidate has one of five forms: `expression`, `reals`, `integers`, `bits`, `permutation`. A genotype type of the user's own has none in the first design, and no result file is written for it ([Deferred Functionality](../design/deferred.md)).

### Three digests

All are SHA-256.

1. **File digest**: of the bytes of a file. It identifies the file, and is what manifests and records refer to (ART-07).
2. **Result digest**: of the canonical encoding of the compared parts. Two runs with the same definition that completed the same generation have the same result digest, with any number of threads and whatever stopped them, on every platform for which the promise is published (D-03). It is the one value to compare. For a definition with a custom part, the promise is as good as the care with which its author keeps that code the same.
3. **Candidate identity**: of the canonical encoding of a candidate's form. For an expression that is its canonical form ([ADR-0010](0010-expression-language.md)), without the names of its inputs: an identity says which expression, and the definition says on which data.

The **canonical encoding** is a byte form that `gefe-artifact` defines for values, not for text: fields in a fixed order, integers and the bit patterns of floats in a fixed width and byte order, strings with their length. A digest therefore does not depend on how a JSON writer formats a number or orders a field (ART-10).

gefe carries its own implementation of SHA-256, in `gefe-artifact`. Tests hold it to published values and to a reference implementation ([ADR-0018](0018-dependencies-and-features.md)).

### What an artifact never contains

- **No row of the user's data.** A result holds the digest of the data, the names of the columns that were used, and counts. A view that needs data points reads the data file again and checks its digest first (ART-05).
- **No path beyond a file name, no user name, no host name, no environment variable.**

### Writing

- A file is created under its final name, by a call that fails if the name exists. It is written, and synchronized to the storage device.
- gefe never replaces a file. A file that was cut short is not valid in its format, and every reader refuses it.
- The JSON Lines files of a job are the one kind of file that grows: lines are appended while the job runs, one whole line at a time. A last line that is cut short marks an interrupted job.
- A directory of artifacts is complete when its manifest exists. The manifest is written last, after every other file is synchronized, and nothing in the directory changes afterwards. A reader treats a directory without a manifest as not complete.

### What a result says about its origin

`produced_by` is a statement of a file about itself. gefe signs nothing, and anyone can write a file, so the statement is not evidence. A result counts as the result of a job only inside a job directory that verifies ([ADR-0026](0026-audit-integrity.md)). The experiment command refuses to show a file that says `job`, and `gefe-job` shows the result of a job from its directory, after verifying it ([ADR-0019](0019-entry-points-and-jobs.md)).

### One source for both forms

Text for people is rendered by `gefe-report`, from an artifact. The summary on the terminal is rendered from the same result that is written to the file, so the two forms cannot disagree (ART-02). `gefe-report` escapes every string that comes from outside, for the terminal and for each report format ([ADR-0029](0029-code-policies.md)).

### Packaging

A package is a directory with a manifest. gefe defines no archive format: a user's own tools pack and sign directories (ART-09, and [ADR-0027](0027-handoff.md)).

### Checkpoint and resume

Not in the first design (ENG-18 stays in the backlog). Two properties keep it possible without a redesign:

- A run can already be repeated exactly from its definition and a generation count ([ADR-0005](0005-engine-control.md)).
- Every random stream is derived from the seed, the generation and the slot ([ADR-0006](0006-random-numbers.md)). A checkpoint therefore needs the population and the counters, and no generator state.

## Options considered

For the compared value:

1. **Compare files.** Nothing to design. Timestamps and thread counts differ in every run.
2. **A digest of canonical JSON text.** One format for everything. The digest would depend on how a library prints a float, and a new version of that library could change it.
3. **A digest of a canonical byte encoding of values.** Chosen.

For versions and unknown fields: tolerant readers let old tools read new files, and let a tool show a result while missing the one field that says it failed a gate. A strict reader cannot be wrong about what it shows.

For data in artifacts: including rows makes a result self-contained. It also copies the user's data into every result and every bundle, and a result is passed on more freely than data.

For writing: a temporary name and a rename make a file appear whole. On common platforms the rename also replaces a file that someone else created in between, without a word. Creating the final name exclusively cannot replace anything. A file that was cut short can then exist, and every reader refuses it.

For the hash function: see [ADR-0018](0018-dependencies-and-features.md).

## Consequences

- A new field means a new version, and tools have to be updated together. Before the first release this is cheap; after it, the version rule is part of the release notes.
- Views that need data points depend on the data file being available. If it is missing or changed, the view says so and shows what it can without it.
- The result digest gives users a one-line check of the reproducibility promise, and gives CI the comparison across platforms that the promise requires.
- For an expression, the genotype behind it, whether tree, register code or graph, is not stored: the form of the candidate is its program. For a GA candidate, the genotype is the form. Storing GP genotypes arrives with checkpoints (GP-06 is met for expressions first).

## How it could be misread

- **File digest and result digest.** One identifies a file, the other a computation. They have different names everywhere, and the summary prints only the result digest, labeled "compare this value to check a repeated run".
- **A result made by an experiment as a governed result.** Every result states how it was produced, in its first part, and the summary prints it in its first line. The statement is the file's own. What makes a result the result of a job is its verified directory, and only `gefe-job` shows one as such.
- **Equal result digests as "the same quality".** They mean the same computation. The documentation of the digest says what it covers.
- **A missing manifest as a small defect.** A directory without one is not a result. Readers refuse it, and say that the run did not complete.

## Open points

- The field lists of each format are written with the milestone that introduces it, as reference documentation with sample files.
- Review records and handoff bundles are designed in [ADR-0025](0025-review-model.md) and [ADR-0027](0027-handoff.md).
