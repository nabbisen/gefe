//! A population in rank order, and what a selection sees of it.

use alloc::vec::Vec;
use core::fmt;
use core::marker::PhantomData;
use core::num::NonZeroUsize;

use crate::fitness::order;
use crate::objective::Directions;
use crate::{Direction, Evaluation, Individual, Objectives, Rng, Select, Ties};

#[cfg(test)]
mod tests;

/// Individuals in rank order, the best first.
///
/// The order is that of [`rank_order`](crate::rank_order), and it holds by
/// the type: nothing but [`sort`](Ranking::sort) puts individuals into a
/// ranking, and nothing changes their order afterwards. A search does not
/// have to remember to sort, and cannot forget to.
///
/// A ranking remembers the directions of the objectives that it was sorted
/// under. What reads a ranking later takes them from it, so no later call
/// states the objectives a second time, and none can state others. The
/// names of the objectives are not remembered: nothing that is computed
/// from a ranking depends on one.
///
/// This compiles:
///
/// ```
/// use gefe_core::{Individual, Objective, Objectives, Ranking, Ties};
///
/// let objectives = Objectives::single(Objective::minimize("error")?);
/// let individuals: Vec<Individual<u8>> = Vec::new();
/// let ranking = Ranking::sort(&objectives, Ties::Older, individuals);
/// assert!(ranking.is_empty());
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
///
/// And this, which differs in the one line that makes the ranking, does
/// not: a list is no ranking until it is sorted.
///
/// ```compile_fail
/// use gefe_core::{Individual, Objective, Objectives, Ranking, Ties};
///
/// let objectives = Objectives::single(Objective::minimize("error")?);
/// let individuals: Vec<Individual<u8>> = Vec::new();
/// let ranking = Ranking::from(individuals);
/// assert!(ranking.is_empty());
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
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
    directions: Directions,
}

impl<G> Ranking<G> {
    /// A ranking of no individuals, under `objectives`: what a search holds
    /// before its first generation.
    ///
    /// There is no ranking without objectives, and so no [`Default`].
    #[must_use]
    pub fn empty(objectives: &Objectives) -> Ranking<G> {
        Ranking {
            individuals: Vec::new(),
            directions: Directions::of(objectives),
        }
    }

