//! Real vectors: their search space, the initializer and the mutations.
//!
//! What each part draws, and in which order, is part of the reproducibility
//! promise: a change to it changes the results of a search.

use alloc::vec;
use alloc::vec::Vec;
use core::num::NonZeroUsize;

use gefe_core::{Init, Mutate, Probability, Rng};

use crate::{SpaceError, checked_length};

#[cfg(test)]
mod tests;

/// The search space of real vectors: a length, and for each position a lower
/// and an upper bound.
///
/// A space says once what the genotypes of a problem look like. It makes the
/// parts that have to agree on it, and each of them names it. A genotype
/// belongs to it where it has its length and every value lies within the
/// bounds of its position, the bounds included. So NaN and the infinities
/// belong to no space.
///
/// A space holds a pair of bounds for each position, and each part that is
/// made from it holds a copy of them.
///
/// A bound of negative zero is stored as positive zero. Two spaces are equal
/// where they have the same length and the same bounds, however they were
/// made.
///
/// # Examples
///
/// ```
/// use gefe_core::{Init, Purpose, RootKey, Seed};
/// use gefe_ga::RealSpace;
///
/// let space = RealSpace::new(10, -5.0, 5.0)?;
/// let mut rng = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller).stream();
/// let genotype = space.initializer().init(&mut rng);
/// assert!(space.contains(&genotype));
/// # Ok::<(), gefe_ga::SpaceError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct RealSpace {
    length: NonZeroUsize,
    /// `length` pairs of finite bounds, the lower one not above the upper
    /// one, with a finite difference, and no negative zero.
    bounds: Vec<(f64, f64)>,
}

impl RealSpace {
    /// The space of real vectors of `length` values, each from `lower` to
    /// `upper`.
    ///
    /// # Errors
    ///
    /// The first of these that applies, in this order. The position of each
    /// error is `None`, because the two bounds hold for every position.
    ///
    /// | Refused | Error | What to do |
    /// |---|---|---|
    /// | A length of zero | [`SpaceError::Zero`], with the field `length` | Give at least one value |
    /// | A length above [`MAX_GENOTYPE_LENGTH`](crate::MAX_GENOTYPE_LENGTH) | [`SpaceError::AboveCeiling`], with the field `length` and the ceiling | Describe the candidate in fewer values |
    /// | A `lower` that is NaN or infinite | [`SpaceError::NotFinite`], with the field `lower` | Give a finite number |
    /// | An `upper` that is NaN or infinite | [`SpaceError::NotFinite`], with the field `upper` | Give a finite number |
    /// | A `lower` above `upper` | [`SpaceError::Conflict`], with the field `lower` and `upper` | Exchange the two, or correct one |
    /// | A difference `upper - lower` that is not a finite number | [`SpaceError::TooWide`] | Give bounds that are closer together |
    pub fn new(length: usize, lower: f64, upper: f64) -> Result<RealSpace, SpaceError> {
        let length = checked_length(length)?;
        let pair = checked_bounds(lower, upper, None)?;
        Ok(RealSpace {
            length,
            bounds: vec![pair; length.get()],
        })
    }

