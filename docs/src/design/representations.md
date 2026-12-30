# Representations and Evaluation

*Part of the [Architecture](architecture.md), stage S2. Status: proposed.*

This page describes what is searched and how it is judged: the GA genotypes, the expression language in which built-in candidates are evaluated, the four GP forms, and symbolic regression. The crates are `gefe-ga`, `gefe-math`, `gefe-expr`, `gefe-gp` and `gefe-sr`. All of them belong to the core layer.

The first sets of genotypes, operators and operations named here are the architect's suggestion. The [Implementation Plan](../project/implementation-plan.md#first-sets) schedules them, and the RFC of each milestone fixes its list.

## GA

Decided in [ADR-0013](../adr/0013-ga-genotypes-and-operators.md).

### Genotypes

| Genotype | Type | Invariant |
|---|---|---|
| Real vector | `Vec<f64>` | None in the type |
| Bit string | `Vec<bool>` | None |
| Integer vector | `Vec<i64>` | None in the type |
| Permutation | `Permutation` | Holds every index from 0 to its length, once each, as `usize` |

`Permutation` has private fields, constructors that check, and a `check()` method that tests call.

### Search spaces

A space says once what the genotypes of a problem look like. It makes the parts that have to agree on it, and it is the check of what belongs to it.

| Space | Declares | Makes |
|---|---|---|
| Real vector | Length; finite bounds for all positions or for each | An initializer that draws within the bounds; the mutations, among them a Gaussian one whose width is a share of the bounds of each position, and the arithmetic crossover, which keep every value within the bounds |
| Bit string | Length | An initializer; bit flip |
| Integer vector | Length; bounds | An initializer; the mutations, which keep every value within the bounds |
| Permutation | Length | An initializer that shuffles; swap and inversion |

A space is checked when it is built: a length of zero or above the maximum, bounds that are not finite, a lower bound above the upper one, or bounds whose difference is not a finite number are refused. The last was added with the RFC of the first milestone: a draw within the bounds multiplies by that difference. A bound of negative zero is stored as positive zero, so that two spaces with numerically equal bounds give the same bits. Every mutation is made from its space, bit flip included, and every part that a space made names its space, so that a builder can refuse parts of two spaces. A mutation leaves a genotype of another length than its space unchanged.

The four spaces implement one trait, `Space`, with the genotype of the space and `contains`. Every initializer, crossover and mutation of `gefe-ga` implements `SpacePart` for the space of its genotype, and names through it the space that it was made from, or none, as one-point crossover and the order crossover do.

**The bounds of a space are written as an inclusive range,** as in `RealSpace::new(10, -5.0..=5.0)` and `IntSpace::new(8, -50..=50)`, or as a list of ranges, one for each position. For an integer space, three whole numbers in a row would compile in every order, and nothing would say that a length and a bound had changed places. A real space is written the same way, so that two spaces of one crate are not written in two ways. The argument is taken through a sealed trait of `gefe-ga`, so that the second family of range types of the language can be added later and no caller changes a line. A range that is open at an end does not compile. A space gives the bounds of a position back as the pair of the lower and the upper one.

Every space has a method `contains`, which says whether a genotype belongs to it: it has the declared length, and every number in it is finite and within its bounds. The facade evaluates a GA genotype through its space. A genotype outside the space is not given to the evaluator: it has the fault `infeasible`. No value that is not finite can therefore be part of a valid individual, or of a result.

Every operator that gefe ships keeps a genotype inside its space, and property tests check it. The fault is there for an operator of the user's own, and its count shows in the report of the generation that made the genotype, which for an operator is generation 1 at the earliest.

### Operators

| Operator | Kind | Implemented for |
|---|---|---|
| One-point, two-point, uniform | Crossover | Any `Vec<T>` |
| Arithmetic | Crossover | `Vec<f64>`, through a space |
| Gaussian, Gaussian by a share of the bounds, uniform reset | Mutation | `Vec<f64>`, through a space |
| Bit flip | Mutation | `Vec<bool>`, through a space |
| Uniform reset, step | Mutation | `Vec<i64>`, through a space |
| Order | Crossover | `Permutation` |
| Swap, inversion | Mutation | `Permutation`, through a space |

