//! The gas that the mills are fed with, and the rotors that sort it.
//!
//! A duct runs above everything, with a roller for every drum that puts down atoms. It is fed by many more rotors than
//! there is room for in one picture. The last of them stand at its beginning: three walls with three rotors each. What
//! has passed all of them wanders about in a last room, and rises through an opening into the duct.
//!
//! Every molecule that can be seen has a place at every moment, from when it is far out of sight to when it is part of a
//! block. None begins or ends in view.

use std::{
    f32::consts::{PI, TAU},
    sync::LazyLock,
};

use apm_core::line;
use apm_geom::{
    Paint,
    machines::DEPTH,
    mill::{BAY, DUCT, LAYERS, PITCH, POCKET, POCKETS, ROTOR, ROTORS, ROW, ROWS, TALL, TIPS},
};
use glam::{Affine3A, Quat, Vec2, Vec3};

use super::{
    super::Painter, FIRST, HELD, INLET, MOLECULES_FROM, Mill, PAIR, PURE, ROLLERS, SETTLING, SPACING, START,
    blend, drift, noise, placer, span, tumble, turned,
};
use crate::ease::{ramp, smoother};

/// Walls with sorting rotors, from the raw gas to the pure.
const WALLS: usize = 3;
/// How thick they are, from their middle.
const THICK: f32 = 1.5;
/// Beats a molecule rides a sorting rotor, half a turn, and drifts to the next one.
const RIDE: f32 = POCKETS as f32 / 2.0;
const DRIFT: f32 = 6.0;
/// Beats from the first wall until it has passed all of them, from there to the duct, and how long before we begin to
/// draw it, far to the left.
const PASSING: f32 = WALLS as f32 * (RIDE + DRIFT);
const RISING: f32 = 7.0;
const BEFORE: f32 = 44.0;
/// Speed of the gas in the duct where it comes in, nanometres a beat. It slows down as molecules are taken out.
const FLOW: f32 = 30.0;
/// How far before the axis of its roller a molecule leaves the stream, nm.
const ASIDE: f32 = 4.5;
/// The wall between the last room and the belt.
const PARTITION: [f32; 2] = [START - 3.6, START - 2.8];
/// Half the depth of floors and walls.
const DEEP: f32 = 0.5 * DEPTH * BAY - 0.8;
/// The pair of drums that the rotors in the picture feed: the first.
const FED: usize = LAYERS - 1;

/// Which rotor behind each other feeds a row of tools, if any does.
fn file(row: i64) -> Option<usize> {
    (row % 2 == 0).then_some(row as usize / 2)
}

/// When the gas is at `x`, in beats from when it passes the first roller. As every roller takes the same share, the speed falls
/// evenly from drum to drum.
fn arrival(x: f32) -> f32 {
    let passed = ((x - FIRST) / PAIR).max(0.0);
    let whole = (passed as usize).min(LAYERS - 1);
    let onwards = (passed - whole as f32) * PAIR / speed(LAYERS - 1 - whole);
    (x - FIRST).min(0.0) / FLOW + PASSED[whole] + onwards
}

/// Beats for the gas to flow past so many pairs of drums.
static PASSED: LazyLock<[f32; LAYERS]> = LazyLock::new(|| {
    let mut beats = 0.0;
    std::array::from_fn(|passed| {
        if passed > 0 {
            beats += PAIR / speed(LAYERS - passed);
        }
        beats
    })
});

/// Speed of the gas just after the roller of a pair, which is fed last if it is number 0.
fn speed(pair: usize) -> f32 {
    FLOW * (pair as f32 + 0.5) / LAYERS as f32
}

/// Where the gas is `beats` after it passed the first roller: the inverse of [`arrival`].
fn reached(beats: f32) -> f32 {
    if beats <= 0.0 {
        return FIRST + beats * FLOW;
    }
    let whole = PASSED.partition_point(|time| *time <= beats) - 1;
    let pair = LAYERS - 1 - whole;
    placer(pair) + (beats - PASSED[whole]) * speed(pair)
}

