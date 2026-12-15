use super::Purpose;

/// Every purpose, in the order of the design.
const ALL: [Purpose; 6] = [
    Purpose::Initialization,
    Purpose::Variation,
    Purpose::DataSplit,
    Purpose::Caller,
    Purpose::DomainPoints,
    Purpose::TestVectors,
];

/// The label of each purpose is the number that the design gives it, and so
/// is the purpose as a number.
///
/// The match has no last arm, so a purpose that is added does not build here
/// until it has its number. That is the moment to add it to the list above,
/// and to the example in the documentation of `Purpose` that must not
/// compile. Nothing counts whether that was done. What cannot happen is a
/// label that two purposes share: the compiler refuses it.
// trace: REP-10
#[test]
fn the_label_of_a_purpose_is_the_number_of_the_design() {
    for purpose in ALL {
        let of_the_design: u64 = match purpose {
            Purpose::Initialization => 1,
            Purpose::Variation => 2,
            Purpose::DataSplit => 3,
            Purpose::Caller => 4,
            Purpose::DomainPoints => 5,
            Purpose::TestVectors => 6,
        };
        assert_eq!(purpose.label(), of_the_design, "{purpose:?}");
        assert_eq!(purpose as u64, of_the_design, "{purpose:?}");
    }
}
