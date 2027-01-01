//! What becomes of blocks in which something went wrong.
//!
//! Behind the last drum of every section stands a row of needles, one for every file of atoms along the belt. They run
//! over the layer that has just been laid, for the next one would hide what is wrong with it. Where a pair stands
//! upright, its needle jumps, and that puts up a flag beside the block. The flag is all that the mill needs to remember.
//!
//! Between the last drum and the table there are three gates, one behind the other. Each has a loft above the belt, four bays
//! long. Blocks whose flag is up are lifted into it by a pair of clamps, and a spare that has been waiting there comes down into the empty place, so that the presses never
//! miss a beat. In the order in which the belt passes below, the bays are
//!
//! 1. where scrap leaves, through a hatch in the back wall,
//! 2. where it is lifted,
//! 3. where the next spare waits, and comes down,
//! 4. where spares come in, through a hatch of their own.
//!
//! It takes a while until the next spare hangs ready. If another block fails before that, it goes on to the next gate. With one gate
//! alone, hundreds of mills that wait for each other would run at half their pace: see `apm_core::twin::works`.
//!
//! Mills stand one behind the other. What leaves one of them passes through the lofts of those behind it, on its way to the
//! ovens, and spares come through them from mills that make nothing else. So nothing ever rests in the first bay or the last.
//! Each is a lane that goes one way: scrap and spares cannot be mixed up, and scrap always has somewhere to go.

use std::ops::RangeInclusive;

use apm_geom::mill::{NEEDLE, ROW, ROWS, needles};

use super::{
    super::RATIO,
    blocks::{HALF, corner, level},
    rooms::{Hatch, Shell},
    *,
};
use crate::{
    ease::{linstep, smoother},
    layer::place,
};

/// Repeat the pair of failures on the schedule used by the twin’s gate test.
const FAULTY: i64 = apm_core::twin::works::FAULTY as i64;
/// So many blocks after it, another one has the same fault, too soon for the gate that takes the first.
const SECOND: i64 = apm_core::twin::works::SECOND as i64;
/// In which section it happens: that of the last layer but one.
const FAULTY_IN: usize = 1;
/// Where a pair stands upright: on which tile, and where on that, in the row at the window.
const TILE: usize = 7;
const ATOM: usize = 40;
/// How far above the middles of the atoms the last atoms of their tips are.
const TOUCH: f32 = 0.32;
/// Where the needles are: behind the last drum that a section may have, and before the room with the gas for the next.
const READER: f32 = FIRST + GAP * (STEPS as f32 - 0.5);
/// How far a needle jumps, nm: a pair that stands upright sticks out by so much.
const JUMP: f32 = 0.131;
/// While the belt moves on by so much, a needle jumps, and then the flag goes up.
const JUMPS: f32 = 0.45;
const FLAG: f32 = 3.6;

/// How much the belt sinks below the loft, to make room.
pub(super) const DIP: f32 = 0.42;
/// How high blocks are lifted above it.
const UP: f32 = LAYERS as f32 * LAYER + RIM + 0.16;
/// How high it is there: up to the floor of the next storey.
const ROOF: f32 = 0.5 * HEIGHT * BAY;
/// The bays of the last loft, counted from the hatch where the mill hands on its blocks.
const LOFT: RangeInclusive<i32> = 2..=5;
/// The gate that takes the second one.
const SECOND_GATE: Gate = Gate(Gate::FIRST.0 - 1);
/// Bays from one loft to the next.
const LONG: i32 = *LOFT.end() - *LOFT.start() + 1;

/// One of the gates, counted from the last one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Gate(i32);

impl Gate {
    /// The one to which blocks come first.
    pub const FIRST: Self = Self(apm_core::twin::works::GATES as i32 - 1);
    /// All of them, in the order in which blocks pass them.
    fn all() -> impl Iterator<Item = Self> {
        (0..=Self::FIRST.0).rev().map(Self)
    }
    /// Where it is on the belt. All other places here are those at the last one, and have to be moved by so much.
    pub const fn at(self) -> f32 {
        -BAY * (LONG * self.0) as f32
    }
    /// Whether it has lifted a block with a fault that would be at `x` on the belt, and not yet put a spare there.
    pub fn has_taken(self, x: f32) -> bool {
        (LIFTED..LOWERED).contains(&(x - self.at()))
    }
}

