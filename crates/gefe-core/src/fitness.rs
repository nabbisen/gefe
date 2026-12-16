//! Fitness, and the one order of gefe.

use alloc::boxed::Box;
use core::cmp::Ordering;
use core::fmt;

use crate::objective::Directions;
use crate::{Direction, Fault, Id, Objectives};

#[cfg(test)]
mod tests;

/// The fitness of one candidate: one finite number for each objective.
///
/// A fitness is checked once, where it is made, and holds no NaN, no
/// infinity and no negative zero. So two values of a fitness always compare,
/// and equal values are the same bits.
///
/// A fitness has no order of its own: which of two is the better one depends
/// on the objectives. [`better`] compares two under given objectives, and
/// [`rank_order`] ranks two individuals.
///
/// # Examples
///
/// ```
/// use gefe_core::{Fault, Fitness};
///
/// let fitness = Fitness::new(&[0.25, 17.0])?;
/// assert_eq!(fitness.values(), [0.25, 17.0]);
///
/// // A value that is not a finite number is the fault `undefined`.
/// assert_eq!(Fitness::new(&[1.0 / 0.0]), Err(Fault::Undefined));
/// # Ok::<(), Fault>(())
/// ```
#[derive(Clone, PartialEq)]
pub struct Fitness(Form);

/// One value in place, so that the fitness of one objective needs no
/// allocation. Any other number of values in a boxed slice: exactly one
/// value is never held there, so equal values are an equal form.
#[derive(Clone, PartialEq)]
enum Form {
    One(f64),
    Other(Box<[f64]>),
}

impl Fitness {
    /// The fitness with the given values, one for each objective, in the
    /// order of the objectives.
    ///
    /// A negative zero becomes a positive one.
    ///
    /// The number of values is not checked here, because a fitness does not
    /// know the objectives. A search checks it when it is told the
    /// evaluations of a batch, and refuses a batch in which a fitness has
    /// another number of values than there are objectives. A fitness of no
    /// values can be made, and no search accepts it.
    ///
    /// # Errors
    ///
    /// | Refused | Fault | What to do |
    /// |---|---|---|
    /// | A value that is NaN or infinite | [`Fault::Undefined`] | Nothing, where the candidate is at fault: it is an invalid individual, and the search goes on. Where every candidate is undefined, look at the evaluator |
    pub fn new(values: &[f64]) -> Result<Fitness, Fault> {
        if values.iter().any(|value| !value.is_finite()) {
            return Err(Fault::Undefined);
        }
        Ok(Fitness(match values {
            [one] => Form::One(without_the_sign_of_zero(*one)),
            other => Form::Other(
                other
                    .iter()
                    .copied()
                    .map(without_the_sign_of_zero)
                    .collect(),
            ),
        }))
    }

    /// The values, one for each objective.
    #[must_use]
    pub fn values(&self) -> &[f64] {
        match &self.0 {
            Form::One(value) => core::slice::from_ref(value),
            Form::Other(values) => values,
        }
    }
}

/// `value`, and for a negative zero the positive one.
fn without_the_sign_of_zero(value: f64) -> f64 {
    // The two zeros are equal as numbers and differ in one bit, so the
    // negative one is found by its bits.
    if value.to_bits() == (-0.0_f64).to_bits() {
        0.0
    } else {
        value
    }
}

impl fmt::Debug for Fitness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The values, and not the form in which they are held.
        f.debug_tuple("Fitness").field(&self.values()).finish()
    }
}

/// What the evaluation of one candidate gave: its fitness, or the fault for
/// which it has none.
pub type Evaluation = Result<Fitness, Fault>;

/// Which of two individuals ranks first where nothing else decides: the one
/// that was made earlier, or the one that was made later.
///
/// Identifiers are given in the order in which individuals are made, so the
/// older individual is the one with the lower identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ties {
    /// The individual with the lower identifier ranks first.
    Older,
    /// The individual with the higher identifier ranks first.
    Newer,
}

impl Ties {
    /// The identifier of the rule, as files and summaries write it: `older`
    /// or `newer`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Ties::Older => "older",
            Ties::Newer => "newer",
        }
    }
}

