# ADR-0011: Tree GP

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-08. Settles conflict X-26
- **Requirements:** GP-03, GP-04, GP-07, GP-08, GP-10, GP-11, GP-12, GP-21
- **Related:** [ADR-0004](0004-core-abstraction.md), [ADR-0010](0010-expression-language.md), [ADR-0012](0012-linear-grammar-graph-gp.md), [ADR-0031](0031-milestones.md); [Representations and Evaluation](../design/representations.md#tree-gp)
- **Superseded in part by:** [ADR-0031](0031-milestones.md), which is proposed: the list of tree mutations. Hoist mutation is added

## Context

The sources store a tree in two ways (conflict X-26): as boxed nodes in SRC-B, and as one flat array in postfix order in SRC-C. SRC-C argues by speed and says that it has no measurement.

A tree of boxed nodes is walked by recursion. The depth of that recursion is the depth of the tree, and a deep enough tree overflows the stack, even when it is merely dropped. Requirement GP-21 excludes recursion to a depth that a candidate decides.

**Verified.** A sketch of the design below ran tree GP for 80 generations and 24,140 evaluations. Every tree of the final population kept its invariants, and no operation recursed ([Architecture](../design/architecture.md#evidence), check 11). No speed was measured, and none is claimed.

## Decision

### Storage

A tree is one contiguous array of nodes in postfix order: the arguments of a node come before it, and the last node is the root. A node holds the identifier of its symbol and, for a constant, its value.

- A subtree is a contiguous piece of the array.
- Size, depth and the bounds of a subtree are found by a loop with an explicit stack, whose size is bounded by the limits below.
- Crossover and mutation cut and join pieces of arrays.

The fields are private. A tree is built only through constructors that check it.

### Symbols

A symbol set is a table: for each symbol, its name, the sorts of its arguments, the sort of its result, and what it is: an operation, an input, or a constant drawn at random when the node is created.

A symbol set is checked when it is built. It is refused if some sort has no finite tree, since no tree of that sort could ever be completed.

Trees are generic over the symbol set. The built-in set maps to the operations of `gefe-expr`. A user's own set is used with a mapping and an evaluator that the user writes ([ADR-0010](0010-expression-language.md)).

The first milestone uses one sort. The storage carries sorts from the start, because grammar GP is built on them ([ADR-0012](0012-linear-grammar-graph-gp.md)). Offering sorts of the user's own as a public feature is requirement GP-11, which stays in the backlog; it needs no change to the storage.

### Limits and invariants

A tree has a maximum number of nodes and a maximum depth. Both are hard: no constructor and no operator produces a tree beyond them.

The limits are checked against the symbol set when the representation is configured. If the smallest tree of the sort that is asked for does not fit them, the configuration is refused. An initializer therefore always has a tree to return, and its signature needs no error ([ADR-0004](0004-core-abstraction.md)).

The invariants, which `check()` tests (GP-07):

1. The array is a well-formed postfix expression with one root.
2. Every argument has the sort that its place requires.
3. The number of nodes and the depth are within the limits.

### Operators

- **Initialization**: grow, full, and a ramp over depths that mixes the two.
- **Crossover**: a subtree of one parent replaces a subtree of the same sort in the other.
- **Mutation**: a new random subtree; a different symbol of the same signature at one node; a changed constant.

An operator that cannot produce a valid tree within the limits after a fixed number of tries returns a copy of its first parent (GP-03, and rule 5 of [ADR-0004](0004-core-abstraction.md)).

### Bloat

Growth is held in three ways (GP-04):

1. The hard limits above.
2. Complexity as an objective after the error ([ADR-0014](0014-symbolic-regression.md)).
3. A program larger than the evaluator's limit is invalid ([ADR-0010](0010-expression-language.md)).

A weighted penalty on size is not part of the first design ([Deferred Functionality](../design/deferred.md)).

### Mapping

A tree over the built-in symbols maps to a program in one pass. Each node becomes at most one instruction, so the program is never larger than the tree.

## Options considered

1. **Boxed nodes (SRC-B).** The textbook form, and the easiest to write. Recursion in every operation, down to dropping a value; one allocation for each node.
2. **Nodes in an arena, linked by index.** No recursion is forced, and edits are cheap. Operators have to manage free slots, and a subtree is not contiguous.
3. **A flat postfix array.** Chosen. Every operation is a loop, a tree is one allocation, and a copy is a copy of memory. The reason is safety. SRC-C's argument from speed was not checked.

For limits: checking after the fact and discarding oversized children wastes evaluations and moves the closure property from the operator to the engine. The operator keeps it.

## Consequences

- Finding a subtree's start costs a scan of that subtree. Operators are linear in the size of the tree, which is bounded.
- GP-12 is adopted: status Keep.
- A second tree representation is not needed for typing or for grammars.

## How it could be misread

- **Depth and size limits as soft targets.** They are hard: no tree in a population ever exceeds them. The documentation says "maximum", and a property test checks it.
- **A returned copy as a failed operator.** When limits prevent a valid child, the child is a copy of a parent. This is by design. The documentation of each operator says when it returns a copy, and a limit set too tight shows in the generation reports as a falling count of distinct fitness values.
