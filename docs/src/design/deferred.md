# Deferred Functionality

*Part of the [Architecture](architecture.md), stage S2, with the items of stages S3 and S4. Status: proposed.*

This page lists what the architecture leaves out of the first design on purpose. For each item it says why, and what in the design keeps the item possible without a redesign.

"Deferred" is not "scheduled later". No item on this page is in a milestone of the [Implementation Plan](../project/implementation-plan.md). An item enters the plan by a decision, and the owner authorizes the plan. An item that the owner has excluded is a non-goal, and is listed in [Requirements](../project/requirements.md#non-goals), not here.

## Search

| Item | Requirement | Why not now | What keeps it possible |
|---|---|---|---|
| Checkpoint and resume | ENG-18, CLI-14 | No owner direction asks for it, and a run can already be repeated exactly from its definition and a count | Random streams are derived from seed, generation and slot, so a checkpoint needs the population and the counters, and no generator state |
| A run that goes on past an evaluation that isolated evaluation ended, without that candidate | EVL-06 | Until a design of it exists, such an evaluation ends its run: the same definition would otherwise give other results on a slower machine. The need is real where an evaluator cannot count its cost, and a clock in the user's own evaluator is the unguarded way to meet it | The formats reserve nothing and forbid nothing: a later version adds a name and a list. It comes only by a decision of the owner, and under four conditions: the caller chooses it and the definition names it; it has a name of its own and is never counted under a kind of fault of today; the result records each candidate that was passed over; and the result says that it cannot be repeated from its definition alone ([ADR-0051](../adr/0051-an-evaluation-that-was-ended.md)) |
| Engines that select by dominance | GA-09 | A second engine before the first is proven | The search protocol; the function for non-dominated sets; objectives that already come as a list |
| Other search methods: evolution strategies with self-adaptation, differential evolution, hill climbing, exhaustive search, island models | GA-08, GA-09 | The owner's order starts with a GA foundation | Each is an implementation of the search protocol in a crate of its own. Drivers, artifacts and commands do not change. An island model fits as one search whose islands exchange individuals that the search itself evaluated. Individuals that were evaluated outside the search are against a rule of the protocol, which would have to be changed first |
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
| Algebraic rewriting | SR-06 | Not exact in floating point | It is designed as an explicit step that makes a derived candidate, in the way an edit of a review does. The step itself is in no milestone |
| Other error measures as the steering objective | EVL-08 | The mean squared error is the first | The steering measure is a setting of the problem type |
| JSON data input; missing values | SR-02 | CSV is what every tool writes; a missing value needs a policy for filling or dropping | A second reader would produce the same table type |
| Data sets from third parties; sets for boolean synthesis and classification | SR-09 | Third-party data needs a license check. The first problems are formulas, with data generated from a seed ([ADR-0032](../adr/0032-measurement-and-allowances.md)) | A data set enters by an ADR that states its license |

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
| Isolation of a user's evaluator in a process | EVL-06, JOB-08 | No longer only deferred: it is a milestone of the plan, by the owner's decision D-08 of 2026-12-15 ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)). Its design is the questions Q-45 and Q-46. A sandbox inside the process stays out | The job runner is one function over files, so it can be started in a child process |
| Several jobs, queues, priorities | — | One job per process is enough for a local command | The job directory is self-contained |
| Graceful handling of an interrupt signal | — | It needs platform code or `unsafe`. A job that a signal ends is lost, and its directory reads as interrupted ([ADR-0026](../adr/0026-audit-integrity.md)) | The stop handle and the stop request of a job exist, and a signal would only set them. Until then, a supervising program stops a job through its request file |
| Column names beyond ASCII identifiers | — | Names that are safe inside a formula need tables of letters that look alike | The rule is one function, shared by the reader and the data set |
| Live progress in the viewer | VIS-17 | The viewer comes last | The progress file |
| The interactive viewer's technology | VIS-18 | The owner's decision D-10 | Artifacts are the contract, and reports without a display come first |
| Splitting `gefe-job` into a library and a command | — | No adapter exists yet | The package boundary can move without changing the job model |
| A promise for embedded platforms | QLT-09 | The owner's decision D-06 | The core layer already builds without the standard library |
| Counts of allocations, and populations up to 100,000, in benchmarks | VER-16 | Benchmarks come with every milestone, for what the milestone builds ([ADR-0032](../adr/0032-measurement-and-allowances.md)). These two measurements wait for a need | The harness runs any workload |

## Governed execution, review and handoff

Added in stage S3, with the records that leave each item out.

