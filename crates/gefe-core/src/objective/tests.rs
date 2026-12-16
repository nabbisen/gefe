use std::string::String;
use std::vec::Vec;

use proptest::prelude::prop_assert_eq;

use super::{
    Direction, Directions, MAX_NAME_BYTES, MAX_OBJECTIVES, Objective, Objectives, is_name,
};
use crate::ConfigError;
use crate::property_config::check;

/// `count` objectives with names of their own.
fn named(count: usize) -> Vec<Objective> {
    (0..count)
        .map(|at| Objective::minimize(&std::format!("objective_{at}")).unwrap())
        .collect()
}

#[test]
fn a_direction_has_its_identifier() {
    assert_eq!(Direction::Minimize.as_str(), "minimize");
    assert_eq!(Direction::Maximize.as_str(), "maximize");
    assert_ne!(Direction::Minimize, Direction::Maximize);
}

// trace: ENG-10
#[test]
fn an_objective_keeps_its_name_and_its_direction() {
    let error = Objective::minimize("error").unwrap();
    assert_eq!(error.name(), "error");
    assert_eq!(error.direction(), Direction::Minimize);
    let score = Objective::maximize("score").unwrap();
    assert_eq!(score.name(), "score");
    assert_eq!(score.direction(), Direction::Maximize);
    assert_ne!(
        Objective::minimize("a").unwrap(),
        Objective::maximize("a").unwrap()
    );
    assert_ne!(
        Objective::minimize("a").unwrap(),
        Objective::minimize("b").unwrap()
    );
    assert_eq!(error.clone(), error);
}

// trace: ENG-15
#[test]
fn a_name_of_letters_digits_and_underscores_that_begins_with_a_letter_is_accepted() {
    let longest = "n".repeat(MAX_NAME_BYTES);
    for name in [
        "a",
        "Z",
        "error",
        "tree_size",
        "f1",
        "a_",
        "a__b",
        "CamelCase",
        "x9_9",
        longest.as_str(),
    ] {
        assert_eq!(Objective::minimize(name).unwrap().name(), name);
        assert_eq!(Objective::maximize(name).unwrap().name(), name);
    }
    assert_eq!(MAX_NAME_BYTES, 64);
}

// trace: ENG-15 SAF-22
#[test]
fn a_name_that_is_empty_too_long_or_not_a_name_is_refused() {
    let too_long = "n".repeat(MAX_NAME_BYTES + 1);
    let far_too_long = "n".repeat(100_000);
    let refused = [
        // Empty.
        "",
        // Too long.
        too_long.as_str(),
        far_too_long.as_str(),
        // Does not begin with a letter.
        "1st",
        "_cost",
        "9",
        "_",
        // Holds what a name may not hold.
        "tree size",
        " error",
        "error ",
        "tree-size",
        "a.b",
        "a/b",
        "a\nb",
        "a\0b",
        "a,b",
        "a\"b",
        // Letters and digits that are not ASCII.
        "größe",
        "é",
        "a\u{0663}",
        "名前",
    ];
    for name in refused {
        assert_eq!(
            Objective::minimize(name),
            Err(ConfigError::invalid_name("name")),
            "{name:?}"
        );
        assert_eq!(
            Objective::maximize(name),
            Err(ConfigError::invalid_name("name")),
            "{name:?}"
        );
    }
}

/// What a name is, written another way: by its characters, one at a time.
fn is_a_name_by_its_characters(text: &str) -> bool {
    let letter = |c: char| c.is_ascii_uppercase() || c.is_ascii_lowercase();
    let mut characters = text.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    letter(first)
        && characters.all(|c| letter(c) || c.is_ascii_digit() || c == '_')
        && text.chars().count() <= 64
}

