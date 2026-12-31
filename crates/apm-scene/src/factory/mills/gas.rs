//! The gas that the mills are fed with, and the rotors that sort it.
//!
//! A duct runs above the drums of a section, with a chamber for every drum that lays carbon, from one wheel with takers to the
//! next: these reach up to the ceiling. In each, there is a roller. Acetylene comes in through openings in the back wall, one
//! for each roller. All of it has passed sorting rotors. There are many more of them than
//! there is room for in one picture, and only the last stand here, at the beginning of the section: three walls with
//! three rotors each. What has passed all of them wanders about in a last room, which opens into the duct.
//!
//! Every molecule that can be seen has a place at every moment, from when it comes through an opening to when it is part
//! of a block. None begins or ends in view.

use std::{f32::consts::PI, sync::LazyLock};

use apm_geom::mill::{AXES, DUCT, PASSAGE, POCKETS, ROTOR, ROTORS, ROW, ROWS, TALL};
use glam::Vec2;

use super::{drums::Drum, *};
use crate::{ease::smoother, takers::Load};

/// Walls with sorting rotors, from the raw gas to the pure.
const WALLS: usize = 3;
/// From one to the next, how thick they are, from their middle, and the middle of the last one.
const SPACING: f32 = 17.0;
const THICK: f32 = 1.5;
const PURE: f32 = START - 16.0;
/// The middle of all of them.
pub(super) const MIDDLE: f32 = PURE - SPACING;
/// Where the duct begins.
const START: f32 = FIRST - 14.0;
/// Where the room with the raw gas ends.
const RAW: f32 = PURE - SPACING * (WALLS - 1) as f32 - THICK - 33.0;
/// How far behind their last drum the ducts of all sections end but the last.
const CLOSED: f32 = 15.0;
/// Half the depth of floors and walls.
const DEEP: f32 = 0.5 * DEPTH * BAY - 0.8;

/// Beats that a molecule wanders about in the raw gas, rides a sorting rotor, half a turn, drifts to the next one, and takes
/// from the last to the duct.
const WAITING: f32 = 18.0;
const RIDE: f32 = POCKETS as f32 / 2.0;
const DRIFT: f32 = 6.0;
const JOINING: f32 = 14.0;
/// All of that.
const PASSING: f32 = WAITING + WALLS as f32 * RIDE + (WALLS - 1) as f32 * DRIFT + JOINING;

/// Beats that a molecule takes from its way to a pocket, and those that it spends in the duct before. It is as dense there
/// as at one and a half bar, below the pressure at which it could explode.
pub(super) const SETTLING: f32 = 2.5;
const ROAMING: f32 = 12.0;
/// Beats before and after a molecule gets from a pocket to a tool in which it bonds.
pub(super) const BONDS: f32 = 0.15;
/// Those that have passed the rotors in the picture are not in the duct for so long.
const JOINED: f32 = SETTLING + 8.0;
/// From where to where a molecule gets, seen from the axis of its roller, nm: its chamber is a little wider.
const CHAMBER: [f32; 2] = [-1.3, 7.6];
/// Where the opening is that it comes from, seen from there, and how high.
const OPENING: Vec2 = Vec2::new(4.6, 10.15);
/// How far beyond the axis it leaves for its pocket.
const ASIDE: f32 = 2.6;

/// Which rotor behind each other feeds a row of tools, if any does: one row of every three.
fn file(row: i64) -> Option<usize> {
    const SHARE: i64 = (ROWS / ROTORS.len()) as i64;
    (row % SHARE == SHARE / 2).then_some((row / SHARE) as usize)
}

/// A roller that takes molecules from the duct: the drum that it feeds, where that is, and its own axis.
#[derive(Clone, Copy)]
pub(super) struct Roller<'a> {
    pub index: usize,
    pub step: &'a Step,
    pub drum: f32,
    pub axis: Vec3,
}