| Item | Requirement | Why not now | What keeps it possible |
|---|---|---|---|
| A governed job with code of the user's own: a fitness function, an operator, a gate | EVL-06, JOB-08, SAF-29 | With such a part in its process, a job can promise none of what it promises ([ADR-0021](../adr/0021-trust-boundaries.md)). It needs isolation, which the plan has as a milestone of its own, by the owner's decision D-08 ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)). What such a job then promises is part of question Q-45. Until then such a search runs through the Rust API | The job runner is one function over files. An evaluator in a separate process would return fitness values, which are data |
| A proof that a rule is defined and in range on its whole domain | — | Interval evaluation of every operation is a body of work of its own. Gates check at domain points, and say how many ([ADR-0024](../adr/0024-validation-gates.md)) | Gates have names and versions, so one that proves can be added. A rule already answers `otherwise` where its expression is undefined |
| A second expression where a rule does not apply | REV-20 | A fallback that is itself a formula needs its own validation and its own review ([ADR-0025](../adr/0025-review-model.md)) | `otherwise` holds a number or an identifier from a closed list. A further kind is a new version of the format |
| The measure of error on the held-out rows, computed again on receipt | REV-19 | The receiving side often has no data. The check on receipt runs the gates that need none, and says which results it only read ([ADR-0027](../adr/0027-handoff.md)) | A bundle names the rows by digest. A receiver who has them can run the job again, with the gefe version that made it, and compare the result digests |
| Review and handoff of a candidate that is not an expression: a vector, a bit string, a permutation | — | A rule that leaves gefe is an expression with the domain in which it applies, and every part of a review serves that: the edit as text, the gates on a domain, the conditions, the test vectors. Such a job is verified, shown and compared by `gefe-job` ([ADR-0025](../adr/0025-review-model.md)) | A candidate has a form and an identity in every result. A review of another form would be a further kind of rule, with gates and a handoff of its own |
| Signatures; a ledger across jobs; a register of reviews, or a count of the jobs under one policy | REV-22, REV-24 | gefe holds no key, and a job is its directory ([ADR-0026](../adr/0026-audit-integrity.md)) | The digest of a manifest is one value to sign, to register or to send elsewhere |
| Computing again with another gefe version: `repeat` of a result, every command of a review, the check on receipt, and the comparison of two jobs of different versions | — | A result can differ between versions, and a difference would read as a fault ([ADR-0026](../adr/0026-audit-integrity.md)). Releases of one version line count as the same, for computing again and for the comparison of two jobs ([ADR-0034](../adr/0034-releases-and-distribution.md)). Across lines, both stay out. A review and a bundle have no command that reads them with a release of another line | The version line of gefe is in every definition. A job directory and a lone result are read by their format versions, whatever made them |
| A pull request or a ticket made by gefe | REV-18 | gefe talks to no other system ([ADR-0027](../adr/0027-handoff.md)) | The bundle is a directory. An organization's own tools make either from it |
| Several reviewers for one verdict; roles | REV-26 | A name is recorded as stated, and authority lives in the receiving system ([ADR-0025](../adr/0025-review-model.md)) | Every event names its reviewer. A rule over several events would be a rule of the library |
| Review in the viewer | VIS-18 | The owner's decision D-10 | Every rule of review is in the library `gefe-review`. The command is its first interface, and the viewer would be a second |

## Not deferred: declined

Two rows of the requirements are declined, and are not on this page for a later decision: language bindings (INT-09) and a test for monotonic improvement (VER-18). This stage declines a third: a graph library and neural architectures (GP-20, [ADR-0012](../adr/0012-linear-grammar-graph-gp.md)).

## Releases and distribution

Added in stage S4, with the records that leave each item out.

| Item | Requirement | Why not now | What keeps it possible |
|---|---|---|---|
| Prebuilt programs and container images | CLI-12 | Each needs a decision on how it is built, by whom, and how a user checks that it is the released one ([ADR-0034](../adr/0034-releases-and-distribution.md)) | A release is a tag, and each command builds from it with one step |
| A hosted copy of the book | — | Hosting is a publication, and needs the owner's authorization ([ADR-0034](../adr/0034-releases-and-distribution.md)) | The book is readable in the repository, and builds with one command |
| A comparison of results across version lines, and fixes for an older line | — | The promise covers one line, and only the latest line gets fixes. A third outcome beside "equal" and "different" is easily misread ([ADR-0034](../adr/0034-releases-and-distribution.md)) | A result names its line, and the parts that its digest covers are listed |
| A check of API compatibility between releases | — | Before version 1.0 the API may change with every minor release ([ADR-0033](../adr/0033-ci-and-gates.md)) | One version for all crates, and one library that users depend on |
| Benchmarks of single operations in nanoseconds | — | The harness of gefe's own measures whole operations of milliseconds or more ([ADR-0032](../adr/0032-measurement-and-allowances.md)) | The benchmark package is not published, and can take another harness by an ADR |