impl Painter<'_> {
    /// The molecules on their way to the rollers: along the duct, into a pocket, and down to the drum.
    pub(super) fn supply(&mut self, mill: &Mill) {
        let [low, high] = self.in_view(mill.row);
        let sharp = self.sharpness(mill, Vec3::new(0.5 * (low + high), ROLLERS, 0.0));
        if !mill.is_front || sharp <= MOLECULES_FROM[0] {
            return;
        }
        let beats = mill.beats.rem_euclid(1e5) as f32;
        // They wander a little to either side of where the stream takes them.
        let (from, to) = (low - 2.0, high + 2.0);
        // Whichever roller they are for: those near the hatch get theirs past all the others.
        let pairs = (0..LAYERS).filter(|&pair| placer(pair) + PAIR > from);
        /// Room for a molecule and its wandering, nm.
        const REACH: f32 = 0.8;
        let radius = REACH * mill.row.bay.scale / BAY;
        let mut poses = Vec::new();
        for pair in pairs {
            let x = placer(pair);
            // Tools are at the top of their drum half a beat after others meet the block.
            let (met, since) = mill.meets(x - 0.5 * PITCH);
            for (n, row) in on_their_way(x, from, to).flat_map(|n| (0..ROWS as i64).map(move |row| (n, row))) {
                let (seed, since) = (seed(met + 1 + n, row, pair), since - 1.0 - n as f32);
                let ago = -since - HELD;
                if pair == FED && file(row).is_some() && ago > joining() {
                    continue; // Still on its way through the rotors.
                }
                if ago < SETTLING || self.eye.sees(mill.point(in_stream(x, ago, seed)), radius) {
                    poses.push((seed, bound(x, row as usize, since, seed, beats)));
                }
            }
        }
        self.molecules(mill, self.kits.mill.acetylene, sharp, poses);
    }

    /// A stretch of the floor of the duct.
    pub(super) fn floor(&mut self, mill: &Mill, from: f32, to: f32, number: u32) {
        let floor = span(Vec3::new(from, DUCT[0] - DUCT[1], -DEEP), Vec3::new(to, DUCT[0] + DUCT[1], DEEP));
        self.solid(mill, self.kits.mill.slab, Some(Paint::Ivory), number, floor);
    }

    /// The rooms with the sorting rotors, the gas in them, and the duct above.
    pub(super) fn sorting(&mut self, mill: &Mill) {
        let [low, high] = self.in_view(mill.row);
        if !mill.is_front || low > START + 4.0 || high < INLET {
            return;
        }
        let kit = self.kits.mill;
        let beats = mill.beats.rem_euclid(1e5) as f32;
        for wall in 0..WALLS {
            let x = wall_at(wall as f32);
            let number = 20_000 + 20 * wall as u32;
            self.solid(mill, kit.bulkhead, None, number, Affine3A::from_translation(Vec3::X * x));
            for (z, n) in ROTORS.into_iter().zip(1..) {
                let axis = Vec3::new(x, 0.0, z);
                let turn = -TAU * (mill.beats + in_step()).rem_euclid(POCKETS as f64) as f32 / POCKETS as f32;
                self.part_of_mill(mill, kit.rotor, number + n, turned(turn, axis));
                self.part_of_mill(mill, kit.axle, number + 10 + n, Affine3A::from_translation(axis));
            }
        }
        // The duct above, in pieces so that they fade one by one, up to the opening. Then what keeps the gas from the belt.
        let whole = PURE + THICK - INLET;
        let pieces = (whole / SPACING).ceil();
        for piece in 0..pieces as u32 {
            let at = |n: u32| INLET + whole * n as f32 / pieces;
            self.floor(mill, at(piece), at(piece + 1), 9100 + piece);
        }
        let partition =
            span(Vec3::new(PARTITION[0], -TALL, -DEEP), Vec3::new(PARTITION[1], DUCT[0] + DUCT[1], DEEP));
        self.solid(mill, kit.slab, Some(Paint::Ivory), 9150, partition);

        let sharp = self.sharpness(mill, Vec3::new(PURE, 0.0, 5.0));
        if sharp > MOLECULES_FROM[0] {
            self.crowd(mill, sharp, beats);
            self.sorted(mill, sharp, beats);
        }
    }

    /// Gas that is just wandering about.
    fn crowd(&mut self, mill: &Mill, sharp: f32, beats: f32) {
        /// Room for a molecule and its wandering, nm.
        const REACH: f32 = 0.9;
        let radius = REACH * mill.row.bay.scale / BAY;
        let mut crowd: [Vec<(u32, Affine3A)>; 4] = Default::default();
        for &Wanderer { seed, kind, home } in CROWD.iter() {
            if self.eye.sees(mill.point(home), radius) {
                let at = home + ROAMING * drift(seed, beats);
                crowd[kind].push((seed, Affine3A::from_rotation_translation(tumble(seed, beats), at)));
            }
        }
        let kit = self.kits.mill;
        for (kind, poses) in [kit.acetylene].into_iter().chain(kit.impurities).zip(crowd) {
            self.molecules(mill, kind, sharp, poses);
        }
    }

    /// The molecules on their way through the rotors to the first drums.
    fn sorted(&mut self, mill: &Mill, sharp: f32, beats: f32) {
        let (met, since) = mill.meets(FIRST - 0.5 * PITCH);
        let first = (joining() + HELD) as i64 - 1;
        let last = (joining() + HELD + RISING + PASSING + BEFORE) as i64 + 1;
        let poses = (first..=last)
            .flat_map(|n| (0..ROWS as i64).filter_map(move |row| Some((n, row, file(row)?))))
            .filter_map(|(n, row, file)| {
                let (seed, ago) = (seed(met + 1 + n, row, FED), 1.0 + n as f32 - since - HELD);
                (ago > joining()).then(|| (seed, through(ago, ROTORS[file], seed, beats)))
            })
            .collect();
        self.molecules(mill, self.kits.mill.acetylene, sharp, poses);
    }
}

