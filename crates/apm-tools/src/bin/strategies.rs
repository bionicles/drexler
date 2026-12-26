//! Writes `docs/STRATEGIES.md` from the rival ideas in `apm-core`.

use apm_core::{
    Factory,
    mill::{TOOLS_AROUND, tool_rate},
    strategy::{
        LATCHES, Latch, Placement,
        latch::{BOLT, NEEDED, Trial, trials},
        placement::{Evidence, Tries, ranked},
    },
};
use apm_tools::words::percent;

/// The generated page.
const PAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/STRATEGIES.md");

/// The smallest of some margins, in words.
fn margin(trials: &[Trial], of: impl Fn(&Trial) -> f64) -> String {
    let least = trials.iter().map(of).fold(f64::INFINITY, f64::min);
    match least {
        0.0 => "never".into(),
        least => format!("{least:.2} times what it takes"),
    }
}

fn latch(latch: &dyn Latch, factory: &Factory) -> String {
    let trials = trials(latch, factory);
    let passed = trials.iter().filter(|trial| trial.is_passed()).count();
    format!(
        "| **{}**. {} | {} | {} | {passed} of {} | {} |\n",
        latch.name(),
        latch.how(),
        margin(&trials, |trial| trial.stops),
        margin(&trials, |trial| trial.opens),
        trials.len(),
        latch.doubt()
    )
}

fn placement(placement: &dyn Placement) -> String {
    let went =
        |(Tries { right, all }, evidence): (Tries, Evidence)| format!("{right} of {all}, {}", evidence.describe());
    let or_not = |trial: Option<(Tries, Evidence)>| trial.map_or("not tried".into(), went);
    format!(
        "| **{}**. {} | {:.0} | {} | {} | {} | {} | {} |\n",
        placement.name(),
        placement.how(),
        placement.steps(),
        or_not(placement.first_of_a_row()),
        or_not(placement.beside_a_neighbour()),
        or_not(placement.beside_a_row()),
        percent(placement.hardest().expected()),
        placement.doubt()
    )
}

/// Time that a tile takes from one drum to the next, s, if a factory makes a car a day.
fn between_drums(factory: &Factory) -> f64 {
    /// Three drums stand in every bay, 49.56 nanometres long, and tools are 2.14 apart.
    const PITCHES: f64 = 49.56 / 3.0 / 2.14;
    /// Mass of a car, kg.
    const CAR: f64 = 1300.0;
    let [_, height, width] = factory.chamber;
    PITCHES / (tool_rate([height, width], CAR, 86_400.0) * TOOLS_AROUND)
}

