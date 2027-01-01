use core::cell::Cell;
use core::cmp::Ordering;
use core::num::{NonZeroU64, NonZeroUsize};
use std::format;
use std::rc::Rc;
use std::vec;
use std::vec::Vec;

use gefe_core::{
    Collect, ConfigError, Crossover, Evaluate, Evaluation, Fault, Fitness, GenerationReport, Id,
    Individual, Init, Mutate, Objective, Objectives, Probability, ProtocolError, Purpose, Rng,
    RootKey, Search, Seed, StopReason, Ties, Vary, rank_order, step,
};
use proptest::prelude::{Just, Strategy, prop_assert, prop_assert_eq, prop_oneof};
use proptest::sample::select;

use super::{COLLECTOR, COUNTER, Engine, IDENTIFIERS, LINEAGE, Pending, SELECTION};
use crate::counting::{at_least, count};
use crate::property_config::check;
use crate::{
    Config, Cross, Limits, MAX_OFFSPRING, MAX_POPULATION, MAX_TOURNAMENT_SIZE, MutateOnly, Scheme,
    Tournament,
};

// ---------------------------------------------------------------------------
// The parts of these tests. A genotype is a plain vector of small numbers.

type Genes = Vec<u8>;

/// A number from 0 to 15.
fn small(rng: &mut Rng) -> u8 {
    u8::try_from(rng.below(NonZeroU64::new(16).unwrap())).unwrap()
}

/// Makes genotypes of `len` small numbers.
#[derive(Debug, Clone)]
struct Fresh {
    len: usize,
}

impl Init<Genes> for Fresh {
    fn init(&self, rng: &mut Rng) -> Genes {
        (0..self.len).map(|_| small(rng)).collect()
    }
}

/// Draws one position again.
#[derive(Debug, Clone)]
struct Redraw;

impl Mutate<Genes> for Redraw {
    fn mutate(&self, genes: &mut Genes, rng: &mut Rng) {
        if let Some(len) = NonZeroUsize::new(genes.len()) {
            let at = rng.index(len);
            genes[at] = small(rng);
        }
    }
}

/// The head of one parent and the tail of the other, cut at a place that
/// is drawn.
#[derive(Debug, Clone)]
struct Cut;

impl Crossover<Genes> for Cut {
    fn crossover(&self, a: &Genes, b: &Genes, rng: &mut Rng) -> Genes {
        let cut = rng.index(NonZeroUsize::new(a.len() + 1).unwrap());
        let head = a.iter().take(cut);
        head.chain(b.iter().skip(cut)).copied().collect()
    }
}

/// A variation of three parents: each position is that of a parent that is
/// drawn.
#[derive(Debug, Clone)]
struct Mix;

impl Vary<Genes> for Mix {
    fn parents(&self) -> usize {
        3
    }

    fn vary(&self, first: &Genes, others: &[&Genes], rng: &mut Rng) -> Genes {
        let parents = [first, others[0], others[1]];
        let three = NonZeroUsize::new(3).unwrap();
        (0..first.len())
            .map(|at| parents[rng.index(three)][at])
            .collect()
    }
}

/// The variations of these tests: of one parent, of two and of three.
#[derive(Debug, Clone)]
enum Variation {
    Alone(MutateOnly<Redraw>),
    Crossed(Cross<Cut, Redraw>),
    Mixed(Mix),
}

impl Vary<Genes> for Variation {
    fn parents(&self) -> usize {
        match self {
            Variation::Alone(alone) => Vary::<Genes>::parents(alone),
            Variation::Crossed(crossed) => Vary::<Genes>::parents(crossed),
            Variation::Mixed(mixed) => mixed.parents(),
        }
    }

    fn vary(&self, first: &Genes, others: &[&Genes], rng: &mut Rng) -> Genes {
        match self {
            Variation::Alone(alone) => alone.vary(first, others, rng),
            Variation::Crossed(crossed) => crossed.vary(first, others, rng),
            Variation::Mixed(mixed) => mixed.vary(first, others, rng),
        }
    }
}

/// A collector that keeps every individual that it is offered. A test may
/// keep without a bound.
#[derive(Debug, Clone, Default, PartialEq)]
struct Record {
    offered: Vec<Individual<Genes>>,
}

impl Collect<Genes> for Record {
    fn offer(&mut self, individual: &Individual<Genes>) {
        self.offered.push(individual.clone());
    }
}

// ---------------------------------------------------------------------------
// The definition of a run

/// Which candidates have a fitness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Valid {
    All,
    Most,
    Few,
    None,
}

/// How many parents a child has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Parents {
    One,
    Two,
    Three,
}

/// Everything that a run of these tests depends on.
#[derive(Debug, Clone, PartialEq)]
struct Definition {
    seed: u64,
    population: usize,
    scheme: Scheme,
    ties: Ties,
    /// One entry for each objective: whether it is maximized.
    maximized: Vec<bool>,
    parents: Parents,
    chance: f64,
    tournament: usize,
    /// The length of a genotype.
    len: usize,
    valid: Valid,
    /// Whether the first value of a fitness is coarse, so that many
    /// candidates share it.
    coarse: bool,
    /// The number of the last generation that a test runs.
    last: u32,
}

/// The engine of these tests.
type Tested = Engine<Genes, Fresh, Tournament, Variation, Record>;

impl Definition {
    fn objectives(&self) -> Objectives {
        let objectives = self.maximized.iter().enumerate().map(|(at, maximized)| {
            let name = format!("objective_{at}");
            if *maximized {
                Objective::maximize(&name).unwrap()
            } else {
                Objective::minimize(&name).unwrap()
            }
        });
        Objectives::new(objectives.collect()).unwrap()
    }

    fn config(&self) -> Config {
        Config::new(self.population, self.scheme.clone(), self.ties)
    }

    fn variation(&self) -> Variation {
        match self.parents {
            Parents::One => Variation::Alone(MutateOnly::new(Redraw)),
            Parents::Two => {
                let chance = Probability::new(self.chance).unwrap();
                Variation::Crossed(Cross::new(Cut, chance, Redraw))
            }
            Parents::Three => Variation::Mixed(Mix),
        }
    }

    fn tournament(&self) -> Tournament {
        Tournament::new(self.tournament).unwrap()
    }

    fn engine(&self) -> Tested {
        Engine::with_collector(
            self.config(),
            self.objectives(),
            Seed(self.seed),
            Fresh { len: self.len },
            self.tournament(),
            self.variation(),
            Record::default(),
        )
        .unwrap()
    }

    /// The number of candidates of each batch after the first.
    fn offspring(&self) -> usize {
        match self.scheme {
            Scheme::Generational { elites } => self.population - elites,
            Scheme::Plus { offspring } | Scheme::Comma { offspring } => offspring,
        }
    }

    /// The evaluation of a candidate. It depends on the candidate alone.
    fn evaluate(&self, genes: &Genes) -> Evaluation {
        let sum: u32 = genes.iter().map(|gene| u32::from(*gene)).sum();
        let fault = match self.valid {
            Valid::All => None,
            Valid::Most => sum.is_multiple_of(4).then_some(Fault::Infeasible),
            Valid::Few => (!sum.is_multiple_of(4)).then_some(Fault::Limit),
            Valid::None => Some(Fault::Undefined),
        };
        if let Some(fault) = fault {
            return Err(fault);
        }
        let first = if self.coarse { sum / 8 } else { sum };
        let values = [
            f64::from(first),
            f64::from(genes.first().copied().unwrap_or(0)),
            f64::from(sum % 3),
        ];
        Fitness::new(&values[..self.maximized.len()])
    }

    fn evaluations(&self, batch: &[Genes]) -> Vec<Evaluation> {
        batch.iter().map(|genes| self.evaluate(genes)).collect()
    }
}

/// The evaluator of a definition, for `step`.
struct Evaluator<'d>(&'d Definition);

impl Evaluate<Genes> for Evaluator<'_> {
    fn objectives(&self) -> Objectives {
        self.0.objectives()
    }

    fn evaluate(&self, candidate: &Genes) -> Evaluation {
        self.0.evaluate(candidate)
    }
}

/// Definitions of small runs: each scheme, with sizes at the ends of what
/// it accepts; one, two and three parents; one to three objectives in
/// either direction; candidates of which all, most, few or none are valid.
fn definitions() -> impl Strategy<Value = Definition> {
    let sizes = (1..=6_usize).prop_flat_map(|population| {
        let scheme = prop_oneof![
            (0..population).prop_map(|elites| Scheme::Generational { elites }),
            (1..=8_usize).prop_map(|offspring| Scheme::Plus { offspring }),
            (population..=population + 4).prop_map(|offspring| Scheme::Comma { offspring }),
        ];
        // No more parents than the population has individuals.
        let parents = match population {
            1 => select(&[Parents::One][..]),
            2 => select(&[Parents::One, Parents::Two][..]),
            _ => select(&[Parents::One, Parents::Two, Parents::Three][..]),
        };
        (Just(population), scheme, parents)
    });
    let problem = (
        proptest::collection::vec(proptest::bool::ANY, 1..=3),
        select(&[Valid::All, Valid::All, Valid::Most, Valid::Few, Valid::None][..]),
        proptest::bool::ANY,
        1..=4_usize,
    );
    let rest = (
        proptest::num::u64::ANY,
        select(&[Ties::Older, Ties::Newer][..]),
        select(&[0.0, 0.5, 0.9, 1.0][..]),
        1..=4_usize,
        0..=6_u32,
    );
    (sizes, problem, rest).prop_map(|(sizes, problem, rest)| {
        let (population, scheme, parents) = sizes;
        let (maximized, valid, coarse, len) = problem;
        let (seed, ties, chance, tournament, last) = rest;
        Definition {
            seed,
            population,
            scheme,
            ties,
            maximized,
            parents,
            chance,
            tournament,
            len,
            valid,
            coarse,
            last,
        }
    })
}

// ---------------------------------------------------------------------------
// Driving an engine, and what can be observed of it

/// One generation: asks, evaluates the batch in its order, and tells.
fn generation(engine: &mut Tested, definition: &Definition) -> GenerationReport {
    let evaluations = definition.evaluations(engine.ask());
    engine.tell(evaluations).unwrap()
}

/// Runs the generations 0 to `last`, and returns their reports.
fn generations(engine: &mut Tested, definition: &Definition, last: u32) -> Vec<GenerationReport> {
    (0..=last).map(|_| generation(engine, definition)).collect()
}