/// Where the middle of a wall with rotors is.
fn wall_at(wall: f32) -> f32 {
    PURE - SPACING * (WALLS as f32 - 1.0 - wall)
}

/// How long before a pocket takes it a molecule for the first drums comes from the last room into the duct, beats.
fn joining() -> f32 {
    SETTLING + arrival(FIRST - ASIDE) - arrival(START)
}

/// By how many beats the rotors are ahead of the belt, so that a pocket is there for every molecule.
fn in_step() -> f64 {
    let met = f64::from((line::center(0.0) as f32 * BAY - FIRST + 0.5 * PITCH) / PITCH);
    // A molecule is at angle π in its pocket after a whole number of legs, and so is a pocket after whole beats.
    met + f64::from(HELD + joining() + RISING + PASSING)
}

/// A molecule that is just wandering about near its home.
struct Wanderer {
    seed: u32,
    /// 0 for acetylene, or one more than the number of the impurity.
    kind: usize,
    home: Vec3,
}

/// How far it wanders, nm.
const ROAMING: f32 = 0.35;

/// The gas in the rooms, scattered evenly, but so that no two of them touch. Impurities thin out by the same factor at
/// every wall. (Real cascades do far better per stage; at the true ratio you would never see one here.)
static CROWD: LazyLock<Vec<Wanderer>> = LazyLock::new(|| {
    /// One molecule at most is in each cell of this size.
    const CELL: Vec3 = Vec3::new(1.5, 1.55, 1.7);
    /// How many of them have one.
    const FILLED: f32 = 0.66;
    /// The least distance between two homes.
    const APART: f32 = 1.05;
    /// From walls.
    const MARGIN: f32 = 0.6;
    let walls: [f32; WALLS] = std::array::from_fn(|wall| wall_at(wall as f32));
    let lefts = [walls[0] - THICK - 48.0].into_iter().chain(walls.map(|x| x + THICK));
    let rights = walls.map(|x| x - THICK).into_iter().chain([PARTITION[0]]);
    let in_room = |(room, (left, right)): (usize, (f32, f32))| {
        // From the last one, it can go up.
        let top = if room == WALLS { 8.0 } else { DUCT[0] - DUCT[1] - MARGIN };
        let low = Vec3::new(left + MARGIN, MARGIN - TALL, MARGIN - DEEP);
        let size = Vec3::new(right - MARGIN, top, DEEP - MARGIN) - low;
        let cells = (size / CELL).floor().as_ivec3();
        let cell = size / cells.as_vec3();
        let share = 0.34 * 0.12f32.powi(room as i32);
        let mut homes: Vec<Option<Vec3>> = vec![None; (cells.x * cells.y * cells.z) as usize];
        let index = |at: glam::IVec3| (at.x + cells.x * (at.y + cells.y * at.z)) as usize;
        let mut found = Vec::new();
        for (z, y, x) in
            (0..cells.z).flat_map(|z| (0..cells.y).flat_map(move |y| (0..cells.x).map(move |x| (z, y, x))))
        {
            let at = glam::IVec3::new(x, y, z);
            let seed = 100_000 * (room as u32 + 1) + index(at) as u32;
            if noise(seed, 9) > FILLED {
                continue;
            }
            let is_free = |home: &Vec3| {
                let in_rotor = walls.iter().any(|wall| {
                    let is_near = |z: f32| (home.z - z).abs() < 1.6;
                    ROTORS.into_iter().any(is_near) && Vec2::new(home.x - wall, home.y).length() < ROTOR + 1.0
                });
                // Only those that have a place already are in the way.
                let near = |axis: i32| (axis - 1).max(0)..=axis + 1;
                let is_taken = near(z).filter(|&z| z < cells.z).any(|z| {
                    near(y).filter(|&y| y < cells.y).any(|y| {
                        near(x).filter(|&x| x < cells.x).any(|x| {
                            homes[index(glam::IVec3::new(x, y, z))]
                                .is_some_and(|other| other.distance(*home) < APART)
                        })
                    })
                });
                !in_rotor && !is_taken
            };
            let tries = (0..8).map(|n| {
                let within = Vec3::from_array(std::array::from_fn(|axis| noise(seed, 80 + 3 * n + axis as u32)));
                low + (at.as_vec3() + within) * cell
            });
            let Some(home) = tries.into_iter().find(is_free) else { continue };
            homes[index(at)] = Some(home);
            let kind = if noise(seed, 5) < share { 1 + seed as usize % 3 } else { 0 };
            found.push(Wanderer { seed, kind, home });
        }
        found
    };
    lefts.zip(rights).enumerate().flat_map(in_room).collect()
});

