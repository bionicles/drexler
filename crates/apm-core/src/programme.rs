//! What to find out next, and what that costs.
//!
//! Whether this factory could work hangs on some two dozen open questions. For each we hold a *belief*: how likely every
//! possible answer is, given what is known today, and a limit beyond which the design as drawn fails. An experiment
//! narrows some beliefs, for a price. The planner buys the experiments that are expected to say most about those limits
//! for each dollar. After every result it updates the beliefs by Bayes' rule and plans again.
//!
//! The answers are only as good as the ranges and prices in [`QUESTIONS`] and [`EXPERIMENTS`]. Those are estimates.

mod belief;
mod data;
mod design;
mod plan;

pub use belief::{Belief, Look};
pub use data::{EXPERIMENTS, LATER, PRECEDENTS, QUESTIONS};
pub use design::{CHANGES, Change, Design};
pub use plan::{News, Plan, Programme, Step};

use serde::Serialize;

/// How the plausible answers to a question are spread.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Prior {
    /// Over factors of ten: lowest, middle and highest plausible value. One answer in twenty lies below the lowest, and
    /// one in twenty above the highest.
    Decades([f64; 3]),
    /// The same, over plain numbers.
    Plain([f64; 3]),
    /// A question to be answered with yes or no, and the chance of a yes.
    Yes(f64),
}

/// Which answers the design can live with.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Limit {
    /// This or less.
    AtMost(f64),
    /// This or more.
    AtLeast(f64),
    /// The answer has to be yes.
    Yes,
}

/// What a bad answer would mean. Our judgement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Stake {
    /// We know no way round it.
    Everything,
    /// A large part has to be designed afresh, in a way that is known in outline.
    Redesign,
    /// It would work, but slower, colder or dearer.
    Slower,
}

impl Stake {
    /// How much a bit of knowledge about it counts.
    pub const fn weight(self) -> f64 {
        match self {
            Self::Everything => 1.0,
            Self::Redesign => 0.5,
            Self::Slower => 0.2,
        }
    }
}

/// Something that has to be known before anyone could build this.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Question {
    /// Short name that experiments refer to.
    pub id: &'static str,
    /// The question.
    pub ask: &'static str,
    /// Unit of the answer.
    pub unit: &'static str,
    /// What we believe today.
    pub prior: Prior,
    /// What the design can live with.
    pub limit: Limit,
    /// What a bad answer would mean.
    pub stake: Stake,
    /// What happens beyond the limit.
    pub otherwise: &'static str,
    /// Where the range comes from.
    pub basis: &'static str,
}

/// How an experiment is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Kind {
    /// On a computer.
    Computed,
    /// On a laboratory bench.
    Bench,
    /// With parts made in a clean room.
    CleanRoom,
    /// Atom by atom, with a scanning probe.
    Probe,
}

/// What an experiment says about one question.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Reading {
    /// Which question.
    pub question: &'static str,
    /// How far off it may be (one standard deviation), in decades, in plain units or, for yes or no, on a scale from 0 to 1.
    /// For computations and stand-ins that includes how far they may be from the real thing.
    pub error: f64,
}

/// Something one could pay for.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Experiment {
    /// Short name.
    pub id: &'static str,
    /// What it is called.
    pub name: &'static str,
    /// What is done.
    pub how: &'static str,
    /// How it is done.
    pub kind: Kind,
    /// What it tells.
    pub readings: &'static [Reading],
    /// Chance that it gives an answer at all.
    pub chance: f64,
    /// Lowest and highest price, dollars of 2026.
    pub cost: [f64; 2],
    /// Shortest and longest time, months.
    pub months: [f64; 2],
    /// Experiments that have to come first.
    pub needs: &'static [&'static str],
    /// A question that has to be answered well before this makes sense.
    pub only_if: Option<&'static str>,
}

/// The middle between a lowest and a highest estimate that may be far apart.
fn middle([low, high]: [f64; 2]) -> f64 {
    (low * high).sqrt()
}

impl Experiment {
    /// The price that plans reckon with.
    pub fn price(&self) -> f64 {
        middle(self.cost)
    }
    /// The time that plans reckon with, months.
    pub fn duration(&self) -> f64 {
        middle(self.months)
    }
}

/// An answer that has come in.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Finding {
    /// Which experiment.
    pub experiment: &'static str,
    /// What it found, question by question. Nothing, if it failed.
    pub answers: &'static [(&'static str, f64)],
}

/// Results so far. Add one here, and the roadmap plans anew.
pub const FINDINGS: &[Finding] = &[];

/// A later stage, which only makes sense once the experiments above have gone well.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Later {
    /// What is to be shown.
    pub name: &'static str,
    /// What counts as success.
    pub pass: &'static str,
    /// Lowest and highest price, dollars. Little more than guesses.
    pub cost: [f64; 2],
}

/// An earlier programme.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Precedent {
    /// Who, and what.
    pub name: &'static str,
    /// When.
    pub years: &'static str,
    /// What it cost.
    pub money: &'static str,
    /// What came of it.
    pub outcome: &'static str,
    /// Where to read about it.
    pub source: &'static str,
}
