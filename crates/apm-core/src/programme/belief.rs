//! What we believe about one number, and what looking at it would tell.

use super::{Limit, Prior, Question};

/// Points at which a belief is kept.
const POINTS: usize = 97;
/// Standard deviations from the middle of a bell curve to where one case in twenty lies beyond.
const ONE_IN_TWENTY: f64 = 1.645;
/// How far the points reach, in standard deviations.
const REACH: f64 = 3.2;
/// Below this chance of being good, an answer counts as bad news.
const BAD: f64 = 0.1;

/// How likely each possible answer is.
#[derive(Clone, Debug)]
pub struct Belief {
    /// Possible answers, on the scale of the prior.
    points: Vec<f64>,
    /// How likely each is. They add up to one.
    mass: Vec<f64>,
    /// Whether the design can live with it.
    good: Vec<bool>,
}

/// What an experiment can be expected to say about a question.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    /// How much less uncertain we shall be about whether the limit holds, in bits.
    pub bits: f64,
    /// Chance that it turns out not to hold.
    pub bad: f64,
}

/// Uncertainty of a question with this chance of a yes, in bits: none if the answer is known, one if it is even odds.
pub fn uncertainty(chance: f64) -> f64 {
    let term = |p: f64| if p <= 0.0 { 0.0 } else { -p * p.log2() };
    term(chance) + term(1.0 - chance)
}

/// Where a value lies on the scale of a prior.
fn place(prior: Prior, value: f64) -> f64 {
    if matches!(prior, Prior::Decades(_)) { value.log10() } else { value }
}

impl Belief {
    /// What we believe before any experiment.
    pub fn new(question: &Question) -> Self {
        let (points, mass): (Vec<f64>, Vec<f64>) = match question.prior {
            Prior::Yes(chance) => (vec![0.0, 1.0], vec![1.0 - chance, chance]),
            Prior::Decades(range) | Prior::Plain(range) => {
                let [low, mid, high] = range.map(|value| place(question.prior, value));
                // Half of a bell curve on each side of the middle, each as wide as its side asks for.
                let widths = [(mid - low) / ONE_IN_TWENTY, (high - mid) / ONE_IN_TWENTY];
                let half = (POINTS / 2) as i32;
                (-half..=half)
                    .filter(|&step| step != 0)
                    .map(|step| {
                        let z = REACH * (f64::from(step.abs()) - 0.5) / f64::from(half);
                        let point = if step < 0 { mid - z * widths[0] } else { mid + z * widths[1] };
                        (point, (-0.5 * z * z).exp())
                    })
                    .unzip()
            }
        };
        let is_good = |&point: &f64| match question.limit {
            Limit::AtMost(most) => point <= place(question.prior, most),
            Limit::AtLeast(least) => point >= place(question.prior, least),
            Limit::Yes => point > 0.5,
        };
        let good = points.iter().map(is_good).collect();
        let mut belief = Self { points, mass, good };
        belief.normalise();
        belief
    }

    fn normalise(&mut self) {
        let sum: f64 = self.mass.iter().sum();
        self.mass.iter_mut().for_each(|mass| *mass /= sum);
    }

    /// Chance that the design can live with the answer.
    pub fn chance(&self) -> f64 {
        self.mass.iter().zip(&self.good).filter(|(_, good)| **good).map(|(mass, _)| mass).sum()
    }

    /// Takes in a measurement, by Bayes' rule. `value` is on the scale of the prior.
    pub fn observe(&mut self, value: f64, error: f64) {
        for (point, mass) in self.points.iter().zip(&mut self.mass) {
            // Never quite zero: measurements can be wrong in ways nobody thought of.
            *mass *= (-0.5 * ((point - value) / error).powi(2)).exp() + 1e-4;
        }
        self.normalise();
    }

    /// The same for a value as it was measured.
    pub fn learn(&mut self, question: &Question, value: f64, error: f64) {
        self.observe(place(question.prior, value), error);
    }

