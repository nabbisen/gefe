use super::Inputs;

#[test]
fn the_inputs_give_the_report_of_generation_0_and_of_the_next() {
    let inputs = Inputs::of(100).unwrap();
    let first = inputs.first().unwrap();
    assert_eq!(first.generation(), 0);
    assert_eq!(first.evaluations(), 100);
    assert_eq!(first.next_batch(), 99);
    let next = inputs.next(&first).unwrap();
    assert_eq!(next.generation(), 1);
    assert_eq!(next.evaluations(), 199);
}
