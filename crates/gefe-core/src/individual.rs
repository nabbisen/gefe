//! Individuals and their identifiers.

use alloc::boxed::Box;

use crate::Evaluation;

#[cfg(test)]
mod tests;

/// The identifier of an individual: a 64-bit number that is unique within
/// its run.
///
/// A search gives identifiers in the order in which it makes its
/// individuals: those of the first generation in the order of their slots,
/// then the children of each generation in the order of theirs. So the
/// lower identifier is the older individual, and identifiers are ordered.
///
/// # Examples
///
/// ```
/// use gefe_core::Id;
///
/// let older = Id::new(4);
/// let newer = Id::new(5);
/// assert!(older < newer);
/// assert_eq!(newer.get(), 5);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(u64);

impl Id {
    /// The identifier with the number `number`.
    ///
    /// A search of a caller's own gives each of its individuals a number of
    /// its own, in the order in which it makes them.
    #[must_use]
    pub fn new(number: u64) -> Id {
        Id(number)
    }

    /// The number of the identifier.
    #[must_use]
    pub fn get(self) -> u64 {
        self.0
    }
}

/// One candidate of a search that has been evaluated: its genotype, what
/// its evaluation gave, and where it comes from.
///
/// An individual is not changed after it is made: it has no method that
/// changes it.
///
/// # Examples
///
/// ```
/// use gefe_core::{Fitness, Id, Individual};
///
/// // A child of the individuals 3 and 8, made in generation 2.
/// let child = Individual::new(
///     Id::new(21),
///     2,
///     &[Id::new(3), Id::new(8)],
///     vec![0.5, -1.25],
///     Fitness::new(&[1.8125]),
/// );
/// assert_eq!(child.id(), Id::new(21));
/// assert_eq!(child.born(), 2);
/// assert_eq!(child.parents(), [Id::new(3), Id::new(8)]);
/// assert_eq!(child.genotype(), &[0.5, -1.25]);
/// assert!(child.evaluation().is_ok());
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Individual<G> {
    id: Id,
    born: u32,
    parents: Box<[Id]>,
    genotype: G,
    evaluation: Evaluation,
}

impl<G> Individual<G> {
    /// An individual.
    ///
    /// | Parameter | Meaning |
    /// |---|---|
    /// | `id` | Its identifier, unique within the run |
    /// | `born` | The number of the generation in which it was made and evaluated |
    /// | `parents` | The identifiers of the individuals that it was made from. Empty in the first generation |
    /// | `genotype` | Its genotype |
    /// | `evaluation` | Its fitness, or its fault |
    ///
    /// Nothing is checked here: a search is what gives these values their
    /// meaning.
    #[must_use]
    pub fn new(
        id: Id,
        born: u32,
        parents: &[Id],
        genotype: G,
        evaluation: Evaluation,
    ) -> Individual<G> {
        Individual {
            id,
            born,
            parents: parents.into(),
            genotype,
            evaluation,
        }
    }

    /// The identifier, unique within the run.
    #[must_use]
    pub fn id(&self) -> Id {
        self.id
    }

    /// The number of the generation in which the individual was made and
    /// evaluated.
    #[must_use]
    pub fn born(&self) -> u32 {
        self.born
    }

    /// The identifiers of the individuals that this one was made from. Empty
    /// in the first generation.
    #[must_use]
    pub fn parents(&self) -> &[Id] {
        &self.parents
    }

    /// The genotype.
    #[must_use]
    pub fn genotype(&self) -> &G {
        &self.genotype
    }

    /// The fitness, or the fault for which the individual has none.
    #[must_use]
    pub fn evaluation(&self) -> &Evaluation {
        &self.evaluation
    }
}