/// Where the lanes for scrap and for spares are: in the middles of the outer ones.
const LEAVES: f32 = -BAY * *LOFT.end() as f32;
const ENTERS: f32 = -BAY * *LOFT.start() as f32;
/// Where the middle of a block is when the clamps lift it, and where that of a spare is when it stands on the belt.
pub(super) const LIFTED: f32 = LEAVES + BAY - 15.3;
pub(super) const LOWERED: f32 = ENTERS - BAY + 15.1;
/// Where the middle of a block is when all of it has passed below the lane for spares.
pub(super) const PASSED: f32 = ENTERS + 2.0 * HALF.x + 1.0;
/// The belt moves on by so much while a block is lifted or lowered, and by so much more while it is stopped or set going.
const LIFTING: f32 = 16.0;
const STOPPING: f32 = 8.0;
/// How far a lifted block is from where it was lifted when it hangs still.
const STILL: f32 = LIFTING + 0.5 * STOPPING;
/// The belt moves on by so much while clamps go from there to their lane, while they go along that, and while they let go of
/// what they carry, or take hold of it.
const ASIDE: f32 = 42.0;
const ALONG: f32 = 130.0;
const HOLDING: f32 = 5.0;
const TRIP: f32 = ASIDE + ALONG;
/// From when a block begins to be lifted, the belt moves on by so much until it is in the hatch, and until the next spare hangs
/// ready.
pub(super) const IN_HATCH: f32 = LIFTING + STOPPING + ASIDE + 0.4 * ALONG;
pub(super) const READY: f32 = LOWERED - LIFTED + LIFTING + 2.0 * TRIP + HOLDING;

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

/// Clamps, or what they hold: where the middle of the block is or would be, how high that is above the belt, and how far it is
/// in front of the middle of the belt.
#[derive(Clone, Copy, Debug)]
struct Clamps {
    at: Vec3,
    is_full: bool,
}

/// Where clamps are that have gone so much of the `way` from where they hang still to the `far` end of a lane.
fn on_way([still, lane]: [f32; 2], way: f32, far: f32) -> Vec3 {
    let aside = smoother(linstep(0.0, ASIDE, way));
    Vec3::new(still + (lane - still) * aside, UP, -far * smoother(linstep(ASIDE, TRIP, way)))
}

/// The clamps for scrap, when a block with a fault would be at `x` on the belt. They take it `far` away.
fn scrap(x: f32, far: f32) -> Clamps {
    if x < LIFTED {
        return Clamps { at: Vec3::X * LIFTED, is_full: false };
    }
    let way = x - LIFTED - LIFTING - STOPPING;
    if way < 0.0 {
        let (along, up) = lifted(x);
        return Clamps { at: Vec3::new(along, up, 0.0), is_full: true };
    }
    let (still, home) = (LIFTED + STILL, 2.0 * TRIP + HOLDING - way);
    let at = on_way([still, LEAVES], way.min(home.max(0.0)), far);
    // Back again, they come down beside the belt for the next.
    let down = smoother(linstep(0.0, 2.0 * LIFTING, -home));
    Clamps { at: at - Vec3::new(STILL, UP, 0.0) * down, is_full: way < TRIP }
}

/// The clamps for spares, at the same moment. As soon as they have set one down, they fetch the next from `far` away.
fn spare(x: f32, far: f32) -> Clamps {
    if x < LOWERED {
        let (along, up) = lowered(x);
        return Clamps { at: Vec3::new(along, up, 0.0), is_full: true };
    }
    let up = UP * smoother(linstep(0.0, LIFTING, x - LOWERED));
    let way = (x - LOWERED - LIFTING).max(0.0);
    let home = (2.0 * TRIP + HOLDING - way).max(0.0);
    let is_full = way > TRIP + HOLDING;
    let still = if is_full { LOWERED - STILL } else { LOWERED };
    Clamps { at: on_way([still, ENTERS], way.min(home), far).with_y(up), is_full }
}

