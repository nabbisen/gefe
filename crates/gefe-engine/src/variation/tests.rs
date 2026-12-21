use std::vec;
use std::vec::Vec;

use gefe_core::{Crossover, Mutate, Probability, Purpose, Rng, RootKey, Seed, Vary};
use proptest::prelude::{Strategy, prop_assert_eq};

use super::{Cross, MutateOnly};
use crate::counting::{at_least, count};
use crate::property_config::check;

fn stream_of(seed: u64) -> Rng {
    RootKey::from_seed(Seed(seed))
        .for_purpose(Purpose::Caller)
        .stream()
}

/// A crossover that draws one number: the child is the first parent, then
/// the second, and then the number.
struct Join;

impl Crossover<Vec<u64>> for Join {
    fn crossover(&self, a: &Vec<u64>, b: &Vec<u64>, rng: &mut Rng) -> Vec<u64> {
        let mut child = a.clone();
        child.extend(b);
        child.push(rng.next_u64());
        child
    }
}

/// A mutation that draws one number, and puts it at the end.
struct Append;

impl Mutate<Vec<u64>> for Append {
    fn mutate(&self, genotype: &mut Vec<u64>, rng: &mut Rng) {
        genotype.push(rng.next_u64());
    }
}

fn chance(value: f64) -> Probability {
    Probability::new(value).unwrap()
}

#[test]
fn a_cross_asks_for_two_parents_and_a_mutation_alone_for_one() {
    let cross = Cross::new(Join, chance(0.5), Append);
    assert_eq!(Vary::<Vec<u64>>::parents(&cross), 2);
    let alone = MutateOnly::new(Append);
    assert_eq!(Vary::<Vec<u64>>::parents(&alone), 1);
}

// trace: ENG-03
#[test]
fn with_a_chance_of_0_the_child_of_a_cross_is_a_mutated_copy_of_the_first_parent() {
    let cross = Cross::new(Join, Probability::ZERO, Append);
    let (first, second) = (vec![1, 2], vec![3]);
    let mut rng = stream_of(7);
    let child = cross.vary(&first, &[&second], &mut rng);

    // The same stream by hand: the draw that decides, and then the
    // mutation.
    let mut slow = stream_of(7);
    let _decides = slow.unit();
    let mutation = slow.next_u64();
    assert_eq!(child, vec![1, 2, mutation]);
    assert_eq!(rng.next_u64(), slow.next_u64());
    // The parents are as they were.
    assert_eq!((first, second), (vec![1, 2], vec![3]));
}

// trace: ENG-03
#[test]
fn with_a_chance_of_1_the_child_of_a_cross_is_a_mutated_crossover() {
    let cross = Cross::new(Join, Probability::ONE, Append);
    let (first, second) = (vec![1, 2], vec![3]);
    let mut rng = stream_of(7);
    let child = cross.vary(&first, &[&second], &mut rng);

    // The draw that decides, then the crossover, and then the mutation.
    let mut slow = stream_of(7);
    let _decides = slow.unit();
    let crossing = slow.next_u64();
    let mutation = slow.next_u64();
    assert_eq!(child, vec![1, 2, 3, crossing, mutation]);
    assert_eq!(rng.next_u64(), slow.next_u64());
}

