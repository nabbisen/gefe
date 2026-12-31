# Glossary

This glossary is normative ([ADR-0003](../adr/0003-vocabulary.md)). The API, the commands, the artifacts, the reports, the viewer and the documentation use each term in the meaning given here, and in no other. A term is added or changed through an ADR.

Identifiers in `code form` are the fixed values that machines read. They are never translated.

## Terms

| Term | Meaning |
|---|---|
| Adapter | A program that offers governed execution over another interface. None is scheduled |
| Admission | The check of a job request against a policy, before anything runs. A request is admitted as it is, or rejected |
| Allowance | A stated amount of time or memory that a measurement of gefe itself may take. The value of a limit is chosen against it. No run is ended by an allowance, and it is not a budget. There are four: for a run with default settings, for the experiment command at its caps, for each first-use path, and for a stress run. They decide the defaults, the caps and the ceilings of sizes. Their values were decided with the plan ([ADR-0032](../adr/0032-measurement-and-allowances.md)) |
| Archive | A bounded store of candidates kept beside a search. In symbolic regression: the best candidate seen at each complexity |
| At work | Of a job: its runner lives, which the held lock of the job directory shows. A job directory without a manifest belongs to a job at work or to an interrupted one |
| Artifact | A file that gefe writes or reads in one of its formats |
| Batch | The genotypes that a search proposes for evaluation at one time |
| Budget | The bound on the cost of one evaluation |
| Bundle | What a review hands over for one adopted candidate: a directory with a manifest that holds the rule, the decision, the evidence, the policy, test vectors and the events of the review. The digest of its manifest identifies it |
| Candidate | A solution that a search has produced. What a person reviews |
| Candidate identity | The digest that identifies a candidate: of its form, which for an expression is its canonical form. It says which expression, not which function |
| Canonical encoding | The byte form of values over which digests of content are taken |
| Canonical form | The form that one fixed procedure gives an expression: the exact rules, and one order of arguments and instructions. The form that is reported, validated and exported |
| Cap | A fixed maximum of the experiment command. No option changes it |
| Ceiling | The largest value of a limit that the code supports. No setting and no policy goes above it |
| Champion | The best valid individual a run has seen, by the order of the run. There is none until a valid individual has been seen |
| Check evaluation | A call to an evaluator that gefe makes to check it, and not for the search: for an answer that the caller stated, or a second time for a candidate. Counted by itself, and stated in every result |
| Check sample | The candidates of a batch that a driver of the library evaluates a second time: a fixed, small number at most in the first batch of a run, which is 8 as a provisional value, and one or none in each later batch |
| Collector | A part of the engine that is offered every evaluated individual and keeps some of them, within a bound that it states |
| Complexity | Of an expression: the number of operations, inputs and constants in it when written out in full. A shared part counts each time it is used |
| Condition | A structured part of a conditional adoption: where the rule applies, what it gives elsewhere, and the date to review by |
| Core layer | The crates that compute: no standard library, no `unsafe`, no third-party crate |
| Cost | Of evaluating a program: its number of instructions times the number of rows |
| Custom part | A part of a run that is code of the caller's own. A result records its name, and cannot record what it does |
| Data of a run | Every row that a run was given: the training set, the validation set and, where there is one, the test set. In a job: the file that the job file names. The held-out rows of a policy are not part of it |
| Declared domain | For each input of a problem, the interval in which a result is meant to be used. In governed execution the policy declares it. Gates check it, and every rule that leaves gefe carries it |
| Defined | Of a program on a row: every instruction yields a finite number |
| Definition | The part of a result that determines what is computed: version, generator, seed, problem, data, split, representation, operators, engine settings, candidate limits, history step |
| Derived candidate | A candidate made from another by a rewriting that is not exact. It has its own identity and is validated by itself |
| Direction | Whether an objective is minimized or maximized |
| Domain points | The finite set of points at which gates check a declared domain for one candidate: the ends of every interval, and points drawn from a stream of the candidate's identity |
| Domain rule | A statement about the result that a policy sets for the gate `rules`: its sign, that it does not decrease or does not increase as one input grows, or a bound within a part of the domain. Not a rule, which is what a bundle hands over |
| Driver | The code that asks a search for a batch, evaluates it, and tells the search the evaluations |
| Elite | An individual that a scheme carries into the next generation unchanged |
| Engine | The standard implementation of a search: population, selection, variation, replacement |
| Error | Why an operation of gefe cannot go on. Never a property of a candidate. A measure of error is always named in full, as in "mean squared error" |
| Evaluation | The judging of one candidate. Its outcome: a fitness, or a fault |
| Event | One entry in the records of a job, or one file of a review: what happened, with its number and the digest of the event before it |
| Evaluator | The part that judges a candidate. It declares the objectives |
| Exact | Of a simplification rule: its result is the same as its input on every row |
| Experiment | A run started by the experiment command |
| Fault | Why one candidate has no fitness. The run goes on |
| Fault in front | The fault that an evaluator gives a candidate by itself, without reaching the evaluator that it holds: for a genotype without a phenotype, or for one outside its space. A candidate with one is not taken for the check sample |
| File digest | The SHA-256 digest of the bytes of a file |
| Fitness | How good a candidate is: one finite number for each objective, checked when it is made |
| Front | Candidates of which none is better than another in every respect. In symbolic regression: a measure of error against complexity |
| Gate | One check that a candidate has to pass to count as validated. It has a name and a version |
| Generation | One round of a search: one batch asked for and told. Generation 0 is the initial population. How far a run has come is given as the number of its last completed generation |
| Generation limit | The number of the last generation that a run may complete |
| Generation report | What a search returns for each generation: counts, statistics, faults |
| Genotype | What the variation operators act on |
| Governed execution | Running a job with `gefe-job`: under a policy, with mandatory gates and linked records. It runs gefe's own parts only |
| Held-out rows | Rows that no search used and by which gefe chooses nothing, on which gates judge a candidate. In governed execution: the rows of a file that the policy names. A person who chooses between candidates or between jobs by them has used them for that choice |
| History | The generation reports that a run keeps: of generation 0, of every generation that is a multiple of the history step, and of the last one |
| Individual | A candidate as a member of a population, with the engine's record of it: identifier, generation of birth, parents, evaluation |
| Interrupted | Of a job directory: it has no manifest, and no runner is working in it. It is what a reader concludes; no job records it as a state |
| Invalid | Of an individual: it has a fault in place of a fitness |
| Isolated evaluation | Evaluation in a worker process. gefe can end an evaluation that does not return, and the run ends with it. A driver that a caller chooses. Planned as a milestone of its own |
| Job | One governed execution under a policy: admission, a search, and validation. Its records and its result are in a job directory |
| Limit | A value that a user sets and that bounds a run or a candidate. A limit on a size always has a value. A limit that only ends a search can be left unused, but for the generation limit |
| Manifest | The list of the files of a directory with their file digests. Written last; its presence means the directory is complete. In a job directory it names every file but the lock file, which is empty and which nobody reads |
| Mapping | The step from a genotype to its phenotype. It can fail |
| Metric | A number that describes a candidate and does not steer the search |
| Milestone | A whole state of the project that the plan names: it builds, it is tested and documented, and it has acceptance criteria. Not a release |
| Objective | A named quantity that a search optimizes, with a direction |
| Operation | One function of the expression language |
| Phase | The work of the plan up to one release. It is cut so that what is costly to change gets its first users early, and it is defined by the same seven points each time. There are seven, in the owner's order |
| Phenotype | What a genotype is mapped to, and what is evaluated. Where no mapping is given, the genotype is its own phenotype |
| Policy | What governed execution allows and requires for one problem: its maxima, the declared domain, the gates with their parameters, and the held-out rows. Meant to be written by someone other than the requester, which gefe cannot check. Identified by its digest, never by the name it gives itself |
| Policy digest | The SHA-256 digest of the bytes of a policy file. A policy is named together with it: when a job is started, when a review is opened, when a bundle is checked |
| Population | The individuals a search holds between two generations |
| Program | An expression in the form gefe evaluates: a list of instructions without jumps, and an output |
| Recommended | Of a candidate in a front: the one with the least value of the training measure of error on the validation set, and among equals the least complex. None where no candidate has such a value |
| Records | The events of a job or of a review together, each linked to the one before it by a digest. One entry is an event |
| Reference platform | The supported platform on which work starts, on which the deciding numbers of gefe are taken, and on which a gate that examines the code runs once: Linux on x86-64. It is not the only platform whose gates count ([ADR-0036](../adr/0036-platforms-and-rust-version.md)) |
| Residual risk | A risk that remains after the design has done what it can. The owner accepts it or does not, as lasting or for a time. The ledger of [Residual Risks](../project/residual-risks.md) holds them |
| Result | The artifact that describes one run |
| Result digest | The digest of what a run computed. Equal for two runs with the same definition that completed the same generation |
| Review | The recorded examination of the candidates of a job by people. It ends in verdicts, and it deploys nothing |
| Review sheet | What a reviewer is shown for one candidate before a verdict: how the result was produced, the policy, the state of the job and the status of its run, the formula, the metrics, and every gate with its report |
| Rule | What a bundle hands over: an expression, where it applies, and what it gives elsewhere. One definition, which answers for every input. Not a domain rule, which is what a gate checks |
| Run | One execution of a search, from its seed to its stop |
| Run layer | The crates that execute and record: drivers, artifacts, gates, reports, commands |
| Runner | The process that runs a job. It is the one writer of the job directory, and holds its lock for as long as it lives |
| Same | Of two programs: on every row, both undefined, or both defined with results equal as numbers |
| Scheme | How an engine forms the next population: `generational`, `plus`, `comma` |
| Search | Anything that proposes batches of genotypes and is told their evaluations |
| Seed | The 64-bit number from which every random choice of a search is derived |
| Seen | Of a stop request: a read of the search or of validation found it set. A request takes effect then, or not at all |
| Slot | The position of an individual in a batch |
| Sort | The kind of a value in the expression language: a number or a truth value. In typed trees: the kind a place requires |
| Split seed | The 64-bit number from which the assignment of rows to sets is derived. A setting of its own, apart from the seed |
| Stop request | A request from outside to end a run or a job at the next point at which gefe looks for one, keeping what is complete. For a job: a file beside the job directory |
| Stated answer | What a caller says an evaluator has to give: a candidate with its value, or two candidates with their order. A run checks the stated answers before its first generation |
| Stress run | A run of gefe's own that sets one limit on a size to its ceiling, and every other setting to its default, or to the least value at which that ceiling is reached. The ceiling of a size is a value at which such a run has ended within its allowance. |
| Stream | A sequence of random values that belongs to one logical unit of a run |
| Symbol | An entry of the table from which trees are built: an operation, an input or a constant |
| System fault | Why a run cannot go on. It ends the run with an error, and no result is given |
| Tamper-evident | Of records: a change shows to anyone who kept the digest of the manifest. It does not mean that a change is impossible |
| Test vector | In a bundle: an input with the answer that the rule gives there, as the exact bits of a number or as `no_answer` |
| Trusted | gefe relies on it and cannot enforce it. Where gefe checks a part of it, as it does with what an evaluator returns, the check is a help against a mistake and is named as such. The word never means "checked" |
| Undefined | Of a program on a row: some instruction yields a value that is not a finite number |
| Unit of work | A change within a milestone that is handed over and reviewed by itself, and leaves the project whole |
| Valid | Of an individual: it has a fitness |
| Validated | Of a candidate: it passed every gate that was set for it, which its validation record shows gate by gate. Outputs that say "validated" name the policy and the gates |
| Validation record | For one candidate: the outcome and the report of every gate, with who produced the record, and with the domain and the held-out rows where it holds a gate that reads them. A record of a job or of a review names the policy, by its digest. Whole, or absent |
| Validation set | Rows of data kept from the search and used to compare candidates afterwards. Not to be confused with validation by gates |
| Variation | Making a child genotype from parent genotypes: crossover, mutation, or both |
| Verdict | The recorded decision of a reviewer on one candidate |
| Verified | Of a job directory: it holds exactly the files that its manifest names and the lock file, each named file has the digest given and is a valid document of its format, its events are linked without a gap from a first that names the request and the policy, its files are those of the state in which the job ended, and for a job with a result the validation records in the result are those in the events, and name the policy of the first event as the result does. Of a bundle: it holds exactly the files that its manifest names, each with the digest given. Of a review: its events are linked, the first names the job and the policy, and every validation record that the review produced names that policy. It says that the files agree with each other. It does not say who made them, or that the job came to a result |
| Version line | The first two numbers of a release, such as `0.3`: releases of one line compute the same results, only the latest line gets fixes, and a build between two releases has its whole version text as its line |
| Worker | A thread that evaluates a part of a batch, in the driver on threads. In a public name, an identifier, an output and the reference it is never short for a worker process |
| Worker process | A process in which isolated evaluation runs an evaluator. Written in both words wherever a name or an output is fixed |

