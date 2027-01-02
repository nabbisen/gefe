use core::cell::Cell;
use std::boxed::Box;
use std::vec::Vec;

use proptest::prelude::{Strategy, prop_assert_eq};

use super::{
    Collect, Crossover, Evaluate, Init, Mapped, Mapping, Mutate, Select, Vary, maximize, minimize,
};
use crate::generators::{at_least, count, fault};
use crate::property_config::check;
use crate::{Direction, Evaluation, Fault, Fitness, Id, Individual, Objective, Objectives};
use crate::{Purpose, Rank, Ranking, RankingView, Rng, RootKey, Seed, Ties};

fn stream_of(seed: u64) -> Rng {
    RootKey::from_seed(Seed(seed))
        .for_purpose(Purpose::Caller)
        .stream()
}

// ---------------------------------------------------------------------------
// Small parts of each kind

/// A genotype of three numbers below ten.
struct Digits;

impl Init<Vec<u64>> for Digits {
    fn init(&self, rng: &mut Rng) -> Vec<u64> {
        (0..3)
            .map(|_| rng.below(core::num::NonZeroU64::new(10).unwrap()))
            .collect()
    }
}

/// The first half of one and the second half of the other.
struct Halves;

impl Crossover<Vec<u64>> for Halves {
    fn crossover(&self, a: &Vec<u64>, b: &Vec<u64>, _rng: &mut Rng) -> Vec<u64> {
        let half = a.len() / 2;
        a.iter()
            .take(half)
            .chain(b.iter().skip(half))
            .copied()
            .collect()
    }
}

/// Sets one position to a drawn number.
struct OnePosition;

impl Mutate<[u64]> for OnePosition {
    fn mutate(&self, genotype: &mut [u64], rng: &mut Rng) {
        if let Some(len) = core::num::NonZeroUsize::new(genotype.len()) {
            let position = rng.index(len);
            genotype[position] = rng.next_u64() % 10;
        }
    }
}

/// The sum of the parents, position by position.
struct Sum(usize);

impl Vary<Vec<u64>> for Sum {
    fn parents(&self) -> usize {
        self.0
    }

    fn vary(&self, first: &Vec<u64>, others: &[&Vec<u64>], _rng: &mut Rng) -> Vec<u64> {
        let mut child = std::vec![0; 3];
        for parent in core::iter::once(&first).chain(others) {
            for (sum, value) in child.iter_mut().zip(parent.iter()) {
                *sum += value;
            }
        }
        child
    }
}

/// The digits as one number, and none for an empty genotype.
struct Decimal;

impl Mapping<[u64]> for Decimal {
    type Phenotype = u64;

    fn phenotype(&self, genotype: &[u64]) -> Result<u64, Fault> {
        if genotype.is_empty() {
            return Err(Fault::Mapping);
        }
        Ok(genotype.iter().fold(0, |number, digit| number * 10 + digit))
    }
}

/// The best rank, and counts how often it was asked.
struct Best(Cell<u32>);

impl Select for Best {
    fn select<'v>(&self, view: &RankingView<'v>, _rng: &mut Rng) -> Rank<'v> {
        self.0.set(self.0.get() + 1);
        view.best()
    }
}

/// Keeps the identifiers that it was offered.
struct Seen(Vec<Id>);

impl<G> Collect<G> for Seen {
    fn offer(&mut self, individual: &Individual<G>) {
        self.0.push(individual.id());
    }
}

/// A collector that writes into a list that the test still holds.
struct Into<'a>(&'a mut Vec<Id>);

impl<G> Collect<G> for Into<'_> {
    fn offer(&mut self, individual: &Individual<G>) {
        self.0.push(individual.id());
    }
}

fn three_ranked() -> Ranking<char> {
    let objectives = Objectives::single(Objective::minimize("error").unwrap());
    let individuals = [(0, 'a', 3.0), (1, 'b', 1.0), (2, 'c', 2.0)]
        .into_iter()
        .map(|(id, genotype, error)| {
            Individual::new(Id::new(id), 0, &[], genotype, Fitness::new(&[error]))
        })
        .collect();
    Ranking::sort(&objectives, Ties::Older, individuals)
}

// ---------------------------------------------------------------------------
// The helpers