/// How `a` ranks against `b`: [`Ordering::Less`] when `a` ranks first.
///
/// This is the one order of gefe. Everything that ranks calls it, so no
/// result depends on a second rule or on a sorting routine.
///
/// 1. A valid individual ranks before an invalid one.
/// 2. Of two valid ones, the one with the [better](better) fitness ranks
///    first.
/// 3. Otherwise the identifiers decide, by `ties`.
///
/// The identifiers of a run are unique, so two different individuals of a
/// run never rank equal.
///
/// # What is not an individual of a run
///
/// The order is total for whatever it is given, so a sort by it ends, and
/// ends in this order, also for entries that no run produces:
///
/// - **Two entries with one identifier** are ranked by their evaluations.
///   They are equal only where neither evaluation ranks first, as an entry
///   and itself are.
/// - **A fitness with another number of values than there are objectives**
///   is compared by the values that both have and that have an objective.
///   Where those are equal, the fitness with more of them ranks first. So a
///   fitness that lacks a value loses its ties, and a fitness of no values
///   ranks after every other fitness, and before every fault. Inside a
///   search this does not occur: a batch with such a fitness is refused.
///
/// # Examples
///
/// ```
/// use core::cmp::Ordering;
/// use gefe_core::{rank_order, Fault, Fitness, Id, Objective, Objectives, Ties};
///
/// let objectives = Objectives::single(Objective::minimize("error")?);
/// let small = (Id::new(7), &Fitness::new(&[0.5]));
/// let large = (Id::new(3), &Fitness::new(&[2.0]));
/// let failed = (Id::new(1), &Err(Fault::Undefined));
///
/// // The smaller error first, and a candidate without a fitness last.
/// assert_eq!(rank_order(&objectives, Ties::Older, small, large), Ordering::Less);
/// assert_eq!(rank_order(&objectives, Ties::Older, failed, large), Ordering::Greater);
///
/// // Where the fitness is the same, the identifiers decide.
/// let twin = (Id::new(9), &Fitness::new(&[0.5]));
/// assert_eq!(rank_order(&objectives, Ties::Older, small, twin), Ordering::Less);
/// assert_eq!(rank_order(&objectives, Ties::Newer, small, twin), Ordering::Greater);
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
#[must_use]
pub fn rank_order(
    objectives: &Objectives,
    ties: Ties,
    a: (Id, &Evaluation),
    b: (Id, &Evaluation),
) -> Ordering {
    order(&Directions::of(objectives), ties, a, b)
}

/// [`rank_order`], under the directions of the objectives.
pub(crate) fn order(
    directions: &Directions,
    ties: Ties,
    a: (Id, &Evaluation),
    b: (Id, &Evaluation),
) -> Ordering {
    let by_evaluation = match (a.1, b.1) {
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        // The kind of a fault ranks nothing.
        (Err(_), Err(_)) => Ordering::Equal,
        (Ok(a), Ok(b)) => by_values(directions, a, b).then_with(|| by_width(directions, a, b)),
    };
    by_evaluation.then_with(|| match ties {
        Ties::Older => a.0.cmp(&b.0),
        Ties::Newer => b.0.cmp(&a.0),
    })
}

/// Whether `a` is better than `b` under the objectives: whether, at the
/// first objective where their values differ, the value of `a` is the better
/// one in the direction of that objective.
///
/// Two fitnesses with the same values are equally good, and neither is
/// better. No identifier is looked at, and no rule for ties.
///
/// With a fitness that has another number of values than there are
/// objectives, the values that both have and that have an objective are
/// compared. Inside a search this does not occur.
///
/// # Examples
///
/// ```
/// use gefe_core::{better, Fitness, Objective, Objectives};
///
/// let objectives = Objectives::new(vec![
///     Objective::minimize("error")?,
///     Objective::maximize("coverage")?,
/// ])?;
/// let a = Fitness::new(&[0.5, 10.0]).unwrap();
/// let b = Fitness::new(&[0.5, 30.0]).unwrap();
/// let c = Fitness::new(&[0.1, 1.0]).unwrap();
///
/// // The same error: the larger coverage is better.
/// assert!(better(&objectives, &b, &a));
/// // A smaller error is better whatever the coverage.
/// assert!(better(&objectives, &c, &b));
/// assert!(!better(&objectives, &a, &a));
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
#[must_use]
pub fn better(objectives: &Objectives, a: &Fitness, b: &Fitness) -> bool {
    better_under(&Directions::of(objectives), a, b)
}

/// [`better`], under the directions of the objectives.
pub(crate) fn better_under(directions: &Directions, a: &Fitness, b: &Fitness) -> bool {
    by_values(directions, a, b) == Ordering::Less
}

/// How the values of `a` rank against those of `b`, as far as both have a
/// value and an objective: [`Ordering::Less`] when `a` is the better one.
fn by_values(directions: &Directions, a: &Fitness, b: &Fitness) -> Ordering {
    let pairs = a.values().iter().zip(b.values());
    for (direction, (&a, &b)) in directions.iter().zip(pairs) {
        let (first, second) = match direction {
            Direction::Minimize => (a, b),
            Direction::Maximize => (b, a),
        };
        // Exact: a fitness holds no NaN, so two values always compare, and
        // no negative zero, so two values that compare as equal are the
        // same bits.
        if first < second {
            return Ordering::Less;
        }
        // Exact, for the same reason.
        if first > second {
            return Ordering::Greater;
        }
    }
    Ordering::Equal
}

/// The fitness with more values that have an objective ranks first: one
/// that lacks a value loses its ties. Among fitnesses of the number of
/// values that the objectives have, which is every fitness inside a search,
/// this ranks nothing.
fn by_width(directions: &Directions, a: &Fitness, b: &Fitness) -> Ordering {
    let with_an_objective =
        |fitness: &Fitness| fitness.values().len().min(directions.count().get());
    with_an_objective(b).cmp(&with_an_objective(a))
}