// trace: ENG-15 SAF-22
#[test]
fn a_text_is_a_name_exactly_where_the_rule_says_so() {
    // Mostly what a name holds, with what it may not hold among it, at lengths around the longest.
    let texts = proptest::string::string_regex("[a-cXYZ0-9_]{0,70}|[a-c0-9_ é.\\-]{0,12}").unwrap();
    let names = core::cell::Cell::new(0_u32);
    check(0x0502_0001, 4_000, &texts, |text: String| {
        let expected = is_a_name_by_its_characters(&text);
        if expected {
            names.set(names.get() + 1);
        }
        prop_assert_eq!(is_name(&text), expected, "{:?}", &text);
        prop_assert_eq!(Objective::minimize(&text).is_ok(), expected);
        Ok(())
    });
    // Both answers occur often: a name in about one case of five.
    if !cfg!(miri) {
        assert!((400..3_600).contains(&names.get()), "{}", names.get());
    }
}

// trace: ENG-15
#[test]
fn an_empty_list_of_objectives_is_refused() {
    assert_eq!(
        Objectives::new(Vec::new()),
        Err(ConfigError::empty("objectives"))
    );
}

// trace: ENG-15 LIM-objectives TH-26
#[test]
fn as_many_objectives_as_the_ceiling_are_accepted_and_one_more_is_refused() {
    assert_eq!(MAX_OBJECTIVES, 16);
    let at_the_ceiling = Objectives::new(named(MAX_OBJECTIVES)).unwrap();
    assert_eq!(at_the_ceiling.len().get(), MAX_OBJECTIVES);
    let ceiling = u64::try_from(MAX_OBJECTIVES).unwrap();
    for count in [MAX_OBJECTIVES + 1, MAX_OBJECTIVES + 2, 1_000] {
        assert_eq!(
            Objectives::new(named(count)),
            Err(ConfigError::above_ceiling("objectives", ceiling)),
            "{count}"
        );
    }
}

// trace: ENG-15
#[test]
fn a_name_that_occurs_twice_is_refused_with_the_index_of_the_second() {
    let objective = |name: &str| Objective::minimize(name).unwrap();
    let refused =
        |names: &[&str]| Objectives::new(names.iter().map(|name| objective(name)).collect());
    assert_eq!(
        refused(&["a", "a"]),
        Err(ConfigError::duplicate_name("objectives", 1))
    );
    assert_eq!(
        refused(&["a", "b", "a"]),
        Err(ConfigError::duplicate_name("objectives", 2))
    );
    assert_eq!(
        refused(&["a", "b", "b", "a"]),
        Err(ConfigError::duplicate_name("objectives", 2))
    );
    assert_eq!(
        refused(&["a", "b", "c", "d", "b"]),
        Err(ConfigError::duplicate_name("objectives", 4))
    );
    // The same name in the other direction is the same name.
    let both = std::vec![
        Objective::minimize("a").unwrap(),
        Objective::maximize("a").unwrap()
    ];
    assert_eq!(
        Objectives::new(both),
        Err(ConfigError::duplicate_name("objectives", 1))
    );
    // A name is compared as it is written.
    assert!(refused(&["a", "A"]).is_ok());
    // At the ceiling, the last one repeats the first.
    let mut at_the_ceiling = named(MAX_OBJECTIVES - 1);
    at_the_ceiling.push(objective("objective_0"));
    assert_eq!(
        Objectives::new(at_the_ceiling),
        Err(ConfigError::duplicate_name(
            "objectives",
            MAX_OBJECTIVES - 1
        ))
    );
}

/// Too many objectives are refused as too many, whatever their names: the
/// ceiling bounds the comparison of the names.
// trace: ENG-15 LIM-objectives TH-26
#[test]
fn a_list_above_the_ceiling_is_refused_for_its_length_before_its_names_are_compared() {
    let same: Vec<Objective> = (0..=MAX_OBJECTIVES)
        .map(|_| Objective::minimize("a").unwrap())
        .collect();
    let ceiling = u64::try_from(MAX_OBJECTIVES).unwrap();
    assert_eq!(
        Objectives::new(same),
        Err(ConfigError::above_ceiling("objectives", ceiling))
    );
}

