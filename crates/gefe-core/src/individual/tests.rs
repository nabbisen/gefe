use std::vec::Vec;

use super::{Id, Individual};
use crate::{Fault, Fitness};

#[test]
fn an_identifier_is_its_number_and_is_ordered_by_it() {
    for number in [0, 1, 41, u64::MAX - 1, u64::MAX] {
        assert_eq!(Id::new(number).get(), number);
    }
    assert!(Id::new(0) < Id::new(1));
    assert!(Id::new(u64::MAX - 1) < Id::new(u64::MAX));
    assert_eq!(Id::new(7), Id::new(7));
    let mut ids = [Id::new(9), Id::new(2), Id::new(5)];
    ids.sort();
    assert_eq!(ids, [Id::new(2), Id::new(5), Id::new(9)]);
}

#[test]
fn an_individual_gives_back_what_it_was_made_of() {
    let parents = [Id::new(3), Id::new(8)];
    let genotype: Vec<f64> = std::vec![0.5, -1.25];
    let child = Individual::new(
        Id::new(21),
        2,
        &parents,
        genotype.clone(),
        Fitness::new(&[1.75]),
    );
    assert_eq!(child.id(), Id::new(21));
    assert_eq!(child.born(), 2);
    assert_eq!(child.parents(), parents);
    assert_eq!(child.genotype(), &genotype);
    assert_eq!(child.evaluation(), &Fitness::new(&[1.75]));
}

// trace: ENG-12
#[test]
fn an_individual_of_the_first_generation_has_no_parents_and_one_may_have_a_fault() {
    let first = Individual::new(Id::new(0), 0, &[], 'x', Err(Fault::Mapping));
    assert!(first.parents().is_empty());
    assert_eq!(first.born(), 0);
    assert_eq!(first.evaluation(), &Err(Fault::Mapping));
    let last = Individual::new(
        Id::new(u64::MAX),
        u32::MAX,
        &[Id::new(u64::MAX - 1)],
        'y',
        Fitness::new(&[]),
    );
    assert_eq!(last.born(), u32::MAX);
    assert_eq!(last.parents(), [Id::new(u64::MAX - 1)]);
}

#[test]
fn an_individual_may_have_any_number_of_parents_in_their_order() {
    let parents: Vec<Id> = [5, 1, 5, 9, 0].into_iter().map(Id::new).collect();
    let child = Individual::new(Id::new(10), 1, &parents, (), Fitness::new(&[0.0]));
    assert_eq!(child.parents(), parents);
}

#[test]
fn a_copy_of_an_individual_is_equal_to_it_and_another_one_is_not() {
    let one = Individual::new(Id::new(1), 0, &[], std::vec![1_u8, 2], Fitness::new(&[3.0]));
    assert_eq!(one.clone(), one);
    let other_id = Individual::new(Id::new(2), 0, &[], std::vec![1_u8, 2], Fitness::new(&[3.0]));
    let other_genotype =
        Individual::new(Id::new(1), 0, &[], std::vec![1_u8, 3], Fitness::new(&[3.0]));
    let other_fitness =
        Individual::new(Id::new(1), 0, &[], std::vec![1_u8, 2], Fitness::new(&[4.0]));
    let other_birth = Individual::new(Id::new(1), 1, &[], std::vec![1_u8, 2], Fitness::new(&[3.0]));
    let other_parents = Individual::new(
        Id::new(1),
        0,
        &[Id::new(0)],
        std::vec![1_u8, 2],
        Fitness::new(&[3.0]),
    );
    for other in [
        other_id,
        other_genotype,
        other_fitness,
        other_birth,
        other_parents,
    ] {
        assert_ne!(other, one);
    }
}
