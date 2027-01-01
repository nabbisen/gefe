//! What holds for every public type of the crate.

use core::cell::Cell;
use core::marker::PhantomData;
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

use gefe_core::{BatchCounts, ChampionSummary, GenerationReport, PopulationSummary};
use gefe_core::{ConfigError, Key, Probability, Purpose, Rng, RootKey, Seed};
use gefe_core::{Direction, Evaluation, Fault, FaultCounts, Fitness, Id, Individual, Mapped};
use gefe_core::{Objective, Objectives, OneObjective, ProtocolError, Rank, Ranking, RankingView};
use gefe_core::{Select, Status, StopReason, Ties, minimize};

/// Asks the compiler whether a type can be cloned, copied, sent or shared,
/// without a build that fails: the constants of the type itself are found first where the
/// type has the trait, and those of `Otherwise` where it has not.
struct Asked<T>(PhantomData<T>);

trait Otherwise {
    const CLONE: bool = false;
    const COPY: bool = false;
    const SEND: bool = false;
    const SYNC: bool = false;
    const PARTIAL_ORD: bool = false;
    const ORD: bool = false;
}

impl<T> Otherwise for Asked<T> {}

impl<T: Clone> Asked<T> {
    const CLONE: bool = true;
}

impl<T: Copy> Asked<T> {
    const COPY: bool = true;
}

impl<T: Send> Asked<T> {
    const SEND: bool = true;
}

impl<T: Sync> Asked<T> {
    const SYNC: bool = true;
}

impl<T: PartialOrd> Asked<T> {
    const PARTIAL_ORD: bool = true;
}

impl<T: Ord> Asked<T> {
    const ORD: bool = true;
}

/// A root key, a key and a stream can be neither cloned nor copied: one that
/// could be would give the same numbers in two places without a word.
// trace: REP-03
#[test]
fn a_root_key_a_key_and_a_stream_are_neither_cloned_nor_copied() {
    // (the type, whether it can be cloned, whether it can be copied)
    let asked = [
        // The question sees what it should see.
        ("Seed", Asked::<Seed>::CLONE, Asked::<Seed>::COPY),
        ("Purpose", Asked::<Purpose>::CLONE, Asked::<Purpose>::COPY),
        (
            "ConfigError",
            Asked::<ConfigError>::CLONE,
            Asked::<ConfigError>::COPY,
        ),
        ("RootKey", Asked::<RootKey>::CLONE, Asked::<RootKey>::COPY),
        ("Key", Asked::<Key>::CLONE, Asked::<Key>::COPY),
        ("Rng", Asked::<Rng>::CLONE, Asked::<Rng>::COPY),
    ];
    let expected = [
        ("Seed", true, true),
        ("Purpose", true, true),
        ("ConfigError", true, false),
        ("RootKey", false, false),
        ("Key", false, false),
        ("Rng", false, false),
    ];
    assert_eq!(asked, expected);
}

fn is_send_and_sync<T: Send + Sync>() {}

fn can_be_printed<T: core::fmt::Debug>() {}

/// Every public type can be sent to another thread and shared between
/// threads: none holds a shared pointer or a cell. Each unit adds its types.
#[test]
fn every_public_type_is_send_and_sync() {
    is_send_and_sync::<Seed>();
    is_send_and_sync::<RootKey>();
    is_send_and_sync::<Purpose>();
    is_send_and_sync::<Key>();
    is_send_and_sync::<Rng>();
    is_send_and_sync::<Probability>();
    is_send_and_sync::<ConfigError>();
    is_send_and_sync::<ProtocolError>();
    is_send_and_sync::<Direction>();
    is_send_and_sync::<Objective>();
    is_send_and_sync::<Objectives>();
    is_send_and_sync::<Fitness>();
    is_send_and_sync::<Evaluation>();
    is_send_and_sync::<Ties>();
    is_send_and_sync::<Fault>();
    is_send_and_sync::<FaultCounts>();
    is_send_and_sync::<Id>();
    is_send_and_sync::<Rank<'_>>();
    is_send_and_sync::<BatchCounts>();
    is_send_and_sync::<GenerationReport>();
    is_send_and_sync::<PopulationSummary>();
    is_send_and_sync::<ChampionSummary>();
    is_send_and_sync::<StopReason>();
    is_send_and_sync::<Status>();
    // A type with a parameter, with a parameter that is both.
    is_send_and_sync::<Individual<Vec<f64>>>();
    is_send_and_sync::<Ranking<Vec<f64>>>();
    is_send_and_sync::<OneObjective<fn(&f64) -> f64>>();
    is_send_and_sync::<Mapped<u8, OneObjective<fn(&f64) -> f64>>>();
}