impl<'a> Roller<'a> {
    pub(super) fn of(drum: &Drum<'a>) -> Self {
        let axis = drum.axis + around(LOADED, ROLLER);
        Self { index: drum.index, step: drum.step, drum: drum.axis.x, axis }
    }

    /// Whether it hands on molecules that lose their hydrogens. These lie across it. Others lie along it.
    fn is_across(&self) -> bool {
        self.step.deed == Deed::Lay
    }

    /// All rollers whose drums are between two places of a section that lays carbon.
    pub(super) fn between(
        layer: &'a Layer,
        section: usize,
        [low, high]: [f32; 2],
    ) -> impl Iterator<Item = Self> + 'a {
        let rollers = layer.steps(section).map(|(index, step)| Self::of(&Drum::new(index, step)));
        rollers.filter(move |roller| (low - 0.01..=high + 0.01).contains(&roller.drum))
    }
}

impl Painter<'_> {
    /// The molecules on their way to the rollers of a section: about the duct, into a pocket, and down to the drum.
    pub(super) fn supply(&mut self, mill: &Mill) {
        let [low, high] = self.in_sight(mill.row).map(|x| x - mill.origin);
        let sharp = self.sharpness(mill, Vec3::new(0.5 * (low + high), ROLLERS, 0.0));
        if sharp <= MOLECULES_FROM[0] {
            return;
        }
        let beats = mill.beats.rem_euclid(1e5) as f32;
        /// Room for a molecule and its wandering, nm.
        const REACH: f32 = 0.9;
        let radius = REACH * mill.row.bay.scale / BAY;
        let mut poses = Vec::with_capacity(1024);
        for roller in Roller::between(&self.kits.layer, mill.section, [low - GAP, high]) {
            // All its molecules are in the duct near it. Whole mills are out of sight, and only cast shadows.
            let reach = Vec3::new(GAP, TALL - DUCT[0] + 1.0, DEEP + 3.0);
            if !self.sees_around(mill, Vec3::new(roller.axis.x, DUCT[0], 0.0), reach) {
                continue;
            }
            let is_fed = roller.index == 0;
            let (met, since) = mill.loads(&roller);
            let last = (HELD + SETTLING + ROAMING + since - 1.0) as i64;
            let each = (0..=last).flat_map(|n| (0..ROWS as i64).map(move |row| (n, row)));
            let wanted = |&(n, row): &(i64, i64)| mill.has_work(roller.step, next_time(met + 1 + n), row as usize);
            for (n, row) in each.filter(wanted) {
                let (seed, since) = (seed(met + 1 + n, row, roller.index), since - 1.0 - n as f32);
                if since > -BONDS && roller.is_across() {
                    continue; // The tool has it.
                }
                let ago = -since - HELD;
                if is_fed && file(row).is_some() && ago > JOINED {
                    continue; // Still on its way through the rotors.
                }
                // Most are out of sight. Where a molecule is costs much less to find out than how it lies.
                if ago < SETTLING || self.eye.sees(mill.point(roaming(roller.axis.x, ago, seed)), radius) {
                    poses.push((seed, bound(&roller, row as usize, since, seed, beats, mill.hand())));
                }
            }
            // The opening that they come from.
            let mouth = Vec3::new(roller.axis.x + OPENING.x, OPENING.y, -DEEP);
            let half = Vec3::new(2.4, 1.5, 0.12);
            self.wall(mill, 40_000 + roller.index as u32, Paint::Slate, [mouth - half, mouth + half]);
        }
        self.molecules(mill, self.kits.mill.acetylene, sharp, poses);
    }

    /// A box between two corners.
    pub(super) fn wall(&mut self, mill: &Mill, number: u32, paint: Paint, [low, high]: [Vec3; 2]) {
        self.solid(mill, self.kits.mill.slab, Some(paint), number, span(low, high));
    }

    /// A stretch of the floor of the duct.
    pub(super) fn floor(&mut self, mill: &Mill, from: f32, to: f32, number: u32) {
        let [low, high] = [DUCT[0] - DUCT[1], DUCT[0] + DUCT[1]];
        self.wall(mill, number, Paint::Ivory, [Vec3::new(from, low, -DEEP), Vec3::new(to, high, DEEP)]);
    }

    /// The end of the duct, and what is left of its floor.
    pub(super) fn closed(&mut self, mill: &Mill) {
        let last = self.kits.layer.steps(mill.section).map(|(index, _)| drum(index)).last().unwrap_or(LAST);
        let end = last + CLOSED;
        self.floor(mill, last + 0.5 * GAP, end, 9998);
        // It stands on the floor: if it reached into it, their faces would flicker.
        let lid = [Vec3::new(end - 0.8, DUCT[0] + DUCT[1], -DEEP), Vec3::new(end, TALL, DEEP)];
        self.wall(mill, 9999, Paint::Ivory, lid);
    }

    /// The rooms with the sorting rotors, and the gas in them. The belt passes below.
    pub(super) fn sorting(&mut self, mill: &Mill) {
        let [low, high] = self.in_sight(mill.row).map(|x| x - mill.origin);
        if low > FIRST || high < RAW - 1.0 {
            return;
        }
        let kit = self.kits.mill;
        let beats = mill.beats.rem_euclid(1e5) as f32;
        let roller = Roller::between(&self.kits.layer, mill.section, [FIRST; 2]).next();
        for wall in 0..WALLS {
            let x = wall_at(wall);
            let number = 50_000 + 20 * wall as u32;
            self.solid(mill, kit.bulkhead, None, number, Affine3A::from_translation(Vec3::new(x, AXES, 0.0)));
            let turned_by = roller.as_ref().map_or(0.0, |roller| in_step(mill, roller));
            for (z, n) in ROTORS.into_iter().zip(1..) {
                let axis = Vec3::new(x, AXES, z);
                let turn = -TAU * turned_by.rem_euclid(POCKETS as f64) as f32 / POCKETS as f32;
                self.part_of_mill(mill, kit.rotor, number + n, turned(turn, axis));
                self.part_of_mill(mill, kit.axle, number + 10 + n, Affine3A::from_translation(axis));
            }
        }
        // The floor, in pieces so that they fade one by one, and what closes the rooms at both ends: the first above it, and
        // the last only below the duct.
        let [bottom, top] = [PASSAGE[0] - PASSAGE[1], PASSAGE[0] + PASSAGE[1]];
        let ends = [RAW - 0.8, wall_at(0), wall_at(1), wall_at(2), START];
        for (piece, ends) in ends.windows(2).enumerate() {
            let floor = [Vec3::new(ends[0], bottom, -DEEP), Vec3::new(ends[1], top, DEEP)];
            self.wall(mill, 50_100 + piece as u32, Paint::Ivory, floor);
        }
        let behind = [Vec3::new(RAW - 0.8, top, -DEEP), Vec3::new(RAW, TALL, DEEP)];
        self.wall(mill, 50_110, Paint::Ivory, behind);
        let below = [Vec3::new(START - 0.8, top, -DEEP), Vec3::new(START, DUCT[0] - DUCT[1], DEEP)];
        self.wall(mill, 50_111, Paint::Ivory, below);
        self.floor(mill, START - 0.8, FIRST - 0.5 * GAP, 50_112);
        let (mouth, half) = (inlet() + Vec3::Z * 1.2, Vec3::new(3.4, 2.6, 0.12));
        self.wall(mill, 50_113, Paint::Slate, [mouth - half, mouth + half]);

        let sharp = self.sharpness(mill, Vec3::new(PURE, AXES, 5.0));
        if sharp > MOLECULES_FROM[0] {
            self.crowd(mill, sharp, beats);
            if let Some(roller) = roller {
                self.sorted(mill, &roller, sharp, beats);
            }
        }
    }

    /// Gas that is just wandering about.
    fn crowd(&mut self, mill: &Mill, sharp: f32, beats: f32) {
        /// Room for a molecule and its wandering, nm.
        const REACH: f32 = 0.9;
        let radius = REACH * mill.row.bay.scale / BAY;
        let (from, to) = (RAW, START);
        let middle = Vec3::new(0.5 * (from + to), AXES, 0.0);
        if !self.sees_around(mill, middle, Vec3::new(0.5 * (to - from), TALL, DEEP) + REACH) {
            return;
        }
        let mut crowd: [Vec<(u32, Affine3A)>; 4] = std::array::from_fn(|_| Vec::with_capacity(CROWD.len()));
        for &Wanderer { seed, kind, home, restless } in CROWD.iter() {
            if self.eye.sees(mill.point(home), radius) {
                let at = home + STRAYING * restless.drift(beats);
                crowd[kind].push((seed, Affine3A::from_rotation_translation(restless.tumble(beats), at)));
            }
        }
        let kit = self.kits.mill;
        for (kind, poses) in [kit.acetylene].into_iter().chain(kit.impurities).zip(crowd) {
            self.molecules(mill, kind, sharp, poses);
        }
    }

    /// The molecules on their way through the rotors to the first roller.
    fn sorted(&mut self, mill: &Mill, roller: &Roller, sharp: f32, beats: f32) {
        let (met, since) = mill.loads(roller);
        let first = (JOINED + HELD) as i64 - 1;
        let last = (JOINED + HELD + PASSING) as i64 + 1;
        let poses = (first..=last)
            .flat_map(|n| (0..ROWS as i64).filter_map(move |row| Some((n, row, file(row)?))))
            .filter(|(n, row, _)| mill.has_work(roller.step, next_time(met + 1 + n), *row as usize))
            .filter_map(|(n, row, file)| {
                let (seed, ago) = (seed(met + 1 + n, row, roller.index), 1.0 + n as f32 - since - HELD);
                let is_here = (JOINED..JOINED + PASSING).contains(&ago);
                is_here.then(|| (seed, through(roller.axis.x, ago, ROTORS[file], seed, beats)))
            })
            .collect();
        self.molecules(mill, self.kits.mill.acetylene, sharp, poses);
    }
}

