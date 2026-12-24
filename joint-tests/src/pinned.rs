//! The pinned runs: the champion and the last generation report of each
//! definition, compared with a file under `pinned/`.
//!
//! **The values in the files are pinned.** gefe made them once. They guard
//! against a change, and not against a first mistake: nothing outside gefe
//! says that they are right. The same file holds on every platform, in a
//! debug and in a release build, and under the interpreter for a big-endian
//! and for a 32-bit target.
//!
//! A test only compares, and prints what differs. Nothing writes a file
//! again. A change to one is made by hand from that output, is reviewed
//! before it reaches the main branch, and is named in the changelog as a
//! change of results.
//!
//! Each file is held as text from the time the test was compiled: the
//! interpreter lets a test read no file.
//!
//! The interpreter gate runs the tests of this module, by its name.

use gefe_engine::Limits;

use crate::definitions::{self, Definition, GENERATIONS};
use crate::driver::run;
use crate::written::{Written, champion_text, report_text};

/// Runs the definition and compares what it gave with the text of its file.
fn check<G: Written>(mut definition: Definition<G>, pinned: &str) {
    let limits = Limits::through_generation(GENERATIONS);
    let outcome = run(
        definition.search.as_mut(),
        definition.evaluator.as_ref(),
        &limits,
    )
    .unwrap();
    let last = outcome.reports.last().unwrap();
    let text = champion_text(definition.search.champion()) + &report_text(last);
    assert!(text == pinned, "{}", difference(pinned, &text));
}

/// The lines in which the two differ, and then the whole text that the run
/// gave.
fn difference(pinned: &str, actual: &str) -> String {
    let mut lines = pinned.lines().map(Some).chain(std::iter::repeat(None));
    let mut others = actual.lines().map(Some).chain(std::iter::repeat(None));
    let longest = pinned.lines().count().max(actual.lines().count());
    let mut message = "the run differs from its pinned file\n".to_owned();
    for number in 1..=longest {
        let (file, run) = (lines.next().flatten(), others.next().flatten());
        if file != run {
            message += &format!("line {number}: the file has {file:?}, and the run {run:?}\n");
        }
    }
    message + "--- the text of the run ---\n" + actual + "--- end ---\n"
}

// trace: REP-01 REP-02 REP-09 TH-30 VER-08 VER-22
#[test]
fn bit_counting_under_the_generational_scheme() {
    check(
        definitions::bit_counting_generational(),
        include_str!("../pinned/bit-counting-generational.txt"),
    );
}

// trace: REP-01 REP-02 REP-09 TH-30 VER-08 VER-22
#[test]
fn bit_counting_under_the_plus_scheme() {
    check(
        definitions::bit_counting_plus(),
        include_str!("../pinned/bit-counting-plus.txt"),
    );
}

// trace: REP-01 REP-02 REP-09 TH-30 VER-08 VER-22
#[test]
fn bit_counting_under_the_comma_scheme() {
    check(
        definitions::bit_counting_comma(),
        include_str!("../pinned/bit-counting-comma.txt"),
    );
}

// trace: REP-01 REP-02 REP-09 TH-30 VER-08 VER-22
#[test]
fn the_quadratic_problem_under_the_generational_scheme() {
    check(
        definitions::quadratic_generational(),
        include_str!("../pinned/quadratic-generational.txt"),
    );
}

// trace: REP-01 REP-02 REP-09 TH-30 VER-08 VER-22
#[test]
fn the_quadratic_problem_under_the_plus_scheme() {
    check(
        definitions::quadratic_plus(),
        include_str!("../pinned/quadratic-plus.txt"),
    );
}

// trace: REP-01 REP-02 REP-09 TH-30 VER-08 VER-22
#[test]
fn the_quadratic_problem_under_the_comma_scheme() {
    check(
        definitions::quadratic_comma(),
        include_str!("../pinned/quadratic-comma.txt"),
    );
}

// trace: REP-01 REP-02 REP-09 TH-30 VER-08 VER-22
#[test]
fn ties_that_the_newer_individual_wins() {
    check(
        definitions::ties_newer(),
        include_str!("../pinned/ties-newer.txt"),
    );
}

// trace: REP-01 REP-02 REP-09 TH-30 VER-08 VER-22
#[test]
fn an_evaluator_that_gives_faults() {
    check(
        definitions::faulty_evaluator(),
        include_str!("../pinned/faulty-evaluator.txt"),
    );
}
