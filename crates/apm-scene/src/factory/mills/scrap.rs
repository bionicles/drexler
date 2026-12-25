//! What becomes of blocks in which something went wrong.
//!
//! Behind the last drum of every section stands a row of needles, one for every file of atoms along the belt. They run
//! over the layer that has just been laid, for the next one would hide what is wrong with it. Where a pair stands
//! upright, its needle jumps, and that puts up a flag beside the block. The flag is all that the mill needs to remember.
//!
//! Between the last drum and the table there is a loft. Blocks whose flag is up are lifted into it by a pair of clamps,
//! and a spare comes down into the empty place, so that the presses never miss a beat. While they rest, the mill goes on:
//! it fills up the spares, and lets the scrap out, in blocks of its own. We do not watch that.

use apm_geom::mill::{NEEDLE, ROW, ROWS, TALL, needles};

use super::{
    blocks::{HALF, corner, level},
    *,
};
use crate::{
    ease::{linstep, smoother},
    layer::place,
};

/// One block in so many has a fault. We choose that: nobody knows how many there would be. With this number, one gets to the
/// loft just when another has passed the needles that we watch.
const FAULTY: i64 = 74;
/// In which section it happens: that of the last layer but one.
const FAULTY_IN: usize = CROWN + 1;
/// Where a pair stands upright: on which tile, and where on that, in the row at the window.
const TILE: usize = 7;
const ATOM: usize = 40;
/// How far above the middles of the atoms their tips are.
const TOUCH: f32 = 0.15;
/// Where the needles are: behind the last drum that a section may have, and before the room with the gas for the next.
const READER: f32 = FIRST + GAP * ((STEPS + SIDES) as f32 - 0.5);
/// How far a needle jumps, nm: a pair that stands upright sticks out by so much.
const JUMP: f32 = 0.131;
/// While the belt moves on by so much, a needle jumps, and then the flag goes up.
const JUMPS: f32 = 0.45;
const FLAG: f32 = 3.6;

/// How much the belt sinks below the loft, to make room.
pub(super) const DIP: f32 = 0.42;
/// How high blocks are lifted above it.
const UP: f32 = LAYERS as f32 * LAYER + RIM + 0.16;
/// Where the middle of a block is when the clamps lift it, and where that of a spare is when it stands on the belt.
pub(super) const LIFTED: f32 = -164.0;
pub(super) const LOWERED: f32 = -84.0;
/// The belt moves on by so much while a block is lifted or lowered, and by so much more while it is stopped or set going.
const LIFTING: f32 = 16.0;
const STOPPING: f32 = 8.0;

/// Where that pair belongs on its tile.
fn fault() -> Vec3 {
    Hand::on(layers_below(FAULTY_IN)).turn(place(1, ATOM))
}

/// Where a lifted block is when it would be at `x` on the belt, and how high above that.
fn lifted(x: f32) -> (f32, f32) {
    let on = x - LIFTED;
    let braking = (on - LIFTING).clamp(0.0, STOPPING);
    let along = on.min(LIFTING) + braking - 0.5 * braking * braking / STOPPING;
    (LIFTED + along, UP * smoother(linstep(0.0, LIFTING, on)))
}

/// The same for the spare that takes its place: what happens to it is the same in reverse.
fn lowered(x: f32) -> (f32, f32) {
    let (along, up) = lifted(LIFTED + LOWERED - x);
    (LIFTED + LOWERED - along, up)
}

/// How far the flag of a block is up: a quarter of a turn, 0–1. The block's middle is at `x`.
fn flagged(x: f32) -> f32 {
    // The clamps push it down again.
    let is_up = 1.0 - ramp(LIFTED + 0.5 * LIFTING, LIFTED + LIFTING + STOPPING, x);
    ramp(JUMPS, JUMPS + FLAG, fault_at(x) - needle().x) * is_up
}

/// Where the fault is on a block whose middle is at `x`.
pub(super) fn fault_at(x: f32) -> f32 {
    x + corner(TILE) + fault().x
}

/// How far from the middle of the belt it is.
fn fault_across() -> f32 {
    fault().z + (ROWS - 1) as f32 * ROW - HALF.y
}