/// The one exception: a view of a ranking is neither sent nor shared. It
/// lives inside one call, and reads a ranking of genotypes whose type it
/// does not know, so it cannot promise what that type has not.
#[test]
fn a_view_of_a_ranking_is_neither_sent_nor_shared_and_a_rank_is_both() {
    // (the type, whether it can be sent, whether it can be shared)
    let asked = [
        (
            "RankingView",
            Asked::<RankingView<'_>>::SEND,
            Asked::<RankingView<'_>>::SYNC,
        ),
        ("Rank", Asked::<Rank<'_>>::SEND, Asked::<Rank<'_>>::SYNC),
        // The question sees what it should see: a type with a parameter is
        // what its parameter is.
        (
            "Individual<Rc<u8>>",
            Asked::<Individual<Rc<u8>>>::SEND,
            Asked::<Individual<Rc<u8>>>::SYNC,
        ),
        (
            "Ranking<Cell<u8>>",
            Asked::<Ranking<Cell<u8>>>::SEND,
            Asked::<Ranking<Cell<u8>>>::SYNC,
        ),
        (
            "Ranking<u8>",
            Asked::<Ranking<u8>>::SEND,
            Asked::<Ranking<u8>>::SYNC,
        ),
    ];
    let expected = [
        ("RankingView", false, false),
        ("Rank", true, true),
        ("Individual<Rc<u8>>", false, false),
        ("Ranking<Cell<u8>>", true, false),
        ("Ranking<u8>", true, true),
    ];
    assert_eq!(asked, expected);
}

/// A fitness and a rank have no ordering of the standard kind. With one,
/// `a < b` would compare two fitnesses as if every objective were minimized,
/// and the larger of two ranks, which is the worse one, would read as the
/// better.
// trace: ENG-11
#[test]
fn a_fitness_and_a_rank_have_no_ordering_of_the_standard_kind() {
    // (the type, whether two of it compare with `<`, whether it has `max`)
    let asked = [
        (
            "Fitness",
            Asked::<Fitness>::PARTIAL_ORD,
            Asked::<Fitness>::ORD,
        ),
        (
            "Rank",
            Asked::<Rank<'_>>::PARTIAL_ORD,
            Asked::<Rank<'_>>::ORD,
        ),
        (
            "Evaluation",
            Asked::<Evaluation>::PARTIAL_ORD,
            Asked::<Evaluation>::ORD,
        ),
        (
            "Individual<u8>",
            Asked::<Individual<u8>>::PARTIAL_ORD,
            Asked::<Individual<u8>>::ORD,
        ),
        // The question sees what it should see.
        ("Id", Asked::<Id>::PARTIAL_ORD, Asked::<Id>::ORD),
        ("f64", Asked::<f64>::PARTIAL_ORD, Asked::<f64>::ORD),
    ];
    let expected = [
        ("Fitness", false, false),
        ("Rank", false, false),
        ("Evaluation", false, false),
        ("Individual<u8>", false, false),
        ("Id", true, true),
        ("f64", true, false),
    ];
    assert_eq!(asked, expected);
}

/// Which types of the vocabulary are copied, which are cloned, and which
/// are neither.
#[test]
fn the_types_of_the_vocabulary_are_copied_or_cloned_as_the_design_says() {
    type Function = fn(&f64) -> f64;
    // (the type, whether it can be cloned, whether it can be copied)
    let asked = [
        ("Id", Asked::<Id>::CLONE, Asked::<Id>::COPY),
        (
            "Direction",
            Asked::<Direction>::CLONE,
            Asked::<Direction>::COPY,
        ),
        ("Ties", Asked::<Ties>::CLONE, Asked::<Ties>::COPY),
        ("Fault", Asked::<Fault>::CLONE, Asked::<Fault>::COPY),
        ("Rank", Asked::<Rank<'_>>::CLONE, Asked::<Rank<'_>>::COPY),
        (
            "Objective",
            Asked::<Objective>::CLONE,
            Asked::<Objective>::COPY,
        ),
        (
            "Objectives",
            Asked::<Objectives>::CLONE,
            Asked::<Objectives>::COPY,
        ),
        ("Fitness", Asked::<Fitness>::CLONE, Asked::<Fitness>::COPY),
        (
            "FaultCounts",
            Asked::<FaultCounts>::CLONE,
            Asked::<FaultCounts>::COPY,
        ),
        (
            "ProtocolError",
            Asked::<ProtocolError>::CLONE,
            Asked::<ProtocolError>::COPY,
        ),
        (
            "Individual<u8>",
            Asked::<Individual<u8>>::CLONE,
            Asked::<Individual<u8>>::COPY,
        ),
        (
            "Ranking<u8>",
            Asked::<Ranking<u8>>::CLONE,
            Asked::<Ranking<u8>>::COPY,
        ),
        (
            "OneObjective",
            Asked::<OneObjective<Function>>::CLONE,
            Asked::<OneObjective<Function>>::COPY,
        ),
        (
            "Mapped",
            Asked::<Mapped<u8, u8>>::CLONE,
            Asked::<Mapped<u8, u8>>::COPY,
        ),
        (
            "RankingView",
            Asked::<RankingView<'_>>::CLONE,
            Asked::<RankingView<'_>>::COPY,
        ),
    ];
    let expected = [
        ("Id", true, true),
        ("Direction", true, true),
        ("Ties", true, true),
        ("Fault", true, true),
        ("Rank", true, true),
        ("Objective", true, false),
        ("Objectives", true, false),
        ("Fitness", true, false),
        ("FaultCounts", true, false),
        ("ProtocolError", true, false),
        ("Individual<u8>", true, false),
        ("Ranking<u8>", true, false),
        ("OneObjective", true, false),
        ("Mapped", true, false),
        ("RankingView", false, false),
    ];
    assert_eq!(asked, expected);
}