/// The small loop of these tests: a run under limits, as the design
/// describes it. It checks the first batch, and after each generation it
/// checks the limits before it asks again.
///
/// Every run of these tests has a limit on its generations far below
/// `TOO_MANY`. A run that is not stopped by then fails the test: without
/// that bound, a limit that does not hold would be a test that does not end,
/// and no test would have failed.
fn run(
    engine: &mut Tested,
    definition: &Definition,
    limits: &Limits,
) -> Result<(Vec<GenerationReport>, StopReason), ConfigError> {
    const TOO_MANY: u32 = 64;
    limits.check_first_batch(engine)?;
    let mut reports = Vec::new();
    for _ in 0..TOO_MANY {
        let report = generation(engine, definition);
        let reason = limits.check(&report);
        reports.push(report);
        if let Some(reason) = reason {
            return Ok((reports, reason));
        }
    }
    panic!("the limits did not stop a run within {TOO_MANY} generations");
}

/// What can be observed of an engine without changing it.
#[derive(Debug, Clone, PartialEq)]
struct Observed {
    population: Vec<Individual<Genes>>,
    champion: Option<Individual<Genes>>,
    generation: Option<u32>,
    offered: Vec<Individual<Genes>>,
}

fn observed(engine: &Tested) -> Observed {
    Observed {
        population: engine.population().to_vec(),
        champion: engine.champion().cloned(),
        generation: engine.generation(),
        offered: engine.collector().offered.clone(),
    }
}

/// The order of two individuals under a definition.
fn order(definition: &Definition, a: &Individual<Genes>, b: &Individual<Genes>) -> Ordering {
    rank_order(
        &definition.objectives(),
        definition.ties,
        (a.id(), a.evaluation()),
        (b.id(), b.evaluation()),
    )
}

// ---------------------------------------------------------------------------
// The slow statement of an engine: one generation after the other, with
// plain vectors, and a copy wherever one is convenient.

struct Model<'d> {
    definition: &'d Definition,
    population: Vec<Individual<Genes>>,
    champion: Option<Individual<Genes>>,
    generation: Option<u32>,
    created: u64,
}

impl<'d> Model<'d> {
    fn new(definition: &'d Definition) -> Model<'d> {
        Model {
            definition,
            population: Vec::new(),
            champion: None,
            generation: None,
            created: 0,
        }
    }

    /// The stream of a slot of a generation.
    fn stream(&self, purpose: Purpose, generation: u32, slot: usize) -> Rng {
        RootKey::from_seed(Seed(self.definition.seed))
            .for_purpose(purpose)
            .derive(u64::from(generation))
            .derive(slot as u64)
            .stream()
    }

    /// The batch of the next generation, and the parents of each of its
    /// candidates.
    fn batch(&self) -> Vec<(Genes, Vec<Id>)> {
        let definition = self.definition;
        let Some(completed) = self.generation else {
            let init = Fresh {
                len: definition.len,
            };
            let slots = 0..definition.population;
            return slots
                .map(|slot| {
                    let mut rng = self.stream(Purpose::Initialization, 0, slot);
                    (init.init(&mut rng), Vec::new())
                })
                .collect();
        };
        let generation = completed + 1;
        let variation = definition.variation();
        let ranks = NonZeroUsize::new(self.population.len()).unwrap();
        let slots = 0..definition.offspring();
        slots
            .map(|slot| {
                let mut rng = self.stream(Purpose::Variation, generation, slot);
                let mut parents = Vec::new();
                for _ in 0..variation.parents() {
                    // A tournament: the best of as many ranks as its size,
                    // each drawn with the same chance.
                    let drawn: Vec<usize> = (0..definition.tournament)
                        .map(|_| rng.index(ranks))
                        .collect();
                    let best = drawn.into_iter().min().unwrap();
                    parents.push(&self.population[best]);
                }
                let genotypes: Vec<&Genes> = parents.iter().map(|one| one.genotype()).collect();
                let child = variation.vary(genotypes[0], &genotypes[1..], &mut rng);
                (child, parents.iter().map(|one| one.id()).collect())
            })
            .collect()
    }

    fn ranked(&self, mut individuals: Vec<Individual<Genes>>) -> Vec<Individual<Genes>> {
        individuals.sort_by(|a, b| order(self.definition, a, b));
        individuals
    }

    /// Completes a generation with the evaluations of its batch.
    fn tell(&mut self, batch: Vec<(Genes, Vec<Id>)>, evaluations: Vec<Evaluation>) {
        let generation = self.generation.map_or(0, |completed| completed + 1);
        let mut born = Vec::new();
        for ((genes, parents), evaluation) in batch.into_iter().zip(evaluations) {
            let id = Id::new(self.created);
            self.created += 1;
            born.push(Individual::new(id, generation, &parents, genes, evaluation));
        }
        let size = self.definition.population;
        let current = core::mem::take(&mut self.population);
        self.population = if self.generation.is_none() {
            self.ranked(born)
        } else {
            match self.definition.scheme {
                Scheme::Generational { elites } => {
                    let mut next: Vec<Individual<Genes>> =
                        current.into_iter().take(elites).collect();
                    next.extend(born);
                    self.ranked(next)
                }
                Scheme::Plus { .. } => {
                    let mut all = current;
                    all.extend(born);
                    self.ranked(all).into_iter().take(size).collect()
                }
                Scheme::Comma { .. } => self.ranked(born).into_iter().take(size).collect(),
            }
        };
        self.generation = Some(generation);
        // The champion: the first of the new population, if it is valid,
        // and there is no champion yet or it ranks before the champion.
        let first = &self.population[0];
        let takes_over = first.evaluation().is_ok()
            && self
                .champion
                .as_ref()
                .is_none_or(|champion| order(self.definition, first, champion) == Ordering::Less);
        if takes_over {
            self.champion = Some(first.clone());
        }
    }
}

// ---------------------------------------------------------------------------
// Counting what the generator makes

/// What a test wants to know of a whole run of a definition: the state
/// after each of the generations 0 to `last`.
fn states(definition: &Definition) -> Vec<Observed> {
    let mut engine = definition.engine();
    (0..=definition.last)
        .map(|_| {
            generation(&mut engine, definition);
            observed(&engine)
        })
        .collect()
}

fn keeps_the_best(scheme: &Scheme) -> bool {
    match scheme {
        Scheme::Generational { elites } => *elites > 0,
        Scheme::Plus { .. } => true,
        Scheme::Comma { .. } => false,
    }
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generator_of_definitions_makes_each_kind_of_definition() {
    let definitions = definitions();
    let of = |seed: u64, holds: &dyn Fn(&Definition) -> bool| count(seed, &definitions, holds);

    let generational = |d: &Definition| matches!(d.scheme, Scheme::Generational { .. });
    at_least(of(0x0701_0100, &generational), 560, "generational");
    let no_elite = |d: &Definition| d.scheme == Scheme::Generational { elites: 0 };
    at_least(
        of(0x0701_0101, &no_elite),
        190,
        "generational without an elite",
    );
    let elites = |d: &Definition| matches!(d.scheme, Scheme::Generational { elites } if elites > 0);
    at_least(of(0x0701_0102, &elites), 300, "generational with elites");
    let all_but_one = |d: &Definition| matches!(d.scheme, Scheme::Generational { elites } if elites > 0 && elites + 1 == d.population);
    at_least(of(0x0701_0103, &all_but_one), 90, "all but one are elites");
    let plus_fewer =
        |d: &Definition| matches!(d.scheme, Scheme::Plus { offspring } if offspring < d.population);
    at_least(
        of(0x0701_0104, &plus_fewer),
        140,
        "plus with fewer offspring",
    );
    let plus_more =
        |d: &Definition| matches!(d.scheme, Scheme::Plus { offspring } if offspring > d.population);
    at_least(of(0x0701_0105, &plus_more), 280, "plus with more offspring");
    let comma_same = |d: &Definition| {
        d.scheme
            == Scheme::Comma {
                offspring: d.population,
            }
    };
    at_least(
        of(0x0701_0106, &comma_same),
        70,
        "comma with as many offspring",
    );
    let comma_more = |d: &Definition| matches!(d.scheme, Scheme::Comma { offspring } if offspring > d.population);
    at_least(
        of(0x0701_0107, &comma_more),
        430,
        "comma with more offspring",
    );

    at_least(
        of(0x0701_0108, &|d| d.parents == Parents::One),
        820,
        "one parent",
    );
    at_least(
        of(0x0701_0109, &|d| d.parents == Parents::Two),
        500,
        "two parents",
    );
    at_least(
        of(0x0701_010a, &|d| d.parents == Parents::Three),
        350,
        "three parents",
    );
    let never = 0.0_f64.to_bits();
    let always = 1.0_f64.to_bits();
    let never_crossed = |d: &Definition| d.parents == Parents::Two && d.chance.to_bits() == never;
    at_least(
        of(0x0701_010b, &never_crossed),
        90,
        "a cross with a chance of 0",
    );
    let always_crossed = |d: &Definition| d.parents == Parents::Two && d.chance.to_bits() == always;
    at_least(
        of(0x0701_010c, &always_crossed),
        90,
        "a cross with a chance of 1",
    );

    at_least(
        of(0x0701_010d, &|d| d.population == 1),
        240,
        "a population of one",
    );
    at_least(
        of(0x0701_010e, &|d| d.maximized.len() == 1),
        540,
        "one objective",
    );
    at_least(
        of(0x0701_010f, &|d| d.maximized.len() == 3),
        560,
        "three objectives",
    );
    at_least(
        of(0x0701_0110, &|d| d.maximized[0]),
        880,
        "the first is maximized",
    );
    at_least(
        of(0x0701_0111, &|d| d.valid == Valid::All),
        680,
        "all are valid",
    );
    at_least(
        of(0x0701_0112, &|d| d.valid == Valid::Most),
        310,
        "most are valid",
    );
    at_least(
        of(0x0701_0113, &|d| d.valid == Valid::Few),
        310,
        "few are valid",
    );
    at_least(
        of(0x0701_0114, &|d| d.valid == Valid::None),
        310,
        "none is valid",
    );
    at_least(
        of(0x0701_0115, &|d| d.ties == Ties::Newer),
        880,
        "the newer ranks first",
    );
    at_least(of(0x0701_0116, &|d| d.coarse), 880, "a coarse fitness");
    at_least(
        of(0x0701_0117, &|d| d.tournament == 1),
        400,
        "a tournament of one",
    );
    at_least(of(0x0701_0118, &|d| d.last == 0), 200, "generation 0 alone");
    at_least(
        of(0x0701_0119, &|d| d.last >= 4),
        730,
        "five generations or more",
    );
}

// Under the interpreter a count is of 32 cases and is compared with nothing.
// What this test runs of the library on the way, the property tests of the
// same generator run there too.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_runs_of_the_definitions_are_those_that_are_hard() {
    let definitions = definitions();
    let of = |seed: u64, holds: &dyn Fn(&[Observed], &Definition) -> bool| {
        count(seed, &definitions, |definition| {
            holds(&states(definition), definition)
        })
    };
    let in_population = |state: &Observed| {
        let champion = state.champion.as_ref().map(Individual::id);
        state
            .population
            .iter()
            .any(|one| Some(one.id()) == champion)
    };

    let apart = |states: &[Observed], _: &Definition| {
        states
            .iter()
            .any(|state| state.champion.is_some() && !in_population(state))
    };
    at_least(
        of(0x0701_0120, &apart),
        360,
        "the champion is not in the population",
    );
    let returned = |states: &[Observed], _: &Definition| {
        states.windows(2).any(|pair| {
            pair[0].champion.is_some() && !in_population(&pair[0]) && in_population(&pair[1])
        })
    };
    at_least(
        of(0x0701_0121, &returned),
        90,
        "a champion that was apart is followed by one inside",
    );
    let none = |states: &[Observed], _: &Definition| {
        states.last().is_some_and(|state| state.champion.is_none())
    };
    at_least(of(0x0701_0122, &none), 360, "no champion at the end");
    let later = |states: &[Observed], _: &Definition| {
        states[0].champion.is_none() && states.iter().any(|state| state.champion.is_some())
    };
    at_least(
        of(0x0701_0123, &later),
        70,
        "the first champion comes after generation 0",
    );
    let replaced = |states: &[Observed], _: &Definition| {
        states.windows(2).any(|pair| {
            let before = pair[0].champion.as_ref().map(Individual::id);
            before.is_some() && before != pair[1].champion.as_ref().map(Individual::id)
        })
    };
    at_least(of(0x0701_0124, &replaced), 800, "a champion is replaced");
    let worse = |states: &[Observed], definition: &Definition| {
        states.windows(2).any(|pair| {
            order(definition, &pair[1].population[0], &pair[0].population[0]) == Ordering::Greater
        })
    };
    at_least(
        of(0x0701_0125, &worse),
        450,
        "the first of a population ranks after the one before",
    );
    let mixed = |states: &[Observed], _: &Definition| {
        states.iter().any(|state| {
            let valid = state
                .population
                .iter()
                .filter(|one| one.evaluation().is_ok());
            let valid = valid.count();
            valid > 0 && valid < state.population.len()
        })
    };
    at_least(
        of(0x0701_0126, &mixed),
        420,
        "a population of valid and invalid individuals",
    );
    let equal = |states: &[Observed], _: &Definition| {
        states.iter().any(|state| {
            state.population.windows(2).any(|pair| {
                pair[0].evaluation().is_ok() && pair[0].evaluation() == pair[1].evaluation()
            })
        })
    };
    at_least(
        of(0x0701_0127, &equal),
        660,
        "two neighbours with one fitness",
    );
    let survivor = |states: &[Observed], _: &Definition| {
        states.last().is_some_and(|state| {
            let last = u32::try_from(states.len() - 1).unwrap();
            last >= 3 && state.population.iter().any(|one| one.born() + 3 <= last)
        })
    };
    at_least(
        of(0x0701_0128, &survivor),
        270,
        "an individual stays for three generations",
    );
}

// ---------------------------------------------------------------------------
// Building an engine

const GENERATIONAL: Scheme = Scheme::Generational { elites: 1 };

/// A definition with one objective, in which every candidate is valid.
fn plain(population: usize, scheme: Scheme) -> Definition {
    Definition {
        seed: 7,
        population,
        scheme,
        ties: Ties::Older,
        maximized: vec![false],
        parents: Parents::One,
        chance: 0.5,
        tournament: 2,
        len: 3,
        valid: Valid::All,
        coarse: false,
        last: 3,
    }
}

/// A variation that asks for a stated number of parents, and returns a
/// copy of the first.
#[derive(Debug, Clone)]
struct Asks(usize);

impl Vary<Genes> for Asks {
    fn parents(&self) -> usize {
        self.0
    }