"Score" is not a term of gefe.

## Closed lists

Each list is part of the persistent formats. Adding or changing an identifier is a format change.

### Stop reasons

| Identifier | The run ended because |
|---|---|
| `target_reached` | The champion reached the target value |
| `search_ended` | The search had no further generation: it ended by a plan of its own, or completed the generation with the largest number |
| `generation_limit` | The generation limit was reached |
| `evaluation_limit` | The next batch would exceed the evaluation limit |
| `stagnation` | The champion did not improve for the set number of generations |
| `cancelled` | A stop was requested from outside |
| `time_limit` | The time limit passed |

### Run statuses

| Identifier | Meaning |
|---|---|
| `completed` | The run ended by itself: by a limit that it counts, or because its search had no further generation. One of the first five stop reasons |
| `stopped` | gefe ended the run before its search ended, on a stop request or by a limit that the run does not count: `cancelled` or `time_limit`. Where it ends does not follow from the definition and the counted limits alone. Its result is valid as far as it goes |

A run that a system fault ended has no status and no result.

The two statuses answer one question: whether the run ended by itself, at a place that follows from its definition and its counted limits alone. A stop reason that a later format adds has one of the two, and no third status is added ([ADR-0050](../adr/0050-room-for-isolated-evaluation.md), [ADR-0051](../adr/0051-an-evaluation-that-was-ended.md)).

