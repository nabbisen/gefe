# ADR-0003: One vocabulary

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-01
- **Requirements:** PRN-02, ART-11
- **Related:** D-05; [Glossary](../reference/glossary.md)

## Context

The sources use the central words inconsistently. SRC-C calls the record of genotype, fitness and age a "phenotype". "Candidate", "individual" and "solution" are used for the same thing and for different things. "Fitness", "score" and "error" change places. SRC-A alone uses three sets of stop reasons (conflict X-33) and two sets of review words (conflict X-20).

The owner requires interfaces that do not invite misunderstanding (PRN-02). The project's own name joins two of these words. A user who meets "candidate" in the command line, "individual" in the API and "solution" in a report has to guess whether they mean the same thing.

## Decision

gefe has one vocabulary. The [Glossary](../reference/glossary.md) defines it, and the glossary is normative: the API, the commands, the artifacts, the reports, the viewer and the documentation use a term in the meaning given there, and in no other.

The choices that settle a conflict between the sources:

| Term | Meaning in gefe | Not used for |
|---|---|---|
| Genotype | What variation operators act on | — |
| Phenotype | What a genotype is mapped to, and what is evaluated. Where no mapping is given, the genotype is its own phenotype | The engine's record of a population member |
| Mapping | The step from genotype to phenotype. It can fail | — |
| Candidate | A solution the search has produced | — |
| Individual | A candidate as a member of a population, with the engine's record of it: identity, birth, parents, evaluation | — |
| Objective | A named quantity that the search optimizes, with a direction | — |
| Fitness | How good a candidate is: one finite number for each objective, checked when it is made | A penalty, a rank, a raw error that was never checked |
| Metric | A number that describes a candidate and does not steer the search, such as an error on held-out data | — |
| Fault | Why one candidate has no fitness. The run goes on | A failure of the run |
| Error | Why an operation of gefe cannot go on | A fitness value. Measures of error are named in full: "mean squared error" |
| Limit | A bound that a user sets on a run or a candidate | — |
| Budget | The bound on the cost of one evaluation | — |
| Cap | A fixed maximum of the experiment command, which no option changes | — |
| Gate | One check that a candidate has to pass to count as validated | — |
| Run | One execution of a search, from its seed to its stop | — |
| Experiment | A run started by the experiment command | — |
| Job | A run under a policy | — |

"Score" is not a term of gefe. It appears in none of its interfaces.

Rules for identifiers:

1. Every value that a machine reads has a fixed identifier in lower case with underscores, such as `time_limit`. An identifier is never translated and never depends on the locale.
2. Text for people is produced from identifiers, in one place for each kind of output ([ADR-0017](0017-artifacts-and-persistence.md)).
3. One list exists for each closed set, and each is in the glossary: stop reasons, run statuses, fault kinds, candidate forms, gate outcomes, job states, the ways a result was produced, and the words of review.

A term is added or changed through an ADR. The glossary changes in the same commit.

## Options considered

1. **Follow each source where it is strongest.** No effort now. The inconsistencies of the sources would become those of the interfaces.
2. **One normative glossary.** Chosen.
3. **Follow the vocabulary of one existing library.** A user of that library would feel at home. No library covers governance, review and handoff, and the survey in SRC-C shows that the libraries disagree among themselves.

Two word choices were close.

- **"Mapping" against "decoding".** The GA literature says "decode", and so does the literature on Cartesian GP. "Decode" suggests a code that can be reversed, which a many-to-one mapping is not. The requirements already say "mapping" (GP-05, GA-04), and the project's name describes it. One word is kept.
- **"Candidate" against "individual".** Both are needed, for two things: what a person reviews, and what the engine keeps. The fault class of SAF-19 is a candidate fault under either word.

## Consequences

- A review of any interface can check its words against one page.
- Names from the sources that conflict with the glossary are not used, even where a source uses them often.
- The lists of rule 3 are part of the persistent formats, so changing an identifier is a format change ([ADR-0017](0017-artifacts-and-persistence.md)).

## How it could be misread

- **"Fitness" as "higher is better".** In much of the literature it is. In gefe the direction belongs to the objective, and a fitness may be minimized. Every output that shows a fitness names the objective and its direction.
- **"Error".** A reader may take "error" for a property of a formula. gefe therefore never prints the bare word for a measure: it prints the name of the measure.
- **"Validated".** A reader may take it for "correct". The glossary defines it as "passed every gate that was set", and every output that says "validated" names the gates ([ADR-0024](0024-validation-gates.md)).
