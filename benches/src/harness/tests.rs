//! The median and the spread on numbers that are given, the rounding of the
//! time of one operation, that a time is read, and what a report holds.

use std::num::NonZeroU64;
use std::thread;
use std::time::Duration;

use super::{Measurement, RUNS, Spread, WARM_UP, Whose, measure, report, spread};

fn of(median: u128, lowest: u128, highest: u128) -> Spread {
    Spread {
        median,
        lowest,
        highest,
    }
}

#[test]
fn an_odd_number_of_times_has_its_middle_one_as_the_median() {
    assert_eq!(spread([50, 10, 90, 30, 70]), of(50, 10, 90));
}

#[test]
fn an_even_number_of_times_has_the_larger_of_the_middle_two_as_the_median() {
    assert_eq!(spread([40, 10, 30, 20]), of(30, 10, 40));
    assert_eq!(spread([8, 3]), of(8, 3, 8));
}

#[test]
fn one_time_alone_is_the_median_and_both_ends_of_the_spread() {
    assert_eq!(spread([7]), of(7, 7, 7));
}

#[test]
fn equal_times_have_no_spread() {
    assert_eq!(spread([5, 5, 5]), of(5, 5, 5));
}

fn measurement(whose: Whose, median: u128, operations: u64) -> Measurement {
    Measurement {
        workload: "w",
        whose,
        operations: NonZeroU64::new(operations).unwrap(),
        spread: of(median, 1, 9999),
    }
}

#[test]
fn the_time_of_one_operation_is_rounded_against_gefe() {
    // 10 ns for 3 operations: 3333.3... picoseconds each.
    assert_eq!(
        measurement(Whose::Gefe, 10, 3).picoseconds_per_operation(),
        3334
    );
    assert_eq!(
        measurement(Whose::Platform, 10, 3).picoseconds_per_operation(),
        3333
    );
    // Nothing is rounded where nothing is left over.
    assert_eq!(
        measurement(Whose::Gefe, 12, 4).picoseconds_per_operation(),
        3000
    );
}

#[test]
fn a_workload_is_warmed_up_and_then_timed() {
    let mut calls = 0;
    let measured = measure("w", Whose::Gefe, || {
        calls += 1;
        NonZeroU64::new(calls).ok_or("no call")
    })
    .unwrap();
    assert_eq!(calls, (WARM_UP + RUNS) as u64);
    // The operations are those of the last run.
    assert_eq!(measured.operations.get(), calls);
    assert!(measured.spread.lowest <= measured.spread.median);
    assert!(measured.spread.median <= measured.spread.highest);
}

// A time has a lower bound that no machine can undercut: a sleep never ends
// early. It has no upper bound, because a guard may hold a run still.
#[test]
fn a_time_is_read_in_nanoseconds() {
    let pause = Duration::from_millis(2);
    let measured = measure("w", Whose::Gefe, || {
        thread::sleep(pause);
        Ok::<_, ()>(NonZeroU64::MIN)
    })
    .unwrap();
    assert!(
        measured.spread.lowest >= pause.as_nanos(),
        "{:?}",
        measured.spread
    );
}

#[test]
fn an_error_of_a_workload_ends_its_measurement() {
    for failing in [1, WARM_UP as u64 + 1] {
        let mut calls = 0;
        let measured = measure("w", Whose::Gefe, || {
            calls += 1;
            NonZeroU64::new(calls)
                .filter(|call| call.get() != failing)
                .ok_or(failing)
        });
        assert_eq!(measured, Err(failing));
        assert_eq!(calls, failing);
    }
}

#[test]
fn a_report_is_a_table_and_a_line_of_json_for_each_workload() {
    let mut out = Vec::new();
    report(&mut out, "b", &[measurement(Whose::Gefe, 12_005, 1000)]).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 4, "{text}");
    assert_eq!(lines[0], "benchmark b: 3 runs to warm up, 11 timed");
    assert_eq!(
        lines[2].split_whitespace().collect::<Vec<_>>(),
        ["w", "1000", "12005", "1", "9999", "12.005"]
    );
    assert_eq!(
        lines[3],
        "{\"benchmark\":\"b\",\"workload\":\"w\",\"operations\":1000,\"runs\":11,\
         \"median_ns\":12005,\"lowest_ns\":1,\"highest_ns\":9999,\"ns_per_operation\":12.005}"
    );
}