/// The pads of a pair of clamps in front of a block and behind it, whose middle is at `at`, and the posts that carry them: low
/// and high corners. They hang from the ceiling, so that they can pass above the belt. The pads have the colour of their hatch.
fn clamps(at: Vec3, paint: Paint) -> [(Paint, [Vec3; 2]); 4] {
    const PAD: Vec3 = Vec3::new(4.0, 1.5, 0.35);
    const POST: Vec3 = Vec3::new(0.7, 0.0, 0.5);
    let pad = |side: f32| {
        let middle = at + Vec3::Z * side * (HALF.y + 0.1 + PAD.z);
        (paint, [middle - PAD, middle + PAD])
    };
    let post = |side: f32| {
        let middle = at + Vec3::Z * side * (HALF.y + 0.15 + 2.0 * PAD.z + POST.z);
        (Paint::Slate, [(middle - POST).with_y(at.y - PAD.y), (middle + POST).with_y(ROOF)])
    };
    [pad(1.0), pad(-1.0), post(1.0), post(-1.0)]
}

/// How many mills stand behind this one.
fn behind(row: &Row) -> usize {
    row.hatch % RATIO
}

/// From a mill to where nobody can see any more what its clamps carry: behind the back wall of the last one.
fn far(row: &Row) -> f32 {
    (behind(row) as f32 + 0.5) * DEPTH * BAY + HALF.y + 3.0
}

/// What a room looks like that belongs to the loft. No beams run where blocks are carried through.
pub(super) fn room(depth: i32, row: &Row) -> Option<Shell> {
    let hatch =
        |paint| Hatch { half: HALF.x + 1.2, sill: FLOOR - DIP + UP - 0.9, paint, is_dark: behind(row) == 0 };
    let gate = (depth - LOFT.start()).div_euclid(LONG);
    if !(0..=Gate::FIRST.0).contains(&gate) {
        return None;
    }
    let depth = depth - LONG * gate;
    let hatch = match depth {
        _ if depth == *LOFT.end() => Some(hatch(Paint::Coral)),
        _ if depth == *LOFT.start() => Some(hatch(Paint::Mustard)),
        _ => None,
    };
    // Between the outer bays and those next to them, there is no beam below the ceiling.
    let is_way = |left: i32| left == *LOFT.end() || left == LOFT.start() + 1;
    let across = [depth + 1, depth].map(|left| [true, !is_way(left)]);
    let front = hatch.is_none() || !row.bay.is_behind;
    // It has no ceiling of its own: lifted blocks need the room up to the floor of the next storey.
    Some(Shell { floor: true, ceiling: false, front, across, hatch })
}

