//! The check that every block has to pass on its way back to the shelf: a gate lined with needles, and behind it a tongue
//! that pushes the blocks that fail over to another lane. It leads to the oven.
//!
//! There are more than five thousand needles around a block, one for every row of atoms. We draw a few.

use apm_geom::{
    Paint,
    machines::{DEPTH, TABLE, WALL},
};
use glam::{Affine3A, Quat, Vec3};

use super::{LANE, MOVES_UP, Painter, QUEUE, Row, in_row, mills::noise};
use crate::ease::ramp;

/// Place in the row at which a block stands once it has come through the gate.
pub const BEHIND: i64 = 2;
/// When a block that has failed is pushed aside, while the row stands still. In the recycler, phases run backwards.
const PUSH: [f32; 2] = [0.15, 0.45];
/// One block in so many fails.
pub(crate) const FAILS: i64 = 50;
/// Where the queue in front of the oven ends, as a place in the row. Until there, a block that has failed moves up with the
/// others.
const QUEUE_ENDS: i64 = 25;
/// Half the thickness of the gate along the row, and how wide its beams are. All of it is outside the way of the blocks.
const THICK: f32 = 0.012;
const BEAM: f32 = 0.032;
/// Length of the needles, their thickness, and the distance from one that we draw to the next.
const NEEDLE: f32 = 0.028;
const THIN: f32 = 0.0022;
const PITCH: f32 = 0.0068;
/// How far a needle jumps, of its length.
const JUMP: f32 = 0.6;
/// The comb that comes down between two blocks: half its thickness, and the length of its needles. It just fits.
const COMB: [f32; 2] = [0.0035, 0.0075];
/// When it comes down, and when it goes up again. The row stands still from [`MOVES_UP`] down to 0.
const DOWN: [f32; 2] = [0.36, 0.58];
const UP: [f32; 2] = [0.08, 0.32];

/// Where the gate is, in bays from the middle of the first one.
pub fn place() -> f32 {
    in_row(BEHIND as f32 - 0.5, 0.0)
}

/// Where in the gate the front upper edge of a block passes, `half` as large as it is.
pub fn corner(half: Vec3) -> Vec3 {
    Vec3::new(place(), TABLE + 2.0 * half.y, half.z - LANE)
}

/// How many blocks have been handed on when the block with a `number` is `through` the gate, 0–1; and when it is
/// `aside`. Both fall while the recycler runs.
pub fn passing(number: i64, through: f64) -> f64 {
    (number - BEHIND) as f64 + 1.0 - f64::from(MOVES_UP[1] - MOVES_UP[0]) * through
}
/// See [`passing`].
pub fn pushing(number: i64, aside: f64) -> f64 {
    (number - BEHIND) as f64 + f64::from(PUSH[1]) - f64::from(PUSH[1] - PUSH[0]) * aside
}

/// How far a block has been pushed over to the front lane, if it is `worn`, the `turn`th in the row.
pub(super) fn pushed(worn: bool, turn: i64, phase: f32) -> f32 {
    match turn - BEHIND {
        _ if !worn => 0.0,
        ..0 => 0.0,
        0 => 1.0 - ramp(PUSH[0], PUSH[1], phase),
        _ => 1.0,
    }
}

/// Whether the block with this `number` fails the check, if we look at one that does.
pub(super) fn is_worn(watched: Option<i64>, number: i64) -> bool {
    (number - watched.unwrap_or(0)).rem_euclid(FAILS) == 0
}

/// Whether a block that has failed still moves up with the row, the `turn`th in it.
pub(super) fn is_underway(turn: i64) -> bool {
    turn <= QUEUE_ENDS
}

