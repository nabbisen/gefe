# Testing Strategy

*Stage S3, security and quality foundations. Status: decided by the architect in [ADR-0028](../adr/0028-testing-strategy.md). No test exists yet, because no code exists. This page says what will be tested, how, and what tests cannot show.*

The owner asks for a strategy centered on five kinds of test, and for the limits of testing and the remaining risks to be stated. This page has both. It is written for the people who will write the tests, and for the people who have to decide how far to trust a green result.

## Principles

1. **Tests are derived from the design**, not from the code (PRN-06). An invariant is written in a design page first. A test names the invariant it checks.
2. **Expected values come from a reference, never from memory.** The table of references is below.
3. **A test is a function of its inputs.** No clock, no network, no locale, no dependence on the order of threads.
4. **A random test can be repeated.** It prints its seed, and failing cases are kept in the repository.
5. **Evidence is output** (CON-12). "Passed" is said with the command and its summary. What was not run is listed as not run.
6. **A defect becomes a test** before it is fixed.

## The five kinds

### Property-based tests

A property is an invariant that has to hold for every input a generator can produce. They are the main means, because the inputs that break an evolutionary system are the ones nobody writes down by hand: the deepest tree, the empty population, the value that is almost zero.

| Crate | Properties |
|---|---|
| `gefe-math` | A function returns the same bits as its reference on generated arguments, with the special values and the boundaries of its domain included. The check of the floating-point environment decides rightly for every set of values it could meet |
| `gefe-core` | The order on fitness is total: every two values compare, and comparison is antisymmetric and transitive. Negative zero equals zero. A fitness never holds a value that is not finite. A bounded draw is below its bound, for every bound. A derived stream depends on its label only. A shuffle is a permutation |
| `gefe-engine` | The twelve invariants of the [Core Model](core-model.md): among them, the champion never worsens, the evaluation limit is never exceeded, a stopped run equals a run limited to the same generation, a collector is offered every evaluated individual once, and the state held does not grow with generations. A wrong call of the protocol is refused and changes nothing |
| `gefe-ga` | Every genotype that an initializer or an operator of gefe returns lies in its search space. A permutation stays a permutation. A genotype outside its space is never evaluated |
| `gefe-expr` | A program that the constructor accepts evaluates without a panic on any input. The cost charged is the cost computed beforehand. The canonical form computes the same as the raw form on generated inputs, special values included. Canonical form is stable: applying the procedure again changes nothing. The promises of the canonical form hold for every pair it is promised for. A program read back from its structured form or its text is the same program. Equal programs have equal identities |
| `gefe-gp` | Every tree, instruction sequence, derivation and grid that an initializer or an operator returns is within its limits and well formed. A configuration is refused exactly when its smallest candidate does not fit. Mapping to a program succeeds or returns a fault; it never panics. No operation recurses |
| `gefe-sr` | A split is a partition of the rows, and depends only on the split seed. A metric equals its definition computed the slow way. A front holds no entry that another dominates, and does not depend on the order in which candidates were offered. Each gate check agrees with a direct statement of its rule on small cases |
| `gefe-artifact` | A reader never panics and never allocates beyond its limits, whatever the bytes. A document that is written and read back is the same value. Whatever gefe writes, its reader accepts. The canonical encoding is one-to-one: different values give different bytes. A digest equals the reference implementation's. Any change to a file or to an event is found by verification against the manifest, and any change to a manifest by comparison with a digest of it that was kept |
| `gefe-gate` | A gate is a pure function: the same inputs give the same report. A candidate with a gate that did not pass, or without a record, is never reported as validated. The order of gates and their dependencies is as specified. The domain points depend on the candidate's identity and the domain only |
| `gefe-report` | No text from outside reaches an output unescaped, for every kind of output. A summary rendered from a result that was read back equals the one rendered before it was written |
| `gefe` | The reports of a run do not depend on the number of threads. A stop request at any point leaves a whole number of generations. A run that would keep more reports than the maximum is refused before it starts |
| `gefe-job` | Admission: a request is admitted exactly when every value is within the policy; lowering any maximum of a policy never admits a request that was rejected before. A rejection lists every violation. Nothing in a job file changes a gate, the domain or the held-out rows. Every path through a job ends with a manifest or with a directory that reads as interrupted. A directory verifies in each state in which a job can end, and holds exactly the files of that state. The state of a job and the status of its run are those of the table in [Execution](execution.md#states), for every point at which a stop request can arrive: a request that is set before validation begins leaves no candidate validated, and one that is set after the read before the last candidate changes nothing. The property is stated on the request in memory, because the file is looked for at an interval |
| `gefe-review` | A verdict of adoption cannot be recorded for a candidate that is not validated. An edit always gives a new identity, and a text that gives the same canonical form gives the same one. The state read from the events is the last verdict. A rule answers for every input. A bundle cannot be written without its three fields, and the check on receipt fails for a bundle with any part changed, for one whose rule differs from its verdict in any field, and for one whose manifest has another digest than the one stated. A verdict `adopted` that names a fixed value or a date is refused. A fixed value of `otherwise` that is not finite, or outside the range, is refused when the verdict is recorded. A review whose last event was cut short at any byte still verifies, and its next event names the file. So does a review in which several writes failed in a row |

### Regression tests

Fixed cases that must keep their answer.

| Group | Content |
|---|---|
| References | The generator against its reference crate. SHA-256 against published values and against the reference crate. Each math function against its reference, on a fixed table of arguments |
| Formats | For each version of each format, sample files in the repository: valid ones that must be read, and invalid ones that must be refused, each with the expected reason |
| Runs | For a small set of fixed definitions, a pinned digest: the result digest of a copy of the result whose definition names a fixed text in the place of the gefe version, computed by the same function. A pinned value then changes only when a result changes, and such a change has to be announced as one. No switch is needed for it: a result is a value, and its definition names the version that its maker states |
| Known answers | Problems with a known optimum, at settings under which a correct engine finds it |
| Past defects | One test for each defect, named after its report |
| Boundaries | The smallest and largest value of every limit, and one beyond |

### Deterministic tests

These check the reproducibility promise (D-03) on whole runs, by comparing result digests (VER-19).

| Comparison | Expected |
|---|---|
| The same definition, run twice | Equal |
| One thread against 2, 3 and 8 | Equal |
| A debug build against a release build | Equal |
| A run stopped at generation n, by a request or by the clock, against a run with the generation limit n | Equal |
| Each platform of CI against the reference platform | Equal. A platform is named as supported only when this ran there |
| The core layer and the canonical encoding, interpreted for a 32-bit and for a big-endian target | The same values as on the reference platform |
| A result read from its file and encoded again | The same result digest |
| The same search validated under two policies | The same result digest, and two validation parts |

### Smoke tests

Each command, end to end, with the smallest settings that still do real work (VER-09).

- The experiment command: every bundled sample; a fit on a small data file, and one refused for a file with too few rows; show; repeat. Each with its exit status.
- The governed command: a job from admission to manifest; a rejected job and a failed job, each verified and shown; a start with a wrong policy digest, and one while a stop request exists; a job stopped by a request during the search, one stopped during validation, and one whose request came after the last read; a cancel where no job is at work; verify; status; show; compare, also against a sample directory of another gefe version.
- The lock, on every platform of CI: while a runner lives, a second process reads the job as at work and reads its records; after the runner was killed, it reads the job as interrupted, and so do two readers that ask at the same moment. For a review: of two commands that record at the same moment the second is refused, and after a command was killed in the middle of an event the next one passes over the file and names it.
- Review and handoff: open a review, give a verdict, export a bundle, check it on receipt. Then see the check fail: with one byte of the bundle changed, with another digest of the bundle, with another digest of the policy, and with a date after the date to review by. See a review refused for the job of a genetic algorithm.
- Another version line: `repeat`, each command of `gefe-review`, and the check on receipt refuse a result, a job and a bundle that a release of another line made, before anything is computed.
- Exit statuses: one case for each cell of the table in [Execution](execution.md#exit-status).
- A panic, made by a test build of each command: one line on standard error, and the status of a system fault. The line is the same whatever the variable `RUST_BACKTRACE` holds.
- The first-use path of the guide, as a script, within a stated allowance of time.

### Stress tests

| Test | Looks for | Passes when |
|---|---|---|
| The largest and the deepest candidate the limits allow, through every operation, on a thread with a small stack | A stack overflow (GP-21) | Every operation returns |
| A long run with the largest population | Memory that grows with generations | The peak that the operating system reports stays below the estimate of admission ([ADR-0022](../adr/0022-limits.md)) |
| Many threads, and more threads than items | Lost or misplaced results | The digest equals that of one thread |
| A stop request at every point of a short run, one run for each point | A state that is not a whole generation; a result that reads as complete | Every run ends as `stopped` with the state of a completed generation, or with none where the stop came before generation 0 was complete, or as `completed` |
| A process that is ended at random moments while it writes a job | A directory that reads as complete and is not | Every directory either verifies or reads as interrupted |
| Two processes that start a job in one directory, or record an event in one review, at the same moment | Two writers that both succeed | One succeeds, and the other is refused |
| A process that is ended at random moments while it records an event of a review, also twice in a row, or exports a bundle | A review that no longer verifies; a bundle that its review does not name | The review verifies and takes a further event. Every directory with a manifest is a bundle that an `exported` event names |
| Files at each limit of each reader, and one step beyond | A limit that is checked too late | The file at the limit is read; the one beyond is refused, without the memory use rising above the bound |
| A population in which every candidate is invalid; a data set on which every candidate is undefined | A division by a count of zero; an empty result that is not marked | The run ends by a limit, reports no valid candidate, and exits with the status for that |

## Reference values

| What | Reference | How it is held |
|---|---|---|
| The generator | The reference crate for ChaCha, pinned to an exact version, as a dependency of tests | Word for word, over long streams and many keys |
| SHA-256 | The values published with the standard; the reference crate, pinned | On the published messages and on generated ones |
| Math functions | The reference crate from which the code is carried, pinned | Bit for bit, on tables and on generated arguments. A result that is a NaN is compared as a NaN ([ADR-0040](../adr/0040-nan-results.md)) |
| Metrics, gate rules, the non-dominated set | A second, slow implementation written from the definition, in the test | On generated inputs |
| Formats | The sample files | Byte for byte for writing; value for value for reading |
| Digests of fixed runs | Produced by gefe, with a fixed text in the place of the gefe version, reviewed once, and pinned | Compared in every run of the tests. They guard against change, not against a first mistake |

The last row is the weakest kind of reference, and it is labeled as such in the test (VER-22).

## Generators

A property test is as good as its generator (VER-20). Each generator has a test of its own that counts what it produces over a fixed number of cases, and fails when a class is missing.

| Generator | Must produce |
|---|---|
| Numbers | Zero of both signs; the smallest and the largest magnitudes; values next to a boundary of a function's domain; infinities and not-a-number where the input can hold them |
| Seeds, labels, bounds | Values above 32 bits; the largest value; bounds for which a draw is refused and repeated |
| Candidates | The smallest; one at each limit of size and depth; ones that use every operation; ones that are undefined on some rows |
| Populations | Size one; all equal; all invalid |
| Documents and tables | The empty one; one at each limit; invalid encodings; repeated keys; unknown fields; deep nesting |
| Requests and policies | Values at a maximum, one above, and combinations of several violations |

The row on seeds, labels and bounds comes from a trial in this stage: a test with one seed and ten bounds left 16 of 59 mutants of the generator alive, among them eight in the branch that repeats a draw ([Security and Reliability Review](security-review.md#evidence), check 5).

## Further techniques

| Technique | Targets | When |
|---|---|---|
| Fuzzing | Each reader: documents by format, data tables, expressions in text form, grammars. The evaluator, with arbitrary programs and inputs. The checker on receipt, with arbitrary bundles | With every push to the main branch, and before a release ([ADR-0046](../adr/0046-what-starts-a-gate.md)). The corpus is kept. A finding becomes a regression test |
| Interpretation for other targets | The tests of the core layer and of the canonical encoding, for a 32-bit and for a big-endian target | With every push to the main branch, and before a release |
| Mutation testing | The core layer; limits and their checks; the order on fitness; admission; gates; verification; the checker on receipt | When a crate's tests are first complete, and before a release. A surviving mutant gets a test, or a written reason why no test can tell it from the original |

## Reporting

A statement that tests passed has four parts: the commit, the command, the summary lines of its output, and the list of suites that did not run. A release candidate carries this for every suite of the tables above (CON-17).

## The limits of testing

Tests show that defects are present. They cannot show that none are (VER-02, VER-12). For each limit, the table says what else answers it, and what remains.

| Tests cannot show | Why | What answers it instead | What remains |
|---|---|---|---|
| That evaluation ends for every input | The inputs are without number | It ends by construction: a program has no loop, and its cost is computed beforehand ([ADR-0010](../adr/0010-expression-language.md)) | A defect in the code that computes the cost |
| That a rare combination of boundary values is handled | A generator reaches a combination only by design or by luck | Generators that produce boundaries on purpose, and that are measured; mutation testing, which shows inputs that are missing | Combinations that nobody thought to generate |
| That no defect depends on timing | A test sees the schedules that happened | A structure in which threads share little that is written: one counter, the stop request and one flag. Evaluation runs in parallel, and results are placed by index; stress tests | A defect that needs a schedule the tests never met. It can affect stopping and speed. It cannot affect a result digest without being found by a repeated run |
| That results are the same on a platform nobody ran | Evidence exists only for the platforms of CI | The promise is published for those platforms only (D-03). An interpreter covers word size and byte order for others | A compiler or a processor that computes a basic operation wrongly |
| That a changed floating-point environment is always noticed | Changing it needs `unsafe` code, which no test of gefe has. By the library's own words, a program in which it was changed is undefined, so a test could not rely on what it sees there | The check itself is tested with given values, and passes in the default environment in a debug build and in a release build on every platform of CI. A probe showed it under five changed environments once, on one machine, in both builds ([ADR-0029](../adr/0029-code-policies.md)) | A platform on which the five results do not show the change. A compiler that computes the check when it builds the program. A change during a run |
| That a carried function equals its reference everywhere | A comparison covers the arguments it was given | Tables that include every boundary of each function, and generated arguments | An argument that neither holds |
| That a validated formula is right for its purpose | A gate checks the domain rules and the bounds that were written, at the points that were checked | Held-out rows that the request did not choose, declared domains, human review, checks again on receipt | A domain rule nobody wrote; a violation between two domain points. No software removes this |
| That a user's own evaluator keeps its contract | gefe cannot look into it | A documented contract; the answers that the caller states, and a sample of candidates that is evaluated twice, in every run of the library's drivers ([ADR-0037](../adr/0037-evaluator-checks-and-isolation.md)); metrics computed again for reported candidates; the result digest of a repeated run | A hang or a side effect. An answer that is wrong in the same way every time, where no stated answer shows it. A difference on a candidate that the sample did not choose (D-08) |
| That records were not rewritten | A rewrite that is consistent leaves nothing to find | A digest that is kept outside gefe ([ADR-0026](../adr/0026-audit-integrity.md)) | Everything, where nobody kept one |
| That a bundle came from a job and a review | A bundle that someone put together by hand agrees with itself | The digest of the bundle, which the receiving side states from what the reviewing side told it ([ADR-0027](../adr/0027-handoff.md)) | Everything, where the digest was taken from the bundle at hand |
| That a job survives every way of ending a process | A file system and a machine can fail in ways a test does not produce | A directory without a manifest is never a result; every file is synchronized before the manifest | The work of a job that was ended. Storage that reports a write as done when it is not |
| That the tests themselves are right | A wrong expected value passes a wrong implementation | References that are independent; a review of every pinned value; mutation testing | A reference that shares an error with gefe |
| That a search finds good solutions | Search quality is not an invariant | Benchmarks on known problems (Q-35) | It is measured, not promised |

## Remaining risks

These stay after the strategy is carried out. Each is in the [Risk Register](../project/risk-register.md). The residual risks that needed the owner's acceptance were accepted with decision D-12, and are kept in the ledger of [Residual Risks](../project/residual-risks.md).

- A green result is read as "safe" (R-28).
- A defect in carried code that no reference reveals (R-30).
- A platform on which results differ and on which nobody ran the comparison (R-02).
- A defect that depends on timing, in stopping or in a job's files (R-12).
- A candidate that passes every gate and is wrong (R-05).

## What was tried in this stage

Nine things were tried on small probes, to decide about them with facts: what the standard library gives a job directory, a panic among workers, lints and forbidden calls, interpretation for other targets, mutation testing, the life of a job directory, the check of the floating-point environment, the lock between a runner and its readers, and the lock between two commands that record in a review. The numbers are in the [Security and Reliability Review](security-review.md#evidence), checks 1 to 7, 10 and 11. Checks 8 and 9 read the source and the documentation of the standard library where the design relies on it. Nothing was tried on gefe itself, which has no code yet.