/// The seed of the molecule for a row of the drum of a pair, by the number of the tool that takes it.
pub(super) fn seed(tool: i64, row: i64, pair: usize) -> u32 {
    (tool * 101 + row * 7 + pair as i64 * 13).rem_euclid(1 << 20) as u32
}

/// Which molecules for the roller at `x` can be between two places along the duct: 0 is the next to be taken from its
/// pocket, and one follows each beat.
fn on_their_way(x: f32, from: f32, to: f32) -> std::ops::RangeInclusive<i64> {
    let left = |spot: f32| HELD + SETTLING + arrival(x - ASIDE) - arrival(spot.min(x - ASIDE));
    let first = if to > x - 0.5 * PAIR { 0 } else { left(to) as i64 - 1 };
    first..=left(from).ceil() as i64 + 1
}

/// About where a molecule is in the stream, `ago` beats before a pocket of the roller at `x` takes it: first in front of
/// the rollers or behind them, and between two of them anywhere.
fn in_stream(x: f32, ago: f32, seed: u32) -> Vec3 {
    let x = reached(arrival(x - ASIDE) - (ago - SETTLING).max(0.0) + (SETTLING - ago).max(0.0) * 0.4);
    let nearest = FIRST + PAIR * ((x - FIRST) / PAIR).round().max(0.0);
    let open = smoother(((x - nearest).abs() - 3.0) / 8.0);
    let side = if noise(seed, 1) < 0.5 { -1.0 } else { 1.0 };
    let deep = |least: f32, most: f32| side * (least + (most - least) * noise(seed, 2));
    Vec3::new(x, 8.4 + (TALL - 9.0) * noise(seed, 3), deep(8.0, 13.2) * (1.0 - open) + deep(0.4, 13.2) * open)
}

/// Where a molecule is, `since` beats after a tool of the drum at `x` took it from its pocket (negative: before).
pub(super) fn bound(x: f32, row: usize, since: f32, seed: u32, beats: f32) -> Affine3A {
    let step = TAU / TIPS as f32;
    let z = (row as f32 - 0.5 * (ROWS - 1) as f32) * ROW;
    let axis = Vec3::new(x, ROLLERS, z);
    let lying = Quat::from_rotation_y(0.5 * PI);
    // Riding down in its pocket. The roller turns clockwise.
    let riding = |since: f32| {
        let angle = -0.5 * PI - since * step;
        axis + POCKET * Vec3::new(angle.cos(), angle.sin(), 0.0)
    };
    if since > -HELD {
        return Affine3A::from_rotation_translation(lying, riding(since));
    }
    let ago = -since - HELD;
    let free = in_stream(x, ago, seed) + 0.3 * drift(seed, beats);
    if ago >= SETTLING {
        return Affine3A::from_rotation_translation(tumble(seed, beats), free);
    }
    let t = smoother(1.0 - ago / SETTLING);
    // It comes to the pocket from outside, not through the roller.
    let mouth = riding(-HELD - ago * 0.35) + (riding(-HELD) - axis).normalize() * 1.6 * (1.0 - t);
    let turn = blend(lying, tumble(seed, beats), 1.0 - t);
    Affine3A::from_rotation_translation(turn, free.lerp(mouth, t))
}

