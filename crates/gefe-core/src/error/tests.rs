use std::string::ToString;

use super::ConfigError;

/// One error of each variant, made by its function.
fn one_of_each() -> [ConfigError; 8] {
    [
        ConfigError::zero("population"),
        ConfigError::empty("objectives"),
        ConfigError::above_ceiling("offspring", 1_000_000),
        ConfigError::out_of_range("value"),
        ConfigError::not_finite("target"),
        ConfigError::conflict("elites", "population"),
        ConfigError::invalid_name("name"),
        ConfigError::duplicate_name("objectives", 3),
    ]
}

// trace: ENG-14
#[test]
fn each_function_makes_its_variant_with_the_fields_as_they_were_passed() {
    let [zero, empty, above, range, finite, conflict, name, duplicate] = one_of_each();
    assert!(matches!(
        zero,
        ConfigError::Zero {
            field: "population"
        }
    ));
    assert!(matches!(
        empty,
        ConfigError::Empty {
            field: "objectives"
        }
    ));
    assert!(matches!(
        above,
        ConfigError::AboveCeiling {
            field: "offspring",
            ceiling: 1_000_000
        }
    ));
    assert!(matches!(range, ConfigError::OutOfRange { field: "value" }));
    assert!(matches!(finite, ConfigError::NotFinite { field: "target" }));
    assert!(matches!(
        conflict,
        ConfigError::Conflict {
            field: "elites",
            with: "population"
        }
    ));
    assert!(matches!(name, ConfigError::InvalidName { field: "name" }));
    assert!(matches!(
        duplicate,
        ConfigError::DuplicateName {
            field: "objectives",
            index: 3
        }
    ));
}

#[test]
fn each_variant_has_a_message_that_names_the_field_and_says_what_to_do() {
    let fields = [
        "population",
        "objectives",
        "offspring",
        "value",
        "target",
        "elites",
        "name",
        "objectives",
    ];
    for (error, field) in one_of_each().iter().zip(fields) {
        let message = error.to_string();
        assert!(message.contains(&std::format!("`{field}`")), "{message}");
        // A statement of what is wrong, and at least one more sentence on what to do.
        let sentences = message.matches(". ").count() + usize::from(message.ends_with('.'));
        assert!(sentences >= 2, "{message}");
        assert!(message.is_ascii(), "{message}");
        assert!(!message.contains('\n'), "{message}");
    }
}

/// The messages, word for word. A message is what a user reads: one that
/// names the two settings of a conflict in the other order, or a ceiling that
/// is off by one, would pass a test that looks at its form only.
// trace: ENG-14
#[test]
fn each_message_is_the_one_that_is_written_here() {
    let messages = [
        "`population` is zero. Give a number of at least 1.",
        "`objectives` is empty. Give at least one element.",
        "`offspring` is above 1000000, the largest value that gefe supports for it. Give a \
         value of at most 1000000.",
        "`value` is outside the range that is allowed for it. The documentation of the \
         function that refused it names the range.",
        "`target` is NaN or infinite. Give a finite number, and look at where the value was \
         computed: a division by zero gives one of them.",
        "`elites` does not fit `population`. Change one of the two. The documentation of the \
         function that refused them says how they have to fit.",
        "`name` is empty, too long, or holds a character that a name may not hold. The \
         documentation of the function that refused it says what a name is.",
        "The name of the element at index 3 of `objectives` occurred before in the list. Give \
         each element a name of its own.",
    ];
    for (error, message) in one_of_each().iter().zip(messages) {
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn a_message_names_what_the_variant_carries() {
    let above = ConfigError::above_ceiling("offspring", 1_000_000).to_string();
    assert!(above.contains("1000000"), "{above}");
    let conflict = ConfigError::conflict("elites", "population").to_string();
    assert!(conflict.contains("`population`"), "{conflict}");
    let duplicate = ConfigError::duplicate_name("objectives", 3).to_string();
    assert!(duplicate.contains("index 3"), "{duplicate}");
}

#[test]
fn no_two_variants_have_the_same_message() {
    let messages: std::vec::Vec<_> = [
        ConfigError::zero("x"),
        ConfigError::empty("x"),
        ConfigError::above_ceiling("x", 1),
        ConfigError::out_of_range("x"),
        ConfigError::not_finite("x"),
        ConfigError::conflict("x", "x"),
        ConfigError::invalid_name("x"),
        ConfigError::duplicate_name("x", 1),
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    for (i, first) in messages.iter().enumerate() {
        for second in &messages[i + 1..] {
            assert_ne!(first, second);
        }
    }
}

#[test]
fn an_error_is_an_error_of_the_core_library() {
    fn takes_an_error(error: &dyn core::error::Error) -> std::string::String {
        error.to_string()
    }
    let error = ConfigError::zero("population");
    assert_eq!(takes_an_error(&error), error.to_string());
    assert!(core::error::Error::source(&error).is_none());
}

#[test]
fn two_errors_are_equal_when_their_variant_and_fields_are() {
    assert_eq!(ConfigError::zero("a"), ConfigError::zero("a"));
    assert_ne!(ConfigError::zero("a"), ConfigError::zero("b"));
    assert_ne!(ConfigError::zero("a"), ConfigError::empty("a"));
    assert_ne!(
        ConfigError::above_ceiling("a", 1),
        ConfigError::above_ceiling("a", 2)
    );
    let error = ConfigError::duplicate_name("objectives", 3);
    assert_eq!(error.clone(), error);
}
