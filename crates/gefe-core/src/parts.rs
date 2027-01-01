//! The parts of a search: the traits that they implement, and the helpers.

use alloc::boxed::Box;
use core::fmt;

use crate::{Direction, Evaluation, Fault, Fitness, Individual, Objective, Objectives};
use crate::{Rank, RankingView, Rng};

#[cfg(test)]
mod tests;

/// Makes the genotype of an individual of the first generation.
///
/// # Contract
///
/// The result satisfies the invariants of its type, and the limits and the
/// search space of its representation. It depends only on the initializer
/// itself, which does not change, and on what is drawn from `rng`.
pub trait Init<G> {
    /// A new genotype.
    fn init(&self, rng: &mut Rng) -> G;
}

/// Makes one genotype from two.
///
/// # Contract
///
/// The result satisfies the invariants of its type, and the limits and the
/// search space of its representation. It depends only on the crossover
/// itself, which does not change, on the arguments, and on what is drawn
/// from `rng`.
pub trait Crossover<G> {
    /// The crossover of `a` and `b`.
    fn crossover(&self, a: &G, b: &G, rng: &mut Rng) -> G;
}

/// Changes a genotype in place.
///
/// # Contract
///
/// The genotype satisfies the invariants of its type afterwards, and the
/// limits and the search space of its representation. What it becomes
/// depends only on the mutation itself, which does not change, on what the
/// genotype was, and on what is drawn from `rng`.
pub trait Mutate<G: ?Sized> {
    /// Changes `genotype`.
    fn mutate(&self, genotype: &mut G, rng: &mut Rng);
}

/// Makes one child from its parents: the whole step of variation, of which
/// crossover and mutation are the common pieces.
///
/// # Contract
///
/// The result satisfies the invariants of its type, and the limits and the
/// search space of its representation. It depends only on the variation
/// itself, which does not change, on the arguments, and on what is drawn
/// from `rng`.
///
/// A variation returns a child for every number of `others`, and does not
/// panic. A search gives it as many parents as it asks for. A variation
/// that is given fewer says in its documentation what it then returns.
///
/// # The first parent by itself
///
/// A variation needs at least one parent, so [`vary`](Vary::vary) takes the
/// first by itself: there is no call without a parent, and a variation
/// always has a genotype that it can work from.
///
/// ```
/// use gefe_core::{Rng, Vary};
///
/// /// The larger number of each position, of two parents.
/// struct Larger;
///
/// impl Vary<Vec<u8>> for Larger {
///     fn parents(&self) -> usize {
///         2
///     }
///
///     fn vary(&self, first: &Vec<u8>, others: &[&Vec<u8>], _rng: &mut Rng) -> Vec<u8> {
///         // Without a second parent, the child is a copy of the first.
///         let Some(second) = others.first() else {
///             return first.clone();
///         };
///         let pairs = first.iter().zip(second.iter());
///         pairs.map(|(a, b)| *a.max(b)).collect()
///     }
/// }
///
/// # use gefe_core::{Purpose, RootKey, Seed};
/// # let mut rng = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller).stream();
/// let (a, b) = (vec![1, 9, 3], vec![7, 2, 3]);
/// assert_eq!(Larger.vary(&a, &[&b], &mut rng), [7, 9, 3]);
/// assert_eq!(Larger.vary(&a, &[], &mut rng), a);
/// ```
pub trait Vary<G> {
    /// How many parents one child needs: the first and the others together.
    /// At least one: a search refuses a variation that asks for none.
    fn parents(&self) -> usize;

    /// One child of its parents: of `first`, and of `others`, which are one
    /// fewer than [`parents`](Vary::parents) says.
    fn vary(&self, first: &G, others: &[&G], rng: &mut Rng) -> G;
}

/// Turns a genotype into what is evaluated: its phenotype.
///
/// Where the genotype is what is evaluated, no mapping is written: an
/// evaluator of the genotype is used as it is. [`Mapped`] joins a mapping
/// and an evaluator of its phenotype into an evaluator of the genotype.
///
/// # Contract
///
/// Deterministic: the same genotype gives the same result every time. It
/// does not panic for any genotype that satisfies the invariants of its
/// type: a genotype without a phenotype is a fault, which is returned.
pub trait Mapping<G: ?Sized> {
    /// What a genotype is turned into.
    type Phenotype;

    /// The phenotype of `genotype`.
    ///
    /// # Errors
    ///
    /// A fault, where the genotype has no phenotype: by convention
    /// [`Fault::Mapping`]. The candidate is then an invalid individual, and
    /// the search goes on.
    fn phenotype(&self, genotype: &G) -> Result<Self::Phenotype, Fault>;
}