/// Where a molecule for the first drums is while it is still on its way through the rotors at depth `z`, `ago` beats
/// before a pocket of their roller takes it.
fn through(ago: f32, z: f32, seed: u32, beats: f32) -> Affine3A {
    let along_axis = Quat::from_rotation_y(0.5 * PI);
    let leg = RIDE + DRIFT;
    // Beats since it began to make for the first wall.
    let age = PASSING + RISING + joining() - ago;
    let wall = (age / leg).floor().clamp(0.0, WALLS as f32);
    let within = age - wall * leg;
    let center = Vec3::new(wall_at(wall), 0.0, z);
    if within >= DRIFT && wall < WALLS as f32 {
        // Riding over the top in a pocket.
        let angle = PI - TAU * (within - DRIFT) / POCKETS as f32;
        let spot = center + ROTOR * Vec3::new(angle.cos(), angle.sin(), 0.0);
        return Affine3A::from_rotation_translation(along_axis, spot);
    }
    let somewhere = |stream: u32, low: f32, high: f32| low + (high - low) * noise(seed, stream);
    let deep = |stream: u32| somewhere(stream, 1.0 - DEEP, DEEP - 1.4);
    let (from, to) = (center - Vec3::X * (SPACING - ROTOR), center - Vec3::X * ROTOR);
    if wall == WALLS as f32 {
        // Out of the last pocket, about the last room, up through the opening, and into the stream.
        let t = within / RISING;
        let t = 0.35 * t + 0.65 * t.powi(4);
        let about = [
            from,
            Vec3::new(PURE + somewhere(30, 0.0, 14.0), somewhere(31, -11.0, 3.0), deep(32)),
            Vec3::new(PURE + somewhere(33, 1.0, 11.0), 12.0, deep(34)),
            in_stream(FIRST, joining(), seed),
        ];
        let curve =
            (0..3).fold(about, |points, _| std::array::from_fn(|n| points[n].lerp(points[(n + 1).min(3)], t)));
        let turn = blend(along_axis, tumble(seed, beats), ramp(0.0, 0.25, t));
        return Affine3A::from_rotation_translation(turn, curve[0] + 0.3 * ramp(0.0, 0.3, t) * drift(seed, beats));
    }
    // Wandering through a room, from one pocket to the next. In the first, it comes from far away.
    let t = within / DRIFT;
    let free = if wall == 0.0 { 1.0 - smoother(t.clamp(0.0, 1.0)) } else { (PI * t).sin() };
    let aside = Vec3::new(0.0, somewhere(35, -8.5, 4.5), deep(36) - z) * if wall == 0.0 { 1.0 } else { 0.6 };
    let turn = blend(along_axis, tumble(seed, beats), if wall == 0.0 { free } else { free.min(1.0) });
    Affine3A::from_rotation_translation(turn, from.lerp(to, t) + free * (aside + drift(seed, beats)))
}

#[cfg(test)]
mod tests {
    use super::{super::LAST, *};

