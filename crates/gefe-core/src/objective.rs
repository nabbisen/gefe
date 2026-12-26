//! Objectives: what a search optimizes, and in which direction.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt;
use core::num::NonZeroUsize;

use crate::ConfigError;

#[cfg(test)]
mod tests;

/// The largest number of objectives that a set of objectives holds.
///
/// Every size in gefe has a limit, and a setting above it is refused where
/// it is made: [`Objectives::new`] returns [`ConfigError::AboveCeiling`].
///
/// A search with this number of objectives, and every other setting small,
/// was run through its first three generations on Linux, macOS and
/// Windows, and ended within the 30 minutes and 8 GiB of memory that gefe
/// allows such a run. The table of limits in the documentation of gefe
/// records the runs. The value holds alone.
pub const MAX_OBJECTIVES: usize = 16;

/// The ceiling as the number that an error carries.
const CEILING: u64 = MAX_OBJECTIVES as u64;

/// The largest number of bytes of a name.
const MAX_NAME_BYTES: usize = 64;

/// The name that [`minimize`](crate::minimize) and
/// [`maximize`](crate::maximize) give their one objective.
const FITNESS: &str = "fitness";

/// Whether the smaller or the larger value of an objective is the better
/// one.
///
/// A value is given in the direction in which its user thinks: an error is
/// minimized and a score is maximized, and nothing is negated to turn one
/// into the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// The smaller value is the better one.
    Minimize,
    /// The larger value is the better one.
    Maximize,
}

impl Direction {
    /// The identifier of the direction, as files and summaries write it:
    /// `minimize` or `maximize`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Direction::Minimize => "minimize",
            Direction::Maximize => "maximize",
        }
    }
}

/// One objective: a name, and the direction in which its values are better.
///
/// # What a name is
///
/// A name is made of the ASCII letters, the digits and `_`, begins with a
/// letter, and has from 1 to 64 bytes. A name reaches every result and every
/// summary of a run, so it is restricted where it enters: `error`,
/// `tree_size` and `f1` are names, and `tree size`, `1st`, `_cost` and the
/// empty text are not.
///
/// # Examples
///
/// ```
/// use gefe_core::{Direction, Objective};
///
/// let error = Objective::minimize("error")?;
/// assert_eq!(error.name(), "error");
/// assert_eq!(error.direction(), Direction::Minimize);
/// assert!(Objective::maximize("tree size").is_err());
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objective {
    name: Box<str>,
    direction: Direction,
}

impl Objective {
    /// An objective of which the smaller value is the better one.
    ///
    /// # Errors
    ///
    /// | Refused | Error | What to do |
    /// |---|---|---|
    /// | A `name` that is empty, longer than 64 bytes, or [not a name](Objective#what-a-name-is) | [`ConfigError::InvalidName`], with the field `name` | Use ASCII letters, digits and `_`, and begin with a letter |
    pub fn minimize(name: &str) -> Result<Objective, ConfigError> {
        Objective::new(name, Direction::Minimize)
    }

    /// An objective of which the larger value is the better one.
    ///
    /// # Errors
    ///
    /// | Refused | Error | What to do |
    /// |---|---|---|
    /// | A `name` that is empty, longer than 64 bytes, or [not a name](Objective#what-a-name-is) | [`ConfigError::InvalidName`], with the field `name` | Use ASCII letters, digits and `_`, and begin with a letter |
    pub fn maximize(name: &str) -> Result<Objective, ConfigError> {
        Objective::new(name, Direction::Maximize)
    }

    fn new(name: &str, direction: Direction) -> Result<Objective, ConfigError> {
        if !is_name(name) {
            return Err(ConfigError::invalid_name("name"));
        }
        Ok(Objective {
            name: name.into(),
            direction,
        })
    }

    /// The objective with the name `fitness`, which is a name: a test holds
    /// that this is what [`Objective::minimize`] and [`Objective::maximize`]
    /// make of that name.
    pub(crate) fn fitness(direction: Direction) -> Objective {
        Objective {
            name: FITNESS.into(),
            direction,
        }
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The direction in which a value is the better one.
    #[must_use]
    pub fn direction(&self) -> Direction {
        self.direction
    }
}

/// Whether `name` is a name: ASCII letters, digits and `_`, a letter first,
/// and from 1 to [`MAX_NAME_BYTES`] bytes.
fn is_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    name.len() <= MAX_NAME_BYTES
        && bytes
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic())
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

