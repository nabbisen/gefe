use std::vec;
use std::vec::Vec;

use gefe_core::{Init, Mutate, Probability};
use proptest::prelude::{Just, Strategy, prop_assert, prop_assert_eq};

use super::{RealSpace, within};
use crate::generators::{any_value, bounds_and_genotype, chance, sigma, space_bounds, stream_of};
use crate::property_config::check;
use crate::{MAX_GENOTYPE_LENGTH, SpaceError};

/// The bits of each value, so that two genotypes are compared as they are
/// stored: a NaN is equal to itself, and the two zeros differ.
fn bits(genotype: &[f64]) -> Vec<u64> {
    genotype.iter().map(|value| value.to_bits()).collect()
}

fn space(bounds: &[(f64, f64)]) -> RealSpace {
    RealSpace::with_bounds(bounds.to_vec()).unwrap()
}

fn not_finite(field: &'static str, position: Option<usize>) -> Result<RealSpace, SpaceError> {
    Err(SpaceError::NotFinite { field, position })
}

fn conflict(position: Option<usize>) -> Result<RealSpace, SpaceError> {
    Err(SpaceError::Conflict {
        field: "lower",
        with: "upper",
        position,
    })
}

const NO_LENGTH: Result<RealSpace, SpaceError> = Err(SpaceError::Zero { field: "length" });

const TOO_LONG: Result<RealSpace, SpaceError> = Err(SpaceError::AboveCeiling {
    field: "length",
    ceiling: 1_048_576,
});

// trace: ENG-15
#[test]
fn a_space_of_no_values_is_refused_with_the_field() {
    assert_eq!(RealSpace::new(0, 0.0, 1.0), NO_LENGTH);
    assert_eq!(RealSpace::with_bounds(Vec::new()), NO_LENGTH);
}

// trace: LIM-genotype-length TH-26 ENG-15 SAF-22
#[test]
fn a_length_above_the_ceiling_is_refused() {
    assert_eq!(RealSpace::new(MAX_GENOTYPE_LENGTH + 1, 0.0, 1.0), TOO_LONG);
    assert_eq!(RealSpace::new(usize::MAX, 0.0, 1.0), TOO_LONG);
}

// The interpreter is not asked to hold a list at the ceiling, which has a
// pair of bounds for each position: making one takes it minutes.
// trace: LIM-genotype-length TH-26 ENG-15 SAF-22
#[test]
#[cfg_attr(miri, ignore)]
fn a_space_is_accepted_at_the_ceiling_of_the_length_and_refused_one_beyond() {
    let largest = RealSpace::new(MAX_GENOTYPE_LENGTH, 0.0, 1.0).unwrap();
    assert_eq!(largest.len().get(), MAX_GENOTYPE_LENGTH);
    assert_eq!(largest.bounds(MAX_GENOTYPE_LENGTH - 1), Some((0.0, 1.0)));
    assert_eq!(largest.bounds(MAX_GENOTYPE_LENGTH), None);

    let mut pairs = vec![(0.0, 1.0); MAX_GENOTYPE_LENGTH];
    let largest = RealSpace::with_bounds(pairs.clone()).unwrap();
    assert_eq!(largest.len().get(), MAX_GENOTYPE_LENGTH);
    pairs.push((0.0, 1.0));
    assert_eq!(RealSpace::with_bounds(pairs), TOO_LONG);
}

// trace: ENG-15
#[test]
fn a_bound_that_is_not_finite_is_refused_with_the_field_and_the_position() {
    for wrong in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(RealSpace::new(2, wrong, 1.0), not_finite("lower", None));
        assert_eq!(RealSpace::new(2, 0.0, wrong), not_finite("upper", None));
        assert_eq!(
            RealSpace::with_bounds(vec![(0.0, 1.0), (wrong, 1.0)]),
            not_finite("lower", Some(1))
        );
        assert_eq!(
            RealSpace::with_bounds(vec![(0.0, 1.0), (0.0, 1.0), (0.0, wrong)]),
            not_finite("upper", Some(2))
        );
    }
}

// trace: ENG-15
#[test]
fn a_lower_bound_above_the_upper_one_is_refused_with_both_fields_and_the_position() {
    assert_eq!(RealSpace::new(2, 1.0, 0.0), conflict(None));
    assert_eq!(RealSpace::new(2, 1.0_f64.next_up(), 1.0), conflict(None));
    assert_eq!(
        RealSpace::with_bounds(vec![(0.0, 1.0), (3.0, 2.0)]),
        conflict(Some(1))
    );
}

