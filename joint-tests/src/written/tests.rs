//! The text is held against text that is written here by hand, from values
//! that follow from the run itself: the pinned files rest on it, and a value
//! that the text left out would be left out of them too.

use gefe_core::{Evaluate, Seed, Ties, minimize, step};
use gefe_engine::{Config, Engine, MutateOnly, Scheme, Tournament};
use gefe_ga::BitSpace;

use super::{Written, champion_text, report_text};

#[test]
fn a_genotype_is_written_bit_for_bit() {
    assert_eq!(vec![true, false, true].written(), "101");
    assert_eq!(
        vec![1.0, -2.0, 0.0, -0.0].written(),
        "3ff0000000000000 c000000000000000 0000000000000000 8000000000000000"
    );
}

// Three candidates, each of the value 2, under `Ties::Older`: the champion is
// the first, with the identifier 0, born in generation 0 without parents.
// trace: VER-22
#[test]
fn a_champion_and_a_report_give_every_value() {
    let space = BitSpace::new(4).unwrap();
    let evaluator = minimize(|_: &Vec<bool>| 2.0);
    let mut engine = Engine::new(
        Config::new(3, Scheme::Generational { elites: 1 }, Ties::Older),
        evaluator.objectives(),
        Seed(1),
        space.initializer(),
        Tournament::new(1).unwrap(),
        MutateOnly::new(space.flip(gefe_core::Probability::ZERO)),
    )
    .unwrap();
    assert_eq!(champion_text::<Vec<bool>>(None), "champion none\n");
    let report = step(&mut engine, &evaluator).unwrap();

    let champion = gefe_core::Search::champion(&engine).unwrap();
    assert_eq!(
        champion_text(Some(champion)),
        format!(
            "champion 0\nborn 0\nparents\ngenotype {}\nfitness 4000000000000000\n",
            champion.genotype().written()
        )
    );
    assert_eq!(
        report_text(&report),
        "generation 0\n\
         direction minimize\n\
         evaluations 3\n\
         batch evaluated 3\n\
         batch valid 3\n\
         batch faults mapping 0 undefined 0 budget 0 limit 0 infeasible 0\n\
         batch best 4000000000000000\n\
         population valid 3\n\
         population distinct 1\n\
         population best 4000000000000000\n\
         population median 4000000000000000\n\
         population worst 4000000000000000\n\
         population mean 4000000000000000\n\
         champion id 0\n\
         champion fitness 4000000000000000\n\
         champion value 4000000000000000\n\
         improved true\n\
         stagnant 0\n\
         next batch 2\n"
    );
}
