//! Writes `docs/ENGINEERING.md` from the design, the ladder and the prices in `apm-core`.

use apm_core::{
    Factory,
    ladder::{self, FIRST_ARM, Maker, RUNGS, Rung, Size},
    plan::CAR,
    programme::{Belief, CHANGES, Change, Design, EXPERIMENTS, LATER, Limit, QUESTIONS, Question},
};
use apm_tools::words::{between, dollars, number, one_in, percent};

/// The generated page.
const PAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ENGINEERING.md");
/// Cars that a factory makes before it is worn out: one a day for five years.
const CARS: f64 = 1826.0;

/// A length, as people write it.
fn length(metres: f64) -> String {
    let (value, unit) = match metres {
        1.0.. => (metres, "m"),
        1e-2.. => (metres * 1e2, "cm"),
        1e-3.. => (metres * 1e3, "mm"),
        1e-6.. => (metres * 1e6, "µm"),
        _ => (metres * 1e9, "nm"),
    };
    // Two digits that count.
    let digits = if value < 0.95 { 2 } else { usize::from(value < 9.5) };
    format!("{value:.digits$} {unit}")
}

fn change(number: usize, change: &Change) -> String {
    let holds = Design::with(number).answered();
    format!("| {number} | **{}**. {} | {} | {holds:.1} |\n", change.name, change.how, change.price)
}

fn asks(question: &Question) -> String {
    let two = |value: f64| {
        let size = 10_f64.powf(value.abs().log10().floor() - 1.0);
        let rounded = (value / size).round() * size;
        // Without the dust that dividing leaves behind.
        number(format!("{rounded:.12e}").parse().expect("a number"))
    };
    match question.limit {
        Limit::AtMost(most) => format!("at most {} {}", two(most), question.unit),
        Limit::AtLeast(least) => format!("at least {} {}", two(least), question.unit),
        Limit::Yes => "yes".into(),
    }
}

fn question(drawn: &Question, proposed: &Question) -> String {
    let [before, after] = [drawn, proposed].map(|question| percent(Belief::new(question).chance()));
    format!("| {} | {} | {} | {before} | {after} |\n", drawn.ask, asks(drawn), asks(proposed))
}

fn temperature(kelvin: f64) -> String {
    let design = Design::proposed().at(kelvin);
    let mark = if kelvin == Design::proposed().temperature { "**" } else { "" };
    format!(
        "| {mark}{kelvin:.0} K{mark} | {:.1} | {:.2} eV | {} |\n",
        design.answered(),
        design.wanted(),
        dollars(design.running(CAR)[2]),
    )
}

/// Stages of the same kind that the same people could build, in one line.
fn sizes(list: &[Size]) -> String {
    let same = |a: &Size, b: &Size| a.maker == b.maker;
    list.chunk_by(same)
        .map(|group| {
            let (first, last) = (group[0], group[group.len() - 1]);
            let (who, missing) = first.maker.describe();
            let chambers = match group.len() {
                1 => length(first.chamber),
                _ => format!("{} to {}", length(first.chamber), length(last.chamber)),
            };
            let parts = format!("{} to {}", length(first.part), length(last.part));
            format!("| {} | {chambers} | {parts} | {who} | {missing} |\n", group.len())
        })
        .collect()
}

fn rung(rung: &Rung) -> String {
    let hours = rung.time() / 3600.0;
    format!(
        "| {} | {} | {} | {hours:.1} hours | 1 in {} | {} |\n",
        rung.name,
        rung.makes,
        number(rung.atoms),
        one_in(rung.error()),
        rung.gate
    )
}

