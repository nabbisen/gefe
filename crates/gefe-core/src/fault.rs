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

/// How many candidates had each kind of fault.
///
/// A report of a generation holds these counts of its batch, so that failing
/// candidates are seen: a search in which most candidates are undefined shows
/// it in its first report.
///
/// A value is the counts of one batch, which the check of a batch makes,
/// [`BatchCounts::check`](crate::BatchCounts::check), or the sum of several,
/// which [`checked_add`](FaultCounts::checked_add) makes.
/// [`zero`](FaultCounts::zero) is where a sum starts.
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
    // once, or the sum of several such values. Their total fits in 64 bits: a
    // batch is a slice, and `checked_add` refuses a sum whose total would not
    // fit. What makes these counts keeps that.
    mapping: u64,
    undefined: u64,
    budget: u64,
    limit: u64,
    infeasible: u64,
}

impl FaultCounts {
    /// Every kind at zero: the counts of no candidate, and where a sum of
    /// counts starts.
    ///
    /// # Examples
    ///
    /// ```
    /// use gefe_core::{Fault, FaultCounts};
    ///
    /// let zero = FaultCounts::zero();
    /// assert_eq!(zero.total(), 0);
    /// assert_eq!(zero.get(Fault::Budget), 0);
    /// assert_eq!(zero.checked_add(&zero), Some(FaultCounts::zero()));
    /// ```
    #[must_use]
    pub fn zero() -> FaultCounts {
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

    /// The counts of both: for each kind, the count of `self` and that of
    /// `other`, added.
    ///
    /// `None` where the [total](FaultCounts::total) of the result would pass
    /// 18,446,744,073,709,551,615, the largest number of 64 bits: also where
    /// each kind by itself would fit. So the total of every sum that is given
    /// fits. Neither value is changed.
    ///
    /// A report has the counts of its own batch, and no running total of
    /// them. Whoever wants the faults of a run adds the counts of every
    /// report.
    ///
    /// # Examples
    ///
    /// The faults of the first two generations of a search:
    ///
    /// ```
    /// use gefe_core::{BatchCounts, Fault, FaultCounts, Fitness, GenerationReport, Id};
    /// use gefe_core::{Individual, Objective, Objectives, Ranking, Ties};
    ///
    /// let objectives = Objectives::single(Objective::minimize("error")?);
    ///
    /// // Generation 0: one candidate of two has a fault.
    /// let evaluations = [Fitness::new(&[3.0]), Err(Fault::Budget)];
    /// let batch = BatchCounts::check(&objectives, &["a", "b"], &evaluations)?;
    /// let best = Individual::new(Id::new(0), 0, &[], "a", Fitness::new(&[3.0]));
    /// let population = Ranking::sort(&objectives, Ties::Older, vec![best]);
    /// let first = GenerationReport::first(batch, &population, population.first(), 2)?;
    ///
    /// // Generation 1: both of its candidates have one.
    /// let evaluations = [Err(Fault::Budget), Err(Fault::Mapping)];
    /// let batch = BatchCounts::check(&objectives, &["c", "d"], &evaluations)?;
    /// let second = first.next(batch, &population, population.first(), 0)?;
    ///
    /// let mut faults = FaultCounts::zero();
    /// for report in [&first, &second] {
    ///     faults = faults
    ///         .checked_add(report.batch().faults())
    ///         .ok_or("more faults than 64 bits can count")?;
    /// }
    /// assert_eq!(faults.get(Fault::Budget), 2);
    /// assert_eq!(faults.get(Fault::Mapping), 1);
    /// assert_eq!(faults.total(), 3);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn checked_add(&self, other: &FaultCounts) -> Option<FaultCounts> {
        let sum = FaultCounts {
            mapping: self.mapping.checked_add(other.mapping)?,
            undefined: self.undefined.checked_add(other.undefined)?,
            budget: self.budget.checked_add(other.budget)?,
            limit: self.limit.checked_add(other.limit)?,
            infeasible: self.infeasible.checked_add(other.infeasible)?,
        };
        // The kinds fit, and their total has to fit too.
        sum.iter()
            .try_fold(0_u64, |total, (_, count)| total.checked_add(count))?;
        Some(sum)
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
