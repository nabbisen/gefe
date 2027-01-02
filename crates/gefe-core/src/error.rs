//! The error of a setting, and the error of the protocol.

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
/// # Printed with `Debug`
///
/// `Debug` shows the variant with its type, a colon, and the message:
///
/// ```
/// use gefe_core::ConfigError;
///
/// let error = ConfigError::zero("population");
/// assert_eq!(format!("{error:?}"), format!("ConfigError::Zero: {error}"));
/// ```
///
/// A `main` that returns its error prints it with `Debug`, and so do `unwrap`
/// and `expect`: whoever reads that line needs the message, which says what to
/// do. What the error holds is read by matching.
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
#[derive(Clone, PartialEq, Eq)]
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

/// The variant with its type, as a `match` names it, a colon, and the message.
impl fmt::Debug for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let variant = match self {
            ConfigError::Zero { .. } => "ConfigError::Zero",
            ConfigError::Empty { .. } => "ConfigError::Empty",
            ConfigError::AboveCeiling { .. } => "ConfigError::AboveCeiling",
            ConfigError::OutOfRange { .. } => "ConfigError::OutOfRange",
            ConfigError::NotFinite { .. } => "ConfigError::NotFinite",
            ConfigError::Conflict { .. } => "ConfigError::Conflict",
            ConfigError::InvalidName { .. } => "ConfigError::InvalidName",
            ConfigError::DuplicateName { .. } => "ConfigError::DuplicateName",
        };
        write!(f, "{variant}: {self}")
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

/// A call that breaks the protocol between a search and the code that drives
/// it, or a search that found itself broken.
///
/// A search is driven in turns: it is asked for a batch of candidates, and
/// told their evaluations. This error is returned where a turn does not fit:
/// by `tell`, by `step`, and by the functions that build a report.
///
/// It is no fault of a candidate. A candidate that cannot be evaluated has a
/// [`Fault`](crate::Fault), and the search goes on. This error says that the
/// calling code, the evaluator or the search itself has a defect.
///
/// # Reading an error
///
/// A later version of gefe can add a variant, and a field to a variant. Code
/// that reads an error therefore matches a variant with `..`, also one
/// without a field, and has an arm for the variants that it does not know:
///
/// ```
/// use gefe_core::ProtocolError;
///
/// fn is_a_defect_of_the_search(error: &ProtocolError) -> bool {
///     match error {
///         ProtocolError::BrokenInvariant { .. } => true,
///         ProtocolError::NothingAsked { .. } | ProtocolError::BatchSize { .. } => false,
///         ProtocolError::FitnessWidth { .. } | ProtocolError::ObjectiveCount { .. } => false,
///         ProtocolError::ObjectiveMismatch { .. } | ProtocolError::NoFurtherGeneration { .. } => false,
///         _ => false,
///     }
/// }
/// assert!(is_a_defect_of_the_search(&ProtocolError::broken_invariant("counts add up")));
/// ```
///
/// Without that last arm, this does not compile:
///
/// ```compile_fail
/// use gefe_core::ProtocolError;
///
/// fn is_a_defect_of_the_search(error: &ProtocolError) -> bool {
///     match error {
///         ProtocolError::BrokenInvariant { .. } => true,
///         ProtocolError::NothingAsked { .. } | ProtocolError::BatchSize { .. } => false,
///         ProtocolError::FitnessWidth { .. } | ProtocolError::ObjectiveCount { .. } => false,
///         ProtocolError::ObjectiveMismatch { .. } | ProtocolError::NoFurtherGeneration { .. } => false,
///     }
/// }
/// assert!(is_a_defect_of_the_search(&ProtocolError::broken_invariant("counts add up")));
/// ```
///
/// # Printed with `Debug`
///
/// `Debug` shows the variant with its type, a colon, and the message:
///
/// ```
/// use gefe_core::ProtocolError;
///
/// let error = ProtocolError::batch_size(100, 99);
/// assert_eq!(format!("{error:?}"), format!("ProtocolError::BatchSize: {error}"));
/// ```
///
/// A `main` that returns its error prints it with `Debug`, and so do `unwrap`
/// and `expect`: whoever reads that line needs the message, which says what to
/// do. What the error holds is read by matching.
///
/// # Making an error
///
/// Each variant has a function that makes it, named like the variant in lower
/// case with underscores, with the fields in their order. A search of a
/// caller's own calls these functions: another crate cannot write a variant
/// in the variant's own syntax, because a field may be added.
///
/// ```
/// use gefe_core::ProtocolError;
///
/// let error = ProtocolError::batch_size(100, 99);
/// assert!(matches!(error, ProtocolError::BatchSize { expected: 100, got: 99, .. }));
/// ```
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProtocolError {
    /// `tell` was called, and no batch had been asked for.
    #[non_exhaustive]
    NothingAsked,
    /// The number of evaluations is not the size of the batch.
    #[non_exhaustive]
    BatchSize {
        /// The number of candidates in the batch.
        expected: u64,
        /// The number of evaluations that were given.
        got: u64,
    },
    /// The evaluation at `index` has another number of values than there are
    /// objectives.
    #[non_exhaustive]
    FitnessWidth {
        /// The position of the evaluation in the batch, counted from 0.
        index: u64,
        /// The number of objectives.
        expected: u64,
        /// The number of values of the fitness.
        got: u64,
    },
    /// The evaluator has another number of objectives than the search.
    #[non_exhaustive]
    ObjectiveCount {
        /// The number of objectives of the search.
        search: u64,
        /// The number of objectives that the evaluator states.
        evaluator: u64,
    },
    /// The objective at `index` has another name or another direction in the
    /// evaluator than in the search.
    #[non_exhaustive]
    ObjectiveMismatch {
        /// The position of the objective, counted from 0.
        index: u64,
    },
    /// The last generation of the search is completed: the one with the
    /// largest number, or the last that the search planned. The search has
    /// no further one.
    #[non_exhaustive]
    NoFurtherGeneration,
    /// Something that has to hold inside the search did not. This is a
    /// defect of the search, and not of the call.
    #[non_exhaustive]
    BrokenInvariant {
        /// The check that failed, as a sentence that says what has to hold.
        check: &'static str,
    },
}

