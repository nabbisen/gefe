use core::num::{NonZeroU64, NonZeroUsize};
use std::string::String;
use std::vec;
use std::vec::Vec;

use gefe_core::{Crossover, Rng};
use proptest::prelude::{prop_assert, prop_assert_eq};

use super::{OnePointCrossover, TwoPointCrossover, UniformCrossover, after_in_ring};
use crate::generators::{bit_parents, length, real_parents, stream_of};
use crate::property_config::check;
use crate::{BitSpace, RealSpace};

/// Two parents of `length` elements that differ in every position, so that
/// each element of a child says where it came from.
fn told_apart(length: usize) -> (Vec<usize>, Vec<usize>) {
    ((0..length).collect(), (length..2 * length).collect())
}

/// The positions of a child that came from the second of such parents.
fn from_the_second(child: &[usize]) -> Vec<usize> {
    let length = child.len();
    child
        .iter()
        .enumerate()
        .filter(|&(at, &element)| element == at + length)
        .map(|(at, _)| at)
        .collect()
}

/// Every element of the child is the element of a parent at that position.
fn holds_each_position(child: &[usize]) -> bool {
    let length = child.len();
    child
        .iter()
        .enumerate()
        .all(|(at, &element)| element == at || element == at + length)
}

fn bounded(n: usize, rng: &mut Rng) -> usize {
    let n = NonZeroU64::new(u64::try_from(n).unwrap()).unwrap();
    usize::try_from(rng.below(n)).unwrap()
}

// trace: INV-09 GA-03 VER-07
#[test]
fn every_child_of_two_bit_strings_of_a_space_lies_in_it() {
    let cases = (bit_parents(), 0..u64::MAX);
    check(0x0801_0301, 2_000, &cases, |((a, b), seed)| {
        let space = BitSpace::new(a.len()).unwrap();
        let mut rng = stream_of(seed);
        prop_assert!(space.contains(&OnePointCrossover.crossover(&a, &b, &mut rng)));
        prop_assert!(space.contains(&TwoPointCrossover.crossover(&a, &b, &mut rng)));
        prop_assert!(space.contains(&UniformCrossover.crossover(&a, &b, &mut rng)));
        Ok(())
    });
}

// trace: INV-09 GA-03 VER-07
#[test]
fn every_child_of_two_real_vectors_of_a_space_lies_in_it() {
    let cases = (real_parents(), 0..u64::MAX);
    check(0x0801_0306, 2_000, &cases, |((bounds, a, b), seed)| {
        let space = RealSpace::with_bounds(bounds).unwrap();
        prop_assert!(space.contains(&a) && space.contains(&b));
        let mut rng = stream_of(seed);
        prop_assert!(space.contains(&OnePointCrossover.crossover(&a, &b, &mut rng)));
        prop_assert!(space.contains(&TwoPointCrossover.crossover(&a, &b, &mut rng)));
        prop_assert!(space.contains(&UniformCrossover.crossover(&a, &b, &mut rng)));
        Ok(())
    });
}

// The row of `OnePointCrossover`: `c = 1 + below(n - 1)`, and the child is
// the first `c` elements of the first parent and the rest of the second.
// trace: GA-02 REP-03
#[test]
fn one_point_crossover_cuts_at_one_bounded_draw() {
    let cases = (length(), 0..u64::MAX);
    check(0x0801_0302, 2_000, &cases, |(length, seed)| {
        let (a, b) = told_apart(length);
        let mut rng = stream_of(seed);
        let mut slow = stream_of(seed);
        let child = OnePointCrossover.crossover(&a, &b, &mut rng);
        let expected = if length < 2 {
            a.clone()
        } else {
            let cut = 1 + bounded(length - 1, &mut slow);
            (0..length)
                .map(|at| if at < cut { a[at] } else { b[at] })
                .collect()
        };
        prop_assert_eq!(child, expected);
        prop_assert_eq!(rng.next_u64(), slow.next_u64());
        Ok(())
    });
}

// The row of `TwoPointCrossover`: `start = below(n)`, `count = 1 + below(n -
// 1)`, and `count` positions from the second parent, from `start` on and
// around the end.
// trace: REP-03
#[test]
fn two_point_crossover_takes_a_run_of_the_ring_from_the_second_parent() {
    let cases = (length(), 0..u64::MAX);
    check(0x0801_0303, 2_000, &cases, |(length, seed)| {
        let (a, b) = told_apart(length);
        let mut rng = stream_of(seed);
        let mut slow = stream_of(seed);
        let child = TwoPointCrossover.crossover(&a, &b, &mut rng);
        let mut expected = a.clone();
        if length >= 2 {
            let start = bounded(length, &mut slow);
            let count = 1 + bounded(length - 1, &mut slow);
            for step in 0..count {
                let at = (start + step) % length;
                expected[at] = b[at];
            }
        }
        prop_assert_eq!(child, expected);
        prop_assert_eq!(rng.next_u64(), slow.next_u64());
        Ok(())
    });
}

// The row of `UniformCrossover`: for each position, if `chance(HALF)`, the
// element of the second parent. Such a chance is yes where the draw is below
// 2^63.
// trace: REP-03
#[test]
fn uniform_crossover_draws_one_even_chance_for_each_position() {
    let cases = (length(), 0..u64::MAX);
    check(0x0801_0304, 2_000, &cases, |(length, seed)| {
        let (a, b) = told_apart(length);
        let mut rng = stream_of(seed);
        let mut slow = stream_of(seed);
        let child = UniformCrossover.crossover(&a, &b, &mut rng);
        let expected: Vec<usize> = (0..length)
            .map(|at| {
                if slow.next_u64() < 1 << 63 {
                    b[at]
                } else {
                    a[at]
                }
            })
            .collect();
        prop_assert_eq!(child, expected);
        prop_assert_eq!(rng.next_u64(), slow.next_u64());
        Ok(())
    });
}

