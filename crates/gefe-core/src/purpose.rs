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
/// | [`CheckSample`](Purpose::CheckSample) | 7 | The seed of the run | Generation | Choosing the candidate of a batch that a driver evaluates a second time |
///
/// **Code of a caller takes [`Caller`](Purpose::Caller).** Its results then
/// never depend on a draw that gefe makes, and gefe's never on one of the
/// caller. The other purposes are gefe's own. They are named here so that a
/// result can be repeated by someone who reads how gefe draws: a caller who
/// takes one of them gets the numbers that gefe draws for it.
///
/// The label is the number that the derivation uses. It is part of the
/// reproducibility promise, and no label is used twice. It is also the
/// number of the variant: `Purpose::Caller as u64` is 4. No number converts
/// to a purpose.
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
///
/// # A later purpose
///
/// A later version of gefe can add a purpose, with a new label. Code outside
/// gefe therefore cannot match on this enumeration without a last arm. This
/// does not compile:
///
/// ```compile_fail
/// use gefe_core::Purpose;
///
/// fn is_of_the_caller(purpose: Purpose) -> bool {
///     match purpose {
///         Purpose::Caller => true,
///         Purpose::Initialization | Purpose::Variation | Purpose::DataSplit => false,
///         Purpose::DomainPoints | Purpose::TestVectors | Purpose::CheckSample => false,
///     }
/// }
/// ```
///
/// With a last arm it does:
///
/// ```
/// use gefe_core::Purpose;
///
/// fn is_of_the_caller(purpose: Purpose) -> bool {
///     match purpose {
///         Purpose::Caller => true,
///         Purpose::Initialization | Purpose::Variation | Purpose::DataSplit => false,
///         Purpose::DomainPoints | Purpose::TestVectors | Purpose::CheckSample => false,
///         _ => false,
///     }
/// }
/// assert!(is_of_the_caller(Purpose::Caller));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
#[repr(u64)]
pub enum Purpose {
    /// Creating the individuals of a generation.
    Initialization = 1,
    /// Choosing the parents of a child and making it.
    Variation = 2,
    /// Assigning the rows of a data set to its sets.
    DataSplit = 3,
    /// Anything that a caller's own code needs.
    Caller = 4,
    /// The points at which a declared domain is checked.
    DomainPoints = 5,
    /// The inputs of the test vectors of a candidate.
    TestVectors = 6,
    /// Choosing the candidate of a batch that a driver of gefe evaluates a
    /// second time, to see whether the evaluator gives the same answer
    /// twice. The key below it is that of a generation. The label, 7, is part
    /// of the reproducibility promise.
    CheckSample = 7,
}

impl Purpose {
    /// The label of the purpose: the number of the block from which its key
    /// is taken. It is the number of the variant, so two purposes cannot have
    /// one label: the compiler refuses two variants with one number.
    pub(crate) fn label(self) -> u64 {
        self as u64
    }
}
