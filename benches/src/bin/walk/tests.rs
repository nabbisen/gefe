use gefe_core::Fault;

use super::{Walked, batch, first_batch, front, later_batch, stream_of};

/// Candidates that are their own answer to whether the evaluator is reached.
fn reached(candidate: &bool) -> Option<Fault> {
    (!candidate).then_some(Fault::Mapping)
}

/// A batch of `length` candidates, of which those at `places` are reached.
fn of(length: usize, places: &[usize]) -> Vec<bool> {
    (0..length).map(|place| places.contains(&place)).collect()
}

fn chosen(walked: &Walked) -> &[usize] {
    &walked.chosen
}

#[test]
fn the_first_batch_takes_the_first_eight_that_are_reached() {
    let all: Vec<usize> = (0..20).collect();
    let walked = first_batch(&of(20, &all), reached, || true);
    assert_eq!(chosen(&walked), [0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(walked.looked, 8);

    let few = first_batch(&of(20, &[2, 11, 19]), reached, || true);
    assert_eq!(chosen(&few), [2, 11, 19]);
    assert_eq!(few.looked, 20);

    let none = first_batch(&of(20, &[]), reached, || true);
    assert_eq!(chosen(&none), [0_usize; 0]);
    assert_eq!(none.looked, 20);
}

#[test]
fn a_later_batch_takes_the_drawn_candidate_or_the_next_that_is_reached() {
    let length = 20;
    // The index that the stream of generation 3 draws, computed by itself.
    let drawn = stream_of(3).index(length.try_into().unwrap());
    for places in [
        vec![drawn],
        vec![(drawn + 5) % length],
        vec![(drawn + 19) % length],
    ] {
        let walked = later_batch(&of(length, &places), &mut stream_of(3), reached, || true);
        assert_eq!(chosen(&walked), places);
        let distance = (places[0] + length - drawn) % length;
        assert_eq!(walked.looked, u64::try_from(distance).unwrap() + 1);
    }
    let none = later_batch(&of(length, &[]), &mut stream_of(3), reached, || true);
    assert_eq!(chosen(&none), [0_usize; 0]);
    assert_eq!(none.looked, 20);
    let empty = later_batch(&of(0, &[]), &mut stream_of(3), reached, || true);
    assert_eq!(empty.looked, 0);
}

#[test]
fn a_stop_ends_a_walk_before_the_candidate_at_which_it_is_seen() {
    let mut looks = 0;
    let first = first_batch(&of(20, &[]), reached, || {
        looks += 1;
        looks <= 4
    });
    assert!(first.stopped);
    assert_eq!(first.looked, 4);

    let later = later_batch(&of(20, &[]), &mut stream_of(1), reached, || false);
    assert!(later.stopped);
    assert_eq!(later.looked, 0);
}

#[test]
fn the_share_decides_who_is_reached() {
    let batch = batch(1_000);
    let count = |share: f64| {
        batch
            .iter()
            .filter(|one| front(share)(one).is_none())
            .count()
    };
    assert_eq!(count(0.0), 0);
    assert_eq!(count(1.0), 1_000);
    // A tenth of 1,000, with five standard deviations to each side.
    assert!((53..=147).contains(&count(0.1)), "{}", count(0.1));
}