/// The blocks that wait for the oven in the front lane, from the first behind `from` on: their numbers, and where they are, in
/// bays from the middle of the first. The queue moves up by one place while the row hands on as many blocks as it takes for
/// one to fail, so there is always room for the next, and as many get to the oven as fail.
pub(super) fn waiting(watched: Option<i64>, made: f64, from: f32) -> impl Iterator<Item = (i64, f32)> {
    let ends = made + QUEUE_ENDS as f64;
    let fails = FAILS as f64;
    let joined = ((ends - watched.unwrap_or(0) as f64) / fails).ceil() as i64;
    let last = watched.unwrap_or(0) + FAILS * joined;
    let moved = ((last as f64 - ends) / fails) as f32;
    let place = move |n: i64| in_row(QUEUE_ENDS as f32 + moved + n as f32, 0.0);
    let first = ((place(0) - from) / QUEUE).ceil().max(0.0) as i64;
    (first..).map(move |n| (last + FAILS * n, place(n)))
}

impl Painter<'_> {
    /// The gate and the tongue. The row has handed on so many blocks, with `half` as half their size, and is at that
    /// `phase` of the next.
    pub(super) fn check(&mut self, row: &Row, delivered: i64, phase: f32, half: Vec3) {
        let x = place();
        let haze = self.veiled(row, 0.5 - x);
        if haze >= 1.0 || self.blur > 0.0 {
            return;
        }
        let bay = super::Place { number: row.bay.number.wrapping_add(10 * 50), ..row.bay };
        let mut gate = Gate { worn: is_worn(self.worn, delivered + BEHIND), phase, half, bars: Vec::new() };
        gate.frame();
        if self.eye.pixels(row.bay.point(Vec3::X * x), row.bay.scale) > 240.0 {
            gate.needles();
            gate.comb();
        }
        gate.tongue();
        for (number, Bar { ends: [low, high], paint, glow }) in gate.bars.into_iter().enumerate() {
            let pose = Affine3A::from_scale_rotation_translation(high - low, Quat::IDENTITY, 0.5 * (low + high));
            let bar = bay.instance(number as u32, pose).paint(paint).glow(glow).haze(haze);
            self.out.draw(self.kits.mill.slab, bar);
        }
    }
}

/// A box, from its lowest corner to its highest.
struct Bar {
    ends: [Vec3; 2],
    paint: Paint,
    glow: f32,
}

/// Everything at the gate but the blocks.
struct Gate {
    /// Whether the block that is in it, or has just come through, is one that fails.
    worn: bool,
    phase: f32,
    /// Half the size of the blocks.
    half: Vec3,
    bars: Vec<Bar>,
}

impl Gate {
    fn fill(&mut self, ends: [Vec3; 2], paint: Paint) {
        self.bars.push(Bar { ends, paint, glow: 0.0 });
    }

    /// The way of the blocks: from the table up, and from the back to the front.
    fn way(&self) -> [[f32; 2]; 2] {
        [[TABLE, TABLE + 2.0 * self.half.y], [-LANE - self.half.z, -LANE + self.half.z]]
    }

    /// A box on both sides of the plane of the gate.
    fn across(thick: f32, y: [f32; 2], z: [f32; 2]) -> [Vec3; 2] {
        [Vec3::new(place() - thick, y[0], z[0]), Vec3::new(place() + thick, y[1], z[1])]
    }

    /// How much of the block has passed.
    fn through(&self) -> f32 {
        1.0 - ramp(MOVES_UP[0], MOVES_UP[1], self.phase)
    }

    /// Posts on both sides, a beam across, a slot in the table through which needles reach up from below, and a lamp.
    fn frame(&mut self) {
        let [[bottom, top], [back, front]] = self.way();
        let wall = -0.5 * DEPTH + WALL;
        let [near, far, over] = [front + NEEDLE, back - NEEDLE, top + NEEDLE];
        self.fill(Self::across(THICK, [bottom, over + BEAM], [near, near + BEAM]), Paint::Slate);
        self.fill(Self::across(THICK, [bottom, over + BEAM], [wall.max(far - BEAM), far]), Paint::Slate);
        self.fill(Self::across(THICK, [over, over + BEAM], [far, near]), Paint::Slate);
        self.fill(Self::across(0.006, [bottom - 0.001, bottom + 0.0006], [back, front]), Paint::Slate);
        // The lamp lights up when a needle has jumped, until the block is out of the way.
        let found = self.worn && self.through() > 0.45 && self.phase > PUSH[0];
        let ends = Self::across(0.7 * THICK, [over + BEAM, over + 1.8 * BEAM], [near - 0.02, near + 0.7 * BEAM]);
        let (paint, glow) = if found { (Paint::Coral, 1.0) } else { (Paint::Ivory, 0.0) };
        self.bars.push(Bar { ends, paint, glow });
    }