    #[test]
    fn no_molecule_is_missing_from_the_picture() {
        for x in (0..LAYERS).step_by(9).map(placer) {
            for (from, to) in [(-40.0, 0.0), (-3.0, 30.0), (-200.0, -60.0)].map(|(a, b)| (x + a, x + b)) {
                let drawn = on_their_way(x, from, to);
                for (n, since) in (0..2000).flat_map(|n| [0.0, 0.5, 0.999].map(|since| (n, since))) {
                    let ago = 1.0 + n as f32 - since - HELD;
                    let is_there = ago >= 0.0 && (from..to).contains(&in_stream(x, ago, 0).x);
                    assert!(
                        !is_there || drawn.contains(&n),
                        "{n} for {x} is between {from} and {to}, not in {drawn:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_gas_arrives_where_it_should() {
        for x in [START, FIRST, FIRST + 10.0, placer(20) + 3.0, LAST] {
            assert!((reached(arrival(x)) - x).abs() < 0.05, "{x} {}", reached(arrival(x)));
        }
    }

    #[test]
    fn no_molecule_ever_jumps() {
        let step = 0.004;
        for tick in 0..40_000 {
            let since = -160.0 + tick as f32 * step;
            let places = [since, since + step]
                .map(|since| Vec3::from(bound(placer(30), 2, since, 7, 200.0 + since).translation));
            assert!(places[0].distance(places[1]) < 0.04 + 1.2 * FLOW * step, "jumped at {since}: {places:?}");
        }
    }

    /// Every place on the way of the molecules for the first drums, from far away to where they join the stream: when, how
    /// deep the axis of their rotors is, and where they are.
    fn ways() -> impl Iterator<Item = (f32, f32, [Vec3; 2])> {
        const STEP: f32 = 0.01;
        let before = PASSING + RISING + joining() + 30.0;
        (0..300u32).flat_map(move |seed| {
            let z = ROTORS[seed as usize % 3];
            (0..((before - joining()) / STEP) as u32).map(move |tick| {
                let ago = before - tick as f32 * STEP;
                let places = [ago, (ago - STEP).max(joining())];
                (ago, z, places.map(|ago| through(ago, z, seed, before - ago).translation.into()))
            })
        })
    }

    #[test]
    fn molecules_pass_the_rotors_without_a_jump() {
        for (ago, _, [here, there]) in ways() {
            assert!(here.distance(there) < 0.35, "jumped {} at {ago}: {here} {there}", here.distance(there));
        }
        for seed in 0..40 {
            let ends = [through(joining(), ROTORS[0], seed, 3.0), bound(FIRST, 0, -joining() - HELD, seed, 3.0)];
            let [end, begin] = ends.map(|pose| Vec3::from(pose.translation));
            assert!(end.distance(begin) < 0.05, "{end} is not {begin}");
        }
    }

    /// Whether something is inside a wall, the floor of the duct or the partition, and not in the pocket of a rotor.
    fn is_in_a_wall(at: Vec3, rotors: &[f32]) -> bool {
        let below_duct = at.y < DUCT[0] + DUCT[1];
        let in_wall = |wall: usize| {
            let x = wall_at(wall as f32);
            let in_pocket = rotors.iter().any(|z| (at.z - z).abs() < 0.3)
                && (Vec2::new(at.x - x, at.y).length() - ROTOR).abs() < 0.1;
            below_duct && (at.x - x).abs() < THICK && !in_pocket
        };
        let in_partition = below_duct && (PARTITION[0]..PARTITION[1]).contains(&at.x);
        let is_open = (PURE + THICK..PARTITION[0]).contains(&at.x);
        let in_floor = (at.y - DUCT[0]).abs() < DUCT[1] && !is_open;
        (0..WALLS).any(in_wall) || in_partition || in_floor
    }

    #[test]
    fn no_molecule_goes_through_a_wall() {
        for (ago, z, [at, _]) in ways() {
            assert!(!is_in_a_wall(at, &[z]), "{at} is in a wall, {ago} beats before");
        }
        for Wanderer { home, .. } in CROWD.iter() {
            assert!(!is_in_a_wall(*home, &[]), "{home} is in a wall");
        }
        for (pair, seed) in (0..LAYERS).flat_map(|pair| (0..40).map(move |seed| (pair, seed))) {
            for ago in (0..400).map(|n| 0.5 * n as f32) {
                let at = in_stream(placer(pair), ago, seed);
                assert!(at.y > DUCT[0] + DUCT[1] + 0.5 && at.y < TALL, "{at} is not in the duct");
            }
        }
    }

    /// Nothing sweeps the gas along in a line: at every moment, those between the last wall and the duct are all over
    /// the room.
    #[test]
    fn sorted_gas_fills_its_room() {
        let places: Vec<Vec3> = (0..300u32)
            .map(|seed| {
                let age = (0.15 + 0.7 * noise(seed, 60)) * RISING;
                Vec3::from(through(joining() + RISING - age, ROTORS[seed as usize % 3], seed, 0.0).translation)
            })
            .collect();
        let middle = places.iter().sum::<Vec3>() / places.len() as f32;
        let spread = (places.iter().map(|at| (*at - middle) * (*at - middle)).sum::<Vec3>() / places.len() as f32)
            .map(f32::sqrt);
        assert!(spread.min_element() > 1.5, "spread {spread} about {middle}");
    }
}
