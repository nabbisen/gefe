# ADR-0020: Data input

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decision owner:** Architect
- **Answers:** Q-23
- **Requirements:** SR-02, CLI-07, SAF-14, SAF-24
- **Related:** [ADR-0014](0014-symbolic-regression.md), [ADR-0017](0017-artifacts-and-persistence.md), [ADR-0018](0018-dependencies-and-features.md), [ADR-0022](0022-limits.md); [Execution](../design/execution.md#data-input)

## Context

A user fits their own data from a file (CLI-07). The sources name CSV and JSON and set no limit on either. A data file is input from outside: it can be malformed, huge, or built to make a parser misbehave.

CSV has no single definition. Tools differ on quoting, on line ends, on what an empty cell means and on which words count as numbers.

## Decision

### From memory

Through the Rust API, data is given as columns of `f64` with names. The data set checks it ([ADR-0014](0014-symbolic-regression.md)).

### From a file

The first design reads one format, CSV, through a strict reader in `gefe-artifact`.

| Point | Rule |
|---|---|
| Encoding | UTF-8. A byte-order mark at the start is skipped |
| Lines | Ended by a line feed, with or without a carriage return before it |
| Separator | A comma |
| Header | Required: the first line names the columns. A repeated or empty name is refused. The name of a column that is used is an identifier, as below |
| Quoting | A field may be in double quotes; inside, a double quote is written twice. A line break inside a field is refused |
| Numbers | A decimal number with an optional sign, fraction and exponent. Nothing else: no infinity, no NaN, no hexadecimal form, no digit grouping, no surrounding space |
| Range | A number that is too large for an `f64` is refused |
| Empty cells | Refused. gefe has no notion of a missing value |
| Shape | Every line has as many fields as the header |
| Columns | The target is named by the user. The features are every other column, or the ones the user names. Only columns that are used have to be numeric |

A file that breaks a rule is refused with the line, the column and the rule. Nothing is repaired, skipped or guessed. The message does not repeat what the file contains.

A number is converted by the parser of Rust's core library, which rounds correctly. The reader checks the syntax first, because that parser accepts more than the table allows.

### Bounds

The reader has limits on the size of the file, the number of lines, the number of columns and the length of a field ([ADR-0022](0022-limits.md)). It opens a regular file only, and it counts what it reads: the size that a file system reports is not relied on. It does not recurse and does not panic on any input.

### Identity

The data set of a run is identified by the file digest of the file as read, and by the names of the columns that were used ([ADR-0017](0017-artifacts-and-persistence.md)). Data that is given in memory is identified by the digest of the canonical encoding of the columns that were used, and by their names. A result contains no row.

### Names

A column name is text from outside, and it appears inside formulas that people read and adopt. A column that is used therefore has a name that is an identifier:

- an ASCII letter, then ASCII letters, digits and underscores, up to a maximum length;
- not the identifier of an operation, and not `true` or `false`.

The rule holds for a file and for names given through the Rust API. A column that is not used may have any name. Such a name is never shown.

Under this rule a name cannot contain an operator, a space, a control character or a character that looks like another one. It cannot be taken for a call, or for a definition, whose name starts with an underscore ([ADR-0010](0010-expression-language.md)). In the structured form of a candidate, an input is a number, not a name. Names are still rendered through the escaping of `gefe-report`.

## Options considered

1. **The `csv` crate.** Mature and fast. It is lenient by design, brings four packages, and gefe would still have to add every rule above on top.
2. **A strict reader of gefe's own.** Chosen. The accepted language is small, and it is specified here.
3. **JSON as well.** One more format for the same content. Deferred ([Deferred Functionality](../design/deferred.md)); SR-02 names "CSV or JSON", and CSV is the one that every tool writes.

For empty cells and words such as "NA": accepting them means choosing how to fill or drop, silently. A user who knows their data can prepare it; gefe says exactly which cell stopped it.

For names: escaping keeps a strange name from harming a terminal. It does not keep a formula readable when a column is called `x0 + 1`, or when two columns differ only in letters that look alike. Identifiers beyond ASCII would need tables of such letters; ASCII identifiers need none ([Deferred Functionality](../design/deferred.md)).

## Consequences

- Files that other tools read without complaint can be refused: a file with missing values, or with numbers written with digit grouping. The error says what to change.
- The reader is one more piece of carried code. It is fuzzed ([ADR-0028](0028-testing-strategy.md)).
- A decimal comma is not read. Data from a locale that uses one has to be exported with a decimal point.
- A file whose used columns have names with spaces, signs or letters beyond ASCII is refused until the columns are renamed. The message names the column by its position.

## How it could be misread

- **A refused file as a defect of gefe.** The message names the rule that was broken and the place, and the guide lists the rules on one page.
- **An ignored column as dropped data.** The summary lists the columns that were used, and says how many others the file has.
- **The first line as data.** A header is required. A file whose first line is numeric is refused with that explanation, not read with invented names.
