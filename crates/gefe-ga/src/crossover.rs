//! The crossovers of two vectors: one-point, two-point and uniform.
//!
//! A crossover knows no bounds, and works for a vector of anything that can
//! be cloned. Each element of the child is the element of one parent at the
//! same position. So the child of two parents that lie in one search space
//! lies in it too, where the space sets its rules position by position, as
//! the spaces of this crate do.
//!
//! What each crossover draws, and in which order, is part of the
//! reproducibility promise: a change to it changes the results of a search.

use alloc::vec::Vec;
use core::num::NonZeroUsize;

use gefe_core::{Crossover, Probability, Rng};

#[cfg(test)]
mod tests;

/// One-point crossover: the child is the first parent up to a cut, and the
/// second from there on.
///
/// # What is drawn
///
/// With `n` the length of both parents, one bounded draw:
/// `c = 1 + index(n - 1)` (see [`Rng::index`]). The child is the first `c`
/// elements of the first parent and the rest of the second, so for a length
/// of 2 or more it holds at least one position of each parent.
///
/// For a length below 2, the child is a copy of the first parent, and
/// nothing is drawn. The same holds for parents of different lengths.
///
/// # Examples
///
/// ```
/// use gefe_core::{Crossover, Purpose, RootKey, Seed};
/// use gefe_ga::OnePointCrossover;
///
/// let mut rng = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller).stream();
/// let child = OnePointCrossover.crossover(&vec![0; 8], &vec![1; 8], &mut rng);
/// assert_eq!((child.first(), child.last()), (Some(&0), Some(&1)));
/// assert!(child.is_sorted());
/// ```
#[derive(Debug, Clone)]
pub struct OnePointCrossover;

/// Two-point crossover: the child is the first parent with a run of
/// positions taken from the second. The vector is taken as a ring: the run
/// can go on from the last position to position 0.
///
/// # What is drawn
///
/// With `n` the length of both parents, two bounded draws, in this order:
/// `start = index(n)` and `count = 1 + index(n - 1)` (see [`Rng::index`]).
/// The child takes `count` positions from the second parent: position
/// `start` and those after it. For a length of 2 or more it therefore holds
/// at least one position of each parent.
///
/// For a length below 2, the child is a copy of the first parent, and
/// nothing is drawn. The same holds for parents of different lengths.
///
/// # Examples
///
/// ```
/// use gefe_core::{Crossover, Purpose, RootKey, Seed};
/// use gefe_ga::TwoPointCrossover;
///
/// let mut rng = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller).stream();
/// let child = TwoPointCrossover.crossover(&vec![0; 8], &vec![1; 8], &mut rng);
/// assert!(child.contains(&0) && child.contains(&1));
/// ```
#[derive(Debug, Clone)]
pub struct TwoPointCrossover;

/// Uniform crossover: each element of the child is that of one parent or the
/// other, by an even chance for each position.
///
/// # What is drawn
///
/// For each position in order, one [chance](Rng::chance) of one half: yes
/// takes the element of the second parent, no that of the first. A child can
/// therefore be a copy of either parent.
///
/// For parents of different lengths, the child is a copy of the first
/// parent, and nothing is drawn.
///
/// # Examples
///
/// ```
/// use gefe_core::{Crossover, Purpose, RootKey, Seed};
/// use gefe_ga::UniformCrossover;
///
/// let mut rng = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller).stream();
/// let child = UniformCrossover.crossover(&vec![0; 8], &vec![1; 8], &mut rng);
/// assert_eq!(child.len(), 8);
/// ```
#[derive(Debug, Clone)]
pub struct UniformCrossover;

impl<T: Clone> Crossover<Vec<T>> for OnePointCrossover {
    fn crossover(&self, a: &Vec<T>, b: &Vec<T>, rng: &mut Rng) -> Vec<T> {
        let Some((cuts, _)) = cuts(a, b) else {
            return a.clone();
        };
        let cut = 1 + rng.index(cuts);
        a.iter()
            .take(cut)
            .chain(b.iter().skip(cut))
            .cloned()
            .collect()
    }
}

impl<T: Clone> Crossover<Vec<T>> for TwoPointCrossover {
    fn crossover(&self, a: &Vec<T>, b: &Vec<T>, rng: &mut Rng) -> Vec<T> {
        let Some((cuts, length)) = cuts(a, b) else {
            return a.clone();
        };
        let start = rng.index(length);
        let count = 1 + rng.index(cuts);
        a.iter()
            .zip(b)
            .enumerate()
            .map(|(position, (first, second))| {
                if after_in_ring(position, start, length) < count {
                    second.clone()
                } else {
                    first.clone()
                }
            })
            .collect()
    }
}

impl<T: Clone> Crossover<Vec<T>> for UniformCrossover {
    fn crossover(&self, a: &Vec<T>, b: &Vec<T>, rng: &mut Rng) -> Vec<T> {
        if a.len() != b.len() {
            return a.clone();
        }
        a.iter()
            .zip(b)
            .map(|(first, second)| {
                if rng.chance(Probability::HALF) {
                    second.clone()
                } else {
                    first.clone()
                }
            })
            .collect()
    }
}

/// How far a position lies after the start, going round a ring of `length`
/// positions, for a position and a start below `length`. No sum is taken, so
/// none can pass the largest number: elements that take no memory can make a
/// vector of any length.
fn after_in_ring(position: usize, start: usize, length: NonZeroUsize) -> usize {
    if position >= start {
        position - start
    } else {
        length.get() - (start - position)
    }
}

/// The number of places at which two parents can be cut between their
/// elements, and their length, which is one more: none where they are shorter
/// than two, or of different lengths.
fn cuts<T>(a: &[T], b: &[T]) -> Option<(NonZeroUsize, NonZeroUsize)> {
    if a.len() != b.len() {
        return None;
    }
    let cuts = NonZeroUsize::new(a.len().saturating_sub(1))?;
    Some((cuts, cuts.saturating_add(1)))
}