// trace: ENG-15
#[test]
fn bounds_whose_difference_is_not_finite_are_refused_with_the_position() {
    assert_eq!(
        RealSpace::new(2, -f64::MAX, f64::MAX),
        Err(SpaceError::TooWide { position: None })
    );
    assert_eq!(
        RealSpace::with_bounds(vec![(0.0, 1.0), (-f64::MAX, f64::MAX / 2.0)]),
        Err(SpaceError::TooWide { position: Some(1) })
    );
    // The widest bounds that are accepted.
    for (lower, upper) in [
        (0.0, f64::MAX),
        (-f64::MAX, 0.0),
        (-f64::MAX / 2.0, f64::MAX / 2.0),
    ] {
        assert!(RealSpace::new(1, lower, upper).is_ok());
    }
}

// trace: ENG-15
#[test]
fn a_sigma_that_is_not_a_positive_number_is_refused_with_the_field() {
    let space = RealSpace::new(2, 0.0, 1.0).unwrap();
    let of = |sigma: f64| space.gaussian(Probability::HALF, sigma).err();
    for wrong in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            of(wrong),
            Some(SpaceError::NotFinite {
                field: "sigma",
                position: None
            })
        );
    }
    for wrong in [0.0, -0.0, -1.0, -f64::from_bits(1), -f64::MAX] {
        assert_eq!(of(wrong), Some(SpaceError::OutOfRange { field: "sigma" }));
    }
    for right in [f64::from_bits(1), 1.0, f64::MAX] {
        assert_eq!(of(right), None);
    }
}

// The length of a list is checked before a pair of it is read. The
// interpreter is not asked to make a list above the ceiling: that takes it
// minutes.
// trace: ENG-15
#[test]
#[cfg_attr(miri, ignore)]
fn a_list_above_the_ceiling_is_refused_before_a_pair_is_read() {
    let mut long = vec![(0.0, 1.0); MAX_GENOTYPE_LENGTH + 1];
    long[0] = (f64::NAN, f64::NAN);
    assert_eq!(RealSpace::with_bounds(long), TOO_LONG);
}

// trace: ENG-15
#[test]
fn the_first_thing_that_is_wrong_is_named_in_the_order_of_the_design() {
    // The length comes before the bounds, zero before the ceiling.
    assert_eq!(RealSpace::new(0, f64::NAN, f64::NAN), NO_LENGTH);
    assert_eq!(
        RealSpace::new(MAX_GENOTYPE_LENGTH + 1, f64::NAN, f64::NAN),
        TOO_LONG
    );
    // Within a pair: lower finite, upper finite, the order, the width.
    assert_eq!(
        RealSpace::new(1, f64::NAN, f64::NAN),
        not_finite("lower", None)
    );
    assert_eq!(
        RealSpace::new(1, f64::INFINITY, f64::NAN),
        not_finite("lower", None)
    );
    assert_eq!(
        RealSpace::new(1, 1.0, f64::NEG_INFINITY),
        not_finite("upper", None)
    );
    // In the wrong order, with a difference that is not finite either.
    assert_eq!(RealSpace::new(1, f64::MAX, -f64::MAX), conflict(None));
    // The pairs in the order of the list, and not one rule after another
    // over all of them.
    assert_eq!(
        RealSpace::with_bounds(vec![(1.0, 0.0), (f64::NAN, 1.0)]),
        conflict(Some(0))
    );
    assert_eq!(
        RealSpace::with_bounds(vec![(-f64::MAX, f64::MAX), (f64::NAN, 1.0)]),
        Err(SpaceError::TooWide { position: Some(0) })
    );
}

// trace: GA-03 GP-07
#[test]
fn a_space_contains_the_vectors_within_its_bounds_and_no_other() {
    let space = space(&[(-1.0, 2.0), (5.0, 5.0)]);
    for inside in [[-1.0, 5.0], [2.0, 5.0], [0.5, 5.0], [-0.0, 5.0]] {
        assert!(space.contains(&inside), "{inside:?}");
    }
    assert!(!space.contains(&[]));
    assert!(!space.contains(&[0.0]));
    assert!(!space.contains(&[0.0, 5.0, 5.0]));
    for outside in [
        [(-1.0_f64).next_down(), 5.0],
        [2.0_f64.next_up(), 5.0],
        [0.0, 5.0_f64.next_down()],
        [0.0, 5.0_f64.next_up()],
        // Each value is within the bounds of the other position.
        [5.0, 0.0],
        [f64::NAN, 5.0],
        [0.0, f64::NAN],
        [f64::INFINITY, 5.0],
        [0.0, f64::NEG_INFINITY],
    ] {
        assert!(!space.contains(&outside), "{outside:?}");
    }
    let widest = RealSpace::new(1, 0.0, f64::MAX).unwrap();
    assert!(widest.contains(&[f64::MAX]));
    assert!(!widest.contains(&[f64::INFINITY]));
}

