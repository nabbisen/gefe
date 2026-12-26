//! What a timed run of the engine does.

use gefe_core::{Direction, Evaluate, Fitness};

use super::{evaluator, run};

#[test]
fn the_evaluator_gives_the_first_value_to_be_minimized() {
    let evaluator = evaluator();
    assert_eq!(
        evaluator.objectives().first().direction(),
        Direction::Minimize
    );
    assert_eq!(
        evaluator.evaluate(&vec![3.0, -1.0, 7.0]),
        Fitness::new(&[3.0])
    );
}

// Generation 0 has the whole population, and each of the ten after it the
// population less the elite.
#[test]
fn a_run_counts_the_evaluations_of_generations_0_to_10() {
    assert_eq!(run(100).unwrap().get(), 100 + 10 * 99);
    assert_eq!(run(7).unwrap().get(), 7 + 10 * 6);
}
