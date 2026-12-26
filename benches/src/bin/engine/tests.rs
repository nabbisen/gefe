//! What a timed run of the engine does.

use super::run;

// Generation 0 has the whole population, and each of the ten after it the
// population less the elite.
#[test]
fn a_run_counts_the_evaluations_of_generations_0_to_10() {
    assert_eq!(run(100).unwrap().get(), 100 + 10 * 99);
    assert_eq!(run(7).unwrap().get(), 7 + 10 * 6);
}
