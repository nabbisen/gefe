//! The error of a setting.

use core::fmt;

#[cfg(test)]
mod tests;

/// A setting that gefe refuses, with the name of the setting and the reason.
///
/// It is returned where a value is made that has a rule: a probability, a set
/// of objectives, an engine, one of its parts, a set of limits. Nothing is
/// corrected in silence: a value that breaks a rule is refused, and the error
/// says which one and what to do.
///
/// `field` is the name of the parameter, or of the field of a configuration,
/// as the documentation of the refusing function shows it.
///
/// # Reading an error
///
/// A later version of gefe can add a variant, and a field to a variant. Code
/// that reads an error therefore matches a variant with `..`, and has an arm
/// for the variants that it does not know:
///
/// ```
/// use gefe_core::{ConfigError, Probability};
///
/// let refused = Probability::new(2.0);
/// match refused {
///     Err(ConfigError::OutOfRange { field, .. }) => assert_eq!(field, "value"),
///     Err(other) => panic!("another error: {other}"),
///     Ok(_) => panic!("2 is no chance"),
/// }
/// ```
///
/// That arm is needed also where every variant of today is named:
///
/// ```
/// use gefe_core::ConfigError;
///
/// fn field_of(error: &ConfigError) -> &'static str {
///     match error {
///         ConfigError::Zero { field, .. } | ConfigError::Empty { field, .. } => field,
///         ConfigError::AboveCeiling { field, .. } | ConfigError::OutOfRange { field, .. } => field,
///         ConfigError::NotFinite { field, .. } | ConfigError::Conflict { field, .. } => field,
///         ConfigError::InvalidName { field, .. } | ConfigError::DuplicateName { field, .. } => field,
///         _ => "a setting",
///     }
/// }
/// assert_eq!(field_of(&ConfigError::zero("population")), "population");
/// ```
///
/// Without it, this does not compile:
///
/// ```compile_fail
/// use gefe_core::ConfigError;
///
/// fn field_of(error: &ConfigError) -> &'static str {
///     match error {
///         ConfigError::Zero { field, .. } | ConfigError::Empty { field, .. } => field,
///         ConfigError::AboveCeiling { field, .. } | ConfigError::OutOfRange { field, .. } => field,
///         ConfigError::NotFinite { field, .. } | ConfigError::Conflict { field, .. } => field,
///         ConfigError::InvalidName { field, .. } | ConfigError::DuplicateName { field, .. } => field,
///     }
/// }
/// assert_eq!(field_of(&ConfigError::zero("population")), "population");
/// ```
///
/// # Making an error
///
/// Each variant has a function that makes it, named like the variant in lower
/// case with underscores, with the fields in their order. Another crate
/// cannot write a variant in the variant's own syntax, because a field may be
/// added: a search or a part of a caller's own that refuses a setting calls
/// the function.
///
/// ```
/// use gefe_core::ConfigError;
///
/// let error = ConfigError::above_ceiling("population", 1_000_000);
/// assert!(matches!(error, ConfigError::AboveCeiling { ceiling: 1_000_000, .. }));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigError {
    /// A number that has to be at least one is zero.
    #[non_exhaustive]
    Zero {
        /// The setting that was refused.
        field: &'static str,
    },
    /// A list that needs an element has none.
    #[non_exhaustive]
    Empty {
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
    /// A number is finite, and outside the range that the setting allows.
    #[non_exhaustive]
    OutOfRange {
        /// The setting that was refused.
        field: &'static str,
    },
    /// A number is NaN or infinite.
    #[non_exhaustive]
    NotFinite {
        /// The setting that was refused.
        field: &'static str,
    },
    /// Two settings do not fit each other.
    #[non_exhaustive]
    Conflict {
        /// The setting that was refused.
        field: &'static str,
        /// The setting that it does not fit.
        with: &'static str,
    },
    /// A name is empty, too long, or holds a character that a name may not
    /// hold.
    #[non_exhaustive]
    InvalidName {
        /// The setting that was refused.
        field: &'static str,
    },
    /// The name of the element at `index` occurred before in the list.
    #[non_exhaustive]
    DuplicateName {
        /// The list that was refused.
        field: &'static str,
        /// The position of the second element with that name, counted from 0.
        index: usize,
    },
}

impl ConfigError {
    /// A number that has to be at least one is zero.
    ///
    /// ```
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::zero("population");
    /// assert!(matches!(error, ConfigError::Zero { field: "population", .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::Zero { field: "population" };
    /// assert!(matches!(error, ConfigError::Zero { field: "population", .. }));
    /// ```
    #[must_use]
    pub fn zero(field: &'static str) -> ConfigError {
        ConfigError::Zero { field }
    }