/// Evaluates a candidate, and states what is optimized.
///
/// **An evaluator that stands in front of another passes
/// [`fault_in_front`](Evaluate::fault_in_front) on.** It stands in front
/// where it holds another evaluator and hands candidates on to it: whether it
/// answers some by itself, as [`Mapped`] does, or none, as a wrapper that
/// counts calls does. Where such an evaluator does not pass the call on, it
/// is taken to reach the evaluator behind for every candidate. The sample
/// that a driver evaluates a second time can then fall on a candidate for
/// which the evaluator behind is not reached, so that check sees less than it
/// says. No report changes by it, of an outcome only the count of check
/// evaluations can, and no error is raised that would not be one.
///
/// The method has a provided form, which returns `None`, because an evaluator
/// that stands in front of no other, which is nearly every one, then writes
/// nothing.
///
/// The common evaluator is a function that returns one number, made into an
/// evaluator by [`minimize`] or [`maximize`]. No evaluator exists without a
/// direction.
///
/// # Contract
///
/// | What | Meaning |
/// |---|---|
/// | Deterministic | The same candidate gives the same evaluation: on every call, on every thread and in every process. An evaluator that needs random numbers derives them from the candidate |
/// | The same objectives | [`objectives`](Evaluate::objectives) returns the same list every time |
/// | One value for each objective | A fitness that [`evaluate`](Evaluate::evaluate) returns has as many values as there are objectives, in their order. A search refuses a batch in which one has not: that is an error of the evaluator, and no property of the candidate |
/// | A fault is no error | A candidate that cannot be evaluated gets a [`Fault`], and the search goes on |
///
/// gefe relies on this contract for its promise that a run can be repeated.
/// The types cannot hold it: an evaluator that keeps a counter, or draws
/// random numbers of its own, breaks the promise without a sign from the
/// compiler. Nothing in this crate checks the contract. A driver can check
/// a part of it, by evaluating some candidates twice.
///
/// # Examples
///
/// An evaluator of two objectives:
///
/// ```
/// use gefe_core::{Evaluate, Evaluation, Fitness, Objective, Objectives};
///
/// /// The distance from a target, and of two equally near the shorter one.
/// struct Near(f64);
///
/// impl Evaluate<[f64]> for Near {
///     fn objectives(&self) -> Objectives {
///         let named = |name| Objective::minimize(name).expect("a name");
///         Objectives::new(vec![named("distance"), named("length")]).expect("two names")
///     }
///
///     fn evaluate(&self, candidate: &[f64]) -> Evaluation {
///         let sum: f64 = candidate.iter().sum();
///         let distance = if sum > self.0 { sum - self.0 } else { self.0 - sum };
///         Fitness::new(&[distance, candidate.len() as f64])
///     }
/// }
///
/// let evaluation = Near(10.0).evaluate(&[2.0, 3.0]);
/// assert_eq!(evaluation.unwrap().values(), [5.0, 2.0]);
/// ```
pub trait Evaluate<T: ?Sized> {
    /// What is optimized. The same list every time.
    fn objectives(&self) -> Objectives;

    /// The fitness of `candidate`, with one value for each objective, or the
    /// fault for which it has none.
    fn evaluate(&self, candidate: &T) -> Evaluation;

    /// The fault that this evaluator gives `candidate` by itself, without
    /// reaching the evaluator that it stands in front of.
    ///
    /// **It is no early exit, and no way to save an evaluation:** whoever
    /// drives a search calls [`evaluate`](Evaluate::evaluate) for every
    /// candidate, whatever this method returns.
    ///
    /// | Result | Meaning |
    /// |---|---|
    /// | `Some(fault)` | `evaluate` returns this fault for the candidate, and the evaluator behind is not reached |
    /// | `None` | The evaluator behind is reached, or there is none behind |
    ///
    /// **It is deterministic,** like `evaluate`: the same candidate gives the
    /// same result every time.
    ///
    /// **Whatever holds an evaluator passes the call on,** also a wrapper of a
    /// caller's own: for a candidate that it hands on, it returns what the
    /// evaluator behind returns. [`Mapped`], a reference and a box do.
    ///
    /// An evaluator that stands in front of no other leaves the method as it
    /// is provided. That it refuses a candidate by a constraint of its own,
    /// or meets a value that is not a finite number, changes nothing: it was
    /// reached, and its fault is its answer.
    fn fault_in_front(&self, candidate: &T) -> Option<Fault> {
        // The provided form reads no candidate.
        let _ = candidate;
        None
    }
}