An operator for vectors keeps the length. A pairing that is not in the table does not compile.

### What an operator draws

The order and the number of the calls that an operator makes on its stream are part of the reproducibility promise from the first release on, and the documentation of each item states them. The definitions of the operators that the first milestone built are in its RFC. Those that the library's milestone adds are defined in [RFC 002](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md), and stand here as that RFC has them.

`index(n)` is one call of `Rng::index` and `below(n)` one call of `Rng::below`; each can draw more than once, as the kernel defines it. `chance(p)` is one call of `Rng::chance`. A part is given a genotype of the length of its space: for another length it changes nothing and draws nothing. `n` is the length, and for an integer vector `lower` and `upper` are the bounds of a position and `count` the number of values within them.

| Item | Definition |
|---|---|
| Initializer of an integer vector | For each position in order: the value `lower + below(count)` |
| Uniform reset of an integer vector, `reset(per_position)` | For each position in order: `chance(per_position)`, and where it holds, the value `lower + below(count)` |
| Step of an integer vector, `step(per_position, max_step)` | For each position in order: `chance(per_position)`. Where it holds, a value outside its bounds is first set to the nearer bound. Then, with `v` the value, `lo` the larger of `lower` and `v - max_step`, `hi` the smaller of `upper` and `v + max_step`, and `m = hi - lo`: where `m` is zero, nothing more is drawn. Otherwise `k = below(m)`, and the value becomes `lo + k`, or `lo + k + 1` where `lo + k` is not below `v`. Each other value within the step and the bounds has the same chance. No operation on a bound or on a value overflows |
| Initializer of a permutation | The identity, shuffled with one call of `Rng::shuffle` |
| Swap, `swap(per_genotype)` | For `n` of 1: nothing is drawn. Otherwise `chance(per_genotype)`, and where it holds: `i = index(n)`, `j = index(n - 1)`, and `j` is raised by one where it is not below `i`. The values at `i` and `j` change places |
| Inversion, `inversion(per_genotype)` | For `n` of 1: nothing is drawn. Otherwise `chance(per_genotype)`, and where it holds: `start = index(n)`, `count = 2 + index(n - 1)`. The `count` values from position `start` on are put in reverse order. The permutation is taken as a ring: the run can go on from the last position to position 0, and then the two ends change places |
| Order crossover | For `n` of 1, and for parents of two lengths: a copy of the first parent, and nothing is drawn. Otherwise `start = index(n)`, `count = 1 + index(n - 1)`, as two-point crossover draws them. The child takes the `count` values of the first parent from position `start` on, in place, on the ring. The other positions are filled in the order of the ring, from the position after the run, with the values of the second parent that the child does not have yet, in the order in which the second parent holds them from that same position on |
| Arithmetic crossover of real vectors | For parents of two lengths: a copy of the first, and nothing is drawn. Otherwise one number `a` is drawn with one call of `Rng::unit`, for the whole child. For the values `x` and `y` of the first and the second parent at a position, the value of the child is `c = x + a * (y - x)`, held within the two: with `lo` as `x` and `hi` as `y` where `x <= y` holds, and the other way round where it does not, the value is `lo` where `c >= lo` does not hold, `hi` where `c > hi` holds, and `c` otherwise. These are the comparisons by which the real space holds a value within its bounds. Rounding therefore does not put a child outside the bounds of parents that are within them, and parents within the space give a child within it. The rule also says what a zero of either sign and a parent that holds no number give |
| Gaussian mutation by a share of the bounds, `gaussian_share(per_position, share)` | The Gaussian mutation with a standard deviation of its own for each position: `share * (upper - lower)`, computed when the part is made. `share` is above zero and at most 1. The draws are those of the Gaussian mutation. A position whose bounds are one value keeps it |