/// Where the middle of a wall with rotors is.
fn wall_at(wall: usize) -> f32 {
    PURE - SPACING * (WALLS - 1 - wall) as f32
}

/// Where the raw gas comes in, just behind the back wall.
fn inlet() -> Vec3 {
    Vec3::new(wall_at(0) - 18.0, AXES, -DEEP - 1.2)
}

/// By how many pockets the rotors have turned, so that there is one for every molecule.
fn in_step(mill: &Mill, roller: &Roller) -> f64 {
    // A molecule is in its first pocket, on the left, a whole number of beats after it came in.
    mill.met(roller.step, roller.drum + LOADED * PITCH) + f64::from(HELD + JOINED + PASSING)
}

/// A molecule that is just wandering about near its home.
struct Wanderer {
    seed: u32,
    /// 0 for acetylene, or one more than the number of the impurity.
    kind: usize,
    home: Vec3,
    restless: Restless,
}

/// How far it wanders, nm.
const STRAYING: f32 = 0.35;

/// The gas in the rooms, scattered evenly, but so that no two of them touch. Impurities thin out by the same factor at
/// every wall. (Real cascades do far better per stage; at the true ratio you would never see one here.)
static CROWD: LazyLock<Vec<Wanderer>> = LazyLock::new(|| {
    /// One molecule at most is in each cell of this size.
    const CELL: Vec3 = Vec3::new(1.5, 1.55, 1.7);
    /// How many of them have one.
    const FILLED: f32 = 0.33;
    /// The least distance between two homes.
    const APART: f32 = 1.05;
    /// From walls.
    const MARGIN: f32 = 0.6;
    let walls: [f32; WALLS] = std::array::from_fn(wall_at);
    let lefts = [RAW].into_iter().chain(walls.map(|x| x + THICK));
    let rights = walls.map(|x| x - THICK).into_iter().chain([START - 0.8]);
    let in_room = |(room, (left, right)): (usize, (f32, f32))| {
        let low = Vec3::new(left + MARGIN, PASSAGE[0] + PASSAGE[1] + MARGIN, MARGIN - DEEP);
        let size = Vec3::new(right - MARGIN, TALL - MARGIN, DEEP - MARGIN) - low;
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
                    ROTORS.into_iter().any(is_near)
                        && Vec2::new(home.x - wall, home.y - AXES).length() < ROTOR + 1.0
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
            found.push(Wanderer { seed, kind, home, restless: Restless::new(seed) });
        }
        found
    };
    lefts.zip(rights).enumerate().flat_map(in_room).collect()
});

