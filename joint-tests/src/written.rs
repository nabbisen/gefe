//! A champion and a report as text, as the pinned files hold them: one value
//! on each line, and every float as the 16 hexadecimal digits of its bits, so
//! that two texts are equal only where every bit is.

use std::fmt::Write;

use gefe_core::{Fault, Fitness, GenerationReport, Individual};

#[cfg(test)]
mod tests;

/// A genotype as text.
pub(crate) trait Written {
    fn written(&self) -> String;
}

/// A bit for each position, `1` where it is set.
impl Written for Vec<bool> {
    fn written(&self) -> String {
        self.iter()
            .map(|&bit| if bit { '1' } else { '0' })
            .collect()
    }
}

/// The bits of each value, separated by spaces.
impl Written for Vec<f64> {
    fn written(&self) -> String {
        floats(self)
    }
}

/// Each float as its bits, separated by spaces.
fn floats(values: &[f64]) -> String {
    let each: Vec<String> = values.iter().map(|&value| float(value)).collect();
    each.join(" ")
}

fn float(value: f64) -> String {
    format!("{:016x}", value.to_bits())
}

/// The values of a fitness, or `none`.
fn fitness(fitness: Option<&Fitness>) -> String {
    fitness.map_or_else(|| "none".to_owned(), |fitness| floats(fitness.values()))
}

/// A float that a report may not have, or `none`.
fn optional(value: Option<f64>) -> String {
    value.map_or_else(|| "none".to_owned(), float)
}

/// The champion: its identifier, the generation in which it was born, its
/// parents, its genotype and its fitness. A champion has one: it is the best
/// valid individual of its search.
pub(crate) fn champion_text<G: Written>(champion: Option<&Individual<G>>) -> String {
    let Some(champion) = champion else {
        return "champion none\n".to_owned();
    };
    let mut parents = String::new();
    for parent in champion.parents() {
        write!(parents, " {}", parent.get()).unwrap();
    }
    let fitness = champion
        .evaluation()
        .as_ref()
        .expect("a champion has a fitness");
    format!(
        "champion {}\nborn {}\nparents{parents}\ngenotype {}\nfitness {}\n",
        champion.id().get(),
        champion.born(),
        champion.genotype().written(),
        floats(fitness.values()),
    )
}

/// Every value that a report gives.
pub(crate) fn report_text(report: &GenerationReport) -> String {
    let mut text = String::new();
    let batch = report.batch();
    let population = report.population();
    let faults: Vec<String> = batch
        .faults()
        .iter()
        .map(|(fault, count): (Fault, u64)| format!("{} {count}", fault.as_str()))
        .collect();
    writeln!(text, "generation {}", report.generation()).unwrap();
    writeln!(text, "direction {}", report.direction().as_str()).unwrap();
    writeln!(text, "evaluations {}", report.evaluations()).unwrap();
    writeln!(text, "batch evaluated {}", batch.evaluated()).unwrap();
    writeln!(text, "batch valid {}", batch.valid()).unwrap();
    writeln!(text, "batch faults {}", faults.join(" ")).unwrap();
    writeln!(text, "batch best {}", fitness(batch.best())).unwrap();
    writeln!(text, "population valid {}", population.valid()).unwrap();
    writeln!(text, "population distinct {}", population.distinct()).unwrap();
    writeln!(text, "population best {}", optional(population.best())).unwrap();
    writeln!(text, "population median {}", optional(population.median())).unwrap();
    writeln!(text, "population worst {}", optional(population.worst())).unwrap();
    writeln!(text, "population mean {}", optional(population.mean())).unwrap();
    match report.champion() {
        Some(champion) => {
            writeln!(text, "champion id {}", champion.id().get()).unwrap();
            writeln!(
                text,
                "champion fitness {}",
                floats(champion.fitness().values())
            )
            .unwrap();
            writeln!(text, "champion value {}", float(champion.value())).unwrap();
        }
        None => writeln!(text, "champion none").unwrap(),
    }
    writeln!(text, "improved {}", report.improved()).unwrap();
    writeln!(text, "stagnant {}", report.stagnant()).unwrap();
    writeln!(text, "next batch {}", report.next_batch()).unwrap();
    text
}
