# Unit 002/11 — The guide

## Purpose

The first five pages of the guide: a first search; genotypes and operators; limits and stopping; what reproducibility promises; and the first page about a fitness function of one's own. Afterwards a user who has read the Quick Start finds how to write a search over each genotype, how a run is bounded and stopped, what gefe promises to repeat, what it checks in a user's own code, and what those checks do not find.

## Background

The book is under `docs/src/`, and `docs/src/SUMMARY.md` lists its pages. Its part "Guide" has one entry without a page, the placeholder "Getting Started". No page of the guide exists, and no folder for one. The reference has the glossary, the platforms and the table of limits, which unit 10 extended. The page of measurements has, since unit 10, what criteria 15 and 18 ask the guide to state.

`python3 tools/gate.py docs` runs the checks of the documentation: the pages against each other and against the summary, every relative link and heading anchor, the build of the book, and the API documentation without a warning. The [tools of the documentation](../../../docs/tools/README.md) say what each check holds.

The API of the library is complete since unit 08: the builder, the presets, the prelude, the drivers, and the six examples under `crates/gefe/examples/`. The prelude is what the programs of the guide need, and no more. Since unit 08 the crate includes the README as documentation, in an item that exists only for documentation tests.

## RFC and requirements

- RFC 002: "Scope", the point on documentation; "Security and operation", the row of TH-02 and the paragraph "What a user has to know"; "Crates and modules", the prelude; "What the units are told beyond the tables": the points on the guide, on the README and the guide as compiled, and on the rule of the sample; "Limits", the point "The stack of a worker is said where a caller meets it"; "The builder and the presets", the point "Every preset is bounded"; "Decided by the owner", the third row, for the line of the list. The plan, "M2 Library", "Documentation", and criteria 15 and 18 for what the guide states.
- Rule E8 of the milestone: the guide and the reference cover what the milestone adds.
- Requirement rows: API-01, API-02, API-05, and of the rows that are met again: DOC-01, DOC-02, DOC-03.
- Records: [ADR-0003](../../../docs/src/adr/0003-vocabulary.md), [ADR-0006](../../../docs/src/adr/0006-random-numbers.md), [ADR-0019](../../../docs/src/adr/0019-entry-points-and-jobs.md), [ADR-0021](../../../docs/src/adr/0021-trust-boundaries.md), [ADR-0037](../../../docs/src/adr/0037-evaluator-checks-and-isolation.md), [ADR-0047](../../../docs/src/adr/0047-the-check-sample.md), [ADR-0048](../../../docs/src/adr/0048-what-the-checks-do-not-find.md).
- Threats: TH-02, TH-30.

## What changes

New: the folder `docs/src/guide/`, with the pages `first-search.md`, `genotypes-and-operators.md`, `limits-and-stopping.md`, `reproducibility.md` and `own-fitness-function.md`. Changed: `docs/src/SUMMARY.md`, by their five lines under its part "Guide", in the place of its placeholder, and by nothing else; `crates/gefe/`, by the five pages in the item that includes documentation for the tests; `CHANGELOG.md`.

Reviewed before the main branch: no.

## What must not change

As in the README. No page under `docs/src/adr/`, `docs/src/design/` or `docs/src/project/`. No code of a crate, but for the lines that include the five pages: a page that cannot be written as the API stands is a finding, and is reported. The glossary is the one vocabulary: the guide uses its terms, and gives no second name to anything.

## Required implementation

Each page says what a user needs, in the order in which the user needs it, with programs that use the prelude. The crate includes each page as documentation, in the item that exists only for documentation tests, so every Rust block of the guide is compiled and run with the tests of `gefe`, and the text that is tested is the text that a user reads. What each page holds, from the RFC and the plan:

1. **A first search.** The example of the Quick Start, read line by line: a space with its bounds as a range, a closure as the fitness function, the stated answer, the builder, the seed, a limit, the champion, and the case of no valid candidate. That the answer is the one check on whether a fitness function is right, and that no search is required to state one. What a preset sets, and that its values can change only with a line in the changelog.
2. **Genotypes and operators.** The four genotypes with their spaces. The preset of each. How another crossover or mutation is set, made from the space. A part of another space, which the builder refuses. That the bounds of a space are written as an inclusive range. That a swap and an inversion take a chance for a whole genotype, where a mutation of a vector takes one for each position. `Unbound` and `variation`, that a whole variation after `crossover` or `mutation` is refused, and that the builder does not hold such a part against the space: what it makes outside is not evaluated, and is counted as `infeasible`. A mapping from a genotype to a domain type, as `Mapped`. Why one-point crossover on a permutation does not compile. That an inversion takes the permutation as a ring.
3. **Limits and stopping.** The limits that a run counts, and that `through_generation(n)` names the last generation and is no count. That a limit which a caller adds stands beside the generation limit of the preset and does not replace it, with the run of the RFC that ends with generation 100, and that `through_generation` is what moves that limit. The time limit, and that it is overrun by the evaluations in progress. The stop handle. The status and the stop reason of an outcome, and that a count limit wins at the same check. That a run which was stopped can be repeated exactly with a count limit. The history and its step, and the run that is refused because its history would be too long. Threads: `run_parallel`; the stack of a worker, with its size by a link, and that an evaluator which needs more ends the process, without a message of gefe's, although it may work in `run` on the caller's thread, and that this holds for the stated answers too, which a run on threads evaluates on a thread of the same kind: such an evaluator ends the process at the first evaluation that needs the deeper stack, a stated answer or a candidate of a batch; and from which cost of a batch evaluation on threads pays, as unit 10 measured it.
4. **What reproducibility promises.** The same definition and the same seed give the same reports and the same outcome, in sequence and on any number of threads, on each of the three platforms. What is part of the promise from release 0.1.0 on, as the RFC lists it under "Compatibility", and what is not: the times, and which worker evaluates what on threads, but for the one thing about threads that is promised: `run_parallel` makes no call of `evaluate` on the caller's thread. The rule of the sample and the fixed number, which are part of it: this page is the third of the three places that the RFC names for them. What a fitness function has to keep for the promise to hold.
5. **A fitness function of one's own.** That such code is trusted, and what that means for time and for memory. What gefe checks in what it returns: the stated answers, and a sample that is evaluated a second time. How to state an answer, in its three forms, and that an answer of any form differs where a candidate of it has a fault: `better` too, for either candidate. The whole list of what the checks do not find, from ADR-0037, with the line of ADR-0048: an evaluator in front of another that does not pass `fault_in_front` on, after which the sample can fall on a candidate for which the evaluator behind is not reached, and the second check sees less than its count says. That an evaluator which wraps another has to pass the call on, and that what is forgotten weakens a check and makes no result wrong. That an evaluator which needs randomness derives it from the candidate. What a panic does. What to do when a run does not end: nothing inside the process ends an evaluation that does not return. That an evaluator does not decide an answer by a clock: a candidate that is refused because its evaluation took too long has a fault that depends on the machine, and no check finds it; where a candidate is to be refused for its cost, the cost is one that is counted (ADR-0051). The two counts of an outcome, that a count of zero does not say that the evaluator was not called, and what the check evaluations cost, as unit 10 measured it.

