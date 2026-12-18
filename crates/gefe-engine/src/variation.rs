//! The two standard variations: crossover with mutation, and mutation alone.

use gefe_core::{Crossover, Mutate, Probability, Rng, Vary};

#[cfg(test)]
mod tests;

/// A variation of two parents: with a given chance the child is the
/// crossover of both, and otherwise a copy of the first. The child is then
/// mutated.
///
/// What is drawn, in this order: one [chance](Rng::chance), which decides
/// whether the parents are crossed; what the crossover draws, if they are;
/// what the mutation draws. The one draw of the chance is made in every
/// case, also with a chance of 0 or of 1.
///
/// # Fewer or more parents
///
/// A search gives a variation as many parents as it asks for, and the
/// engine does. Given no second parent, the child is a mutated copy of the
/// first, as when the parents are not crossed, and the one draw of the
/// chance is made all the same. Further parents are not looked at.
///
/// # Examples
///
/// ```
/// use gefe_core::{Crossover, Mutate, Probability, Rng, Vary};
/// use gefe_engine::Cross;
///
/// /// The first half of one parent, and the second half of the other.
/// struct Halves;
///
/// impl Crossover<Vec<u8>> for Halves {
///     fn crossover(&self, a: &Vec<u8>, b: &Vec<u8>, _rng: &mut Rng) -> Vec<u8> {
///         let middle = a.len() / 2;
///         a.iter().take(middle).chain(b.iter().skip(middle)).copied().collect()
///     }
/// }
///
/// /// Changes nothing.
/// struct Still;
///
/// impl Mutate<Vec<u8>> for Still {
///     fn mutate(&self, _genotype: &mut Vec<u8>, _rng: &mut Rng) {}
/// }
///
/// let cross = Cross::new(Halves, Probability::new(0.9)?, Still);
/// assert_eq!(Vary::<Vec<u8>>::parents(&cross), 2);
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
#[derive(Debug, Clone)]
pub struct Cross<C, M> {
    crossover: C,
    chance: Probability,
    mutate: M,
}

impl<C, M> Cross<C, M> {
    /// A variation that crosses two parents with the chance `chance`, for
    /// each child, and mutates the child.
    ///
    /// Nothing is refused here: a [`Probability`] is checked where it is
    /// made.
    #[must_use]
    pub fn new(crossover: C, chance: Probability, mutate: M) -> Cross<C, M> {
        Cross {
            crossover,
            chance,
            mutate,
        }
    }
}

impl<G, C, M> Vary<G> for Cross<C, M>
where
    G: Clone,
    C: Crossover<G>,
    M: Mutate<G>,
{
    fn parents(&self) -> usize {
        2
    }

    fn vary(&self, first: &G, others: &[&G], rng: &mut Rng) -> G {
        // One draw decides, in every case: also where there is no second
        // parent to cross with.
        let crossed = rng.chance(self.chance);
        let mut child = match others.first() {
            Some(second) if crossed => self.crossover.crossover(first, second, rng),
            _ => first.clone(),
        };
        self.mutate.mutate(&mut child, rng);
        child
    }
}

/// A variation of one parent: the child is a mutated copy of it.
///
/// What is drawn: what the mutation draws, and nothing else.
///
/// It looks at its first parent alone, whatever others it is given.
///
/// # Examples
///
/// ```
/// use gefe_core::{Mutate, Rng, Vary};
/// use gefe_engine::MutateOnly;
///
/// /// Flips the lowest bit of every number.
/// struct FlipLowest;
///
/// impl Mutate<Vec<u8>> for FlipLowest {
///     fn mutate(&self, genotype: &mut Vec<u8>, _rng: &mut Rng) {
///         for number in genotype {
///             *number ^= 1;
///         }
///     }
/// }
///
/// let vary = MutateOnly::new(FlipLowest);
/// assert_eq!(Vary::<Vec<u8>>::parents(&vary), 1);
/// ```
#[derive(Debug, Clone)]
pub struct MutateOnly<M> {
    mutate: M,
}

impl<M> MutateOnly<M> {
    /// A variation that mutates a copy of one parent.
    #[must_use]
    pub fn new(mutate: M) -> MutateOnly<M> {
        MutateOnly { mutate }
    }
}

impl<G, M> Vary<G> for MutateOnly<M>
where
    G: Clone,
    M: Mutate<G>,
{
    fn parents(&self) -> usize {
        1
    }

    fn vary(&self, first: &G, _others: &[&G], rng: &mut Rng) -> G {
        let mut child = first.clone();
        self.mutate.mutate(&mut child, rng);
        child
    }
}
