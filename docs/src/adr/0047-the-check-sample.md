# ADR-0047: The check sample: its seed, its candidates, and its count

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decision owner:** Architect. Four points of it touch what the owner decided, and are listed under "Open points" for the owner
- **Answers:** Q-47
- **Requirements:** EVL-07, EVL-10, EVL-11, REP-03, REP-10
- **Supersedes in part:** [ADR-0004](0004-core-abstraction.md): the trait `Evaluate` gets one method. [ADR-0005](0005-engine-control.md): the trait `Search` gets one method. [ADR-0006](0006-random-numbers.md): rule 5, by which the engine derives the keys of a search; a driver derives one too. [ADR-0043](0043-root-keys-and-purposes.md): the purposes are seven. Everything else of those records stands
- **Related:** [ADR-0008](0008-faults-and-errors.md), [ADR-0015](0015-parallel-evaluation.md), [ADR-0037](0037-evaluator-checks-and-isolation.md), [ADR-0048](0048-what-the-checks-do-not-find.md), which holds the owner's decisions on the open points of this record; [Core Model](../design/core-model.md#who-draws-from-which-stream); [Execution](../design/execution.md#the-loop)

## Context

[ADR-0037](0037-evaluator-checks-and-isolation.md) decided that the two drivers of the library check an evaluator: by the answers that a caller states, and by evaluating a small sample of candidates a second time. A reading of the design pages after that decision found four points which the checks need and the pages do not give, and question Q-47 holds them:

1. A driver chooses the sample "from the seed and the generation alone". A driver is given a search, an evaluator, limits and options, and none of them gives it the seed.
2. The sample needs a stream of its own, and the table of purposes has none for it.
3. "A candidate that is not evaluated, for whatever reason, is not chosen: one that lies outside its space, or one whose mapping gave a fault." A driver sees an evaluator of genotypes, and what it gets back is a fitness or a fault. It cannot see who gave a fault.
4. An outcome states the number of check evaluations. What it states for a run that was stopped among the stated answers was not defined.

One word has two meanings in the design, and this record keeps them apart. In a generation report every candidate of a batch is *evaluated*: it has an evaluation, which is a fitness or a fault, and `batch.evaluated` counts it. ADR-0037 calls a candidate *evaluated* where the evaluator itself was called for it. For the second, this record says that **the evaluator is reached** for a candidate. Where a mapping has no phenotype for a genotype, or a genotype lies outside its space, the candidate has its evaluation, a fault, and the evaluator is not reached.

**Verified,** by reading the code of the kernel as the main branch has it:

- Nothing of the trait `Search` gives a seed or a key. The engine holds the root key of its seed, and no function returns it.
- A root key cannot be copied, cloned or compared. A seed can, and it is a number that a caller wrote.
- The evaluator that is made of a mapping and an evaluator of the phenotype, `Mapped`, returns the fault of the mapping in the place of an evaluation. Whoever calls `evaluate` cannot tell which of the two gave a fault.
- The kind of a fault does not tell it either. `Fault::Infeasible` is documented for a candidate outside its search space and for one that a constraint of the evaluator refuses, and a mapping returns `Fault::Mapping` by convention and not by its type.

**Not verified.** Nothing of this record was tried in code. Whether a second evaluation can be an item of its batch on threads, and not a step in sequence after it, is tried by the check that starts the milestone of the drivers ([ADR-0037](0037-evaluator-checks-and-isolation.md), "Consequences"). This record only makes sure that the choice of the sample does not have to wait for an answer of the batch.

## Decision

### 1. A search gives the seed of its run

The trait `Search` gets one method:

```rust
/// The seed of the run: the one that this search was built with.
fn seed(&self) -> Seed;
```

- **Every search has a seed,** also one that draws nothing: a run is the run of a seed, and what drives a search draws from it. The method returns the same seed for as long as the search lives.
- **The method has no provided form.** No seed is right for every search, and a wrong one would be given without a sign.
- **A caller states a seed in one place:** where the search is built. No driver takes a seed. A driver makes the root key of the seed, and takes from it the key of the purpose that it needs.
- **Nothing holds a search to the seed that it returns.** A search of a caller's own that draws from another seed than it names runs, and its sample is then that of the seed it names. No result of the search changes by that.

### 2. The sample has a purpose of its own

| Purpose | Label | Root key of | Below the purpose | Used for |
|---|---:|---|---|---|
| Check sample, `Purpose::CheckSample` | 7 | The seed of the run | Generation | Choosing the candidate of a batch that a driver evaluates a second time |

The stream of a generation is `RootKey::from_seed(search.seed()).for_purpose(Purpose::CheckSample).derive(generation).stream()`. The label is part of the reproducibility promise like the six before it, and no stream that exists changes. The rule below is fixed for a version line, like the fixed number of ADR-0037, and the reference documentation states it.