## Required tests

- **The checks of the documentation pass:** every page is in the summary, every link and anchor resolves, and the book builds.
- **Every program of the guide compiles and runs,** as a documentation test of `gefe`, from the page itself. A program that the guide shows as one that must not compile is marked so, and is shown to fail for the reason that the page gives, beside a twin that compiles.
- **Every figure of the guide** is on the page of measurements or in the table of limits, and the page links to it. A value of a limit or of a preset is not written a second time where a link serves.
- **Every term** is in the glossary, or is a name of the API.

## Required documentation

The five pages. They are written for a user of the library, in the words of the glossary, in plain sentences. No page promises what a later milestone builds: result files, summaries, the commands and the bundled problems are named, where they must be, as not available yet.

## Acceptance criteria

| Criterion | Shown by |
|---|---|
| E8. The guide and the reference cover what the milestone adds. The API documentation builds without a warning. The changelog says what changed | `python3 tools/gate.py docs`; `python3 tools/gate.py test`, for the programs of the pages; the five pages |
| 15, last sentence. The guide says from which cost of a batch evaluation on threads pays, as measured | `limits-and-stopping.md`, with its link to the page of measurements |
| 18, last words. The guide states what the check evaluations cost | `own-fitness-function.md`, with its link |
| The rule of the sample and the fixed number are stated in the guide | `reproducibility.md`, against the documentation of `run` and the table of limits |
| The first page about a fitness function of one's own holds what the plan lists for it | `own-fitness-function.md`, read against the plan's paragraph "Documentation" of M2 and the RFC's "What a user has to know" |
| The workspace is whole | `python3 tools/gate.py prepush` |

## Prohibited shortcuts

As in the README, and: no program that was not compiled and run; no figure that was not measured; no sentence that calls a checked evaluator correct; no promise of safety against code that the user supplies; no advice to raise a limit without what it costs; no term that the glossary does not have; no item of the API under another name than its own.

## Modules and boundaries

As in the README. The guide explains, and the API documentation defines: where the two would say the same thing, the guide links to the item.

## Compatibility

As in the README. The guide describes release 0.1.0 before it exists. It states nothing as released, and names no version as available.

## Security

Threats TH-02 and TH-30. The page on a fitness function of one's own is where a user learns the residual risk of the first release: the code is trusted, an evaluation that does not end is ended by nothing inside the process, and the checks find an evaluator that contradicts itself or the caller's statements, and not one that is wrong in the same way every time. The page must not say more than the checks do.

## Known risks

- Every block of a page that is fenced without a language, or as Rust, is compiled as a documentation test. A block that is no program of Rust names its language.
- The book builds the pages with its own tool, and the crate reads the same files for its tests. A line that one of the two needs and the other shows to a reader as text is a finding: say so, and do not keep two copies of a page.
- The rule of the sample is stated in three places, by units 06, 10 and 11. The three say the same thing: the guide links to the documentation of `run` and to the table of limits, and quotes no number that a link serves.
- The page on reproducibility links to the table of platform differences, which unit 07 filled.
- The list of what the checks do not find has one line more since ADR-0048. The page carries the whole list, in the words of the two records, and links to both: a line that the page words otherwise than its record is a finding.
- Where a page shows an error as a program prints it, the text is what `Debug` of the error gives since units 03 to 08: a name, a colon, and the message. It comes from a program of the page that the tests run, and is not written by hand from memory.
- A term that the guide needs and the glossary does not have is a question to the architect, and no reason for a new word.
- The provisional values may change with the architect's decisions after unit 10. The guide links to a value, so that a change needs no second edit.

## Required evidence

As in the README, and: for each page, the paragraph of the plan or of the RFC that asks for each thing it says; the output of each program of the guide, and the last line of the documentation tests of `gefe` with their number; the list of figures, each with the place on the page of measurements or in the table of limits that it comes from.

## Form of the review request

As in the README.
