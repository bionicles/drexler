//! Writes `docs/ENGINEERING.md` from the design, the ladder and the prices in `apm-core`.

use apm_core::{
    Factory,
    body::CAR,
    ladder::{self, FIRST_ARM, Maker, RUNGS, Rung, Size},
    mill::DAY,
    programme::{Belief, CHANGES, Change, Design, EXPERIMENTS, LATER, Limit, QUESTIONS, Question},
    strategy::latch::required_energy,
    twin::Line,
    units::YEAR,
};
use apm_tools::words::{between, dollars, number, percent};

/// The generated page.
const PAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ENGINEERING.md");
/// Cars that a factory makes before it is worn out: one a day for five years.
const CARS: f64 = 5.0 * YEAR / DAY;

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
    let limit = |value: f64| number(format!("{value:.2e}").parse().expect("a number"));
    match question.limit {
        Limit::AtMost(most) => format!("at most {} {}", limit(most), question.unit),
        Limit::AtLeast(least) => format!("at least {} {}", limit(least), question.unit),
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
        number(rung.error().recip().ceil()),
        rung.gate
    )
}

fn page() -> String {
    let (drawn, proposed) = (Design::drawn(), Design::proposed());
    let factory = Factory::demo();

    let changes: String = CHANGES.iter().enumerate().map(|(i, it)| change(i + 1, it)).collect();
    let questions: String =
        drawn.questions().iter().zip(&proposed.questions()).map(|(a, b)| question(a, b)).collect();
    let temperatures: String = [300.0, 250.0, 200.0, 150.0, 100.0, 77.0].map(temperature).concat();
    let list = ladder::sizes(&factory);
    let growth = ladder::growth(CAR);
    let line = Line::demo();
    let day = line.forecast(1.0);
    let carbon = line.feed(day).solid[0];
    let [acetylene, bonding, cooling] = proposed.running(CAR);
    let per_kilogram = (acetylene + bonding + cooling) / CAR;
    let own = ladder::share_of_factory(&factory, per_kilogram, CARS);
    let knowledge = EXPERIMENTS.iter().fold([0.0, 0.0], |sum, it| [sum[0] + it.cost[0], sum[1] + it.cost[1]]);
    let after = LATER.iter().fold([0.0, 0.0], |sum, it| [sum[0] + it.cost[0], sum[1] + it.cost[1]]);
    format!(
        "\
# Can it be made, and who could pay for it?

<!-- Generated from crates/apm-core by `just engineering`. Edit those files, not this one. -->

## In short

- **The film fails the load test.** The arms finish a car every {film:.0} seconds on screen. Our estimates
  suggest that the design meets about {holds_drawn:.0} of {count} requirements. It needs all of them.
- **{changes_count} changes bring that to about {holds_proposed:.0}.** A grown seam still needs a fracture test.
  Smaller blocks reduce scrap. Slower arms mean fewer cars per hour from stock.
- **Aiming is still hard.** Heat shakes the tools. We need to measure how far each tip can miss and still
  make the right bond. A stiffer support or a colder mill could help.
- **{today} of the {all} sizes look within reach today.** Another {stretch} would stretch the makers of silicon
  machines. A workshop could start by testing one chamber with parts made elsewhere.
- **The costs we can count add up to about {total} per car.** The first experiments could cost {knowledge}.
  The next steps might cost {later}. We have no construction budget for a working factory.

## 1. From a drawing to a design with margins

We count {car} kilograms of new carbon blocks per car. The load calculation gives the arms {period:.0} seconds
between cars with the blocks in place. Moving blocks between shelves brings that to {transfers:.0} seconds.
Supplying those blocks takes about a day on one wall of mills. The cold design below is a separate proposal.
We have yet to show that its extra tools, belts and cooling equipment fit.

Each row includes all the changes above it. The last column adds up the estimated chances of meeting the
individual requirements. It cannot tell us the chance of meeting them all together.

| | Change | Price | Good enough, of {count} |
| --- | --- | --- | --- |
| | The factory as drawn | | {holds_drawn:.1} |
{changes}
### What the two designs require

The [research plan](ROADMAP.md) includes separate tests of a frame joint and a single motor. Here the car's
skin sets the tear test. The motor must accelerate the whole sled and overcome friction. The grip must carry
an off-centre load. The chemical limits allow for {pairs} pairs in the tallest piece and a mill as hot as
{hot:.0} °C before shutdown. The proposed mill runs at {kelvin:.0} K.

| Question | Film design | Proposed design | Chance for film design | Chance for proposal |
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
Two experiments could bring the ends of the size range closer together.

- **From the top, now.** A chamber could assemble 27 supported pieces and check every seam before fitting the removable parts.
- **From the bottom, one atom at a time.** Try to place a pair of carbon atoms on diamond. Even this first step
  could fail.
- **They meet at blocks of half a micron.** Until mills exist, blocks of that size can be etched in silicon. They are
  far too dear for a car, and good enough to test every machine that handles them.

### What the estimate assumes

The machines would make their own carbon parts. At one car a day, including rejected blocks,
one wall needs about {tips:.3} kilograms of germanium in the printing heads. Allow {germanium:.1} kilograms
for two sets with the longer queue, each sized for that daily output. The heads carry hydrogen back.
The estimate excludes spare strips outside the lock and germanium on takers.
Gauges would reject faulty blocks. Arms replace complete assemblies. A failed body goes to the crusher. We allow two sets of mills and weekly repairs.

## 3. The way up from one tool

| With | Make | Atoms | Takes at least | Mistakes per atom for half yield | Before the next step gets money |
| --- | --- | --- | --- | --- | --- |
{rungs}
These are target speeds. The crucial step is an arm that makes parts for another arm. At a thousand atoms a
second, placing {arm} atoms takes {copy:.1} hours. If the arm spends a tenth of its time placing atoms, a copy
takes {elapsed:.1} hours. A car a day then needs {mills:.0} kilograms of these machines. Starting from one arm,
that takes {doublings:.1} doublings, or about {days:.0} days if every copy works.

## 4. What it costs

| For each car | |
| --- | --- |
| Acetylene | {acetylene} |
| Electricity for the drive, hydrogen, sorting and motion | {bonding} |
| Electricity for cooling the mills to {kelvin:.0} kelvin | {cooling} |
| Allowance for {mass:.0} kilograms of factory structure spread over {cars:.0} cars | {own} |
| **Together** | **{total}** |

The table charges for the gas the sorter discards. It values the structure at the same price per kilogram as the blocks. It leaves out scrap, fans, water pumps,
labour, rent, safety, insurance and the cost of developing the machine.

| For the way there | |
| --- | --- |
| All experiments in [What would it take?](ROADMAP.md) | {knowledge} |
| From there to a first machine that makes one of its own parts | {later} |

## 5. When to stop

Each result below would end the part of the project that depends on it.

- Nobody else can place carbon on silicon with a tool.
- Fewer than 30 of 100 chosen hydrogen atoms come off diamond after two years, and silicon does no better.
- Fewer than 20 of 100 chosen places take carbon, with two different tools.
- In quantum chemistry, no way to lay carbon next to a finished row leaves more than 95 of 100 bonds right.
- A grown seam with a micrometre crack at the edge takes less than {tough:.2} joules per square metre to tear.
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
        tips = ladder::germanium(carbon, drawn.queue),
        germanium = ladder::germanium(carbon * proposed.mills, proposed.queue),
        rungs = RUNGS.iter().map(rung).collect::<String>(),
        arm = number(FIRST_ARM),
        copy = growth.copy / 3600.0,
        elapsed = growth.time / growth.doublings / 3600.0,
        doublings = growth.doublings,
        mills = growth.mass,
        days = growth.time / DAY,
        acetylene = dollars(acetylene),
        bonding = dollars(bonding),
        cooling = dollars(cooling),
        kelvin = proposed.temperature,
        mass = (ladder::mass(&factory) / 100.0).round() * 100.0,
        cars = CARS,
        own = dollars(own),
        tough = required_energy(),
        film = drawn.period,
        period = proposed.period,
        transfers = day.arms,
        pairs = number(drawn.pairs),
        hot = drawn.temperature - 273.15,
        car = number(CAR),
    )
}

fn main() -> std::io::Result<()> {
    std::fs::write(PAGE, page())
}
