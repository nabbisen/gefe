//! What a stress run sets, and which names are known. The runs themselves are
//! those of `gate.py stress`: they are too large for a test.

use std::ffi::OsString;

use gefe_core::{Evaluate, Fitness};

use super::{BASE, Ceiling, Quadratic, Refusal, Settings, named, run, settings};

fn arguments(names: &[&str]) -> Vec<OsString> {
    names.iter().map(OsString::from).collect()
}

#[test]
fn the_five_names_are_those_that_the_gate_asks_for() {
    let names = [
        "population",
        "offspring",
        "tournament",
        "genotype-length",
        "objectives",
    ];
    assert_eq!(Ceiling::ALL.map(Ceiling::name), names);
    for (name, ceiling) in names.into_iter().zip(Ceiling::ALL) {
        assert_eq!(named(&arguments(&[name])), Ok(ceiling));
    }
}

#[test]
fn a_name_that_is_not_known_is_refused() {
    for given in [
        &["populations"][..],
        &["Population"][..],
        &[""][..],
        &[][..],
        &["population", "offspring"][..],
    ] {
        assert!(named(&arguments(given)).is_err(), "{given:?}");
    }
}

#[test]
fn each_run_sets_one_limit_to_its_ceiling_and_leaves_the_others_at_the_base() {
    let expected = [
        Settings {
            population: gefe_engine::MAX_POPULATION,
            ..BASE
        },
        Settings {
            offspring: Some(gefe_engine::MAX_OFFSPRING),
            ..BASE
        },
        Settings {
            tournament: gefe_engine::MAX_TOURNAMENT_SIZE,
            ..BASE
        },
        Settings {
            length: gefe_ga::MAX_GENOTYPE_LENGTH,
            ..BASE
        },
        Settings {
            objectives: gefe_core::MAX_OBJECTIVES,
            ..BASE
        },
    ];
    assert_eq!(Ceiling::ALL.map(settings), expected);
    // The base of the RFC.
    assert_eq!(
        BASE,
        Settings {
            population: 100,
            offspring: None,
            tournament: 2,
            length: 10,
            objectives: 1,
            bounds: (-5.0, 5.0),
            crossover: 0.9,
            mutation: 0.1,
            sigma: 0.5,
        }
    );
}

// The base runs through generations 0, 1 and 2: 100 candidates, and then 99
// beside the elite in each of the two.
#[test]
fn a_run_goes_through_two_generations_after_the_first_evaluation() {
    let done = run(BASE).unwrap();
    assert_eq!(done.generations, 3);
    assert_eq!(done.evaluations, 298);
    assert_eq!((done.length, done.objectives), (10, 1));
}

// Each setting arrives in the search that the run builds.
#[test]
fn a_run_takes_each_of_its_settings() {
    let base = run(BASE).unwrap();
    let with = |settings| run(settings).unwrap();
    assert_eq!(
        with(Settings {
            population: 40,
            ..BASE
        })
        .evaluations,
        40 + 2 * 39
    );
    // With `Plus`, as the run for the offspring has it.
    assert_eq!(
        with(Settings {
            offspring: Some(7),
            ..BASE
        })
        .evaluations,
        100 + 2 * 7
    );
    assert_eq!(with(Settings { length: 4, ..BASE }).length, 4);
    assert_eq!(
        with(Settings {
            objectives: 3,
            ..BASE
        })
        .objectives,
        3
    );
    // Each of the others ends the run with another champion: a tournament of
    // another size chooses other parents, and the rest make other genotypes.
    for other in [
        Settings {
            tournament: 9,
            ..BASE
        },
        Settings {
            bounds: (-1.0, 1.0),
            ..BASE
        },
        Settings {
            crossover: 0.0,
            ..BASE
        },
        Settings {
            mutation: 1.0,
            ..BASE
        },
        Settings { sigma: 2.0, ..BASE },
    ] {
        assert_ne!(with(other), base, "{other:?}");
    }
}

#[test]
fn a_refusal_is_printed_as_its_message() {
    let message = named(&arguments(&["nonsense"])).unwrap_err();
    let printed = format!("{:?}", Refusal(message.clone().into()));
    assert_eq!(printed, message);
}

#[test]
fn the_evaluator_gives_the_sum_of_squares_for_each_objective() {
    let evaluator = Quadratic::new(3).unwrap();
    assert_eq!(evaluator.objectives().len().get(), 3);
    assert_eq!(
        evaluator.evaluate(&vec![1.0, -2.0, 0.5]),
        Fitness::new(&[5.25, 5.25, 5.25])
    );
}
