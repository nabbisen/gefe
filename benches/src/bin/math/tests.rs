//! Each workload runs what its name says, and is rounded as the code it is.
//!
//! The functions of gefe and of the platform give the same values, so a value
//! tells a square root from a logarithm, and not whose it is.

use std::f64::consts::LN_2;

use benches::harness::Whose;

use super::WORKLOADS;

#[test]
fn each_workload_has_the_function_of_its_name_and_says_whose_it_is() {
    // 4 has the square root 2, and the logarithm twice that of 2.
    let expected = [
        ("sqrt", Whose::Gefe, 2.0),
        ("sqrt_of_the_platform", Whose::Platform, 2.0),
        ("ln", Whose::Gefe, 2.0 * LN_2),
        ("ln_of_the_platform", Whose::Platform, 2.0 * LN_2),
    ];
    assert_eq!(WORKLOADS.len(), expected.len());
    for ((name, whose, function), (named, of, value)) in WORKLOADS.into_iter().zip(expected) {
        assert_eq!((name, whose), (named, of));
        assert!((function(4.0) - value).abs() < 1e-12, "{name}");
    }
}