impl ProtocolError {
    /// `tell` was called, and no batch had been asked for.
    ///
    /// ```
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::nothing_asked();
    /// assert!(matches!(error, ProtocolError::NothingAsked { .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::NothingAsked;
    /// assert!(matches!(error, ProtocolError::NothingAsked { .. }));
    /// ```
    #[must_use]
    pub fn nothing_asked() -> ProtocolError {
        ProtocolError::NothingAsked
    }

    /// A batch of `expected` candidates was told `got` evaluations.
    ///
    /// ```
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::batch_size(100, 99);
    /// assert!(matches!(error, ProtocolError::BatchSize { expected: 100, got: 99, .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::BatchSize { expected: 100, got: 99 };
    /// assert!(matches!(error, ProtocolError::BatchSize { expected: 100, got: 99, .. }));
    /// ```
    #[must_use]
    pub fn batch_size(expected: u64, got: u64) -> ProtocolError {
        ProtocolError::BatchSize { expected, got }
    }

    /// The evaluation at `index` has `got` values, and there are `expected`
    /// objectives.
    ///
    /// ```
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::fitness_width(7, 1, 2);
    /// assert!(matches!(error, ProtocolError::FitnessWidth { index: 7, expected: 1, got: 2, .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::FitnessWidth { index: 7, expected: 1, got: 2 };
    /// assert!(matches!(error, ProtocolError::FitnessWidth { index: 7, expected: 1, got: 2, .. }));
    /// ```
    #[must_use]
    pub fn fitness_width(index: u64, expected: u64, got: u64) -> ProtocolError {
        ProtocolError::FitnessWidth {
            index,
            expected,
            got,
        }
    }

    /// The search has `search` objectives, and the evaluator states
    /// `evaluator`.
    ///
    /// ```
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::objective_count(1, 2);
    /// assert!(matches!(error, ProtocolError::ObjectiveCount { search: 1, evaluator: 2, .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::ObjectiveCount { search: 1, evaluator: 2 };
    /// assert!(matches!(error, ProtocolError::ObjectiveCount { search: 1, evaluator: 2, .. }));
    /// ```
    #[must_use]
    pub fn objective_count(search: u64, evaluator: u64) -> ProtocolError {
        ProtocolError::ObjectiveCount { search, evaluator }
    }

