use core::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use super::{CASES, least_count, least_of};

// trace: VER-20
#[test]
fn a_least_count_is_five_standard_deviations_below_the_mean_of_eight_counts() {
    // A quarter of 2,000 cases: 500, with a standard deviation of 19.4.
    assert_eq!(least_of([500; 8]), 400);
    // The mean counts, and no single count.
    assert_eq!(least_of([460, 540, 480, 520, 500, 500, 490, 510]), 400);
    assert_eq!(least_of([460; 8]), 360);
    // A kind that is never made, and one that every case is.
    assert_eq!(least_of([0; 8]), 0);
    assert_eq!(least_of([CASES; 8]), CASES);
    // Rounded down to tens: 55 less 36.6, and 25 less 24.8. A kind as rare
    // as the last has no least number, and is to be made more often.
    assert_eq!(least_of([55; 8]), 10);
    assert_eq!(least_of([25; 8]), 0);
}

// The interpreter runs 32 cases of each count, which measures nothing.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_least_count_of_a_kind_is_measured_with_eight_seeds() {
    let seen = RefCell::new(BTreeSet::new());
    let least = least_count(0x0701_0140, &proptest::num::u64::ANY, |number| {
        seen.borrow_mut().insert(*number);
        number % 4 == 0
    });
    // One of four: 500 of the cases, and so 400. The mean of eight counts
    // lies within six of its standard deviations of 6.8, also in a pass
    // with fresh seeds.
    assert!((360..=440).contains(&least), "{least}");
    // Eight seeds, and not one seed eight times: nearly all of the 16,000
    // numbers differ, where one seed would make 2,000.
    let different = seen.borrow().len();
    assert!(different >= 15_000, "{different}");
    // Every one of the eight counts enters. A kind that the first count
    // alone makes, in each of its cases, has a mean of 250, and so 170.
    let calls = Cell::new(0_u32);
    let least = least_count(0x0701_0141, &proptest::num::u64::ANY, |_| {
        calls.set(calls.get() + 1);
        calls.get() <= CASES
    });
    assert_eq!(least, 170);
}