### Fault kinds

| Identifier | The candidate has no fitness because |
|---|---|
| `mapping` | Its genotype has no phenotype |
| `undefined` | Its evaluation met a value that is not a finite number |
| `budget` | Its evaluation would cost more than the budget |
| `limit` | It is larger than a size limit |
| `infeasible` | It is outside what the problem allows: outside its search space, or refused by a constraint of the evaluator |

A fault is to follow from the candidate and the definition alone: the same candidate under the same definition has the same fault on every machine. gefe's own parts keep this, and an evaluator of the caller's own is trusted to. An evaluation that is ended, for its time, for its memory or because its process died, ends its run, and is never counted under one of these kinds ([ADR-0050](../adr/0050-room-for-isolated-evaluation.md)). A run that goes on past such a candidate is deferred, and comes only by a decision of the owner, under the four conditions of [ADR-0051](../adr/0051-an-evaluation-that-was-ended.md).

### Gate outcomes

| Identifier | Meaning |
|---|---|
| `pass` | The gate was run, and the candidate passed |
| `fail` | The gate was run, and the candidate did not pass |
| `not_run` | The gate was not run, because a gate it depends on did not pass. The record names that gate |

### Job states

| Identifier | Meaning |
|---|---|
| `rejected` | The request did not pass admission. Nothing ran |
| `admitted` | The request is within the policy |
| `running` | The search is going |
| `validating` | The search has ended, and the gates are running |
| `completed` | The search ended by itself: by a limit that it counts, or because it had no further generation. Every candidate has its validation record |
| `stopped` | The job was ended by its time limit or on a stop request. By `time_limit`: the time limit ended the search, and the gates then ran on every candidate. By `cancelled`: a stop request was seen, during the search or during validation |
| `failed` | A system fault |

