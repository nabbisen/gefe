//! The faults of a candidate, and their counts.

#[cfg(test)]
mod tests;

/// Why one candidate has no fitness.
///
/// A candidate that fails is routine in an evolutionary search: an
/// expression divides by zero, a genotype has no phenotype, an evaluation
/// would take too long. Such a candidate is not an error and does not end
/// the run. It is an invalid individual: it has a fault in the place of a
/// fitness, it ranks after every valid individual, and every report of a
/// generation counts it under its kind.
///
/// A fault carries no text and no further value: it is counted by kind.
///
/// A later version of gefe can add a kind, so code that reads a fault has an
/// arm for the kinds that it does not know.
///
/// # Examples
///
/// ```
/// use gefe_core::{Evaluation, Fault, Fitness};
///
/// let evaluation: Evaluation = Fitness::new(&[f64::NAN]);
/// assert_eq!(evaluation, Err(Fault::Undefined));
/// assert_eq!(Fault::Undefined.as_str(), "undefined");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Fault {
    /// The genotype has no phenotype.
    Mapping,
    /// The evaluation met a value that is not a finite number.
    Undefined,
    /// The evaluation would cost more than the budget allows.
    Budget,
    /// The candidate is larger than a limit on its size.
    Limit,
    /// The candidate is outside what the problem allows: outside its search
    /// space, or refused by a constraint of the evaluator.
    Infeasible,
}

impl Fault {
    /// The identifier of the kind, as files and summaries write it:
    /// `mapping`, `undefined`, `budget`, `limit` or `infeasible`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Fault::Mapping => "mapping",
            Fault::Undefined => "undefined",
            Fault::Budget => "budget",
            Fault::Limit => "limit",
            Fault::Infeasible => "infeasible",
        }
    }
}

/// How many candidates of one batch had each kind of fault.
///
/// A report of a generation holds these counts, so that failing candidates
/// are seen: a search in which most candidates are undefined shows it in its
/// first report.
///
/// The counts are made by the check of a batch,
/// [`BatchCounts::check`](crate::BatchCounts::check), and by nothing else.
///
/// # Examples
///
/// ```
/// use gefe_core::{BatchCounts, Fault, Fitness, Objective, Objectives};
///
/// let objectives = Objectives::single(Objective::minimize("error")?);
/// let batch = ["a", "b", "c"];
/// let evaluations = [Fitness::new(&[1.0]), Err(Fault::Budget), Fitness::new(&[f64::NAN])];
/// let counts = BatchCounts::check(&objectives, &batch, &evaluations)?;
///
/// let faults = counts.faults();
/// assert_eq!(faults.get(Fault::Budget), 1);
/// assert_eq!(faults.get(Fault::Undefined), 1);
/// assert_eq!(faults.get(Fault::Mapping), 0);
/// assert_eq!(faults.total(), 2);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaultCounts {
    // One count for each kind, by name: a kind that is added does not build
    // until it has its count here, in `get` and in `iter`.
    //
    // The counts are those of the candidates of one batch, each counted
    // once. Their sum is at most the size of that batch, so it does not
    // overflow. What makes these counts keeps that.
    mapping: u64,
    undefined: u64,
    budget: u64,
    limit: u64,
    infeasible: u64,
}

impl FaultCounts {
    /// The counts of a batch in which no candidate has a fault yet.
    pub(crate) fn none() -> FaultCounts {
        FaultCounts {
            mapping: 0,
            undefined: 0,
            budget: 0,
            limit: 0,
            infeasible: 0,
        }
    }

    /// One more candidate with the fault `fault`.
    ///
    /// The caller counts each candidate of one batch once. A batch is a
    /// slice, so no count passes the largest length of one.
    pub(crate) fn count(&mut self, fault: Fault) {
        match fault {
            Fault::Mapping => self.mapping += 1,
            Fault::Undefined => self.undefined += 1,
            Fault::Budget => self.budget += 1,
            Fault::Limit => self.limit += 1,
            Fault::Infeasible => self.infeasible += 1,
        }
    }

    /// The number of candidates with the fault `fault`.
    #[must_use]
    pub fn get(&self, fault: Fault) -> u64 {
        match fault {
            Fault::Mapping => self.mapping,
            Fault::Undefined => self.undefined,
            Fault::Budget => self.budget,
            Fault::Limit => self.limit,
            Fault::Infeasible => self.infeasible,
        }
    }

    /// The number of candidates with a fault of any kind.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.mapping + self.undefined + self.budget + self.limit + self.infeasible
    }

    /// Each kind with its count, in the order in which the kinds are
    /// declared, the kinds without a candidate among them.
    pub fn iter(&self) -> impl Iterator<Item = (Fault, u64)> {
        [
            (Fault::Mapping, self.mapping),
            (Fault::Undefined, self.undefined),
            (Fault::Budget, self.budget),
            (Fault::Limit, self.limit),
            (Fault::Infeasible, self.infeasible),
        ]
        .into_iter()
    }
}