    /// A list that needs an element has none.
    ///
    /// ```
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::empty("objectives");
    /// assert!(matches!(error, ConfigError::Empty { field: "objectives", .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::Empty { field: "objectives" };
    /// assert!(matches!(error, ConfigError::Empty { field: "objectives", .. }));
    /// ```
    #[must_use]
    pub fn empty(field: &'static str) -> ConfigError {
        ConfigError::Empty { field }
    }

    /// A value is above `ceiling`, the largest that gefe supports.
    ///
    /// ```
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::above_ceiling("population", 1_000_000);
    /// assert!(matches!(error, ConfigError::AboveCeiling { ceiling: 1_000_000, .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::AboveCeiling { field: "population", ceiling: 1_000_000 };
    /// assert!(matches!(error, ConfigError::AboveCeiling { ceiling: 1_000_000, .. }));
    /// ```
    #[must_use]
    pub fn above_ceiling(field: &'static str, ceiling: u64) -> ConfigError {
        ConfigError::AboveCeiling { field, ceiling }
    }

    /// A number is finite, and outside the range that the setting allows.
    ///
    /// ```
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::out_of_range("value");
    /// assert!(matches!(error, ConfigError::OutOfRange { field: "value", .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::OutOfRange { field: "value" };
    /// assert!(matches!(error, ConfigError::OutOfRange { field: "value", .. }));
    /// ```
    #[must_use]
    pub fn out_of_range(field: &'static str) -> ConfigError {
        ConfigError::OutOfRange { field }
    }

    /// A number is NaN or infinite.
    ///
    /// ```
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::not_finite("value");
    /// assert!(matches!(error, ConfigError::NotFinite { field: "value", .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::NotFinite { field: "value" };
    /// assert!(matches!(error, ConfigError::NotFinite { field: "value", .. }));
    /// ```
    #[must_use]
    pub fn not_finite(field: &'static str) -> ConfigError {
        ConfigError::NotFinite { field }
    }

    /// The setting `field` does not fit the setting `with`.
    ///
    /// ```
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::conflict("elite", "population");
    /// assert!(matches!(error, ConfigError::Conflict { field: "elite", with: "population", .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::Conflict { field: "elite", with: "population" };
    /// assert!(matches!(error, ConfigError::Conflict { field: "elite", with: "population", .. }));
    /// ```
    #[must_use]
    pub fn conflict(field: &'static str, with: &'static str) -> ConfigError {
        ConfigError::Conflict { field, with }
    }

    /// A name is empty, too long, or holds a character that a name may not
    /// hold.
    ///
    /// ```
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::invalid_name("objectives");
    /// assert!(matches!(error, ConfigError::InvalidName { field: "objectives", .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::InvalidName { field: "objectives" };
    /// assert!(matches!(error, ConfigError::InvalidName { field: "objectives", .. }));
    /// ```
    #[must_use]
    pub fn invalid_name(field: &'static str) -> ConfigError {
        ConfigError::InvalidName { field }
    }

    /// The name of the element at `index` occurred before in the list.
    ///
    /// ```
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::duplicate_name("objectives", 3);
    /// assert!(matches!(error, ConfigError::DuplicateName { index: 3, .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ConfigError;
    ///
    /// let error = ConfigError::DuplicateName { field: "objectives", index: 3 };
    /// assert!(matches!(error, ConfigError::DuplicateName { index: 3, .. }));
    /// ```
    #[must_use]
    pub fn duplicate_name(field: &'static str, index: usize) -> ConfigError {
        ConfigError::DuplicateName { field, index }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Zero { field } => {
                write!(f, "`{field}` is zero. Give a number of at least 1.")
            }
            ConfigError::Empty { field } => {
                write!(f, "`{field}` is empty. Give at least one element.")
            }
            ConfigError::AboveCeiling { field, ceiling } => write!(
                f,
                "`{field}` is above {ceiling}, the largest value that gefe supports for it. \
                 Give a value of at most {ceiling}."
            ),
            ConfigError::OutOfRange { field } => write!(
                f,
                "`{field}` is outside the range that is allowed for it. The documentation of \
                 the function that refused it names the range."
            ),
            ConfigError::NotFinite { field } => write!(
                f,
                "`{field}` is NaN or infinite. Give a finite number, and look at where the \
                 value was computed: a division by zero gives one of them."
            ),
            ConfigError::Conflict { field, with } => write!(
                f,
                "`{field}` does not fit `{with}`. Change one of the two. The documentation of \
                 the function that refused them says how they have to fit."
            ),
            ConfigError::InvalidName { field } => write!(
                f,
                "`{field}` is empty, too long, or holds a character that a name may not hold. \
                 The documentation of the function that refused it says what a name is."
            ),
            ConfigError::DuplicateName { field, index } => write!(
                f,
                "The name of the element at index {index} of `{field}` occurred before in the \
                 list. Give each element a name of its own."
            ),
        }
    }
}

impl core::error::Error for ConfigError {}
