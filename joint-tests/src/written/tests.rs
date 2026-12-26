//! The text is held against text that is written here by hand. The pinned
//! files rest on it, and a value that the text left out, or wrote in the place
//! of another, would be left out or misplaced in them too.
//!
//! The champion and the reports are made by hand, so that the values of each
//! differ from one another as far as a report lets them: the value of its
//! champion is the first value of the champion's fitness.

use gefe_core::{
    BatchCounts, Evaluation, Fault, Fitness, GenerationReport, Id, Individual, Objective,
    Objectives, Ranking, Ties,
};

use super::{Written, champion_text, report_text};

#[test]
fn a_genotype_is_written_bit_for_bit() {
    assert_eq!(vec![true, false, true].written(), "101");
    assert_eq!(
        vec![1.0, -2.0, 0.0, -0.0, f64::from_bits(0x0123_4567_89ab_cdef)].written(),
        "3ff0000000000000 c000000000000000 0000000000000000 8000000000000000 0123456789abcdef"
    );
}

/// An individual with the fitness `values`, of two objectives.
fn individual(id: u64, born: u32, values: [f64; 2]) -> Individual<()> {
    Individual::new(Id::new(id), born, &[], (), Fitness::new(&values))
}

// trace: VER-22
#[test]
fn a_champion_gives_every_value() {
    let champion = Individual::new(
        Id::new(41),
        3,
        &[Id::new(17), Id::new(29)],
        vec![true, false, true, true],
        Fitness::new(&[1.0, 100.0]),
    );
    assert_eq!(
        champion_text(Some(&champion)),
        "champion 41\n\
         born 3\n\
         parents 17 29\n\
         genotype 1011\n\
         fitness 3ff0000000000000 4059000000000000\n"
    );
    assert_eq!(champion_text::<Vec<bool>>(None), "champion none\n");
}

/// The report of generation 3 of a search with two objectives, whose champion
/// was found in generation 1.
fn a_later_report() -> GenerationReport {
    let objectives = Objectives::new(vec![
        Objective::minimize("error").unwrap(),
        Objective::maximize("use").unwrap(),
    ])
    .unwrap();
    let batch = |evaluations: &[Evaluation]| {
        BatchCounts::check(&objectives, &vec![(); evaluations.len()], evaluations).unwrap()
    };
    let population = |individuals| Ranking::sort(&objectives, Ties::Older, individuals);

    let first_champion = individual(1, 0, [5.0, 50.0]);
    let champion = individual(77, 1, [1.0, 100.0]);
    let report = GenerationReport::first(
        batch(&[Fitness::new(&[5.0, 50.0])]),
        &population(vec![first_champion.clone()]),
        Some(&first_champion),
        1,
    )
    .unwrap();
    let report = report
        .next(
            batch(&[Fitness::new(&[1.0, 100.0])]),
            &population(vec![champion.clone()]),
            Some(&champion),
            1,
        )
        .unwrap();
    // 4 valid candidates, and 5, 7, 8, 9 and 10 with each kind of fault.
    let mut evaluations = vec![
        Fitness::new(&[2.0, 101.0]),
        Fitness::new(&[4.0, 4.0]),
        Fitness::new(&[5.0, 5.0]),
        Fitness::new(&[6.0, 6.0]),
    ];
    for (fault, count) in [
        (Fault::Mapping, 5),
        (Fault::Undefined, 7),
        (Fault::Budget, 8),
        (Fault::Limit, 9),
        (Fault::Infeasible, 10),
    ] {
        evaluations.extend(std::iter::repeat_n(Err(fault), count));
    }
    let report = report
        .next(
            batch(&[Fitness::new(&[6.0, 60.0])]),
            &population(vec![champion.clone()]),
            Some(&champion),
            evaluations.len(),
        )
        .unwrap();
    // 12 valid individuals, of which two have the same fitness, and one that
    // is not valid. The champion is no longer among them.
    let values = [
        3.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 30.0,
    ];
    let mut individuals: Vec<Individual<()>> = (100..)
        .zip(values)
        .map(|(id, value)| individual(id, 2, [value, 200.0 + value]))
        .collect();
    individuals.push(Individual::new(
        Id::new(200),
        2,
        &[],
        (),
        Err(Fault::Budget),
    ));
    report
        .next(
            batch(&evaluations),
            &population(individuals),
            Some(&champion),
            13,
        )
        .unwrap()
}

// trace: VER-22
#[test]
fn a_report_gives_every_value() {
    assert_eq!(
        report_text(&a_later_report()),
        "generation 3\n\
         direction minimize\n\
         evaluations 46\n\
         batch evaluated 43\n\
         batch valid 4\n\
         batch faults mapping 5 undefined 7 budget 8 limit 9 infeasible 10\n\
         batch best 4000000000000000 4059400000000000\n\
         population valid 12\n\
         population distinct 11\n\
         population best 4008000000000000\n\
         population median 401c000000000000\n\
         population worst 403e000000000000\n\
         population mean 4022000000000000\n\
         champion id 77\n\
         champion fitness 3ff0000000000000 4059000000000000\n\
         champion value 3ff0000000000000\n\
         improved false\n\
         stagnant 2\n\
         next batch 13\n"
    );
}

// What a report does not have is written as `none`, and not left out.
// trace: VER-22
#[test]
fn a_report_without_a_valid_candidate_says_what_it_does_not_have() {
    let objectives = Objectives::single(Objective::maximize("use").unwrap());
    let evaluations = [Err(Fault::Undefined), Err(Fault::Limit), Err(Fault::Limit)];
    let batch = BatchCounts::check(&objectives, &[(); 3], &evaluations).unwrap();
    let population = Ranking::<()>::empty(&objectives);
    let report = GenerationReport::first(batch, &population, None, 5).unwrap();
    assert_eq!(
        report_text(&report),
        "generation 0\n\
         direction maximize\n\
         evaluations 3\n\
         batch evaluated 3\n\
         batch valid 0\n\
         batch faults mapping 0 undefined 1 budget 0 limit 2 infeasible 0\n\
         batch best none\n\
         population valid 0\n\
         population distinct 0\n\
         population best none\n\
         population median none\n\
         population worst none\n\
         population mean none\n\
         champion none\n\
         improved false\n\
         stagnant 1\n\
         next batch 5\n"
    );
}
