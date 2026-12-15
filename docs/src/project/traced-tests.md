# Traced Tests

*This page is generated from the trace lines of the tests. It is not edited by hand.*

A test names what it shows, in a comment directly above it:

```rust
// trace: ENG-09 INV-05 TH-24 LIM-population
#[test]
fn the_first_individual_never_gets_worse() { /* ... */ }
```

A name is one of four kinds:

| Kind | Form | Defined in |
|---|---|---|
| A requirement | Its row, such as `ENG-09` | [Requirements](requirements.md) |
| A threat | Its number, such as `TH-24` | [Threat Model](../design/threat-model.md) |
| An invariant | `INV-01` to `INV-12`, in the order of the list | [Core Model](../design/core-model.md#invariants) |
| A limit | The trace name that the RFC of its milestone gives it, such as `LIM-population` | The RFCs, through the [RFC index](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md) |

A line stands above one test, or above a group of tests: a module, or a block of property tests. Nothing but attributes and comments may come between. A line with a name that does not exist is an error, and so is a line above a helper, above a test that is ignored, or above a test that a flag can leave out. A test that only the interpreter leaves out runs with every change, and counts. The generator of this page refuses a line that is wrong, so a page that exists was built from lines that hold.

The tests of the gate scripts name what they show in the same way, with `# trace:` above a test function or a class of them. A test method of a class is listed as `Class.method`.

**What this page shows, and what it does not.** It shows which tests say that they show a row, a threat, an invariant or a limit. It does not show that they do, or that they are enough: that is read in the review of each unit of work, and at the end of each milestone. A name without a test is no finding by itself before its milestone is built.

**No test exists yet.** The first tests come with the first milestone.

## Requirements

None yet.

## Threats

None yet.

## Invariants

None yet.

## Limits

None yet.
