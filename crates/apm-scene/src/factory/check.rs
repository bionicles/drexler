//! The check that every block has to pass on its way back to the shelf: a gate lined with needles, and behind it a tongue
//! that pushes the blocks that fail over to another lane. It leads to the oven.
//!
//! There are more than five thousand needles around a block, one for every row of atoms. We draw a few.

use apm_geom::{
    Paint,
    machines::{DEPTH, TABLE, WALL},
};
use glam::{Affine3A, Quat, Vec3};

use super::{LANE, Painter, RATIO, Row, in_row, mills::noise};
use crate::{
    ease::ramp,
    frame::{Frame, MeshId},
};

/// Place in the row at which a block stands once it has come through the gate.
pub const BEHIND: i64 = 2;
/// When a block that has failed is pushed aside, while the row stands still. In the recycler, phases run backwards.
const PUSH: [f32; 2] = [0.15, 0.45];
/// One block in so many fails.
const FAILS: i64 = 50;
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
/// When it comes down, and when it goes up again. The row stands still from 0.6 down to 0.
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
    (number - BEHIND) as f64 + 1.0 - 0.4 * through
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

/// Whether the block with this `number` fails the check. While we look at one that does, those around it do not.
pub(super) fn is_worn(watched: Option<i64>, number: i64) -> bool {
    watched.is_none_or(|worn| (number - worn).abs() > 2 * RATIO.pow(3) as i64) && number.rem_euclid(FAILS) == 7
        || watched == Some(number)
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
        let width = self.eye.pixels(row.bay.point(Vec3::X * x), row.bay.scale);
        let mut gate = Gate {
            slab: self.kits.mill.slab,
            bay: super::Place { number: row.bay.number.wrapping_add(10 * 50), ..row.bay },
            haze,
            number: 0,
            out: self.out,
        };
        // The way of the blocks through the gate.
        let [back, front] = [-LANE - half.z, -LANE + half.z];
        let [bottom, top] = [TABLE, TABLE + 2.0 * half.y];
        let wall = -0.5 * DEPTH + WALL;
        let v = Vec3::new;
        let across = |thick: f32, y: [f32; 2], z: [f32; 2]| [v(x - thick, y[0], z[0]), v(x + thick, y[1], z[1])];

        // The block that is in the gate, how much of it has passed, and whether it is one that fails.
        let number = delivered + BEHIND;
        let through = 1.0 - ramp(0.6, 1.0, phase);
        let is_in = through > 0.0 && through < 1.0;
        let worn = is_worn(self.worn, number);

        // Posts on both sides, a beam across, and a slot in the table through which needles reach up from below.
        let [near, far, over] = [front + NEEDLE, back - NEEDLE, top + NEEDLE];
        gate.fill(across(THICK, [bottom, over + BEAM], [near, near + BEAM]), Paint::Slate);
        gate.fill(across(THICK, [bottom, over + BEAM], [wall.max(far - BEAM), far]), Paint::Slate);
        gate.fill(across(THICK, [over, over + BEAM], [far, near]), Paint::Slate);
        gate.fill(across(0.006, [bottom - 0.001, bottom + 0.0006], [back, front]), Paint::Slate);
        // A lamp lights up when a needle has jumped, until the block is out of the way.
        let found = worn && through > 0.45 && phase > PUSH[0];
        let lamp = across(0.7 * THICK, [over + BEAM, over + 1.8 * BEAM], [near - 0.02, near + 0.7 * BEAM]);
        gate.shine(lamp, if found { Paint::Coral } else { Paint::Ivory }, if found { 1.0 } else { 0.0 });

        if width > 240.0 {
            // How far a needle reaches. All rest on the block, and hang a little lower where there is none. They tremble as
            // they pass its atoms.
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
                gate.fill(across(THIN, [over - reach(0, at), over], [z - THIN, z + THIN]), Paint::Mustard);
            }
            for (at, y) in evenly(bottom, top) {
                let y = [y - THIN, y + THIN];
                gate.fill(across(THIN, y, [near - reach(1, at), near]), Paint::Mustard);
                gate.fill(across(THIN, y, [far, far + reach(2, at)]), Paint::Mustard);
            }
            // The comb slides down between two blocks, with needles on both of its sides.
            let sunk = (1.0 - ramp(DOWN[0], DOWN[1], phase)) * ramp(UP[0], UP[1], phase);
            let y = over + 0.5 * BEAM - sunk * (over + 0.5 * BEAM - bottom - 0.004);
            let [thick, needle] = COMB;
            gate.fill(across(thick, [y - 0.004, y + 0.004], [back, front]), Paint::Ivory);
            for (_, z) in evenly(back, front) {
                gate.fill(across(thick + needle, [y - 0.001, y + 0.001], [z - THIN, z + THIN]), Paint::Mustard);
            }
            for z in [back + 0.2 * half.z, front - 0.2 * half.z] {
                gate.fill(
                    across(thick, [y, y + over + 0.5 * BEAM - bottom], [z - 0.005, z + 0.005]),
                    Paint::Ivory,
                );
            }
        }

        // The tongue comes out of the back wall with the block that it pushes, and goes back.
        let going = 1.0 - ramp(PUSH[0], PUSH[1], phase);
        let out = if worn { 2.0 * LANE * going * ramp(0.0, PUSH[0], phase) } else { 0.0 };
        let middle = in_row(BEHIND as f32, 0.0);
        let plate = back - 0.002 + out;
        let center = bottom + 0.75 * half.y;
        let [wide, tall] = [Vec3::X * 0.09, Vec3::Y * 0.5 * half.y];
        let at = |z: f32| v(middle, center, z);
        gate.fill([at(plate - 0.008) - wide - tall, at(plate) + wide + tall], Paint::Mustard);
        if out > 0.0 {
            let arm = v(0.012, 0.012, 0.0);
            gate.fill([at(wall) - arm, at(plate - 0.008) + arm], Paint::Slate);
        }
    }
}

/// Points at even distances between two ends: how far each is on the way, 0–1, and where.
fn evenly(from: f32, to: f32) -> impl Iterator<Item = (f32, f32)> {
    let count = ((to - from) / PITCH).round().max(1.0);
    (0..count as usize).map(move |n| (n as f32 + 0.5) / count).map(move |at| (at, from + at * (to - from)))
}

/// Draws the gate's bars, one after another.
struct Gate<'a> {
    slab: MeshId,
    bay: super::Place,
    haze: f32,
    number: u32,
    out: &'a mut Frame,
}

impl Gate<'_> {
    fn fill(&mut self, bar: [Vec3; 2], paint: Paint) {
        self.shine(bar, paint, 0.0);
    }

    fn shine(&mut self, [low, high]: [Vec3; 2], paint: Paint, glow: f32) {
        let pose = Affine3A::from_scale_rotation_translation(high - low, Quat::IDENTITY, 0.5 * (low + high));
        let bar = self.bay.instance(self.number, pose).paint(paint).glow(glow).haze(self.haze);
        self.out.draw(self.slab, bar);
        self.number += 1;
    }
}