/// What a search optimizes: one objective or more, in the order of their
/// priority.
///
/// A set of objectives is never empty, its names differ, and it holds at
/// most [`MAX_OBJECTIVES`]. The first objective decides which of two
/// candidates is the better one. A later objective is looked at only where
/// every earlier one is an exact tie.
///
/// An evaluator states its objectives, and a search is built from what the
/// evaluator states, so that the two cannot differ by a name that was typed
/// twice.
///
/// # Examples
///
/// ```
/// use gefe_core::{Objective, Objectives};
///
/// // The smallest error first. Of two with the same error, the smaller tree.
/// let objectives = Objectives::new(vec![
///     Objective::minimize("error")?,
///     Objective::minimize("tree_size")?,
/// ])?;
/// assert_eq!(objectives.len().get(), 2);
/// assert_eq!(objectives.first().name(), "error");
///
/// let one = Objectives::single(Objective::maximize("score")?);
/// assert_eq!(one.len().get(), 1);
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objectives {
    // The first is apart from the others, so that a set without one cannot
    // be written down.
    first: Objective,
    rest: Vec<Objective>,
}

impl Objectives {
    /// The objectives of a search, the most important first.
    ///
    /// # Errors
    ///
    /// | Refused | Error | What to do |
    /// |---|---|---|
    /// | More than [`MAX_OBJECTIVES`] objectives | [`ConfigError::AboveCeiling`], with the field `objectives` and the ceiling | Give fewer objectives |
    /// | An empty list | [`ConfigError::Empty`], with the field `objectives` | Give at least one objective |
    /// | A name that occurred before in the list | [`ConfigError::DuplicateName`], with the field `objectives` and the index of the second objective of that name | Give each objective a name of its own |
    pub fn new(objectives: Vec<Objective>) -> Result<Objectives, ConfigError> {
        // The ceiling first: it bounds the search for a name that occurs
        // twice, which compares every objective with those before it.
        if objectives.len() > MAX_OBJECTIVES {
            return Err(ConfigError::above_ceiling("objectives", CEILING));
        }
        for (index, objective) in objectives.iter().enumerate() {
            let mut earlier = objectives.iter().take(index);
            if earlier.any(|earlier| earlier.name == objective.name) {
                return Err(ConfigError::duplicate_name("objectives", index));
            }
        }
        let mut objectives = objectives.into_iter();
        match objectives.next() {
            Some(first) => Ok(Objectives {
                first,
                rest: objectives.collect(),
            }),
            None => Err(ConfigError::empty("objectives")),
        }
    }

    /// One objective, the common case. It cannot be refused: one objective
    /// is not an empty list, not too many, and has no second name.
    #[must_use]
    pub fn single(objective: Objective) -> Objectives {
        Objectives {
            first: objective,
            rest: Vec::new(),
        }
    }

    /// The number of objectives: at least one, and at most
    /// [`MAX_OBJECTIVES`].
    ///
    /// A set is never empty, and the type of its length says so.
    #[must_use]
    pub fn len(&self) -> NonZeroUsize {
        // At most `MAX_OBJECTIVES` in all, so the sum is exact.
        NonZeroUsize::MIN.saturating_add(self.rest.len())
    }

    /// The objective with the highest priority.
    #[must_use]
    pub fn first(&self) -> &Objective {
        &self.first
    }

    /// The objectives, the most important first.
    pub fn iter(&self) -> impl Iterator<Item = &Objective> {
        core::iter::once(&self.first).chain(self.rest.iter())
    }
}

/// The directions of a set of objectives, in their order, without the
/// names: all that the order needs of them.
///
/// It is small and copied, so that what was ranked under objectives can
/// remember them: a ranking does, and a report.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Directions {
    count: NonZeroUsize,
    // The first `count` are the directions of the objectives. The others
    // are never read, and are the same in every value.
    of: [Direction; MAX_OBJECTIVES],
}

impl Directions {
    /// The directions of `objectives`.
    pub(crate) fn of(objectives: &Objectives) -> Directions {
        let mut of = [Direction::Minimize; MAX_OBJECTIVES];
        // A set of objectives has at most `MAX_OBJECTIVES`: each has a place.
        for (place, objective) in of.iter_mut().zip(objectives.iter()) {
            *place = objective.direction();
        }
        Directions {
            count: objectives.len(),
            of,
        }
    }

    /// The number of the objectives.
    pub(crate) fn count(&self) -> NonZeroUsize {
        self.count
    }

    /// The direction of the most important objective.
    pub(crate) fn first(&self) -> Direction {
        let [first, ..] = self.of;
        first
    }

    /// The directions, that of the most important objective first.
    pub(crate) fn iter(&self) -> impl Iterator<Item = Direction> + '_ {
        self.of.iter().copied().take(self.count.get())
    }
}

impl fmt::Debug for Directions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