/// Chooses a parent from a ranking.
///
/// A selection is given a [view](RankingView) of a ranking and returns one
/// of its [ranks](Rank). It cannot return anything else: a rank can only be
/// had from the view, and the compiler refuses the rank of another view, or
/// one that was kept from an earlier call. So no selection can choose an
/// individual that is not in the population, and a search needs no check
/// for one.
///
/// # Contract
///
/// The result depends only on the selection itself, which does not change,
/// on the arguments, and on what is drawn from `rng`.
///
/// # Writing a selection, and trying it
///
/// A selection is written with the one lifetime of the view, and tried by
/// sorting some individuals into a [`Ranking`](crate::Ranking) and calling
/// its [`choose`](crate::Ranking::choose):
///
/// ```
/// use gefe_core::{Fitness, Id, Individual, Objective, Objectives, Purpose};
/// use gefe_core::{Rank, Ranking, RankingView, Rng, RootKey, Seed, Select, Ties};
///
/// /// The better of two ranks, each drawn with the same chance.
/// struct BetterOfTwo;
///
/// impl Select for BetterOfTwo {
///     fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v> {
///         let first = view.draw(rng);
///         let second = view.draw(rng);
///         Rank::better_of(first, second)
///     }
/// }
///
/// let objectives = Objectives::single(Objective::minimize("error")?);
/// let individuals = [3.0, 1.0, 2.0]
///     .into_iter()
///     .zip(0..)
///     .map(|(error, id)| Individual::new(Id::new(id), 0, &[], (), Fitness::new(&[error])))
///     .collect();
/// let ranking = Ranking::sort(&objectives, Ties::Older, individuals);
///
/// let mut rng = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller).stream();
/// let chosen = ranking.choose(&BetterOfTwo, &mut rng);
/// assert!(chosen.is_some());
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
///
/// A rank cannot be kept for a later call. This selection compiles:
///
/// ```
/// use core::cell::Cell;
/// use gefe_core::{Rank, RankingView, Rng, Select};
///
/// struct Keeps<'a>(Cell<Option<Rank<'a>>>);
///
/// impl Select for Keeps<'_> {
///     fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v> {
///         let drawn = view.draw(rng);
///         let _ = Some(drawn);
///         drawn
///     }
/// }
/// ```
///
/// And this one, which differs in the one line that keeps the rank, does
/// not:
///
/// ```compile_fail
/// use core::cell::Cell;
/// use gefe_core::{Rank, RankingView, Rng, Select};
///
/// struct Keeps<'a>(Cell<Option<Rank<'a>>>);
///
/// impl Select for Keeps<'_> {
///     fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v> {
///         let drawn = view.draw(rng);
///         self.0.set(Some(drawn));
///         drawn
///     }
/// }
/// ```
pub trait Select {
    /// Chooses one parent from the view: one of its ranks.
    fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v>;
}

/// Is shown every individual of a run, and keeps what it wants of them.
///
/// The unit type `()` is the collector that keeps nothing.
///
/// # Contract
///
/// What a collector keeps is bounded by a rule that it states, and depends
/// only on the individuals that it was offered and on their order.
pub trait Collect<G> {
    /// Called once for every evaluated individual, in the order of the
    /// identifiers.
    fn offer(&mut self, individual: &Individual<G>);
}

impl<G> Collect<G> for () {
    fn offer(&mut self, _individual: &Individual<G>) {}
}

// Each trait is implemented for a reference to an implementor, so that a
// part can be shared without being moved.

impl<G, T: Init<G> + ?Sized> Init<G> for &T {
    fn init(&self, rng: &mut Rng) -> G {
        (**self).init(rng)
    }
}

impl<G, T: Crossover<G> + ?Sized> Crossover<G> for &T {
    fn crossover(&self, a: &G, b: &G, rng: &mut Rng) -> G {
        (**self).crossover(a, b, rng)
    }
}

impl<G: ?Sized, T: Mutate<G> + ?Sized> Mutate<G> for &T {
    fn mutate(&self, genotype: &mut G, rng: &mut Rng) {
        (**self).mutate(genotype, rng);
    }
}

impl<G, T: Vary<G> + ?Sized> Vary<G> for &T {
    fn parents(&self) -> usize {
        (**self).parents()
    }

    fn vary(&self, first: &G, others: &[&G], rng: &mut Rng) -> G {
        (**self).vary(first, others, rng)
    }
}

impl<G: ?Sized, T: Mapping<G> + ?Sized> Mapping<G> for &T {
    type Phenotype = T::Phenotype;

    fn phenotype(&self, genotype: &G) -> Result<Self::Phenotype, Fault> {
        (**self).phenotype(genotype)
    }
}

