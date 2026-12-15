use super::Purpose;

/// Every purpose, written out. A purpose that is added to the enumeration and
/// not here fails the test below by its number.
const ALL: [Purpose; 6] = [
    Purpose::Initialization,
    Purpose::Variation,
    Purpose::DataSplit,
    Purpose::Caller,
    Purpose::DomainPoints,
    Purpose::TestVectors,
];

// trace: REP-10
#[test]
fn the_labels_are_those_of_the_design() {
    let labels: std::vec::Vec<u64> = ALL.iter().map(|purpose| purpose.label()).collect();
    assert_eq!(labels, [1, 2, 3, 4, 5, 6]);
}

/// The list above has to hold every variant: a match without a last arm does
/// not build when one is added, and its arms are counted against the list.
#[test]
fn the_list_of_this_test_holds_every_purpose() {
    let counted = |purpose: Purpose| match purpose {
        Purpose::Initialization
        | Purpose::Variation
        | Purpose::DataSplit
        | Purpose::Caller
        | Purpose::DomainPoints
        | Purpose::TestVectors => 6,
    };
    assert_eq!(counted(Purpose::Caller), ALL.len());
}
