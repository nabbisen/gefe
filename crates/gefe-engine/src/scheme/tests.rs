use core::num::NonZeroUsize;
use std::vec::Vec;

use gefe_core::{
    ConfigError, Evaluation, Fault, Fitness, Id, Individual, Objective, Objectives, Ties,
};

use super::{Config, MAX_OFFSPRING, MAX_POPULATION, Scheme, Sizes};

const GENERATIONAL: Scheme = Scheme::Generational { elites: 1 };

fn sizes(population: usize, scheme: Scheme, parents: usize) -> Result<Sizes, ConfigError> {
    Config::new(population, scheme, Ties::Older).sizes(parents)
}

/// The sizes as plain numbers: the population, the offspring, the parents.
fn numbers(sizes: Result<Sizes, ConfigError>) -> Result<(usize, usize, usize), ConfigError> {
    sizes.map(|sizes| {
        (
            sizes.population.get(),
            sizes.offspring.get(),
            sizes.parents.get(),
        )
    })
}

// ---------------------------------------------------------------------------
// The settings

#[test]
fn a_configuration_holds_what_it_was_built_with_and_checks_nothing() {
    let config = Config::new(0, Scheme::Comma { offspring: 0 }, Ties::Newer);
    assert_eq!(config.population, 0);
    assert_eq!(config.scheme, Scheme::Comma { offspring: 0 });
    assert_eq!(config.ties, Ties::Newer);

    // Its fields can be changed, and it is plain data.
    let mut config = Config::new(10, GENERATIONAL, Ties::Older);
    config.population = 20;
    config.scheme = Scheme::Plus { offspring: 5 };
    assert_eq!(config.clone(), config);
    assert_eq!(
        config,
        Config::new(20, Scheme::Plus { offspring: 5 }, Ties::Older)
    );
    assert_ne!(
        config,
        Config::new(20, Scheme::Plus { offspring: 5 }, Ties::Newer)
    );
}

#[test]
fn the_ceilings_have_the_provisional_values_of_the_design() {
    assert_eq!(MAX_POPULATION, 1_048_576);
    assert_eq!(MAX_OFFSPRING, 1_048_576);
}

// ---------------------------------------------------------------------------
// The sizes of each scheme

// trace: ENG-02 GA-06
#[test]
fn the_offspring_of_each_scheme_are_those_of_the_table() {
    // Generational: the population without its elites.
    assert_eq!(
        numbers(sizes(10, Scheme::Generational { elites: 0 }, 2)),
        Ok((10, 10, 2))
    );
    assert_eq!(
        numbers(sizes(10, Scheme::Generational { elites: 1 }, 2)),
        Ok((10, 9, 2))
    );
    assert_eq!(
        numbers(sizes(10, Scheme::Generational { elites: 9 }, 1)),
        Ok((10, 1, 1))
    );
    assert_eq!(
        numbers(sizes(1, Scheme::Generational { elites: 0 }, 1)),
        Ok((1, 1, 1))
    );
    // Plus: as stated, also fewer and more than the population.
    assert_eq!(
        numbers(sizes(10, Scheme::Plus { offspring: 1 }, 2)),
        Ok((10, 1, 2))
    );
    assert_eq!(
        numbers(sizes(10, Scheme::Plus { offspring: 10 }, 2)),
        Ok((10, 10, 2))
    );
    assert_eq!(
        numbers(sizes(10, Scheme::Plus { offspring: 70 }, 10)),
        Ok((10, 70, 10))
    );
    // Comma: as stated, and at least the population.
    assert_eq!(
        numbers(sizes(10, Scheme::Comma { offspring: 10 }, 2)),
        Ok((10, 10, 2))
    );
    assert_eq!(
        numbers(sizes(10, Scheme::Comma { offspring: 70 }, 3)),
        Ok((10, 70, 3))
    );
    assert_eq!(
        numbers(sizes(1, Scheme::Comma { offspring: 1 }, 1)),
        Ok((1, 1, 1))
    );
}

// ---------------------------------------------------------------------------
// The table of refusals

// trace: ENG-15 LIM-population
#[test]
fn a_population_of_zero_is_refused_with_the_field() {
    for scheme in [
        Scheme::Generational { elites: 0 },
        Scheme::Plus { offspring: 5 },
        Scheme::Comma { offspring: 5 },
    ] {
        assert_eq!(sizes(0, scheme, 1), Err(ConfigError::zero("population")));
    }
}