    fn vary(&self, first: &Genes, _others: &[&Genes], _rng: &mut Rng) -> Genes {
        first.clone()
    }
}

/// The error with which an engine of these settings is refused.
fn refused(population: usize, scheme: Scheme, parents: usize) -> Option<ConfigError> {
    let config = Config::new(population, scheme, Ties::Older);
    let objectives = plain(1, GENERATIONAL).objectives();
    let tournament = Tournament::new(2).unwrap();
    let init = Fresh { len: 2 };
    let plain = Engine::new(
        config.clone(),
        objectives.clone(),
        Seed(1),
        init.clone(),
        tournament.clone(),
        Asks(parents),
    );
    let collecting = Engine::with_collector(
        config,
        objectives,
        Seed(1),
        init,
        tournament,
        Asks(parents),
        Record::default(),
    );
    // With and without a collector the answer is the same.
    let (plain, collecting) = (plain.err(), collecting.err());
    assert_eq!(plain, collecting);
    plain
}

// trace: REP-03
#[test]
fn an_engine_returns_the_seed_that_it_was_built_with() {
    for seed in [0, 7, u64::MAX] {
        let mut settings = plain(4, GENERATIONAL);
        settings.seed = seed;
        // With a collector: before the first batch, with a batch pending, and
        // after each of several generations.
        let mut engine = settings.engine();
        assert_eq!(engine.seed(), Seed(seed));
        assert!(!engine.ask().is_empty());
        assert_eq!(engine.seed(), Seed(seed));
        for _ in 0..3 {
            step(&mut engine, &Evaluator(&settings)).unwrap();
            assert_eq!(engine.seed(), Seed(seed));
        }
        // And without a collector.
        let without = Engine::new(
            settings.config(),
            settings.objectives(),
            Seed(seed),
            Fresh { len: settings.len },
            settings.tournament(),
            settings.variation(),
        )
        .unwrap();
        assert_eq!(without.seed(), Seed(seed));
    }
}

// trace: ENG-15 SAF-26
#[test]
fn an_engine_is_refused_for_each_setting_of_the_table_with_the_field() {
    let plus = |offspring: usize| Scheme::Plus { offspring };
    let comma = |offspring: usize| Scheme::Comma { offspring };
    let elites = |elites: usize| Scheme::Generational { elites };

    assert_eq!(
        refused(0, GENERATIONAL, 1),
        Some(ConfigError::zero("population"))
    );
    assert_eq!(
        refused(MAX_POPULATION + 1, GENERATIONAL, 1),
        Some(ConfigError::above_ceiling("population", 1_048_576))
    );
    assert_eq!(
        refused(5, elites(5), 1),
        Some(ConfigError::conflict("elites", "population"))
    );
    assert_eq!(
        refused(5, elites(6), 1),
        Some(ConfigError::conflict("elites", "population"))
    );
    assert_eq!(refused(5, plus(0), 1), Some(ConfigError::zero("offspring")));
    assert_eq!(
        refused(5, comma(0), 1),
        Some(ConfigError::zero("offspring"))
    );
    assert_eq!(
        refused(5, plus(MAX_OFFSPRING + 1), 1),
        Some(ConfigError::above_ceiling("offspring", 1_048_576))
    );
    assert_eq!(
        refused(5, comma(MAX_OFFSPRING + 1), 1),
        Some(ConfigError::above_ceiling("offspring", 1_048_576))
    );
    assert_eq!(
        refused(5, comma(4), 1),
        Some(ConfigError::conflict("offspring", "population"))
    );
    assert_eq!(
        refused(5, GENERATIONAL, 0),
        Some(ConfigError::zero("parents"))
    );
    assert_eq!(
        refused(5, GENERATIONAL, 6),
        Some(ConfigError::conflict("parents", "population"))
    );
    assert_eq!(
        refused(1, plus(3), 2),
        Some(ConfigError::conflict("parents", "population"))
    );

    // What is next to each refusal is accepted.
    assert_eq!(refused(1, elites(0), 1), None);
    assert_eq!(refused(5, elites(4), 5), None);
    assert_eq!(refused(5, plus(1), 1), None);
    assert_eq!(refused(5, comma(5), 1), None);
}

/// Each ceiling at its value, and one beyond. The engines are built and
/// not run: an engine makes nothing before it is asked, so no population
/// of such a size exists here.
// trace: LIM-population LIM-offspring LIM-tournament ENG-15
#[test]
fn an_engine_is_built_at_each_ceiling_and_refused_one_beyond() {
    let largest = Tournament::new(MAX_TOURNAMENT_SIZE).unwrap();
    let objectives = plain(1, GENERATIONAL).objectives();
    let build = |population: usize, scheme: Scheme| {
        let config = Config::new(population, scheme, Ties::Older);
        let (init, vary) = (Fresh { len: 2 }, Asks(population.min(MAX_POPULATION)));
        Engine::new(
            config,
            objectives.clone(),
            Seed(1),
            init,
            largest.clone(),
            vary,
        )
    };
    for scheme in [
        Scheme::Generational { elites: 0 },
        Scheme::Generational {
            elites: MAX_POPULATION - 1,
        },
        Scheme::Plus {
            offspring: MAX_OFFSPRING,
        },
        Scheme::Comma {
            offspring: MAX_OFFSPRING,
        },
    ] {
        let engine = build(MAX_POPULATION, scheme).unwrap();
        assert!(engine.population().is_empty());
        assert_eq!(engine.generation(), None);
    }
    let small = build(
        1,
        Scheme::Plus {
            offspring: MAX_OFFSPRING,
        },
    )
    .unwrap();
    assert_eq!(small.generation(), None);

    assert_eq!(
        build(MAX_POPULATION + 1, Scheme::Generational { elites: 0 }).err(),
        Some(ConfigError::above_ceiling(
            "population",
            MAX_POPULATION as u64
        ))
    );
    assert_eq!(
        build(
            MAX_POPULATION,
            Scheme::Plus {
                offspring: MAX_OFFSPRING + 1
            }
        )
        .err(),
        Some(ConfigError::above_ceiling(
            "offspring",
            MAX_OFFSPRING as u64
        ))
    );
    assert_eq!(
        build(
            MAX_POPULATION,
            Scheme::Comma {
                offspring: MAX_OFFSPRING + 1
            }
        )
        .err(),
        Some(ConfigError::above_ceiling(
            "offspring",
            MAX_OFFSPRING as u64
        ))
    );
    assert_eq!(
        Tournament::new(MAX_TOURNAMENT_SIZE + 1),
        Err(ConfigError::above_ceiling(
            "size",
            MAX_TOURNAMENT_SIZE as u64
        ))
    );
}

/// An initializer that counts the genotypes that it has made.
#[derive(Debug, Default)]
struct Counts {
    made: Cell<usize>,
}

impl Init<Genes> for Counts {
    fn init(&self, rng: &mut Rng) -> Genes {
        self.made.set(self.made.get() + 1);
        vec![small(rng)]
    }
}

#[test]
fn a_new_engine_has_made_nothing_and_holds_nothing() {
    let definition = plain(4, GENERATIONAL);
    let counts = Counts::default();
    let mut engine = Engine::new(
        definition.config(),
        definition.objectives(),
        Seed(3),
        &counts,
        definition.tournament(),
        definition.variation(),
    )
    .unwrap();
    assert_eq!(counts.made.get(), 0);
    assert!(engine.population().is_empty());
    assert!(engine.champion().is_none());
    assert_eq!(engine.generation(), None);
    assert_eq!(engine.objectives(), &definition.objectives());
    // Without a collector, the collector is the one that keeps nothing.
    let _nothing: &() = engine.collector();

    // The first `ask` makes the first batch: one genotype for each slot.
    assert_eq!(engine.ask().len(), 4);
    assert_eq!(counts.made.get(), 4);
}

/// A variation that counts the children that it has made.
#[derive(Debug, Default)]
struct CountsChildren {
    made: Cell<usize>,
}

impl Vary<Genes> for CountsChildren {
    fn parents(&self) -> usize {
        2
    }