    /// The space of real vectors with bounds of their own for each position:
    /// `bounds` holds a pair of the lower and the upper one for each, and its
    /// length is that of the genotypes.
    ///
    /// # Errors
    ///
    /// The errors name the fields as [`new`](RealSpace::new) does: `length`
    /// for the number of pairs, and `lower` and `upper` for the two members
    /// of a pair. The position is the place of the pair in `bounds`, counted
    /// from 0.
    ///
    /// The number of pairs is checked first, and then the pairs in the order
    /// of the list, each in the order of this table.
    ///
    /// | Refused | Error | What to do |
    /// |---|---|---|
    /// | A list without a pair | [`SpaceError::Zero`], with the field `length` | Give at least one pair |
    /// | More pairs than [`MAX_GENOTYPE_LENGTH`](crate::MAX_GENOTYPE_LENGTH) | [`SpaceError::AboveCeiling`], with the field `length` and the ceiling | Describe the candidate in fewer values |
    /// | A lower bound that is NaN or infinite | [`SpaceError::NotFinite`], with the field `lower` and the position | Give a finite number |
    /// | An upper bound that is NaN or infinite | [`SpaceError::NotFinite`], with the field `upper` and the position | Give a finite number |
    /// | A lower bound above the upper one | [`SpaceError::Conflict`], with the field `lower`, `upper` and the position | Exchange the two, or correct one |
    /// | A difference of the bounds that is not a finite number | [`SpaceError::TooWide`], with the position | Give bounds that are closer together |
    ///
    /// # Examples
    ///
    /// ```
    /// use gefe_ga::{RealSpace, SpaceError};
    ///
    /// // A rate from 0 to 1, and a size from 16 to 4096.
    /// let space = RealSpace::with_bounds(vec![(0.0, 1.0), (16.0, 4096.0)])?;
    /// assert_eq!(space.len().get(), 2);
    /// assert_eq!(space.bounds(1), Some((16.0, 4096.0)));
    ///
    /// let swapped = RealSpace::with_bounds(vec![(0.0, 1.0), (4096.0, 16.0)]);
    /// assert!(matches!(
    ///     swapped,
    ///     Err(SpaceError::Conflict { field: "lower", with: "upper", position: Some(1), .. })
    /// ));
    /// # Ok::<(), SpaceError>(())
    /// ```
    pub fn with_bounds(mut bounds: Vec<(f64, f64)>) -> Result<RealSpace, SpaceError> {
        let length = checked_length(bounds.len())?;
        for (position, pair) in bounds.iter_mut().enumerate() {
            *pair = checked_bounds(pair.0, pair.1, Some(position))?;
        }
        Ok(RealSpace { length, bounds })
    }

    /// The number of values of a genotype.
    #[must_use]
    pub fn len(&self) -> NonZeroUsize {
        self.length
    }

    /// The lower and the upper bound of a position, counted from 0, or `None`
    /// where the space has no such position.
    #[must_use]
    pub fn bounds(&self, position: usize) -> Option<(f64, f64)> {
        self.bounds.get(position).copied()
    }

    /// Whether `genotype` belongs to the space: whether it has its length,
    /// and every value lies within the bounds of its position, the bounds
    /// included.
    #[must_use]
    pub fn contains(&self, genotype: &[f64]) -> bool {
        genotype.len() == self.length.get()
            && genotype
                .iter()
                .zip(&self.bounds)
                .all(|(value, &(lower, upper))| (lower..=upper).contains(value))
    }

    /// The initializer of this space.
    #[must_use]
    pub fn initializer(&self) -> RealInit {
        RealInit {
            space: self.clone(),
        }
    }

    /// The Gaussian mutation of this space, which adds to each value, with
    /// the chance `per_position`, a normal number with the standard deviation
    /// `sigma`, and keeps the sum within the bounds.
    ///
    /// The chance is for each position of a genotype, and not for the
    /// genotype: with a chance of 0.1 and 50 values, 5 positions are chosen
    /// on average.
    ///
    /// `sigma` is absolute: it is in the unit of the values, and the same for
    /// every position, also where the bounds differ.
    ///
    /// # Errors
    ///
    /// The first of these that applies, in this order:
    ///
    /// | Refused | Error | What to do |
    /// |---|---|---|
    /// | A `sigma` that is NaN or infinite | [`SpaceError::NotFinite`], with the field `sigma` | Give a finite number |
    /// | A `sigma` that is not above 0, also negative zero | [`SpaceError::OutOfRange`], with the field `sigma` | Give a positive number. To change nothing, give `per_position` as zero |
    pub fn gaussian(
        &self,
        per_position: Probability,
        sigma: f64,
    ) -> Result<RealGaussian, SpaceError> {
        if !sigma.is_finite() {
            return Err(SpaceError::NotFinite {
                field: "sigma",
                position: None,
            });
        }
        if sigma <= 0.0 {
            return Err(SpaceError::OutOfRange { field: "sigma" });
        }
        Ok(RealGaussian {
            space: self.clone(),
            per_position,
            sigma,
        })
    }