#[test]
fn a_value_is_brought_within_its_bounds() {
    assert_eq!(within(-2.0, -1.0, 1.0), -1.0);
    assert_eq!(within(-1.0, -1.0, 1.0), -1.0);
    assert_eq!(within(0.5, -1.0, 1.0), 0.5);
    assert_eq!(within(1.0, -1.0, 1.0), 1.0);
    assert_eq!(within(2.0, -1.0, 1.0), 1.0);
    assert_eq!(within(f64::NEG_INFINITY, -1.0, 1.0), -1.0);
    assert_eq!(within(f64::INFINITY, -1.0, 1.0), 1.0);
    assert_eq!(within(f64::NAN, -1.0, 1.0), -1.0);
    // A value that is not beyond a bound stays as it is, also where it is
    // equal to the bound and has other bits.
    assert_eq!(within(-0.0, 0.0, 1.0).to_bits(), (-0.0_f64).to_bits());
    assert_eq!(within(-0.0, -1.0, 0.0).to_bits(), (-0.0_f64).to_bits());
}

#[test]
fn a_bound_of_negative_zero_is_stored_as_positive_zero() {
    let zero = 0.0_f64.to_bits();
    for space in [
        RealSpace::new(2, -0.0, -0.0).unwrap(),
        RealSpace::with_bounds(vec![(-0.0, -0.0), (0.0, -0.0)]).unwrap(),
    ] {
        for position in 0..2 {
            let (lower, upper) = space.bounds(position).unwrap();
            assert_eq!((lower.to_bits(), upper.to_bits()), (zero, zero));
        }
    }
    // Every other bound is stored as it was given.
    let space = space(&[(-3.5, -f64::from_bits(1))]);
    assert_eq!(space.bounds(0), Some((-3.5, -f64::from_bits(1))));
}

#[test]
fn a_space_gives_the_bounds_of_each_position_and_of_no_other() {
    let space = space(&[(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)]);
    assert_eq!(space.len().get(), 3);
    assert_eq!(space.bounds(0), Some((0.0, 1.0)));
    assert_eq!(space.bounds(1), Some((2.0, 3.0)));
    assert_eq!(space.bounds(2), Some((4.0, 5.0)));
    assert_eq!(space.bounds(3), None);
    assert_eq!(space.bounds(usize::MAX), None);
}

#[test]
fn spaces_are_equal_where_their_bounds_are_however_they_were_made() {
    let of_one_pair = RealSpace::new(2, 0.0, 1.0).unwrap();
    assert_eq!(of_one_pair, space(&[(0.0, 1.0), (0.0, 1.0)]));
    assert_eq!(of_one_pair, space(&[(-0.0, 1.0), (0.0, 1.0)]));
    assert_ne!(of_one_pair, space(&[(0.0, 1.0), (0.0, 2.0)]));
    assert_ne!(of_one_pair, space(&[(-1.0, 1.0), (0.0, 1.0)]));
    assert_ne!(of_one_pair, space(&[(0.0, 1.0)]));
}

#[test]
fn a_part_names_the_space_that_it_was_made_from() {
    let space = space(&[(0.0, 1.0), (2.0, 3.0)]);
    assert_eq!(space.initializer().space(), &space);
    assert_eq!(space.reset(Probability::HALF).space(), &space);
    let gaussian = space.gaussian(Probability::HALF, 1.0).unwrap();
    assert_eq!(gaussian.space(), &space);
}

// trace: INV-09 GA-03 VER-07
#[test]
fn every_real_vector_of_an_initializer_or_a_mutation_lies_in_its_space() {
    let cases = (space_bounds(), 0..u64::MAX, chance(), sigma());
    check(
        0x0801_0401,
        2_000,
        &cases,
        |(bounds, seed, per_position, sigma)| {
            let space = space(&bounds);
            let mut rng = stream_of(seed);
            let mut genotype = space.initializer().init(&mut rng);
            prop_assert!(space.contains(&genotype));
            let gaussian = space.gaussian(per_position, sigma).unwrap();
            let reset = space.reset(per_position);
            for _ in 0..3 {
                gaussian.mutate(&mut genotype, &mut rng);
                prop_assert!(space.contains(&genotype));
                reset.mutate(&mut genotype, &mut rng);
                prop_assert!(space.contains(&genotype));
            }
            Ok(())
        },
    );
}

// trace: INV-09 GA-03 VER-07
#[test]
fn a_position_that_a_mutation_chooses_lies_within_its_bounds_whatever_it_held() {
    let cases = space_bounds().prop_flat_map(|bounds| {
        let genotype = proptest::collection::vec(any_value(), bounds.len());
        (Just(bounds), genotype, 0..u64::MAX, sigma())
    });
    check(
        0x0801_0402,
        2_000,
        &cases,
        |(bounds, genotype, seed, sigma)| {
            let space = space(&bounds);
            let mut rng = stream_of(seed);
            let gaussian = space.gaussian(Probability::ONE, sigma).unwrap();
            let mut changed = genotype.clone();
            gaussian.mutate(&mut changed, &mut rng);
            prop_assert!(space.contains(&changed));
            let mut drawn = genotype;
            space.reset(Probability::ONE).mutate(&mut drawn, &mut rng);
            prop_assert!(space.contains(&drawn));
            Ok(())
        },
    );
}

