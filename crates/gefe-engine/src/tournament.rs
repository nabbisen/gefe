//! Tournament selection.

use core::num::NonZeroUsize;

use gefe_core::{ConfigError, Rank, RankingView, Rng, Select};

use crate::wide;

#[cfg(test)]
mod tests;

/// The largest size of a tournament.
///
/// A search whose tournament is of this size, and every other setting small,
/// was run through its first three generations on Linux, macOS and
/// Windows, and ended within the 30 minutes and 8 GiB of memory that gefe
/// allows such a run. The table of limits in the documentation of gefe
/// records the runs. The value holds alone.
pub const MAX_TOURNAMENT_SIZE: usize = 65_536;

/// Tournament selection: draws as many ranks as its size says, each with the
/// same chance and one after the other, and chooses the best of them.
///
/// A larger tournament favours the best individuals more strongly. A
/// tournament of one chooses any individual with the same chance. One rank
/// can be drawn more than once.
///
/// What is drawn: one call of [`RankingView::draw`] for each rank, in a
/// fixed order, and nothing else. So the number of draws of a selection is
/// its size, whatever the population is.
///
/// # Examples
///
/// ```
/// use gefe_engine::Tournament;
///
/// let tournament = Tournament::new(2)?;
/// assert_eq!(tournament.size(), 2);
/// # Ok::<(), gefe_core::ConfigError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Tournament {
    size: NonZeroUsize,
}

impl Tournament {
    /// A tournament of `size` ranks.
    ///
    /// # Errors
    ///
    /// - [`ConfigError::Zero`] with the field `size` for a size of zero.
    /// - [`ConfigError::AboveCeiling`] with the field `size` for a size
    ///   above [`MAX_TOURNAMENT_SIZE`].
    pub fn new(size: usize) -> Result<Tournament, ConfigError> {
        let Some(checked) = NonZeroUsize::new(size) else {
            return Err(ConfigError::zero("size"));
        };
        if size > MAX_TOURNAMENT_SIZE {
            return Err(ConfigError::above_ceiling(
                "size",
                wide(MAX_TOURNAMENT_SIZE),
            ));
        }
        Ok(Tournament { size: checked })
    }

    /// The number of ranks that it draws.
    #[must_use]
    pub fn size(&self) -> usize {
        self.size.get()
    }
}

impl Select for Tournament {
    fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v> {
        let mut best = view.draw(rng);
        for _ in 1..self.size.get() {
            best = Rank::better_of(best, view.draw(rng));
        }
        best
    }
}