    /// The individuals, ranked by the one order:
    /// [`rank_order`](crate::rank_order) under `objectives` and `ties`.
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
        let directions = Directions::of(objectives);
        individuals.sort_by(|a, b| {
            order(
                &directions,
                ties,
                (a.id(), a.evaluation()),
                (b.id(), b.evaluation()),
            )
        });
        Ranking {
            individuals,
            directions,
        }
    }

    /// The directions that the ranking was sorted under.
    pub(crate) fn directions(&self) -> Directions {
        self.directions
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

    /// The best individual: the first of the order. Nothing for an empty
    /// ranking.
    ///
    /// Where no individual is valid, the first is one with a fault. Its
    /// [evaluation](Individual::evaluation) says which it is.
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
    /// This is the only way to a [view](RankingView): the selection sees
    /// this ranking, returns one of its ranks, and the individual of that
    /// rank is found here. No search writes that step, and none can look a
    /// rank up in another list. The view has the directions that this
    /// ranking was sorted under: no objectives are stated here.
    ///
    /// # A rank that is not of this ranking
    ///
    /// A selection cannot return one: such code does not compile, as
    /// [`RankingView`] explains. That holds as far as the compiler's check
    /// of lifetimes does, which has a known defect: code that is written
    /// for the purpose can go around it without `unsafe`. Such a selection
    /// gets nothing here too, or the individual at that position of this
    /// ranking. It never gets an individual of another ranking, and nothing
    /// panics. So for a ranking that is not empty, nothing means that the
    /// selection is broken.
    #[must_use]
    pub fn choose<S: Select + ?Sized>(&self, select: &S, rng: &mut Rng) -> Option<&Individual<G>> {
        let view = RankingView {
            len: NonZeroUsize::new(self.individuals.len())?,
            best: self.individuals.first()?.evaluation(),
            evaluations: self,
            directions: self.directions,
            mark: PhantomData,
        };
        // By position in this ranking, and with a second answer: whatever
        // rank comes back, the individual is one of this ranking or none.
        self.individuals.get(select.select(&view, rng).position)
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
/// the compiler takes two marks for one only where they are the same, and
/// takes no mark for a shorter one.
type Mark<'v> = PhantomData<fn(&'v ()) -> &'v ()>;

/// What a selection sees of a ranking: its evaluations in rank order. A view
/// is never empty.
///
/// # The mark
///
/// Each view has a mark, and each of its ranks carries that mark. A
/// [`Rank`] that a selection returns is a rank of the view that it was
/// given: not of an earlier view, and not of the view of another ranking. A
/// selection that tries to keep a rank, or to return one from elsewhere,
/// does not compile.
///
/// In the signatures the mark is the lifetime `'v`. A selection is written
/// with that one lifetime, as [`Select`] shows, and needs to know no more
/// about it.
///
/// Two things hold this. A selection is written for every mark, so it knows
/// nothing about the mark of the call that it serves. And a rank cannot be
/// made: it is had from a view. So the only rank that a selection can return
/// is one that it got from its view, in that call.
///
/// The mark is also exact: a rank or a view of one mark is not taken for
/// one of a shorter mark, so the ranks of two views cannot be compared with
/// each other. This compiles:
///
/// ```
/// use gefe_core::{Rank, RankingView};
///
/// fn the_same<'v>(rank: Rank<'v>) -> Rank<'v> {
///     rank
/// }
///
/// fn the_same_view<'a, 'v>(view: &'a RankingView<'v>) -> &'a RankingView<'v> {
///     view
/// }
/// ```
///
/// And neither of these does, each of which differs in the mark that it
/// returns:
///
/// ```compile_fail
/// use gefe_core::{Rank, RankingView};
///
/// fn a_shorter<'long: 'short, 'short>(rank: Rank<'long>) -> Rank<'short> {
///     rank
/// }
/// ```
///
/// ```compile_fail
/// use gefe_core::{Rank, RankingView};
///
/// fn a_shorter_view<'a, 'long: 'short, 'short>(
///     view: &'a RankingView<'long>,
/// ) -> &'a RankingView<'short> {
///     view
/// }
/// ```
///
/// Only [`Ranking::choose`] makes a view.
///
/// A view is neither [`Send`] nor [`Sync`]: it cannot be sent to another
/// thread or shared with one. It lives inside one call, and it reads a
/// ranking of genotypes whose type it does not know.
pub struct RankingView<'v> {
    len: NonZeroUsize,
    best: &'v Evaluation,
    evaluations: &'v dyn Evaluations,
    directions: Directions,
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

    /// The directions of the objectives that the ranking was sorted under,
    /// that of the most important objective first: at least one.
    ///
    /// They are the ranking's own, and no caller states them, so they are
    /// the directions that the ranks of this view have.
    pub fn directions(&self) -> impl Iterator<Item = Direction> + '_ {
        self.directions.iter()
    }

    /// The first rank: that of the best individual, which has a fault where
    /// no individual is valid.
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
    /// ranks. A selection that calls this a fixed number of times makes
    /// that number of calls of [`Rng::index`], in a fixed order. One such
    /// call can take more than one word of the stream.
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
            .field("directions", &self.directions)
            .finish_non_exhaustive()
    }
}

/// One position of a view: the rank of one individual, with the mark of its
/// view.
///
/// A rank is had from a view, by [`best`](RankingView::best),
/// [`rank`](RankingView::rank) or [`draw`](RankingView::draw), and in no
/// other way. This compiles:
///
/// ```
/// use gefe_core::{Rank, RankingView};
///
/// fn the_first<'v>(view: &RankingView<'v>) -> Rank<'v> {
///     view.best()
/// }
/// ```
///
/// And this, which differs in the one line that writes the rank out, does
/// not:
///
/// ```compile_fail
/// use gefe_core::{Rank, RankingView};
///
/// fn the_first<'v>(view: &RankingView<'v>) -> Rank<'v> {
///     Rank {
///         position: 0,
///         evaluation: view.best().evaluation(),
///         mark: core::marker::PhantomData,
///     }
/// }
/// ```
///
/// Nor can a rank be changed: its position is read through
/// [`position`](Rank::position), and this compiles:
///
/// ```
/// use gefe_core::RankingView;
///
/// fn the_place_of_the_first(view: &RankingView<'_>) -> usize {
///     view.best().position()
/// }
/// ```
///
/// And this, which differs in the one line that reads the field, does not:
///
/// ```compile_fail
/// use gefe_core::RankingView;
///
/// fn the_place_of_the_first(view: &RankingView<'_>) -> usize {
///     view.best().position
/// }
/// ```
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
#[derive(Clone, Copy)]
pub struct Rank<'v> {
    position: usize,
    evaluation: &'v Evaluation,
    mark: Mark<'v>,
}

impl fmt::Debug for Rank<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Without the mark, which says nothing to a reader.
        f.debug_struct("Rank")
            .field("position", &self.position)
            .field("evaluation", &self.evaluation)
            .finish()
    }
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