/// Where the needle is that feels the fault, and the loft.
pub(super) fn needle() -> Vec3 {
    let off = |needle: &Vec2| (needle.y - fault_across()).abs();
    let place = needles().min_by(|a, b| off(a).total_cmp(&off(b))).expect("there are needles");
    Vec3::new(READER + place.x - SECTION * FAULTY_IN as f32, SURFACE + LAYER, fault_across())
}
/// See [`needle`].
pub(super) fn loft() -> Vec3 {
    Vec3::new(0.5 * (LIFTED + LOWERED), 0.5 * LAYERS as f32 * LAYER + FLOOR + 0.5 * UP, HALF.y)
}

/// The next block, when the belt has moved so many pitches, that a fault on it would be felt of, and when that will be.
pub(super) fn reading(pitches: f64) -> (i64, f64) {
    next_at(needle().x - fault_at(0.0), pitches)
}

/// When a block with this number would begin to be lifted.
pub(super) fn lifting(block: i64) -> f64 {
    when_at(LIFTED, block)
}

/// The faulty block before this one.
pub(super) fn before(block: i64) -> i64 {
    block - FAULTY
}

/// Pitches that the belt has moved when the middle of a block is at `x`.
fn when_at(x: f32, block: i64) -> f64 {
    (line::phase_at(f64::from(x / BAY)) + block as f64) * TIPS_PER_BLOCK as f64
}

/// The next block whose middle gets to `x`, and when.
fn next_at(x: f32, pitches: f64) -> (i64, f64) {
    let block = ((pitches - when_at(x, 0)) / TIPS_PER_BLOCK as f64).ceil() as i64;
    (block, when_at(x, block))
}

impl<'w> Painter<'w> {
    /// Whether something is wrong with the block that has this number in a mill.
    pub(super) fn is_faulty(&self, mill: &Mill, block: i64) -> bool {
        (block - self.first_faulty(mill)).rem_euclid(FAULTY) == 0
    }

    /// The one that we watch, if we do. Mills next to each other do not all go wrong at the same time.
    fn first_faulty(&self, mill: &Mill) -> i64 {
        self.worn.unwrap_or(0) + 31 * (mill.row.hatch as i64 - super::super::HERO as i64)
    }

    /// The needles of a section.
    pub(super) fn reader(&mut self, mill: &Mill) {
        let at = Vec3::new(READER, SURFACE + LAYER + TOUCH, 0.0);
        let sharp = self.sharpness(mill, at.with_z(HALF.y));
        if sharp < ROUGH_BELOW[1] || !self.sees_around(mill, at, Vec3::new(8.0, 5.0, HALF.y + 2.0)) {
            return;
        }
        let (slab, needle) = (self.kits.mill.slab, self.kits.mill.needle);
        // What holds them stands on the back wall. At the front, it is cut away.
        let foot = at + Vec3::Y * NEEDLE;
        let [back, front] = [Vec3::new(3.4, 0.05, 0.5 * DEPTH * BAY - 0.8), Vec3::new(3.4, 0.55, HALF.y + 0.3)];
        let bar = span(foot - back, foot + front);
        self.solid(mill, slab, Some(Paint::Slate), 60_000, bar);
        // Which of the needles jumps.
        let faults: Vec<f32> =
            self.on_belt.iter().filter_map(|block| block.fault()).map(|x| x - mill.origin).collect();
        for (number, place) in needles().enumerate() {
            let place = Vec3::new(READER + place.x, at.y, place.y);
            let jumps =
                faults.iter().filter(|_| mill.section == FAULTY_IN && (place.z - fault_across()).abs() < 0.07);
            let jump: f32 = jumps.map(|x| 1.0 - linstep(0.0, JUMPS, (x - place.x).abs())).fold(0.0, f32::max);
            // They ride over the rows, up and down by less than the width of an atom.
            let rows =
                TAU * (mill.beats * 6.0 - f64::from(place.x) / f64::from(PITCH / 6.0)).rem_euclid(1.0) as f32;
            let ride = 0.012 * rows.cos() + JUMP * jump;
            let pose = Affine3A::from_translation(place + Vec3::Y * ride);
            let paint = if jump > 0.0 { Paint::Lamp } else { Paint::Mustard };
            self.solid(mill, needle, Some(paint), 60_001 + number as u32, pose);
        }
    }

