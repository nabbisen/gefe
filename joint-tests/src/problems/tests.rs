//! The evaluators of the two problems. What they are expected to give follows
//! from the problems themselves.

use gefe_core::{Direction, Evaluate};

use super::{BITS, REALS, bit_counting, quadratic};

// trace: EVL-07 VER-22
#[test]
fn bit_counting_is_maximized_and_counts_the_set_bits() {
    let evaluator = bit_counting();
    assert_eq!(
        evaluator.objectives().first().direction(),
        Direction::Maximize
    );
    let value = |bits: Vec<bool>| evaluator.evaluate(&bits).unwrap().values().to_vec();
    assert_eq!(value(vec![false; BITS]), [0.0]);
    assert_eq!(value(vec![true; BITS]), [64.0]);
    // Each position counts once, whichever it is.
    for position in 0..BITS {
        let mut one = vec![false; BITS];
        one[position] = true;
        assert_eq!(value(one), [1.0]);
    }
}

// trace: EVL-07 VER-22
#[test]
fn the_quadratic_problem_is_minimized_and_adds_every_square() {
    let evaluator = quadratic();
    assert_eq!(
        evaluator.objectives().first().direction(),
        Direction::Minimize
    );
    let value = |values: Vec<f64>| evaluator.evaluate(&values).unwrap().values().to_vec();
    assert_eq!(value(vec![0.0; REALS]), [0.0]);
    assert_eq!(value(vec![-5.0; REALS]), [250.0]);
    for position in 0..REALS {
        let mut one = vec![0.0; REALS];
        one[position] = 3.0;
        assert_eq!(value(one), [9.0]);
    }
}
