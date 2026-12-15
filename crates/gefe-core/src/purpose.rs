//! The purposes for which a key is made from a root key.

#[cfg(test)]
mod tests;

/// What the key below a root key is for.
///
/// A stream of gefe belongs to a purpose: `root.for_purpose(Purpose::Variation)`,
/// and below it whatever that purpose names. A root key gives nothing but the
/// key of a purpose, so no stream is without one.
///
/// | Purpose | Label | The root key is the one of | Below the purpose | Used for |
/// |---|---:|---|---|---|
/// | [`Initialization`](Purpose::Initialization) | 1 | The seed of the run | Generation, then slot | Creating the individual of that slot |
/// | [`Variation`](Purpose::Variation) | 2 | The seed of the run | Generation, then slot | Choosing the parents of that child and making it |
/// | [`DataSplit`](Purpose::DataSplit) | 3 | The seed of the split | — | Assigning the rows of a data set to its sets |
/// | [`Caller`](Purpose::Caller) | 4 | The seed of the run | Whatever the caller derives | Anything that a caller's own code needs |
/// | [`DomainPoints`](Purpose::DomainPoints) | 5 | The identity of a candidate | — | The points at which a declared domain is checked |
/// | [`TestVectors`](Purpose::TestVectors) | 6 | The identity of a candidate | — | The inputs of the test vectors of a candidate |
///
/// **Code of a caller takes [`Caller`](Purpose::Caller).** Its results then
/// never depend on a draw that gefe makes, and gefe's never on one of the
/// caller. The other purposes are gefe's own. They are named here so that a
/// result can be repeated by someone who reads how gefe draws: a caller who
/// takes one of them gets the numbers that gefe draws for it.
///
/// The label is the number that the derivation uses. It is part of the
/// reproducibility promise, and no label is used twice. A later purpose gets
/// a new variant with a new label, which is why code outside gefe cannot
/// match on this enumeration without a last arm.
///
/// # Examples
///
/// ```
/// use gefe_core::{Purpose, RootKey, Seed};
///
/// let root = RootKey::from_seed(Seed(42));
/// let mut mine = root.for_purpose(Purpose::Caller).derive(0).stream();
/// let _ = mine.next_u64();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Purpose {
    /// Creating the individuals of a generation.
    Initialization,
    /// Choosing the parents of a child and making it.
    Variation,
    /// Assigning the rows of a data set to its sets.
    DataSplit,
    /// Anything that a caller's own code needs.
    Caller,
    /// The points at which a declared domain is checked.
    DomainPoints,
    /// The inputs of the test vectors of a candidate.
    TestVectors,
}

impl Purpose {
    /// The label of the purpose: the number of the block from which its key
    /// is taken.
    pub(crate) fn label(self) -> u64 {
        match self {
            Purpose::Initialization => 1,
            Purpose::Variation => 2,
            Purpose::DataSplit => 3,
            Purpose::Caller => 4,
            Purpose::DomainPoints => 5,
            Purpose::TestVectors => 6,
        }
    }
}