// trace: EVL-07 ENG-10
#[test]
fn minimize_and_maximize_name_their_objective_fitness_in_their_direction() {
    let smallest = minimize(|x: &f64| *x);
    let largest = maximize(|x: &f64| *x);
    for (objectives, direction) in [
        (smallest.objectives(), Direction::Minimize),
        (largest.objectives(), Direction::Maximize),
    ] {
        assert_eq!(objectives.len().get(), 1);
        assert_eq!(objectives.first().name(), "fitness");
        assert_eq!(objectives.first().direction(), direction);
    }
    // The same list every time.
    assert_eq!(smallest.objectives(), smallest.objectives());
    assert_eq!(
        smallest.objectives(),
        Objectives::single(Objective::minimize("fitness").unwrap())
    );
    assert_eq!(
        largest.objectives(),
        Objectives::single(Objective::maximize("fitness").unwrap())
    );
}

// trace: EVL-07
#[test]
fn a_function_is_an_evaluator_of_what_it_takes() {
    // A closure, one that captures, a function by its name, and a candidate without a size.
    let offset = 2.5;
    let shifted = minimize(move |x: &f64| *x + offset);
    assert_eq!(shifted.evaluate(&1.0), Fitness::new(&[3.5]));

    fn length(text: &str) -> f64 {
        f64::from(u32::try_from(text.len()).unwrap())
    }
    let longest = maximize(length);
    assert_eq!(longest.evaluate("four"), Fitness::new(&[4.0]));

    let total = minimize(|values: &[f64]| values.iter().sum());
    assert_eq!(total.evaluate(&[1.0, 2.0, 4.0][..]), Fitness::new(&[7.0]));
    // The result is one value, and a negative zero becomes a positive one.
    let zero = total.evaluate(&[-0.0][..]).unwrap();
    assert_eq!(zero.values().len(), 1);
    assert_eq!(zero.values()[0].to_bits(), 0.0_f64.to_bits());
}

// trace: EVL-07 ENG-11 SAF-19
#[test]
fn a_result_that_is_not_finite_is_the_fault_undefined() {
    let reciprocal = minimize(|x: &f64| 1.0 / *x);
    assert_eq!(reciprocal.evaluate(&4.0), Fitness::new(&[0.25]));
    assert_eq!(reciprocal.evaluate(&0.0), Err(Fault::Undefined));
    let difference = maximize(|x: &f64| *x - *x);
    assert_eq!(difference.evaluate(&f64::INFINITY), Err(Fault::Undefined));
    assert_eq!(difference.evaluate(&f64::NAN), Err(Fault::Undefined));
    assert_eq!(
        maximize(|x: &f64| *x).evaluate(&f64::NEG_INFINITY),
        Err(Fault::Undefined)
    );
}

#[test]
fn an_evaluator_of_a_function_can_be_copied_and_printed_whatever_the_function_is() {
    let captured = std::vec![1.0, 2.0];
    let evaluator = maximize(move |x: &f64| *x + captured[0]);
    let copy = evaluator.clone();
    assert_eq!(copy.evaluate(&1.0), evaluator.evaluate(&1.0));
    assert_eq!(
        std::format!("{evaluator:?}"),
        "OneObjective { direction: Maximize, .. }"
    );
    assert_eq!(
        std::format!("{:?}", minimize(|x: &f64| *x)),
        "OneObjective { direction: Minimize, .. }"
    );
}

/// An evaluator that counts its calls: a test may, and an evaluator of a
/// search may not.
struct Counted<'a>(&'a Cell<u32>);

impl Evaluate<u64> for Counted<'_> {
    fn objectives(&self) -> Objectives {
        Objectives::single(Objective::maximize("number").unwrap())
    }

    fn evaluate(&self, candidate: &u64) -> Evaluation {
        self.0.set(self.0.get() + 1);
        Fitness::new(&[f64::from(u32::try_from(*candidate).unwrap())])
    }
}

// trace: GP-05 SAF-19
#[test]
fn a_mapped_evaluator_evaluates_the_phenotype_and_has_the_objectives_of_its_evaluator() {
    let calls = Cell::new(0);
    let evaluator = Mapped {
        mapping: Decimal,
        evaluator: Counted(&calls),
    };
    assert_eq!(
        evaluator.objectives(),
        Objectives::single(Objective::maximize("number").unwrap())
    );
    assert_eq!(evaluator.evaluate(&[1, 2, 3][..]), Fitness::new(&[123.0]));
    assert_eq!(calls.get(), 1);
}