The state of a job is not the status of its run. A job can be `stopped` after a run that `completed`: a stop request ended its validation. A result holds the status of the run, and the records hold the state of the job with what ended it. A job that is at work is in the state that its last event names; a job directory without a manifest in which no runner is at work reads as interrupted, which is no state.

### How a result was produced

| Identifier | Meaning |
|---|---|
| `library` | Through the Rust API. The caller set the limits |
| `experiment` | By the experiment command, within its caps |
| `job` | By governed execution, under the policy whose digest the result names |

The identifier is what a result file says about itself. It is not evidence of how the file came to be.

### Who produced a validation record

| Identifier | Meaning | Names a policy |
|---|---|---|
| `library` | Through the Rust API, when the caller asked for validation. The caller set the gates and their parameters | No |
| `experiment` | By the experiment command, with its preset gates | No |
| `job` | By governed execution, with the gates of the policy of the job | By its digest |
| `review` | By a review of a job, with the gates of the policy of that job | By its digest |

The first three are the identifiers of the list above, with the same meaning. A record in a result has the producer of the result. A record names a policy only in the forms `job` and `review`, and nothing stands in that place in the other two ([ADR-0049](../adr/0049-the-validation-record-outside-a-job.md)).

### Candidate forms

| Identifier | The candidate is |
|---|---|
| `expression` | A program in canonical form, with the names of its inputs |
| `reals` | A real vector |
| `integers` | An integer vector |
| `bits` | A bit string |
| `permutation` | A permutation |