impl<C: ?Sized, T: Evaluate<C> + ?Sized> Evaluate<C> for &T {
    fn objectives(&self) -> Objectives {
        (**self).objectives()
    }

    fn evaluate(&self, candidate: &C) -> Evaluation {
        (**self).evaluate(candidate)
    }

    fn fault_in_front(&self, candidate: &C) -> Option<Fault> {
        (**self).fault_in_front(candidate)
    }
}

impl<T: Select + ?Sized> Select for &T {
    fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v> {
        (**self).select(view, rng)
    }
}

// A collector is changed by what it is offered, so it is shared as `&mut`.
impl<G, T: Collect<G> + ?Sized> Collect<G> for &mut T {
    fn offer(&mut self, individual: &Individual<G>) {
        (**self).offer(individual);
    }
}

// Each trait is implemented for a box of an implementor, so that a part
// that is chosen at run time, such as a `Box<dyn Select>`, is a part.

impl<G, T: Init<G> + ?Sized> Init<G> for Box<T> {
    fn init(&self, rng: &mut Rng) -> G {
        (**self).init(rng)
    }
}

impl<G, T: Crossover<G> + ?Sized> Crossover<G> for Box<T> {
    fn crossover(&self, a: &G, b: &G, rng: &mut Rng) -> G {
        (**self).crossover(a, b, rng)
    }
}

impl<G: ?Sized, T: Mutate<G> + ?Sized> Mutate<G> for Box<T> {
    fn mutate(&self, genotype: &mut G, rng: &mut Rng) {
        (**self).mutate(genotype, rng);
    }
}

impl<G, T: Vary<G> + ?Sized> Vary<G> for Box<T> {
    fn parents(&self) -> usize {
        (**self).parents()
    }

    fn vary(&self, first: &G, others: &[&G], rng: &mut Rng) -> G {
        (**self).vary(first, others, rng)
    }
}

impl<G: ?Sized, T: Mapping<G> + ?Sized> Mapping<G> for Box<T> {
    type Phenotype = T::Phenotype;

    fn phenotype(&self, genotype: &G) -> Result<Self::Phenotype, Fault> {
        (**self).phenotype(genotype)
    }
}

impl<C: ?Sized, T: Evaluate<C> + ?Sized> Evaluate<C> for Box<T> {
    fn objectives(&self) -> Objectives {
        (**self).objectives()
    }

    fn evaluate(&self, candidate: &C) -> Evaluation {
        (**self).evaluate(candidate)
    }

    fn fault_in_front(&self, candidate: &C) -> Option<Fault> {
        (**self).fault_in_front(candidate)
    }
}

impl<T: Select + ?Sized> Select for Box<T> {
    fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v> {
        (**self).select(view, rng)
    }
}

impl<G, T: Collect<G> + ?Sized> Collect<G> for Box<T> {
    fn offer(&mut self, individual: &Individual<G>) {
        (**self).offer(individual);
    }
}

/// An evaluator with one objective, made from a function that returns a
/// number: what [`minimize`] and [`maximize`] return.
///
/// Its objective has the name `fitness`. A result of the function that is
/// not a finite number is the fault [`Fault::Undefined`].
///
/// The type has a name so that an evaluator can stand in a field of a
/// caller's own type. It can be printed whatever kind of function it holds,
/// and it can be sent to another thread where its function can.
#[derive(Clone)]
pub struct OneObjective<F> {
    direction: Direction,
    function: F,
}

/// An evaluator that asks for the smallest result of `function`.
///
/// The objective has the name `fitness`. A result that is NaN or infinite is
/// the fault [`Fault::Undefined`]: the candidate is an invalid individual,
/// and the search goes on.
///
/// The function has to be deterministic, as the contract of [`Evaluate`]
/// says. Where it is a closure, write the type of its argument, as in the
/// example: the compiler does not find it by itself.
///
/// # Examples
///
/// ```
/// use gefe_core::{minimize, Direction, Evaluate, Fault};
///
/// // The sum of the squares: the nearer to zero, the better.
/// let sphere = minimize(|x: &Vec<f64>| x.iter().map(|x| x * x).sum());
///
/// let objectives = sphere.objectives();
/// assert_eq!(objectives.first().name(), "fitness");
/// assert_eq!(objectives.first().direction(), Direction::Minimize);
///
/// assert_eq!(sphere.evaluate(&vec![3.0, 4.0]).unwrap().values(), [25.0]);
/// assert_eq!(sphere.evaluate(&vec![f64::MAX, f64::MAX]), Err(Fault::Undefined));
/// ```
#[must_use]
pub fn minimize<T: ?Sized, F: Fn(&T) -> f64>(function: F) -> OneObjective<F> {
    OneObjective {
        direction: Direction::Minimize,
        function,
    }
}