    fn vary(&self, first: &Genes, _others: &[&Genes], _rng: &mut Rng) -> Genes {
        self.made.set(self.made.get() + 1);
        first.clone()
    }
}

// trace: INV-06 ENG-05
#[test]
fn an_ask_for_a_batch_that_is_pending_calls_no_part() {
    // A batch is made once. A part can count its calls, or be costly, so
    // the same batch from parts that are called again would not be the
    // same thing.
    let definition = plain(4, GENERATIONAL);
    let counts = Counts::default();
    let children = CountsChildren::default();
    let mut engine = Engine::new(
        definition.config(),
        definition.objectives(),
        Seed(3),
        &counts,
        definition.tournament(),
        &children,
    )
    .unwrap();
    for _ in 0..3 {
        assert_eq!(engine.ask().len(), 4);
    }
    assert_eq!((counts.made.get(), children.made.get()), (4, 0));
    let evaluations = definition.evaluations(engine.ask());
    engine.tell(evaluations).unwrap();
    assert_eq!((counts.made.get(), children.made.get()), (4, 0));
    // One elite stays, so three children are asked for.
    for _ in 0..3 {
        assert_eq!(engine.ask().len(), 3);
    }
    assert_eq!((counts.made.get(), children.made.get()), (4, 3));
}

/// A variation whose number of parents changes after it was first read.
#[derive(Debug, Default)]
struct Changing {
    read: Cell<usize>,
}

impl Vary<Genes> for Changing {
    fn parents(&self) -> usize {
        self.read.set(self.read.get() + 1);
        if self.read.get() == 1 { 2 } else { 5 }
    }

