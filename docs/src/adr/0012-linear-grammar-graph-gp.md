# ADR-0012: Linear, grammar and graph GP

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-09, Q-10, Q-11. Settles conflict X-27
- **Requirements:** GP-01, GP-13, GP-14, GP-15, GP-16, GP-17, GP-18, GP-20, ARC-10
- **Related:** [ADR-0002](0002-workspace-layout.md), [ADR-0010](0010-expression-language.md), [ADR-0011](0011-tree-gp.md), [ADR-0033](0033-ci-and-gates.md); [Representations and Evaluation](../design/representations.md#linear-gp)

## Context

The owner requires GP in tree, linear, grammar and graph form (GP-01). The sources name the last three and detail none of them, with one exception: SRC-C details Cartesian GP, and SRC-B wants general graphs on a graph library, reaching to neural architectures (conflict X-27).

The design has to settle the form of each before the tree form is built, so that the tree form does not close a door. It does not have to schedule them: they belong to step 3 of the outline.

**Verified.** A sketch ran all three on the engine and the interpreter that tree GP uses ([Architecture](../design/architecture.md#evidence), check 11):

- Grammar GP: a grammar of three rules was compiled to typed symbols. Every individual was a sentence of the grammar. A grammar without a finite sentence was refused.
- Linear GP: the target was reached in generation 46. Three candidates were invalid, and were contained.
- Cartesian GP: the target was reached under the scheme "one parent plus four offspring", with ties going to the newer individual.

## Decision

All three are modules of `gefe-gp`, beside the tree module, and all map to the program form of `gefe-expr`.

### Linear GP

A genotype is a sequence of register instructions, up to a maximum length. An instruction writes one register from an operation on registers, inputs and constants. The result is the value of a named register after the last instruction.

- There is no jump and no conditional skip, so the code is straight-line.
- Every register index is checked when the genotype is built, and operators draw indices within bounds. The machine cannot read or write outside its registers, and cannot run longer than the sequence (GP-14).
- The mapping walks the sequence backwards, keeps the instructions that the result depends on, and emits a program.
- Operators: crossover of sequences within the maximum length; mutation of one field; insertion and removal of an instruction.

### Grammar GP

A grammar in gefe is a tree grammar. Each rule has a name and alternatives, and each alternative is an expression pattern with holes that name rules:

```text
model   = term | model + term
term    = weight * product
product = input | product * input
weight  = constant
input   = x0 | x1 | x2
```

- The grammar is compiled to a typed symbol set: every rule becomes a sort, and every alternative a symbol whose arguments are its holes. An alternative that is a single hole becomes a symbol that passes its argument through.
- The genotype is the derivation tree, stored as a typed tree ([ADR-0011](0011-tree-gp.md)). The tree operators exchange and replace subtrees of the same sort, so every individual stays a sentence of the grammar (GP-15).
- The grammar text is untrusted input (GP-16). The parser is bounded in size, in the number of rules and alternatives, and in nesting. The first rule is the start. A grammar is refused, never repaired, when a pattern uses an unknown operation, when a rule cannot be reached from the start, when a rule has no finite derivation, or when the smallest derivation of the start does not fit the limits of the tree.

The example shows the model of the format. Its concrete syntax is fixed in the RFC of the milestone that implements it.

Grammatical evolution, where an integer string is mapped through a grammar, is deferred. The mapping trait already allows a mapping that fails, which that method needs.

### Graph GP

The graph form is the Cartesian one. A genotype is a fixed number of nodes in a row, and one output gene. A node names a symbol and its arguments. A symbol is an operation, or a constant with its value, and an argument is an input or an earlier node. The output gene names the input or the node that gives the result: a program has one output.

- An argument can only point backwards, so the graph has no cycle, by construction.
- The mapping follows the output backwards and emits the nodes that are used. Unused nodes stay in the genotype and cost nothing in evaluation.
- The first operator is point mutation: of a symbol, a constant, an argument or the output gene. The search uses the engine's own scheme of a few parents plus offspring, with ties going to the newer individual, which lets a genotype drift through changes that do not alter its result. This setting is a preset of the facade, because `gefe-gp` does not know the engine ([ADR-0002](0002-workspace-layout.md)).

No graph library is used, and neural architectures are outside the scope (non-goal N-08). GP-20 is declined. The operators that SRC-C lists beyond point mutation stay in the backlog (GP-18).

### One crate, four modules

The four forms share the symbol vocabulary, the limits and the target of their mapping. A boundary between them would follow a taxonomy, not a difference in dependencies or trust ([ADR-0002](0002-workspace-layout.md)).

Inside the crate, the tree, linear and Cartesian modules do not use each other. The grammar module uses the tree module, by design. A check in CI reads the `use` declarations of each module.

## Options considered

For linear GP: the classic form has conditional skips. A skip makes the cost of a program depend on its data, and the mapping to straight-line code would need a choice operation for each skipped instruction. The first form has none; a choice is available as an operation of the language.

For grammar GP:

1. **Grammatical evolution.** The best-known method. Its mapping reuses codons by wrapping, can fail, and small changes to the genotype change the whole derivation.
2. **Derivation trees over a context-free grammar of text.** Faithful to the usual notion of a grammar. The text then has to be parsed into an expression again, with questions of ambiguity that have nothing to do with the search.
3. **Derivation trees over a tree grammar.** Chosen. Each alternative is already an expression, so nothing is parsed twice, and the tree operators preserve validity without any code of their own.

For graph GP:

1. **General graphs on a graph library (SRC-B).** The widest form. A cycle has to be prevented or bounded, validity needs repair after each operator, and a dependency enters the core layer.
2. **The Cartesian form.** Chosen. It needs an array, and it cannot form a cycle.

For the workspace: one crate for each form, as SRC-B proposes, would add three crates that depend on the same two.

## Consequences

- GP-16 is adopted: status Keep. GP-20 is declined.
- A program from the linear or the Cartesian form shares values. The text form and the complexity measure handle sharing ([ADR-0010](0010-expression-language.md)).
- The engine needs nothing new for any of the three forms.
- Whether the four forms stay in one crate is looked at again when the second one is implemented.

## How it could be misread

- **"Grammar GP" as grammatical evolution.** The documentation names the method: derivation trees over a tree grammar. Grammatical evolution is listed as deferred.
- **"Graph GP" as arbitrary graphs.** The documentation says "Cartesian" wherever it describes the form, and says that the graph has no cycle.
- **A grammar as a way to add operations.** A grammar restricts how the built-in operations combine. It cannot define a new one, and the parser refuses a name it does not know.
- **Unused nodes or instructions as waste.** They are part of the method. Results show the size of the genotype and the complexity of the program as two different numbers.
