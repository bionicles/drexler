//! Which experiments to pay for, and in which order.

use serde::{Deserialize, Serialize};

use super::{Belief, EXPERIMENTS, Experiment, FINDINGS, Look, QUESTIONS, Question, Stake, belief::uncertainty};

/// How an experiment turned out, for trying out what a result would change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum News {
    /// The design can live with what it found.
    Good,
    /// It cannot.
    Bad,
    /// It gave no answer.
    Nothing,
}

/// One thing to pay for.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Step {
    /// Which experiment.
    pub experiment: &'static str,
    /// What it should cost, dollars.
    pub price: f64,
    /// All that is spent once it is paid for, dollars.
    pub spent: f64,
    /// When it begins and ends, months from now. What does not depend on each other runs side by side.
    pub when: [f64; 2],
    /// What it can be expected to add to what the steps before it tell: bits, weighed by what is at stake.
    pub gain: f64,
    /// Chance that it shows something that the design as drawn cannot live with.
    pub bad: f64,
}

/// What to do with a sum of money.
#[derive(Clone, Debug, Serialize)]
pub struct Plan {
    /// In order of what they tell for each dollar.
    pub steps: Vec<Step>,
    /// All of it together, dollars.
    pub spent: f64,
    /// Until the last one ends, months.
    pub months: f64,
    /// Share of today's uncertainty that they can be expected to clear up.
    pub cleared: f64,
    /// Chance that at least one of them shows something that the design as drawn cannot live with.
    pub bad: f64,
    /// The same for things that we know no way round.
    pub fatal: f64,
    /// For each question, in the order of [`QUESTIONS`]: chance that the design can live with the answer.
    pub chances: Vec<f64>,
    /// Experiments that no longer make sense, because of what others found.
    pub dropped: Vec<&'static str>,
}

/// What is known, and what has been done.
#[derive(Clone, Debug)]
pub struct Programme {
    beliefs: Vec<Belief>,
    done: Vec<bool>,
    /// Which of these gave an answer.
    told: Vec<bool>,
}

/// Where in a list something with this name is.
fn index<T>(list: &[T], id: &str, name: impl Fn(&T) -> &'static str) -> usize {
    list.iter().position(|item| name(item) == id).unwrap_or_else(|| panic!("no such thing: {id}"))
}
fn question(id: &str) -> usize {
    index(QUESTIONS, id, |question: &Question| question.id)
}
fn experiment(id: &str) -> usize {
    index(EXPERIMENTS, id, |experiment: &Experiment| experiment.id)
}

/// What every combination of experiments would tell about one question.
struct Views {
    /// Experiments that look at it.
    by: Vec<usize>,
    /// For each subset of those, as a bit pattern: what it tells if all in it give an answer, and no others.
    looks: Vec<Look>,
}

impl Views {
    fn new(question: &Question, belief: &Belief, done: &[bool]) -> Self {
        let error = |i: usize| EXPERIMENTS[i].readings.iter().find(|reading| reading.question == question.id);
        let by: Vec<usize> = (0..EXPERIMENTS.len()).filter(|&i| !done[i] && error(i).is_some()).collect();
        let looks = (0..1_usize << by.len())
            .map(|subset| {
                // Independent readings add up as one that is sharper.
                let sharpness: f64 = (0..by.len())
                    .filter(|bit| subset >> bit & 1 == 1)
                    .filter_map(|bit| error(by[bit]))
                    .map(|reading| reading.error.powi(-2))
                    .sum();
                if sharpness > 0.0 { belief.look(sharpness.sqrt().recip()) } else { Look::default() }
            })
            .collect();
        Self { by, looks }
    }

    /// What some experiments can be expected to tell. `odds` is each one's chance to give an answer; zero if it is not
    /// among them.
    fn expect(&self, odds: &[f64]) -> Look {
        let mut sum = Look::default();
        for (subset, look) in self.looks.iter().enumerate() {
            let chance = |(bit, &i): (usize, &usize)| if subset >> bit & 1 == 1 { odds[i] } else { 1.0 - odds[i] };
            let chance: f64 = self.by.iter().enumerate().map(chance).product();
            sum.bits += chance * look.bits;
            sum.bad += chance * look.bad;
        }
        sum
    }
}

impl Default for Programme {
    /// As things stand: what we believed at first, and all findings since.
    fn default() -> Self {
        let mut programme = Self {
            beliefs: QUESTIONS.iter().map(Belief::new).collect(),
            done: vec![false; EXPERIMENTS.len()],
            told: vec![false; EXPERIMENTS.len()],
        };
        for finding in FINDINGS {
            let i = experiment(finding.experiment);
            programme.done[i] = true;
            programme.told[i] = !finding.answers.is_empty();
            for (id, value) in finding.answers {
                let reading = EXPERIMENTS[i].readings.iter().find(|reading| reading.question == *id);
                let q = question(id);
                programme.beliefs[q].learn(&QUESTIONS[q], *value, reading.expect("it measures this").error);
            }
        }
        programme
    }
}

