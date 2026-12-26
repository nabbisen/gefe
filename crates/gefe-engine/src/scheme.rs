//! The settings of an engine, and how a scheme forms the next population.

use alloc::vec::Vec;
use core::num::NonZeroUsize;

use gefe_core::{ConfigError, Individual, Objectives, Ranking, Ties};

use crate::wide;

#[cfg(test)]
mod tests;

/// The largest population that an engine accepts.
///
/// A search with its population at this value, and every other setting
/// small, was run through its first three generations on Linux, macOS and
/// Windows, and ended within the 30 minutes and 8 GiB of memory that gefe
/// allows such a run. The table of limits in the documentation of gefe
/// records the runs. The value holds alone. A population at this ceiling whose
/// genotypes are also at the ceiling of their length passes every check, and
/// needs more memory than a machine has: what two sizes need together is not
/// bounded. The engine itself holds one such product: for each child of a
/// batch the identifiers of its parents, and a variation can ask for as many
/// parents as the population has individuals.
pub const MAX_POPULATION: usize = 1_048_576;

/// The largest number of offspring in one generation that an engine accepts.
///
/// A search with this many offspring in each generation under
/// [`Scheme::Plus`], and every other setting small, was run through its first
/// three generations on Linux, macOS and Windows, and ended within the 30
/// minutes and 8 GiB of memory that gefe allows such a run. The table of
/// limits in the documentation of gefe records the runs. The value holds
/// alone, as [`MAX_POPULATION`] does.
///
/// It is never below `MAX_POPULATION`: the offspring of
/// [`Scheme::Generational`] are at most the population, and are held to this
/// ceiling by that.
pub const MAX_OFFSPRING: usize = 1_048_576;

// The offspring of `Generational` are not compared with their ceiling,
// because of this.
const _: () = assert!(MAX_OFFSPRING >= MAX_POPULATION);

/// How an engine forms the next population from the current one and the
/// offspring of a generation.
///
/// | Scheme | Offspring in each generation | Next population |
/// |---|---|---|
/// | `Generational { elites }` | `population - elites` | The first `elites` individuals of the current population, and all offspring |
/// | `Plus { offspring }` | `offspring` | The first `population` of the current population and the offspring, ranked together |
/// | `Comma { offspring }` | `offspring` | The first `population` of the offspring, ranked alone |
///
/// Generation 0 is the same under each: `population` individuals are made by
/// the initializer, and they are the population.
///
/// A later version of gefe can add a scheme, so code that reads one has an
/// arm for the schemes that it does not know.
///
/// # Which scheme keeps the best
///
/// Under `Plus`, and under `Generational` with at least one elite, the best
/// individual stays in the population until a better one comes. Under
/// `Comma`, and under `Generational` without an elite, the whole population
/// is replaced, and its best can be worse than that of the generation
/// before. The champion of the engine is kept apart, and is never lost
/// under any scheme.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Scheme {
    /// The offspring replace the population, but for its best `elites`.
    Generational {
        /// How many of the best individuals stay. Below the size of the
        /// population. With 0, none stays.
        elites: usize,
    },
    /// The population and the offspring compete, and the best stay.
    Plus {
        /// The number of offspring in each generation. At least one, and at
        /// most [`MAX_OFFSPRING`].
        offspring: usize,
    },
    /// The offspring compete among themselves, and the best of them are the
    /// next population.
    Comma {
        /// The number of offspring in each generation. At least the size of
        /// the population, and at most [`MAX_OFFSPRING`].
        offspring: usize,
    },
}

/// The settings of an engine.
///
/// Plain data: nothing is checked here. The engine checks the settings when
/// it is built, together with the number of parents that its variation
/// needs, and refuses with an error that names the field.
///
/// A later version of gefe can add a setting. So a configuration is built
/// with [`Config::new`], and its fields can be read and changed afterwards.
///
/// # Examples
///
/// ```
/// use gefe_core::Ties;
/// use gefe_engine::{Config, Scheme};
///
/// let config = Config::new(100, Scheme::Generational { elites: 1 }, Ties::Older);
/// assert_eq!(config.population, 100);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Config {
    /// The number of individuals of the population. At least one, and at
    /// most [`MAX_POPULATION`].
    pub population: usize,
    /// How the next population is formed.
    pub scheme: Scheme,
    /// Which of two individuals of equal fitness ranks first.
    pub ties: Ties,
}

