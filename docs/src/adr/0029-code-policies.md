# ADR-0029: Code policies

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-32
- **Requirements:** SAF-12, SAF-16, SAF-22, SAF-23, SAF-26, SAF-28, GP-21, REP-13, REP-15
- **Related:** D-06; [ADR-0002](0002-workspace-layout.md), [ADR-0008](0008-faults-and-errors.md), [ADR-0009](0009-numerics.md), [ADR-0015](0015-parallel-evaluation.md), [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0020](0020-data-input.md), [ADR-0028](0028-testing-strategy.md), [ADR-0030](0030-supply-chain.md), [ADR-0033](0033-ci-and-gates.md); [Safety Design](../design/safety.md#arithmetic)
- **Supersedes in part:** [ADR-0019](0019-entry-points-and-jobs.md): what "reads no environment variable" covers

## Context

The owner asks for attention to unsafe arithmetic. SRC-C forbids `unsafe` in the core and representation crates. The [Threat Inventory](../project/threat-inventory.md) adds integer truncation and overflow in sizes, indices and counters, which no source answers (TH-31), and the requirement that no input causes a panic (SAF-22).

A policy that nobody checks decays. Each rule below therefore names what checks it.

**Verified**, with the installed toolchain ([Security and Reliability Review](../design/security-review.md#evidence), checks 3, 7, 8 and 9):

- The lints named below exist, and each reported the case written for it: seventeen cases, for sixteen lints and the ban on `unsafe`.
- A configured list of forbidden methods and macros reported every forbidden call in two probes, fourteen in all: a fused multiply-add, two math functions of the platform, a read of an environment variable, a read of each clock, the minimum and the maximum of two floats, both ways of starting a thread without a stack size, a rename, a file creation that truncates, and the two printing macros that end a line. It did not report a square root, an absolute value, a comparison, a thread started through a builder, an exclusive creation, or a write whose error is handled.
- One lint of the toolchain recommends replacing `a * b + c` by a fused multiply-add. It is off unless someone enables it or the group it belongs to. It has to stay off.
- In the standard library, the minimum and the maximum of two floats are not fixed for zeros of different sign; starting a thread through a scope panics when the system refuses, and reads an environment variable for the stack size; the printing macros panic when a write fails (check 8). All four of them, `print!`, `println!`, `eprint!` and `eprintln!`, end in one function that panics (check 9).
- Five arithmetic results, computed in safe code from inputs behind the standard library's barrier against optimization, differ between the default floating-point environment and each of five changed ones, in a debug build and in a release build alike (check 7).
- The library's documentation calls a change of the rounding mode, or of the treatment of subnormal numbers, undefined behaviour: the compiler assumes the default environment and optimizes on that assumption (check 9).
- The standard library reads the variable `RUST_BACKTRACE` in three places: in the panic hook that it installs, in its handler for a failed allocation, and when a backtrace is captured by a call (check 9).

## Decision

### Rules, and what checks each

| Rule | Checked by |
|---|---|
| **No `unsafe` code in any gefe crate.** All fifteen, not only the core layer | `forbid(unsafe_code)` in every crate |
| **No input causes a panic.** A function that takes input returns a result. In code that is not a test: no `unwrap`, no `expect`, no `panic!`, no `unreachable!`, no `todo!`, no `unimplemented!` | Lints, as errors. Property tests and fuzzing of every reader (SAF-22) |
| **An index that comes from input is checked.** Indexing that can panic is not used in the crates that read input | A lint, as an error in those crates |
| **Sizes, counts and indices are computed with checked operations** where a value comes from input or from a candidate. An overflow is an error or counts as above the limit, never a small number (SAF-26) | A lint on unchecked arithmetic, as an error in the crates that read input and in the cost computation. Property tests at the edges of each type |
| **No conversion that can lose a value silently.** A conversion between integer types uses a checked form. A float becomes an integer only after a range check | Lints, as errors |
| **A number that a result depends on has a width that no platform changes.** Counts and indices in results are 64 bits wide, and the number of a generation, with what is counted in generations, is 32 bits wide. `usize` is used for memory only | Review. The tests for a 32-bit target ([ADR-0028](0028-testing-strategy.md)) |
| **Floats are compared by the total order or by a stated rule**, never by `==` without a comment that says why it is exact | A lint |
| **No fused multiply-add, no math function of the platform, and no minimum or maximum of the standard library**, wherever a result is computed. The smaller and the larger of two floats are taken by a comparison ([ADR-0009](0009-numerics.md)) | The list of forbidden methods. The lint that recommends fused multiply-add stays off |
| **Sums are taken in a fixed order** ([ADR-0009](0009-numerics.md)) | Review. Determinism tests |
| **No loop over a hash map or a hash set** where the order can reach a result or a file | A lint, as an error |
| **No recursion whose depth depends on input or on a candidate** (GP-21) | Review. Stress tests on a thread with a small stack |
| **No hidden input.** No code of gefe reads an environment variable, and none captures a backtrace, which would read one. Each command installs a panic hook of its own, so that the hook of the standard library, which reads one, is never reached. The wall clock is read in one place in each command, for timestamps. The monotonic clock is read in one place in the drivers, and elapsed time is compared with a limit; no point in time is computed (SAF-12, REP-13) | The list of forbidden methods, with the one place of each clock exempted by a reviewed line |
| **Threads are started through a builder, with a stack size**, never through the calls that panic when the system refuses ([ADR-0015](0015-parallel-evaluation.md)) | The list of forbidden methods |
| **A file is created by the call that fails if the name exists.** Nothing is renamed, and nothing is truncated ([ADR-0017](0017-artifacts-and-persistence.md)) | The list of forbidden methods |
| **Nothing is printed with a macro that panics**: not with `print!`, `println!`, `eprint!` or `eprintln!`. Libraries write nothing to standard output or standard error. A command writes to a handle and handles the error: a failed write of a result is a system fault | The two lints on printing to a standard stream, as errors in every crate. The list of forbidden macros |
| **Text from outside is escaped where it becomes output**, in `gefe-report` and nowhere else (SAF-23) | The dependency rules. Tests that send hostile text through every output |
| **No build script and no procedural macro in a gefe crate** | The check of the workspace's manifests |

Where a lint has to be silenced, the line carries the reason, and the reason is reviewed.

### The floating-point environment

A result is promised for the default floating-point environment: rounding to nearest, with subnormal numbers. Rust assumes that environment too. Its library calls a change undefined behaviour, because the compiler computes and rearranges on that assumption. No code of gefe changes the environment, and none could without `unsafe`.

A host program, or a library in it, can still change the environment of a thread, and a new thread can start with the environment of the thread that created it: in check 7 of the review it did. gefe cannot prevent that. It can look for it.

- `gefe-math` has a function that computes five results whose bits depend on the rounding direction and on the treatment of subnormal numbers, and compares them with the expected bits. It is safe code and takes a few operations.
- **Its inputs are values that the compiler does not know**: they pass through the standard library's barrier against optimization. The five results are then computed when the program runs, not when it is built. The probe of check 7 was built this way, and gave the same output in a debug build and in a release build. gefe's own tests do not change the environment: that needs `unsafe` code, and a test could not rely on what a program does once it is outside the language ([ADR-0028](0028-testing-strategy.md)).
- Every driver of gefe calls it before a run starts, and every worker calls it before its first evaluation. If it fails, the run ends with a system fault that says so. Where the check sees a difference, no result is produced (REP-15).
- The check sees the environment at the moments it runs. Code of the user's own that changes the environment during a run, and changes it back, is not seen.
- **It is a help against a mistake, and no guarantee.** A program in which the environment was changed is outside what the language defines, and nothing that runs inside such a program can promise what it will notice. The barrier is the compiler's best effort, by the library's own words.

### Panics that remain

Three cannot be excluded by rules, and are handled as follows.

- **Memory cannot be allocated.** The process ends. On its way the standard library prints a line, and reads the variable `RUST_BACKTRACE` to decide whether a backtrace follows. That handler cannot be replaced in stable Rust. No result exists at that point, so the variable changes what is printed and nothing else. The estimate at admission makes the case unlikely for a job ([ADR-0022](0022-limits.md)).
- **A check inside gefe fails.** This is a defect. It surfaces as a system fault where the code can return one.
- **Code that a user supplies panics.** The run ends as a system fault ([ADR-0008](0008-faults-and-errors.md)).

At the outermost level of each command, and nowhere else, a panic is turned into the exit status for a system fault, and for a job into the state `failed` where the process can still write. A command never goes on after a panic. The commands are built so that a panic unwinds, and a test runs the outermost function with a body that panics.

**Each command installs a panic hook of its own, as the first thing it does.** The hook writes one line to standard error: that a defect in gefe ended the command, with the place in the code. It reads no environment variable, it escapes what it prints, and it ignores a failed write. The hook of the standard library is thereby never reached in a command.

The libraries install no hook. In a program of the user's own, the hook of that program applies, and by default it is the standard library's.

A program of the user's own that is built to abort on a panic ends at once. Nothing of gefe's runs after that.

Whoever reads an exit status reads it fail-closed: **only 0 is success** (SAF-28). A process that was ended from outside, or that ended in a way the table of [ADR-0019](0019-entry-points-and-jobs.md) does not list, did not succeed.

### Escaping

Text that comes from a file, from an argument or from a caller reaches a person in three kinds of output. For each, `gefe-report` has one function.

| Output | Made harmless |
|---|---|
| A terminal | Control characters and the characters that change the direction of text are replaced by a visible form |
| A report in HTML or SVG | The characters with a meaning in markup are escaped. No text from outside is ever written as markup |
| A table for a spreadsheet, if one is built | A cell that would be read as a formula is written as text |

- **A message about a file names the place and the rule, and does not repeat the content** ([ADR-0017](0017-artifacts-and-persistence.md), [ADR-0020](0020-data-input.md)).
- **A message about the command line passes the same escaping**, also when a library for arguments wrote it.
- **Names are restricted where they enter**: a column that is used has a name that is an identifier ([ADR-0020](0020-data-input.md)). Escaping does not rely on that.

### Lints and warnings

- The lists of lints, of forbidden methods and of forbidden macros are part of the workspace's manifest and configuration, so that every crate inherits them.
- CI treats every warning as an error. The source code does not, so that a new compiler version does not break a user's build.
- Public items are documented, and a missing document is a warning.

### Changes that need a second look

A change to any of the following names the ADR or RFC it rests on, and is reviewed by the architect before it is merged:

- the formats of the job file, the policy file, the records, the result and the bundle;
- a reader or a parser;
- the gates, admission, verification, and the code that computes a digest;
- the canonical form of an expression, and the generator;
- the lists of lints, of forbidden methods and of forbidden macros.

A test holds the fields of each format against a reviewed list, so that a field cannot be added without this review.

### What this changes in an earlier record

[ADR-0019](0019-entry-points-and-jobs.md) said that no entry point reads an environment variable. That holds for gefe's own code, and for everything that can reach a result. The standard library reads one variable while a process ends for lack of memory, to decide how much it prints, and gefe cannot keep it from doing so (the rule on hidden input above). Everything else in that record stands.

## Options considered

For `unsafe`: forbidding it in the core only (SRC-C) leaves the readers and the commands free to use it, where hostile input arrives. Forbidding it everywhere costs nothing today, because no design of stage S2 needs it.

For panics from input: catching panics at the boundary of each library hides defects and needs the standard library. Returning errors, with lints against the constructs that panic, removes the cause.

For overflow: relying on the checks that a debug build adds leaves release builds unchecked, and a library cannot set the build options of its users. Checked operations in the code hold in every build.

For the escaping of output: escaping at each place of output is easy to forget once. One crate that all output passes through can be tested as a whole.

For the floating-point environment:

1. **Say in the documentation that it must be the default.** Costs nothing. A host program that breaks the condition gets different results without a word.
2. **Set the environment at the start of a run.** It would make the condition true. It needs `unsafe` code, and it changes the state of the caller's thread.
3. **Check it, and end the run with a system fault where the check sees a change.** Chosen. Safe code, a few operations, and a clear message. The check is a help against a mistake, and no guarantee.

## Consequences

- Code that handles input is more verbose: `get` in place of an index, `checked_mul` in place of `*`.
- Some lints report code that is correct. Each such place carries a reason.
- The rule on fused multiply-add costs speed where a processor has the instruction. Results stay the same everywhere.
- A change to a format or a gate is slower than other changes, by design.
- A program that runs gefe in a changed floating-point environment gets an error where it used to get numbers, where the check sees the change. That is the purpose.

## How it could be misread

- **"No `unsafe`" as "no unsafe code runs".** The standard library and the admitted dependencies contain `unsafe` code. The rule is about gefe's own crates, and the documentation says so.
- **"No panic from input" as "never panics".** The three remaining cases are listed above and in the user documentation.
- **An exit status other than those listed as unknown.** Only 0 is success. The documentation of the commands says this in the first line of the table.
- **The check of the floating-point environment as a guarantee.** It is taken at the start of a run and of each worker, inside a program that the language no longer describes once the environment was changed. The documentation calls it a help against a mistake, and says what it does not see.
- **"No environment variable" as a statement about a whole process.** It is about gefe's own code, and about what can reach a result. A program that uses the library keeps its own panic hook and its own reads, and the standard library reads one variable while a process ends for lack of memory.

## Open points

- The exact lists are written into the workspace with the first milestone, and tuned there.
- Overflow checks in the release builds of the commands are a build setting, decided with CI.