fn page() -> String {
    let (drawn, proposed) = (Design::drawn(), Design::proposed());
    let factory = Factory::demo();
    let [_, height, width] = factory.chamber;
    let changes: String = CHANGES.iter().enumerate().map(|(i, it)| change(i + 1, it)).collect();
    let questions: String =
        drawn.questions().iter().zip(&proposed.questions()).map(|(a, b)| question(a, b)).collect();
    let temperatures: String = [300.0, 250.0, 200.0, 150.0, 100.0, 77.0].map(temperature).concat();
    let list = ladder::sizes(&factory);
    let growth = ladder::growth(CAR);
    let [acetylene, bonding, cooling] = proposed.running(CAR);
    let per_kilogram = (acetylene + bonding + cooling) / CAR;
    let own = ladder::share_of_factory(&factory, per_kilogram, CARS);
    let knowledge = EXPERIMENTS.iter().fold([0.0, 0.0], |sum, it| [sum[0] + it.cost[0], sum[1] + it.cost[1]]);
    let after = LATER.iter().fold([0.0, 0.0], |sum, it| [sum[0] + it.cost[0], sum[1] + it.cost[1]]);
    format!(
        "\
# Can it be made, and who could pay for it?

<!-- Generated from crates/apm-core by `just engineering`. Edit those files, not this one. -->

A simulation can show things that nobody could ever build. This page is the guard against that. It follows the order in
which engineers work: say what is needed, change the design until it has margins, check for every part who can make it,
find a way up from what exists, count the cost, and say beforehand what would end the project.

## In short

- **As drawn, it would fail.** The film shows the book's factory. It hangs on {count} answers that nobody has yet. By our own
  estimates, it could live with about {holds_drawn:.0} of them, and it needs them all.
- **{changes_count} changes bring that to about {holds_proposed:.0}.** The two that help most are smaller first blocks, and bolts all over
  every joint. Taking five minutes for a car instead of thirty seconds costs nothing at all.
- **The hardest part is aiming.** Heat shakes every tool. What decides is how stiff it is, together with how far it may be
  off, and with all changes the chance for that is still small. Colder mills or stiffer tools help most.
- **{today} of the {all} sizes of machine could be built today**, on blocks made in other ways, and {stretch} more would stretch
  the makers of silicon machines. That is where a company should start, because it can sell something.
- **A finished factory would be cheap, and a car would cost about {total} to run through it.** The money goes into the
  way there: {knowledge} to learn whether it can work, and then perhaps {later}, which is little more than a guess.

## 1. From a drawing to a design with margins

Each line shows how many of the {count} answers would then probably be good enough, with all changes down to that line.

| | Change | Price | Good enough, of {count} |
| --- | --- | --- | --- |
| | The factory as drawn | | {holds_drawn:.1} |
{changes}
These numbers add up {count} separate guesses of ours. Read them as a compass and not as a forecast: they show which change is
worth more than which. We do not say how likely it is that all answers are good. That depends on how they hang together, and
nobody knows.

What is left after all changes is mostly about chemistry: whether anyone else can place carbon with a tool, whether
diamond lets go of a chosen hydrogen, and how exactly a tool has to be aimed. No drawing helps there. Only experiments do.
Should diamond refuse, silicon is worth a try: tools have taken single hydrogens off it and put carbon on it. But that would
be another factory.

### What the new design asks for

| Question | As drawn it needs | Now it needs | Chance before | Chance now |
| --- | --- | --- | --- | --- |
{questions}
### How cold should the mills be?

Cold makes tools steadier and wrong reactions rarer. But the wanted reactions get slower, too. At each temperature, a
wanted step may have no higher barrier than this if it is to happen in a microsecond. A tool that presses can lower it.

| Mills at | Good enough, of {count} | Barrier of a wanted step, at most | Electricity for cooling, for each car |
| --- | --- | --- | --- |
{temperatures}
## 2. Who can build which part today?

The factory is one machine in {all} sizes. Each size can be tested by itself, because it needs nothing from the smaller
ones but blocks.

| Sizes | Chambers | Parts they join | Who could build it | What is missing |
| --- | --- | --- | --- | --- |
{sizes}
So it can be built from both ends:

- **From the top, now.** A chamber that joins 27 parts without glue or screws, checks every joint, and takes the product
  apart again is useful with blocks of aluminium or silicon. Each smaller size is a product of its own, and pays for the
  next.
- **From the bottom, one atom at a time.** This is the part that may turn out to be impossible, and so the first
  {knowledge} go there.
- **They meet at blocks of half a micron.** Until mills exist, blocks of that size can be etched in silicon. They are
  far too dear for a car, and good enough to test every machine that handles them.

### Rules for every part

1. **Made of what the factory makes.** Carbon and hydrogen only. The exceptions are bought: water, a coolant for the cold
   mills, and about {germanium:.1} kilograms of germanium at the tips of all tools.
2. **Small enough to be checked.** Nothing goes in that has not passed the gauge. What fails is thrown away, not mended.
3. **Can be taken out again.** Every part is held by latches, so that the machine can replace its own.
4. **No part does its job alone.** Two mills for every one that is needed, and repairs every week.

## 3. The way up from one tool

| With | Make | Atoms | Takes at least | Mistakes allowed | Before the next step gets money |
| --- | --- | --- | --- | --- | --- |
{rungs}
The speeds behind the times are what we would ask for. Nobody has reached them. The last step is the one that counts: an
arm that can make the parts of another arm. It has about {arm} atoms, and at a thousand atoms a second that takes
{copy:.1} hours. If a tenth of its time goes into placing atoms, {doublings:.0} doublings lead from there to the
{mills:.0} kilograms of such machines that a car a day needs. That would take about {days:.0} days.

## 4. What it costs

| For each car | |
| --- | --- |
| Acetylene | {acetylene} |
| Electricity for bonding | {bonding} |
| Electricity for cooling the mills to {kelvin:.0} kelvin | {cooling} |
| The factory itself: about {mass:.0} kilograms of the same material, worn out after {cars:.0} cars | {own} |
| **Together** | **{total}** |

Rent, people, safety, insurance and profit come on top, and so does paying back what the way there has cost.

| For the way there | |
| --- | --- |
| All experiments in [What would it take?](ROADMAP.md) | {knowledge} |
| From there to a first machine that makes one of its own parts | {later} |

## 5. When to stop

Each of these ends the project, or at least the part that hangs on it. They are written down now, so that nobody can talk
them away later.

- Nobody else can place carbon on silicon with a tool.
- Fewer than 30 of 100 chosen hydrogen atoms come off diamond after two years, and silicon does no better.
- Fewer than 20 of 100 chosen places take carbon, with two different tools.
- In quantum chemistry, no way to lay carbon next to a finished row leaves more than 95 of 100 bonds right.
- A joint with latches tears at less than {tough:.0} joules per square metre.
- A chamber the size of a matchbox can't work for a day without help.
",
        count = QUESTIONS.len(),
        holds_drawn = drawn.answered(),
        holds_proposed = proposed.answered(),
        changes_count = ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine"][CHANGES.len()],
        today = list.iter().filter(|size| matches!(size.maker, Maker::Workshop | Maker::Watchmaker)).count(),
        stretch = list.iter().filter(|size| size.maker == Maker::Foundry).count(),
        all = list.len(),
        total = dollars(acetylene + bonding + cooling + own),
        knowledge = between(knowledge),
        later = between(after),
        sizes = sizes(&list),
        germanium = ladder::germanium([height, width], proposed.queue * proposed.steps / drawn.steps),
        rungs = RUNGS.iter().map(rung).collect::<String>(),
        arm = number(FIRST_ARM),
        copy = growth.copy / 3600.0,
        doublings = growth.doublings,
        mills = growth.mass,
        days = growth.time / 86_400.0,
        acetylene = dollars(acetylene),
        bonding = dollars(bonding),
        cooling = dollars(cooling),
        kelvin = proposed.temperature,
        mass = (ladder::mass(&factory) / 100.0).round() * 100.0,
        cars = CARS,
        own = dollars(own),
        tough = 4.3,
    )
}

fn main() -> std::io::Result<()> {
    std::fs::write(PAGE, page())
}