    /// A pair that stands upright on a block, and the flag beside it.
    pub(super) fn faults(&mut self, mill: &Mill) {
        let blocks = std::mem::take(&mut self.on_belt);
        for block in &blocks {
            let Some(x) = block.fault() else { continue };
            if !mill.is_front || self.sharpness(mill, Vec3::new(x, SURFACE, HALF.y)) < ROUGH_BELOW[1] {
                continue;
            }
            // It has just been laid, and the next layer has not come yet.
            let since = x - needle().x;
            if (-GAP * (SIDES as f32 + 1.0)..0.6 * STATION).contains(&since)
                && self.sharpness(mill, Vec3::new(x, SURFACE, HALF.y)) > ATOMS_FROM
            {
                let top = Vec3::new(x - block.x, block.top(mill.layers + CROWN - FAULTY_IN), fault_across());
                let pose = block.pose * Affine3A::from_translation(top);
                self.group_like(mill, self.kits.mill.upright, [(block.number + 3, pose)], SOLID, |pair| {
                    pair.paint(Paint::Coral)
                });
            }
            // It is as long as it has to be for a finished block, and lies along it until it goes up: just so far that its tip
            // can be seen over the edge.
            const LONG: f32 = 14.0;
            const SEEN: f32 = 0.45;
            let hinge = Vec3::new(-12.0, 0.4, HALF.y + 0.55);
            let high = block.top(mill.layers + CROWN - FAULTY_IN) + SEEN - hinge.y;
            let turn = (high / LONG).clamp(0.0, 1.0).asin() * flagged(block.x);
            let flag =
                block.pose * turned(turn, hinge) * span(Vec3::new(0.0, -0.35, -0.2), Vec3::new(LONG, 0.35, 0.2));
            let paint = if turn > 0.0 { Paint::Coral } else { Paint::Slate };
            self.solid(mill, self.kits.mill.slab, Some(paint), 90_000 + block.number, flag);
        }
        self.on_belt = blocks;
    }

    /// The loft: clamps, what they hold, and what they move. `made`: how many blocks have been handed on.
    pub(super) fn loft(&mut self, mill: &Mill, made: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let [low, high] = self.in_sight(mill.row);
        if high < LIFTED - 2.0 * HALF.x || low > LOWERED + 2.0 * HALF.x {
            return;
        }
        // The faulty block that is nearest to it, and where that is, or would be.
        let near = (made - line::phase_at(f64::from(0.5 * (LIFTED + LOWERED) / BAY))).round() as i64;
        let first = self.first_faulty(mill);
        let block = first + FAULTY * (near - first + FAULTY / 2).div_euclid(FAULTY);
        let x = mill.along(block);
        let Work::Cube { half, paint, .. } = work(block) else { return };
        let level = level(mill.layers, LIFTED).0;
        // The clamps for scrap come empty, and stay with what they have lifted. Those for spares are left empty.
        let scrap = if x < LIFTED { (LIFTED, 0.0) } else { lifted(x) };
        let spare = if x > LOWERED { (LOWERED, 0.0) } else { lowered(x) };
        for (n, (at, up), is_full) in [(0, scrap, x >= LIFTED), (1, spare, x < LOWERED)] {
            if is_full {
                let thick = tall(half);
                let solid = span(Vec3::new(-HALF.x, 0.0, -HALF.y), Vec3::new(HALF.x, thick, HALF.y));
                let pose = Affine3A::from_translation(Vec3::new(at, level + up, 0.0));
                let look = |solid: Instance| solid.paint(paint).surface(LAYERS, false);
                self.solid_like(mill, self.kits.mill.slab, 95_000 + n, pose * solid, look);
            }
            self.clamps(mill, 95_010 + 10 * n, Vec3::new(at, level + up + 0.5 * tall(half), 0.0));
        }
    }