/// The types of the protocol: a stop reason and a status are copied, and the
/// counts of a batch and the reports are cloned.
#[test]
fn the_types_of_the_protocol_are_copied_or_cloned_as_the_design_says() {
    // (the type, whether it can be cloned, whether it can be copied)
    let asked = [
        (
            "StopReason",
            Asked::<StopReason>::CLONE,
            Asked::<StopReason>::COPY,
        ),
        ("Status", Asked::<Status>::CLONE, Asked::<Status>::COPY),
        (
            "BatchCounts",
            Asked::<BatchCounts>::CLONE,
            Asked::<BatchCounts>::COPY,
        ),
        (
            "GenerationReport",
            Asked::<GenerationReport>::CLONE,
            Asked::<GenerationReport>::COPY,
        ),
        (
            "PopulationSummary",
            Asked::<PopulationSummary>::CLONE,
            Asked::<PopulationSummary>::COPY,
        ),
        (
            "ChampionSummary",
            Asked::<ChampionSummary>::CLONE,
            Asked::<ChampionSummary>::COPY,
        ),
    ];
    let expected = [
        ("StopReason", true, true),
        ("Status", true, true),
        ("BatchCounts", true, false),
        ("GenerationReport", true, false),
        ("PopulationSummary", true, false),
        ("ChampionSummary", true, false),
    ];
    assert_eq!(asked, expected);
}

#[test]
fn every_public_type_can_be_printed_in_a_message() {
    can_be_printed::<BatchCounts>();
    can_be_printed::<GenerationReport>();
    can_be_printed::<PopulationSummary>();
    can_be_printed::<ChampionSummary>();
    can_be_printed::<StopReason>();
    can_be_printed::<Status>();
    can_be_printed::<Seed>();
    can_be_printed::<RootKey>();
    can_be_printed::<Purpose>();
    can_be_printed::<Key>();
    can_be_printed::<Rng>();
    can_be_printed::<Probability>();
    can_be_printed::<ConfigError>();
    can_be_printed::<ProtocolError>();
    can_be_printed::<Direction>();
    can_be_printed::<Objective>();
    can_be_printed::<Objectives>();
    can_be_printed::<Fitness>();
    can_be_printed::<Ties>();
    can_be_printed::<Fault>();
    can_be_printed::<FaultCounts>();
    can_be_printed::<Id>();
    can_be_printed::<Rank<'_>>();
    can_be_printed::<RankingView<'_>>();
    can_be_printed::<Individual<Vec<f64>>>();
    can_be_printed::<Ranking<Vec<f64>>>();
    can_be_printed::<Mapped<u8, u8>>();
    // Whatever its function is: a closure cannot be printed itself.
    fn printed<T: core::fmt::Debug>(_: &T) {}
    printed(&minimize(|x: &f64| *x));
}

/// What another crate can do: a root key from a seed, the key of a purpose,
/// its children, and one stream of each key. The same path gives the same
/// numbers, and two purposes give two streams.
// trace: REP-03 REP-11
#[test]
fn a_stream_is_made_from_a_seed_by_a_purpose_and_labels() {
    let first = |purpose| {
        RootKey::from_seed(Seed(42))
            .for_purpose(purpose)
            .derive(3)
            .derive(5)
            .stream()
            .next_u64()
    };
    assert_eq!(first(Purpose::Caller), first(Purpose::Caller));
    assert_ne!(first(Purpose::Caller), first(Purpose::Variation));
    assert_ne!(first(Purpose::Caller), first(Purpose::Initialization));
}