    /// All rest on the block, and hang a little lower where there is none. They tremble as they pass its atoms.
    fn needles(&mut self) {
        let [[bottom, top], [back, front]] = self.way();
        let [near, far, over] = [front + NEEDLE, back - NEEDLE, top + NEEDLE];
        let through = self.through();
        let is_in = through > 0.0 && through < 1.0;
        let worn = self.worn;
        let reach = |side: u32, at: f32| {
            let seed = 100 * side + (at * 97.0) as u32;
            let bump = 0.05 * noise(seed, (800.0 * through) as u32 % 4096);
            // What is wrong is near the front edge of the top.
            let is_hit = worn && side == 0 && (at - 0.84).abs() < 0.03;
            let jump = ramp(0.40, 0.42, through) * (1.0 - ramp(0.50, 0.58, through));
            let jump = if is_hit { JUMP * jump } else { 0.0 };
            NEEDLE * if is_in { 1.0 - bump - jump } else { 1.06 }
        };
        for (at, z) in evenly(back, front) {
            self.fill(Self::across(THIN, [over - reach(0, at), over], [z - THIN, z + THIN]), Paint::Mustard);
        }
        for (at, y) in evenly(bottom, top) {
            let y = [y - THIN, y + THIN];
            self.fill(Self::across(THIN, y, [near - reach(1, at), near]), Paint::Mustard);
            self.fill(Self::across(THIN, y, [far, far + reach(2, at)]), Paint::Mustard);
        }
    }

    /// The comb slides down between two blocks, with needles on both of its sides. It hangs on two bands that unroll from
    /// the beam: there is no room above for rods.
    fn comb(&mut self) {
        let [[bottom, top], [back, front]] = self.way();
        let high = top + NEEDLE + 0.5 * BEAM;
        let sunk = (1.0 - ramp(DOWN[0], DOWN[1], self.phase)) * ramp(UP[0], UP[1], self.phase);
        let y = high - sunk * (high - bottom - 0.004);
        let [thick, needle] = COMB;
        self.fill(Self::across(thick, [y - 0.004, y + 0.004], [back, front]), Paint::Ivory);
        for (_, z) in evenly(back, front) {
            self.fill(Self::across(thick + needle, [y - 0.001, y + 0.001], [z - THIN, z + THIN]), Paint::Mustard);
        }
        for z in [back + 0.2 * self.half.z, front - 0.2 * self.half.z] {
            self.fill(Self::across(thick, [y, high], [z - 0.005, z + 0.005]), Paint::Ivory);
        }
    }

    /// The tongue comes out of the back wall with the block that it pushes, and goes back.
    fn tongue(&mut self) {
        let [[bottom, _], [back, _]] = self.way();
        let wall = -0.5 * DEPTH + WALL;
        let going = 1.0 - ramp(PUSH[0], PUSH[1], self.phase);
        let out = if self.worn { 2.0 * LANE * going * ramp(0.0, PUSH[0], self.phase) } else { 0.0 };
        let plate = back - 0.002 + out;
        let [wide, tall] = [Vec3::X * 0.09, Vec3::Y * 0.5 * self.half.y];
        let high = bottom + 0.75 * self.half.y;
        let at = |z: f32| Vec3::new(in_row(BEHIND as f32, 0.0), high, z);
        self.fill([at(plate - 0.008) - wide - tall, at(plate) + wide + tall], Paint::Mustard);
        if out > 0.0 {
            let arm = Vec3::new(0.012, 0.012, 0.0);
            self.fill([at(wall) - arm, at(plate - 0.008) + arm], Paint::Slate);
        }
    }
}