    /// The reset of this space, which draws each value anew, with the chance
    /// `per_position`, from the bounds of its position.
    ///
    /// The chance is for each position of a genotype, and not for the
    /// genotype.
    #[must_use]
    pub fn reset(&self, per_position: Probability) -> RealReset {
        RealReset {
            space: self.clone(),
            per_position,
        }
    }
}

/// The pair as a space stores it, where it is one that a space accepts.
fn checked_bounds(
    lower: f64,
    upper: f64,
    position: Option<usize>,
) -> Result<(f64, f64), SpaceError> {
    if !lower.is_finite() {
        return Err(SpaceError::NotFinite {
            field: "lower",
            position,
        });
    }
    if !upper.is_finite() {
        return Err(SpaceError::NotFinite {
            field: "upper",
            position,
        });
    }
    if lower > upper {
        return Err(SpaceError::Conflict {
            field: "lower",
            with: "upper",
            position,
        });
    }
    // Two finite bounds in this order have a difference that is not negative,
    // and can be too large for a float.
    if !(upper - lower).is_finite() {
        return Err(SpaceError::TooWide { position });
    }
    Ok((without_negative_zero(lower), without_negative_zero(upper)))
}

/// Positive zero for a zero of either sign, and every other value as it is.
fn without_negative_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

/// The value, brought into the bounds: the lower one for a value below it and
/// for a NaN, and the upper one for a value above it.
fn within(value: f64, lower: f64, upper: f64) -> f64 {
    if value >= lower {
        if value > upper { upper } else { value }
    } else {
        lower
    }
}

/// A number from the lower to the upper bound, by one draw.
///
/// The sum goes through [`within`], although it does not leave the bounds of a
/// space while floats are rounded to the nearest, which is how Rust programs
/// run. The guard is there because that rests on the rounding, and code
/// outside Rust can change the rounding of a thread.
fn draw(rng: &mut Rng, lower: f64, upper: f64) -> f64 {
    within(lower + rng.unit() * (upper - lower), lower, upper)
}

/// Draws a new real vector of a [`RealSpace`], each value uniformly from the
/// bounds of its position.
///
/// It is made by [`RealSpace::initializer`].
///
/// # What is drawn
///
/// For each position in order, one [number from 0 to 1](Rng::unit), `u`. The
/// value is `lower + u * (upper - lower)`, and is kept within the bounds.
#[derive(Debug, Clone)]
pub struct RealInit {
    space: RealSpace,
}

impl RealInit {
    /// The space that the initializer was made from.
    #[must_use]
    pub fn space(&self) -> &RealSpace {
        &self.space
    }
}

impl Init<Vec<f64>> for RealInit {
    fn init(&self, rng: &mut Rng) -> Vec<f64> {
        self.space
            .bounds
            .iter()
            .map(|&(lower, upper)| draw(rng, lower, upper))
            .collect()
    }
}

