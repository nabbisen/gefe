//! A population in rank order, and what a selection sees of it.

use alloc::vec::Vec;
use core::fmt;
use core::marker::PhantomData;
use core::num::NonZeroUsize;

use crate::{Evaluation, Individual, Objectives, Rng, Select, Ties, rank_order};

#[cfg(test)]
mod tests;

/// Individuals in rank order, the best first.
///
/// The order is that of [`rank_order`], and it holds by the type: nothing
/// but [`sort`](Ranking::sort) puts individuals into a ranking, and nothing
/// changes their order afterwards. A search does not have to remember to
/// sort, and cannot forget to.
///
/// # Examples
///
/// ```
/// use gefe_core::{Fitness, Id, Individual, Objective, Objectives, Ranking, Ties};
///
/// let objectives = Objectives::single(Objective::minimize("error")?);
/// let individuals = vec![
///     Individual::new(Id::new(0), 0, &[], "a", Fitness::new(&[3.0])),
///     Individual::new(Id::new(1), 0, &[], "b", Fitness::new(&[f64::NAN])),
///     Individual::new(Id::new(2), 0, &[], "c", Fitness::new(&[1.0])),
/// ];
///
/// let mut ranking = Ranking::sort(&objectives, Ties::Older, individuals);
/// let order: Vec<&str> = ranking.as_slice().iter().map(|i| *i.genotype()).collect();
/// // The smallest error first, and the one without a fitness last.
/// assert_eq!(order, ["c", "a", "b"]);
///
/// ranking.truncate(2);
/// assert_eq!(ranking.len(), 2);
/// assert_eq!(ranking.first().map(|best| *best.genotype()), Some("c"));
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
#[derive(Debug, Clone)]
pub struct Ranking<G> {
    individuals: Vec<Individual<G>>,
}

impl<G> Ranking<G> {
    /// A ranking of no individuals. [`Default`] gives the same.
    #[must_use]
    pub fn new() -> Ranking<G> {
        Ranking {
            individuals: Vec::new(),
        }
    }

    /// The individuals, ranked by the one order: [`rank_order`] under
    /// `objectives` and `ties`.
    ///
    /// The individuals of a run have identifiers of their own, and then no
    /// two of them rank equal. Where two entries do rank equal, they keep
    /// the order in which they were given.
    #[must_use]
    pub fn sort(
        objectives: &Objectives,
        ties: Ties,
        mut individuals: Vec<Individual<G>>,
    ) -> Ranking<G> {
        // The sort that keeps equal entries in their order: the result is
        // the same for every sorting routine. The order is total for every
        // input, which a sort needs to end in it.
        individuals.sort_by(|a, b| {
            rank_order(
                objectives,
                ties,
                (a.id(), a.evaluation()),
                (b.id(), b.evaluation()),
            )
        });
        Ranking { individuals }
    }

    /// The number of individuals.
    #[must_use]
    pub fn len(&self) -> usize {
        self.individuals.len()
    }

    /// Whether the ranking holds no individual.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.individuals.is_empty()
    }

    /// The individuals, the best first.
    #[must_use]
    pub fn as_slice(&self) -> &[Individual<G>] {
        &self.individuals
    }

    /// The best individual. Nothing for an empty ranking.
    #[must_use]
    pub fn first(&self) -> Option<&Individual<G>> {
        self.individuals.first()
    }

    /// Keeps the best `len` individuals, and all of them where there are
    /// not more.
    pub fn truncate(&mut self, len: usize) {
        self.individuals.truncate(len);
    }

    /// The individuals, the best first.
    #[must_use]
    pub fn into_vec(self) -> Vec<Individual<G>> {
        self.individuals
    }

    /// Asks the selection for one parent. Nothing for an empty ranking, and
    /// the selection is not asked then and draws nothing.
    ///
    /// `objectives` are those that the ranking was sorted under. The
    /// selection can read them from its view.
    ///
    /// This is the only way to a [view](RankingView): the selection sees
    /// this ranking, returns one of its ranks, and the individual of that
    /// rank is found here. No search writes that step, and none can look a
    /// rank up in another list.
    #[must_use]
    pub fn choose<S: Select + ?Sized>(
        &self,
        objectives: &Objectives,
        select: &S,
        rng: &mut Rng,
    ) -> Option<&Individual<G>> {
        let view = RankingView {
            len: NonZeroUsize::new(self.individuals.len())?,
            best: self.individuals.first()?.evaluation(),
            evaluations: self,
            objectives,
            mark: PhantomData,
        };
        self.individuals.get(select.select(&view, rng).position)
    }
}

impl<G> Default for Ranking<G> {
    fn default() -> Ranking<G> {
        Ranking::new()
    }
}

/// The evaluations of a ranking by position, for a view that does not know
/// the type of the genotypes.
trait Evaluations {
    /// The evaluation at `position`. Nothing beyond the last.
    fn at(&self, position: usize) -> Option<&Evaluation>;

    /// The evaluation at a position that was drawn below the number of
    /// individuals.
    fn drawn(&self, position: usize) -> &Evaluation;
}

impl<G> Evaluations for Ranking<G> {
    fn at(&self, position: usize) -> Option<&Evaluation> {
        self.individuals.get(position).map(Individual::evaluation)
    }