    fn vary(&self, first: &Genes, others: &[&Genes], _rng: &mut Rng) -> Genes {
        assert_eq!(others.len(), 1);
        first.clone()
    }
}

#[test]
fn the_number_of_parents_is_read_once_when_the_engine_is_built() {
    let definition = plain(3, GENERATIONAL);
    let changing = Changing::default();
    let mut engine = Engine::with_collector(
        definition.config(),
        definition.objectives(),
        Seed(3),
        Fresh { len: 2 },
        definition.tournament(),
        &changing,
        Record::default(),
    )
    .unwrap();
    for _ in 0..3 {
        let evaluations = definition.evaluations(engine.ask());
        engine.tell(evaluations).unwrap();
    }
    assert_eq!(changing.read.get(), 1);
    let later = engine
        .collector()
        .offered
        .iter()
        .filter(|one| one.born() > 0);
    assert!(later.clone().count() == 4 && later.clone().all(|one| one.parents().len() == 2));
}

#[test]
fn an_engine_is_printed_without_its_parts_and_its_individuals() {
    let definition = plain(4, GENERATIONAL);
    let mut engine = definition.engine();
    generations(&mut engine, &definition, 1);
    let printed = format!("{engine:?}");
    // The settings and the counters, and the sign that fields are left out.
    let objectives = format!("{:?}", definition.objectives());
    let expected = format!(
        "Engine {{ scheme: Generational {{ elites: 1 }}, ties: Older, \
         sizes: Sizes {{ population: 4, offspring: 3, parents: {} }}, \
         objectives: {objectives}, generation: Some(1), population: 4, pending: 0, \
         next_id: 7, broken: None, .. }}",
        definition.variation().parents(),
    );
    assert_eq!(printed, expected);
}

// ---------------------------------------------------------------------------
// One generation after the other

// trace: ENG-01 ENG-03 ENG-05 REP-02 REP-11 INV-07
#[test]
fn the_engine_is_the_slow_statement_of_each_generation() {
    check(0x0701_0010, 1_500, &definitions(), |definition| {
        let mut engine = definition.engine();
        let mut model = Model::new(&definition);
        let mut evaluated = 0_u64;
        for number in 0..=definition.last {
            let batch = model.batch();
            let genotypes: Vec<Genes> = batch.iter().map(|(genes, _)| genes.clone()).collect();
            prop_assert_eq!(engine.ask(), &genotypes[..]);
            let evaluations = definition.evaluations(&genotypes);
            evaluated += genotypes.len() as u64;
            let report = engine.tell(evaluations.clone()).unwrap();
            model.tell(batch, evaluations);

            prop_assert_eq!(engine.population(), &model.population[..]);
            prop_assert_eq!(engine.champion(), model.champion.as_ref());
            prop_assert_eq!(engine.generation(), Some(number));
            prop_assert_eq!(engine.population().len(), definition.population);

            prop_assert_eq!(report.generation(), number);
            prop_assert_eq!(report.evaluations(), evaluated);
            prop_assert_eq!(report.batch().evaluated(), genotypes.len() as u64);
            prop_assert_eq!(report.next_batch(), definition.offspring() as u64);
            let champion = model.champion.as_ref().map(Individual::id);
            prop_assert_eq!(report.champion().map(|summary| summary.id()), champion);
        }
        Ok(())
    });
}

/// Which individuals form the next population, written out for each scheme.
// trace: ENG-02 ENG-06 GA-06
#[test]
fn the_next_population_of_each_scheme_is_that_of_its_rule() {
    check(0x0701_0011, 1_500, &definitions(), |definition| {
        let mut engine = definition.engine();
        generation(&mut engine, &definition);
        // Generation 0 is the same under each scheme: the batch, ranked.
        let mut first = engine.collector().offered.clone();
        first.sort_by(|a, b| order(&definition, a, b));
        prop_assert_eq!(engine.population(), &first[..]);

        for _ in 1..=definition.last {
            let before = engine.population().to_vec();
            let offered = engine.collector().offered.len();
            generation(&mut engine, &definition);
            let born = engine.collector().offered[offered..].to_vec();

            let mut expected = match definition.scheme {
                // The first `elites` of the population before, and all
                // offspring.
                Scheme::Generational { elites } => {
                    let mut all = before[..elites].to_vec();
                    all.extend(born);
                    all
                }
                // The population before and the offspring together.
                Scheme::Plus { .. } => {
                    let mut all = before;
                    all.extend(born);
                    all
                }
                // The offspring alone.
                Scheme::Comma { .. } => born,
            };
            // Ranked, and the first `population` of them.
            expected.sort_by(|a, b| order(&definition, a, b));
            expected.truncate(definition.population);
            prop_assert_eq!(engine.population(), &expected[..]);
        }
        Ok(())
    });
}

// ---------------------------------------------------------------------------
// The invariants

// trace: INV-04 ENG-07 ENG-08 LIM-evaluations
#[test]
fn the_evaluations_of_a_run_never_exceed_its_evaluation_limit() {
    let (refused, by_evaluations, by_generations) = (Cell::new(0), Cell::new(0), Cell::new(0));
    let cases = (definitions(), 1..=60_u64);
    check(0x0701_0012, 1_500, &cases, |(definition, limit)| {
        let mut engine = definition.engine();
        let limits = Limits::through_generation(definition.last + 2)
            .evaluations(limit)
            .unwrap();
        let offspring = definition.offspring() as u64;
        match run(&mut engine, &definition, &limits) {
            Err(error) => {
                // The first batch alone is larger than the limit: nothing
                // is evaluated.
                prop_assert_eq!(error, ConfigError::conflict("evaluations", "batch"));
                prop_assert!(definition.population as u64 > limit);
                prop_assert_eq!(engine.generation(), None);
                prop_assert!(engine.collector().offered.is_empty());
                refused.set(refused.get() + 1);
            }
            Ok((reports, reason)) => {
                let evaluated = engine.collector().offered.len() as u64;
                prop_assert!(evaluated <= limit);
                for report in &reports {
                    prop_assert!(report.evaluations() <= limit);
                }
                let last = reports.last().unwrap();
                prop_assert_eq!(last.evaluations(), evaluated);
                // The run went as far as the limits let it.
                if reason == StopReason::EvaluationLimit {
                    prop_assert!(evaluated + offspring > limit);
                    prop_assert!(last.generation() < definition.last + 2);
                    by_evaluations.set(by_evaluations.get() + 1);
                } else {
                    prop_assert_eq!(reason, StopReason::GenerationLimit);
                    prop_assert_eq!(last.generation(), definition.last + 2);
                    prop_assert!(evaluated + offspring <= limit || reports.len() > 1);
                    by_generations.set(by_generations.get() + 1);
                }
            }
        }
        Ok(())
    });
    // Each way in which such a run ends is tried often.
    if !cfg!(miri) {
        // Of 1,500 cases, with the seed of this test: 55, 514 and 931. Each
        // least number is six standard deviations below its count.
        assert!(refused.get() >= 10, "{refused:?}");
        assert!(by_evaluations.get() >= 400, "{by_evaluations:?}");
        assert!(by_generations.get() >= 810, "{by_generations:?}");
    }
}

// trace: INV-05 ENG-09
#[test]
fn the_first_individual_never_ranks_after_the_one_before_where_the_scheme_keeps_the_best() {
    check(0x0701_0013, 1_500, &definitions(), |definition| {
        let states = states(&definition);
        for pair in states.windows(2) {
            let (before, now) = (&pair[0].population[0], &pair[1].population[0]);
            if keeps_the_best(&definition.scheme) {
                prop_assert!(order(&definition, now, before) != Ordering::Greater);
            }
        }
        Ok(())
    });
}

// trace: INV-05 ENG-09
#[test]
fn the_champion_is_valid_and_never_ranks_after_an_earlier_one_under_each_scheme() {
    check(0x0701_0014, 1_500, &definitions(), |definition| {
        let states = states(&definition);
        for state in &states {
            // The champion is the best of all individuals that were
            // evaluated so far, if that one is valid, and there is none
            // otherwise.
            let mut all = state.offered.clone();
            all.sort_by(|a, b| order(&definition, a, b));
            let best = all.first().filter(|best| best.evaluation().is_ok());
            prop_assert_eq!(state.champion.as_ref(), best);
            if let Some(champion) = &state.champion {
                prop_assert!(champion.evaluation().is_ok());
            }
        }
        for pair in states.windows(2) {
            if let Some(before) = &pair[0].champion {
                let now = pair[1].champion.as_ref();
                prop_assert!(now.is_some());
                let now = now.unwrap();
                prop_assert!(order(&definition, now, before) != Ordering::Greater);
            }
        }
        Ok(())
    });
}

// trace: INV-06 ENG-05
#[test]
fn any_number_of_asks_returns_the_same_batch_and_changes_nothing() {
    let cases = (definitions(), further_calls());
    check(0x0701_0015, 1_500, &cases, |(definition, further)| {
        let mut asked_often = definition.engine();
        let mut asked_once = definition.engine();
        for number in 0..=definition.last {
            let before = observed(&asked_often);
            let batch = asked_often.ask().to_vec();
            prop_assert!(!batch.is_empty());
            for _ in 0..further[usize::try_from(number).unwrap()] {
                prop_assert_eq!(asked_often.ask(), &batch[..]);
                prop_assert_eq!(&observed(&asked_often), &before);
            }
            prop_assert_eq!(&observed(&asked_often), &before);
            // The run is the one of an engine that is asked once.
            prop_assert_eq!(asked_once.ask(), &batch[..]);
            let often = asked_often.tell(definition.evaluations(&batch));
            let once = asked_once.tell(definition.evaluations(&batch));
            prop_assert!(often.is_ok());
            prop_assert_eq!(often, once);
            prop_assert_eq!(observed(&asked_often), observed(&asked_once));
        }
        Ok(())
    });
}

// trace: INV-07 REP-02
#[test]
fn two_engines_with_one_definition_are_identical_generation_by_generation() {
    check(0x0701_0016, 1_500, &definitions(), |definition| {
        let (mut one, mut other) = (definition.engine(), definition.engine());
        for _ in 0..=definition.last {
            let batch = one.ask().to_vec();
            prop_assert_eq!(other.ask(), &batch[..]);
            let (first, second) = (
                generation(&mut one, &definition),
                generation(&mut other, &definition),
            );
            prop_assert_eq!(first, second);
            prop_assert_eq!(observed(&one), observed(&other));
        }
        Ok(())
    });
}

// trace: INV-07 REP-02 ENG-08
#[test]
fn a_run_that_is_stopped_after_a_generation_equals_a_run_with_that_generation_limit() {
    check(0x0701_0017, 1_500, &definitions(), |definition| {
        // A run whose limit is the generation `last`.
        let mut limited = definition.engine();
        let limits = Limits::through_generation(definition.last);
        let (reports, reason) = run(&mut limited, &definition, &limits).unwrap();
        prop_assert_eq!(reason, StopReason::GenerationLimit);
        prop_assert_eq!(limited.generation(), Some(definition.last));

        // A run with a later limit, which its caller stops after `last`.
        let mut stopped = definition.engine();
        let later = Limits::through_generation(definition.last + 5);
        prop_assert_eq!(later.check_first_batch(&mut stopped), Ok(()));
        let mut seen = Vec::new();
        loop {
            let report = generation(&mut stopped, &definition);
            let ends = later.check(&report).is_some() || report.generation() == definition.last;
            seen.push(report);
            if ends {
                break;
            }
        }
        prop_assert_eq!(seen, reports);
        prop_assert_eq!(observed(&stopped), observed(&limited));
        Ok(())
    });
}

// The order of evaluation is the caller's: an engine is told the evaluations
// in the order of its batch, whenever each was made. So no change to the
// order in which an engine reads what it is told can fail this test. What
// it holds is the other half of the invariant: that the evaluator of these
// tests depends on the candidate alone, and that an engine which is told
// the same evaluations reports the same.
// trace: INV-08 REP-11
#[test]
fn the_reports_do_not_depend_on_the_order_in_which_a_batch_is_evaluated() {
    let changed = Cell::new(0);
    let cases = (definitions(), proptest::num::u64::ANY);
    check(0x0701_0018, 1_500, &cases, |(definition, seed)| {
        let mut in_order = definition.engine();
        let mut otherwise = definition.engine();
        let mut rng = RootKey::from_seed(Seed(seed))
            .for_purpose(Purpose::Caller)
            .stream();
        for _ in 0..=definition.last {
            let expected = generation(&mut in_order, &definition);

            // The slots in an order that is drawn. Each candidate is
            // evaluated when its turn comes, and the evaluations are told
            // in the order of the batch.
            let batch = otherwise.ask().to_vec();
            let mut turns: Vec<usize> = (0..batch.len()).collect();
            rng.shuffle(&mut turns);
            if turns.windows(2).any(|pair| pair[0] > pair[1]) {
                changed.set(changed.get() + 1);
            }
            let mut evaluations: Vec<Option<Evaluation>> = vec![None; batch.len()];
            for at in turns {
                evaluations[at] = Some(definition.evaluate(&batch[at]));
            }
            let evaluations: Vec<Evaluation> = evaluations.into_iter().flatten().collect();
            prop_assert_eq!(evaluations.len(), batch.len());
            let report = otherwise.tell(evaluations);
            prop_assert_eq!(report, Ok(expected));
            prop_assert_eq!(observed(&otherwise), observed(&in_order));
        }
        Ok(())
    });
    if !cfg!(miri) {
        // 4,251 with the seed of this test, over the generations of 1,500
        // cases. Two thirds of that.
        assert!(changed.get() >= 2_800, "{changed:?}");
    }
}

// trace: INV-11 REP-02
#[test]
fn identifiers_are_unique_and_increase_in_the_order_of_creation() {
    check(0x0701_0019, 1_500, &definitions(), |definition| {
        let mut engine = definition.engine();
        let mut created = 0_u64;
        let parents = definition.variation().parents();
        for number in 0..=definition.last {
            let before: Vec<Id> = engine.population().iter().map(Individual::id).collect();
            let batch = engine.ask().to_vec();
            generation(&mut engine, &definition);
            // The individuals of the batch, in the order of their slots,
            // have the identifiers that follow the last one.
            let born = &engine.collector().offered[usize::try_from(created).unwrap()..];
            prop_assert_eq!(born.len(), batch.len());
            for (individual, genes) in born.iter().zip(&batch) {
                prop_assert_eq!(individual.id(), Id::new(created));
                created += 1;
                prop_assert_eq!(individual.genotype(), genes);
                prop_assert_eq!(individual.born(), number);
                // Its parents are of the population before, and as many as
                // the variation asks for: none in generation 0.
                let expected = if number == 0 { 0 } else { parents };
                prop_assert_eq!(individual.parents().len(), expected);
                for parent in individual.parents() {
                    prop_assert!(before.contains(parent));
                    prop_assert!(*parent < individual.id());
                }
            }
            // No two individuals of the population share an identifier,
            // and each was created.
            let mut ids: Vec<Id> = engine.population().iter().map(Individual::id).collect();
            ids.sort_unstable();
            ids.dedup();
            prop_assert_eq!(ids.len(), definition.population);
            prop_assert!(ids.iter().all(|id| id.get() < created));
        }
        Ok(())
    });
}

/// How many genotypes of a run exist, and how many existed at most.
#[derive(Debug, Default)]
struct Census {
    alive: Cell<usize>,
    most: Cell<usize>,
}

/// A genotype that counts how many of its values exist.
#[derive(Debug)]
struct Counted {
    genes: Genes,
    census: Rc<Census>,
}

impl Counted {
    fn new(genes: Genes, census: &Rc<Census>) -> Counted {
        census.alive.set(census.alive.get() + 1);
        if census.alive.get() > census.most.get() {
            census.most.set(census.alive.get());
        }
        Counted {
            genes,
            census: Rc::clone(census),
        }
    }
}

impl Clone for Counted {
    fn clone(&self) -> Counted {
        Counted::new(self.genes.clone(), &self.census)
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.census.alive.set(self.census.alive.get() - 1);
    }
}

/// The initializer of these tests, for counted genotypes.
struct CountedFresh {
    fresh: Fresh,
    census: Rc<Census>,
}

impl Init<Counted> for CountedFresh {
    fn init(&self, rng: &mut Rng) -> Counted {
        Counted::new(self.fresh.init(rng), &self.census)
    }
}

/// The variations of these tests, for counted genotypes. A child is made
/// once, and no parent is copied.
struct CountedVariation {
    variation: Variation,
    census: Rc<Census>,
}

impl Vary<Counted> for CountedVariation {
    fn parents(&self) -> usize {
        self.variation.parents()
    }