    /// The objective at `index` has another name or another direction in the
    /// evaluator than in the search.
    ///
    /// ```
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::objective_mismatch(1);
    /// assert!(matches!(error, ProtocolError::ObjectiveMismatch { index: 1, .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::ObjectiveMismatch { index: 1 };
    /// assert!(matches!(error, ProtocolError::ObjectiveMismatch { index: 1, .. }));
    /// ```
    #[must_use]
    pub fn objective_mismatch(index: u64) -> ProtocolError {
        ProtocolError::ObjectiveMismatch { index }
    }

    /// The last generation of the search is completed: the one with the
    /// largest number, or the last that the search planned. The search has
    /// no further one.
    ///
    /// ```
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::no_further_generation();
    /// assert!(matches!(error, ProtocolError::NoFurtherGeneration { .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::NoFurtherGeneration;
    /// assert!(matches!(error, ProtocolError::NoFurtherGeneration { .. }));
    /// ```
    #[must_use]
    pub fn no_further_generation() -> ProtocolError {
        ProtocolError::NoFurtherGeneration
    }

    /// The check `check` inside a search failed. `check` is a sentence that
    /// says what has to hold, in lower case and without a full stop, such as
    /// `the champion has a fitness`: the message puts it after "This has to
    /// hold inside a search, and did not:".
    ///
    /// ```
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::broken_invariant("counts add up");
    /// assert!(matches!(error, ProtocolError::BrokenInvariant { check: "counts add up", .. }));
    /// ```
    ///
    /// The variant written out does not compile in another crate:
    ///
    /// ```compile_fail
    /// use gefe_core::ProtocolError;
    ///
    /// let error = ProtocolError::BrokenInvariant { check: "counts add up" };
    /// assert!(matches!(error, ProtocolError::BrokenInvariant { check: "counts add up", .. }));
    /// ```
    #[must_use]
    pub fn broken_invariant(check: &'static str) -> ProtocolError {
        ProtocolError::BrokenInvariant { check }
    }
}

/// The variant with its type, as a `match` names it, a colon, and the message.
impl fmt::Debug for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let variant = match self {
            ProtocolError::NothingAsked => "ProtocolError::NothingAsked",
            ProtocolError::BatchSize { .. } => "ProtocolError::BatchSize",
            ProtocolError::FitnessWidth { .. } => "ProtocolError::FitnessWidth",
            ProtocolError::ObjectiveCount { .. } => "ProtocolError::ObjectiveCount",
            ProtocolError::ObjectiveMismatch { .. } => "ProtocolError::ObjectiveMismatch",
            ProtocolError::NoFurtherGeneration => "ProtocolError::NoFurtherGeneration",
            ProtocolError::BrokenInvariant { .. } => "ProtocolError::BrokenInvariant",
        };
        write!(f, "{variant}: {self}")
    }
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProtocolError::NothingAsked => write!(
                f,
                "`tell` was called, and no batch had been asked for. Call `ask` first, and \
                 give `tell` one evaluation for each candidate of that batch."
            ),
            ProtocolError::BatchSize { expected, got } => write!(
                f,
                "The size of the batch is {expected}, and the number of evaluations that were \
                 given is {got}. Give one evaluation for each candidate, in the order of the \
                 batch."
            ),
            ProtocolError::FitnessWidth {
                index,
                expected,
                got,
            } => write!(
                f,
                "In the evaluation at index {index} of the batch, the number of values is \
                 {got}, and the number of objectives of the search is {expected}. Return one \
                 value for each objective from the evaluator."
            ),
            ProtocolError::ObjectiveCount { search, evaluator } => write!(
                f,
                "The number of objectives is {search} in the search, and {evaluator} in the \
                 evaluator. Build the search from the objectives that the evaluator states."
            ),
            ProtocolError::ObjectiveMismatch { index } => write!(
                f,
                "The objective at index {index} has another name or another direction in the \
                 evaluator than in the search. Build the search from the objectives that the \
                 evaluator states."
            ),
            ProtocolError::NoFurtherGeneration => write!(
                f,
                "The last generation of the search is completed: the one with the largest \
                 number that gefe supports, or the last that the search planned. The search \
                 has no further one. End the run here."
            ),
            ProtocolError::BrokenInvariant { check } => write!(
                f,
                "This has to hold inside a search, and did not: {check}. This is a defect of \
                 the search, and not of the call. The search is broken from here on. End the \
                 run, and report the defect with this message."
            ),
        }
    }
}

impl core::error::Error for ProtocolError {}
