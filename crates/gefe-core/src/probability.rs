//! The type of a chance.

use crate::ConfigError;

#[cfg(test)]
mod tests;

/// A chance: a finite number from 0 to 1, checked once, where it is made.
///
/// A chance is a type of its own for two reasons.
///
/// - **It cannot be swapped with another number.** A function that takes a
///   rate and a strength takes two types, and the compiler tells them apart.
/// - **A NaN is refused where it is made.** The result of a division by zero
///   does not reach [`Rng::chance`](crate::Rng::chance), where a comparison
///   with it would be false every time, and would quietly come to mean
///   "never".
///
/// # Examples
///
/// ```
/// use gefe_core::Probability;
///
/// let rate = Probability::new(0.25)?;
/// assert_eq!(rate.get(), 0.25);
/// assert!(Probability::new(1.5).is_err());
/// assert!(Probability::new(f64::NAN).is_err());
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Probability(f64);

impl Probability {
    /// Never.
    pub const ZERO: Probability = Probability(0.0);

    /// One time in two.
    pub const HALF: Probability = Probability(0.5);

    /// Always.
    pub const ONE: Probability = Probability(1.0);

    /// The chance `value`.
    ///
    /// 0 and 1 are accepted: never, and always.
    ///
    /// # Errors
    ///
    /// | Refused | Error | What to do |
    /// |---|---|---|
    /// | A NaN or an infinity | [`ConfigError::NotFinite`], with the field `value` | Look at where the number was computed: a division by zero gives one of them |
    /// | A number below 0 or above 1 | [`ConfigError::OutOfRange`], with the field `value` | Give a chance as a fraction: 0.25 for one time in four, and not 25 |
    pub fn new(value: f64) -> Result<Probability, ConfigError> {
        if !value.is_finite() {
            return Err(ConfigError::not_finite("value"));
        }
        if !(0.0..=1.0).contains(&value) {
            return Err(ConfigError::out_of_range("value"));
        }
        // A zero with a sign is the zero without one: `get` never returns `-0.0`.
        Ok(Probability(if value > 0.0 { value } else { 0.0 }))
    }

    /// The chance as a number: finite, and from 0 to 1.
    #[must_use]
    pub fn get(self) -> f64 {
        self.0
    }
}