Which candidates are taken:

- **In the first batch of a run, nothing is drawn.** In the order of the batch, the first candidates for which the evaluator is reached are taken, up to the fixed number. Where it is reached for fewer, all of those are taken.
- **In each later batch, one index is drawn:** `Rng::index` of the size of the batch, as the first draw of the stream of that generation. The candidate at that index is taken. Where the evaluator is not reached for it, the candidates after it are looked at in the order of the batch, the first of the batch following its last, and the first for which the evaluator is reached is taken. The walk ends when it comes back to the index that was drawn.
- **Where the evaluator is reached for no candidate of a batch,** the batch has no second evaluation. An empty batch has no draw.
- **The choice needs no answer of the evaluator.** It needs the batch, and point 3 below. So it can be made before the batch is evaluated, or with it, and the second evaluation can be handed out with the work of its batch. Where the candidates are looked at, in the driver or in a worker, is for the RFC of the drivers. Wherever it is, in the first batch and in a later one, the stop request and the clock are looked at before each candidate that is looked at, as before an evaluation, and a stop that is seen there cuts the batch short as one before an evaluation does.

The draw is uniform over the candidates of the batch. Over the candidates for which the evaluator is reached it is not, where it is not reached for some: a candidate that follows several of those is taken more often. Nothing rests on equal chances here. The check takes a sample, and [ADR-0037](0037-evaluator-checks-and-isolation.md) lists what a sample does not find.

### 3. An evaluator in front of another says where it answers alone

Two evaluators of gefe hold another evaluator, and answer some candidates without it: `Mapped`, for a genotype without a phenotype, and the evaluator that holds a genotype against its space, which is built with the drivers. Such an evaluator stands **in front of** the one that it holds. The trait `Evaluate` gets one method for it, with a provided form:

```rust
/// The fault that this evaluator gives a candidate by itself, without
/// reaching the evaluator that it stands in front of. `None` where it
/// reaches that evaluator, and for every evaluator that stands in front
/// of no other.
fn fault_in_front(&self, candidate: &T) -> Option<Fault> {
    None
}
```

The RFC of the drivers can give the method another name. What it means is fixed here.

1. **`Some(fault)`** says two things: `evaluate` returns this fault for the candidate, and the evaluator behind is not reached. **`None`** says that it is reached, or that there is none behind.
2. **It is no early exit.** A driver calls `evaluate` for every candidate of a batch, whatever this method returns, and an evaluator that refuses a candidate by a constraint of its own, or meets a value that is no finite number, was reached: its fault is its answer. An evaluator that holds no other leaves the method as it is provided. The documentation of the method says so in its first lines.
3. **It is deterministic,** like `evaluate`: the same candidate gives the same result every time.
4. **Whatever holds an evaluator passes the call on.** `Mapped` returns the fault of its mapping, and where the mapping has a phenotype, what the evaluator behind returns for that phenotype. The evaluator of a space does the same with its space. The forms of `Evaluate` for a reference and for a box pass the call on, as they pass `evaluate` on. An evaluator of a caller's own that wraps another, to count calls or to keep answers, passes it on too.
5. **Tests hold both.** For `Mapped` and for the evaluator of a space, a property test holds that a candidate with a fault in front has that fault as its evaluation. For each form that passes the call on, a test holds that it does: a form that did not would answer `None` without a sign.
6. **A driver asks it only for the candidates that it looks at for the sample.** A candidate with a fault in front is not taken. Its evaluation in the batch has to be that fault: any other answer is a broken contract, which ends the run, and the error shows the candidate, the fault in front and the answer ([ADR-0008](0008-faults-and-errors.md)).
7. **The kinds of fault stay as they are.** A driver reads no kind to learn who gave a fault.

The two methods of this record differ in having a provided form, for one reason. `None` is the right answer for every evaluator that holds no other, which is nearly every one, and a closure is an evaluator without a line more (EVL-07). For `seed` no value is right for more than one search, so none can be provided.

### 4. What an outcome counts

A **check evaluation** is a call of `evaluate`, on the evaluator that the driver was given, that is made for a check and not for the search.

- **`stated_answers`** is the number of answers that the caller stated. It is part of the definition of the run, so every outcome states it, also one of a run that was stopped before any of them was evaluated.
- **The check evaluations of the stated answers** are one for each candidate that an answer names: one for a candidate with its value, and two for a pair of which one has to be the better. They are made in the order in which the answers were stated.
- **The check evaluations of a generation** are those of its sample: for the first batch of a run as many as were taken, which is the fixed number at most, and for each later batch one or none.
- **`check_evaluations` counts those of the stated answers and of the generations that the run completed. A run that completed no generation states zero.** The check evaluations of the stated answers are counted with the first generation that the run completes: they are the condition on which it starts, and they count when it is complete.
- So, for one version line and where the contracts of the search and of the evaluator hold, the number follows from the definition of the run and from the generations that it completed, as ADR-0037 has it. It does not follow from the threads, or from the moment of a stop.
- A run whose stated answer differs has no outcome. Its error shows the answer.