    /// A pair of clamps, in front of a block and behind it, on posts that move along with it.
    fn clamps(&mut self, mill: &Mill, number: u32, at: Vec3) {
        let slab = self.kits.mill.slab;
        let [low, high] = [FLOOR - 0.9, TALL - 0.1];
        for (n, side) in [(0, 1.0), (1, -1.0)] {
            let pad = at + Vec3::Z * side * (HALF.y + 0.45);
            let half = Vec3::new(4.0, 1.5, 0.35);
            self.solid(mill, slab, Some(Paint::Mustard), number + n, span(pad - half, pad + half));
            let (z, half) = (side * (HALF.y + 1.35), Vec2::new(0.7, 0.5));
            let post = span(Vec3::new(at.x - half.x, low, z - half.y), Vec3::new(at.x + half.x, high, z + half.y));
            self.solid(mill, slab, Some(Paint::Slate), number + 2 + n, post);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How the lifted block, the spare and those on the belt stand, when the faulty one would be at `x`.
    fn moving(x: f32) -> Vec<(f32, f32)> {
        let mut all: Vec<(f32, f32)> =
            [-3, -2, -1, 1, 2, 3].map(|n| (x + n as f32 * TIPS_PER_BLOCK as f32 * PITCH, 0.0)).into();
        all.push(if x < LIFTED { (x, 0.0) } else { lifted(x) });
        all.push(if x > LOWERED { (x, 0.0) } else { lowered(x) });
        all
    }

    #[test]
    fn no_block_runs_into_another_on_its_way_to_the_loft() {
        let tall = LAYERS as f32 * LAYER + RIM;
        for step in 0..=1500 {
            let blocks = moving(-250.0 + 0.2 * step as f32);
            for (n, a) in blocks.iter().enumerate() {
                for b in &blocks[n + 1..] {
                    let apart = Vec2::new((a.0 - b.0).abs() - 2.0 * HALF.x, (a.1 - b.1).abs() - tall);
                    assert!(apart.max_element() > 0.1, "{a:?} and {b:?}");
                }
            }
        }
    }

    #[test]
    fn the_loft_is_below_the_ceiling_and_between_the_beams() {
        let level = FLOOR - DIP;
        assert!(level + UP + LAYERS as f32 * LAYER + RIM < TALL);
        // Only where there is no beam between two bays does a block get as high as that.
        let beam = (0.5 * HEIGHT - apm_geom::machines::BEAM) * BAY;
        for step in 0..=1500 {
            for (x, up) in moving(-250.0 + 0.2 * step as f32) {
                if level + up + LAYERS as f32 * LAYER + RIM > beam {
                    let bay = |x: f32| (x / BAY).round();
                    assert_eq!(bay(x - HALF.x - 0.2), bay(x + HALF.x + 0.2), "{x}");
                }
            }
        }
    }

    #[test]
    fn blocks_change_places_with_the_belt_smoothly() {
        for (x, moves) in [(LIFTED, lifted as fn(f32) -> (f32, f32)), (LOWERED, lowered)] {
            let (at, up) = moves(x);
            assert!((at - x).abs() < 1e-3 && up.abs() < 1e-3);
        }
        assert!(lifted(f32::MAX).1 == UP && lowered(f32::MIN).1 == UP);
    }

    #[test]
    fn the_next_block_is_found() {
        for pitches in [1e6, 123_456.7] {
            let (block, when) = reading(pitches);
            assert!((0.0..=TIPS_PER_BLOCK as f64).contains(&(when - pitches)));
            assert!((when_at(needle().x - fault_at(0.0), block) - when).abs() < 1e-6);
            // Soon after one has been felt, another is lifted.
            assert!((4.0..16.0).contains(&(lifting(before(block)) - when)), "{}", lifting(before(block)) - when);
        }
    }

    #[test]
    fn every_atom_of_a_layer_passes_below_a_needle() {
        for (row, atom) in (0..ROWS).flat_map(|row| (0..2 * STEPS).map(move |atom| (row, atom))) {
            let across = place(1, atom).z + row as f32 * ROW - HALF.y;
            let off = needles().map(|needle| (needle.y - across).abs()).fold(f32::MAX, f32::min);
            assert!(off < 0.02, "atom {atom} of row {row} is {off} beside the nearest");
        }
    }

    /// The fault is on the block, and the flag is up before the block leaves the section.
    #[test]
    fn a_flag_goes_up_where_the_needles_are() {
        assert!(TILE < super::super::blocks::TILES && flagged(needle().x - fault_at(0.0)) == 0.0);
        assert!(flagged(needle().x - fault_at(0.0) + JUMPS + FLAG) > 0.999);
    }
}
