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
/// documentation shows it. There is one exception:
/// [`RealSpace::with_bounds`](crate::RealSpace::with_bounds) names the fields
/// as [`RealSpace::new`](crate::RealSpace::new) does, so that one thing that
/// is wrong is one error, whichever of the two was called.
///
/// `position` is the place of a pair in the list of bounds that
/// [`RealSpace::with_bounds`](crate::RealSpace::with_bounds) was given,
/// counted from 0. It is `None` where a refusal concerns no single position.
///
/// Where more than one thing is wrong, one error names the first, in an order
/// that the refusing function documents.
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
///         SpaceError::Zero { field, .. }
///         | SpaceError::AboveCeiling { field, .. }
///         | SpaceError::NotFinite { field, .. }
///         | SpaceError::OutOfRange { field, .. }
///         | SpaceError::Conflict { field, .. } => field,
///         SpaceError::TooWide { .. } => "the bounds",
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
///         SpaceError::Zero { field, .. }
///         | SpaceError::AboveCeiling { field, .. }
///         | SpaceError::NotFinite { field, .. }
///         | SpaceError::OutOfRange { field, .. }
///         | SpaceError::Conflict { field, .. } => field,
///         SpaceError::TooWide { .. } => "the bounds",
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpaceError {
    /// A number that has to be at least one is zero.
    ///
    /// ```
    /// use gefe_ga::{BitSpace, SpaceError};
    ///
    /// let error = BitSpace::new(0).unwrap_err();
    /// assert!(matches!(error, SpaceError::Zero { field: "length", .. }));
    /// ```
    ///
    /// Another crate cannot write this variant, because a field may be added
    /// to it:
    ///
    /// ```compile_fail
    /// use gefe_ga::{BitSpace, SpaceError};
    ///
    /// let error = SpaceError::Zero { field: "length" };
    /// assert!(matches!(error, SpaceError::Zero { field: "length", .. }));
    /// ```
    #[non_exhaustive]
    Zero {
        /// The setting that was refused.
        field: &'static str,
    },
    /// A value is above the largest that gefe supports.
    ///
    /// ```
    /// use gefe_ga::{BitSpace, SpaceError};
    ///
    /// let error = BitSpace::new(usize::MAX).unwrap_err();
    /// assert!(matches!(error, SpaceError::AboveCeiling { field: "length", .. }));
    /// ```
    ///
    /// Another crate cannot write this variant, because a field may be added
    /// to it:
    ///
    /// ```compile_fail
    /// use gefe_ga::{BitSpace, SpaceError};
    ///
    /// let error = SpaceError::AboveCeiling { field: "length", ceiling: 1 };
    /// assert!(matches!(error, SpaceError::AboveCeiling { field: "length", .. }));
    /// ```
    #[non_exhaustive]
    AboveCeiling {
        /// The setting that was refused.
        field: &'static str,
        /// The largest value that is accepted.
        ceiling: u64,
    },
    /// A number is NaN or infinite.
    ///
    /// ```
    /// use gefe_ga::{RealSpace, SpaceError};
    ///
    /// let error = RealSpace::new(1, f64::NAN, 1.0).unwrap_err();
    /// assert!(matches!(error, SpaceError::NotFinite { field: "lower", .. }));
    /// ```
    ///
    /// Another crate cannot write this variant, because a field may be added
    /// to it:
    ///
    /// ```compile_fail
    /// use gefe_ga::{RealSpace, SpaceError};
    ///
    /// let error = SpaceError::NotFinite { field: "lower", position: None };
    /// assert!(matches!(error, SpaceError::NotFinite { field: "lower", .. }));
    /// ```
    #[non_exhaustive]
    NotFinite {
        /// The setting that was refused.
        field: &'static str,
        /// The position of the pair of bounds that holds the number, where
        /// there is one.
        position: Option<usize>,
    },
    /// A number is finite, and outside the range that the setting allows.
    ///
    /// ```
    /// use gefe_ga::{RealSpace, SpaceError};
    ///
    /// let error = RealSpace::new(1, 0.0, 1.0).unwrap().gaussian(gefe_core::Probability::ONE, 0.0).unwrap_err();
    /// assert!(matches!(error, SpaceError::OutOfRange { field: "sigma", .. }));
    /// ```
    ///
    /// Another crate cannot write this variant, because a field may be added
    /// to it:
    ///
    /// ```compile_fail
    /// use gefe_ga::{RealSpace, SpaceError};
    ///
    /// let error = SpaceError::OutOfRange { field: "sigma" };
    /// assert!(matches!(error, SpaceError::OutOfRange { field: "sigma", .. }));
    /// ```
    #[non_exhaustive]
    OutOfRange {
        /// The setting that was refused.
        field: &'static str,
    },
    /// Two settings do not fit each other.
    ///
    /// ```
    /// use gefe_ga::{RealSpace, SpaceError};
    ///
    /// let error = RealSpace::new(1, 1.0, 0.0).unwrap_err();
    /// assert!(matches!(error, SpaceError::Conflict { field: "lower", .. }));
    /// ```
    ///
    /// Another crate cannot write this variant, because a field may be added
    /// to it:
    ///
    /// ```compile_fail
    /// use gefe_ga::{RealSpace, SpaceError};
    ///
    /// let error = SpaceError::Conflict { field: "lower", with: "upper", position: None };
    /// assert!(matches!(error, SpaceError::Conflict { field: "lower", .. }));
    /// ```
    #[non_exhaustive]
    Conflict {
        /// The setting that was refused.
        field: &'static str,
        /// The setting that it does not fit.
        with: &'static str,
        /// The position of the pair of bounds that holds the two, where there
        /// is one.
        position: Option<usize>,
    },
    /// The difference of the two bounds of one pair is not a finite number.
    ///
    /// ```
    /// use gefe_ga::{RealSpace, SpaceError};
    ///
    /// let error = RealSpace::new(1, -f64::MAX, f64::MAX).unwrap_err();
    /// assert!(matches!(error, SpaceError::TooWide { position: None, .. }));
    /// ```
    ///
    /// Another crate cannot write this variant, because a field may be added
    /// to it:
    ///
    /// ```compile_fail
    /// use gefe_ga::{RealSpace, SpaceError};
    ///
    /// let error = SpaceError::TooWide { position: None };
    /// assert!(matches!(error, SpaceError::TooWide { position: None, .. }));
    /// ```
    #[non_exhaustive]
    TooWide {
        /// The position of the pair of bounds, where there is one.
        position: Option<usize>,
    },
}

/// Writes where in a list of bounds something is, where it is in one place.
struct At(Option<usize>);

impl fmt::Display for At {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(position) => write!(f, " at position {position}, counted from 0,"),
            None => Ok(()),
        }
    }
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
            SpaceError::NotFinite { field, position } => write!(
                f,
                "`{field}`{} is NaN or infinite. Give a finite number, and look at where the \
                 value was computed: a division by zero gives one of them.",
                At(*position)
            ),
            SpaceError::OutOfRange { field } => write!(
                f,
                "`{field}` is outside the range that is allowed for it. The documentation of \
                 the function that refused it names the range."
            ),
            SpaceError::Conflict {
                field,
                with,
                position,
            } => write!(
                f,
                "`{field}`{} does not fit `{with}`. Change one of the two. The documentation of \
                 the function that refused them says how they have to fit.",
                At(*position)
            ),
            SpaceError::TooWide { position } => write!(
                f,
                "The difference `upper - lower`{} is not a finite number. Give bounds that \
                 are closer together.",
                At(*position)
            ),
        }
    }
}

impl core::error::Error for SpaceError {}