    fn vary(&self, first: &Counted, others: &[&Counted], rng: &mut Rng) -> Counted {
        let others: Vec<&Genes> = others.iter().map(|other| &other.genes).collect();
        Counted::new(
            self.variation.vary(&first.genes, &others, rng),
            &self.census,
        )
    }
}

/// Counted values, and not bytes: the test shows that nothing accumulates,
/// and not how much memory a run needs.
// trace: INV-10 ENG-20 TH-26
#[test]
fn an_engine_holds_its_population_one_batch_and_the_champion_and_nothing_else() {
    let apart = Cell::new(0);
    check(0x0701_001a, 1_500, &definitions(), |definition| {
        let census = Rc::new(Census::default());
        let mut engine = Engine::new(
            definition.config(),
            definition.objectives(),
            Seed(definition.seed),
            CountedFresh {
                fresh: Fresh {
                    len: definition.len,
                },
                census: Rc::clone(&census),
            },
            definition.tournament(),
            CountedVariation {
                variation: definition.variation(),
                census: Rc::clone(&census),
            },
        )
        .unwrap();
        prop_assert_eq!(census.alive.get(), 0);

        let mut largest_batch = 0;
        for _ in 0..=definition.last {
            let held = engine.population().len();
            let batch = engine.ask();
            largest_batch = largest_batch.max(batch.len());
            // The population, the batch, and at most one champion apart.
            let asked = census.alive.get();
            prop_assert!(asked >= held + batch.len() && asked <= held + batch.len() + 1);
            let evaluations: Vec<Evaluation> = batch
                .iter()
                .map(|candidate| definition.evaluate(&candidate.genes))
                .collect();
            prop_assert!(engine.tell(evaluations).is_ok());

            // After the generation: the population, and the champion where
            // it is not one of the population.
            let champion = engine.champion().map(Individual::id);
            let inside = engine
                .population()
                .iter()
                .any(|one| Some(one.id()) == champion);
            let kept = usize::from(champion.is_some() && !inside);
            apart.set(apart.get() + kept);
            prop_assert_eq!(census.alive.get(), definition.population + kept);
        }
        // At no moment more than the population, one batch and the
        // champion: `tell` copies no genotype.
        prop_assert!(census.most.get() <= definition.population + largest_batch + 1);
        drop(engine);
        prop_assert_eq!(census.alive.get(), 0);
        Ok(())
    });
    if !cfg!(miri) {
        // 964 with the seed of this test, over the generations of 1,500
        // cases. Two thirds of that.
        assert!(apart.get() >= 640, "{apart:?}");
    }
}

/// A call of `tell` that is refused, and its error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wrong {
    Nothing,
    TooShort,
    TooLong,
    NoEvaluation,
}

const WRONG: [Wrong; 4] = [
    Wrong::Nothing,
    Wrong::TooShort,
    Wrong::TooLong,
    Wrong::NoEvaluation,
];

/// The kind of wrong call before each generation of a run.
fn wrong_calls() -> impl Strategy<Value = Vec<Wrong>> {
    proptest::collection::vec(select(&WRONG[..]), 7)
}

/// How often `ask` is called again before each generation of a run.
fn further_calls() -> impl Strategy<Value = Vec<usize>> {
    proptest::collection::vec(0..4_usize, 7)
}

// Under the interpreter a count is of 32 cases and is compared with nothing,
// so this test would hold nothing there.
// trace: VER-20
#[test]
#[cfg_attr(miri, ignore)]
fn the_generators_of_calls_make_each_kind_of_call() {
    // Each of four, drawn evenly: 500 of the cases, less five standard
    // deviations.
    for (seed, kind) in (0x0701_0130..).zip(WRONG) {
        let made = count(seed, &wrong_calls(), |calls| calls.first() == Some(&kind));
        at_least(made, 400, "a kind of wrong call before generation 0");
    }
    for (seed, number) in (0x0701_0138..).zip(0..4_usize) {
        let made = count(seed, &further_calls(), |calls| {
            calls.first() == Some(&number)
        });
        at_least(made, 400, "a number of further calls before generation 0");
    }
}

// trace: INV-12 ENG-14
#[test]
fn a_collector_is_offered_every_evaluated_individual_once_in_the_order_of_identifiers() {
    let cases = (definitions(), wrong_calls());
    check(0x0701_001b, 1_500, &cases, |(definition, wrong)| {
        let mut engine = definition.engine();
        let mut evaluated: Vec<(Genes, Evaluation)> = Vec::new();
        for number in 0..=definition.last {
            let batch = engine.ask().to_vec();
            let evaluations = definition.evaluations(&batch);
            let size = batch.len() as u64;

            // A batch that is refused first: nothing of it is offered.
            let before = observed(&engine);
            let refused = match wrong[usize::try_from(number).unwrap()] {
                Wrong::Nothing => None,
                Wrong::TooShort => {
                    let short = evaluations[1..].to_vec();
                    Some((
                        engine.tell(short),
                        ProtocolError::batch_size(size, size - 1),
                    ))
                }
                Wrong::TooLong => {
                    let mut long = evaluations.clone();
                    long.push(Err(Fault::Limit));
                    Some((engine.tell(long), ProtocolError::batch_size(size, size + 1)))
                }
                Wrong::NoEvaluation => {
                    Some((engine.tell(Vec::new()), ProtocolError::batch_size(size, 0)))
                }
            };
            if let Some((result, error)) = refused {
                prop_assert_eq!(result, Err(error));
                prop_assert_eq!(&observed(&engine), &before);
                prop_assert_eq!(engine.ask(), &batch[..]);
            }

            prop_assert!(engine.tell(evaluations.clone()).is_ok());
            evaluated.extend(batch.into_iter().zip(evaluations));
            // Each individual of the batch was offered when `tell`
            // returned, and none before.
            prop_assert_eq!(engine.collector().offered.len(), evaluated.len());
        }
        // Every evaluated individual, once, in the order of the
        // identifiers, which is the order of the evaluations.
        let offered = &engine.collector().offered;
        for (at, (individual, (genes, evaluation))) in offered.iter().zip(&evaluated).enumerate() {
            prop_assert_eq!(individual.id(), Id::new(at as u64));
            prop_assert_eq!(individual.genotype(), genes);
            prop_assert_eq!(individual.evaluation(), evaluation);
        }
        Ok(())
    });
}

// ---------------------------------------------------------------------------
// Every wrong call of the protocol. Each is refused with its error, and
// changes nothing that can be observed: the population, the champion, the
// number of the generation, what the collector was offered, and the batch
// that the engine asks next.

/// Engines of a definition at three places of a run: new, after generation
/// 0, and after generation 2.
fn at_three_places(definition: &Definition) -> Vec<Tested> {
    let (new, mut early, mut late) = (
        definition.engine(),
        definition.engine(),
        definition.engine(),
    );
    generations(&mut early, definition, 0);
    generations(&mut late, definition, 2);
    vec![new, early, late]
}

/// An engine of the definition that has completed the same generations.
fn twin(definition: &Definition, engine: &Tested) -> Tested {
    let mut twin = definition.engine();
    if let Some(completed) = engine.generation() {
        generations(&mut twin, definition, completed);
    }
    assert_eq!(observed(&twin), observed(engine));
    twin
}

/// The engine goes on as its twin does, which has seen no wrong call: with
/// the same batches, reports and state.
fn goes_on_as(definition: &Definition, engine: &mut Tested, twin: &mut Tested) {
    for _ in 0..2 {
        assert_eq!(engine.ask(), twin.ask());
        assert_eq!(generation(engine, definition), generation(twin, definition));
        assert_eq!(observed(engine), observed(twin));
    }
}

/// A definition with two objectives, in which every candidate is valid.
fn of_two_objectives(scheme: Scheme) -> Definition {
    Definition {
        maximized: vec![false, true],
        parents: Parents::Two,
        ..plain(4, scheme)
    }
}

const SCHEMES: [Scheme; 3] = [
    Scheme::Generational { elites: 1 },
    Scheme::Plus { offspring: 3 },
    Scheme::Comma { offspring: 6 },
];

// trace: ENG-14
#[test]
fn tell_when_nothing_was_asked_is_refused_and_changes_nothing() {
    for scheme in SCHEMES {
        let definition = of_two_objectives(scheme);
        for mut engine in at_three_places(&definition) {
            let mut twin = twin(&definition, &engine);
            let before = observed(&engine);
            // Without evaluations, and with as many as the next batch has.
            let as_many = definition.evaluations(twin.ask());
            for evaluations in [Vec::new(), as_many] {
                assert_eq!(
                    engine.tell(evaluations),
                    Err(ProtocolError::nothing_asked())
                );
                assert_eq!(observed(&engine), before);
            }
            goes_on_as(&definition, &mut engine, &mut twin);
            // After a generation is completed, nothing is asked again.
            assert_eq!(engine.tell(Vec::new()), Err(ProtocolError::nothing_asked()));
        }
    }
}

// trace: ENG-14
#[test]
fn a_batch_of_evaluations_of_the_wrong_size_is_refused_and_changes_nothing() {
    for scheme in SCHEMES {
        let definition = of_two_objectives(scheme);
        for mut engine in at_three_places(&definition) {
            let mut twin = twin(&definition, &engine);
            let batch = engine.ask().to_vec();
            let before = observed(&engine);
            let evaluations = definition.evaluations(&batch);
            let size = batch.len() as u64;

            let mut too_long = evaluations.clone();
            too_long.push(Err(Fault::Limit));
            let mut far_too_long = evaluations.clone();
            far_too_long.extend(evaluations.clone());
            let wrong = [
                (evaluations[1..].to_vec(), size - 1),
                (evaluations[..1].to_vec(), 1),
                (Vec::new(), 0),
                (too_long, size + 1),
                (far_too_long, size * 2),
            ];
            for (evaluations, got) in wrong {
                let refused = engine.tell(evaluations);
                assert_eq!(refused, Err(ProtocolError::batch_size(size, got)));
                assert_eq!(observed(&engine), before);
                // The batch is still pending, and is the same.
                assert_eq!(engine.ask(), &batch[..]);
            }
            goes_on_as(&definition, &mut engine, &mut twin);
        }
    }
}