// trace: ENG-15 LIM-population
#[test]
fn a_population_above_its_ceiling_is_refused_with_the_field_and_the_ceiling() {
    let refused = Err(ConfigError::above_ceiling("population", 1_048_576));
    assert_eq!(sizes(MAX_POPULATION + 1, GENERATIONAL, 1), refused);
    assert_eq!(sizes(usize::MAX, GENERATIONAL, 1), refused);
    assert_eq!(
        sizes(MAX_POPULATION + 1, Scheme::Plus { offspring: 1 }, 1),
        refused
    );
}

// trace: ENG-15
#[test]
fn elites_that_are_not_below_the_population_are_refused_with_both_fields() {
    let refused = Err(ConfigError::conflict("elites", "population"));
    assert_eq!(sizes(10, Scheme::Generational { elites: 10 }, 1), refused);
    assert_eq!(sizes(10, Scheme::Generational { elites: 11 }, 1), refused);
    assert_eq!(
        sizes(10, Scheme::Generational { elites: usize::MAX }, 1),
        refused
    );
    assert_eq!(sizes(1, Scheme::Generational { elites: 1 }, 1), refused);
    // One below is accepted.
    assert!(sizes(10, Scheme::Generational { elites: 9 }, 1).is_ok());
}

// trace: ENG-15 LIM-offspring
#[test]
fn offspring_of_zero_are_refused_with_the_field() {
    let refused = Err(ConfigError::zero("offspring"));
    assert_eq!(sizes(10, Scheme::Plus { offspring: 0 }, 1), refused);
    assert_eq!(sizes(10, Scheme::Comma { offspring: 0 }, 1), refused);
}

// trace: ENG-15 LIM-offspring
#[test]
fn offspring_above_their_ceiling_are_refused_with_the_field_and_the_ceiling() {
    let refused = Err(ConfigError::above_ceiling("offspring", 1_048_576));
    assert_eq!(
        sizes(
            10,
            Scheme::Plus {
                offspring: MAX_OFFSPRING + 1
            },
            1
        ),
        refused
    );
    assert_eq!(
        sizes(
            10,
            Scheme::Plus {
                offspring: usize::MAX
            },
            1
        ),
        refused
    );
    assert_eq!(
        sizes(
            10,
            Scheme::Comma {
                offspring: MAX_OFFSPRING + 1
            },
            1
        ),
        refused
    );
    assert_eq!(
        sizes(
            10,
            Scheme::Comma {
                offspring: usize::MAX
            },
            1
        ),
        refused
    );
}

// trace: ENG-15
#[test]
fn offspring_of_comma_below_the_population_are_refused_with_both_fields() {
    let refused = Err(ConfigError::conflict("offspring", "population"));
    assert_eq!(sizes(10, Scheme::Comma { offspring: 9 }, 1), refused);
    assert_eq!(sizes(10, Scheme::Comma { offspring: 1 }, 1), refused);
    // As many as the population are accepted, and `Plus` takes fewer.
    assert!(sizes(10, Scheme::Comma { offspring: 10 }, 1).is_ok());
    assert!(sizes(10, Scheme::Plus { offspring: 9 }, 1).is_ok());
}

// trace: ENG-15
#[test]
fn a_variation_that_asks_for_no_parent_is_refused_with_the_field() {
    for scheme in [
        GENERATIONAL,
        Scheme::Plus { offspring: 5 },
        Scheme::Comma { offspring: 10 },
    ] {
        assert_eq!(sizes(10, scheme, 0), Err(ConfigError::zero("parents")));
    }
}

// trace: ENG-15
#[test]
fn a_variation_that_asks_for_more_parents_than_the_population_is_refused_with_both_fields() {
    let refused = Err(ConfigError::conflict("parents", "population"));
    assert_eq!(sizes(10, GENERATIONAL, 11), refused);
    assert_eq!(sizes(10, GENERATIONAL, usize::MAX), refused);
    assert_eq!(sizes(1, Scheme::Plus { offspring: 5 }, 2), refused);
    // As many parents as the population are accepted.
    assert!(sizes(10, GENERATIONAL, 10).is_ok());
    assert!(sizes(1, Scheme::Plus { offspring: 5 }, 1).is_ok());
}

