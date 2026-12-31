# ADR-0049: The validation record outside a job: who produced it, and by whose gates

- **Status:** Accepted
- **Date:** 2026-12-31
- **Decision owner:** Architect
- **Answers:** Q-44
- **Requirements:** GRD-04, GRD-05, REP-07, ART-01, ART-10
- **Supersedes in part:** [ADR-0024](0024-validation-gates.md): what a validation record names as its producer and in the place of a policy, and that it names a domain and held-out rows where it holds a gate that reads them. [ADR-0026](0026-audit-integrity.md): verifying a job directory and verifying a review have one step more each. Everything else of those records stands
- **Related:** [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0019](0019-entry-points-and-jobs.md), [ADR-0021](0021-trust-boundaries.md), [ADR-0023](0023-policy.md), [ADR-0025](0025-review-model.md), [ADR-0026](0026-audit-integrity.md), [ADR-0027](0027-handoff.md); [Execution](../design/execution.md#a-result); [Safety Design](../design/safety.md#validation-gates)

## Context

[ADR-0024](0024-validation-gates.md) says what a validation record holds: the identity of the candidate; "who produced the record, a job or a review; the digest of the policy"; the domain that was used; the digest of the held-out rows; and the outcome of each gate.

Two of the three entry points have neither a job nor a policy. The experiment command runs the built-in gates and its preset ones for every candidate that it reports. The Rust API runs gates when the caller asks for validation. Both write validation records, and the record as it was designed cannot say so. The milestone that builds the result format builds the record for exactly these two, before a job or a review exists.

What is already decided, and stays:

- A result names the entry point that made it: `library`, `experiment`, or `job` with the digest of its policy ([ADR-0017](0017-artifacts-and-persistence.md)). It is what a file says about itself, and no evidence.
- The outputs of the three entry points use three different phrases, and the word "validated" is never used without a policy ([ADR-0024](0024-validation-gates.md)).
- A reader refuses what it does not know, and checks what it can compute ([ADR-0017](0017-artifacts-and-persistence.md)).
- The same record stands in more than one place: in the validation part of a result; in an event of the job that made the result, where verification holds the two equal ([ADR-0026](0026-audit-integrity.md)); in an event of a review, for a record that the review produced ([ADR-0025](0025-review-model.md)); and in a bundle, as the evidence of a verdict ([ADR-0027](0027-handoff.md)).

**Not verified.** Nothing in this record was tried in code. The milestone that builds the record starts by running a gate with its record against working code, and that check reads this record too.

## Decision

### 1. A record names its producer, and there are four

The field is `produced_by`, the word that a result uses for the same thing. Its value is one of four forms, and two of them hold the digest of a policy:

| Form | The record was produced | Holds |
|---|---|---|
| `library` | Through the Rust API, when the caller asked for validation | Nothing more |
| `experiment` | By the experiment command | Nothing more |
| `job` | By governed execution | The digest of the policy of the job |
| `review` | By a review of a job | The digest of the policy of that job |

The first three are the identifiers by which a result says how it was produced, with the same meaning. `review` exists for a record alone: a review writes no result.

Like the statement of a result, it is what the record says about itself. A record counts as that of a job or of a review only inside a directory that verifies ([ADR-0026](0026-audit-integrity.md)).

### 2. Nothing stands in the place of a policy

The digest of a policy is a part of the forms `job` and `review`, and of no other. A record of the library or of the experiment command has no field for a policy: no empty one, no digest of zeros, and no name of a preset.

What the producer says about the gates of a record:

| Producer | The gates and their parameters were set by | An output says ([ADR-0024](0024-validation-gates.md)) |
|---|---|---|
| `library` | The caller. The built-in gates cannot be left out, and a gate of the caller's own is recorded as `custom` | The outcome of each gate |
| `experiment` | gefe: the preset of the command for the problem | "Passed the preset gates", and the outcome of each |
| `job`, `review` | The policy that the record names | "Validated under policy", with the digest in full, and the outcome of each |

**An output takes its words from the record: from its producer, and from its outcomes.** The phrase with "validated" is printed for a record of the form `job` or `review` in which every gate passed, with the digest of the policy, and the digest is taken from the record. A record without one has nothing to print it with. So the rule that the word is never used without a policy does not rest on each output remembering it.

A record in which a gate failed or was not run is shown with the outcome of each gate, and with words that depend on the producer in the same way. For a job or a review: not validated under the policy, with its digest. For the experiment command: did not pass the preset gates. For the library: the outcomes alone. The word "validated" stands in no output about a record without a policy, with a "not" before it as little as without.

**The gates of the experiment command are in the record itself:** each with its version, its parameters and its outcome. The name of a preset would say the same thing a second time, could disagree with it, and would stand where a reader looks for a policy.

### 3. What a reader refuses

A reader checks what it can compute from the document that it reads ([ADR-0017](0017-artifacts-and-persistence.md), rule 7). For a validation record it refuses the document when:

1. **in a result, a record has another producer than the result:** another identifier, or for a job another digest. A record of the form `review` in a result is refused;
2. **in a result, the gates of a record are not those that the validation part of the result lists,** each with its version and its parameters. A result has one list of gates, and every record of it holds each gate of that list, with the same version and the same parameters, and with its outcome;
3. **in a `gates_run` event of a review, the record has another form than `review`;**
4. **a built-in gate that applies to the form of the candidate is missing.** No entry point can leave one out, so a record without one was not written by gefe as it is designed;
5. **a gate that is recorded as `custom` stands in a record of another producer than `library`.** Only the Rust API runs a gate of the caller's own.

Each is a refusal of the document, with the place and the rule, as for every other case of the reader.

**One check needs a second document, and is a step of verification.** Section 2 prints the digest of a policy from a record, so the record has to name the policy that the directory holds. [ADR-0026](0026-audit-integrity.md) has no step for it, and gets one for each directory:

- **A job directory:** the result, and every validation record in it and in the events, names the digest of the policy that the first event names.
- **A review:** the record of every `gates_run` event names the digest of the policy that the first event names.

### 4. A domain and held-out rows are named where a gate reads them

[ADR-0024](0024-validation-gates.md) lists the domain and the digest of the held-out rows among the content of every record. Some records have neither, whoever produced them:

- **A record names a domain exactly where it holds a gate that reads one,** and held-out rows exactly where it holds a gate that reads them. For a search through the library that set no rows aside, see the open points. Which gate reads what is the column "Reads" of the table of gates in [ADR-0024](0024-validation-gates.md): domain points, a margin around the domain, held-out rows. It is a matter of which gates the record holds, and not of their outcomes: a gate that was not run, because one before it failed, counts as the gate that it is.
- **A gate of the caller's own does not count.** A record holds its name and its outcome, and cannot say what it read.
- For a candidate of a genetic algorithm the one gate of gefe is `structure`, which reads the candidate and its space: such a record names neither. The field is then absent. It is not present and empty. A format version in which no gate reads a domain has no field for one.
- **A reader refuses** a record that names a domain or held-out rows where it holds no gate that reads them, and one that lacks what a gate that it holds reads.
- **Who set the domain follows from the producer,** and no field repeats it. For a job the policy declares it. For a review it is the declared domain or a narrower one that the reviewer chose, and the record names the one that was used. The experiment command takes it from the data, as its preset. The caller of the library sets it, as the caller sets the parameters of the gates.

## Options considered

| Option | Outcome |
|---|---|
| A field for the producer and a second, optional field for the digest of a policy | Simple to write down. Two fields can disagree: a job without a digest, an experiment with one. Every reader would have to check the pair, and a writer could forget one |
| No producer in a record that stands in a result: take that of the result | One statement fewer. The same record is copied into an event of the job and into a bundle, where no result stands around it. A record has to say the same thing wherever it stands |
| The name or a digest of the preset, in the place of a policy, for the experiment command | Every record would have something in that place. A preset with a digest reads as a policy, and "validated under policy" with that digest is the misreading that [ADR-0024](0024-validation-gates.md) excludes. The gates are in the record already |
| A policy that gefe makes up for an experiment | The same, more so. A policy is meant to be written by someone other than the requester ([ADR-0023](0023-policy.md)) |
| No record from the library: its validation returns values only | The record would have three producers. A caller who ran gates could then not keep their outcome in a result, and a result of the library would look the same with gates and without |
| **One field with four forms, of which two hold a digest (chosen)** | What cannot be true cannot be written. A later producer is a new form, in a new version of the format |

## Consequences

- The sentence of [ADR-0024](0024-validation-gates.md) on what a record holds is replaced in three places: the producer and the policy by sections 1 and 2, and the domain and the held-out rows by section 4. Its outputs, its gates and its rules stand.
- Verifying a job directory and verifying a review have one step more each than [ADR-0026](0026-audit-integrity.md) lists (section 3).
- The glossary gets a closed list of its own: who produced a validation record. Three of its identifiers are those of "How a result was produced".
- In Rust, the producer is one enumeration whose variants for a job and for a review hold the digest. Code that prints the phrase with "validated" takes a value that exists only for a record of one of those two variants in which every gate passed, and that holds the digest.
- A new producer, or a change of what a form holds, is a new version of every format that holds a record ([ADR-0017](0017-artifacts-and-persistence.md), rule 6).
- The check on receipt of a bundle writes no record, and is no producer ([ADR-0027](0027-handoff.md)).

## How it could be misread

- **A record of the experiment command as validation under a policy.** It has no digest, and no output prints the word "validated" for it.
- **A record of the library as gefe's judgement.** The caller set its gates and their parameters. An output lists each gate with its parameters, and a gate of the caller's own by the name that the caller gave it, marked as `custom`.
- **The producer as evidence.** It is a statement of the document. What makes a record that of a job is the verified directory around it.
- **A missing domain as a domain that was not checked.** The record names a domain where it holds a gate that reads one. For a candidate of a genetic algorithm no gate does, and an output lists the one gate that ran.

## Open points

- The held-out rows of the experiment command and of the library are the test set of a split ([ADR-0024](0024-validation-gates.md)), and no file of their own, and a search through the library can run without a test set. How a record names such rows, and what it names where a gate reads held-out rows and none were set aside, is settled with the RFC of the milestone that first fits data. No format before it holds a gate that reads rows.
- How a result of the library says that no gate was run, and the parameters of the preset gates: with the RFC of the milestone that builds each.