// trace: GP-05 SAF-19
#[test]
fn a_failed_mapping_is_the_fault_of_the_candidate_and_the_evaluator_is_not_called() {
    let calls = Cell::new(0);
    let evaluator = Mapped {
        mapping: Decimal,
        evaluator: Counted(&calls),
    };
    assert_eq!(evaluator.evaluate(&[][..]), Err(Fault::Mapping));
    assert_eq!(calls.get(), 0);

    /// A mapping that fails with the fault that it is given.
    struct Fails(Fault);
    impl Mapping<[u64]> for Fails {
        type Phenotype = u64;
        fn phenotype(&self, _genotype: &[u64]) -> Result<u64, Fault> {
            Err(self.0)
        }
    }
    // The fault is the one of the mapping, whatever its kind.
    for fault in [
        Fault::Mapping,
        Fault::Limit,
        Fault::Infeasible,
        Fault::Budget,
        Fault::Undefined,
    ] {
        let evaluator = Mapped {
            mapping: Fails(fault),
            evaluator: Counted(&calls),
        };
        assert_eq!(evaluator.evaluate(&[1][..]), Err(fault));
    }
    assert_eq!(calls.get(), 0);
}

#[test]
fn a_mapped_evaluator_gives_its_parts_back_and_can_be_copied_and_printed() {
    let evaluator = Mapped {
        mapping: 'm',
        evaluator: 'e',
    };
    let copy = evaluator.clone();
    assert_eq!((copy.mapping, copy.evaluator), ('m', 'e'));
    assert_eq!(
        std::format!("{evaluator:?}"),
        "Mapped { mapping: 'm', evaluator: 'e' }"
    );
}

// ---------------------------------------------------------------------------
// References, and `dyn`

// trace: API-06 ARC-05
#[test]
fn a_reference_to_a_part_is_a_part_and_does_the_same() {
    fn made<I: Init<Vec<u64>>>(init: I, seed: u64) -> Vec<u64> {
        init.init(&mut stream_of(seed))
    }
    assert_eq!(made(&Digits, 3), made(Digits, 3));
    // The type is written out where a reference is what is tried.
    assert_eq!(made::<&&Digits>(&&Digits, 3), made(Digits, 3));

    fn crossed<C: Crossover<Vec<u64>>>(crossover: C) -> Vec<u64> {
        crossover.crossover(
            &std::vec![1, 2, 3, 4],
            &std::vec![5, 6, 7, 8],
            &mut stream_of(1),
        )
    }
    assert_eq!(crossed(&Halves), [1, 2, 7, 8]);
    assert_eq!(crossed(&Halves), crossed(Halves));

    // The mutation writes a number below ten, so from 99 every write is
    // seen: a reference that did nothing is told from one that mutates.
    fn mutated<M: Mutate<[u64]>>(mutate: M, seed: u64) -> Vec<u64> {
        let mut genotype = std::vec![99; 6];
        mutate.mutate(&mut genotype, &mut stream_of(seed));
        genotype
    }
    assert_ne!(mutated(OnePosition, 5), [99; 6]);
    // The type is written out where a reference is what is tried.
    assert_eq!(
        mutated::<&OnePosition>(&OnePosition, 5),
        mutated(OnePosition, 5)
    );

    fn varied<V: Vary<Vec<u64>>>(vary: V) -> (usize, Vec<u64>) {
        let parents = [std::vec![1, 2, 3], std::vec![10, 20, 30]];
        (
            vary.parents(),
            vary.vary(&parents[0], &[&parents[1]], &mut stream_of(1)),
        )
    }
    assert_eq!(varied::<&Sum>(&Sum(2)), (2, std::vec![11, 22, 33]));
    assert_eq!(varied::<&Sum>(&Sum(2)), varied(Sum(2)));

    fn mapped<M: Mapping<[u64], Phenotype = u64>>(mapping: M) -> Result<u64, Fault> {
        mapping.phenotype(&[4, 2])
    }
    assert_eq!(mapped(&Decimal), Ok(42));
    assert_eq!(mapped(&Decimal), mapped(Decimal));

    fn evaluated<E: Evaluate<f64>>(evaluator: E) -> (Objectives, Evaluation) {
        (evaluator.objectives(), evaluator.evaluate(&2.0))
    }
    let square = minimize(|x: &f64| *x * *x);
    assert_eq!(
        evaluated(&square),
        (square.objectives(), Fitness::new(&[4.0]))
    );
}