    fn drawn(&self, position: usize) -> &Evaluation {
        // The one place that takes an element by its index without a second
        // answer. The index is below the length: a view draws it below the
        // number of individuals that the ranking had when the view was made,
        // and the ranking cannot change while a view borrows it. There is no
        // value that would be right if that were ever false, so none is made
        // up here.
        self.individuals[position].evaluation()
    }
}

/// The mark of one view: a lifetime in which the type is invariant, so that
/// the compiler takes two marks for one only where they are the same.
type Mark<'v> = PhantomData<fn(&'v ()) -> &'v ()>;

/// What a selection sees of a ranking: its evaluations in rank order. A view
/// is never empty.
///
/// # The mark
///
/// Each view has a mark, and each of its ranks carries that mark. The
/// compiler tells the marks of two views apart, so a [`Rank`] that a
/// selection returns is a rank of the view that it was given: not of an
/// earlier view, and not of the view of another ranking. A selection that
/// tries to keep a rank, or to return one from elsewhere, does not compile.
///
/// In the signatures the mark is the lifetime `'v`. A selection is written
/// with that one lifetime, as [`Select`] shows, and needs to know no more
/// about it.
///
/// Only [`Ranking::choose`] makes a view.
///
/// A view cannot be sent to another thread or shared with one: it lives
/// inside one call, and it reads a ranking of genotypes whose type it does
/// not know.
pub struct RankingView<'v> {
    len: NonZeroUsize,
    best: &'v Evaluation,
    evaluations: &'v dyn Evaluations,
    objectives: &'v Objectives,
    mark: Mark<'v>,
}

impl<'v> RankingView<'v> {
    /// The number of ranks: at least one.
    ///
    /// A view is never empty, and the type of its length says so.
    #[must_use]
    pub fn len(&self) -> NonZeroUsize {
        self.len
    }

    /// The objectives that the ranking was sorted under.
    #[must_use]
    pub fn objectives(&self) -> &Objectives {
        self.objectives
    }

    /// The first rank: that of the best individual.
    #[must_use]
    pub fn best(&self) -> Rank<'v> {
        Rank {
            position: 0,
            evaluation: self.best,
            mark: PhantomData,
        }
    }

    /// The rank at `position`, counted from the best at 0. Nothing beyond
    /// the last.
    #[must_use]
    pub fn rank(&self, position: usize) -> Option<Rank<'v>> {
        Some(Rank {
            position,
            evaluation: self.evaluations.at(position)?,
            mark: PhantomData,
        })
    }

    /// A rank drawn with the same chance for each.
    ///
    /// It is one bounded draw: the rank at [`Rng::index`] of the number of
    /// ranks. A selection that calls this a fixed number of times draws a
    /// fixed number of times, in a fixed order.
    pub fn draw(&self, rng: &mut Rng) -> Rank<'v> {
        let position = rng.index(self.len);
        Rank {
            position,
            evaluation: self.evaluations.drawn(position),
            mark: PhantomData,
        }
    }
}

impl fmt::Debug for RankingView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RankingView")
            .field("len", &self.len)
            .field("objectives", &self.objectives)
            .finish_non_exhaustive()
    }
}

/// One position of a view: the rank of one individual, with the mark of its
/// view.
///
/// A rank is had from a view, by [`best`](RankingView::best),
/// [`rank`](RankingView::rank) or [`draw`](RankingView::draw), and in no
/// other way.
///
/// # A rank has no order of the usual kind
///
/// The better rank is the one with the smaller position. With the usual
/// order, `a.max(b)` would be the worse of the two, and would read as the
/// better. So two ranks are compared by [`ranks_before`](Rank::ranks_before)
/// and [`better_of`](Rank::better_of), which say what they return. This
/// compiles:
///
/// ```
/// use gefe_core::{Rank, RankingView, Rng, Select};
///
/// struct BetterOfTwo;
///
/// impl Select for BetterOfTwo {
///     fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v> {
///         let (a, b) = (view.draw(rng), view.draw(rng));
///         Rank::better_of(a, b)
///     }
/// }
/// ```
///
/// And this, which differs in the one line that takes `max`, does not:
///
/// ```compile_fail
/// use gefe_core::{Rank, RankingView, Rng, Select};
///
/// struct BetterOfTwo;
///
/// impl Select for BetterOfTwo {
///     fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v> {
///         let (a, b) = (view.draw(rng), view.draw(rng));
///         a.max(b)
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Rank<'v> {
    position: usize,
    evaluation: &'v Evaluation,
    mark: Mark<'v>,
}

impl<'v> Rank<'v> {
    /// The position in the ranking, counted from the best at 0.
    #[must_use]
    pub fn position(&self) -> usize {
        self.position
    }

    /// The evaluation of the individual at this rank.
    #[must_use]
    pub fn evaluation(&self) -> &'v Evaluation {
        self.evaluation
    }

    /// Whether this rank is the better one of the two: whether its position
    /// is the smaller one.
    #[must_use]
    pub fn ranks_before(&self, other: &Rank<'v>) -> bool {
        self.position < other.position
    }

    /// The better of the two ranks: the one with the smaller position.
    #[must_use]
    pub fn better_of(a: Rank<'v>, b: Rank<'v>) -> Rank<'v> {
        if b.ranks_before(&a) { b } else { a }
    }
}
