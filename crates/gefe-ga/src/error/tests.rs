use std::string::ToString;

use super::SpaceError;

// trace: ENG-15
#[test]
fn a_message_names_the_setting_and_says_what_to_do() {
    let zero = SpaceError::Zero { field: "length" };
    assert_eq!(
        zero.to_string(),
        "`length` is zero. Give a number of at least 1."
    );
    let above = SpaceError::AboveCeiling {
        field: "length",
        ceiling: 7,
    };
    assert_eq!(
        above.to_string(),
        "`length` is above 7, the largest value that gefe supports for it. \
         Give a value of at most 7."
    );
}

// trace: ENG-15
#[test]
fn a_message_names_the_position_where_there_is_one() {
    let not_finite = |position| {
        SpaceError::NotFinite {
            field: "lower",
            position,
        }
        .to_string()
    };
    assert_eq!(
        not_finite(None),
        "`lower` is NaN or infinite. Give a finite number, and look at where the value \
         was computed: a division by zero gives one of them."
    );
    assert_eq!(
        not_finite(Some(0)),
        "`lower` at position 0, counted from 0, is NaN or infinite. Give a finite number, \
         and look at where the value was computed: a division by zero gives one of them."
    );
    let conflict = |position| {
        SpaceError::Conflict {
            field: "lower",
            with: "upper",
            position,
        }
        .to_string()
    };
    assert_eq!(
        conflict(None),
        "`lower` does not fit `upper`. Change one of the two. The documentation of the \
         function that refused them says how they have to fit."
    );
    assert_eq!(
        conflict(Some(3)),
        "`lower` at position 3, counted from 0, does not fit `upper`. Change one of the two. \
         The documentation of the function that refused them says how they have to fit."
    );
    let too_wide = |position| SpaceError::TooWide { position }.to_string();
    assert_eq!(
        too_wide(None),
        "The difference `upper - lower` is not a finite number. Give bounds that are \
         closer together."
    );
    assert_eq!(
        too_wide(Some(12)),
        "The difference `upper - lower` at position 12, counted from 0, is not a finite \
         number. Give bounds that are closer together."
    );
}

// trace: ENG-15
#[test]
fn a_message_of_a_value_out_of_range_says_where_the_range_is_named() {
    assert_eq!(
        SpaceError::OutOfRange { field: "sigma" }.to_string(),
        "`sigma` is outside the range that is allowed for it. The documentation of the \
         function that refused it names the range."
    );
}

#[test]
fn a_space_error_is_an_error() {
    let error: &dyn core::error::Error = &SpaceError::Zero { field: "length" };
    assert!(error.source().is_none());
}