/// The cases of the property test of a cross: a seed, and a chance.
fn crosses() -> impl Strategy<Value = (u64, f64)> {
    let chances = proptest::sample::select(&[0.0, 0.1, 0.5, 0.9, 1.0][..]);
    (0..u64::MAX, chances)
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_crosses_makes_each_chance_and_both_outcomes() {
    let cases = crosses();
    // (the seed of the count, the chance): each of the five is made.
    for (seed, value) in [
        (0x0701_0030_u64, 0.0_f64),
        (0x0701_0031, 0.1),
        (0x0701_0032, 0.5),
        (0x0701_0033, 0.9),
        (0x0701_0034, 1.0),
    ] {
        let made = count(seed, &cases, |(_, chance)| {
            chance.to_bits() == value.to_bits()
        });
        at_least(made, 300, "one of the five chances");
    }
    // Whether the parents are crossed, as the slow statement decides it.
    let crossed = |(seed, value): &(u64, f64)| stream_of(*seed).unit() < *value;
    let between = |value: f64| value > 0.0 && value < 1.0;
    at_least(count(0x0701_0035, &cases, crossed), 870, "crossed");
    at_least(
        count(0x0701_0036, &cases, |case| !crossed(case)),
        880,
        "not crossed",
    );
    at_least(
        count(0x0701_0037, &cases, |case| between(case.1) && crossed(case)),
        490,
        "crossed by a chance between 0 and 1",
    );
    at_least(
        count(0x0701_0038, &cases, |case| {
            between(case.1) && !crossed(case)
        }),
        490,
        "not crossed by a chance between 0 and 1",
    );
}

/// One draw decides in every case: with any chance, the child is the one
/// that the first number of the stream decides, and the crossover and the
/// mutation draw what follows it.
// trace: ENG-03 REP-02
#[test]
fn one_draw_decides_whether_the_parents_of_a_cross_are_crossed() {
    let cases = crosses();
    check(0x0701_0002, 2_000, &cases, |(seed, value)| {
        let cross = Cross::new(Join, chance(value), Append);
        let (first, second) = (vec![10], vec![20, 30]);
        let mut rng = stream_of(seed);
        let child = cross.vary(&first, &[&second], &mut rng);

        let mut slow = stream_of(seed);
        let crossed = slow.unit() < value;
        let mut expected = first.clone();
        if crossed {
            expected.extend(&second);
            expected.push(slow.next_u64());
        }
        expected.push(slow.next_u64());
        prop_assert_eq!(child, expected);
        prop_assert_eq!(rng.next_u64(), slow.next_u64());
        Ok(())
    });
}

#[test]
fn a_cross_crosses_about_as_often_as_its_chance_says() {
    let cross = Cross::new(Join, chance(0.25), Append);
    let (first, second) = (vec![1], vec![2]);
    let mut rng = stream_of(99);
    let crossed = (0..4_000)
        .filter(|_| cross.vary(&first, &[&second], &mut rng).len() == 4)
        .count();
    // 1,000 are expected, with a standard deviation of about 27.
    assert!((880..=1_120).contains(&crossed), "{crossed}");
}

#[test]
fn a_cross_looks_at_its_first_two_parents_alone() {
    let cross = Cross::new(Join, Probability::ONE, Append);
    let (first, second, third) = (vec![1], vec![2], vec![3]);
    let two = cross.vary(&first, &[&second], &mut stream_of(1));
    let three = cross.vary(&first, &[&second, &third], &mut stream_of(1));
    assert_eq!(two, three);
}

/// A search gives a cross two parents. Given one, it does not panic: the
/// child is a mutated copy of the first, whatever the chance is, and the
/// draw that decides is made all the same.
// trace: SAF-22 ENG-03
#[test]
fn a_cross_without_a_second_parent_returns_a_mutated_copy_of_the_first_and_makes_its_draw() {
    for value in [0.0, 0.5, 1.0] {
        let cross = Cross::new(Join, chance(value), Append);
        let only = vec![1, 2];
        for seed in 0..50 {
            let mut rng = stream_of(seed);
            let child = cross.vary(&only, &[], &mut rng);

            let mut slow = stream_of(seed);
            let _decides = slow.unit();
            let mutation = slow.next_u64();
            assert_eq!(child, vec![1, 2, mutation]);
            assert_eq!(rng.next_u64(), slow.next_u64());
        }
    }
}

// trace: ENG-03
#[test]
fn the_child_of_a_mutation_alone_is_a_mutated_copy_of_its_parent() {
    let alone = MutateOnly::new(Append);
    let parent = vec![5, 6];
    let mut rng = stream_of(13);
    let child = alone.vary(&parent, &[], &mut rng);

    // The mutation draws, and nothing else does.
    let mut slow = stream_of(13);
    let mutation = slow.next_u64();
    assert_eq!(child, vec![5, 6, mutation]);
    assert_eq!(rng.next_u64(), slow.next_u64());
    assert_eq!(parent, vec![5, 6]);
}

/// It looks at its first parent alone: others change nothing, neither the
/// child nor what is drawn.
// trace: SAF-22 ENG-03
#[test]
fn a_mutation_alone_does_not_look_at_other_parents() {
    let alone = MutateOnly::new(Append);
    let (first, second, third) = (vec![5, 6], vec![7], vec![8]);
    let mut rng = stream_of(13);
    let child = alone.vary(&first, &[&second, &third], &mut rng);
    let mut slow = stream_of(13);
    assert_eq!(child, alone.vary(&first, &[], &mut slow));
    assert_eq!(rng.next_u64(), slow.next_u64());
}