// trace: ENG-15
#[test]
fn where_several_settings_cannot_be_used_the_error_names_the_first_of_the_table() {
    // The population comes before the scheme, and the scheme before the
    // parents. Within the population and the offspring, zero comes before
    // the ceiling, and the ceiling before a conflict.
    assert_eq!(
        sizes(0, Scheme::Plus { offspring: 0 }, 0),
        Err(ConfigError::zero("population"))
    );
    assert_eq!(
        sizes(
            MAX_POPULATION + 1,
            Scheme::Generational { elites: usize::MAX },
            0
        ),
        Err(ConfigError::above_ceiling("population", 1_048_576))
    );
    assert_eq!(
        sizes(10, Scheme::Generational { elites: 10 }, 0),
        Err(ConfigError::conflict("elites", "population"))
    );
    assert_eq!(
        sizes(10, Scheme::Comma { offspring: 0 }, 0),
        Err(ConfigError::zero("offspring"))
    );
    assert_eq!(
        sizes(
            MAX_POPULATION,
            Scheme::Comma {
                offspring: MAX_OFFSPRING + 1
            },
            0
        ),
        Err(ConfigError::above_ceiling("offspring", 1_048_576))
    );
    assert_eq!(
        sizes(10, Scheme::Comma { offspring: 9 }, 0),
        Err(ConfigError::conflict("offspring", "population"))
    );
    assert_eq!(
        sizes(10, Scheme::Comma { offspring: 10 }, 0),
        Err(ConfigError::zero("parents"))
    );
}

// trace: LIM-population LIM-offspring
#[test]
fn each_size_is_accepted_at_its_ceiling() {
    // Nothing of these sizes is allocated: the sizes are numbers.
    assert_eq!(
        numbers(sizes(MAX_POPULATION, Scheme::Generational { elites: 0 }, 2)),
        Ok((MAX_POPULATION, MAX_POPULATION, 2))
    );
    assert_eq!(
        numbers(sizes(
            MAX_POPULATION,
            Scheme::Plus {
                offspring: MAX_OFFSPRING
            },
            MAX_POPULATION
        )),
        Ok((MAX_POPULATION, MAX_OFFSPRING, MAX_POPULATION))
    );
    assert_eq!(
        numbers(sizes(
            MAX_POPULATION,
            Scheme::Comma {
                offspring: MAX_OFFSPRING
            },
            1
        )),
        Ok((MAX_POPULATION, MAX_OFFSPRING, 1))
    );
    assert_eq!(
        numbers(sizes(
            1,
            Scheme::Plus {
                offspring: MAX_OFFSPRING
            },
            1
        )),
        Ok((1, MAX_OFFSPRING, 1))
    );
}

// ---------------------------------------------------------------------------
// The next population of each scheme, by examples

fn objectives() -> Objectives {
    Objectives::single(Objective::minimize("error").unwrap())
}

/// Individuals with the given identifiers and errors. An error that is not
/// a number stands for an individual without a fitness.
fn individuals(entries: &[(u64, f64)]) -> Vec<Individual<()>> {
    entries
        .iter()
        .map(|(id, error)| {
            let evaluation: Evaluation = if error.is_nan() {
                Err(Fault::Infeasible)
            } else {
                Fitness::new(&[*error])
            };
            Individual::new(Id::new(*id), 0, &[], (), evaluation)
        })
        .collect()
}

fn ids(individuals: &[Individual<()>]) -> Vec<u64> {
    individuals.iter().map(|one| one.id().get()).collect()
}

/// The identifiers of the next population, in its order, and of those that
/// leave, sorted.
fn formed(
    scheme: &Scheme,
    population: usize,
    current: &[(u64, f64)],
    born: &[(u64, f64)],
) -> (Vec<u64>, Vec<u64>) {
    let (next, leaving) = scheme.form(
        NonZeroUsize::new(population).unwrap(),
        &objectives(),
        Ties::Older,
        individuals(current),
        individuals(born),
    );
    let mut leaving = ids(&leaving);
    leaving.sort_unstable();
    (ids(next.as_slice()), leaving)
}

// trace: ENG-02 GA-06
#[test]
fn in_generation_0_every_scheme_ranks_the_batch() {
    let born = [(0, 3.0), (1, 1.0), (2, f64::NAN), (3, 2.0)];
    for scheme in [
        Scheme::Generational { elites: 2 },
        Scheme::Plus { offspring: 9 },
        Scheme::Comma { offspring: 9 },
    ] {
        assert_eq!(
            formed(&scheme, 4, &[], &born),
            ([1, 3, 0, 2].to_vec(), Vec::new())
        );
    }
}

