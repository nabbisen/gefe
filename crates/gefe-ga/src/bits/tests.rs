use std::vec;
use std::vec::Vec;

use gefe_core::{Init, Mutate, Probability};
use proptest::prelude::{prop_assert, prop_assert_eq};

use super::BitSpace;
use crate::generators::{chance, length, stream_of};
use crate::property_config::check;
use crate::{MAX_GENOTYPE_LENGTH, SpaceError};

// trace: ENG-15 LIM-genotype-length
#[test]
fn a_space_of_no_bits_is_refused_with_the_field() {
    assert_eq!(BitSpace::new(0), Err(SpaceError::Zero { field: "length" }));
}

// trace: LIM-genotype-length TH-26 ENG-15 SAF-22
#[test]
fn a_space_is_accepted_at_the_ceiling_of_the_length_and_refused_one_beyond() {
    assert_eq!(MAX_GENOTYPE_LENGTH, 1_048_576);
    let largest = BitSpace::new(MAX_GENOTYPE_LENGTH).unwrap();
    assert_eq!(largest.len().get(), MAX_GENOTYPE_LENGTH);
    let above = Err(SpaceError::AboveCeiling {
        field: "length",
        ceiling: 1_048_576,
    });
    assert_eq!(BitSpace::new(MAX_GENOTYPE_LENGTH + 1), above);
    assert_eq!(BitSpace::new(usize::MAX), above);
}

// trace: GA-03 GP-07
#[test]
fn a_space_contains_the_bit_strings_of_its_length_and_no_other() {
    let space = BitSpace::new(3).unwrap();
    assert!(space.contains(&[false, false, false]));
    assert!(space.contains(&[true, true, true]));
    assert!(!space.contains(&[]));
    assert!(!space.contains(&[true, true]));
    assert!(!space.contains(&[true, true, true, true]));
}

#[test]
fn spaces_are_equal_where_their_lengths_are() {
    assert_eq!(BitSpace::new(3).unwrap(), BitSpace::new(3).unwrap());
    assert_ne!(BitSpace::new(3).unwrap(), BitSpace::new(4).unwrap());
    assert_eq!(BitSpace::new(3).unwrap().len().get(), 3);
}

#[test]
fn a_part_names_the_space_that_it_was_made_from() {
    let space = BitSpace::new(5).unwrap();
    assert_eq!(space.initializer().space(), &space);
    assert_eq!(space.flip(Probability::HALF).space(), &space);
}

// trace: INV-09 GA-03 VER-07
#[test]
fn every_bit_string_of_an_initializer_or_a_mutation_lies_in_its_space() {
    let cases = (length(), 0..u64::MAX, chance());
    check(
        0x0801_0201,
        2_000,
        &cases,
        |(length, seed, per_position)| {
            let space = BitSpace::new(length).unwrap();
            let mut rng = stream_of(seed);
            let mut bits = space.initializer().init(&mut rng);
            prop_assert!(space.contains(&bits));
            for _ in 0..3 {
                space.flip(per_position).mutate(&mut bits, &mut rng);
                prop_assert!(space.contains(&bits));
            }
            Ok(())
        },
    );
}

// The row of `BitInit`: for each position in order, `chance(HALF)`. A chance
// of one half is yes where the draw is below 2^63: its upper 53 bits, times
// 2^-53, are below 0.5.
// trace: REP-03
#[test]
fn an_initializer_draws_one_even_chance_for_each_position_in_order() {
    let cases = (length(), 0..u64::MAX);
    check(0x0801_0202, 2_000, &cases, |(length, seed)| {
        let mut rng = stream_of(seed);
        let mut slow = stream_of(seed);
        let bits = BitSpace::new(length).unwrap().initializer().init(&mut rng);
        let expected: Vec<bool> = (0..length).map(|_| slow.next_u64() < 1 << 63).collect();
        prop_assert_eq!(bits, expected);
        // Nothing else was drawn.
        prop_assert_eq!(rng.next_u64(), slow.next_u64());
        Ok(())
    });
}

// The row of `BitFlip`: for each position in order, if `chance(p)`, the bit
// is inverted.
// trace: REP-03
#[test]
fn a_bit_flip_draws_one_chance_for_each_position_and_inverts_where_it_is_yes() {
    let cases = (length(), 0..u64::MAX, chance());
    check(
        0x0801_0203,
        2_000,
        &cases,
        |(length, seed, per_position)| {
            let space = BitSpace::new(length).unwrap();
            let mut rng = stream_of(seed);
            let mut slow = stream_of(seed);
            let before: Vec<bool> = (0..length).map(|at| at % 3 == 0).collect();
            let mut bits = before.clone();
            space.flip(per_position).mutate(&mut bits, &mut rng);
            let expected: Vec<bool> = before
                .iter()
                .map(|&bit| bit ^ (slow.unit() < per_position.get()))
                .collect();
            prop_assert_eq!(bits, expected);
            prop_assert_eq!(rng.next_u64(), slow.next_u64());
            Ok(())
        },
    );
}

// trace: SAF-22
#[test]
fn a_bit_flip_leaves_a_genotype_of_another_length_and_draws_nothing() {
    let flip = BitSpace::new(3).unwrap().flip(Probability::ONE);
    for length in [0, 2, 4, 100] {
        let mut rng = stream_of(1);
        let mut bits = vec![true; length];
        flip.mutate(&mut bits, &mut rng);
        assert_eq!(bits, vec![true; length]);
        assert_eq!(rng.next_u64(), stream_of(1).next_u64());
    }
}
