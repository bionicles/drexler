//! Writes `docs/STRATEGIES.md` from the rival ideas in `apm-core`.

use apm_core::{
    Factory,
    mill::{TOOLS_AROUND, tool_rate},
    plan::CAR,
    strategy::{
        GRIPS, Grip, LATCHES, Latch, Placement, grip,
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

fn hand(hand: &dyn Grip, factory: &Factory) -> String {
    let trials = grip::trials(hand, factory);
    let least = |of: fn(&grip::Trial) -> f64| trials.iter().map(of).fold(f64::INFINITY, f64::min);
    let count = |of: fn(&grip::Trial) -> bool| trials.iter().filter(|trial| of(trial)).count();
    format!(
        "| **{}**. {} | {:.1} times what it takes | {:.1} times as strong as the hand | {} of {all} | {} of {all} | {} |
",
        hand.name(),
        hand.how(),
        least(|trial| trial.holds),
        least(|trial| trial.leaves),
        count(grip::Trial::builds),
        count(grip::Trial::takes_apart),
        hand.doubt(),
        all = trials.len(),
    )
}

fn placement(placement: &dyn Placement) -> String {
    let went =
        |(Tries { right, all }, evidence): (Tries, Evidence)| format!("{right} of {all}, {}", evidence.describe());
    let or_not = |trial: Option<(Tries, Evidence)>| trial.map_or("not tried".into(), went);
    let honest = placement.without_shortcuts().map_or("not tried".into(), |[first, gaps]| {
        format!("{} of {} laid first, {} of {} in the gaps", first.right, first.all, gaps.right, gaps.all)
    });
    format!(
        "| **{}**. {} | {:.0} | {} | {} | {} | {} | {honest} | {} |\n",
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
    let [_, height, width] = factory.chamber;
    PITCHES / (tool_rate([height, width], CAR, 86_400.0) * TOOLS_AROUND)
}

fn page() -> String {
    let factory = Factory::demo();
    let latches: String = LATCHES.iter().map(|it| latch(*it, &factory)).collect();
    let hands: String = GRIPS.iter().map(|it| hand(*it, &factory)).collect();
    let placements: String = ranked().into_iter().map(placement).collect();
    format!(
        "\
# Three of the missing inventions

<!-- Generated from crates/apm-core/src/strategy by `just strategies`. Edit those files, not this one. -->

This factory needs many things that nobody has. Three of them decide whether it can work at all: a latch that holds blocks
together and lets go when it is told to, a hand that holds a part and leaves it where it belongs, and a way to lay carbon next to
carbon that is already there. For each, this page
lists rival ideas and puts all of them through the same test. In the code, each idea is a few lines behind a trait. If you have a better one, add it, and the test will say how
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

**The table is about joints that are full of bolts.** As the factory is drawn, only one mill in 27 makes slots, so bolts hold a
ninth of a joint at most, and it would bear two fifths of the load. For the strength above, all mills along a face have to
make them. And one bolt that breaks does not show how a crack runs along a whole row.

**Perhaps the best answer is a mix.** Nobody ever takes the smallest blocks apart: a damaged one goes to the oven as a whole.
So the pieces inside them could grow together for good, where they are pressed, and only blocks that arms handle would need
bolts. That would save the smallest and most numerous latches. We have not worked it out.

The other faces of a block need latches, too. While the block is lifted, their heads have to get out of the way. So their
holes have to be longer, and the block has to go up, then to the left, and then away from the last neighbour, by a few
nanometres each. A test checks that these ways are free for all 27 parts, and that a key can reach the rails. We have not
simulated it.

## 2. A hand that lets go

**The test.** A hand has to hold a part of 50 kilograms, more than any other weighs, while a car takes 30 seconds, with a flaw of a
millimetre at the edge of its pads. There, a part tears hardest when it is pushed, for it hangs off the middle: with {pull:.1}
megapascals, by the sums for an elastic arm in all 27 moves (`crates/apm-core/scripts/carry.py`). Then it has to lose the part to the joint where it belongs, although the bolts there are not shut yet: the joint has to be twice as strong as the hand. In
recycling, it is the other way round: there, the hand has to be twice as strong as a joint whose bolts are open.

| Idea | Holds with, at worst | A joint is, at worst | Builds at so many sizes | Takes apart at so many sizes | Doubt |
| --- | --- | --- | --- | --- | --- |
{hands}
**Two kinds of hands do for all sizes.** Hands with bolts are strong enough at every size that has room for them, and they alone can
also take a car apart. The two smallest sizes have no room, but there a flaw is small, too, and hands with narrow rims are strong
enough. These need no switch: atoms attract each other wherever clean faces touch, so if each holder touches more of a part than the
one before, the part goes on by itself. Such small parts are never taken apart one by one. A damaged one goes to the oven as a whole.

**The rails of a hand hardly slide.** To open and shut, they go 11 nanometres, for a large part as for a small one. The smallest hands
work the most often. In five years at a car a day, that adds up to some 200 metres, while the feet of arms slide 78 kilometres.

**So the arms can keep the pace of the film.** With 150 kilopascals on the pads on average, and 9 metres a second at most, all 27 moves
fit into 30 seconds, and no part runs into a shelf or into another. The arm bends on the way. Its shoulder goes ahead by as much,
which can be reckoned once for every move and stored. If load, stiffness and mount are known to a hundredth, the hand then still
swings by 0.3 % of its way at worst, or 7 millimetres in the largest chamber. If they are known to a thousandth, it is 0.7.

These are sums, with the same flaw of a millimetre as for the latches. None of these hands has been simulated atom by atom. How
the force of the strips was calculated is in `crates/apm-core/scripts/strips.py`.

## 3. A way to lay carbon

**The test.** Two carbon atoms have to end up next to two others that a tool has laid before, each bonded to its own place
on the diamond, and the tool has to let go. No bond of the diamond below may be lost. First on open ground, and then beside a finished row, for most of a layer is
like that. The first pair of a row is easier or harder, so it is listed as well.

| Idea | Steps per pair | First pair of a row | Next to another pair | Beside a finished row | Chance that the next one goes well, in the hardest of these places | The same without shortcuts | Doubt |
| --- | --- | --- | --- | --- | --- | --- | --- |
{placements}
The chance is Laplace's rule: one more success than we saw, out of two more tries. So eight of eight would count for 90 %, and
not for more. It says nothing about how good the method is. A few tries on a computer are a hint which idea deserves the next
month of work, and nothing more.

**The table compares ideas, and flatters them all.** These trials take shortcuts: in the quantum ones, hydrogen is four times
as heavy as it is, friction calms all atoms, and tools move at up to 200 metres a second. The order of the film has also been
tried with light hydrogen, no friction near the pair, and a tool half as fast. There, 5 of 5 pairs that are laid first are
right, but none of 5 in the gaps: they stand up, or bonds tear below them.

**The angle, and two hydrogens.** In those trials, the tool held the pair turned by some 30 degrees against its place in the
crystal. At the right angle, 5 of 5 pairs find their places in the gaps, but one or two bonds open in the diamond below every
time. If two atoms of the next groove keep their hydrogen meanwhile, the diamond stays whole: 4 of 4. What accurate methods say about
the hills on the way is in the [list of gaps](GAPS.md).

**What is hard about it.** On bare ridges, the tool lets go whenever it goes straight up. But on its way, the pair stands up:
its lower atom holds on to both places at once, and mostly it still does so when the tool is gone. Then nothing keeps it from
lying down, and it gains 3.3 electronvolts beside a finished row. But if it leans on a neighbour first, it is stuck. Of ten
pairs that were laid next to the last one and followed to the end, five lie in their places. Three lean on the pair before
them, one is bonded to places that belong to others, and one still stands upright.

**Force does not help.** Pulled sideways, a pair holds on to one place only, and the tool does not let go of it. Pressed down
harder, it does not lie down either. That is a hint and not a result: of six pulls and four presses, only one pull was
followed to its end.

**A warmer mill is not enough.** From where most of them lean, a pair gains 1.3 electronvolts by lying down in its place, but
at least 1.15 are needed to get there. At room temperature, a pair would need weeks, and at 180 °C more than half a second,
while the next drum comes after {next:.0} milliseconds. Only above about 260 °C would it be fast enough. In trials at 180 °C,
beside a finished row, one of three pairs lies down in its place, and two lean on their neighbour. That is no better than at
room temperature.

**Every second pair first.** A pair can only lean on a pair that is already there. So every second pair is laid first, and then
one into each gap between two others. With shortcuts, that works in four of four trials of each step, beside a finished row.
The last row of a tile goes into a trench between two finished ones, and there it works in one of one for each step. Where
the block ends, the last pair of a row has a neighbour on one side only, but no open ridge on the other. There, it works in
two of two. The mill in the film lays its pairs in this order. A tile has six pairs in a row, for an odd number would always
leave one of them with a single neighbour. Nine tools sit side by side on a drum, and a layer takes 36 drums.

**A tool that keeps the pair flat.** Two bridges of carbon can tie the two germanium atoms together, so that the pair is the
third bridge and lies in a cage. By our sums, it would rather lie than stand on this tool, by 0.4 electronvolts, while on the
present one it would rather stand, by 1.1. Beside a finished row, two of three pairs lie down in their places, and the tool
lets go. The third stands up after all, and stays on the tool. How to make such a tool, and how to load it again, is open.

**The trials on covered ridges are provisional.** They use a small piece of diamond, closed with hydrogen at its rim. Some of
these hydrogens are squeezed together in pairs, close to where the carbon lands. The trials on bare ridges do not have this
flaw.

Freitas and Merkle published a whole set of tools in 2008, with 65 reactions calculated one by one. We have not put it
through this test. It would be the obvious next one.
",
        needed = NEEDED / 1e6,
        pull = grip::NEEDED / 1e6,
        force = BOLT.force * 1e9,
        drag = BOLT.drag * 1e9,
        area = BOLT.area * 1e18,
        next = between_drums(&factory) * 1e3,
    )
}

fn main() -> std::io::Result<()> {
    std::fs::write(PAGE, page())
}