/// The seed of the molecule for a row of a drum, by the number of the tool that takes it.
pub(super) fn seed(tool: i64, row: i64, drum: usize) -> u32 {
    (tool * 101 + row * 7 + drum as i64 * 13).rem_euclid(1 << 20) as u32
}

/// On a smooth curve that begins at the first of these points and ends at the last.
fn curve(mut points: [Vec3; 4], t: f32) -> Vec3 {
    for left in (1..4).rev() {
        for n in 0..left {
            points[n] = points[n].lerp(points[n + 1], t);
        }
    }
    points[0]
}

/// From where to where molecules pass the front of the wheel above the first drum, seen from the axis of that, how deep in the
/// mill, how fast, and how many beats they need from there to the others.
const ROUND: [f32; 2] = [-5.4, 4.0];
const AROUND: f32 = 11.8;
const PASSES: f32 = 3.2;
const LAST_LEG: f32 = 4.0;

/// About where a molecule is in the duct, `ago` beats before a pocket of the roller at `x` takes it: anywhere in the chamber of
/// that roller, but not in the roller.
fn roaming(x: f32, ago: f32, seed: u32) -> Vec3 {
    let anywhere = |stream: u32, [from, to]: [f32; 2]| from + (to - from) * noise(seed, stream);
    let left = ((ago - SETTLING) / ROAMING).clamp(0.0, 1.0);
    let mouth = OPENING.x + 3.0 * (noise(seed, 4) - 0.5);
    let along = [mouth, anywhere(5, CHAMBER), anywhere(6, CHAMBER), ASIDE].map(|x| Vec3::X * x);
    // It has to be through the opening before it goes anywhere.
    let aside = curve(along, ramp(0.10, 1.0, 1.0 - left)).x;
    // Clear of the ceiling, of the floor, and of the roller, which stands out of that.
    let over = ROLLERS + ROLL + 0.6;
    let low = over + (DUCT[0] + DUCT[1] + 0.9 - over) * ramp(2.4, 3.6, aside);
    let deep = anywhere(2, [-DEEP + 1.1, DEEP - 1.1]);
    let inside = Vec3::new(x + aside, anywhere(3, [low, TALL - 0.6]), deep);
    // At first, it is behind the wall.
    let behind = Vec3::new(x + aside, OPENING.y + 2.0 * (noise(seed, 7) - 0.5), -DEEP - 1.5);
    behind.lerp(inside, smoother((1.0 - left) * ROAMING / 6.0))
}