/// How far the flag of a block is up: a quarter of a turn, 0–1. The block's middle is at `x`, and `gate` will take it.
fn flagged(x: f32, gate: Gate) -> f32 {
    // The clamps push it down again.
    let is_up = 1.0 - ramp(LIFTED + 0.5 * LIFTING, LIFTED + LIFTING + STOPPING, x - gate.at());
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

/// Where the needle is that feels the fault, and the first two lofts, each for one of the blocks that fail.
pub(super) fn needle() -> Vec3 {
    let off = |needle: &Vec2| (needle.y - fault_across()).abs();
    let place = needles().min_by(|a, b| off(a).total_cmp(&off(b))).expect("there are needles");
    Vec3::new(READER + place.x - SECTION * FAULTY_IN as f32, SURFACE + LAYER, fault_across())
}
/// See [`needle`].
pub(super) fn lofts() -> [Vec3; 2] {
    [Gate::FIRST, SECOND_GATE].map(loft)
}
fn loft(gate: Gate) -> Vec3 {
    Vec3::new(gate.at() + 0.5 * (LIFTED + LOWERED), 0.5 * LAYERS as f32 * LAYER + FLOOR + 0.5 * UP, HALF.y)
}

/// The next block, when the belt has moved so many pitches, that a fault on it would be felt of, and when that will be.
pub(super) fn reading(pitches: f64) -> (i64, f64) {
    next_at(needle().x - fault_at(0.0), pitches)
}

/// When a block with this number would begin to be lifted, and the one that fails soon after it.
pub(super) fn lifting(block: i64) -> [f64; 2] {
    [(Gate::FIRST, block), (SECOND_GATE, block + SECOND)].map(|(gate, block)| when_at(gate.at() + LIFTED, block))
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
    /// The gate that will take out the block that has this number in a mill, if something is wrong with it.
    pub(super) fn gate(&self, mill: &Mill, block: i64) -> Option<Gate> {
        match (block - self.first_faulty(mill)).rem_euclid(FAULTY) {
            0 => Some(Gate::FIRST),
            SECOND => Some(SECOND_GATE),
            _ => None,
        }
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
        let [back, front] = [Vec3::new(3.9, 0.05, 0.5 * DEPTH * BAY - 0.8), Vec3::new(3.9, 0.55, HALF.y + 0.3)];
        let bar = crystal(foot - back, foot + front);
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
            self.part_in(mill, needle, Some(paint), 60_001 + number as u32, pose);
        }
    }

    /// A pair that stands upright on a block, and the flag beside it.
    pub(super) fn faults(&mut self, mill: &Mill) {
        let blocks = std::mem::take(&mut self.on_belt);
        for block in &blocks {
            let (Some(x), Some(gate)) = (block.fault(), block.gate) else { continue };
            if !mill.is_front || self.sharpness(mill, Vec3::new(x, SURFACE, HALF.y)) < ROUGH_BELOW[1] {
                continue;
            }
            // It has just been laid, and the next layer has not come yet.
            let since = x - needle().x;
            if (-GAP..0.6 * STATION).contains(&since)
                && self.sharpness(mill, Vec3::new(x, SURFACE, HALF.y)) > ATOMS_FROM
            {
                let top = Vec3::new(x - block.x, block.top(mill.layers - FAULTY_IN), fault_across());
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
            let high = block.top(mill.layers - FAULTY_IN) + SEEN - hinge.y;
            let turn = (high / LONG).clamp(0.0, 1.0).asin() * flagged(block.x, gate);
            let flag =
                block.pose * turned(turn, hinge) * span(Vec3::new(0.0, -0.35, -0.2), Vec3::new(LONG, 0.35, 0.2));
            let paint = if turn > 0.0 { Paint::Coral } else { Paint::Slate };
            self.solid(mill, self.kits.mill.slab, Some(paint), 90_000 + 3 * block.number, flag);
            // Its hinge is in a fork on the plates that carry the block.
            for (cheek, z) in [(1, -0.38), (2, 0.38)] {
                let [low, high] =
                    [-0.8, 0.9].map(|side| hinge + Vec3::new(side, side.max(-0.45), z + 0.13 * side.signum()));
                let fork = block.pose * crystal(low, high);
                self.solid(mill, self.kits.mill.slab, Some(Paint::Slate), 90_000 + 3 * block.number + cheek, fork);
            }
        }
        self.on_belt = blocks;
    }

    /// The lofts: clamps, what they hold, and what they move. `made`: how many blocks have been handed on.
    pub(super) fn lofts(&mut self, mill: &Mill, made: f64, work: &dyn Fn(i64) -> Work<'w>) {
        for gate in Gate::all() {
            self.loft(mill, gate, made, work);
        }
    }

    fn loft(&mut self, mill: &Mill, gate: Gate, made: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let [low, high] = self.in_sight(mill.row).map(|end| end - gate.at());
        if high < LEAVES - 2.0 * HALF.x || low > ENTERS + 2.0 * HALF.x {
            return;
        }
        // The faulty block for it that is nearest, and where that is, or would be. The last gate has nothing to do.
        let near = (made - line::phase_at(f64::from(loft(gate).x / BAY))).round() as i64;
        let first = self.first_faulty(mill) + if gate == SECOND_GATE { SECOND } else { 0 };
        let block = first + FAULTY * (near - first + FAULTY / 2).div_euclid(FAULTY);
        let has_work = gate == Gate::FIRST || gate == SECOND_GATE;
        let x = if has_work { mill.along(block) - gate.at() } else { LEAVES };
        let Work::Cube { half, paint, .. } = work(block) else { return };
        let (floor, tall, far) = (level(mill.layers, gate.at() + LIFTED).0, tall(half), far(mill.row));
        for (n, pads, Clamps { at, is_full }) in
            [(0, Paint::Coral, scrap(x, far)), (1, Paint::Mustard, spare(x, far))]
        {
            let at = at + Vec3::new(gate.at(), floor, 0.0);
            // Behind the last wall, nobody sees it any more.
            if at.z <= -far {
                continue;
            }
            if is_full {
                let solid = span(Vec3::new(-HALF.x, 0.0, -HALF.y), Vec3::new(HALF.x, tall, HALF.y));
                let look = |solid: Instance| solid.paint(paint).surface(mill.layers, 0, false);
                let pose = Affine3A::from_translation(at) * solid;
                self.solid_like(mill, self.kits.mill.slab, 95_000 + 100 * gate.0 as u32 + n, pose, look);
            }
            self.clamps(mill, 95_010 + 100 * gate.0 as u32 + 10 * n, at + Vec3::Y * 0.5 * tall, pads);
        }
    }

    /// A pair of clamps around a block whose middle is at `at`.
    fn clamps(&mut self, mill: &Mill, number: u32, at: Vec3, pads: Paint) {
        for (n, (paint, [low, high])) in (0..).zip(clamps(at, pads)) {
            self.solid(mill, self.kits.mill.slab, Some(paint), number + n, span(low, high));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factory::HERO;

    /// From one block to the next along the belt.
    const APART: f32 = TIPS_PER_BLOCK as f32 * PITCH;
    /// From a mill to the one behind it.
    const DEEP: f32 = DEPTH * BAY;
    /// Where the clamps of a mill with two others behind it take their scrap.
    const FAR: f32 = 2.5 * DEEP + 10.0;

    /// Where the middles of blocks are when the faulty one would be at `x`: on the belt, in the clamps for scrap, and in those for
    /// spares.
    fn moving(x: f32) -> Vec<Vec3> {
        let on_belt = (-6..=6).filter(|n| *n != 0 || !(LIFTED..LOWERED).contains(&x));
        let mut all: Vec<Vec3> = on_belt.map(|n| Vec3::X * (x + n as f32 * APART)).collect();
        all.extend([scrap(x, FAR), spare(x, FAR)].iter().filter(|clamps| clamps.is_full).map(|clamps| clamps.at));
        // At the moment when it changes hands, it is in the same place twice.
        all.dedup_by(|a, b| a.distance(*b) < 1e-3);
        all
    }

    /// All moments from one fault to the next.
    fn round() -> impl Iterator<Item = f32> {
        let half = 0.5 * FAULTY as f32 * APART;
        (0..=(20.0 * half) as usize).map(move |step| 0.5 * (LIFTED + LOWERED) - half + 0.1 * step as f32)
    }

    #[test]
    fn the_tallest_pieces_need_staggered_gates() {
        let piece = apm_core::mill::MAX_LAYERS as f32 * LAYER + RIM;
        assert!(FLOOR - DIP + 2.0 * piece > ROOF);
        let free = 6.0 * ROOF - 4.0 * (piece + FLOOR + ROOF + 0.16);
        assert!(free > 4.0 * 0.3);
        assert!((free - apm_core::mill::GALLERY_CLEARANCE as f32 * 1e9).abs() < 0.01);
    }

    #[test]
    fn no_block_runs_into_another_on_its_way_through_the_loft() {
        let size = Vec3::new(2.0 * HALF.x, LAYERS as f32 * LAYER + RIM, 2.0 * HALF.y);
        for x in round() {
            let blocks = moving(x);
            for (n, a) in blocks.iter().enumerate() {
                for b in &blocks[n + 1..] {
                    assert!(((a - b).abs() - size).max_element() > 0.1, "{a} and {b} at {x}");
                }
            }
        }
    }

    /// The pads and posts of the clamps are in front of blocks and behind them. Seen from above, they are a cross.
    #[test]
    fn clamps_run_into_nothing() {
        let across = HALF.y + 1.9;
        for x in round() {
            let [a, b] = [scrap(x, FAR), spare(x, FAR)];
            let apart = (a.at - b.at).abs() - Vec3::new(2.0 * HALF.x, f32::MAX, 2.0 * across);
            assert!(apart.x.max(apart.z) > 0.5, "{a:?} and {b:?} at {x}");
            for Clamps { at, .. } in [a, b] {
                // Above the belt, or beside a block that stands on it.
                assert!(at.y > UP - 0.01 || at.z == 0.0, "{at} at {x}");
                // Only the bays of the lanes have a way through the wall.
                let lane = [LEAVES, ENTERS].into_iter().any(|lane| (at.x - lane).abs() < 0.01);
                assert!(at.z.abs() < 0.01 || lane, "{at} at {x}");
            }
        }
    }

    /// Wherever they go, pads and posts stay beside the block, and with each other.
    #[test]
    fn a_block_is_held_from_both_sides_all_the_way() {
        let (tall, level) = (LAYERS as f32 * LAYER + RIM, FLOOR - DIP);
        for x in round() {
            for Clamps { at, .. } in [scrap(x, FAR), spare(x, FAR)] {
                let middle = at + Vec3::Y * (level + 0.5 * tall);
                let parts = clamps(middle, Paint::Coral).map(|(_, corners)| corners.map(|corner| corner.z - at.z));
                for [low, high] in parts {
                    assert!(low > HALF.y || high < -HALF.y, "in the block at {at}");
                }
                for (pad, post) in [(parts[0], parts[2]), (parts[1], parts[3])] {
                    let apart = (post[0] - pad[1]).max(pad[0] - post[1]);
                    assert!((0.0..0.1).contains(&apart), "a pad and its post are {apart} apart at {at}");
                }
            }
        }
    }

    #[test]
    fn clamps_move_without_a_jump_and_begin_again_where_they_end() {
        for of in [scrap, spare] {
            let ways: Vec<Vec3> = round().map(|x| of(x, FAR).at).collect();
            // No more than two and a half times as fast as the belt.
            assert!(ways.windows(2).all(|pair| pair[0].distance(pair[1]) < 0.25));
            assert!(ways[0].distance(ways[ways.len() - 1]) < 1e-3);
        }
    }

    #[test]
    fn a_spare_waits_whenever_a_block_is_lifted_and_the_clamps_are_empty() {
        for x in round().take_while(|x| *x < LIFTED) {
            assert!(spare(x, FAR).is_full && !scrap(x, FAR).is_full, "{x}");
        }
        // They are ready again after some twelve blocks: much earlier than they have to be.
        assert!(READY < 15.0 * APART && spare(LIFTED + READY, FAR).at.x == LOWERED - STILL);
        // And by then the scrap is in the hatch, which is as deep as half a block.
        let hatch = 0.5 * DEEP;
        assert!((scrap(LIFTED + IN_HATCH, FAR).at.z + hatch).abs() < 2.0 * HALF.y);
    }

    /// Three mills stand one behind the other, and have their faults at different times. What one of them sends away or fetches
    /// passes through the lofts behind it.
    #[test]
    fn mills_behind_each_other_never_use_a_lane_at_the_same_time() {
        let turn = |hatch: i64| (31 * (hatch - HERO as i64)).rem_euclid(FAULTY) as f32 * APART;
        let period = FAULTY as f32 * APART;
        for row in 0..RATIO as i64 {
            for x in round() {
                let at = |of: fn(f32, f32) -> Clamps, column: i64| {
                    let start = 0.5 * (LIFTED + LOWERED - period);
                    let x = (x - turn(3 * row + column) - start).rem_euclid(period) + start;
                    let behind = column as f32;
                    of(x, (behind + 0.5) * DEEP + 10.0).at + Vec3::Z * behind * DEEP
                };
                for of in [scrap as fn(f32, f32) -> Clamps, spare] {
                    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                        let apart = (at(of, a) - at(of, b)).abs();
                        assert!(
                            apart.x > 2.0 * HALF.x || apart.z > 2.0 * HALF.y + 3.8,
                            "{a} and {b} at {x}: {apart}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_loft_is_below_the_ceiling_and_between_the_beams() {
        let (level, tall) = (FLOOR - DIP, LAYERS as f32 * LAYER + RIM);
        assert!(level + UP + tall + 0.3 < ROOF, "{} nm are left", ROOF - level - UP - tall);
        // Two blocks high only where no beam is, or where one hangs no lower than the ceiling.
        let beam = (0.5 * HEIGHT - apm_geom::machines::BEAM) * BAY;
        for x in round() {
            for at in moving(x) {
                let [left, right] = [-HALF.x - 0.2, HALF.x + 0.2].map(|end| ((at.x + end) / BAY).round() as i32);
                let row = |bay: i32| {
                    super::room(-bay, &front()).map_or([true; 2], |shell| shell.across.map(|end| end[1]))
                };
                let is_free = left == right || !(row(left)[1] || row(right)[0]);
                assert!(level + at.y + tall < beam || is_free, "{at}");
            }
        }
    }

    /// The mill at the window, in the middle.
    fn front() -> Row {
        let bay = Place {
            at: Vec3::ZERO,
            scale: 1.0,
            mirrored: false,
            stretch: 1.0,
            number: 0,
            is_behind: false,
            floor: 0,
        };
        Row { hatch: HERO, bay, near: 0.0, feeders: 100.0 }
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
            assert!(
                (4.0..16.0).contains(&(lifting(before(block))[0] - when)),
                "{}",
                lifting(before(block))[0] - when
            );
        }
    }

    /// The first gate has no spare for the second one, but the next gate has.
    #[test]
    fn the_second_of_two_blocks_that_fail_finds_a_spare_at_the_next_gate() {
        let later = SECOND as f32 * APART;
        assert!(later < READY && later > LOWERED - LIFTED, "{later}");
        let [first, second] = lifting(0);
        assert!(second > first && SECOND_GATE.at() > Gate::FIRST.at() + (LOWERED - LIFTED));
        assert!(Gate::all().count() == apm_core::twin::works::GATES && Gate::all().last() == Some(Gate(0)));
    }

    #[test]
    fn every_gate_has_a_hatch_for_scrap_and_one_for_spares() {
        let hatches = (0..40).filter_map(|depth| super::room(depth, &front())?.hatch).map(|hatch| hatch.paint);
        assert_eq!(hatches.collect::<Vec<_>>(), [Paint::Mustard, Paint::Coral].repeat(Gate::all().count()));
    }

    /// Or else they would vanish together with it when only they are in view.
    #[test]
    fn needles_stand_within_their_section() {
        let last = needles().map(|needle| READER + needle.x).fold(f32::MIN, f32::max);
        assert!(last + 1.0 < FIRST + SECTION, "{last}");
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
        assert!(TILE < super::super::blocks::TILES && flagged(needle().x - fault_at(0.0), Gate::FIRST) == 0.0);
        assert!(flagged(needle().x - fault_at(0.0) + JUMPS + FLAG, Gate::FIRST) > 0.999);
    }
}
