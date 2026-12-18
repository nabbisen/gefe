//! What holds for every public type of the crate.

use core::marker::PhantomData;
use std::rc::Rc;

use gefe_core::{
    Collect, Crossover, Individual, Init, Mutate, Objective, Objectives, Probability, Rng, Search,
    Seed, Ties,
};
use gefe_engine::{Config, Cross, Engine, Limits, MutateOnly, Scheme, Tournament};

/// Asks the compiler whether a type can be cloned, copied, sent or shared,
/// or promises a total equality, without a build that fails: the constants of the type itself are found first where the
/// type has the trait, and those of `Otherwise` where it has not.
struct Asked<T>(PhantomData<T>);

trait Otherwise {
    const CLONE: bool = false;
    const COPY: bool = false;
    const EQ: bool = false;
    const SEND: bool = false;
    const SYNC: bool = false;
}

impl<T> Otherwise for Asked<T> {}

impl<T: Clone> Asked<T> {
    const CLONE: bool = true;
}

impl<T: Copy> Asked<T> {
    const COPY: bool = true;
}

impl<T: Eq> Asked<T> {
    const EQ: bool = true;
}

impl<T: Send> Asked<T> {
    const SEND: bool = true;
}

impl<T: Sync> Asked<T> {
    const SYNC: bool = true;
}

fn is_send_and_sync<T: Send + Sync>() {}

fn can_be_printed<T: core::fmt::Debug>() {}

fn can_be_compared<T: PartialEq>() {}

/// Parts that are sent and shared, and can be printed.
#[derive(Debug, Clone)]
struct Part;

impl Init<Vec<f64>> for Part {
    fn init(&self, _rng: &mut Rng) -> Vec<f64> {
        Vec::new()
    }
}

impl Crossover<Vec<f64>> for Part {
    fn crossover(&self, a: &Vec<f64>, _b: &Vec<f64>, _rng: &mut Rng) -> Vec<f64> {
        a.clone()
    }
}

impl Mutate<Vec<f64>> for Part {
    fn mutate(&self, _genotype: &mut Vec<f64>, _rng: &mut Rng) {}
}

impl Collect<Vec<f64>> for Part {
    fn offer(&mut self, _individual: &Individual<Vec<f64>>) {}
}

/// A part that is neither sent nor shared, cannot be printed and cannot be
/// copied, and a genotype of the same kind.
struct Local(Rc<u8>);

#[derive(Clone)]
struct LocalGenes(Rc<u8>);

impl Init<LocalGenes> for Local {
    fn init(&self, _rng: &mut Rng) -> LocalGenes {
        LocalGenes(Rc::clone(&self.0))
    }
}

impl Mutate<LocalGenes> for Local {
    fn mutate(&self, _genotype: &mut LocalGenes, _rng: &mut Rng) {}
}

impl Collect<LocalGenes> for Local {
    fn offer(&mut self, _individual: &Individual<LocalGenes>) {}
}

type Standard = Engine<Vec<f64>, Part, Tournament, Cross<Part, Part>, Part>;
type OfLocalParts = Engine<LocalGenes, Local, Tournament, MutateOnly<Local>, Local>;

/// Every public type can be sent to another thread and shared between
/// threads: none holds a shared pointer or a cell. A type with parameters
/// is both where its parameters are.
#[test]
fn every_public_type_is_send_and_sync() {
    is_send_and_sync::<Config>();
    is_send_and_sync::<Scheme>();
    is_send_and_sync::<Tournament>();
    is_send_and_sync::<Limits>();
    // Types with parameters, with parameters that are both.
    is_send_and_sync::<Cross<Part, Part>>();
    is_send_and_sync::<MutateOnly<Part>>();
    is_send_and_sync::<Standard>();
    is_send_and_sync::<Engine<Vec<f64>, Part, Tournament, MutateOnly<Part>>>();
}

/// An engine promises nothing that its parts and its genotype do not: with
/// a part that is neither sent nor shared, it is neither.
#[test]
fn an_engine_of_parts_that_are_not_sent_is_not_sent() {
    // (the type, whether it can be sent, whether it can be shared)
    let asked = [
        // The question sees what it should see.
        (
            "an engine of standard parts",
            Asked::<Standard>::SEND,
            Asked::<Standard>::SYNC,
        ),
        (
            "an engine of local parts",
            Asked::<OfLocalParts>::SEND,
            Asked::<OfLocalParts>::SYNC,
        ),
        (
            "a variation of a local part",
            Asked::<MutateOnly<Local>>::SEND,
            Asked::<MutateOnly<Local>>::SYNC,
        ),
    ];
    let expected = [
        ("an engine of standard parts", true, true),
        ("an engine of local parts", false, false),
        ("a variation of a local part", false, false),
    ];
    assert_eq!(asked, expected);
}