// The row of `RealInit`: for each position in order, `draw(lower, upper)`,
// which is one `unit()`.
// trace: REP-03
#[test]
fn an_initializer_draws_one_value_for_each_position_in_order() {
    let cases = (space_bounds(), 0..u64::MAX);
    check(0x0801_0403, 2_000, &cases, |(bounds, seed)| {
        let space = space(&bounds);
        let mut rng = stream_of(seed);
        let mut slow = stream_of(seed);
        let genotype = space.initializer().init(&mut rng);
        let expected: Vec<f64> = (0..space.len().get())
            .map(|at| {
                let (lower, upper) = space.bounds(at).unwrap();
                lower + slow.unit() * (upper - lower)
            })
            .collect();
        prop_assert_eq!(bits(&genotype), bits(&expected));
        // Nothing else was drawn.
        prop_assert_eq!(rng.next_u64(), slow.next_u64());
        Ok(())
    });
}

// The row of `RealGaussian`: for each position in order, if `chance(p)`, the
// value `v` becomes `within(v + sigma * normal(), lower, upper)`.
// trace: REP-03
#[test]
fn a_gaussian_mutation_draws_a_chance_and_then_a_normal_number_where_it_is_yes() {
    let cases = (bounds_and_genotype(), 0..u64::MAX, chance(), sigma());
    check(
        0x0801_0404,
        2_000,
        &cases,
        |((bounds, before), seed, per_position, sigma)| {
            let space = space(&bounds);
            let mut rng = stream_of(seed);
            let mut slow = stream_of(seed);
            let mut genotype = before.clone();
            let gaussian = space.gaussian(per_position, sigma).unwrap();
            gaussian.mutate(&mut genotype, &mut rng);
            let expected: Vec<f64> = before
                .iter()
                .enumerate()
                .map(|(at, &value)| {
                    let (lower, upper) = space.bounds(at).unwrap();
                    if slow.unit() >= per_position.get() {
                        return value;
                    }
                    let moved = value + sigma * slow.normal();
                    if moved.is_nan() || moved < lower {
                        lower
                    } else if moved > upper {
                        upper
                    } else {
                        moved
                    }
                })
                .collect();
            prop_assert_eq!(bits(&genotype), bits(&expected));
            prop_assert_eq!(rng.next_u64(), slow.next_u64());
            Ok(())
        },
    );
}

// The row of `RealReset`: for each position in order, if `chance(p)`, the
// value becomes `draw(lower, upper)`.
// trace: REP-03
#[test]
fn a_reset_draws_a_chance_and_then_a_value_where_it_is_yes() {
    let cases = (bounds_and_genotype(), 0..u64::MAX, chance());
    check(
        0x0801_0405,
        2_000,
        &cases,
        |((bounds, before), seed, per_position)| {
            let space = space(&bounds);
            let mut rng = stream_of(seed);
            let mut slow = stream_of(seed);
            let mut genotype = before.clone();
            space.reset(per_position).mutate(&mut genotype, &mut rng);
            let expected: Vec<f64> = before
                .iter()
                .enumerate()
                .map(|(at, &value)| {
                    let (lower, upper) = space.bounds(at).unwrap();
                    if slow.unit() >= per_position.get() {
                        return value;
                    }
                    lower + slow.unit() * (upper - lower)
                })
                .collect();
            prop_assert_eq!(bits(&genotype), bits(&expected));
            prop_assert_eq!(rng.next_u64(), slow.next_u64());
            Ok(())
        },
    );
}

// trace: SAF-22
#[test]
fn a_mutation_leaves_a_genotype_of_another_length_and_draws_nothing() {
    let space = RealSpace::new(3, 0.0, 1.0).unwrap();
    let gaussian = space.gaussian(Probability::ONE, 1.0).unwrap();
    let reset = space.reset(Probability::ONE);
    let parts: [&dyn Mutate<Vec<f64>>; 2] = [&gaussian, &reset];
    for part in parts {
        for length in [0, 2, 4, 100] {
            let mut rng = stream_of(1);
            // Outside the bounds, so that a change could be seen.
            let mut genotype = vec![f64::NAN; length];
            part.mutate(&mut genotype, &mut rng);
            assert_eq!(bits(&genotype), bits(&vec![f64::NAN; length]));
            assert_eq!(rng.next_u64(), stream_of(1).next_u64());
        }
    }
}