/// An evaluator that asks for the largest result of `function`.
///
/// The objective has the name `fitness`. A result that is NaN or infinite is
/// the fault [`Fault::Undefined`]: the candidate is an invalid individual,
/// and the search goes on.
///
/// The function has to be deterministic, as the contract of [`Evaluate`]
/// says. Where it is a closure, write the type of its argument, as in the
/// example: the compiler does not find it by itself.
///
/// # Examples
///
/// ```
/// use gefe_core::{maximize, Direction, Evaluate};
///
/// // The number of bits that are set.
/// let ones = maximize(|bits: &[bool]| bits.iter().filter(|bit| **bit).count() as f64);
///
/// assert_eq!(ones.objectives().first().direction(), Direction::Maximize);
/// assert_eq!(ones.evaluate(&[true, false, true]).unwrap().values(), [2.0]);
/// ```
#[must_use]
pub fn maximize<T: ?Sized, F: Fn(&T) -> f64>(function: F) -> OneObjective<F> {
    OneObjective {
        direction: Direction::Maximize,
        function,
    }
}

impl<T: ?Sized, F: Fn(&T) -> f64> Evaluate<T> for OneObjective<F> {
    fn objectives(&self) -> Objectives {
        Objectives::single(Objective::fitness(self.direction))
    }

    fn evaluate(&self, candidate: &T) -> Evaluation {
        Fitness::new(&[(self.function)(candidate)])
    }
}

impl<F> fmt::Debug for OneObjective<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // A function has no text of its own. The direction is what there is
        // to say.
        f.debug_struct("OneObjective")
            .field("direction", &self.direction)
            .finish_non_exhaustive()
    }
}

/// An evaluator of genotypes, made from a mapping and an evaluator of its
/// phenotype.
///
/// A genotype is mapped, and its phenotype is evaluated. Where the mapping
/// fails, its fault is the evaluation of the candidate, and the evaluator
/// is not called. The objectives are those of the evaluator.
///
/// It stands in front of its evaluator:
/// [`fault_in_front`](Evaluate::fault_in_front) is the fault of the mapping,
/// and for a genotype with a phenotype what the evaluator returns for that
/// phenotype. The mapping is run by each of the two methods.
///
/// Both parts are public fields: the type has nothing to check.
///
/// # Examples
///
/// ```
/// use gefe_core::{minimize, Evaluate, Fault, Mapped, Mapping};
///
/// /// Reads bits as a number, and has none for an empty genotype.
/// struct Binary;
///
/// impl Mapping<[bool]> for Binary {
///     type Phenotype = u32;
///
///     fn phenotype(&self, genotype: &[bool]) -> Result<u32, Fault> {
///         if genotype.is_empty() {
///             return Err(Fault::Mapping);
///         }
///         Ok(genotype.iter().fold(0, |number, bit| number * 2 + u32::from(*bit)))
///     }
/// }
///
/// let evaluator = Mapped {
///     mapping: Binary,
///     evaluator: minimize(|number: &u32| f64::from(*number)),
/// };
/// assert_eq!(evaluator.evaluate(&[true, false, true]).unwrap().values(), [5.0]);
/// assert_eq!(evaluator.evaluate(&[]), Err(Fault::Mapping));
///
/// // The mapping has no phenotype for an empty genotype, so the evaluator of
/// // numbers is not reached for it.
/// assert_eq!(evaluator.fault_in_front(&[]), Some(Fault::Mapping));
/// assert_eq!(evaluator.fault_in_front(&[true]), None);
/// ```
#[derive(Debug, Clone)]
pub struct Mapped<M, E> {
    /// Turns a genotype into its phenotype.
    pub mapping: M,
    /// Evaluates a phenotype.
    pub evaluator: E,
}

impl<G: ?Sized, M: Mapping<G>, E: Evaluate<M::Phenotype>> Evaluate<G> for Mapped<M, E> {
    fn objectives(&self) -> Objectives {
        self.evaluator.objectives()
    }

    fn evaluate(&self, genotype: &G) -> Evaluation {
        self.evaluator.evaluate(&self.mapping.phenotype(genotype)?)
    }

    fn fault_in_front(&self, genotype: &G) -> Option<Fault> {
        match self.mapping.phenotype(genotype) {
            Ok(phenotype) => self.evaluator.fault_in_front(&phenotype),
            Err(fault) => Some(fault),
        }
    }
}