// trace: ENG-14
#[test]
fn a_fitness_of_the_wrong_width_is_refused_and_changes_nothing() {
    for scheme in SCHEMES {
        let definition = of_two_objectives(scheme);
        for mut engine in at_three_places(&definition) {
            let mut twin = twin(&definition, &engine);
            let batch = engine.ask().to_vec();
            let before = observed(&engine);
            let evaluations = definition.evaluations(&batch);
            let last = batch.len() - 1;

            // One value, three values and no value, at the first and at
            // the last place of the batch.
            for (at, values) in [
                (0, &[1.0][..]),
                (last, &[1.0][..]),
                (0, &[1.0, 2.0, 3.0][..]),
                (last, &[1.0, 2.0, 3.0][..]),
                (last, &[][..]),
            ] {
                let mut wrong = evaluations.clone();
                wrong[at] = Fitness::new(values);
                let error = ProtocolError::fitness_width(at as u64, 2, values.len() as u64);
                assert_eq!(engine.tell(wrong), Err(error));
                assert_eq!(observed(&engine), before);
                assert_eq!(engine.ask(), &batch[..]);
            }
            // Where two are wrong, the error names the first.
            let mut wrong = evaluations.clone();
            wrong[0] = Fitness::new(&[1.0, 2.0, 3.0]);
            wrong[last] = Fitness::new(&[1.0]);
            assert_eq!(
                engine.tell(wrong),
                Err(ProtocolError::fitness_width(0, 2, 3))
            );
            assert_eq!(observed(&engine), before);

            goes_on_as(&definition, &mut engine, &mut twin);
        }
    }
}

/// An evaluator that states the given objectives, and counts its calls.
struct States<'d> {
    objectives: Objectives,
    definition: &'d Definition,
    called: Cell<u32>,
}

impl Evaluate<Genes> for States<'_> {
    fn objectives(&self) -> Objectives {
        self.objectives.clone()
    }

    fn evaluate(&self, candidate: &Genes) -> Evaluation {
        self.called.set(self.called.get() + 1);
        self.definition.evaluate(candidate)
    }
}

// trace: ENG-14
#[test]
fn step_with_an_evaluator_of_other_objectives_is_refused_and_changes_nothing() {
    let objectives = |list: &[(&str, bool)]| {
        let list = list.iter().map(|(name, maximized)| {
            if *maximized {
                Objective::maximize(name).unwrap()
            } else {
                Objective::minimize(name).unwrap()
            }
        });
        Objectives::new(list.collect()).unwrap()
    };
    for scheme in SCHEMES {
        // The objectives of the search: `objective_0`, minimized, and
        // `objective_1`, maximized.
        let definition = of_two_objectives(scheme);
        let others = [
            // Another number of objectives: fewer, and more.
            (
                objectives(&[("objective_0", false)]),
                ProtocolError::objective_count(2, 1),
            ),
            (
                objectives(&[
                    ("objective_0", false),
                    ("objective_1", true),
                    ("more", true),
                ]),
                ProtocolError::objective_count(2, 3),
            ),
            // Another name, at either place.
            (
                objectives(&[("other", false), ("objective_1", true)]),
                ProtocolError::objective_mismatch(0),
            ),
            (
                objectives(&[("objective_0", false), ("other", true)]),
                ProtocolError::objective_mismatch(1),
            ),
            // Another direction, at either place.
            (
                objectives(&[("objective_0", true), ("objective_1", true)]),
                ProtocolError::objective_mismatch(0),
            ),
            (
                objectives(&[("objective_0", false), ("objective_1", false)]),
                ProtocolError::objective_mismatch(1),
            ),
            // The same two in the other order.
            (
                objectives(&[("objective_1", true), ("objective_0", false)]),
                ProtocolError::objective_mismatch(0),
            ),
        ];
        for mut engine in at_three_places(&definition) {
            let mut twin = twin(&definition, &engine);
            let before = observed(&engine);
            for (objectives, error) in &others {
                let evaluator = States {
                    objectives: objectives.clone(),
                    definition: &definition,
                    called: Cell::new(0),
                };
                assert_eq!(step(&mut engine, &evaluator), Err(error.clone()));
                // Nothing was evaluated.
                assert_eq!(evaluator.called.get(), 0);
                assert_eq!(observed(&engine), before);
            }
            goes_on_as(&definition, &mut engine, &mut twin);

            // With the objectives of the search, `step` is one generation.
            let same = Evaluator(&definition);
            let report = step(&mut engine, &same).unwrap();
            assert_eq!(report, generation(&mut twin, &definition));
            assert_eq!(observed(&engine), observed(&twin));
        }
    }
}

// ---------------------------------------------------------------------------
// The end of the range

#[test]
fn the_generation_that_comes_next_is_counted_up_to_the_end_of_the_range() {
    let mut engine = plain(2, GENERATIONAL).engine();
    assert_eq!(engine.upcoming(), Some(0));
    for (completed, next) in [
        (0, Some(1)),
        (1, Some(2)),
        (u32::MAX - 2, Some(u32::MAX - 1)),
        (u32::MAX - 1, Some(u32::MAX)),
        (u32::MAX, None),
    ] {
        engine.generation = Some(completed);
        assert_eq!(engine.upcoming(), next);
    }
}

/// No search of that length is run here. The counter of an engine that has
/// completed two generations is set to the largest number, which is the
/// only part of its state that decides whether it has a further generation.
// trace: LIM-generations ENG-14 SAF-26
#[test]
fn after_the_generation_with_the_largest_number_an_engine_asks_nothing_and_refuses() {
    for scheme in SCHEMES {
        let definition = of_two_objectives(scheme);
        let mut engine = definition.engine();
        generations(&mut engine, &definition, 1);
        engine.generation = Some(u32::MAX);
        let before = observed(&engine);
        assert_eq!(before.generation, Some(u32::MAX));

        // `ask` returns an empty batch, however often it is called.
        assert!(engine.ask().is_empty());
        assert!(engine.ask().is_empty());
        // `tell` is refused: without evaluations, and with some.
        let refused = Err(ProtocolError::no_further_generation());
        assert_eq!(engine.tell(Vec::new()), refused);
        assert_eq!(engine.tell(vec![Err(Fault::Limit); 3]), refused);
        // `step` is refused, and evaluates nothing.
        let evaluator = States {
            objectives: definition.objectives(),
            definition: &definition,
            called: Cell::new(0),
        };
        assert_eq!(step(&mut engine, &evaluator), refused);
        assert_eq!(evaluator.called.get(), 0);
        // Nothing has changed, and the engine is not broken by it: the
        // same answers again.
        assert_eq!(observed(&engine), before);
        assert!(engine.ask().is_empty());
        assert_eq!(engine.tell(Vec::new()), refused);
        assert!(engine.broken.is_none());
    }
}

/// `tell` looks first at whether the engine is broken, and then at whether
/// it has a further generation. No engine gets into both states by its own
/// calls: after its last generation it runs no check any more. The state is
/// set here, so that the order of the rule is held and not only followed.
// trace: ENG-14
#[test]
fn a_broken_engine_at_the_end_of_the_range_returns_its_error_and_not_the_end() {
    let definition = of_two_objectives(Scheme::Plus { offspring: 3 });
    let mut engine = definition.engine();
    generations(&mut engine, &definition, 1);
    engine.generation = Some(u32::MAX);
    engine.broken = Some(broken(LINEAGE));
    assert!(engine.ask().is_empty());
    assert_eq!(engine.tell(Vec::new()), Err(broken(LINEAGE)));
    assert_eq!(
        engine.tell(vec![Err(Fault::Limit); 3]),
        Err(broken(LINEAGE))
    );
}

/// One generation before the end, an engine still asks: the streams of the
/// generation with the largest number can be made.
// trace: LIM-generations SAF-26
#[test]
fn an_engine_asks_for_the_batch_of_the_generation_with_the_largest_number() {
    let definition = of_two_objectives(Scheme::Plus { offspring: 3 });
    let mut engine = definition.engine();
    generations(&mut engine, &definition, 1);
    engine.generation = Some(u32::MAX - 1);
    let batch = engine.ask().to_vec();
    assert_eq!(batch.len(), 3);

    // It is the batch of the slow statement for that generation.
    let mut model = Model::new(&definition);
    model.population = engine.population().to_vec();
    model.generation = Some(u32::MAX - 1);
    let expected: Vec<Genes> = model.batch().into_iter().map(|(genes, _)| genes).collect();
    assert_eq!(batch, expected);
}

// ---------------------------------------------------------------------------
// A broken engine

fn broken(check: &'static str) -> ProtocolError {
    ProtocolError::broken_invariant(check)
}

/// What a broken engine does from then on: it asks nothing, every `tell`
/// returns the same error, and its population, its champion and the number
/// of its generation stay those of its last completed generation.
fn stays_broken(engine: &mut Tested, error: &ProtocolError, completed: &Observed) {
    for _ in 0..3 {
        assert!(engine.ask().is_empty());
        assert_eq!(engine.tell(Vec::new()), Err(error.clone()));
        assert_eq!(engine.tell(vec![Err(Fault::Limit); 3]), Err(error.clone()));
        let now = observed(engine);
        assert_eq!(now.population, completed.population);
        assert_eq!(now.champion, completed.champion);
        assert_eq!(now.generation, completed.generation);
    }
}

/// A builder of the report refuses: the report of the generation before is
/// replaced by that of another search, which announced a batch of another
/// size.
// trace: ENG-14 SAF-21
#[test]
fn a_refusal_of_a_builder_of_the_report_is_returned_and_breaks_the_engine() {
    for scheme in SCHEMES {
        let definition = of_two_objectives(scheme);
        let other = Definition {
            scheme: Scheme::Plus { offspring: 5 },
            ..definition.clone()
        };
        for completed in [0, 2] {
            let mut engine = definition.engine();
            generations(&mut engine, &definition, completed);
            let mut another = other.engine();
            let foreign = generations(&mut another, &other, completed).pop();
            engine.last = foreign;

            let before = observed(&engine);
            let batch = engine.ask().to_vec();
            let refused = engine.tell(definition.evaluations(&batch));
            let error = broken("the batch has the size that the report before gave as the next");
            assert_eq!(refused, Err(error.clone()));

            // The collector was offered the batch that could not be
            // completed, and nothing after it.
            let offered = observed(&engine).offered;
            assert_eq!(offered.len(), before.offered.len() + batch.len());
            stays_broken(&mut engine, &error, &before);
            assert_eq!(observed(&engine).offered, offered);
        }
    }
}

