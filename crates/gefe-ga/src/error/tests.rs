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

#[test]
fn a_space_error_is_an_error() {
    let error: &dyn core::error::Error = &SpaceError::Zero { field: "length" };
    assert!(error.source().is_none());
}
