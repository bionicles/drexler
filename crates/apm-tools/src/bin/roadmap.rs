//! Writes `docs/ROADMAP.md` from the programme in `apm-core`, the same one the app plans with.

use apm_core::programme::{
    EXPERIMENTS, Experiment, FINDINGS, LATER, Limit, PRECEDENTS, Plan, Prior, Programme, QUESTIONS, Question,
    Stake, Step,
};
use apm_tools::words::{between, dollars, number, percent};

/// The generated page.
const PAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ROADMAP.md");
/// Enough for every experiment.
const EVERYTHING: f64 = 1e9;

const INTRODUCTION: &str = "\
# What would it take?

<!-- Generated from crates/apm-core/src/programme by `just roadmap`. Edit those files, not this one. -->

Nobody can say what this factory would cost. Too much of it is unknown. But one can say what to find out first, what
that costs, and when to stop. This page does. The app has the same plan under “What would it take?”, where you can change
the budget and try out results.

";

fn find(id: &str) -> &'static Experiment {
    EXPERIMENTS.iter().find(|experiment| experiment.id == id).expect("the plan only names what exists")
}

fn step(number: usize, step: &Step) -> String {
    let experiment = find(step.experiment);
    format!(
        "| {number} | **{}**. {} | {} | {:.0} to {:.0} | {} | {} |\n",
        experiment.name,
        experiment.how,
        between(experiment.cost),
        step.when[0],
        step.when[1],
        percent(step.bad),
        dollars(step.spent),
    )
}

fn budgets(programme: &Programme) -> String {
    let row = |budget: f64| {
        let Plan { steps, months, cleared, bad, fatal, .. } = programme.plan(budget);
        format!(
            "| {} | {} | {:.0} | {} | {} | {} |\n",
            dollars(budget),
            steps.len(),
            months,
            percent(cleared),
            percent(bad),
            percent(fatal)
        )
    };
    let rows: String = [3e4, 1e5, 3e5, 1e6, 3e6, 1e7].map(row).concat();
    format!(
        "| Budget | Experiments | Months | Uncertainty cleared up | Chance to find something that has to change | \
         Chance to find something that we know no way round |\n\
         | --- | --- | --- | --- | --- | --- |\n{rows}"
    )
}

fn question(question: &Question, chance: f64) -> String {
    let unit = |value: f64| {
        let rounded = format!("{value:.3e}").parse().expect("a number");
        format!("{} {}", number(rounded), question.unit)
    };
    let believed = match question.prior {
        Prior::Decades([low, mid, high]) | Prior::Plain([low, mid, high]) => {
            format!("{} (from {} to {})", unit(mid), number(low), number(high))
        }
        Prior::Yes(_) => "open".into(),
    };
    let limit = match question.limit {
        Limit::AtMost(most) => format!("at most {}", unit(most)),
        Limit::AtLeast(least) => format!("at least {}", unit(least)),
        Limit::Yes => "yes".into(),
    };
    let stake = match question.stake {
        Stake::Everything => "Everything",
        Stake::Redesign => "A redesign",
        Stake::Slower => "Speed or cost",
    };
    format!(
        "| {} | {believed}. {} | {limit} | {} | {stake}. {} |\n",
        question.ask,
        question.basis,
        percent(chance),
        question.otherwise
    )
}

/// Experiments that the plan leaves out, however much money there is.
fn skipped(plan: &Plan) -> String {
    let is_planned = |experiment: &&Experiment| plan.steps.iter().any(|step| step.experiment == experiment.id);
    let line = |experiment: &Experiment| {
        let asks =
            QUESTIONS.iter().filter(|it| experiment.readings.iter().any(|reading| reading.question == it.id));
        let asks: Vec<&str> = asks.map(|question| question.ask).collect();
        format!("- **{}.** “{}” Every plausible answer is good enough.\n", experiment.name, asks.join("” “"))
    };
    let list: String = EXPERIMENTS.iter().filter(|experiment| !is_planned(experiment)).map(line).collect();
    if list.is_empty() { list } else { format!("**Tests left out of this plan**\n\n{list}\n") }
}

