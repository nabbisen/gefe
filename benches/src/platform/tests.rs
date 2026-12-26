//! Each function is the one that its name says.

use std::f64::consts::LN_2;

use super::{ln, sqrt};

// 4 tells the two apart: its square root is 2, and its logarithm twice that
// of 2. A platform's logarithm may differ by its last bit.
#[test]
fn each_function_of_the_platform_is_that_of_its_name() {
    assert_eq!(sqrt(4.0).to_bits(), 2.0_f64.to_bits());
    assert!((ln(4.0) - 2.0 * LN_2).abs() < 1e-12, "{}", ln(4.0));
}