impl Programme {
    /// Supposes that an experiment has been done and turned out like this. Unknown names are ignored.
    pub fn suppose(&mut self, id: &str, news: News) {
        let Some(i) = EXPERIMENTS.iter().position(|experiment| experiment.id == id) else { return };
        self.done[i] = true;
        self.told[i] = news != News::Nothing;
        if !self.told[i] {
            return;
        }
        for reading in EXPERIMENTS[i].readings {
            let belief = &mut self.beliefs[question(reading.question)];
            if let Some(value) = belief.typical(news == News::Good) {
                belief.observe(value, reading.error);
            }
        }
    }

    /// Whether an experiment has lost its point: what it builds on has turned out badly.
    fn is_pointless(&self, i: usize) -> bool {
        let experiment = &EXPERIMENTS[i];
        experiment.only_if.is_some_and(|id| self.beliefs[question(id)].chance() < 0.2)
            || experiment.needs.iter().any(|id| {
                let need = self::experiment(id);
                !self.done[need] && self.is_pointless(need)
            })
    }

    /// The answers that an experiment waits for, each of them once: its own, and those of all that has to come before it.
    fn conditions(&self, i: usize, conditions: &mut Vec<&'static str>) {
        if let Some(id) = EXPERIMENTS[i].only_if.filter(|id| !conditions.contains(id)) {
            conditions.push(id);
        }
        for need in EXPERIMENTS[i].needs.iter().map(|id| experiment(id)).filter(|&need| !self.done[need]) {
            self.conditions(need, conditions);
        }
    }

    /// Chance that an experiment will be done, once it is paid for: money for what builds on a success is only spent after
    /// that success.
    fn goes_ahead(&self, i: usize) -> f64 {
        let mut conditions = Vec::new();
        self.conditions(i, &mut conditions);
        let chance = |id: &str| {
            // The answer has to be good, and somebody has to have found out.
            let found = EXPERIMENTS
                .iter()
                .enumerate()
                .filter(|(_, other)| other.readings.iter().any(|reading| reading.question == id));
            let found = found.map(|(j, other)| match (self.done[j], self.told[j]) {
                (true, told) => f64::from(u8::from(told)),
                _ => other.chance,
            });
            let found = found.fold(0.0, f64::max);
            found * self.beliefs[question(id)].chance()
        };
        conditions.into_iter().map(chance).product()
    }

    /// An experiment and all that has to come before it and has not been done or planned, first things first.
    fn with_needs(&self, i: usize, planned: &[bool], bundle: &mut Vec<usize>) {
        if self.done[i] || planned[i] || bundle.contains(&i) {
            return;
        }
        for id in EXPERIMENTS[i].needs {
            self.with_needs(experiment(id), planned, bundle);
        }
        bundle.push(i);
    }