A run that was stopped before its first generation was complete states zero, whatever was evaluated before the stop: none of its stated answers, some, or all of them and a part of the first batch. An outcome is given in that case only where no answer that was evaluated differed, since a difference is an error.

## Options considered

**Where the seed comes from.**

| Option | Outcome |
|---|---|
| The driver takes a seed as an argument, or in its options | Nothing of the kernel changes. A caller states one seed in two places, and nothing shows it when they differ: the search runs, and the sample is another one |
| The sample is chosen from the generation alone, without a seed | No method, nothing that a search of a caller's own can get wrong, and no seed for a search that draws nothing. What is lost is small: the places of a batch that are looked at would be the same for every seed. ADR-0037 says "from the seed", and that record is the owner's: this record follows it, and names the point for the owner |
| Only the builders of the library start a run, and they hold the seed | A caller of a builder states the seed once. The drivers take any search by the design, and the experiment command and the jobs use them so |
| The search gives its root key | It would serve a driver that needs another purpose later, without `from_seed`. A root key cannot be compared, so nothing could hold the key of a search against the seed of its definition, and a search of a caller's own would keep a key for the sake of lending it |
| **The search gives its seed (chosen)** | One place for the seed, in the word that the design uses everywhere: the seed of the run. A seed can be compared with the one that a result names. Every search of a caller's own writes one more method, and the engine keeps eight bytes more |

**How a driver knows that the evaluator is not reached.**

| Option | Outcome |
|---|---|
| By the kind of the fault: `mapping` and `infeasible` mean not reached | No method, and a wrapper of a caller's own changes nothing. An evaluator gives `infeasible` by itself for a constraint of its own, and a candidate with that answer would never be asked for twice. And the driver would know it only after the first answer |
| The sample is drawn from every candidate, also from one for which the evaluator is not reached | The simplest, and the count would be the same for every run of a length. Where many candidates have no phenotype, as many checks reach no evaluator. It contradicts ADR-0037 and an acceptance criterion of the plan, which are the owner's to change |
| The driver is given the mapping and the space apart from the evaluator, and calls each | The driver knows by what it called, and no two methods have to agree. Every signature of a driver grows by what stands in front of an evaluator, a caller without a mapping passes one that does nothing, and a mapping whose phenotype is the genotype itself needs a type that borrows |
| An evaluator in two steps: one that prepares a candidate or gives its fault, one that evaluates what was prepared | The mapping runs once, and the two cannot disagree. What is prepared is a type of the evaluator, and where nothing is mapped it borrows from the candidate. In that form the trait cannot be held as a trait object, which the kernel allows for an evaluator. This was read, and not tried |
| `evaluate` returns, beside the evaluation, whether the evaluator behind was reached | No second method. Every evaluator of a caller's own would return a pair for the sake of two evaluators of gefe, and the driver would again know only after the first answer |
| The method without a provided form | Nothing is forgotten: whoever writes an evaluator or wraps one has to answer. Every evaluator of a caller's own then carries a line that says nothing, against EVL-07 |
| **A provided method that names the fault in front (chosen)** | An evaluator that holds no other is written as before. The driver knows without an answer of the batch. The cost: the two methods of one evaluator have to agree, which the driver holds for every candidate that it asked about, and a wrapper has to pass the call on, which nothing holds for a wrapper of a caller's own |

**What a run counts that completed no generation.**

| Option | Outcome |
|---|---|
| The check evaluations that were made before the stop | It says what was called. The number then follows from the moment of the stop, and by the same reason an abandoned batch would have to count, which no count of an outcome does |
| Those of the stated answers as soon as all of them were evaluated, also without a generation | An outcome would say whether every stated answer was checked before the stop. Two outcomes without a generation could then state two numbers, which ADR-0037 excludes: the numbers are determined by the definition and by the generations that were completed |
| **Zero (chosen)** | One number for one state of a run, as for the evaluations of the search. An outcome that states zero beside a number of stated answers needs its sentence in the documentation and in a summary |

## Consequences

