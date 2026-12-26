//! The runs that are pinned: at least the eight that RFC 001 names, under
//! "Joint tests, and the example".
//!
//! Between them they use every scheme, both rules for ties, every part of
//! `gefe-ga`, both standard variations and an evaluator that gives a fault for
//! about a quarter of the candidates.
//! Each is small enough for the interpreter: a population of at most 32 and
//! at most 20 generations.
//!
//! **A change to a definition changes a pinned file,** which is a change of
//! results: it is reviewed before it reaches the main branch.

use gefe_core::{
    Evaluate, Evaluation, Fault, Init, Objectives, Probability, Search, Seed, Ties, Vary,
};
use gefe_engine::{Config, Cross, Engine, MutateOnly, Scheme, Tournament};
use gefe_ga::{OnePointCrossover, TwoPointCrossover, UniformCrossover};

use crate::problems::{bit_counting, bit_space, quadratic, real_space};

/// The last generation of every pinned run. With generation 0 that is 20
/// generations, the most that the RFC allows.
pub(crate) const GENERATIONS: u32 = 19;

/// A search that is ready to run, with the evaluator that it runs with.
pub(crate) struct Definition<G> {
    pub(crate) search: Box<dyn Search<Genotype = G>>,
    pub(crate) evaluator: Box<dyn Evaluate<G>>,
}

/// An engine for `evaluator`, with its objectives.
fn definition<G, I, V>(
    config: Config,
    seed: u64,
    evaluator: impl Evaluate<G> + 'static,
    init: I,
    tournament: usize,
    vary: V,
) -> Definition<G>
where
    G: Clone + 'static,
    I: Init<G> + 'static,
    V: Vary<G> + 'static,
{
    let engine = Engine::new(
        config,
        evaluator.objectives(),
        Seed(seed),
        init,
        Tournament::new(tournament).unwrap(),
        vary,
    )
    .unwrap();
    Definition {
        search: Box::new(engine),
        evaluator: Box::new(evaluator),
    }
}

fn chance(value: f64) -> Probability {
    Probability::new(value).unwrap()
}

pub(crate) fn bit_counting_generational() -> Definition<Vec<bool>> {
    let space = bit_space().unwrap();
    definition(
        Config::new(32, Scheme::Generational { elites: 1 }, Ties::Older),
        0x0901_0001,
        bit_counting(),
        space.initializer(),
        2,
        Cross::new(
            OnePointCrossover,
            chance(0.9),
            space.flip(chance(1.0 / 64.0)),
        ),
    )
}

pub(crate) fn bit_counting_plus() -> Definition<Vec<bool>> {
    let space = bit_space().unwrap();
    definition(
        Config::new(32, Scheme::Plus { offspring: 32 }, Ties::Older),
        0x0901_0002,
        bit_counting(),
        space.initializer(),
        3,
        Cross::new(
            TwoPointCrossover,
            chance(0.9),
            space.flip(chance(1.0 / 64.0)),
        ),
    )
}

pub(crate) fn bit_counting_comma() -> Definition<Vec<bool>> {
    let space = bit_space().unwrap();
    definition(
        Config::new(16, Scheme::Comma { offspring: 32 }, Ties::Older),
        0x0901_0003,
        bit_counting(),
        space.initializer(),
        2,
        Cross::new(
            UniformCrossover,
            chance(0.5),
            space.flip(chance(1.0 / 32.0)),
        ),
    )
}

pub(crate) fn quadratic_generational() -> Definition<Vec<f64>> {
    let space = real_space().unwrap();
    let mutate = space.gaussian(chance(0.1), 0.5).unwrap();
    definition(
        Config::new(32, Scheme::Generational { elites: 1 }, Ties::Older),
        0x0901_0004,
        quadratic(),
        space.initializer(),
        3,
        Cross::new(OnePointCrossover, chance(0.9), mutate),
    )
}

pub(crate) fn quadratic_plus() -> Definition<Vec<f64>> {
    let space = real_space().unwrap();
    definition(
        Config::new(32, Scheme::Plus { offspring: 32 }, Ties::Older),
        0x0901_0005,
        quadratic(),
        space.initializer(),
        2,
        MutateOnly::new(space.reset(chance(0.2))),
    )
}

pub(crate) fn quadratic_comma() -> Definition<Vec<f64>> {
    let space = real_space().unwrap();
    let mutate = space.gaussian(chance(0.2), 0.1).unwrap();
    definition(
        Config::new(16, Scheme::Comma { offspring: 32 }, Ties::Older),
        0x0901_0006,
        quadratic(),
        space.initializer(),
        2,
        Cross::new(UniformCrossover, chance(0.7), mutate),
    )
}

/// Bit counting, where many individuals have equal fitness, so that the rule
/// for ties decides.
pub(crate) fn ties_newer() -> Definition<Vec<bool>> {
    bit_counting_under(Ties::Newer)
}

/// The definition of [`ties_newer`] under either rule, so that a test can
/// show that the rule decides something in it.
pub(crate) fn bit_counting_under(ties: Ties) -> Definition<Vec<bool>> {
    let space = bit_space().unwrap();
    definition(
        Config::new(32, Scheme::Generational { elites: 4 }, ties),
        0x0901_0007,
        bit_counting(),
        space.initializer(),
        2,
        Cross::new(
            TwoPointCrossover,
            chance(0.9),
            space.flip(chance(1.0 / 64.0)),
        ),
    )
}

/// The quadratic problem, in which about a quarter of all candidates is
/// infeasible: those for which the lowest two bits of the XOR of the bits of
/// all their values are both clear.
///
/// The rule reads the whole candidate, and not where it lies in the space. A
/// part of the space that is infeasible would not do: the search leaves it,
/// and the faults with it. What share the pinned run has is held by a test in
/// `determinism`.
struct QuarterInfeasible;

impl Evaluate<Vec<f64>> for QuarterInfeasible {
    fn objectives(&self) -> Objectives {
        quadratic().objectives()
    }

    fn evaluate(&self, candidate: &Vec<f64>) -> Evaluation {
        let mixed = candidate
            .iter()
            .fold(0, |mixed, value| mixed ^ value.to_bits());
        if mixed.trailing_zeros() >= 2 {
            Err(Fault::Infeasible)
        } else {
            quadratic().evaluate(candidate)
        }
    }
}

pub(crate) fn faulty_evaluator() -> Definition<Vec<f64>> {
    let space = real_space().unwrap();
    let mutate = space.gaussian(chance(0.2), 0.3).unwrap();
    definition(
        Config::new(32, Scheme::Generational { elites: 2 }, Ties::Older),
        0x0901_0008,
        QuarterInfeasible,
        space.initializer(),
        3,
        Cross::new(TwoPointCrossover, chance(0.9), mutate),
    )
}

/// Calls a generic function for each pinned definition, by its builder.
macro_rules! for_each_definition {
    ($check:ident) => {
        $check(crate::definitions::bit_counting_generational);
        $check(crate::definitions::bit_counting_plus);
        $check(crate::definitions::bit_counting_comma);
        $check(crate::definitions::quadratic_generational);
        $check(crate::definitions::quadratic_plus);
        $check(crate::definitions::quadratic_comma);
        $check(crate::definitions::ties_newer);
        $check(crate::definitions::faulty_evaluator);
    };
}
pub(crate) use for_each_definition;