fn page() -> String {
    let factory = Factory::demo();
    let latches: String = LATCHES.iter().map(|it| latch(*it, &factory)).collect();
    let placements: String = ranked().into_iter().map(placement).collect();
    format!(
        "\
# Two inventions that are missing

<!-- Generated from crates/apm-core/src/strategy by `just strategies`. Edit those files, not this one. -->

This factory needs two things that nobody has: a latch that holds blocks together and lets go when it is told to, and a way
to lay carbon next to carbon that is already there. For each, this page lists rival ideas and puts all of them through the
same test. In the code, each idea is a few lines behind a trait. If you have a better one, add it, and the test will say how
it compares.

## 1. A latch

**The test.** The joint has to stop a crack one millimetre wide when the car brakes hard, at {needed:.0} megapascals. When
told to open, it must need less force than the arm has that takes the block away. And it has to do both at every size of
block in the factory, from more than a metre down to 30 nanometres.

| Idea | Stops the crack with, at worst | Opens with, at worst | Sizes passed | Doubt |
| --- | --- | --- | --- | --- |
{latches}
The bolts were simulated atom by atom (`cargo run --release -p apm-md --example bolt`), as slices of 12 layers. A whole bolt of
41 layers would bear {force:.0} nanonewtons before its neck breaks. To slide, it takes {drag:.2} nanonewtons for every metre a
second, so a slow one meets next to nothing. Each takes up {area:.0} square nanometres of the joint.

**Perhaps the best answer is a mix.** Nobody ever takes the smallest blocks apart: a damaged one goes to the oven as a whole.
So the pieces inside them could grow together for good, where they are pressed, and only blocks that arms handle would need
bolts. That would save the smallest and most numerous latches. We have not worked it out.

The other faces of a block need latches, too. While the block is lifted, their heads have to get out of the way. So their
holes have to be longer, and the block has to go up, then to the left, and then away from the last neighbour, by a few
nanometres each. A test checks that these ways are free for all 27 parts, and that a key can reach the rails. We have not
simulated it.

## 2. A way to lay carbon

**The test.** Two carbon atoms have to end up next to two others that a tool has laid before, each bonded to its own place
on the diamond, and the tool has to let go. First on open ground, and then beside a finished row, for most of a layer is
like that. The first pair of a row is easier or harder, so it is listed as well.

| Idea | Steps per pair | First pair of a row | Next to another pair | Beside a finished row | Chance that the next one goes well, in the hardest place tried | Doubt |
| --- | --- | --- | --- | --- | --- | --- |
{placements}
The chance is Laplace's rule: one more success than we saw, out of two more tries. So eight of eight count for 90 %, and not
for more. It says nothing about how good the method is. A few tries on a computer are a hint which idea deserves the next
month of work, and nothing more.

**What is hard about it.** We began with pair after pair on bare ridges. The tool let go in all eleven trials in which it went straight up. But on
its way, the pair stands up: its lower atom holds on to both places at once, and mostly it still does so when the tool is
gone. Then nothing keeps it from lying down, and it gains 3.3 electronvolts beside a finished row. Five of the ten
that we finished did lie down in their places. For two of them, that was in the final settling without heat, and the one beside a finished row took
half a trillionth of a second more than the trial had lasted, in both of two repeats. One was still upright at the end. Three
leaned on the pair before them and got stuck there, and one bonded to places that belong to others. The eleventh,
beside a finished row, we stopped when the tool was gone. Its pair stood half on a wrong place, so it would hardly have made
the count better.

We also tried to lay the pair down by force. Pulled sideways, it held on to one place only, and in the one such trial that we
finished, the tool did not let go of it. Pressed down harder, no pair lay down either. We stopped the other five pulls and all
four of these before the tool was gone, so they are a hint and not a result.

**A warmer mill is not enough.** From where most of them lean, a pair gains 1.3 electronvolts by lying down in its place, but
at least 1.15 are needed to get there. Our first look at that way went in steps so coarse that it missed the top and showed
0.87. At room temperature, a pair would need weeks, and at 180 °C more than half a second, while the next drum comes after
{next:.0} milliseconds. Only above about 260 °C would it be fast enough. We also tried three pairs at 180 °C, beside a finished
row. Two leaned on their neighbour. The third still stood upright when the tool was gone, and lay down in its place within a
fifth of a trillionth of a second. That is no better than at room temperature.

**Another order works better.** A pair can only lean on the pair before it. So we laid every second pair first, and then one
into the gap between two others, all beside a finished row. In all four trials of each step, the pair ended up flat in its
places, and the tool let go. The first ones still stood upright when it left, and lay down within a trillionth of a
second. That makes eight of eight, where the first order got one of four. The last row of a tile goes into a trench between
two finished ones. There, we tried one pair of each kind, and both lay down flat, too. Where the block ends, the last pair of
a row still has a neighbour on one side only, but no open ridge on the other. Two of two ended in their places there, one of
them only in the final settling without heat. It is still few, but the mill in the film now works like that. A tile had nine pairs in a row before, and an odd number always leaves one pair with a single
neighbour. Now it has six, with nine tools side by side on a drum instead of six. The block is as wide as before, and a
layer takes 36 drums, not 54.

**A tool that keeps the pair flat.** Two bridges of carbon can tie the two germanium atoms together, so that the pair is the
third bridge and lies in a cage. By our sums, it would rather lie than stand on this tool, by 0.4 electronvolts, while on the
present one it would rather stand, by 1.1. Beside a finished row, two of three pairs lay down in their places, and the tool
let go. The third stood up after all, and stayed on the tool. How to make such a tool, and how to load it again, is open.

**The trials on covered ridges are provisional.** They use a small piece of diamond, closed with hydrogen at its rim. In that
first set, pairs of these hydrogens were squeezed into one place, some of them close to where the carbon lands. For bare
ridges, all trials have been repeated without that mistake.

Freitas and Merkle published a whole set of tools in 2008, with 65 reactions calculated one by one. We have not put it
through this test. It would be the obvious next one.
",
        needed = NEEDED / 1e6,
        force = BOLT.force * 1e9,
        drag = BOLT.drag * 1e9,
        area = BOLT.area * 1e18,
        next = between_drums(&factory) * 1e3,
    )
}

fn main() -> std::io::Result<()> {
    std::fs::write(PAGE, page())
}
