# ADR-0010: Expression language, evaluation and simplification

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-13 with [ADR-0009](0009-numerics.md), and Q-15. Settles conflict X-11 for what gefe interprets; the rest of X-11 is decision D-08
- **Requirements:** EVL-01, EVL-02, EVL-09, GP-06, GP-10, GP-21, SR-06, SR-07, SR-11
- **Related:** [ADR-0008](0008-faults-and-errors.md), [ADR-0011](0011-tree-gp.md), [ADR-0012](0012-linear-grammar-graph-gp.md), [ADR-0014](0014-symbolic-regression.md), [ADR-0022](0022-limits.md); [Representations and Evaluation](../design/representations.md#the-expression-language)

## Context

Evolved candidates are the one kind of code that gefe runs without anyone having read it. The sources contain them in three ways (conflict X-11): budgets and "safe arithmetic" in SRC-A, a sandbox in SRC-B, plain in-process evaluation in SRC-C.

The usual "safe arithmetic" of GP is the protected operator: a division that returns 1 when the divisor is zero. The formula that a person then reads is not the function that was computed.

The owner requires that simplification preserves meaning (SR-07). No source says what "the same" means in floating-point arithmetic, where `(a + b) + c` and `a + (b + c)` differ.

Four GP representations are required (GP-01). If each had its own interpreter, there would be four places where a candidate can misbehave.

**Verified.**

- In a sketch, tree, grammar, linear and Cartesian genotypes were all mapped to the program form below and evaluated by one interpreter ([Architecture](../design/architecture.md#evidence), check 11).
- Checking every intermediate value for finiteness cost 1.5 times the bare arithmetic for expressions made of arithmetic alone, and 1.05 times for expressions with function calls (check 7).
- While sketching, a constructor that left one unused argument unchecked allowed the interpreter to read outside its values. The rule that came out of it is rule 2 below.

## Decision

### One language

`gefe-expr` defines the language in which every built-in candidate is evaluated. It depends on `gefe-math` and on nothing else.

A **program** is straight-line code: a list of instructions, and an output. Each instruction applies one operation to arguments, and an argument is an input, a constant, or the result of an earlier instruction. The output names the result of the program in the same way. There is no jump, no loop, no call and no memory.

1. **Evaluation ends, and its cost is known before it starts**: the number of instructions times the number of rows.
2. **A program is checked when it is built.** The constructor validates every argument of every instruction: it refers to something that exists and comes earlier, and its sort fits. The interpreter reads only what the constructor has validated.
3. **Nothing in the language recurses.** Building, evaluating, copying, comparing, hashing, printing, parsing and simplifying a program are loops over its instructions (GP-21).
4. **A program has no unused instruction.** Every instruction contributes to the output.

Every GP representation maps its genotype to a program ([ADR-0011](0011-tree-gp.md), [ADR-0012](0012-linear-grammar-graph-gp.md)). A value that a genotype uses twice stays shared in the program.

### Sorts and operations

A value has one of two sorts: a number, which is an `f64`, or a truth value. An operation states the sorts of its arguments and of its result.

The set of operations is closed: an enumeration in `gefe-expr`. An operation is admitted under five rules.

1. It is a pure function of its arguments.
2. It is computed by IEEE arithmetic and `gefe-math` alone ([ADR-0009](0009-numerics.md)).
3. It has at most three arguments.
4. It does not turn a positive zero and a negative zero into two different finite results. This keeps simplification exact.
5. Its name says what it computes. No operation is a "protected" variant under a plain name. A composition that is defined everywhere is written as what it is: `ln(abs(x))`.

The first sets are arithmetic, the common functions, comparison, logic and choice. A choice computes both of its branches. The list for each milestone is fixed in its RFC.

A user who needs other primitives writes a mapping and an evaluator of their own over the generic tree genotype. That code is the user's, and falls under decision D-08.

### Defined and undefined

For one row of finite inputs, a program is **defined** if every instruction yields a finite value. Otherwise it is **undefined** on that row.

A candidate that is undefined on any row it is evaluated on has the fault `undefined`. Evaluation checks every instruction's values, so a value that is infinite cannot turn back into a finite one further on.

### Bounds

- **Size.** A program has a maximum number of instructions. A larger one has the fault `limit`.
- **Cost.** An evaluator has a budget. A program whose cost exceeds it has the fault `budget`, and is not evaluated at all.
- **Memory.** Evaluation works through the rows in blocks of a fixed size. Its memory is bounded by the size of the program, not by the size of the data.

### Text

`gefe-expr` writes and reads one text syntax: infix arithmetic with the usual precedence, function calls by name, decimal numbers. A value that is used more than once is written as a named definition before the expression that uses it, so the text of a program never grows faster than the program. Reading is bounded in length and nesting, and does not recurse.

A name in a formula can be read in one way only. The name of a definition starts with an underscore. The name of an input never does, and no input has the name of an operation or of a constant ([ADR-0020](0020-data-input.md)).

The structured form in an artifact is the list of instructions. Writing a program and reading it back gives the same program (GP-06).

### Complexity

The complexity of a program is the number of operations, inputs and constants in the expression written out in full: a shared value counts each time it is used. The count saturates. It is the same for every representation of the same expression.

### Sameness, and exact simplification

Two programs are **the same** if, for every row of finite inputs, both are undefined, or both are defined and their results are equal as numbers. A positive and a negative zero are equal as numbers.

A rule of simplification is **exact** if its result is always the same as its input in this sense. gefe applies only exact rules on its own, of four kinds:

- computing an operation whose arguments are all constants, with the interpreter's own code;
- removing a pattern that changes nothing, such as `x + 0`, `x * 1` or a double negation;
- merging two instructions that compute the same thing;
- ordering the arguments of a commutative operation.

The rules themselves are one table, in [Representations and Evaluation](../design/representations.md#canonical-form). That table is the whole list. A rule is added to it through an ADR, with a proof by cases in the reference documentation and a property test against the interpreter.

Rules that hold for real numbers and not for floats are not exact: reassociation, distribution, `x - x` as zero when `x` can be undefined, `ln(exp(x))` as `x`. gefe offers them only as an explicit step that makes a **derived candidate**. A derived candidate has its own identity, is evaluated and validated by itself, and is shown with its difference from the original (SR-11).

### The canonical candidate

The canonical form of a program is the result of one fixed procedure: the exact rules, applied from the inputs towards the output, and one order for arguments and for instructions. The order is defined on what a value is, and never on where it stands in a program, so the procedure does not depend on how its input was numbered. Procedure and order are specified in [Representations and Evaluation](../design/representations.md#canonical-form).

The identity of a candidate is the SHA-256 digest of the canonical encoding of its canonical form.

The canonical form promises less than one form for each function. Two programs that differ only in the order of arguments, in the numbering of instructions, in repeated instructions or in the patterns that the rules remove have the same canonical form. Two programs that compute the same function by different expressions have different ones, and are different candidates.

What is reported, validated, shown and exported is the canonical form.

- Its complexity can be smaller than the complexity found during the search. A result shows the complexity of the canonical form.
- Its training error is the same, bit for bit. gefe computes it again on the canonical form, and a difference from the error found during the search is a system fault ([ADR-0008](0008-faults-and-errors.md)): a rule or a mapping is wrong, and no result is given.

## Options considered

For containment of candidates:

1. **Protected operators.** No candidate is ever invalid. The shown formula is not the computed function.
2. **A sandbox around evaluation (SRC-B).** Contains anything. A heavy dependency or a process boundary, for code that gefe wrote and can bound by construction.
3. **Evaluate freely, check the final value (SRC-C).** Fastest. An infinite intermediate value can vanish again, so "defined" would depend on the path, and exact simplification would have no footing.
4. **A language that cannot loop, checked at every step.** Chosen.

For the program form:

1. **An interpreter for each representation.** Each is simple. Four places to bound, test and review.
2. **Trees as the common form.** Natural for tree GP. Linear and graph candidates share values, and a tree would copy them, exponentially in the worst case.
3. **Straight-line programs.** Chosen. Trees, register code and graphs all reduce to it without loss.

For simplification:

1. **Algebraic rules applied silently.** Shorter formulas. The reported candidate is not the evaluated one.
2. **No simplification.** Nothing to get wrong. Unreadable results.
3. **Exact rules by default, others as derived candidates.** Chosen.

## Consequences

- The cost of the finite check, measured at 1.5 times for pure arithmetic, is accepted. Correctness comes before performance in the owner's order.
- Many random candidates are invalid under some primitive sets ([ADR-0008](0008-faults-and-errors.md)). The choice of the default set for each sample problem has to keep the share of valid candidates high; this is part of the milestone that adds the set.
- A program cannot express iteration or recursion. Problems that need them are outside the built-in language.
- The identity of a candidate does not depend on the representation that found it.

## How it could be misread

- **`a / b` as "safe" division.** It is division. Where `b` is zero the candidate is invalid. The documentation of each operation states where it is undefined.
- **"Simplified" as "equivalent in algebra".** In gefe it means "the same on every input, bit for bit, up to the sign of zero". A form that is only algebraically equal is called derived, never simplified.
- **Canonical as "unique".** Two candidates with different identities can still be the same function. An identity says which expression a candidate is, and the documentation of the identity says so.
- **Complexity as "number of instructions".** A shared value counts each time it is used, so that the number matches the formula a person reads. The glossary gives the definition.
- **A choice as "only one branch runs".** Both branches are computed, and both have to be defined. The documentation of the operation says so.

## Open points

- The operations of each milestone, and the maximum sizes, are fixed in the milestone's RFC ([ADR-0022](0022-limits.md)).