### Gates

In the order in which they run.

| Identifier | Checks |
|---|---|
| `structure` | The recorded form is a valid candidate within its limits, and its identity is the digest of that form |
| `defined` | The result is a finite number on every row of the data of the run, on every held-out row, and at every domain point |
| `range` | The result lies within the range of the output that the policy gives, on the same rows and points |
| `rules` | The domain rules that the policy states, at the domain points |
| `holdout` | The named measure of error on the held-out rows is at most a given value, and at most a given multiple of its value on the training set |
| `outliers` | On the held-out rows, the largest absolute error of a row, and the share of rows with an absolute error above a given value, are within their bounds |
| `extrapolation` | At points on a margin around the declared domain, the result is finite and within a given range |

### Review verdicts

| Identifier | Meaning |
|---|---|
| `adopted` | The candidate is accepted for the declared domain |
| `adopted_with_conditions` | The candidate is accepted for a narrower domain, until a date |
| `sent_back` | The candidate is not accepted as it is. The rationale says what a next search or an edit should do differently, and a person carries it there |
| `declined` | The candidate is not accepted |

### Review states

A review state is read from the events of a review. It is never stored.

| Identifier | Meaning |
|---|---|
| `unreviewed` | No verdict has been given |
| `adopted`, `adopted_with_conditions`, `sent_back`, `declined` | The last verdict |
| `expired` | The last verdict is `adopted_with_conditions`, and its date to review by has passed on the date given |

### Review events

| Identifier | Meaning |
|---|---|
| `opened` | A review of a job was started |
| `note` | A remark on one candidate or on several |
| `edited` | A person derived a new candidate from another |
| `gates_run` | The review produced a validation record |
| `verdict` | A verdict was given |
| `exported` | An export wrote the files of a bundle and went on to write its manifest. The event names the bundle by the digest of that manifest |

### Origin of a candidate

| Identifier | Meaning |
|---|---|
| `search` | Found by a search |
| `edited` | Changed by a person. It has an identity of its own, no rank from the search, and is validated by itself |

A candidate made by a rewriting that is not exact is a derived candidate ([ADR-0010](../adr/0010-expression-language.md)). Its identifier is added when that step is built.

### What a rule gives where it does not apply

The field `otherwise` of a rule holds a number, or this identifier.

| Identifier | Meaning |
|---|---|
| `no_answer` | The rule gives no value here. The receiving system goes on as it did before the rule |