    /// Spends up to `budget` dollars so that each dollar can be expected to tell the most.
    pub fn plan(&self, budget: f64) -> Plan {
        let views: Vec<Views> = QUESTIONS
            .iter()
            .zip(&self.beliefs)
            .map(|(question, belief)| Views::new(question, belief, &self.done))
            .collect();
        let odds = |i: usize| EXPERIMENTS[i].chance * self.goes_ahead(i);
        let known = |odds: &[f64]| -> f64 {
            let worth = |(question, view): (&Question, &Views)| question.stake.weight() * view.expect(odds).bits;
            QUESTIONS.iter().zip(&views).map(worth).sum()
        };
        let any_bad = |odds: &[f64], matters: &dyn Fn(Stake) -> bool| {
            let views = QUESTIONS.iter().zip(&views).filter(|(question, _)| matters(question.stake));
            1.0 - views.map(|(_, view)| 1.0 - view.expect(odds).bad).product::<f64>()
        };
        let none = vec![0.0; EXPERIMENTS.len()];

        let mut chosen = none.clone();
        let mut planned = vec![false; EXPERIMENTS.len()];
        let mut ends = none.clone();
        let mut plan = Plan {
            steps: Vec::new(),
            spent: 0.0,
            months: 0.0,
            cleared: 0.0,
            bad: 0.0,
            fatal: 0.0,
            chances: self.beliefs.iter().map(Belief::chance).collect(),
            dropped: (0..EXPERIMENTS.len())
                .filter(|&i| !self.done[i] && self.is_pointless(i))
                .map(|i| EXPERIMENTS[i].id)
                .collect(),
        };
        loop {
            let so_far = known(&chosen);
            // Each experiment is judged together with what it needs.
            let best = (0..EXPERIMENTS.len())
                .filter(|&i| !self.done[i] && !planned[i] && !self.is_pointless(i))
                .filter_map(|i| {
                    let mut bundle = Vec::new();
                    self.with_needs(i, &planned, &mut bundle);
                    let price: f64 = bundle.iter().map(|&j| EXPERIMENTS[j].price()).sum();
                    let likely: f64 = bundle.iter().map(|&j| EXPERIMENTS[j].price() * self.goes_ahead(j)).sum();
                    let mut then = chosen.clone();
                    bundle.iter().for_each(|&j| then[j] = odds(j));
                    let gain = known(&then) - so_far;
                    (plan.spent + price <= budget && gain > 1e-4).then_some((gain / likely, bundle))
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, bundle)) = best else { break };
            for i in bundle {
                let experiment = &EXPERIMENTS[i];
                let before = known(&chosen);
                chosen[i] = odds(i);
                planned[i] = true;
                plan.spent += experiment.price();
                let begin = experiment.needs.iter().map(|id| ends[self::experiment(id)]).fold(0.0, f64::max);
                ends[i] = begin + experiment.duration();
                plan.months = plan.months.max(ends[i]);
                let mut alone = none.clone();
                // One experiment answers all of its questions, or none.
                alone[i] = 1.0;
                plan.steps.push(Step {
                    experiment: experiment.id,
                    price: experiment.price(),
                    spent: plan.spent,
                    when: [begin, ends[i]],
                    gain: known(&chosen) - before,
                    bad: experiment.chance * any_bad(&alone, &|_| true),
                });
            }
        }
        let open: f64 = QUESTIONS
            .iter()
            .zip(&plan.chances)
            .map(|(question, &chance)| question.stake.weight() * uncertainty(chance))
            .sum();
        plan.cleared = if open > 0.0 { known(&chosen) / open } else { 0.0 };
        plan.bad = any_bad(&chosen, &|_| true);
        plan.fatal = any_bad(&chosen, &|stake| stake == Stake::Everything);
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_money_tells_more_and_is_never_overspent() {
        let programme = Programme::default();
        let mut last = 0.0;
        for budget in [1e4, 1e5, 1e6, 1e7, 1e8] {
            let plan = programme.plan(budget);
            assert!(plan.spent <= budget);
            assert!(plan.cleared >= last && plan.cleared <= 1.0, "{} at {budget}", plan.cleared);
            last = plan.cleared;
        }
        assert!(last > 0.4, "{last}");
    }

    /// "Twenty-three experiments … between six and twenty million dollars … about five years."
    #[test]
    fn the_narrator_has_the_numbers_right() {
        let plan = Programme::default().plan(1e9);
        assert_eq!(plan.steps.len(), 23);
        let ids = plan.steps.iter().map(|step| &EXPERIMENTS[experiment(step.experiment)]);
        let [least, most] = [0, 1].map(|end| ids.clone().map(|experiment| experiment.cost[end]).sum::<f64>());
        assert!((5.5e6..6.5e6).contains(&least) && (19e6..21e6).contains(&most), "{least} to {most}");
        assert!((54.0..72.0).contains(&plan.months), "{} months", plan.months);
    }

    /// Whoever finds out nothing cannot have bad news.
    #[test]
    fn no_experiment_has_bad_news_more_often_than_news() {
        for step in Programme::default().plan(1e9).steps {
            let chance = EXPERIMENTS[experiment(step.experiment)].chance;
            assert!(step.bad <= chance, "{}: {} of {chance}", step.experiment, step.bad);
        }
    }

    #[test]
    fn first_things_come_first() {
        let plan = Programme::default().plan(1e9);
        for (i, step) in plan.steps.iter().enumerate() {
            for need in EXPERIMENTS[experiment(step.experiment)].needs {
                let earlier = plan.steps[..i].iter().find(|other| other.experiment == *need);
                assert!(earlier.expect(need).when[1] <= step.when[0], "{} before {need}", step.experiment);
            }
        }
    }

    #[test]
    fn bad_news_stops_what_builds_on_it_and_good_news_does_not() {
        let spends = |news| {
            let mut programme = Programme::default();
            programme.suppose("hydrogen-off-diamond", news);
            let plan = programme.plan(1e9);
            let goes_on = plan.steps.iter().any(|step| step.experiment == "carbon-on-diamond");
            assert_eq!(goes_on, !plan.dropped.contains(&"carbon-on-diamond"));
            goes_on
        };
        assert!(spends(News::Good));
        assert!(!spends(News::Bad));
    }

    #[test]
    fn nobody_pays_twice() {
        let mut programme = Programme::default();
        let first = programme.plan(1e5).steps[0].experiment;
        programme.suppose(first, News::Nothing);
        assert!(programme.plan(1e9).steps.iter().all(|step| step.experiment != first));
    }
}