#[test]
fn the_public_types_are_copied_or_cloned_as_the_design_says() {
    // (the type, whether it can be cloned, whether it can be copied)
    let asked = [
        // A type that is copied, so that the question can be answered with
        // yes.
        ("Ties", Asked::<Ties>::CLONE, Asked::<Ties>::COPY),
        // Settings are cloned, and not copied: a later version can give
        // them a field that cannot be.
        ("Config", Asked::<Config>::CLONE, Asked::<Config>::COPY),
        ("Scheme", Asked::<Scheme>::CLONE, Asked::<Scheme>::COPY),
        (
            "Tournament",
            Asked::<Tournament>::CLONE,
            Asked::<Tournament>::COPY,
        ),
        // Limits are cloned, and not copied: they are built step by step,
        // and a copy that is made without a word could be the one that
        // lacks a step.
        ("Limits", Asked::<Limits>::CLONE, Asked::<Limits>::COPY),
        // A variation is cloned where its parts are, and never copied.
        (
            "Cross<Part, Part>",
            Asked::<Cross<Part, Part>>::CLONE,
            Asked::<Cross<Part, Part>>::COPY,
        ),
        (
            "MutateOnly<Part>",
            Asked::<MutateOnly<Part>>::CLONE,
            Asked::<MutateOnly<Part>>::COPY,
        ),
        (
            "MutateOnly<Local>",
            Asked::<MutateOnly<Local>>::CLONE,
            Asked::<MutateOnly<Local>>::COPY,
        ),
        // An engine is one run. It is not cloned: two engines that draw
        // from the same streams would be the same run twice.
        (
            "an engine of standard parts",
            Asked::<Standard>::CLONE,
            Asked::<Standard>::COPY,
        ),
        (
            "an engine of local parts",
            Asked::<OfLocalParts>::CLONE,
            Asked::<OfLocalParts>::COPY,
        ),
    ];
    let expected = [
        ("Ties", true, true),
        ("Config", true, false),
        ("Scheme", true, false),
        ("Tournament", true, false),
        ("Limits", true, false),
        ("Cross<Part, Part>", true, false),
        ("MutateOnly<Part>", true, false),
        ("MutateOnly<Local>", false, false),
        ("an engine of standard parts", false, false),
        ("an engine of local parts", false, false),
    ];
    assert_eq!(asked, expected);
}

/// The settings are compared, and promise no more: `PartialEq`, and not
/// `Eq`, which a later field such as a rate could not keep.
#[test]
fn the_settings_are_compared_and_promise_no_total_equality() {
    can_be_compared::<Config>();
    can_be_compared::<Scheme>();
    can_be_compared::<Tournament>();
    can_be_compared::<Limits>();
    let asked = [
        // A type that promises it, so that the question can be answered
        // with yes.
        ("Ties", Asked::<Ties>::EQ),
        ("Config", Asked::<Config>::EQ),
        ("Scheme", Asked::<Scheme>::EQ),
        ("Tournament", Asked::<Tournament>::EQ),
        ("Limits", Asked::<Limits>::EQ),
    ];
    let expected = [
        ("Ties", true),
        ("Config", false),
        ("Scheme", false),
        ("Tournament", false),
        ("Limits", false),
    ];
    assert_eq!(asked, expected);
}

/// Every public type can be printed in a message. An engine can be printed
/// whatever its parts are: it prints its settings and its counters.
#[test]
fn every_public_type_can_be_printed_in_a_message() {
    can_be_printed::<Config>();
    can_be_printed::<Scheme>();
    can_be_printed::<Tournament>();
    can_be_printed::<Limits>();
    can_be_printed::<Cross<Part, Part>>();
    can_be_printed::<MutateOnly<Part>>();
    can_be_printed::<Standard>();
    can_be_printed::<OfLocalParts>();
}

/// The settings are open to later additions: code outside the crate
/// builds a configuration with `Config::new`, reads its fields, and has an
/// arm for the schemes that it does not know.
#[test]
fn the_settings_are_built_and_read_from_outside_the_crate() {
    let mut config = Config::new(10, Scheme::Plus { offspring: 5 }, Ties::Newer);
    config.population = 12;
    assert_eq!((config.population, config.ties), (12, Ties::Newer));
    let offspring = match config.scheme {
        Scheme::Generational { elites } => config.population - elites,
        Scheme::Plus { offspring } | Scheme::Comma { offspring } => offspring,
        _ => 0,
    };
    assert_eq!(offspring, 5);
}

/// An engine of parts of a caller's own is built and driven with the
/// public items alone, also behind a pointer to a search of any kind.
// trace: ARC-05 ENG-04
#[test]
fn an_engine_of_a_callers_own_parts_is_a_search_of_any_genotype() {
    let objectives = Objectives::single(Objective::minimize("error").unwrap());
    let config = Config::new(3, Scheme::Generational { elites: 1 }, Ties::Older);
    let local = || Local(Rc::new(0));
    let engine = Engine::with_collector(
        config.clone(),
        objectives.clone(),
        Seed(1),
        local(),
        Tournament::new(2).unwrap(),
        MutateOnly::new(local()),
        local(),
    )
    .unwrap();
    let mut search: Box<dyn Search<Genotype = LocalGenes>> = Box::new(engine);
    assert_eq!(search.ask().len(), 3);
    assert!(search.ask().iter().all(|genes| *genes.0 == 0));
    assert_eq!(search.objectives(), &objectives);

    // The same engine type over another genotype, with a crossover.
    let chance = Probability::new(0.5).unwrap();
    let mut numbers: Standard = Engine::with_collector(
        config,
        objectives,
        Seed(1),
        Part,
        Tournament::new(2).unwrap(),
        Cross::new(Part, chance, Part),
        Part,
    )
    .unwrap();
    assert_eq!(numbers.ask().len(), 3);
}