// trace: ENG-14 SAF-26
#[test]
fn identifiers_that_run_out_break_the_engine_before_the_collector_is_offered_anything() {
    let definition = of_two_objectives(Scheme::Plus { offspring: 3 });
    let mut engine = definition.engine();
    generations(&mut engine, &definition, 1);
    // Three candidates, and two identifiers left.
    engine.next_id = u64::MAX - 2;
    let before = observed(&engine);
    let batch = engine.ask().to_vec();
    let refused = engine.tell(definition.evaluations(&batch));
    assert_eq!(refused, Err(broken(IDENTIFIERS)));
    assert_eq!(observed(&engine), before);
    stays_broken(&mut engine, &broken(IDENTIFIERS), &before);
    assert_eq!(observed(&engine), before);

    // A batch that is refused is refused first, and breaks nothing: the
    // identifiers are counted for a batch that is taken.
    let mut engine = definition.engine();
    generations(&mut engine, &definition, 1);
    engine.next_id = u64::MAX - 2;
    let before = observed(&engine);
    let batch = engine.ask().to_vec();
    let evaluations = definition.evaluations(&batch);
    let refused = engine.tell(evaluations[1..].to_vec());
    assert_eq!(refused, Err(ProtocolError::batch_size(3, 2)));
    let mut too_wide = evaluations.clone();
    too_wide[2] = Fitness::new(&[1.0, 2.0, 3.0]);
    let refused = engine.tell(too_wide);
    assert_eq!(refused, Err(ProtocolError::fitness_width(2, 2, 3)));
    assert!(engine.broken.is_none());
    assert_eq!(observed(&engine), before);
    assert_eq!(engine.ask(), &batch[..]);

    // With as many identifiers left as candidates, the generation is
    // completed: the last identifier is the largest number but one.
    let mut engine = definition.engine();
    generations(&mut engine, &definition, 1);
    engine.next_id = u64::MAX - 3;
    generation(&mut engine, &definition);
    let last = engine.collector().offered.last().map(Individual::id);
    assert_eq!(last, Some(Id::new(u64::MAX - 1)));
}

// trace: ENG-14
#[test]
fn a_batch_whose_parents_are_not_those_of_its_candidates_breaks_the_engine() {
    let definition = of_two_objectives(Scheme::Plus { offspring: 3 });
    let tamper: [fn(&mut Pending<Genes>); 3] = [
        |pending| pending.lineage.truncate(pending.lineage.len() - 1),
        |pending| pending.lineage.push(Id::new(0)),
        |pending| pending.parents = 3,
    ];
    for tamper in tamper {
        let mut engine = definition.engine();
        generations(&mut engine, &definition, 1);
        let before = observed(&engine);
        let batch = engine.ask().to_vec();
        tamper(&mut engine.pending);
        let refused = engine.tell(definition.evaluations(&batch));
        assert_eq!(refused, Err(broken(LINEAGE)));
        // Nothing was offered to the collector.
        assert_eq!(observed(&engine), before);
        stays_broken(&mut engine, &broken(LINEAGE), &before);
    }
}

// trace: ENG-14
#[test]
fn a_population_from_which_no_parent_can_be_chosen_breaks_the_engine_when_it_is_asked() {
    let definition = of_two_objectives(Scheme::Plus { offspring: 3 });
    let mut engine = definition.engine();
    generations(&mut engine, &definition, 1);
    engine.population.truncate(0);
    let before = observed(&engine);
    // `ask` has no error: the batch is empty, and `tell` returns the error.
    assert!(engine.ask().is_empty());
    assert_eq!(engine.tell(Vec::new()), Err(broken(SELECTION)));
    stays_broken(&mut engine, &broken(SELECTION), &before);
    assert_eq!(observed(&engine), before);
}

// trace: ENG-14
#[test]
fn a_report_with_another_number_than_the_engine_counted_breaks_the_engine() {
    let definition = of_two_objectives(Scheme::Plus { offspring: 3 });
    // The engine counts one generation more than its reports do, two more,
    // and one less.
    for counted in [3, 4, 1] {
        let mut engine = definition.engine();
        generations(&mut engine, &definition, 2);
        engine.generation = Some(counted);
        let before = observed(&engine);
        let batch = engine.ask().to_vec();
        let refused = engine.tell(definition.evaluations(&batch));
        assert_eq!(refused, Err(broken(COUNTER)), "{counted}");
        stays_broken(&mut engine, &broken(COUNTER), &before);
    }
}

/// A collector that panics when it is offered the individual with a stated
/// identifier.
#[derive(Debug, Default)]
struct Explodes {
    at: Option<u64>,
    offered: Vec<Id>,
}

impl Collect<Genes> for Explodes {
    fn offer(&mut self, individual: &Individual<Genes>) {
        assert!(
            Some(individual.id().get()) != self.at,
            "the collector of this test panics"
        );
        self.offered.push(individual.id());
    }
}

// trace: ENG-14 INV-12
#[test]
fn an_engine_whose_collector_panicked_is_broken_and_offers_nothing_a_second_time() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    let definition = of_two_objectives(Scheme::Plus { offspring: 3 });
    let mut engine = Engine::with_collector(
        definition.config(),
        definition.objectives(),
        Seed(definition.seed),
        Fresh {
            len: definition.len,
        },
        definition.tournament(),
        definition.variation(),
        // The population has four individuals, so this is the second
        // candidate of generation 1.
        Explodes {
            at: Some(5),
            offered: Vec::new(),
        },
    )
    .unwrap();
    let evaluations = definition.evaluations(engine.ask());
    engine.tell(evaluations).unwrap();
    let population = engine.population().to_vec();
    let champion = engine.champion().cloned();

    let evaluations = definition.evaluations(engine.ask());
    let panicked = catch_unwind(AssertUnwindSafe(|| engine.tell(evaluations)));
    assert!(panicked.is_err());

    // The caller caught the panic. The engine is broken: it asks nothing,
    // and it offers no individual again.
    let offered: Vec<Id> = (0..5).map(Id::new).collect();
    assert_eq!(engine.collector().offered, offered);
    for _ in 0..3 {
        assert!(engine.ask().is_empty());
        assert_eq!(engine.tell(Vec::new()), Err(broken(COLLECTOR)));
        assert_eq!(
            engine.tell(vec![Err(Fault::Limit); 3]),
            Err(broken(COLLECTOR))
        );
        assert_eq!(engine.collector().offered, offered);
    }
    // What it holds is what it held after its last completed generation.
    assert_eq!(engine.generation(), Some(0));
    assert_eq!(engine.population(), &population[..]);
    assert_eq!(engine.champion(), champion.as_ref());
}

/// An initializer that panics when it makes a stated genotype of a run.
#[derive(Debug)]
struct Fails {
    fresh: Fresh,
    at: Cell<Option<usize>>,
    made: Cell<usize>,
}

impl Init<Genes> for Fails {
    fn init(&self, rng: &mut Rng) -> Genes {
        assert!(
            Some(self.made.get()) != self.at.get(),
            "the initializer of this test panics"
        );
        self.made.set(self.made.get() + 1);
        self.fresh.init(rng)
    }
}

#[test]
fn an_initializer_that_panics_while_a_batch_is_made_leaves_no_half_of_a_batch() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    let definition = of_two_objectives(Scheme::Plus { offspring: 3 });
    let fails = Fails {
        fresh: Fresh {
            len: definition.len,
        },
        at: Cell::new(Some(2)),
        made: Cell::new(0),
    };
    let mut engine = Engine::with_collector(
        definition.config(),
        definition.objectives(),
        Seed(definition.seed),
        &fails,
        definition.tournament(),
        definition.variation(),
        Record::default(),
    )
    .unwrap();
    let panicked = catch_unwind(AssertUnwindSafe(|| engine.ask().len()));
    assert!(panicked.is_err());
    assert_eq!(fails.made.get(), 2);

    // Nothing is pending: a `tell` has nothing to complete.
    assert_eq!(engine.tell(Vec::new()), Err(ProtocolError::nothing_asked()));
    assert_eq!(engine.generation(), None);

    // Asked again, with a part that does not panic, the engine makes the
    // whole batch: the one of an engine that never met a panic.
    fails.at.set(None);
    let batch = engine.ask().to_vec();
    assert_eq!(batch, definition.engine().ask());
}

/// A variation that panics when it makes a stated child of a run.
#[derive(Debug)]
struct FailsToVary {
    inner: Variation,
    at: Cell<Option<usize>>,
    made: Cell<usize>,
}

impl Vary<Genes> for FailsToVary {
    fn parents(&self) -> usize {
        self.inner.parents()
    }

    fn vary(&self, first: &Genes, others: &[&Genes], rng: &mut Rng) -> Genes {
        assert!(
            Some(self.made.get()) != self.at.get(),
            "the variation of this test panics"
        );
        self.made.set(self.made.get() + 1);
        self.inner.vary(first, others, rng)
    }
}

#[test]
fn a_variation_that_panics_while_a_batch_is_made_leaves_no_half_of_a_batch() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    let definition = of_two_objectives(Scheme::Plus { offspring: 3 });
    let fails = FailsToVary {
        inner: definition.variation(),
        at: Cell::new(Some(2)),
        made: Cell::new(0),
    };
    let mut engine = Engine::with_collector(
        definition.config(),
        definition.objectives(),
        Seed(definition.seed),
        Fresh {
            len: definition.len,
        },
        definition.tournament(),
        &fails,
        Record::default(),
    )
    .unwrap();
    // Generation 0, which the initializer makes. An engine that never meets
    // a panic goes the same way.
    let mut untroubled = definition.engine();
    for engine in [
        &mut engine as &mut dyn Search<Genotype = Genes>,
        &mut untroubled,
    ] {
        let batch = engine.ask().to_vec();
        engine.tell(definition.evaluations(&batch)).unwrap();
    }
    let population = engine.population().to_vec();
    let offered = engine.collector().offered.len();

    // The third child of generation 1 is not made.
    let panicked = catch_unwind(AssertUnwindSafe(|| engine.ask().len()));
    assert!(panicked.is_err());
    assert_eq!(fails.made.get(), 2);

    // Nothing is pending, and the engine is as it was after generation 0.
    assert_eq!(engine.tell(Vec::new()), Err(ProtocolError::nothing_asked()));
    assert_eq!(engine.generation(), Some(0));
    assert_eq!(engine.population(), &population[..]);
    assert_eq!(engine.collector().offered.len(), offered);

    // Asked again, with a variation that does not panic, the engine makes
    // the whole batch: the one of the engine that never met a panic.
    fails.at.set(None);
    let batch = engine.ask().to_vec();
    assert_eq!(batch, untroubled.ask());
}