// trace: API-06
#[test]
fn a_reference_to_a_selection_is_a_selection_and_a_collector_is_shared_as_mut() {
    let ranking = three_ranked();
    fn chosen<S: Select>(select: S, ranking: &Ranking<char>) -> char {
        *ranking
            .choose(&select, &mut stream_of(1))
            .unwrap()
            .genotype()
    }
    let best = Best(Cell::new(0));
    assert_eq!(chosen(&best, &ranking), 'b');
    assert_eq!(chosen::<&&Best>(&&best, &ranking), 'b');
    assert_eq!(best.0.get(), 2);

    fn offered<C: Collect<char>>(mut collect: C, ranking: &Ranking<char>) {
        for individual in ranking.as_slice() {
            collect.offer(individual);
        }
    }
    let mut seen = Seen(Vec::new());
    offered(&mut seen, &ranking);
    offered(&mut seen, &ranking);
    let numbers: Vec<u64> = seen.0.iter().map(|id| id.get()).collect();
    assert_eq!(numbers, [1, 2, 0, 1, 2, 0]);
    // The collector that keeps nothing.
    offered((), &ranking);
}

// trace: API-06
#[test]
fn a_boxed_selection_is_used_through_choose() {
    let ranking = three_ranked();
    let boxed: Box<dyn Select> = Box::new(Best(Cell::new(0)));
    let chosen = ranking.choose(&*boxed, &mut stream_of(1));
    assert_eq!(chosen.map(Individual::genotype), Some(&'b'));
    // And the box itself is a selection, where one is taken by its type.
    fn chosen_by<S: Select>(select: S, ranking: &Ranking<char>) -> Option<char> {
        let chosen = ranking.choose(&select, &mut stream_of(1));
        chosen.map(|individual| *individual.genotype())
    }
    assert_eq!(chosen_by(boxed, &ranking), Some('b'));
    // And as a reference to one.
    let by_reference: &dyn Select = &Best(Cell::new(0));
    let chosen = ranking.choose(by_reference, &mut stream_of(1));
    assert_eq!(chosen.map(Individual::genotype), Some(&'b'));
    // The other traits are used as `dyn` too.
    let init: &dyn Init<Vec<u64>> = &Digits;
    assert_eq!(init.init(&mut stream_of(3)).len(), 3);
    let evaluator: Box<dyn Evaluate<f64>> = Box::new(minimize(|x: &f64| *x));
    assert_eq!(evaluator.evaluate(&1.5), Fitness::new(&[1.5]));
    let vary: &dyn Vary<Vec<u64>> = &Sum(1);
    assert_eq!(vary.parents(), 1);
    let mutate: &dyn Mutate<[u64]> = &OnePosition;
    mutate.mutate(&mut [], &mut stream_of(1));
    let crossover: &dyn Crossover<Vec<u64>> = &Halves;
    assert_eq!(
        crossover.crossover(&std::vec![1, 2], &std::vec![3, 4], &mut stream_of(1)),
        [1, 4]
    );
    let mapping: &dyn Mapping<[u64], Phenotype = u64> = &Decimal;
    assert_eq!(mapping.phenotype(&[7]), Ok(7));
    let collect: &mut dyn Collect<char> = &mut Seen(Vec::new());
    collect.offer(&ranking.as_slice()[0]);
}