/// Where a molecule is, `since` beats after a tool took it from its pocket (negative: before).
pub(super) fn bound(roller: &Roller, row: usize, since: f32, seed: u32, beats: f32, hand: Hand) -> Affine3A {
    let axis = roller.axis + Vec3::Z * (row as f32 - 0.5 * (ROWS - 1) as f32) * ROW;
    // How it lies when the tool comes.
    let lies = if roller.is_across() { Load::lies(hand) } else { Quat::from_rotation_y(0.5 * PI) };
    // Riding round in its pocket. The roller turns clockwise.
    let riding = |since: f32| {
        let angle = MEETING - since * ROLL_STEP;
        let at = axis + POCKET * Vec3::new(angle.cos(), angle.sin(), 0.0);
        (Quat::from_rotation_z(LOADED * STEP - since * ROLL_STEP) * lies, at)
    };
    if since > -HELD {
        let (lying, at) = riding(since);
        return Affine3A::from_rotation_translation(lying, at);
    }
    let ago = -since - HELD;
    let free = roaming(axis.x, ago, seed) + 0.3 * drift(seed, beats);
    if ago >= SETTLING {
        return Affine3A::from_rotation_translation(tumble(seed, beats), free);
    }
    let t = smoother(1.0 - ago / SETTLING);
    // It comes to the pocket from outside, not through the roller.
    let (lying, caught) = riding(-HELD);
    let mouth = riding(-HELD - ago * 0.35).1 + (caught - axis).normalize() * 1.6 * (1.0 - t);
    let turn = blend(lying, tumble(seed, beats), 1.0 - t);
    Affine3A::from_rotation_translation(turn, free.lerp(mouth, t))
}

