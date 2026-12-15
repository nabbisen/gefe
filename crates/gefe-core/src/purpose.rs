//! The labels of the purposes for which a key is derived.
//!
//! A stream of gefe belongs to a purpose: `root.derive(purpose::VARIATION)`,
//! and below it whatever that purpose names. Each purpose has one label, and
//! no label is used twice. All six are defined here, also those that a later
//! part of gefe uses first, so that none can be taken a second time.
//!
//! | Constant | Label | The root key is the one of | Below the purpose | Used for |
//! |---|---:|---|---|---|
//! | [`INITIALIZATION`] | 1 | The seed of the run | Generation, then slot | Creating the individual of that slot |
//! | [`VARIATION`] | 2 | The seed of the run | Generation, then slot | Choosing the parents of that child and making it |
//! | [`DATA_SPLIT`] | 3 | The seed of the split | — | Assigning the rows of a data set to its sets |
//! | [`CALLER`] | 4 | The seed of the run | Whatever the caller derives | Anything that a caller's own code needs |
//! | [`DOMAIN_POINTS`] | 5 | The identity of a candidate | — | The points at which a declared domain is checked |
//! | [`TEST_VECTORS`] | 6 | The identity of a candidate | — | The inputs of the test vectors of a candidate |
//!
//! Code of a caller that needs random numbers of its own derives them below
//! [`CALLER`], and nowhere else. Its results then never depend on a draw that
//! gefe makes, and gefe's never on one of the caller.

/// Creating the individuals of a generation.
pub const INITIALIZATION: u64 = 1;

/// Choosing the parents of a child and making it.
pub const VARIATION: u64 = 2;

/// Assigning the rows of a data set to its sets.
pub const DATA_SPLIT: u64 = 3;

/// Anything that a caller's own code needs.
pub const CALLER: u64 = 4;

/// The points at which a declared domain is checked.
pub const DOMAIN_POINTS: u64 = 5;

/// The inputs of the test vectors of a candidate.
pub const TEST_VECTORS: u64 = 6;
