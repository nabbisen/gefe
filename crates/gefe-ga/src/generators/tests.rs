use gefe_core::Probability;

use super::{LONGEST, bit_parents, chance, length};
use crate::counting::{at_least, count};

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_lengths_makes_each_kind_of_length() {
    let cases = length();
    let of = |seed: u64, holds: &dyn Fn(usize) -> bool| count(seed, &cases, |&n| holds(n));
    // One of eight each: 250 of the cases.
    at_least(of(0x0801_0101, &|n| n == 1), 170, "a length of one");
    at_least(of(0x0801_0102, &|n| n == 2), 170, "a length of two");
    // Six of eight, over the 68 lengths from 3 on, of which 38 are above 32.
    assert_eq!(LONGEST, 70);
    at_least(of(0x0801_0103, &|n| n > 32), 720, "a long genotype");
}

// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_chances_makes_never_always_and_in_between() {
    let cases = chance();
    let of = |seed: u64, holds: &dyn Fn(Probability) -> bool| count(seed, &cases, |&p| holds(p));
    // One of six each, and four of six in between.
    at_least(of(0x0801_0104, &|p| p == Probability::ZERO), 250, "never");
    at_least(of(0x0801_0105, &|p| p == Probability::ONE), 250, "always");
    at_least(
        of(0x0801_0106, &|p| p.get() > 0.0 && p.get() < 1.0),
        1_220,
        "in between",
    );
}

// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_bit_parents_makes_parents_that_differ() {
    let cases = bit_parents();
    let differ = count(0x0801_0107, &cases, |(a, b)| a != b);
    // Parents of one bit agree in one case of two, and of two bits in one of
    // four: about 1,800 of the cases differ.
    at_least(differ, 1_700, "parents that differ");
    let alike = count(0x0801_0108, &cases, |(a, b)| a.len() == b.len());
    at_least(alike, 2_000, "parents of one length");
}