/// Gaussian mutation: adds to a value a normal number, and keeps the sum
/// within the bounds of its position.
///
/// It is made by [`RealSpace::gaussian`].
///
/// A sum beyond a bound becomes that bound, so values gather on the bounds. A
/// position that is chosen lies within its bounds afterwards, whatever it held
/// before: a NaN becomes a number. A position that is not chosen keeps its
/// value.
///
/// # What is drawn
///
/// For each position in order, one [chance](Rng::chance) of `per_position`.
/// Where it is yes, one [normal number](Rng::normal), `z`, follows, and the
/// value `v` becomes `v + sigma * z`, kept within the bounds. Where it is no,
/// nothing further is drawn. The chance is drawn for every position, also
/// with a chance of 0 or of 1.
///
/// # A genotype of another length
///
/// A genotype whose length is not that of the space is left unchanged, and
/// nothing is drawn. An operator has no error that it could return. This
/// happens only where the parts of one search come from two spaces: the
/// builders of the library, which come with a later version, refuse such
/// parts.
///
/// # Examples
///
/// ```
/// use gefe_core::{Mutate, Probability, Purpose, RootKey, Seed};
/// use gefe_ga::RealSpace;
///
/// let space = RealSpace::new(3, -1.0, 1.0)?;
/// let gaussian = space.gaussian(Probability::ONE, 0.1)?;
/// let mut rng = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller).stream();
/// let mut genotype = vec![0.0, 1.0, 50.0];
/// gaussian.mutate(&mut genotype, &mut rng);
/// assert!(space.contains(&genotype));
/// # Ok::<(), gefe_ga::SpaceError>(())
/// ```
#[derive(Debug, Clone)]
pub struct RealGaussian {
    space: RealSpace,
    per_position: Probability,
    sigma: f64,
}

impl RealGaussian {
    /// The space that the mutation was made from.
    #[must_use]
    pub fn space(&self) -> &RealSpace {
        &self.space
    }
}

impl Mutate<Vec<f64>> for RealGaussian {
    fn mutate(&self, genotype: &mut Vec<f64>, rng: &mut Rng) {
        if genotype.len() != self.space.length.get() {
            return;
        }
        for (value, &(lower, upper)) in genotype.iter_mut().zip(&self.space.bounds) {
            if rng.chance(self.per_position) {
                *value = within(*value + self.sigma * rng.normal(), lower, upper);
            }
        }
    }
}

/// Reset: draws a value anew from the bounds of its position.
///
/// It is made by [`RealSpace::reset`].
///
/// A position that is chosen lies within its bounds afterwards, whatever it
/// held before. A position that is not chosen keeps its value.
///
/// # What is drawn
///
/// For each position in order, one [chance](Rng::chance) of `per_position`.
/// Where it is yes, one [number from 0 to 1](Rng::unit), `u`, follows, and
/// the value becomes `lower + u * (upper - lower)`, kept within the bounds.
/// Where it is no, nothing further is drawn. The chance is drawn for every
/// position, also with a chance of 0 or of 1.
///
/// # A genotype of another length
///
/// A genotype whose length is not that of the space is left unchanged, and
/// nothing is drawn. An operator has no error that it could return. This
/// happens only where the parts of one search come from two spaces: the
/// builders of the library, which come with a later version, refuse such
/// parts.
///
/// # Examples
///
/// ```
/// use gefe_core::{Mutate, Probability, Purpose, RootKey, Seed};
/// use gefe_ga::RealSpace;
///
/// let space = RealSpace::new(3, 2.0, 4.0)?;
/// let reset = space.reset(Probability::ONE);
/// let mut rng = RootKey::from_seed(Seed(1)).for_purpose(Purpose::Caller).stream();
/// let mut genotype = vec![0.0, f64::NAN, 3.0];
/// reset.mutate(&mut genotype, &mut rng);
/// assert!(space.contains(&genotype));
/// # Ok::<(), gefe_ga::SpaceError>(())
/// ```
#[derive(Debug, Clone)]
pub struct RealReset {
    space: RealSpace,
    per_position: Probability,
}

impl RealReset {
    /// The space that the mutation was made from.
    #[must_use]
    pub fn space(&self) -> &RealSpace {
        &self.space
    }
}

impl Mutate<Vec<f64>> for RealReset {
    fn mutate(&self, genotype: &mut Vec<f64>, rng: &mut Rng) {
        if genotype.len() != self.space.length.get() {
            return;
        }
        for (value, &(lower, upper)) in genotype.iter_mut().zip(&self.space.bounds) {
            if rng.chance(self.per_position) {
                *value = draw(rng, lower, upper);
            }
        }
    }
}