// trace: ENG-10
#[test]
fn the_objectives_are_kept_in_their_order() {
    for count in [1, 2, 3, MAX_OBJECTIVES] {
        let given = named(count);
        let objectives = Objectives::new(given.clone()).unwrap();
        assert_eq!(objectives.len().get(), count);
        assert_eq!(objectives.first(), &given[0]);
        assert_eq!(objectives.iter().cloned().collect::<Vec<_>>(), given);
        assert_eq!(objectives.iter().count(), count);
        assert_eq!(objectives.clone(), objectives);
    }
}

#[test]
fn one_objective_is_a_set_of_one_and_the_same_as_the_list_of_it() {
    let score = Objective::maximize("score").unwrap();
    let single = Objectives::single(score.clone());
    assert_eq!(single.len().get(), 1);
    assert_eq!(single.first(), &score);
    assert_eq!(single.iter().collect::<Vec<_>>(), [&score]);
    assert_eq!(single, Objectives::new(std::vec![score]).unwrap());
}

/// The objective of the helpers is built without the check of its name. It
/// is the one that the check makes of that name.
#[test]
fn the_objective_of_the_helpers_is_the_one_with_the_name_fitness() {
    assert_eq!(
        Objective::fitness(Direction::Minimize),
        Objective::minimize("fitness").unwrap()
    );
    assert_eq!(
        Objective::fitness(Direction::Maximize),
        Objective::maximize("fitness").unwrap()
    );
}

// trace: ENG-10 LIM-objectives
#[test]
fn the_directions_of_objectives_are_theirs_in_their_order_for_every_number_of_them() {
    for count in 1..=MAX_OBJECTIVES {
        // Each of the two directions at each place, in two sets.
        for first in [Direction::Minimize, Direction::Maximize] {
            let given: Vec<Direction> = (0..count)
                .map(|at| match (at % 2 == 0, first) {
                    (true, direction) => direction,
                    (false, Direction::Minimize) => Direction::Maximize,
                    (false, Direction::Maximize) => Direction::Minimize,
                })
                .collect();
            let named = given.iter().enumerate().map(|(at, direction)| {
                let name = std::format!("objective_{at}");
                match direction {
                    Direction::Minimize => Objective::minimize(&name).unwrap(),
                    Direction::Maximize => Objective::maximize(&name).unwrap(),
                }
            });
            let objectives = Objectives::new(named.collect()).unwrap();
            let directions = Directions::of(&objectives);
            assert_eq!(directions.count(), objectives.len());
            assert_eq!(directions.iter().collect::<Vec<_>>(), given);
            assert_eq!(std::format!("{directions:?}"), std::format!("{given:?}"));
        }
    }
}

#[test]
fn directions_are_the_same_exactly_where_the_number_and_each_direction_are() {
    let of = |maximized: &[bool]| {
        let named = maximized.iter().enumerate().map(|(at, maximized)| {
            let name = std::format!("objective_{at}");
            if *maximized {
                Objective::maximize(&name).unwrap()
            } else {
                Objective::minimize(&name).unwrap()
            }
        });
        Directions::of(&Objectives::new(named.collect()).unwrap())
    };
    assert_eq!(of(&[false, true]), of(&[false, true]));
    // Another direction at any place, the last one of sixteen included.
    assert_ne!(of(&[false, true]), of(&[true, true]));
    assert_ne!(of(&[false, true]), of(&[false, false]));
    let mut sixteen = [false; MAX_OBJECTIVES];
    let all_minimized = of(&sixteen);
    sixteen[MAX_OBJECTIVES - 1] = true;
    assert_ne!(of(&sixteen), all_minimized);
    // Another number: the places that a shorter set does not use are the
    // direction that a longer one states there, and the two still differ.
    assert_ne!(of(&[false]), of(&[false, false]));
    assert_ne!(of(&[true, false]), of(&[true, false, false]));
    // The names are no part of it.
    let other_names = Objectives::new(std::vec![
        Objective::minimize("error").unwrap(),
        Objective::maximize("score").unwrap(),
    ])
    .unwrap();
    assert_eq!(Directions::of(&other_names), of(&[false, true]));
}
