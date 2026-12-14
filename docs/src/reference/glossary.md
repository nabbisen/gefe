# Glossary

This glossary is normative ([ADR-0003](../adr/0003-vocabulary.md)). The API, the commands, the artifacts, the reports, the viewer and the documentation use each term in the meaning given here, and in no other. A term is added or changed through an ADR.

Identifiers in `code form` are the fixed values that machines read. They are never translated.

## Terms

| Term | Meaning |
|---|---|
| Adapter | A program that offers governed execution over another interface. None is scheduled |
| Archive | A bounded store of candidates kept beside a search. In symbolic regression: the best candidate seen at each complexity |
| Artifact | A file that gefe writes or reads in one of its formats |
| Batch | The genotypes that a search proposes for evaluation at one time |
| Budget | The bound on the cost of one evaluation |
| Candidate | A solution that a search has produced. What a person reviews |
| Candidate identity | The digest that identifies a candidate: of its form, which for an expression is its canonical form. It says which expression, not which function |
| Canonical encoding | The byte form of values over which digests of content are taken |
| Canonical form | The form that one fixed procedure gives an expression: the exact rules, and one order of arguments and instructions. The form that is reported, validated and exported |
| Cap | A fixed maximum of the experiment command. No option changes it |
| Champion | The best valid individual a run has seen, by the order of the run. There is none until a valid individual has been seen |
| Collector | A part of the engine that is offered every evaluated individual and keeps some of them, within a bound that it states |
| Complexity | Of an expression: the number of operations, inputs and constants in it when written out in full. A shared part counts each time it is used |
| Core layer | The crates that compute: no standard library, no `unsafe`, no third-party crate |
| Cost | Of evaluating a program: its number of instructions times the number of rows |
| Custom part | A part of a run that is code of the caller's own. A result records its name, and cannot record what it does |
| Defined | Of a program on a row: every instruction yields a finite number |
| Definition | The part of a result that determines what is computed: version, generator, seed, problem, data, split, representation, operators, engine settings, candidate limits, history step |
| Derived candidate | A candidate made from another by a rewriting that is not exact. It has its own identity and is validated by itself |
| Direction | Whether an objective is minimized or maximized |
| Driver | The code that asks a search for a batch, evaluates it, and tells the search the evaluations |
| Elite | An individual that a scheme carries into the next generation unchanged |
| Engine | The standard implementation of a search: population, selection, variation, replacement |
| Error | Why an operation of gefe cannot go on. Never a property of a candidate. A measure of error is always named in full, as in "mean squared error" |
| Evaluation | The judging of one candidate. Its outcome: a fitness, or a fault |
| Evaluator | The part that judges a candidate. It declares the objectives |
| Exact | Of a simplification rule: its result is the same as its input on every row |
| Experiment | A run started by the experiment command |
| Fault | Why one candidate has no fitness. The run goes on |
| File digest | The SHA-256 digest of the bytes of a file |
| Fitness | How good a candidate is: one finite number for each objective, checked when it is made |
| Front | Candidates of which none is better than another in every respect. In symbolic regression: error against complexity |
| Gate | One check that a candidate has to pass to count as validated |
| Generation | One round of a search: one batch asked for and told. Generation 0 is the initial population. How far a run has come is given as the number of its last completed generation |
| Generation limit | The number of the last generation that a run may complete |
| Generation report | What a search returns for each generation: counts, statistics, faults |
| Genotype | What the variation operators act on |
| History | The generation reports that a run keeps: of generation 0, of every generation that is a multiple of the history step, and of the last one |
| Individual | A candidate as a member of a population, with the engine's record of it: identifier, generation of birth, parents, evaluation |
| Invalid | Of an individual: it has a fault in place of a fitness |
| Job | A run under a policy |
| Limit | A bound that a user sets, on a run or on a candidate |
| Manifest | The list of the files of a directory with their file digests. Written last; its presence means the directory is complete |
| Mapping | The step from a genotype to its phenotype. It can fail |
| Metric | A number that describes a candidate and does not steer the search |
| Objective | A named quantity that a search optimizes, with a direction |
| Operation | One function of the expression language |
| Phenotype | What a genotype is mapped to, and what is evaluated. Where no mapping is given, the genotype is its own phenotype |
| Policy | The bounds within which governed execution admits a job |
| Population | The individuals a search holds between two generations |
| Program | An expression in the form gefe evaluates: a list of instructions without jumps, and an output |
| Recommended | Of a candidate in a front: the one with the least error on the validation set |
| Record | One entry in the linked log of a job or of a review |
| Result | The artifact that describes one run |
| Result digest | The digest of what a run computed. Equal for two runs with the same definition that completed the same generation |
| Run | One execution of a search, from its seed to its stop |
| Run layer | The crates that execute and record: drivers, artifacts, gates, reports, commands |
| Same | Of two programs: on every row, both undefined, or both defined with results equal as numbers |
| Scheme | How an engine forms the next population: `generational`, `plus`, `comma` |
| Search | Anything that proposes batches of genotypes and is told their evaluations |
| Seed | The 64-bit number from which every random choice of a search is derived |
| Slot | The position of an individual in a batch |
| Sort | The kind of a value in the expression language: a number or a truth value. In typed trees: the kind a place requires |
| Split seed | The 64-bit number from which the assignment of rows to sets is derived. A setting of its own, apart from the seed |
| Stop request | A request from outside to end a run or a job at its next checkpoint, keeping what is complete |
| Stream | A sequence of random values that belongs to one logical unit of a run |
| Symbol | An entry of the table from which trees are built: an operation, an input or a constant |
| System fault | Why a run cannot go on. It ends the run with an error, and no result is given |
| Undefined | Of a program on a row: some instruction yields a value that is not a finite number |
| Valid | Of an individual: it has a fitness |
| Validated | Of a candidate: it passed every gate that was set for it. Outputs that say "validated" name the gates |
| Validation set | Rows of data kept from the search and used to compare candidates afterwards. Not to be confused with validation by gates |
| Variation | Making a child genotype from parent genotypes: crossover, mutation, or both |

