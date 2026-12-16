use std::collections::BTreeSet;
use std::string::String;
use std::vec::Vec;

use super::{Status, StopReason};

const REASONS: [StopReason; 7] = [
    StopReason::TargetReached,
    StopReason::SearchEnded,
    StopReason::GenerationLimit,
    StopReason::EvaluationLimit,
    StopReason::Stagnation,
    StopReason::Cancelled,
    StopReason::TimeLimit,
];

/// Whether a text is an identifier as files write it: lower case, with
/// underscores between its words.
fn is_an_identifier(text: &str) -> bool {
    let words: Vec<&str> = text.split('_').collect();
    words
        .iter()
        .all(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()))
}

// trace: ENG-08
#[test]
fn each_stop_reason_has_its_identifier() {
    let identifiers: Vec<&str> = REASONS.iter().map(|reason| reason.as_str()).collect();
    assert_eq!(
        identifiers,
        [
            "target_reached",
            "search_ended",
            "generation_limit",
            "evaluation_limit",
            "stagnation",
            "cancelled",
            "time_limit",
        ]
    );
    // The list above is every reason: a new one does not build here until
    // it has its place.
    for reason in REASONS {
        match reason {
            StopReason::TargetReached
            | StopReason::SearchEnded
            | StopReason::GenerationLimit
            | StopReason::EvaluationLimit
            | StopReason::Stagnation
            | StopReason::Cancelled
            | StopReason::TimeLimit => {}
        }
    }
}

// trace: ENG-08
#[test]
fn each_stop_reason_has_the_status_of_the_table_of_the_core_model() {
    let statuses: Vec<Status> = REASONS.iter().map(|reason| reason.status()).collect();
    assert_eq!(
        statuses,
        [
            // A limit that is part of the definition of the run, and a
            // search that had no further generation.
            Status::Completed,
            Status::Completed,
            Status::Completed,
            Status::Completed,
            Status::Completed,
            // Ended from outside.
            Status::Stopped,
            Status::Stopped,
        ]
    );
}

#[test]
fn each_status_has_its_identifier() {
    assert_eq!(Status::Completed.as_str(), "completed");
    assert_eq!(Status::Stopped.as_str(), "stopped");
}

#[test]
fn the_identifiers_are_lower_case_with_underscores_and_differ() {
    let mut identifiers: Vec<&str> = REASONS.iter().map(|reason| reason.as_str()).collect();
    identifiers.extend([Status::Completed.as_str(), Status::Stopped.as_str()]);
    for identifier in &identifiers {
        assert!(is_an_identifier(identifier), "{identifier}");
    }
    let different: BTreeSet<&str> = identifiers.iter().copied().collect();
    assert_eq!(different.len(), identifiers.len());
    // The check sees what it should see.
    assert!(!is_an_identifier("TimeLimit"));
    assert!(!is_an_identifier("time limit"));
    assert!(!is_an_identifier("time__limit"));
    assert!(!is_an_identifier(""));
}

#[test]
fn an_identifier_is_the_name_of_its_variant_in_lower_case() {
    // The name as the compiler prints it, with an underscore before each
    // capital letter but the first.
    let lowered = |name: String| {
        let mut identifier = String::new();
        for letter in name.chars() {
            if letter.is_ascii_uppercase() && !identifier.is_empty() {
                identifier.push('_');
            }
            identifier.push(letter.to_ascii_lowercase());
        }
        identifier
    };
    for reason in REASONS {
        assert_eq!(reason.as_str(), lowered(std::format!("{reason:?}")));
    }
    for status in [Status::Completed, Status::Stopped] {
        assert_eq!(status.as_str(), lowered(std::format!("{status:?}")));
    }
}

#[test]
fn a_stop_reason_and_a_status_are_copied_and_compared() {
    let reason = StopReason::Stagnation;
    let copy = reason;
    assert_eq!(reason, copy);
    assert!(StopReason::Cancelled != StopReason::TimeLimit);
    let status = Status::Stopped;
    let copy = status;
    assert_eq!(status, copy);
    assert!(Status::Completed != Status::Stopped);
}