fn page() -> String {
    let programme = Programme::default();
    let all = programme.plan(EVERYTHING);
    let steps: String = all.steps.iter().enumerate().map(|(i, it)| step(i + 1, it)).collect();
    let questions: String = QUESTIONS.iter().zip(&all.chances).map(|(it, &chance)| question(it, chance)).collect();
    let later: String = LATER
        .iter()
        .map(|later| format!("| {} | {} | {} |\n", later.name, later.pass, between(later.cost)))
        .collect();
    let tried: String = PRECEDENTS
        .iter()
        .map(|it| format!("| [{}]({}) | {} | {} | {} |\n", it.name, it.source, it.years, it.money, it.outcome))
        .collect();
    let least: f64 = all.steps.iter().map(|step| find(step.experiment).cost[0]).sum();
    let most: f64 = all.steps.iter().map(|step| find(step.experiment).cost[1]).sum();
    let findings = if FINDINGS.is_empty() { "None yet.".into() } else { format!("{} so far.", FINDINGS.len()) };
    format!(
        "{INTRODUCTION}\
## In short

- **All {count} experiments cost {least} to {most}** and take about {years:.0} years. None of them needs a factory.
- **What the tests might show.** We estimate that about {holds:.0} of the {open} requirements will be met.
  A poor result may point to a different design. For some failures we know no way forward.

{budgets}
“Uncertainty cleared up” estimates how much the tests will tell us about meeting the requirements. We give
more weight to questions that could end the project.

## What to pay for, in this order

We put the tests that tell us most per dollar first. Independent tests can run together. Prices are estimates.
“Bad news” means that the experiment points to a problem. A test can also be inconclusive. The next table
asks a different question. How likely is the design to meet each requirement?

| | Experiment | Price | Months from now | Chance of bad news | Spent by then |
| --- | --- | --- | --- | --- | --- |
{steps}
**When to stop.** If nobody else can place carbon on silicon, stop everything that builds on it until it is clear why. If
fewer than 30 of 100 hydrogen atoms come off diamond after two years, leave diamond. If fewer than 20 of 100 places on
diamond take carbon, with two different tools, this design has no basis. Then end it.

{skipped}## What we don't know

We expect about one answer in ten to fall outside the ranges below. The frame joint and the single motor
are component tests. The [engineering plan](ENGINEERING.md) asks what the whole car needs, including the
skin, the weight of the arms and the motion of each sled.

| Question | Our belief today | The design needs | Chance that it holds | At stake |
| --- | --- | --- | --- | --- |
{questions}
Results: {findings}

## What comes after

Only if all of the above goes well. These prices are little more than guesses.

| Stage | Success means | Price |
| --- | --- | --- |
{later}
## What others have tried

| Programme | Years | Money | What came of it |
| --- | --- | --- | --- |
{tried}
## How the ranking works

1. For each question we hold a belief: how likely every plausible answer is. It comes from published numbers and from our
   own simulations.
2. For each experiment we work out how much less uncertain we shall be, on average, about whether the design can live with
   the answer. That is its expected information, in bits. A question on which everything hangs counts five times as much as
   one on which only speed hangs.
3. We buy whatever gives the most bits for each dollar, together with all that has to come before it, until the money is
   spent.
4. When a result comes in, Bayes' rule updates the belief, and the plan is made anew. Results go into `FINDINGS` in
   `crates/apm-core/src/programme.rs`.

What this cannot do: it treats questions as independent, though some hang together, so all chances of bad news in the two
tables above are rough. It looks one step ahead, not at all
possible orders. It knows nothing about people, laboratories or luck. And it can't rank a question that nobody has thought
of yet.
",
        count = all.steps.len(),
        least = dollars(least),
        most = dollars(most),
        years = all.months / 12.0,
        budgets = budgets(&programme),
        open = QUESTIONS.len(),
        holds = all.chances.iter().sum::<f64>(),
        skipped = skipped(&all),
    )
}

fn main() -> std::io::Result<()> {
    std::fs::write(PAGE, page())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_page_is_up_to_date() {
        assert_eq!(std::fs::read_to_string(super::PAGE).unwrap(), super::page(), "run `just roadmap`");
    }
}
