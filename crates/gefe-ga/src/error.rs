//! The error of a search space.

use core::fmt;

#[cfg(test)]
mod tests;

/// A search space, or a part of one, that is refused, with the name of the
/// setting and the reason.
///
/// Nothing is corrected in silence: a value that breaks a rule is refused,
/// and the error says which one and what to do.
///
/// `field` is the name of the parameter of the refusing function, as its
/// documentation shows it.
///
/// # Reading an error
///
/// A later version of gefe can add a variant, and a field to a variant. Code
/// that reads an error therefore matches a variant with `..`, and has an arm
/// for the variants that it does not know:
///
/// ```
/// use gefe_ga::{BitSpace, SpaceError};
///
/// match BitSpace::new(0) {
///     Err(SpaceError::Zero { field, .. }) => assert_eq!(field, "length"),
///     Err(other) => panic!("another error: {other}"),
///     Ok(_) => panic!("a space of no bits"),
/// }
/// ```
///
/// That arm is needed also where every variant of today is named:
///
/// ```
/// use gefe_ga::SpaceError;
///
/// fn field_of(error: &SpaceError) -> &'static str {
///     match error {
///         SpaceError::Zero { field, .. } | SpaceError::AboveCeiling { field, .. } => field,
///         _ => "a setting",
///     }
/// }
/// # assert_eq!(field_of(&gefe_ga::BitSpace::new(0).unwrap_err()), "length");
/// ```
///
/// Without it, this does not compile:
///
/// ```compile_fail
/// use gefe_ga::SpaceError;
///
/// fn field_of(error: &SpaceError) -> &'static str {
///     match error {
///         SpaceError::Zero { field, .. } | SpaceError::AboveCeiling { field, .. } => field,
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpaceError {
    /// A number that has to be at least one is zero.
    #[non_exhaustive]
    Zero {
        /// The setting that was refused.
        field: &'static str,
    },
    /// A value is above the largest that gefe supports.
    #[non_exhaustive]
    AboveCeiling {
        /// The setting that was refused.
        field: &'static str,
        /// The largest value that is accepted.
        ceiling: u64,
    },
}

impl fmt::Display for SpaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpaceError::Zero { field } => {
                write!(f, "`{field}` is zero. Give a number of at least 1.")
            }
            SpaceError::AboveCeiling { field, ceiling } => write!(
                f,
                "`{field}` is above {ceiling}, the largest value that gefe supports for it. \
                 Give a value of at most {ceiling}."
            ),
        }
    }
}

impl core::error::Error for SpaceError {}
