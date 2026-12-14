# Deferred Functionality

*Part of the [Architecture](architecture.md), stage S2. Status: proposed.*

This page lists what the architecture leaves out of the first design on purpose. For each item it says why, and what in the design keeps the item possible without a redesign.

"Deferred" is not "scheduled later". Stage S4 decides whether and when an item is planned, and the owner authorizes the plan. An item that the owner has excluded is a non-goal, and is listed in [Requirements](../project/requirements.md#non-goals), not here.

## Search

| Item | Requirement | Why not now | What keeps it possible |
|---|---|---|---|
| Checkpoint and resume | ENG-18, CLI-14 | No owner direction asks for it, and a run can already be repeated exactly from its definition and a count | Random streams are derived from seed, generation and slot, so a checkpoint needs the population and the counters, and no generator state |
| Engines that select by dominance | GA-09 | A second engine before the first is proven | The search protocol; the function for non-dominated sets; objectives that already come as a list |
| Other search methods: evolution strategies with self-adaptation, differential evolution, hill climbing, exhaustive search, island models | GA-08, GA-09 | The owner's order starts with a GA foundation | Each is an implementation of the search protocol in a crate of its own. Drivers, artifacts and commands do not change |
| Further selection and survival policies | GA-06 | The first set is small: tournament selection and three schemes | Selection is a trait; a scheme is a variant |
| Adaptive rates, population resets | GA-07, GA-10 | Each needs evidence of benefit | The engine owns its parts. A built-in form would be an engine setting, and access to a part between two generations would be one method of the engine |
| Parallel variation | — | Evaluation dominates the problems gefe targets first | Every child has its own stream, so making children on several threads would not change results |
| Evaluation with noise | — | It conflicts with "the same candidate, the same fitness", which results and digests rely on | A key for the caller's own use is reserved in the derivation of streams |
| Reuse of evaluations, buffer recycling and other optimizations | ENG-19 | Each needs a measurement first | Reuse of evaluations is internal to the engine and the drivers. Working memory that outlives one evaluation belongs to a worker, so it would arrive as a second evaluator trait beside the first |
| A typed way for a user's evaluator to end a run | — | No built-in evaluator needs one, and it would add an error type to every evaluator | A panic ends the run today. The second evaluator trait could return an error |

## Representations

| Item | Requirement | Why not now | What keeps it possible |
|---|---|---|---|
| Sorts of the user's own in tree GP | GP-11 | No requirement in the baseline needs it | The tree storage carries sorts from the start |
| Grammatical evolution | — | Its mapping has weak locality, and derivation trees meet the requirement | The mapping trait allows a mapping that fails |
| Conditional skips in linear GP | — | They make the cost of a program depend on its data | The choice operation of the language |
| Further operators for the Cartesian form; forms beyond feed-forward | GP-18, GP-19 | Point mutation and the plus scheme are the working minimum | Operators are added to the module. A graph with cycles would need a bound on iteration, which the language does not have |
| Further GA genotypes: mixed bounds, finite alphabets | GA-03 | The first set is four genotypes | A new genotype is a type and its operators |
| Operations beyond the first sets | GP-10 | Each operation is admitted under five rules, with tests against the reference | The enumeration of operations can grow; artifacts name operations by identifier |
| A second float type | — | It would double the test surface of every numeric rule | Nothing. This would be a redesign, and is listed so that the cost is known |
| The processor's square root | — | Not reachable today within the rules of the core layer | Results are identical, so adopting it changes no result |

## Symbolic regression

| Item | Requirement | Why not now | What keeps it possible |
|---|---|---|---|
| Fitted coefficients: linear scaling, least squares, numeric optimization | — | They change what a candidate is, and the gain should be measured first | The problem type owns the definition of error. A fitted coefficient would be part of the candidate's shown form |
| A weighted penalty on size | GP-04 | Hard limits and priority order are exact; a weight is a setting to tune | It would be another error measure of the problem type |
| Algebraic rewriting | SR-06 | Not exact in floating point | It is designed as an explicit step that makes a derived candidate; the step itself is scheduled with the review functions |
| Other error measures as the steering objective | EVL-08 | The mean squared error is the first | The steering measure is a setting of the problem type |
| JSON data input; missing values | SR-02 | CSV is what every tool writes; a missing value needs a policy for filling or dropping | A second reader would produce the same table type |
| Benchmark sets | SR-09 | Third-party data needs a license check | Stage S4 (Q-35) |

## Observation and records

| Item | Requirement | Why not now | What keeps it possible |
|---|---|---|---|
| Measured memory use | TEL-02 | No portable way without platform calls | The bounds on memory are stated by the design; a measurement would be a field of the environment part |
| Diversity measured on genotypes | TEL-01 | It needs a distance for each representation | The report can gain a field; the format version changes with it |
| Full ancestry of a candidate | TEL-07 | Unbounded in the number of generations | Parents are recorded for each individual; a bounded lineage could be kept by a collector |
| Telemetry backends | TEL-06 | The libraries are silent by decision | The progress file is the point of connection |
| A schema in a schema language | ART-04 | The reference and the sample files define the format | A schema file can be generated from the reference later |
| GP genotypes in results | GP-06 | A result holds the candidate's form, which is what is reviewed | Needed for checkpoints, and added with them |
| Result files for genotype types of the user's own | — | A result needs a form that every reader knows | The list of candidate forms can grow with a format version. Until then, such a run returns Rust values |

## Execution and interfaces

| Item | Requirement | Why not now | What keeps it possible |
|---|---|---|---|
| A daemon; HTTP and MCP adapters | INT-07, INT-02 to INT-05, INT-08 | The owner's decision D-04 | An adapter is a crate and a binary over `gefe-job`. Jobs are already driven through files |
| Isolation of a user's evaluator in a process or a sandbox | EVL-06, JOB-08 | The owner's decision D-08 is open | The job runner is one function over files, so it can be started in a child process |
| Several jobs, queues, priorities | — | One job per process is enough for a local command | The job directory is self-contained |
| Graceful handling of an interrupt signal | — | It needs platform code or `unsafe` | The stop handle and the stop request of a job exist, and a signal would only set them. Until then, a supervising program stops a job through its request file |
| Column names beyond ASCII identifiers | — | Names that are safe inside a formula need tables of letters that look alike | The rule is one function, shared by the reader and the data set |
| Live progress in the viewer | VIS-17 | The viewer comes last | The progress file |
| The interactive viewer's technology | VIS-18 | The owner's decision D-10 | Artifacts are the contract, and reports without a display come first |
| Splitting `gefe-job` into a library and a command | — | No adapter exists yet | The package boundary can move without changing the job model |
| A promise for embedded platforms | QLT-09 | The owner's decision D-06 | The core layer already builds without the standard library |
| Benchmarks and performance targets | VER-16, QLT-01 | Stage S4 (Q-35) | — |

## Not deferred: declined

Two rows of the requirements are declined, and are not on this page for a later decision: language bindings (INT-09) and a test for monotonic improvement (VER-18). This stage declines a third: a graph library and neural architectures (GP-20, [ADR-0012](../adr/0012-linear-grammar-graph-gp.md)).
