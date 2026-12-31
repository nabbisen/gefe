use super::{batches, one_batch};

#[test]
fn every_thread_of_a_batch_is_started_and_joined() {
    assert_eq!(one_batch(3).unwrap(), 3);
    assert_eq!(batches(2, 4).unwrap().get(), 4);
}
