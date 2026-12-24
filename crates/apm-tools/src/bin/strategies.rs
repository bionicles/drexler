//! Writes `docs/STRATEGIES.md` from the rival ideas in `apm-core`.

use apm_core::{
    Factory,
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
    format!(
        "| **{}**. {} | {:.0} | {} | {} | {} | {} |\n",
        placement.name(),
        placement.how(),
        placement.steps(),
        went(placement.first_of_a_row()),
        went(placement.beside_a_neighbour()),
        percent(placement.beside_a_neighbour().0.expected()),
        placement.doubt()
    )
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
The bolts were simulated atom by atom (`cargo run --release -p apm-md --example bolt`). One bolt bore {force:.0}
nanonewtons before its neck broke, and took {slides:.0} to slide out. Each takes up {area:.0} square nanometres of the joint.

**Perhaps the best answer is a mix.** Nobody ever takes the smallest blocks apart: a damaged one goes to the oven as a whole.
So the pieces inside them could grow together for good, where they are pressed, and only blocks that arms handle would need
bolts. That would save the smallest and most numerous latches. We have not worked it out.

The other faces of a block need latches, too. While the block is lifted, their heads have to get out of the way. So their
holes have to be longer, and the block has to go up, then to the left, and then away from the last neighbour, by a few
nanometres each. A test checks that these ways are free for all 27 parts, and that a key can reach the rails. We have not
simulated it.

## 2. A way to lay carbon

**The test.** Two carbon atoms have to end up next to two others that a tool has laid before, each bonded to its own place
on the diamond, and the tool has to let go. The first pair of a row is easier or harder, so it is listed as well.

| Idea | Steps per pair | First pair of a row | Next to another pair | Chance that the next try works | Doubt |
| --- | --- | --- | --- | --- | --- |
{placements}
The chance is Laplace's rule: one more success than we saw, out of two more tries. So two of two count for 75 %, and not for
certainty. It says nothing about how good the method is. A few tries on a computer are a hint which idea deserves the next
month of work, and nothing more.

**The trials on the ridged face are being repeated.** They use a small piece of diamond, closed with hydrogen at its rim. In
the first set, pairs of these hydrogens were squeezed into one place, some of them close to where the carbon lands. So the
numbers above are provisional.

Freitas and Merkle published a whole set of tools in 2008, with 65 reactions calculated one by one. We have not put it
through this test. It would be the obvious next one.
",
        needed = NEEDED / 1e6,
        force = BOLT.force * 1e9,
        slides = BOLT.slides[0] * 1e9,
        area = BOLT.area * 1e18,
    )
}

fn main() -> std::io::Result<()> {
    std::fs::write(PAGE, page())
}