    /// The middle one of all good answers, or of all bad ones. `None` if there are none.
    pub fn typical(&self, good: bool) -> Option<f64> {
        let some = || self.points.iter().zip(&self.mass).zip(&self.good).filter(|(_, is_good)| **is_good == good);
        let total: f64 = some().map(|((_, mass), _)| mass).sum();
        let mut sum = 0.0;
        some().find_map(|((point, mass), _)| {
            sum += mass;
            (sum >= 0.5 * total && total > 0.0).then_some(*point)
        })
    }

    /// What a measurement with this error can be expected to tell: the average over all that it might show, weighed by how
    /// likely that is.
    pub fn look(&self, error: f64) -> Look {
        let [first, last] = [self.points[0] - 3.0 * error, self.points[self.points.len() - 1] + 3.0 * error];
        // Fine enough for the measurement, but no finer than makes sense for the belief.
        let steps = ((last - first) / (0.5 * error)).ceil().clamp(16.0, 160.0) as usize;
        let before = uncertainty(self.chance());
        let (mut seen, mut after, mut bad) = (0.0, 0.0, 0.0);
        for step in 0..=steps {
            let shown = first + (last - first) * step as f64 / steps as f64;
            let (mut all, mut fine) = (0.0, 0.0);
            for ((point, mass), good) in self.points.iter().zip(&self.mass).zip(&self.good) {
                let likely = mass * (-0.5 * ((point - shown) / error).powi(2)).exp();
                all += likely;
                fine += if *good { likely } else { 0.0 };
            }
            if all > 0.0 {
                let chance = fine / all;
                seen += all;
                after += all * uncertainty(chance);
                bad += if chance < BAD { all } else { 0.0 };
            }
        }
        Look { bits: (before - after / seen).max(0.0), bad: bad / seen }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::programme::Stake;

    fn question(prior: Prior, limit: Limit) -> Question {
        Question { id: "", ask: "", unit: "", prior, limit, stake: Stake::Everything, otherwise: "", basis: "" }
    }

    #[test]
    fn ranges_mean_what_they_say() {
        let range = Prior::Decades([1.0, 100.0, 1e3]);
        let chance = |limit| Belief::new(&question(range, limit)).chance();
        assert!((chance(Limit::AtMost(1.0)) - 0.05).abs() < 0.01);
        assert!((chance(Limit::AtMost(100.0)) - 0.50).abs() < 0.01);
        assert!((chance(Limit::AtLeast(1e3)) - 0.05).abs() < 0.01);
    }

    #[test]
    fn a_sharp_look_tells_all_and_a_blurred_one_nothing() {
        let belief = Belief::new(&question(Prior::Plain([0.0, 1.0, 2.0]), Limit::AtLeast(1.0)));
        assert!((uncertainty(belief.chance()) - 1.0).abs() < 1e-3, "even odds are worth one bit");
        assert!(belief.look(0.02).bits > 0.9);
        assert!((belief.look(0.02).bad - 0.5).abs() < 0.05);
        assert!(belief.look(50.0).bits < 0.01);
        let looks = [2.0, 1.0, 0.5, 0.25, 0.1].map(|error| belief.look(error).bits);
        assert!(looks.windows(2).all(|pair| pair[0] < pair[1]), "sharper is better: {looks:?}");
    }

    /// Before a measurement we cannot expect it to change our mind either way.
    #[test]
    fn beliefs_do_not_drift() {
        let belief = Belief::new(&question(Prior::Yes(0.3), Limit::Yes));
        let error = 0.4;
        let steps = (-300..=400).map(|step| 0.01 * f64::from(step));
        let (mut seen, mut sum) = (0.0, 0.0);
        for shown in steps {
            let likely: f64 = belief
                .points
                .iter()
                .zip(&belief.mass)
                .map(|(point, mass)| mass * (-0.5 * ((point - shown) / error).powi(2)).exp())
                .sum();
            let mut after = belief.clone();
            after.observe(shown, error);
            seen += likely;
            sum += likely * after.chance();
        }
        assert!((sum / seen - 0.3).abs() < 1e-2, "{}", sum / seen);
    }

    #[test]
    fn what_cannot_go_wrong_is_not_worth_a_look() {
        let belief = Belief::new(&question(Prior::Decades([0.02, 0.2, 3.0]), Limit::AtLeast(0.0007)));
        assert!(belief.look(0.1).bits < 0.01);
    }
}