// trace: API-06
#[test]
fn a_box_of_a_part_is_a_part_and_does_the_same() {
    // Each function takes its part by type, as a search does, and is given
    // a box of a part whose type is not known where it is used.
    fn made<I: Init<Vec<u64>>>(init: I) -> Vec<u64> {
        init.init(&mut stream_of(3))
    }
    let boxed: Box<dyn Init<Vec<u64>>> = Box::new(Digits);
    assert_eq!(made(boxed), made(Digits));

    fn crossed<C: Crossover<Vec<u64>>>(crossover: C) -> Vec<u64> {
        crossover.crossover(&std::vec![1, 2], &std::vec![3, 4], &mut stream_of(1))
    }
    let boxed: Box<dyn Crossover<Vec<u64>>> = Box::new(Halves);
    assert_eq!(crossed(boxed), [1, 4]);

    fn mutated<M: Mutate<[u64]>>(mutate: M) -> [u64; 3] {
        let mut genotype = [1, 2, 3];
        mutate.mutate(&mut genotype, &mut stream_of(5));
        genotype
    }
    let boxed: Box<dyn Mutate<[u64]>> = Box::new(OnePosition);
    assert_eq!(mutated(boxed), mutated(OnePosition));
    assert_ne!(mutated(OnePosition), [1, 2, 3]);

    fn varied<V: Vary<Vec<u64>>>(vary: V) -> (usize, Vec<u64>) {
        let (a, b) = (std::vec![1, 2, 3], std::vec![10, 20, 30]);
        (vary.parents(), vary.vary(&a, &[&b], &mut stream_of(1)))
    }
    let boxed: Box<dyn Vary<Vec<u64>>> = Box::new(Sum(2));
    assert_eq!(varied(boxed), (2, std::vec![11, 22, 33]));

    fn mapped<M: Mapping<[u64], Phenotype = u64>>(mapping: M) -> Result<u64, Fault> {
        mapping.phenotype(&[4, 2])
    }
    let boxed: Box<dyn Mapping<[u64], Phenotype = u64>> = Box::new(Decimal);
    assert_eq!(mapped(boxed), Ok(42));

    fn evaluated<E: Evaluate<f64>>(evaluator: E) -> (Objectives, Evaluation) {
        (evaluator.objectives(), evaluator.evaluate(&2.0))
    }
    let square = minimize(|x: &f64| *x * *x);
    let boxed: Box<dyn Evaluate<f64>> = Box::new(minimize(|x: &f64| *x * *x));
    assert_eq!(
        evaluated(boxed),
        (square.objectives(), Fitness::new(&[4.0]))
    );

    fn offered<C: Collect<char>>(mut collect: C, ranking: &Ranking<char>) -> C {
        for individual in ranking.as_slice() {
            collect.offer(individual);
        }
        collect
    }
    let boxed: Box<Seen> = Box::new(Seen(Vec::new()));
    let seen = offered(boxed, &three_ranked());
    let numbers: Vec<u64> = seen.0.iter().map(|id| id.get()).collect();
    assert_eq!(numbers, [1, 2, 0]);
    // A box of a collector whose type is not known, which is the case that
    // the boxes are for.
    let mut ids = Vec::new();
    let boxed: Box<dyn Collect<char> + '_> = Box::new(Into(&mut ids));
    drop(offered(boxed, &three_ranked()));
    let numbers: Vec<u64> = ids.iter().map(|id| id.get()).collect();
    assert_eq!(numbers, [1, 2, 0]);
}

// ---------------------------------------------------------------------------
// The fault in front

/// A genotype that says what is wrong with it at each of three places: at the
/// mapping of the evaluator in front, at the mapping of the one behind it, and
/// at the evaluator that is reached last.
type Wrong = (Option<Fault>, Option<Fault>, Option<Fault>);

/// Has no phenotype where the first place names a fault.
struct Outer;

impl Mapping<Wrong> for Outer {
    type Phenotype = (Option<Fault>, Option<Fault>);

    fn phenotype(&self, genotype: &Wrong) -> Result<Self::Phenotype, Fault> {
        genotype.0.map_or(Ok((genotype.1, genotype.2)), Err)
    }
}

/// Has no phenotype where the second place names a fault.
struct Inner;

impl Mapping<(Option<Fault>, Option<Fault>)> for Inner {
    type Phenotype = Option<Fault>;

    fn phenotype(
        &self,
        genotype: &(Option<Fault>, Option<Fault>),
    ) -> Result<Self::Phenotype, Fault> {
        genotype.0.map_or(Ok(genotype.1), Err)
    }
}

/// An evaluator that holds no other: it gives the fault that the candidate
/// names, or a fitness, and counts its calls.
struct Last(Cell<u32>);

impl Evaluate<Option<Fault>> for Last {
    fn objectives(&self) -> Objectives {
        Objectives::single(Objective::minimize("error").unwrap())
    }

    fn evaluate(&self, candidate: &Option<Fault>) -> Evaluation {
        self.0.set(self.0.get() + 1);
        candidate.map_or(Fitness::new(&[1.0]), Err)
    }
}

/// Genotypes with a fault at each place in two cases of five, of any kind.
fn wrong() -> impl Strategy<Value = Wrong> {
    let place = || proptest::option::weighted(0.4, fault());
    (place(), place(), place())
}