A swap and an inversion take a chance for a whole genotype, where a mutation of a vector takes one for each position: a permutation has no position that changes alone. The parameter is named `per_genotype` for that reason, beside the `per_position` of a vector. The run of a crossover or of an inversion is taken on the ring, as for two-point crossover: with two cut points on a line, the first and the last position would be part of a run far less often than the middle.

### Mapping

A GA problem that is stated in another type than its genotype, such as a schedule built from a permutation, supplies a `Mapping` ([Core Model](core-model.md#the-parts-of-a-search)). Where the genotype is what the problem is stated in, nothing is written.

## Numbers

Decided in [ADR-0009](../adr/0009-numerics.md).

| What | Computed by | The same on every platform because |
|---|---|---|
| Addition, subtraction, multiplication, division, comparison | The processor, or the compiler's software floats | IEEE 754 fixes the result exactly |
| Minimum and maximum | One comparison, written out | The platform's functions leave the sign of a zero open; a comparison does not |
| Square root, rounding functions | `gefe-math`, in software | Integer and IEEE arithmetic only. The standard fixes these results exactly as well, so a later switch to the processor's instruction changes nothing |
| Exponential, logarithm, trigonometric and hyperbolic functions, power | `gefe-math`, in software | Integer and IEEE arithmetic only, in a fixed sequence |
| Sums over rows | A loop in row order | The order is fixed, and never split across threads |
| Random values | `gefe-core` | Integer arithmetic, and the functions above |

`gefe-math` contains only the functions that gefe uses. Their accuracy is that of the libraries they come from: close to the exact value, not always the nearest float. The crate's tests compare each function, bit for bit, with a pinned reference. A result that is a NaN is compared as a NaN, because nothing fixes the bits of one: whether a result is a NaN is the same on every platform, and which NaN it is, is not promised ([ADR-0040](../adr/0040-nan-results.md)).

## The expression language

Decided in [ADR-0010](../adr/0010-expression-language.md).

### Programs

```rust
pub enum Sort { Number, Truth }

#[non_exhaustive]
pub enum Op { Add, Sub, Mul, Div, /* ... */ }

pub enum Arg {
    /// An input column.
    Input(u32),
    /// A constant.
    Number(f64),
    Truth(bool),
    /// The result of an earlier instruction.
    Value(u32),
}

pub struct Instruction { /* an operation and its arguments */ }

pub struct Program { /* the sorts of the inputs, the instructions, the output */ }

impl Program {
    pub fn new(inputs: &[Sort], instructions: Vec<Instruction>, output: Arg)
        -> Result<Program, ProgramError>;
}
```

`Program::new` refuses a program unless all of the following hold. The interpreter relies on them and checks none of them again.

1. Every argument of every instruction, and the output, refers to an input that exists or to an instruction that comes earlier.
2. Every argument has the sort that its operation requires in that place. A constant number is finite.
3. Every instruction is used, directly or through others, by the output.
4. The number of instructions is within the maximum.

A program is immutable.

### Operations

The suggested first sets. "Undefined when" is where the result is not a finite number.

| Operation | Arguments and result | Undefined when |
|---|---|---|
| `add`, `sub`, `mul` | Two numbers to a number | The result overflows |
| `div` | Two numbers to a number | The divisor is zero, or the result overflows |
| `neg`, `abs` | A number to a number | Never |
| `min`, `max` | Two numbers to a number | Never |
| `sqrt` | A number to a number | The argument is negative |
| `exp` | A number to a number | The result overflows |
| `ln` | A number to a number | The argument is zero or negative |
| `sin`, `cos`, `tanh` | A number to a number | Never |
| `pow` | Two numbers to a number | The result is not a real number, or overflows |
| `less`, `less_or_equal` | Two numbers to a truth value | Never |
| `and`, `or`, `not` | Truth values to a truth value | Never |
| `choose` | A truth value and two values of one sort, to that sort | Never; both branches are always computed |

Each operation has one identifier, the one in the table. It is used in text, in artifacts and in the documentation. The order of the table is the order of operations that the canonical form uses.

`min(a, b)` is `b` where `b < a`, and `a` otherwise. `max(a, b)` is `b` where `a < b`, and `a` otherwise.

### Evaluation

A program is evaluated on a table of input columns.

1. The cost, instructions times rows, is compared with the evaluator's budget. A program over budget is not evaluated: the fault is `budget`.
2. The rows are taken in blocks of a fixed size. Within a block, the instructions run in order, each over the whole block.
3. After each instruction, its results are checked. A value that is not finite ends the evaluation: the fault is `undefined`.
4. The outputs of the blocks, in row order, are the result.

The memory in use for one evaluation is at most the number of instructions times the block size. It is obtained for each evaluation; keeping it from one candidate to the next is an optimization that waits for a measurement ([Deferred Functionality](deferred.md)).

### Complexity

Each input and each constant counts 1. An instruction counts 1 plus the counts of its arguments. The complexity of a program is the count of its output, capped at the largest 64-bit value. It is computed in one pass.

A value that is used twice is counted twice, as it would be read twice in the formula written out.

### Text

The text form of a program is a sequence of definitions followed by one expression:

```text
_1 = x0 * x0
_1 + sin(_1)
```

A value that is used once is written in place. A value that is used more than once gets a name and a line of its own. The text is therefore never longer than a fixed multiple of the program. A program without shared values is a single expression.

| Name in text | Stands for |
|---|---|
| The name of a column | An input. A data set gives every column a name; without names from the user, they are `x0`, `x1`, and so on |
| An underscore and a number | A definition. A column name cannot start with an underscore, so the two never meet |
| The identifier of an operation, followed by a parenthesis | A call of that operation. A column cannot have the name of an operation |

The rule for column names is in [Execution](execution.md#data-input). The reader accepts the same syntax, against a list of input names. It is bounded in length and in nesting, uses explicit stacks, and refuses what it does not recognize.

In the structured form, an input is a number, not a name.

### Canonical form

The canonical form of a program is the result of a fixed procedure. It is the form that is reported, validated, shown and exported.

**The order of values.** Every value of a program, whether a constant, an input or the result of an instruction, has a place in one order. The place depends on what the value is, and never on where it stands in the program.

1. Constants come first, then inputs, then results of instructions.
2. Of two constants: a truth value comes before a number, `false` before `true`, and a smaller number before a larger one.
3. Of two inputs: the lower index comes first.
4. Of two results: the one of lesser height comes first. The height of a result is one more than the greatest height among its arguments, and a constant or an input has height 0. At equal height, the operation that is earlier in the table of operations comes first. For the same operation, the arguments decide, from left to right, by this same order.

Two values have the same place only if they are the same expression. Comparing two values follows one path down the two expressions, so it is bounded by their height and needs no recursion.

**The procedure.** The instructions are taken in their order. For each one, with its arguments already in canonical form:

1. If the operation is `add`, `mul`, `min`, `max`, `and` or `or`, its two arguments are put in the order of values.
2. If an exact rule of the table below applies, the instruction is replaced by the result of the rule, and this step is repeated on the result.
3. If an instruction with the same operation and the same arguments is already present, that one is used in its place.

Afterwards, the instructions that the output no longer needs are removed. Those that remain are put in the order of values, and numbered in that order.

The rules are written for arguments that step 1 has ordered: `x + 0` is met as `0 + x`.

| Exact rule | Why the result is the same |
|---|---|
| A constant `-0` becomes `0` | The two are equal as numbers |
| An operation whose arguments are all constants becomes a constant, if the result is finite | It is computed by the interpreter's own code |
| `0 + x` and `x - 0` become `x` | Adding or subtracting zero returns `x`, or a zero where `x` is a zero |
| `1 * x` and `x / 1` become `x` | Exact in IEEE arithmetic |
| `neg(neg(x))` becomes `x` | Negation changes the sign bit only |
| `abs(abs(x))` and `abs(neg(x))` become `abs(x)` | By the definition of `abs` |
| `min(x, x)` and `max(x, x)` become `x` | By their definition |

The table, with the ordering of step 1 and the merging of step 3, is the whole list of what gefe changes on its own. "The same" is the sameness of [ADR-0010](../adr/0010-expression-language.md): undefined on the same rows, and equal as numbers on all others. Rule 4 of the admission of operations makes this hold through any operation that follows. Every rule yields a smaller expression, so the procedure ends.

**What the canonical form promises.**

| Promise | Limit of the promise |
|---|---|
| Two programs have the same canonical form if they differ only in the order of the arguments of the six operations of step 1, in the order or numbering of their instructions, in instructions that are repeated or not needed, or in the patterns that the rules remove | Two programs that compute the same function by different expressions, such as `x0 + x0` and `2 * x0`, are different candidates |
| The canonical form is the same as the program it was made from | In the sense above: a result can differ in the sign of a zero |
| Its training error is the error of the program it was made from, bit for bit | No error measure depends on the sign of a zero |
| Its complexity is not larger | It can be smaller: a result shows the complexity of the canonical form |

The third promise is checked, not assumed, each time a candidate is brought to canonical form ([ADR-0010](../adr/0010-expression-language.md)).

The identity of a candidate is the digest of the canonical encoding of its canonical form ([Execution](execution.md#artifacts)).

## Tree GP

Decided in [ADR-0011](../adr/0011-tree-gp.md).

A tree is an array of nodes in postfix order. The expression `x0 * sin(x1) + 2.5` is stored as:

```text
x0   x1   sin   *   2.5   +
```

| Part | Design |
|---|---|
| Node | The identifier of a symbol and, for a constant, its value |
| Symbol set | A table: name, sorts of arguments, sort of result, and kind (operation, input, random constant). Checked when built |
| Limits | Maximum number of nodes and maximum depth, set when the representation is configured |
| Checked when configured | The smallest tree of the sort that is asked for fits the limits. A configuration under which no tree can exist is refused, so an initializer never fails |
| Invariants | Well-formed postfix with one root; sorts agree; within the limits |
| Initializers | Grow; full; a ramp over depths that mixes both |
| Crossover | A subtree of one parent replaces a subtree of the same sort in the other |
| Mutations | A new random subtree; another symbol of the same signature; a changed constant; a subtree in the place of a subtree that contains it, which is hoist mutation ([ADR-0031](../adr/0031-milestones.md)) |
| When limits prevent a valid child | A fixed number of tries, then a copy of the first parent |
| Mapping | One pass with a stack of arguments. A node becomes at most one instruction |

Every operation on a tree is a loop. The explicit stacks they use are bounded by the limits of the tree.

## Linear GP

Decided in [ADR-0012](../adr/0012-linear-grammar-graph-gp.md), as are the two forms that follow.

| Part | Design |
|---|---|
| Genotype | A sequence of instructions, up to a maximum length. An instruction: target register, operation, arguments. An argument is a register, an input or a constant |
| Registers | A fixed number. They start at defined values: the inputs first, then zeros |
| Result | The value of one named register after the last instruction |
| Invariants | Every register index is within the number of registers; the length is within the maximum |
| Crossover | Exchange of pieces of the two sequences, within the maximum length |
| Mutations | One field of one instruction; insertion of an instruction; removal of one |
| Mapping | A pass from the end to the start that keeps the instructions the result depends on, then a pass forward that emits them |

There is no jump and no conditional skip.

## Grammar GP

| Part | Design |
|---|---|
| Grammar | Rules with alternatives. An alternative is an expression pattern over the operations of the language, with holes that name rules. The first rule is the start |
| Compilation | Each rule becomes a sort, each alternative a symbol whose arguments are its holes. An alternative that is one hole becomes a pass-through symbol |
| Genotype | The derivation tree, stored as a tree of the previous section over the compiled symbols |
| Operators | The tree operators. They exchange subtrees of the same sort, so every individual stays a sentence of the grammar |
| Refused grammars | A pattern with an unknown operation; a rule that cannot be reached from the start; a rule without a finite derivation; a start rule whose smallest derivation does not fit the limits of the tree; a grammar beyond the parser's limits |
| Mapping | The tree mapping, where each symbol emits the instructions of its pattern |

## Graph GP

| Part | Design |
|---|---|
| Genotype | A fixed number of nodes in a row, and one output gene. A node: a symbol and its arguments. A symbol is an operation, or a constant with its value. An argument is an input or an earlier node. The output gene names an input or a node |
| Invariants | Every argument points to an input or to a node with a lower index |
| Mutation | A point mutation changes a symbol, a constant, an argument or the output gene, within the invariants |
| Search | A preset of the facade, which knows both the engine and this representation: a few parents plus offspring, with ties to the newer individual |
| Mapping | A pass backwards from the output marks the nodes in use; a pass forward emits them |

A graph in this form cannot contain a cycle.

## Symbolic regression

Decided in [ADR-0014](../adr/0014-symbolic-regression.md).

### Data and sets

| Part | Design |
|---|---|
| Data set | Named columns of finite `f64` values: features and one target. At least one row |
| Split | A shuffle of the row numbers, cut by the shares that were asked for. It draws from the stream of the split seed, a setting of its own apart from the seed of the search. The assignment is recorded as the split seed, the sizes and a digest |
| Training set | What the search sees |
| Validation set | Used after the search, to choose within the front |
| Test set | Optional in the Rust API; a fit of the experiment command always sets one aside. Used once, after that choice: to report, and by the gates that measure error. Governed execution measures on the rows that its policy names instead ([ADR-0024](../adr/0024-validation-gates.md)) |

Two runs on the same data with the same split settings use the same rows, whatever their seeds. Runs with different seeds can therefore be compared.

### The problem

`Regression` implements `Evaluate<Program>`.

| Part | Design |
|---|---|
| Objectives | The training error, minimized; then the complexity, minimized |
| Training error | The mean squared error by default |
| Limits it enforces | The budget of one evaluation; the maximum complexity |
| Faults it returns | `budget`, `limit`, and `undefined` when the candidate is undefined on a training row or its error is not finite |

### Metrics

For a candidate with outputs `p` and a set with targets `y` of `n` rows:

| Metric | Definition |
|---|---|
| Mean squared error | The sum of `(p - y)^2` in row order, divided by `n` |
| Root mean squared error | The square root of the above |
| Mean absolute error | The sum of `abs(p - y)` in row order, divided by `n` |
| Coefficient of determination | One minus the sum of `(p - y)^2` over the sum of `(y - mean of y)^2`. Absent when the targets of the set are all equal |

A metric whose value is not finite is absent, and shown as absent. A metric of a set on which the candidate is undefined on some row is absent as well. No measure depends on the sign of a zero.

### The front

The archive is a collector of the standard engine ([Core Model](core-model.md#the-standard-engine)), so it is fed by the engine and not by a driver.

1. During the search, the archive holds at most one entry for each complexity from 1 to the maximum: the valid individual with the least training error among those it was offered at that complexity. An individual replaces an entry only with a smaller error, so of two equals the one found first stays.
2. The engine offers every evaluated individual to the archive, in the order of identifiers.
3. After the search, the program of each entry is brought to canonical form, and the entry takes the complexity of that form. Its error does not change.
4. Entries that have become the same candidate are one entry: the one with the lowest identifier stays.
5. Of the entries with the same complexity, the one with the least error stays, and of equals the one with the lowest identifier.
6. An entry is dropped if an entry of lower complexity has an error that is not larger. What remains is the front: at most one entry for each complexity, and an error that falls as the complexity rises.
7. The entries of the front are measured on every set.
8. The entry with the least validation error is marked as recommended; among equals, the least complex. An entry whose validation error is absent is not recommended, and if every one is, none is.

A result lists the entries of the front by complexity. Each carries the identifier, the generation of birth and the parents of the individual it came from.