/// Points at even distances between two ends: how far each is on the way, 0–1, and where.
fn evenly(from: f32, to: f32) -> impl Iterator<Item = (f32, f32)> {
    let count = ((to - from) / PITCH).round().max(1.0);
    (0..count as usize).map(move |n| (n as f32 + 0.5) / count).map(move |at| (at, from + at * (to - from)))
}

#[cfg(test)]
mod tests {
    use apm_geom::machines::HEIGHT;

    use super::{
        super::{PRODUCT_FILL, WORKS_AT, lane, split_cycles},
        *,
    };

    /// Where all blocks of a row are, bay and lane, when the row has handed on `made`.
    fn blocks(made: f64) -> Vec<(i64, f32, f32)> {
        let watched = Some(3);
        let end = -WORKS_AT - 0.5;
        let (delivered, phase) = split_cycles(made);
        let row = (0..)
            .map(|turn| (turn, in_row(turn as f32, phase)))
            .take_while(|(_, x)| *x >= end)
            .map(|(turn, x)| (turn, x, pushed(is_worn(watched, delivered + turn), turn, phase)))
            .filter(|(turn, _, failed)| *failed < 1.0 || is_underway(*turn))
            .map(|(turn, x, failed)| (delivered + turn, x, lane(x, true, failed)));
        let queue = waiting(watched, made, 0.0).take_while(|(_, x)| *x >= end).map(|(n, x)| (n, x, LANE));
        row.chain(queue).collect()
    }

    #[test]
    fn good_and_failed_blocks_never_run_into_each_other() {
        for step in 0..2000 {
            let made = 100.0 + f64::from(step) * 0.0503;
            let blocks = blocks(made);
            for (n, (number, x, lane)) in blocks.iter().enumerate() {
                for (other, there, across) in &blocks[..n] {
                    assert!(number != other, "{number} is in two places at {made}");
                    let is_beside = (x - there).abs() < PRODUCT_FILL as f32;
                    let is_apart = (lane - across).abs() > 1.99 * LANE;
                    assert!(!is_beside || is_apart, "{number} and {other} at {x} and {there}, {made}");
                }
            }
        }
    }

    #[test]
    fn blocks_move_steadily_into_the_queue() {
        for step in 0..4000 {
            let [before, after] = [0.0, 0.01].map(|more| blocks(100.0 + f64::from(step) * 0.0253 + more));
            for (number, x, lane) in after.iter().filter(|(_, x, _)| *x > -WORKS_AT) {
                let Some((_, then, across)) = before.iter().find(|(n, ..)| n == number) else { continue };
                assert!((x - then).abs() < 0.05 && (lane - across).abs() < 0.05, "{number}: {then} to {x}");
            }
        }
    }

    #[test]
    fn nothing_at_the_gate_cuts_into_a_block() {
        /// Half a block, as large as they get.
        const HALF: Vec3 = Vec3::new(0.2883, 0.1489, 0.1336);
        /// Needles may press a little.
        const PRESS: f32 = 0.07 * NEEDLE;
        for step in 0..500 {
            let made = 100.0 + f64::from(step) * 0.1002;
            let (delivered, phase) = split_cycles(made);
            let mut gate =
                Gate { worn: is_worn(Some(3), delivered + BEHIND), phase, half: HALF, bars: Vec::new() };
            gate.frame();
            gate.needles();
            gate.comb();
            gate.tongue();
            for Bar { ends: [low, high], .. } in &gate.bars {
                assert!(high.y < 0.5 * HEIGHT - WALL, "something is {} high at {phase}", high.y);
                assert!(low.y > -0.5 * HEIGHT + WALL && low.x < high.x && low.z.abs() < 0.5 * DEPTH);
            }
            for (number, x, lane) in blocks(made) {
                let middle = Vec3::new(x, TABLE + HALF.y, lane);
                for (n, Bar { ends: [low, high], .. }) in gate.bars.iter().enumerate() {
                    let inside = HALF + 0.5 * (*high - *low) - (0.5 * (*low + *high) - middle).abs();
                    assert!(
                        inside.min_element() <= PRESS,
                        "bar {n} of {} is {inside} deep in block {number} at {phase}",
                        gate.bars.len()
                    );
                }
            }
        }
    }
}