"Score" is not a term of gefe.

## Closed lists

Each list is part of the persistent formats. Adding or changing an identifier is a format change.

### Stop reasons

| Identifier | The run ended because |
|---|---|
| `target_reached` | The champion reached the target value |
| `generation_limit` | The generation limit was reached |
| `evaluation_limit` | The next batch would exceed the evaluation limit |
| `stagnation` | The champion did not improve for the set number of generations |
| `cancelled` | A stop was requested from outside |
| `time_limit` | The time limit passed |

### Run statuses

| Identifier | Meaning |
|---|---|
| `completed` | The run ended by a limit it counts itself: one of the first four stop reasons |
| `stopped` | The run was ended from outside: `cancelled` or `time_limit`. Its result is valid as far as it goes |

A run that a system fault ended has no status and no result.

### Fault kinds

| Identifier | The candidate has no fitness because |
|---|---|
| `mapping` | Its genotype has no phenotype |
| `undefined` | Its evaluation met a value that is not a finite number |
| `budget` | Its evaluation would cost more than the budget |
| `limit` | It is larger than a size limit |
| `infeasible` | It is outside what the problem allows: outside its search space, or refused by a constraint of the evaluator |

### Gate outcomes

| Identifier | Meaning |
|---|---|
| `pass` | The gate was run, and the candidate passed |
| `fail` | The gate was run, and the candidate did not pass |
| `not_run` | The gate was not run. The record says why |

### Job states

| Identifier | Meaning |
|---|---|
| `rejected` | The request did not pass admission. Nothing ran |
| `admitted` | The request is within the policy |
| `running` | The search is going |
| `validating` | The search has ended, and the gates are running |
| `completed` | The search ended by a limit that it counts, and every candidate has its validation record |
| `stopped` | The job was ended from outside, by its time limit or by a stop request, during the search or during validation |
| `failed` | A system fault |

### How a result was produced

| Identifier | Meaning |
|---|---|
| `library` | Through the Rust API. The caller set the bounds |
| `experiment` | By the experiment command, within its caps |
| `job` | By governed execution, under the policy whose digest the result names |

The identifier is what a result file says about itself. It is not evidence of how the file came to be.

### Candidate forms

| Identifier | The candidate is |
|---|---|
| `expression` | A program in canonical form, with the names of its inputs |
| `reals` | A real vector |
| `integers` | An integer vector |
| `bits` | A bit string |
| `permutation` | A permutation |

### Review words

The words for review verdicts and for the states of a reviewed candidate are defined in stage S3 (ADR-0025).