impl Config {
    /// The settings of an engine. They are checked when the engine is built.
    #[must_use]
    pub fn new(population: usize, scheme: Scheme, ties: Ties) -> Config {
        Config {
            population,
            scheme,
            ties,
        }
    }

    /// The sizes of an engine with these settings, whose variation needs
    /// `parents` parents for a child.
    ///
    /// The errors, in this order: of the population, of the scheme, of the
    /// parents.
    pub(crate) fn sizes(&self, parents: usize) -> Result<Sizes, ConfigError> {
        let Some(population) = NonZeroUsize::new(self.population) else {
            return Err(ConfigError::zero("population"));
        };
        if self.population > MAX_POPULATION {
            return Err(ConfigError::above_ceiling(
                "population",
                wide(MAX_POPULATION),
            ));
        }
        let offspring = match self.scheme {
            Scheme::Generational { elites } => {
                // Nothing where the elites are more than the population, and
                // zero where they are as many: no offspring in either case.
                let others = self.population.checked_sub(elites);
                let Some(offspring) = others.and_then(NonZeroUsize::new) else {
                    return Err(ConfigError::conflict("elites", "population"));
                };
                offspring
            }
            Scheme::Plus { offspring } => within_the_ceiling(offspring)?,
            Scheme::Comma { offspring } => {
                let checked = within_the_ceiling(offspring)?;
                if offspring < self.population {
                    return Err(ConfigError::conflict("offspring", "population"));
                }
                checked
            }
        };
        let Some(parents) = NonZeroUsize::new(parents) else {
            return Err(ConfigError::zero("parents"));
        };
        if parents > population {
            return Err(ConfigError::conflict("parents", "population"));
        }
        Ok(Sizes {
            population,
            offspring,
            parents,
        })
    }
}

/// A number of offspring that is not zero and not above its ceiling.
fn within_the_ceiling(offspring: usize) -> Result<NonZeroUsize, ConfigError> {
    let Some(checked) = NonZeroUsize::new(offspring) else {
        return Err(ConfigError::zero("offspring"));
    };
    if offspring > MAX_OFFSPRING {
        return Err(ConfigError::above_ceiling("offspring", wide(MAX_OFFSPRING)));
    }
    Ok(checked)
}

/// The sizes of an engine whose settings were checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Sizes {
    /// The individuals of the population, and the candidates of the batch
    /// of generation 0.
    pub(crate) population: NonZeroUsize,
    /// The candidates of the batch of every later generation.
    pub(crate) offspring: NonZeroUsize,
    /// The parents that the variation needs for one child.
    pub(crate) parents: NonZeroUsize,
}

impl Scheme {
    /// The next population, and the individuals that leave.
    ///
    /// `current` is the current population, in the order of its ranks, and
    /// `born` are the individuals of the batch. In generation 0 there is no
    /// current population, and the batch has `population` individuals: then
    /// every scheme gives the batch, ranked.
    pub(crate) fn form<G>(
        &self,
        population: NonZeroUsize,
        objectives: &Objectives,
        ties: Ties,
        current: Vec<Individual<G>>,
        born: Vec<Individual<G>>,
    ) -> (Ranking<G>, Vec<Individual<G>>) {
        match self {
            Scheme::Generational { elites } => {
                let (mut staying, leaving) = first(current, *elites);
                staying.extend(born);
                (Ranking::sort(objectives, ties, staying), leaving)
            }
            Scheme::Plus { .. } => {
                let mut all = current;
                all.extend(born);
                let ranked = Ranking::sort(objectives, ties, all).into_vec();
                let (staying, leaving) = first(ranked, population.get());
                (Ranking::sort(objectives, ties, staying), leaving)
            }
            Scheme::Comma { .. } => {
                let ranked = Ranking::sort(objectives, ties, born).into_vec();
                let (staying, others) = first(ranked, population.get());
                let mut leaving = current;
                leaving.extend(others);
                (Ranking::sort(objectives, ties, staying), leaving)
            }
        }
    }
}

/// The first `count` of `all`, or all of them where they are fewer, and the
/// others.
fn first<T>(mut all: Vec<T>, count: usize) -> (Vec<T>, Vec<T>) {
    let others = all.split_off(count.min(all.len()));
    (all, others)
}