// trace: EVL-11
#[test]
fn a_fault_in_front_of_a_mapped_evaluator_is_what_it_gives_without_reaching_what_is_behind() {
    check(0x0b00_0001, 2_000, &wrong(), |genotype| {
        let last = Last(Cell::new(0));
        // The evaluator behind the first mapping stands in front of another.
        let evaluator = Mapped {
            mapping: Outer,
            evaluator: Mapped {
                mapping: Inner,
                evaluator: &last,
            },
        };
        let in_front = evaluator.fault_in_front(&genotype);
        prop_assert_eq!(in_front, genotype.0.or(genotype.1));
        prop_assert_eq!(last.0.get(), 0);

        let evaluation = evaluator.evaluate(&genotype);
        if let Some(fault) = in_front {
            prop_assert_eq!(evaluation, Err(fault));
            prop_assert_eq!(last.0.get(), 0);
        } else {
            prop_assert_eq!(evaluation, genotype.2.map_or(Fitness::new(&[1.0]), Err));
            prop_assert_eq!(last.0.get(), 1);
        }
        Ok(())
    });
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_genotypes_makes_some_without_a_phenotype_and_faults_at_each_place() {
    let strategy = wrong();
    at_least(
        count(0x0b00_0002, &strategy, |case| case.0.is_some()),
        690,
        "a genotype without a phenotype",
    );
    at_least(
        count(0x0b00_0003, &strategy, |case| case.0.is_none()),
        1_090,
        "a genotype with a phenotype",
    );
    at_least(
        count(0x0b00_0004, &strategy, |case| {
            case.0.is_none() && case.1.is_some()
        }),
        380,
        "one for which the evaluator behind names a fault in front",
    );
    at_least(
        count(0x0b00_0005, &strategy, |case| {
            case.0.is_none() && case.1.is_none() && case.2.is_some()
        }),
        200,
        "one that reaches the last evaluator, which gives it a fault",
    );
    at_least(
        count(0x0b00_0006, &strategy, |case| {
            case.0.is_none() && case.1.is_none() && case.2.is_none()
        }),
        340,
        "one with a fitness",
    );
}

/// An evaluator that names a fault in front for the odd numbers: what a form
/// that passes the call on has to pass on.
struct Odd;

impl Evaluate<u64> for Odd {
    fn objectives(&self) -> Objectives {
        Objectives::single(Objective::minimize("error").unwrap())
    }

    fn evaluate(&self, candidate: &u64) -> Evaluation {
        self.fault_in_front(candidate)
            .map_or(Fitness::new(&[0.0]), Err)
    }

    fn fault_in_front(&self, candidate: &u64) -> Option<Fault> {
        (!candidate.is_multiple_of(2)).then_some(Fault::Limit)
    }
}

/// What an evaluator of the given form names in front of an odd and of an
/// even number.
fn in_front<E: Evaluate<u64>>(evaluator: E) -> [Option<Fault>; 2] {
    [evaluator.fault_in_front(&3), evaluator.fault_in_front(&4)]
}

// trace: EVL-11
#[test]
fn a_reference_to_an_evaluator_passes_the_fault_in_front_on() {
    assert_eq!(in_front::<&Odd>(&Odd), [Some(Fault::Limit), None]);
}

// trace: EVL-11
#[test]
fn a_box_of_an_evaluator_passes_the_fault_in_front_on() {
    assert_eq!(
        in_front::<Box<Odd>>(Box::new(Odd)),
        [Some(Fault::Limit), None]
    );
}

// trace: EVL-11
#[test]
fn a_box_of_a_trait_object_passes_the_fault_in_front_on() {
    let boxed: Box<dyn Evaluate<u64>> = Box::new(Odd);
    assert_eq!(in_front(boxed), [Some(Fault::Limit), None]);
}

// trace: EVL-11
#[test]
fn an_evaluator_that_holds_no_other_names_no_fault_in_front() {
    // A closure through `minimize` and through `maximize`, also for the
    // candidates that it gives a fault.
    let reciprocal = minimize(|x: &f64| 1.0 / *x);
    assert_eq!(reciprocal.evaluate(&0.0), Err(Fault::Undefined));
    for candidate in [0.0, 1.0, -2.5, f64::NAN, f64::INFINITY] {
        assert_eq!(reciprocal.fault_in_front(&candidate), None);
        assert_eq!(maximize(|x: &f64| *x).fault_in_front(&candidate), None);
    }
    // An evaluator of a caller's own that writes the two methods that it has
    // to write. The provided one calls neither.
    let calls = Cell::new(0);
    let counted = Counted(&calls);
    for candidate in [0, 1, 1_000] {
        assert_eq!(counted.fault_in_front(&candidate), None);
    }
    assert_eq!(calls.get(), 0);
}