// trace: GA-02
#[test]
fn a_child_of_one_or_two_points_holds_something_of_each_parent() {
    let cases = (length(), 0..u64::MAX);
    check(0x0801_0305, 2_000, &cases, |(length, seed)| {
        let (a, b) = told_apart(length.max(2));
        let mut rng = stream_of(seed);
        for child in [
            OnePointCrossover.crossover(&a, &b, &mut rng),
            TwoPointCrossover.crossover(&a, &b, &mut rng),
        ] {
            prop_assert!(holds_each_position(&child));
            let second = from_the_second(&child).len();
            prop_assert!(second >= 1 && second < child.len(), "{child:?}");
        }
        Ok(())
    });
}

#[test]
fn two_point_crossover_goes_on_from_the_last_position_to_the_first() {
    // A run that holds the first and the last position, and not all of
    // them, can only have gone around the end.
    let (a, b) = told_apart(5);
    let around = (0..200_u64).any(|seed| {
        let child = TwoPointCrossover.crossover(&a, &b, &mut stream_of(seed));
        let second = from_the_second(&child);
        second.contains(&0) && second.contains(&4) && second.len() < 5
    });
    assert!(around);
}

#[test]
fn one_and_two_point_crossover_of_fewer_than_two_elements_copy_and_draw_nothing() {
    for (a, b) in [(vec![], vec![]), (vec![1], vec![2])] {
        let mut rng = stream_of(1);
        assert_eq!(OnePointCrossover.crossover(&a, &b, &mut rng), a);
        assert_eq!(TwoPointCrossover.crossover(&a, &b, &mut rng), a);
        assert_eq!(rng.next_u64(), stream_of(1).next_u64());
    }
}

// Uniform crossover has no such rule: its row is one draw for each position,
// also where there is one, and none where there is none.
#[test]
fn uniform_crossover_of_two_empty_vectors_is_empty_and_draws_nothing() {
    let empty: Vec<usize> = Vec::new();
    let mut rng = stream_of(1);
    assert_eq!(UniformCrossover.crossover(&empty, &empty, &mut rng), empty);
    assert_eq!(rng.next_u64(), stream_of(1).next_u64());
}

#[test]
fn uniform_crossover_of_one_element_draws_once_and_can_take_either() {
    let mut taken = [false; 2];
    for seed in 0..64_u64 {
        let mut rng = stream_of(seed);
        let mut slow = stream_of(seed);
        let child = UniformCrossover.crossover(&vec![0_usize], &vec![1], &mut rng);
        taken[child[0]] = true;
        slow.next_u64();
        assert_eq!(rng.next_u64(), slow.next_u64());
    }
    assert_eq!(taken, [true, true]);
}

// trace: SAF-22
#[test]
fn parents_of_different_lengths_give_a_copy_of_the_first_and_draw_nothing() {
    let first = vec![1, 2, 3];
    for second in [vec![], vec![9], vec![9, 9], vec![9, 9, 9, 9]] {
        let mut rng = stream_of(1);
        assert_eq!(
            OnePointCrossover.crossover(&first, &second, &mut rng),
            first
        );
        assert_eq!(
            TwoPointCrossover.crossover(&first, &second, &mut rng),
            first
        );
        assert_eq!(UniformCrossover.crossover(&first, &second, &mut rng), first);
        // Also where the first parent is the shorter one.
        assert_eq!(
            OnePointCrossover.crossover(&second, &first, &mut rng),
            second
        );
        assert_eq!(
            TwoPointCrossover.crossover(&second, &first, &mut rng),
            second
        );
        assert_eq!(
            UniformCrossover.crossover(&second, &first, &mut rng),
            second
        );
        assert_eq!(rng.next_u64(), stream_of(1).next_u64());
    }
}

#[test]
fn a_crossover_works_for_elements_that_are_cloned_and_not_copied() {
    let a: Vec<String> = vec![String::from("a"); 4];
    let b: Vec<String> = vec![String::from("b"); 4];
    let mut rng = stream_of(2);
    for child in [
        OnePointCrossover.crossover(&a, &b, &mut rng),
        TwoPointCrossover.crossover(&a, &b, &mut rng),
        UniformCrossover.crossover(&a, &b, &mut rng),
    ] {
        assert_eq!(child.len(), 4);
        assert!(child.iter().all(|element| element == "a" || element == "b"));
    }
}

// A child of that many elements cannot be made in a test, so the part that
// could overflow is asked by itself.
// trace: SAF-22
#[test]
fn the_distance_around_a_ring_is_found_also_where_a_sum_would_pass_the_largest_number() {
    let ring = NonZeroUsize::new(5).unwrap();
    let from_three: Vec<usize> = (0..5).map(|at| after_in_ring(at, 3, ring)).collect();
    assert_eq!(from_three, [2, 3, 4, 0, 1]);
    let longest = NonZeroUsize::new(usize::MAX).unwrap();
    let last = usize::MAX - 1;
    assert_eq!(after_in_ring(last, 0, longest), last);
    assert_eq!(after_in_ring(0, last, longest), 1);
    assert_eq!(after_in_ring(last - 1, last, longest), last);
}
