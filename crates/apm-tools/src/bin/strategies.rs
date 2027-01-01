//! Writes `docs/STRATEGIES.md` from the rival ideas in `apm-core`.

use apm_core::{
    Factory,
    factory::GARAGE_PERIOD,
    gaps,
    mill::overcome,
    schedule::busiest_hand,
    strategy::{
        GRIPS, Grip, LATCHES, Latch, Placement, grip,
        latch::{BOLT, NEEDED, Trial, arm_bears, required_energy, samples, trials},
        placement::{Evidence, Tries, ranked},
    },
    units::EV,
};
use apm_tools::words::{grouped, percent};

/// The generated page.
const PAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/STRATEGIES.md");

/// The smallest of some margins, in words.
fn margin(trials: &[Trial], of: impl Fn(&Trial) -> f64) -> String {
    let least = trials.iter().map(of).fold(f64::INFINITY, f64::min);
    match least {
        0.0 => "never".into(),
        least if least < 0.005 => "under 0.005".into(),
        least => format!("{least:.2}"),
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
        "| **{}**. {} | {:.2} | {:.2} | {:.2} | {} of {all} | {} of {all} | {} |\n",
        hand.name(),
        hand.how(),
        least(|trial| trial.holds),
        least(|trial| trial.leaves),
        least(|trial| trial.fetches),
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

fn stages(factory: &Factory) -> String {
    let value = |v: f64| {
        if v < 0.01 {
            format!("{v:.3e}")
        } else {
            let decimals = (3 - v.log10().floor() as i32).max(0) as usize;
            format!("{v:.decimals$}")
        }
    };
    factory
        .arm_loads()
        .map(|(stage, load)| {
            let row = [stage.period, load.mass, load.force, load.pull, load.capacity, load.stem / 1e6].map(value);
            format!("| {} | {} |\n", stage.index, row.join(" | "))
        })
        .collect()
}

fn page() -> String {
    let next = gaps::between_drums();
    // Half the pairs cross in the time to the next drum. Eyring (1935), doi.org/10.1063/1.1749604.
    let halfway = overcome(next, 0.5, 260.0 + 273.15) / EV;
    let factory = Factory::stocked();
    let garage = factory.stage(0);
    let feeder = factory.stage(1);
    let motor = factory.stage(grip::SMALL);
    let cycles = gaps::rail_cycles(&factory);
    let transfer = gaps::garage_transfer(&factory);
    let [_, film, full] = samples().joints;
    let load = grip::load(garage.chamber[0], garage.period);
    // Isolate lift at zero speed, then subtract it from the work at each pace.
    let first = Factory { stages: 1, ..factory };
    let lift = Factory { speed: 0.0, ..first }.arm_work();
    let limit = factory.all_stages().map(|s| grip::car_period(&s)).fold(0.0, f64::max);
    let latches: String = LATCHES.iter().map(|it| latch(*it, &factory)).collect();
    let hands: String = GRIPS.iter().map(|it| hand(*it, &factory)).collect();
    let placements: String = ranked().into_iter().map(placement).collect();
    format!(
        "\
# Three of the missing inventions

<!-- Generated from crates/apm-core/src/strategy by `just strategies`. Edit those files, not this one. -->

A latch must hold a car together in a crash. A hand must let go of a part without pulling the joint apart.
And a tool must lay carbon beside other carbon without disturbing it. Here we compare designs for each job.

## 1. A latch

**The test.** When the front brake takes a blow, the wheels load their mounts but do nothing to stiffen the body.
Near a round hole we estimate {frame:.2} MPa in the frame and {skin:.2} MPa in the skin
(`crates/apm-core/scripts/weigh_car.py`). The skin sets the limit. To stop a crack a millimetre deep at an edge,
the joint must take at least {needed:.2} joules per square metre to tear. Stresses at the mounts are still open.

To open the joint, an arm must support the part and lift one edge without overloading the stem or either link.
The table gives the smallest ratios of strength to load across all sizes. A ratio below one fails.
The latch must also fit inside the block.

| Idea | Crack margin | Opening margin | Sizes passed | What could fail |
| --- | --- | --- | --- | --- |
{latches}
**Pulling a bolt.** Two simulated slices broke at the neck. Each had 12 layers of a 41-layer head.
In one pull the drive supplied 609 electronvolts, including drag. Subtract the drag measured before contact
and scale by length. That gives {force:.0} nanonewtons per bolt and {full:.2} joules per square metre for a face
covered in bolts. Some of the work could be heat. A crack might also run through the hollow block.

The joint in the film has shorter bolts, for its block is thinner, and bare margins. It takes {film:.2} joules per square metre.
That bears about {fraction:.0}% of the stress at the crack, if all the work goes into tearing. The table assumes the longer bolts,
all over the face.

**Sliding a bolt.** At 25 and 50 metres a second a short slice gave mean forces of −0.010 and +0.003 nanonewtons.
Even the stationary control gave −0.038. A full head gave 6.058 nanonewtons at 100.09 metres a second over
one repeat after startup. Continuous lips kept it engaged. We still need to measure the force to unlock it
and the drag at working speed. The comb pulls the rails to lock them, and pushes them to open the joint. With one nanonewton of drag per bolt, a pushed rail
buckles at {pitches:.1} spacings. For 300 bolts it needs less than {drag:.2} femtonewtons per bolt.

**Perhaps the best answer is a mix.** Nobody ever takes the smallest blocks apart: a damaged one goes to the oven as a whole.
So the pieces inside them could grow together for good, where they are pressed, and only blocks that arms handle would need
bolts. That saves the smallest and most numerous latches. On a small block, plates, bolts and rails take 14% of the volume, and the whole
frame may have only 5%. On groups of nine blocks along each edge, they take 2%. We still need a way to join the blocks inside
for good, a way to move rails that long, and spares for whole groups.

The other faces of a block need latches, too. While the block is lifted, their heads have to get out of the way. So their
holes have to be longer, and the block has to go up, then to the left, and then away from the last neighbour, by a few
nanometres each. A test checks that these ways are free for all 27 parts, and that a key can reach the rails. We have not
simulated it.

## 2. A hand that lets go

**The film is too fast.** Three stages in, a motor piece can weigh {mass:.1} grams. Five separate moves
would need at least 100 milliseconds in a slot of 43. Even with smooth turns the estimated pull at the edge
of the pad reaches 15 MPa on that path. Across all sizes the design must allow for {film_edge:.1} MPa
at {film_time:.0} seconds per car.

**From stock.** The slowest motor needs a car period of at least {limit:.1} seconds under our assumptions.
Round up to {period:.0} seconds. Each room gets a third of the time of the room it feeds. The first feeder
now asks the most of the pads, {edge:.2} MPa. The smallest sleds need thrust throughout the stroke.

**The test.** Allow a flaw at each pad edge up to a millimetre wide or a tenth of the pad width, whichever
is smaller. Count the weight of the load and the twist from carrying it off centre. Lock the receiving joint,
then peel off both pads. To take the car apart, unlock the joint and lift its nearer edge.

For carrying, take the smaller margin of the pads and the arm. It must reach one. Both transfers must reach
two, including the turning load on the stem. A zero for pickup means the pads cannot even support the weight.

| Idea | Carry | Release | Pickup | Builds | Takes apart | What could fail |
| --- | --- | --- | --- | --- | --- | --- |
{hands}
**The bolted hand passes both ways at all {count} arm stages.** In the garage it takes {force_garage} newtons
to carry the part. With the twist, the load on the pads is equivalent to a straight pull of {pull} newtons.
We estimate they bear {capacity}. Peeling off the pads takes {release:.0} newtons. Opening the joint takes
{peel:.0} newtons and can turn the hand with a moment of {moment:.0} newton metres. The smaller stages with
beams and sliding shoes need separate tests.

**Loads by stage.** Stage zero is the garage. In the feeders we allow for a solid motor piece filling the largest cell.
The last column gives the stress in the stem during the move.

| Stage | Seconds per room | Mass limit (kg) | Force (N) | Pull with twist (N) | Pad capacity (N) | Stem (MPa) |
| --- | --- | --- | --- | --- | --- | --- |
{loads}
Give each arm two tapered links of solid diamond and a narrow tip. The round stem has a radius of {stem:.0} mm
in the garage and shrinks with the room. The highest stem stress is {peak:.1} MPa against {allow:.1} allowed there.
The paths clear the sampled boxes for the car and six sizes of feeder (`crates/apm-core/scripts/carry.py`).
Real bearings, motors and joints flex. Test the closest passes and the final approach with loaded fixtures.

**Work and wear.** Count every rise in energy, including empty moves. Give no credit for braking or lowering.
In the garage alone, speeding up the moving parts takes about {faster:.0} joules per kilogram at film speed and
{slower:.2} at stock speed. Lifting still takes about {lift:.0}. Across the arm stages we get {work:.0} joules per
kilogram before friction.

Opening and closing moves a rail {pitch:.1} nanometres. The busiest hand takes {tasks} turns per cycle.
At a car a day for five years the busiest small hand makes {turns:.1} billion moves. Its rails travel
{travel:.0} metres. A foot on the floor travels about 77 kilometres.

The pad estimates assume two flat contacts and a crack. No simulation has tested a whole hand atom by atom.
The calculation for charged strips is in `crates/apm-core/scripts/strips.py`.

## 3. A way to lay carbon

**The test.** Two carbon atoms have to end up next to two others that a tool has laid before, each bonded to its own place
on the diamond, and the tool has to let go. No bond of the diamond below may be lost. First on open ground, and then beside a finished row, for most of a layer is
like that. The first pair of a row is easier or harder, so it is listed as well.

| Idea | Steps per pair | First pair of a row | Next to another pair | Beside a finished row | Chance that the next one goes well, in the hardest of these places | The same without shortcuts | Doubt |
| --- | --- | --- | --- | --- | --- | --- | --- |
{placements}
To estimate the chance of success we add one success and one failure to the trials in the hardest place.
That gives four successes in four trials a score of five in six. These scores help choose what to try next.
They tell us little about a real mill.

**The shortcuts matter.** In the fast quantum calculations, hydrogen has four times its normal mass.
Friction slows every atom and the tool moves at up to 200 metres a second. We also tried bare diamond
with ordinary hydrogen, no friction near the pair and half the tool speed. All five pairs laid first sat
correctly. All five in the gaps stood up or tore bonds below them.

**The angle and the next groove.** We turned the tool about 30 degrees to line up the pair.
On bare diamond five of five pairs landed, but a bond underneath broke each time. A smaller sample
survived one trial. The table counts four trials with two hydrogens in the next groove. All four kept
the carbon bonds intact. In the last gap of a row a hydrogen moved at the rim in both trials.
With the rim held still and only the working groove bare, both trials succeeded.
See the [trial records](../crates/apm-md/data/trials) and the [list of gaps](GAPS.md).

**A row is covered last.** So all of the face keeps its hydrogen, except in the groove that is being filled. But the pairs of the new row
have to stay bare until it is complete. If those on both sides of a gap have hydrogen already, it reaches into the gap: in a learned force
field, without heat, the next pair then has to be pushed against 3 electronvolts, and still finds no place. Between bare ones, it goes in
and has all four of its bonds.

**What is hard about it.** On bare ridges, the tool lets go whenever it goes straight up. But on its way, the pair stands up:
its lower atom holds on to both places at once, and mostly it still does so when the tool is gone. Then nothing keeps it from
lying down, and it gains 3.3 electronvolts beside a finished row. But if it leans on a neighbour first, it is stuck. Of ten
pairs that were laid next to the last one and followed to the end, five lie in their places. Three lean on the pair before
them, one is bonded to places that belong to others, and one still stands upright.

**Force does not help.** Pulled sideways, a pair holds on to one place only, and the tool does not let go of it. Pressed down
harder, it does not lie down either. That is a hint and not a result: of six pulls and four presses, only one pull was
followed to its end.

**Can heat help a misplaced pair lie down?** A leaning pair would give up 1.3 electronvolts by lying down,
but needs at least 1.15 to start. At one car a day the next drum arrives in {delay:.2} milliseconds.
Even at 260 °C, only half the pairs would get over a barrier of {halfway:.2} electronvolts in that time.
In three trials at 180 °C beside a finished row, one pair lay down and two leaned on their neighbour.

**Every second pair first.** A pair can only lean on a pair that is already there. So every second pair is laid first, and then
one into each gap between two others. On bare diamond beside a finished row, four of four first pairs
succeed with shortcuts. Only one of four in the gaps leaves the diamond intact.
The last row of a tile goes into a trench between two finished ones, and there it works in one of one for each step. Where
the block ends, the last pair of a row has a neighbour on one side only, but no open ridge on the other. There, it works in
two of two. The mill in the film lays its pairs in this order. A tile has six pairs in a row, for an odd number would always
leave one of them with a single neighbour. Nine tools sit side by side on a drum, and a layer takes 36
such drums, and 162 wheels that clear the grooves and cover the rows.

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
        frame = NEEDED / 1e6,
        skin = gaps::skin_stress() / 1e6,
        needed = required_energy(),
        force = BOLT.force * 1e9,
        full = full.faces.energy,
        film = film.faces.energy,
        fraction = 100.0 * (film.faces.energy / required_energy()).sqrt(),
        pitches = (BOLT.drag_limit(1.0) * 1e9).cbrt(),
        drag = BOLT.drag_limit(300.0) * 1e15,
        mass = grip::load(motor.chamber[0], GARAGE_PERIOD).mass * 1e3,
        film_edge = grip::NEEDED / 1e6,
        film_time = GARAGE_PERIOD,
        period = garage.period,
        edge = grip::required(garage.period) / 1e6,
        count = factory.stages,
        force_garage = grouped(load.force),
        pull = grouped(load.pull),
        capacity = grouped(load.capacity),
        release = transfer.release,
        peel = transfer.peel,
        moment = transfer.moment,
        loads = stages(&factory),
        stem = grip::STEM * garage.chamber[0] * 1e3,
        peak = grip::load(feeder.chamber[0], garage.period).stem / 1e6,
        allow = arm_bears(feeder.chamber[0]) / 1e6,
        faster = Factory { stages: 1, ..Factory::demo() }.arm_work() - lift,
        slower = first.arm_work() - lift,
        work = factory.arm_work(),
        pitch = BOLT.pitch * 1e9,
        tasks = busiest_hand(),
        turns = cycles * 1e-9,
        travel = cycles * BOLT.pitch,
        delay = next * 1e3,
    )
}

fn main() -> std::io::Result<()> {
    std::fs::write(PAGE, page())
}