/// A purpose and a seed can be compared, and each is a key of a sorted map
/// and a member of a hashed set: a caller that keeps one stream for each
/// purpose, or one result for each seed, needs that.
#[test]
fn a_purpose_and_a_seed_are_keys_of_a_map() {
    let purpose = Purpose::Caller;
    let copy = purpose;
    assert_eq!(purpose, copy);
    assert_ne!(Purpose::Caller, Purpose::Variation);
    assert!(Purpose::Initialization < Purpose::Variation);
    assert!(Seed(1) < Seed(2));

    let mut streams = BTreeMap::new();
    for purpose in [Purpose::Variation, Purpose::Caller, Purpose::Initialization] {
        streams.insert(
            purpose,
            RootKey::from_seed(Seed(42)).for_purpose(purpose).stream(),
        );
    }
    let sorted: Vec<Purpose> = streams.keys().copied().collect();
    assert_eq!(
        sorted,
        [Purpose::Initialization, Purpose::Variation, Purpose::Caller]
    );

    let purposes: HashSet<Purpose> = [Purpose::Caller, Purpose::Caller, Purpose::DataSplit].into();
    assert_eq!(purposes.len(), 2);
    let seeds: HashSet<Seed> = [Seed(7), Seed(7), Seed(8)].into();
    assert_eq!(seeds.len(), 2);
    let by_seed: BTreeMap<Seed, u8> = [(Seed(9), 1), (Seed(3), 2)].into();
    assert_eq!(by_seed.keys().next(), Some(&Seed(3)));
}

/// A purpose as a number is its label, also from another crate: the number
/// of a variant is written out, and is not its place in the list.
// trace: REP-10
#[test]
fn a_purpose_as_a_number_is_its_label() {
    assert_eq!(Purpose::Initialization as u64, 1);
    assert_eq!(Purpose::Variation as u64, 2);
    assert_eq!(Purpose::DataSplit as u64, 3);
    assert_eq!(Purpose::Caller as u64, 4);
    assert_eq!(Purpose::DomainPoints as u64, 5);
    assert_eq!(Purpose::TestVectors as u64, 6);
    assert_eq!(Purpose::CheckSample as u64, 7);
}

/// What a search of a caller's own does with the vocabulary, from another
/// crate: objectives, individuals with identifiers of its own, a ranking, a
/// selection of its own, and the errors that it raises.
// trace: ARC-05 API-06
#[test]
fn a_search_of_a_callers_own_can_be_written_with_the_public_items() {
    /// The worse of two drawn ranks.
    struct WorseOfTwo;

    impl Select for WorseOfTwo {
        fn select<'v>(&self, view: &RankingView<'v>, rng: &mut Rng) -> Rank<'v> {
            let (a, b) = (view.draw(rng), view.draw(rng));
            if a.ranks_before(&b) { b } else { a }
        }
    }

    let evaluator = minimize(|genotype: &Vec<f64>| genotype.iter().map(|x| x * x).sum());
    let objectives = gefe_core::Evaluate::objectives(&evaluator);
    let genotypes = [vec![3.0, 4.0], vec![0.0, 1.0], vec![f64::MAX, f64::MAX]];
    let individuals: Vec<Individual<Vec<f64>>> = genotypes
        .into_iter()
        .zip(0..)
        .map(|(genotype, number)| {
            let evaluation = gefe_core::Evaluate::evaluate(&evaluator, &genotype);
            Individual::new(Id::new(number), 0, &[], genotype, evaluation)
        })
        .collect();
    let ranking = Ranking::sort(&objectives, Ties::Older, individuals);
    let order: Vec<u64> = ranking
        .as_slice()
        .iter()
        .map(|individual| individual.id().get())
        .collect();
    assert_eq!(order, [1, 0, 2]);
    assert_eq!(ranking.as_slice()[2].evaluation(), &Err(Fault::Undefined));

    let mut rng = RootKey::from_seed(Seed(4))
        .for_purpose(Purpose::Caller)
        .stream();
    let parent = ranking.choose(&WorseOfTwo, &mut rng);
    assert!(parent.is_some());

    // The errors that such a search raises, and how they are read.
    let error = ProtocolError::batch_size(3, 2);
    assert!(matches!(
        error,
        ProtocolError::BatchSize {
            expected: 3,
            got: 2,
            ..
        }
    ));
    assert!(matches!(
        ProtocolError::nothing_asked(),
        ProtocolError::NothingAsked { .. }
    ));
}