/// Where a molecule for the first roller, at `x`, is while it is still on its way through the rotors at depth `z`, `ago`
/// beats before a pocket of the roller takes it.
fn through(x: f32, ago: f32, z: f32, seed: u32, beats: f32) -> Affine3A {
    let along_axis = Quat::from_rotation_y(0.5 * PI);
    let somewhere = |stream: u32, low: f32, high: f32| low + (high - low) * noise(seed, stream);
    let (low, high) = (PASSAGE[0] + PASSAGE[1] + 1.4, TALL - 1.4);
    let deep = |stream: u32| somewhere(stream, 1.2 - DEEP, DEEP - 1.4);
    let pocket = |wall: usize, side: f32| Vec3::new(wall_at(wall) + side * ROTOR, AXES, z);
    // Free: from a point to another, by way of two more, and how much it tumbles and wanders on the way.
    let free = |points: [Vec3; 4], t: f32, loose: f32| {
        let turn = blend(along_axis, tumble(seed, beats), loose);
        Affine3A::from_rotation_translation(turn, curve(points, t) + 0.3 * loose * drift(seed, beats))
    };
    // Beats since it came in.
    let age = JOINED + PASSING - ago;
    if age < WAITING {
        let x = wall_at(0);
        let points = [
            inlet() + Vec3::new(somewhere(30, -2.0, 2.0), somewhere(31, -1.2, 1.2), 0.0),
            Vec3::new(x - somewhere(32, 9.0, 32.0), somewhere(33, low, high), deep(34)),
            Vec3::new(x - somewhere(35, 7.0, 14.0), somewhere(36, low, high), deep(37)),
            pocket(0, -1.0),
        ];
        let t = age / WAITING;
        return free(points, t, 1.0 - ramp(0.85, 1.0, t));
    }
    let leg = RIDE + DRIFT;
    let wall = (((age - WAITING) / leg) as usize).min(WALLS - 1);
    let within = age - WAITING - wall as f32 * leg;
    if within < RIDE {
        // Over the top in a pocket.
        let angle = PI - TAU * within / POCKETS as f32;
        let spot = Vec3::new(wall_at(wall), AXES, z) + ROTOR * Vec3::new(angle.cos(), angle.sin(), 0.0);
        return Affine3A::from_rotation_translation(along_axis, spot);
    }
    if wall + 1 < WALLS {
        let t = (within - RIDE) / DRIFT;
        let about = |stream: u32| {
            let x = wall_at(wall) + somewhere(stream, 6.0, SPACING - 6.0);
            Vec3::new(x, somewhere(stream + 1, low, high), 0.5 * (z + deep(stream + 2)))
        };
        return free([pocket(wall, 1.0), about(40), about(43), pocket(wall + 1, -1.0)], t, (PI * t).sin());
    }
    // Out of the last pocket, about the last room, and into the duct. The wheel above the first drum is in the way, so they go
    // round the front of it.
    let gone = within - RIDE;
    let loose = ramp(0.0, 0.3 * JOINING, gone);
    let height = somewhere(54, high - 1.8, high + 0.5);
    let front = |x: f32| Vec3::new(FIRST + x, height, AROUND + somewhere(55, -1.0, 1.0));
    let first_leg = JOINING - LAST_LEG - (ROUND[1] - ROUND[0]) / PASSES;
    if gone < first_leg {
        let points = [
            pocket(WALLS - 1, 1.0),
            Vec3::new(PURE + somewhere(50, 2.0, 8.0), somewhere(51, low + 1.6, high), deep(52)),
            front(ROUND[0] - PASSES * first_leg / 3.0),
            front(ROUND[0]),
        ];
        return free(points, gone / first_leg, loose);
    }
    let left = JOINING - gone;
    if left > LAST_LEG {
        return free([front(ROUND[1] - PASSES * (left - LAST_LEG)); 4], 0.0, loose);
    }
    let end = roaming(x, JOINED, seed);
    let points = [front(ROUND[1]), front(ROUND[1] + PASSES * LAST_LEG / 3.0), end.with_y(end.y.max(height)), end];
    free(points, 1.0 - left / LAST_LEG, loose)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row of tools that gets its molecules from the rotors in the picture.
    const FED: usize = ROWS / 2;

    #[test]
    fn every_rotor_feeds_a_row() {
        let fed: Vec<_> = (0..ROWS as i64).filter_map(file).collect();
        assert_eq!(fed, [0, 1, 2]);
        assert_eq!(file(FED as i64), Some(1));
    }

    fn first(layer: &Layer) -> Roller<'_> {
        let roller =
            Roller::between(layer, sights::LAYING, [FIRST; 2]).next().expect("the first drum lays carbon");
        Roller { axis: roller.axis.with_z(0.0), ..roller }
    }

    #[test]
    fn no_molecule_ever_jumps() {
        const STEP: f32 = 0.004;
        let layer = Layer::planned();
        let roller = first(&layer);
        for seed in 0..12 {
            let mut last: Option<Vec3> = None;
            for tick in 0..32_000 {
                let since = -HELD - SETTLING - ROAMING + tick as f32 * STEP;
                let at = Vec3::from(bound(&roller, FED, since, seed, 200.0 + since, Hand::AsFilmed).translation);
                let gone = last.map_or(0.0, |last| last.distance(at));
                assert!(gone < 11.0 * STEP, "{seed} jumped by {gone} at {since}: {at}");
                last = Some(at);
            }
        }
    }

    /// Every place on the way of the molecules for the first roller, from when they come in to when they join the others:
    /// when, how deep the axis of their rotors is, and where they are then and a moment later.
    fn ways() -> impl Iterator<Item = (f32, f32, [Vec3; 2])> {
        const STEP: f32 = 0.01;
        let first = first(&Layer::planned()).axis;
        (0..300u32).flat_map(move |seed| {
            let z = ROTORS[seed as usize % 3];
            (0..(PASSING / STEP) as u32).map(move |tick| {
                let ago = JOINED + PASSING - tick as f32 * STEP;
                let places = [ago, (ago - STEP).max(JOINED)];
                (ago, z, places.map(|ago| through(first.x, ago, z, seed, 90.0 - ago).translation.into()))
            })
        })
    }

    #[test]
    fn molecules_pass_the_rotors_without_a_jump() {
        for (ago, _, [here, there]) in ways() {
            assert!(here.distance(there) < 0.25, "jumped {} at {ago}: {here} {there}", here.distance(there));
        }
        let layer = Layer::planned();
        let roller = first(&layer);
        for seed in 0..40 {
            let ends = [
                through(roller.axis.x, JOINED, ROTORS[0], seed, 3.0),
                bound(&roller, FED, -JOINED - HELD, seed, 3.0, Hand::AsFilmed),
            ];
            let [end, begin] = ends.map(|pose| Vec3::from(pose.translation));
            assert!(end.distance(begin) < 0.05, "{end} is not {begin}");
        }
    }

    /// Whether something is inside a wall or a floor, and not in the pocket of a rotor.
    fn is_in_a_wall(at: Vec3, rotors: &[f32]) -> bool {
        let in_wall = |wall: usize| {
            let x = wall_at(wall);
            let in_pocket = rotors.iter().any(|z| (at.z - z).abs() < 0.3)
                && (Vec2::new(at.x - x, at.y - AXES).length() - ROTOR).abs() < 0.1;
            (at.x - x).abs() < THICK && !in_pocket
        };
        // The wheel above a drum with its walls, and the roller beside it.
        let near = ((at.x - FIRST) / GAP).round().clamp(0.0, STEPS as f32) as usize;
        let mut near = (near.saturating_sub(1)..=near + 1).map(drum);
        let in_housing = |x: f32| (-3.95..2.60).contains(&(at.x - x)) && at.z < 9.7;
        let in_roller = |x: f32| {
            let axis = Vec3::new(x, DRUMS, 0.0) + around(LOADED, ROLLER);
            (at - axis).truncate().length() < ROLL + 0.3 && at.z.abs() < 7.7
        };
        if near.any(|x| in_housing(x) || in_roller(x)) {
            return true;
        }
        let above_passage = at.y > PASSAGE[0] + PASSAGE[1];
        let in_duct = at.x < START - 0.8 || at.y > DUCT[0] + DUCT[1];
        (0..WALLS).any(in_wall) || !above_passage || !in_duct || at.x < RAW || at.y > TALL || at.z > DEEP
    }

    #[test]
    fn no_molecule_goes_through_a_wall() {
        for (ago, z, [at, _]) in ways() {
            assert!(!is_in_a_wall(at, &[z]), "{at} is in a wall, {ago} beats before");
        }
        for Wanderer { home, .. } in CROWD.iter() {
            assert!(!is_in_a_wall(*home, &[]), "{home} is in a wall");
        }
        for index in 0..STEPS {
            for (seed, ago) in (0..40).flat_map(|seed| (0..245).map(move |n| (seed, 0.5 * n as f32))) {
                let x = drum(index) + around(LOADED, ROLLER).x;
                let at = roaming(x, ago, seed);
                assert!(at.y > DUCT[0] + DUCT[1] + 0.5 && at.y < TALL && at.x < END, "{at} is not in the duct");
                assert!(!is_in_a_wall(at, &[]), "{at} is in a wall");
                let behind = at.z < -DEEP;
                assert!(!behind || (at.x - x - OPENING.x).abs() < 2.4, "{at} is not in the opening");
            }
        }
    }

    /// Nothing sweeps the gas along in a line: those between the last wall and the duct are all over the room.
    #[test]
    fn sorted_gas_fills_its_room() {
        let first = first(&Layer::planned()).axis;
        let places: Vec<Vec3> = (0..300u32)
            .map(|seed| {
                let left = (0.35 + 0.5 * noise(seed, 60)) * JOINING;
                through(first.x, JOINED + left, ROTORS[seed as usize % 3], seed, 0.0).translation.into()
            })
            .collect();
        let middle = places.iter().sum::<Vec3>() / places.len() as f32;
        let spread = (places.iter().map(|at| (*at - middle) * (*at - middle)).sum::<Vec3>() / places.len() as f32)
            .map(f32::sqrt);
        assert!(spread.min_element() > 0.8, "spread {spread} about {middle}");
    }
}