- The traits `Search` and `Evaluate` change before any release, and nothing was published with them. Every search in the repository gets its method, the engine keeps its seed, and the evaluators of point 3 get theirs, with the milestone that builds the drivers.
- A seventh purpose is one more variant with a new label. The enumeration is not exhaustive for code outside gefe, and the pinned runs do not change: no stream of a search is drawn from another key than before.
- **What the walk costs.** A candidate that is taken has its mapping run up to three times: for the fault in front, and for each of its two evaluations. A candidate that the walk passes has it run twice. In a batch where the evaluator is reached for no candidate, the walk looks at every candidate once. The check that starts the milestone of the drivers measures the walk with a mapping that often has no phenotype, and the RFC decides from that where it is made.
- **A wrapper of a caller's own that does not pass the call on** is taken as reached for every candidate. Its candidates with a fault in front are then taken for the sample, and a fault is compared with the same fault. Two things follow. The check holds for such a candidate only that the wrapper answers the same twice, and says nothing of the evaluator behind. And the number of check evaluations of a run can differ from that of the same run without the wrapper, where a batch has candidates with a fault in front. No report and no champion changes by it. ADR-0037 says that a candidate which is not evaluated is not chosen "for whatever reason": with this record that holds where each evaluator in front says so. The list of what the checks do not find, which is part of that decision, has no line for it. Both are named for the owner below, and until the owner has answered, the documentation of the method carries the limit.
- **An evaluator that takes the method for an early exit,** and names a fault there for a candidate that `evaluate` then gives a fitness, is found when the walk looks at such a candidate: in the first batch, or in some later one. The error names both answers. The name of the method and its first lines are what keeps this from being written.
- The count of the check evaluations follows from the batches, which follow from the definition. A test of the drivers can state it beforehand for a search whose batches are known. A test that counts the calls of an evaluator wraps it, and passes the call on.
- A summary of a result says how many check evaluations the outcome states. For a run that completed no generation that is zero, although the evaluator may have been called for a check. ADR-0037 words the sentence of a summary as "how many check evaluations gefe made": for such a run the summary says that no generation was completed, and not that no check evaluation was made. This is named for the owner below.
- The Core Model and Execution are brought into line with this record, in the change that brings it: the method of each trait, the seventh purpose, the steps of the loop, and the two counts of an outcome.

## How it could be misread

- **`seed` as a statement that a search draws from it.** It names the seed that the search was built with. A search of a caller's own keeps its word or does not, and nothing checks it.
- **A fault in front as a kind of fault.** It is a fault of one of the five kinds, given before the evaluator behind is reached. The reports count it under its kind, like any other.
- **`fault_in_front` as a way to save an evaluation.** A driver evaluates every candidate of a batch. The method only says for which of them a second evaluation would reach nothing.
- **"Not reached" as "not evaluated" in a report.** A candidate with a fault in front has an evaluation, and its batch counts it as evaluated.
- **Zero check evaluations in an outcome as "the answers were not checked".** A run that completed no generation states zero, whatever was evaluated before the stop. Such a run gave nothing that a check could vouch for.
- **The sample as an equal chance for every candidate.** The draw is over the batch, and a candidate for which the evaluator is not reached passes its turn to the next.

## Open points

For the owner, because each touches a text that the owner decided or authorized. They are put to the owner with the report on this record, the roadmap lists them until they are answered, and none of them holds up the decisions above:

- **The last sentence of the plan's criterion on the two counts** holds "the number of calls to the evaluator against the evaluations of the search plus the check evaluations", for a run that was not stopped inside a batch. With point 4 it holds for a run that completed a generation and was not stopped inside a batch: a run that was stopped among the stated answers, or after them and before its first batch, called the evaluator and states zero. The other sentence of the same criterion, and ADR-0037, ask for numbers that follow from the definition and the completed generations, and no count does both. The RFC of the drivers puts this reading of the criterion to the owner.
- **"For whatever reason"** in ADR-0037 holds where each evaluator in front says so, as the consequence above has it. The architect asks that the list of what the checks do not find gets a line for a wrapper that does not pass the call on. The list is part of the owner's decision, and an architect's record adds nothing to it.
- **"From the seed"** in ADR-0037 is what makes the method of point 1 necessary for the sample. A sample from the generation alone would need none. This record follows ADR-0037.
- **The sentence of a summary** in ADR-0037, "how many check evaluations gefe made", is read for a run that completed no generation as the consequence above has it.

For the RFC of the milestone that builds the drivers:

- The name of the method of point 3.
- Whether a stated answer can name a candidate that has a fault in front, with the form of a stated answer. Point 4 counts its evaluation in either case: it is a call of `evaluate`.
- Where the walk is made, and how a second evaluation is handed to another thread than the first, after the check that starts the milestone.
- Whether a driver takes a search that has already completed a generation. The rules of this record are written for the first batch of a run and for the generations that the run completed, so they hold in either case: also for such a run that ends before any batch, because a limit already holds, and states zero with every stated answer evaluated.
- The changes of the kernel among what the milestone delivers, and the measurement of the walk in the check that starts it.
- What a driver does with a first batch that is empty. No page of the design says it.