// trace: ENG-02 GA-06 ENG-09
#[test]
fn generational_keeps_its_first_elites_and_all_offspring() {
    // The current population, in its order, and three offspring.
    let current = [(0, 1.0), (1, 2.0), (2, 4.0), (3, 5.0)];
    let born = [(4, 3.0), (5, 0.5), (6, 9.0)];
    let scheme = Scheme::Generational { elites: 1 };
    assert_eq!(
        formed(&scheme, 4, &current, &born),
        ([5, 0, 4, 6].to_vec(), [1, 2, 3].to_vec())
    );

    // Without an elite, the offspring are the next population, also where
    // each of them is worse than the whole population before.
    let worse = [(4, 7.0), (5, 6.0), (6, 9.0), (7, f64::NAN)];
    let scheme = Scheme::Generational { elites: 0 };
    assert_eq!(
        formed(&scheme, 4, &current, &worse),
        ([5, 4, 6, 7].to_vec(), [0, 1, 2, 3].to_vec())
    );

    // The elites stay, also where every one of the offspring is better.
    let better = [(4, 0.1), (5, 0.2)];
    let scheme = Scheme::Generational { elites: 2 };
    assert_eq!(
        formed(&scheme, 4, &current, &better),
        ([4, 5, 0, 1].to_vec(), [2, 3].to_vec())
    );
}

// trace: ENG-02 GA-06 ENG-09
#[test]
fn plus_keeps_the_best_of_the_population_and_the_offspring_together() {
    let current = [(0, 1.0), (1, 2.0), (2, 4.0), (3, f64::NAN)];
    let born = [(4, 3.0), (5, 0.5), (6, 9.0)];
    let scheme = Scheme::Plus { offspring: 3 };
    assert_eq!(
        formed(&scheme, 4, &current, &born),
        ([5, 0, 1, 4].to_vec(), [2, 3, 6].to_vec())
    );

    // Offspring that are all worse leave the population as it was.
    let worse = [(4, 7.0), (5, f64::NAN)];
    let scheme = Scheme::Plus { offspring: 2 };
    assert_eq!(
        formed(&scheme, 4, &current, &worse),
        ([0, 1, 2, 4].to_vec(), [3, 5].to_vec())
    );
    let scheme = Scheme::Plus { offspring: 1 };
    assert_eq!(
        formed(&scheme, 4, &current, &[(4, f64::NAN)]),
        ([0, 1, 2, 3].to_vec(), [4].to_vec())
    );
}

// trace: ENG-02 GA-06
#[test]
fn comma_keeps_the_best_of_the_offspring_alone() {
    let current = [(0, 1.0), (1, 2.0)];
    let born = [(2, 8.0), (3, 6.0), (4, f64::NAN), (5, 7.0)];
    let scheme = Scheme::Comma { offspring: 4 };
    // The whole population leaves, though each of it is better.
    assert_eq!(
        formed(&scheme, 2, &current, &born),
        ([3, 5].to_vec(), [0, 1, 2, 4].to_vec())
    );

    // As many offspring as the population: they are the next one.
    let scheme = Scheme::Comma { offspring: 2 };
    assert_eq!(
        formed(&scheme, 2, &current, &[(2, 9.0), (3, 8.0)]),
        ([3, 2].to_vec(), [0, 1].to_vec())
    );
}

#[test]
fn an_individual_is_in_the_next_population_or_leaves_and_never_both_or_neither() {
    let current = [(0, 1.0), (1, 2.0), (2, 4.0), (3, 5.0), (4, f64::NAN)];
    let born = [(5, 3.0), (6, 0.5), (7, 9.0), (8, 3.0), (9, f64::NAN)];
    // (the scheme, how many offspring a generation of it has)
    for (scheme, offspring) in [
        (Scheme::Generational { elites: 0 }, 5),
        (Scheme::Generational { elites: 3 }, 2),
        (Scheme::Generational { elites: 4 }, 1),
        (Scheme::Plus { offspring: 5 }, 5),
        (Scheme::Plus { offspring: 1 }, 1),
        (Scheme::Comma { offspring: 5 }, 5),
    ] {
        let born = &born[..offspring];
        let (next, leaving) = formed(&scheme, 5, &current, born);
        assert_eq!(next.len(), 5, "{scheme:?}");
        let mut all: Vec<u64> = next.into_iter().chain(leaving).collect();
        all.sort_unstable();
        let expected: Vec<u64> = (0..5).chain(born.iter().map(|(id, _)| *id)).collect();
        assert_eq!(all, expected, "{scheme:?}");
    }
}
