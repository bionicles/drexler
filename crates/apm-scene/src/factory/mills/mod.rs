//! Behind the last stage of the works: mills, which make blocks out of molecules.
//!
//! Lengths are nanometres, measured from the middle of the bay at the hatch. Everything is driven by the belt. While it
//! moves on by one [`PITCH`], a *beat*, one tool of every drum meets the block, one pocket of every roller meets a tool,
//! and one molecule for each row settles in a pocket. A molecule's way is a function of how many beats are left until it
//! is handed over, so any moment can be drawn directly.
//!
//! The belt sinks as the blocks on it grow, by the thickness of one layer from each pair of drums to the next. So every
//! drum works at the same height.

use std::{
    f32::consts::{PI, TAU},
    sync::LazyLock,
};

use apm_core::{line, schedule::EXIT_AT};
use apm_geom::{
    Paint,
    facet::Facet,
    machines::{DEPTH, HEIGHT, TABLE},
    mill::{
        BAY, DRUM, DUCT, JOURNAL, LAYER, LAYERS, LONG, PITCH, POCKET, ROTORS, ROW, ROWS, TALL, TIPS,
        TIPS_PER_BLOCK, TOOL, rows,
    },
};
use glam::{Affine3A, Quat, Vec2, Vec3, Vec4};

mod gas;

use gas::{bound, seed};

use super::{Painter, Place, Row, Work, dissolution, slot};
use crate::{
    ease::ramp,
    frame::{AtomsId, Instance},
    library::{CAP, Part},
    recording::PATCH,
};

/// From one pair of drums to the next: as far as from block to block.
const PAIR: f32 = PITCH * TIPS_PER_BLOCK as f32;
/// Where the last drum is that puts down atoms. The others follow upstream, each with one before it that takes off
/// hydrogen.
const LAST: f32 = -56.0;
/// Where the first one is.
const FIRST: f32 = LAST - PAIR * (LAYERS - 1) as f32;
/// The top of the table, where finished blocks go.
const FLOOR: f32 = TABLE * BAY;
/// The height at which drums meet the block.
const WORK: f32 = FLOOR + LAYERS as f32 * LAYER;
/// Heights of the axes of drums and rollers. Tools meet the surface before it has its next layer.
const DRUMS: f32 = WORK - LAYER + DRUM + 0.02;
const ROLLERS: f32 = DRUMS + DRUM + POCKET + 0.16;
/// The belt levels out over this stretch, around the last drum.
const LEVEL: f32 = 20.0;
/// Where the belt ends and the table begins.
const END: f32 = -0.5 * BAY;
/// Where the middle of a block is when it is handed on.
const HANDED_ON: f32 = EXIT_AT as f32 * BAY;
/// Where the belt begins.
const START: f32 = FIRST - 1.6 * PAIR;
/// Half the size of a finished block along the belt and across it. Those for the car are smaller by a few atoms, no more.
const HALF: Vec2 = Vec2::new(15.1, 6.75);
/// A plate of the belt: half its size. They are about twice the pitch apart.
const PLATE: Vec3 = Vec3::new(1.85, 0.25, 1.6);
/// How far behind the blocks the belt runs back.
const BACK: f32 = 11.0;

/// From one wall with sorting rotors to the next.
const SPACING: f32 = 17.0;
/// The middle of the last one.
const PURE: f32 = START - 16.0;

/// Where the pipe with the raw gas comes in.
const INLET: f32 = START - 130.0;

/// Angle at which a pocket takes a molecule from the duct, and beats from there to the drum below.
const CAUGHT: f32 = 0.70 * PI;
const HELD: f32 = (CAUGHT + 0.5 * PI) / STEP;
/// Beats that a molecule takes from the stream to a pocket.
const SETTLING: f32 = 2.5;
/// Beats from roller to block: half a turn of the drum.
const CARRIED: f32 = TIPS as f32 / 2.0;
/// Angle from one tool to the next.
const STEP: f32 = TAU / TIPS as f32;
/// Beats from the block to the roller that takes hydrogen off the tools: 265 degrees round the drum, on its upstream side.
const GIVEN: f32 = 265.0 / 360.0 * TIPS as f32;
/// How far behind the axis of a drum its layer begins to be drawn: behind the tool that is just leaving.
const EDGE: f32 = 1.7;

/// From so many pixels a nanometre on, the tools in the front row are the recorded ones.
const RECORDED_FROM: f32 = 26.0;
/// How far the middle of a surface carbon is below the surface of the block: its hydrogen, and the size of that.
const SUNK: f32 = CAP + 0.10;
/// Tools hang upright while they are at work, between the inner two of these angles, and point away from the axis
/// beyond the outer two.
const SWIVEL: [f32; 4] = [-1.25, -0.68, 0.80, 1.35];
/// How far from the axis a drum holds a tool, and how far from its end a tool is held.
const SOCKET: [f32; 2] = [DRUM - TOOL + 0.10, TOOL - 0.10];

/// Root-mean-square thermal displacement per axis, nm. Bonded atoms in diamond move about 0.004 at 300 K. In acetylene,
/// the distance between carbon and hydrogen varies by about 0.0075, and this makes it do so: atoms of a molecule tremble
/// each by itself.
const SOLID: f32 = 0.0042;
const LOOSE: f32 = 0.0050;

/// Below so many pixels a nanometre, parts are drawn as solids: nobody could tell their atoms apart.
const ATOMS_FROM: f32 = 7.0;
/// Below this, those solids are rough ones.
const ROUGH_BELOW: f32 = 3.2;
/// Between these, molecules grow from nothing to their full size. Below, there are none.
const MOLECULES_FROM: [f32; 2] = [4.0, 7.0];
/// How many bays to the left of the eye a mill begins to fade into haze, and how many away it is lost.
const FADE: [f32; 2] = [4.0, 6.5];

/// Where the mills begin, in lengths of the first chamber of the works from its middle.
pub(super) fn start_in_works() -> f32 {
    (0..super::WORKS_STAGES).map(|stage| super::feeder_center(super::HERO).x / 3f32.powi(stage)).sum()
}

/// Where the wall behind the mills is, in bays from the middle of the first.
pub(super) fn far_end() -> f32 {
    (super::jacket::WALL[0] - start_in_works()) * 3f32.powi(super::WORKS_STAGES)
}

/// Where they end.
pub(super) fn end_in_works() -> f32 {
    start_in_works() + INLET / (3f32.powi(super::WORKS_STAGES) * BAY)
}

/// How the belt slopes: down by one layer for every pair of drums.
const SLOPE: f32 = LAYER / PAIR;

/// Height of the belt at `x`, and its slope there.
fn belt(x: f32) -> (f32, f32) {
    let up = LAST + 0.5 * LEVEL - x;
    match up {
        up if up <= 0.0 => (FLOOR, 0.0),
        up if up < LEVEL => (FLOOR + SLOPE * up * up / (2.0 * LEVEL), -SLOPE * up / LEVEL),
        up => (FLOOR + SLOPE * (up - 0.5 * LEVEL), -SLOPE),
    }
}

/// A mill as its hatch sees it.
struct Mill<'a> {
    row: &'a Row,
    /// Pitches that the belt has moved.
    beats: f64,
    /// Number that no other mill in view has.
    number: u32,
    /// Whether it is next to the window. The others are hidden by the walls of those in front, but for their ends.
    is_front: bool,
}

impl Mill<'_> {
    /// A pose in nanometres, seen from the eye.
    fn put(&self, local: Affine3A) -> Affine3A {
        let axes = self.row.bay.axes() / BAY;
        Affine3A::from_scale_rotation_translation(axes, Quat::IDENTITY, self.row.bay.at) * local
    }
    fn point(&self, local: Vec3) -> Vec3 {
        self.row.bay.at + local * self.row.bay.axes() / BAY
    }
    /// How far a block's middle has come, `block` blocks after the latest that was handed on.
    fn along(&self, block: i64) -> f32 {
        line::center(self.beats / TIPS_PER_BLOCK as f64 - block as f64) as f32 * BAY
    }
    /// How many tools of the drum at `x` have met the block, and beats since the latest did, 0–1.
    fn meets(&self, x: f32) -> (i64, f32) {
        let met = met(self.beats, x);
        (met.floor() as i64, met.rem_euclid(1.0) as f32)
    }
    /// How far the drum at `x` has turned since a certain one of its tools met a block. Its atoms do not look the same from
    /// tool to tool, so it matters which.
    fn turned(&self, x: f32) -> f32 {
        met(self.beats, x).rem_euclid(TIPS as f64) as f32 * STEP
    }
}

/// How many tools of the drum at `x` have met a block when the belt has moved so many pitches. Tools meet a block at
/// its middle, and at whole pitches from there.
pub fn met(beats: f64, x: f32) -> f64 {
    beats + f64::from((line::center(0.0) as f32 * BAY - x) / PITCH)
}

/// A block on its way along the belt.
pub(super) struct OnBelt {
    /// Where its middle is, along the belt.
    x: f32,
    /// Half its size when it is finished.
    half: Vec3,
    /// The middle of its bottom.
    pose: Affine3A,
    paint: Paint,
    /// How high it is, and from where on along the belt it is one layer higher.
    top: f32,
    step: f32,
}

/// The atoms on top of a block.
static TOP: LazyLock<Facet> = LazyLock::new(|| Facet::new(1));

/// Places to look at in a mill.
pub mod sights {
    use glam::Vec3;

    use super::{
        BAY, DRUMS, HELD, LAYER, PAIR, PURE, ROLLERS, ROTORS, ROW, ROWS, SETTLING, SPACING, WORK, bound, met,
        placer,
    };

    /// Depth of the front row of tools.
    const FRONT: f32 = 0.5 * (ROWS - 1) as f32 * ROW;

    /// Where the front row of the drum of a pair that puts down atoms meets the block.
    pub fn placing(pair: usize) -> Vec3 {
        Vec3::new(placer(pair), WORK - LAYER, FRONT)
    }
    /// The same for the drum before it, which takes off hydrogen.
    pub fn pulling(pair: usize) -> Vec3 {
        placing(pair) + Vec3::new(-0.5 * PAIR, 0.5 * LAYER, 0.0)
    }
    /// The roller that feeds the drum of a pair, where the two meet.
    pub fn roller(pair: usize) -> Vec3 {
        Vec3::new(placer(pair), 0.5 * (ROLLERS + DRUMS), FRONT)
    }
    /// A molecule in the duct, on its way to the drums of a pair: the number of the tool that will take it, and its row.
    #[derive(Clone, Copy, Debug)]
    pub struct Molecule {
        pair: usize,
        tool: i64,
        row: i64,
    }

    impl Molecule {
        /// One on its way to a pair of drums near `pair` that is worth following, when the belt has moved by `pitches`:
        /// for the next half a beat it stays close to the window, high up, and out from behind the posts.
        pub fn find(pair: usize, pitches: f64) -> Self {
            /// How far it should be from the middle of a post, nm.
            const CLEAR: f32 = 7.0;
            /// How many tools ahead to look. The molecules for later ones are too far away.
            const TOOLS: i64 = 4;
            let of_pair = |pair: usize| {
                let next = met(pitches + 0.5, placer(pair)).ceil() as i64 + (HELD + SETTLING) as i64;
                let tools =
                    (next + 1..=next + TOOLS).flat_map(|tool| (0..ROWS as i64).map(move |row| (tool, row)));
                tools.map(move |(tool, row)| Self { pair, tool, row })
            };
            let worth = |molecule: &Self| {
                let at_worst = |at: Vec3| {
                    let post = ((at.x / BAY).rem_euclid(1.0) - 0.5).abs() * BAY;
                    let is_open = (8.0..11.0).contains(&at.y) && post > CLEAR;
                    if is_open { at.z } else { at.z - 100.0 }
                };
                [0.0, 0.25, 0.5]
                    .map(|later| at_worst(molecule.at(pitches + later)))
                    .into_iter()
                    .fold(f32::MAX, f32::min)
            };
            (pair - 1..=pair + 1)
                .flat_map(of_pair)
                .max_by(|a, b| worth(a).total_cmp(&worth(b)))
                .expect("there are always some")
        }
        /// Where it is then.
        pub fn at(&self, pitches: f64) -> Vec3 {
            let since = (met(pitches + 0.5, placer(self.pair)) - self.tool as f64) as f32;
            let seed = super::seed(self.tool, self.row, self.pair);
            bound(placer(self.pair), self.row as usize, since, seed, pitches.rem_euclid(1e5) as f32)
                .translation
                .into()
        }
    }

    /// The middle of the sorting rotors.
    pub fn rotors() -> Vec3 {
        Vec3::new(PURE - SPACING, 0.0, ROTORS[0])
    }
}

/// The axis of the roller that takes the hydrogen off the tools of the drum at `x`.
fn takeoff_axis(x: f32) -> Vec3 {
    let turn = GIVEN * STEP;
    Vec3::new(x, DRUMS + 0.5 * LAYER, 0.0) + (DRUM + POCKET + 0.16) * Vec3::new(turn.sin(), -turn.cos(), 0.0)
}

/// Where the outer end of a tool is, seen from the axis of its drum, and how it is turned, when the drum has turned by
/// `angle` since the tool was at the bottom. While it is at work, it keeps pace with the block and hangs upright.
fn tool_at(angle: f32) -> Affine3A {
    let [a, b, c, d] = SWIVEL;
    let loose = 1.0 - ramp(a, b, angle) * (1.0 - ramp(c, d, angle));
    let along = angle + (angle.sin() - angle) * loose;
    turned(angle * loose, DRUM * Vec3::new(along, -angle.cos(), 0.0))
}

/// A repeatable random number in 0–1.
pub(super) fn noise(seed: u32, stream: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9) ^ stream.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// Smooth wandering within the unit cube: two waves per axis, with periods that never line up.
pub(super) fn drift(seed: u32, beats: f32) -> Vec3 {
    let wave = |axis: u32| {
        let phase = |k: u32| noise(seed, 20 + axis * 4 + k);
        let rate = |k: u32| 0.14 + 0.24 * noise(seed, 40 + axis * 4 + k);
        0.6 * swing(rate(0) * beats + phase(0)) + 0.4 * swing(2.1 * rate(1) * beats + phase(1))
    };
    Vec3::new(wave(0), wave(1), wave(2))
}

/// Swings between −1 and 1 once in every unit of `t`: much like a sine, but there are thousands to work out.
fn swing(t: f32) -> f32 {
    let t = t - t.floor() - 0.5;
    16.0 * t * (0.5 - t.abs())
}

/// Smooth tumbling. A long molecule turns about an axis across it.
pub(super) fn tumble(seed: u32, beats: f32) -> Quat {
    let direction = |n: u32| noise(seed, 60 + n) - 0.5;
    let axis = Vec3::new(direction(0), direction(1), direction(2)).normalize_or(Vec3::Z);
    let spin = 0.6 + 1.4 * noise(seed, 63);
    let across = Quat::from_rotation_arc(Vec3::Z, axis);
    across * Quat::from_rotation_z(spin * beats + TAU * noise(seed, 64))
}

/// From `a` to `b`, always the same way round. (Taking the shorter way would flip things over whenever the other
/// way becomes the shorter one.)
fn blend(a: Quat, b: Quat, t: f32) -> Quat {
    Quat::from_vec4(Vec4::from(a).lerp(b.into(), t).normalize())
}

/// Turned about z, at `spot`.
fn turned(angle: f32, spot: Vec3) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_z(angle), spot)
}

/// A box from `min` to `max`, as a pose for the unit cube.
fn span(min: Vec3, max: Vec3) -> Affine3A {
    Affine3A::from_scale_rotation_translation(max - min, Quat::IDENTITY, 0.5 * (min + max))
}

/// Where the drum numbered `pair` is that puts down atoms, counted from the hatch.
pub fn placer(pair: usize) -> f32 {
    LAST - PAIR * pair as f32
}

impl<'w> Painter<'w> {
    /// The nine mills behind a chamber of the last stage. `work` says what the chamber makes.
    pub(super) fn mills(
        &mut self,
        place: Place,
        stretch: f32,
        feeders: f32,
        cycles: f64,
        work: &dyn Fn(i64) -> Work<'w>,
    ) {
        let factory = self.factory;
        for hatch in 0..super::RATIO * super::RATIO {
            let bay = place.feeder(hatch).flattened(stretch);
            let row = Row { hatch, bay, near: dissolution(feeders), feeders };
            self.halls(&row);
            if row.near >= 1.0 || !self.sees_mill(&row) {
                continue;
            }
            let made = factory.feeder(hatch, cycles);
            let is_front = hatch % super::RATIO == super::RATIO - 1;
            let mill = Mill { row: &row, beats: made * TIPS_PER_BLOCK as f64, number: bay.number, is_front };
            self.finished(&mill, made, &|block| factory.feeder_work(hatch, work, block, place.mirrored));
            self.belt(&mill);
            self.drums(&mill);
            self.sorting(&mill);
        }
    }

    /// The rooms with the sorting rotors alone, when so many beats have passed.
    pub(super) fn sort(&mut self, row: &Row, beats: f64) {
        self.halls(row);
        self.sorting(&Mill { row, beats, number: row.bay.number, is_front: true });
    }

    /// Whether anything in a mill is in view, or casts a shadow on what is.
    fn sees_mill(&self, row: &Row) -> bool {
        let half = 0.5 * Vec3::new(1.0 - INLET / BAY, HEIGHT, DEPTH);
        let center = Vec3::X * (0.5 - half.x);
        self.eye.sees_shade_of_box(row.bay.point(center), half * row.bay.axes().abs())
    }

    /// How far things at `x` in a mill are lost in haze.
    fn misty(&self, row: &Row, x: f32) -> f32 {
        let bay = row.bay(-x / BAY);
        let away = -bay.at.x / bay.axes().x;
        let small = dissolution(self.eye.pixels(bay.at, bay.scale));
        row.near.max(small.max(ramp(FADE[0], FADE[1], away)) * ramp(0.0, 1.0, -x / BAY))
    }

    /// The stretch of a mill that can be seen, nm. If that is none of it, the end that is nearest to the picture.
    fn in_view(&self, row: &Row) -> [f32; 2] {
        let Place { at, scale, .. } = row.bay;
        // Where the corners of the picture meet the front of the bay and its back.
        let ends = [0.5, -0.5].map(|side| at.z + side * scale * DEPTH);
        let across = self.eye.corners().map(|ray| {
            ends.map(|z| match (z < 0.0, ray.z < -1e-3) {
                (true, true) => ray.x * z / ray.z,
                (true, false) => ray.x.signum() * f32::INFINITY,
                (false, _) => 0.0,
            })
        });
        let reach = |pick: fn(f32, f32) -> f32| across.iter().flatten().copied().fold(0.0, pick);
        let place = |x: f32| (x - at.x) / row.bay.axes().x * BAY;
        let ends = [place(reach(f32::min)), place(reach(f32::max))];
        [ends[0].min(ends[1]), ends[0].max(ends[1])].map(|x| x.clamp(INLET, HANDED_ON))
    }

    /// Where along the mill the middle of the picture is, at the depth of `at`.
    fn looks_at(&self, mill: &Mill, at: Vec3) -> f32 {
        let (ray, z) = (Vec3::from(self.eye.axes.z_axis), mill.point(at).z);
        let bay = mill.row.bay;
        (ray.x * z / ray.z.min(-1e-3) - bay.at.x) / bay.axes().x * BAY
    }

    /// The rooms that a mill stands in.
    fn halls(&mut self, row: &Row) {
        self.shutter(row);
        let fixtures = &self.kits.fixtures;
        let [low, high] = self.in_view(row);
        let first = ((-0.5 * BAY - high).max(0.0) / BAY) as i32;
        let last = ((BAY - low) / BAY) as i32 + 1;
        let mut depths = std::iter::once(0).chain((first - 1).max(1)..=last);
        let lost = depths.find(|&depth| {
            let haze = self.misty(row, -BAY * depth as f32);
            if haze >= 1.0 && depth > 0 {
                return true;
            }
            let bay = Place { number: row.bay.number.wrapping_add(977 * depth as u32), ..row.bay(depth as f32) };
            self.out.draw(fixtures.frame, bay.frame().haze(if depth == 0 { 0.0 } else { haze }));
            self.out.draw(fixtures.room, bay.instance(slot::SHELL, Affine3A::IDENTITY).haze(haze));
            false
        });
        // What comes next: rooms that are lost in haze, or what is behind the inlet for the gas.
        if let Some(depth) = lost.or((!row.bay.mirrored).then_some(last + 1)) {
            self.rest(&row.bay, depth as f32);
        }
        if row.near < 1.0 {
            let table = Affine3A::from_translation(Vec3::ZERO);
            self.out.draw(fixtures.table, row.bay.instance(slot::TABLE, table).haze(row.near));
            let ledge = Affine3A::from_translation(Vec3::new(0.5, TABLE, 0.0));
            self.out.draw(fixtures.ledge, row.bay.instance(slot::LEDGE, ledge).haze(row.near));
        }
    }

    /// Draws a solid in a mill.
    fn solid(
        &mut self,
        mill: &Mill,
        mesh: crate::frame::MeshId,
        paint: Option<Paint>,
        number: u32,
        pose: Affine3A,
    ) {
        let haze = self.misty(mill.row, pose.translation.x);
        if haze >= 1.0 {
            return;
        }
        let number = mill.number.wrapping_mul(8191).wrapping_add(number);
        let instance = Instance::new(mill.put(pose)).tag(number);
        let instance = paint.map_or(instance, |paint| instance.paint(paint));
        let instance = instance.haze(haze);
        self.out.draw(mesh, instance);
    }

    /// Pixels that a nanometre covers at `at`.
    fn sharpness(&self, mill: &Mill, at: Vec3) -> f32 {
        self.eye.pixels(mill.point(at), mill.row.bay.scale / BAY)
    }

    /// Draws copies of a group of atoms, each with its number, where they are in view and big enough.
    fn group(
        &mut self,
        mill: &Mill,
        atoms: AtomsId,
        poses: impl IntoIterator<Item = (u32, Affine3A)>,
        jiggle: f32,
    ) {
        let radius = self.kits.reach[atoms.0 as usize] * mill.row.bay.scale / BAY;
        let instances: Vec<Instance> = poses
            .into_iter()
            .filter_map(|(number, pose)| {
                let haze = self.misty(mill.row, pose.translation.x);
                let pose = mill.put(pose);
                (haze < 1.0 && self.eye.sees(pose.translation.into(), radius)).then(|| {
                    let number = mill.number.wrapping_mul(8191).wrapping_add(number.wrapping_add(1009 * atoms.0));
                    Instance::of_atoms(pose, jiggle, number).haze(haze)
                })
            })
            .collect();
        self.gather(atoms, instances);
    }

    /// Draws molecules, each with its number. How large depends on how many pixels a nanometre covers.
    fn molecules(&mut self, mill: &Mill, atoms: AtomsId, sharp: f32, poses: Vec<(u32, Affine3A)>) {
        let size = Vec3::splat(ramp(MOLECULES_FROM[0], MOLECULES_FROM[1], sharp).max(1e-3));
        let grown = poses.into_iter().map(|(number, pose)| (number, pose * Affine3A::from_scale(size)));
        self.group(mill, atoms, grown, LOOSE);
    }

    /// Draws a machine part: its atoms from near, and a solid of the same shape from afar.
    fn part_of_mill(&mut self, mill: &Mill, part: Part, number: u32, pose: Affine3A) {
        match self.sharpness(mill, pose.translation.into()) {
            sharp if sharp >= ATOMS_FROM => self.group(mill, part.atoms, [(number, pose)], SOLID),
            sharp => self.solid(mill, part.meshes[usize::from(sharp < ROUGH_BELOW)], None, number, pose),
        }
    }

    /// The blocks on the belt, from thin plates to finished ones, and on the table.
    fn finished(&mut self, mill: &Mill, made: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let [low, high] = self.in_view(mill.row);
        let width = self.eye.pixels(mill.row.bay.at, mill.row.bay.scale);
        let slab = self.kits.mill.slab;
        let latest = made.floor() as i64;
        self.on_belt.clear();
        for block in latest.. {
            let x = mill.along(block);
            if x < low.max(if mill.is_front { FIRST } else { LAST - 3.0 * PAIR }) - HALF.x {
                break;
            }
            if x - HALF.x > high || (made - block as f64) > 1.0 {
                continue;
            }
            let Work::Cube { half, paint, .. } = work(block) else { continue };
            // Every block is as thick as the place it is for. If that is less than usual, the last drums do not reach it.
            let half = Vec3::new(HALF.x, half.y * super::RATIO as f32 * BAY, HALF.y);
            let wanted = (2.0 * half.y / LAYER).round().min(LAYERS as f32);
            // Drums that it has passed, and the one that it is passing.
            let rear = x - half.x;
            let layers = ((rear - FIRST - EDGE) / PAIR + 1.0).floor().clamp(0.0, wanted);
            let is_done = layers >= wanted;
            let (height, slope) = belt(x);
            let pose = turned(slope.atan(), Vec3::new(x, height, 0.0));
            let number = 100 + 4 * block.rem_euclid(1024) as u32;
            let thick = if is_done { 2.0 * half.y } else { layers * LAYER + 0.03 };
            if layers > 0.0 {
                let whole = span(Vec3::new(-half.x, 0.0, -half.z), Vec3::new(half.x, thick, half.z));
                self.solid(mill, slab, Some(paint), number, pose * whole);
            }
            let at = FIRST + EDGE + PAIR * layers - x;
            self.on_belt.push(OnBelt { x, half, pose, paint, top: thick, step: x + at });
            if self.heat > 0.0 && !is_done {
                self.warmth(mill, pose, half, at, thick, number);
            }
            if !is_done && at < half.x {
                let low = if layers > 0.0 { thick - 0.1 } else { 0.0 };
                let layer = span(Vec3::new(at, low, -half.z), Vec3::new(half.x, thick + LAYER, half.z));
                self.solid(mill, slab, Some(paint), number, pose * layer);
            }
            // On the table, a pusher takes over from the belt. It lets go before it gets to the ledge.
            let up = ramp(END, END + 1.2, rear) * (1.0 - ramp(0.78, 0.86, (made - block as f64) as f32));
            let near = mill.row.near;
            let bay = Place { number: mill.row.bay.number.wrapping_add(31), ..mill.row.bay };
            self.pusher(&bay, block.rem_euclid(4) as u32, Vec2::X * (rear / BAY), up, width, |part| {
                part.haze(near)
            });
        }
    }

    /// The heat of the bonds that were just made: at its strongest where the layer begins, `at` along the block, and
    /// spreading from there.
    fn warmth(&mut self, mill: &Mill, pose: Affine3A, half: Vec3, at: f32, thick: f32, number: u32) {
        const STRIPE: f32 = 1.3;
        let front = mill.put(pose);
        for n in 0..9 {
            let from = at - 0.4 + n as f32 * STRIPE;
            let (low, high) = (from.max(-half.x), (from + STRIPE).min(half.x));
            if low >= high {
                continue;
            }
            let hot = self.heat * (-(n as f32) * STRIPE / 4.5).exp();
            let deep = 0.35 + 0.5 * n as f32 * STRIPE;
            let skin = span(
                Vec3::new(low, (thick - deep).max(0.0), -half.z),
                Vec3::new(high, thick + LAYER + 0.02, half.z + 0.02),
            );
            let tag = mill.number.wrapping_mul(8191).wrapping_add(number);
            let haze = self.misty(mill.row, pose.translation.x);
            let skin = Instance::new(front * skin).tag(tag).paint(Paint::Skin).haze(haze).heat(hot);
            self.out.draw(self.kits.mill.slab, skin);
        }
    }

    /// The belt that carries them: plates on a rail, which go round behind the blocks and back to the start.
    fn belt(&mut self, mill: &Mill) {
        let [low, high] = self.in_view(mill.row);
        let (low, high) = (low.max(START), high.min(END));
        if low >= high {
            return;
        }
        let slab = self.kits.mill.slab;
        // Rails, in lengths of one bay so that they fade one by one.
        for part in (low / BAY).floor() as i32..=(high / BAY).ceil() as i32 {
            let (from, to) = ((part as f32 * BAY).max(START), ((part + 1) as f32 * BAY).min(END));
            if from >= to {
                continue;
            }
            for (lane, z) in [0.0, -BACK].into_iter().enumerate() {
                let (height, slope) = belt(0.5 * (from + to));
                let half = 0.5 * (to - from);
                let rail = span(Vec3::new(-half, -1.15, z - 0.9), Vec3::new(half, -0.6, z + 0.9));
                let pose = turned(slope.atan(), Vec3::new(0.5 * (from + to), height, 0.0)) * rail;
                self.solid(mill, slab, Some(Paint::Slate), 5000 + 2 * part.unsigned_abs() + lane as u32, pose);
            }
        }
        if self.sharpness(mill, Vec3::new(0.5 * (low + high), FLOOR, 0.0)) < 1.5 {
            return;
        }
        // Plates two pitches apart. One lap is a whole number of them.
        let bend = 0.5 * PI * BACK;
        let straight = END - START - BACK - PLATE.x;
        let lap = 2.0 * (straight + bend);
        let count = (lap / (2.0 * PITCH)).round();
        let gap = lap / count;
        let moved = (mill.beats * f64::from(PITCH)).rem_euclid(f64::from(lap)) as f32;
        for plate in 0..count as u32 {
            let along = (plate as f32 * gap + moved).rem_euclid(lap);
            let radius = 0.5 * BACK;
            let (x, z, turn) = match along {
                s if s < straight => (START + radius + s, 0.0, 0.0),
                s if s < straight + bend => {
                    let angle = (s - straight) / radius;
                    (START + radius + straight + radius * angle.sin(), radius * (angle.cos() - 1.0), angle)
                }
                s if s < 2.0 * straight + bend => (START + radius + 2.0 * straight + bend - s, -BACK, PI),
                s => {
                    let angle = (s - 2.0 * straight - bend) / radius;
                    (START + radius - radius * angle.sin(), -radius * (1.0 + angle.cos()), PI + angle)
                }
            };
            if !(low - 2.0..high + 2.0).contains(&x) {
                continue;
            }
            let (height, slope) = belt(x);
            let pose = Affine3A::from_rotation_translation(
                Quat::from_rotation_z(slope.atan()) * Quat::from_rotation_y(turn),
                Vec3::new(x, height - PLATE.y - 0.02, z),
            );
            let size = Affine3A::from_scale(2.0 * PLATE);
            self.solid(mill, slab, Some(Paint::Ivory), 7000 + plate, pose * size);
        }
    }

    /// The drums, the rollers that feed them, and the duct above.
    fn drums(&mut self, mill: &Mill) {
        /// Room between the floor of the duct and the axis of a roller.
        const CLEAR: f32 = 2.5;
        let [low, high] = self.in_view(mill.row);
        let kit = self.kits.mill;
        for pair in 0..LAYERS {
            let x = placer(pair);
            if x + PAIR < low || x - PAIR > high || (!mill.is_front && x < LAST - 2.0 * PAIR) {
                continue;
            }
            let number = 10 * pair as u32;
            self.drum(mill, x, DRUMS, number, [kit.tools.loaded, kit.tools.bare], CARRIED);
            let used = [kit.tools.open, kit.tools.used];
            self.drum(mill, x - 0.5 * PAIR, DRUMS + 0.5 * LAYER, number + 4, used, GIVEN);

            // The roller turns against the drum below it, pocket on tool: half a beat after another tool met the block.
            let roll = -0.5 * PI + 0.5 * STEP - mill.turned(x);
            let axis = Vec3::new(x, ROLLERS, 0.0);
            self.part_of_mill(mill, kit.roller, number + 8, turned(roll, axis));
            // Bearings on the back wall hold the drums and the roller. Those at the front are cut away, like the wall
            // they stand on.
            self.bearing(mill, x, [DRUMS, ROLLERS], number);
            self.bearing(mill, x - 0.5 * PAIR, [DRUMS + 0.5 * LAYER; 2], number + 4);

            // Between two rollers, the floor of the duct.
            let right = if pair == 0 { END } else { x + PAIR - CLEAR };
            self.floor(mill, x + CLEAR, right, 9000 + pair as u32);
            self.takeoff(mill, pair, number + 9);
        }
        self.supply(mill);
        // It begins behind the last room with sorted gas, and is closed at the hatch.
        self.floor(mill, START - 3.6, FIRST - CLEAR, 9998);
        let depth = 0.5 * DEPTH * BAY - 0.8;
        let lid = span(Vec3::new(END - 0.8, DUCT[0], -depth), Vec3::new(END, TALL, depth));
        self.solid(mill, kit.slab, Some(Paint::Ivory), 9999, lid);
    }

    /// What holds the journals of everything that turns at `x`, with its axis at one of these heights.
    fn bearing(&mut self, mill: &Mill, x: f32, heights: [f32; 2], number: u32) {
        const HALF: f32 = JOURNAL[1] + 0.45;
        let (wall, near) = (0.8 - 0.5 * DEPTH * BAY, -LONG - 0.5 * JOURNAL[0]);
        let block =
            span(Vec3::new(x - HALF, heights[0] - HALF, wall), Vec3::new(x + HALF, heights[1] + HALF, near));
        self.solid(mill, self.kits.mill.slab, Some(Paint::Slate), 30_000 + number, block);
    }

    /// A drum whose tools look like the first of `tools` until they have met the block, and then like the second for so many
    /// beats.
    fn drum(&mut self, mill: &Mill, x: f32, y: f32, number: u32, tools: [AtomsId; 2], beats: f32) {
        let kit = self.kits.mill;
        let axis = Vec3::new(x, y, 0.0);
        let (met, since) = mill.meets(x);
        let turn = -0.5 * PI + mill.turned(x);
        let sharp = self.sharpness(mill, axis);
        if sharp < ROUGH_BELOW {
            return self.solid(mill, kit.drum.meshes[1], None, number, turned(turn, axis));
        }
        // Row by row, solids turn into atoms, and then the drum itself: all at once, it would show.
        let as_atoms = |part: usize| sharp >= ATOMS_FROM * (1.0 + 0.04 * part as f32);
        for (row, z) in rows().enumerate().filter(|(row, _)| !as_atoms(*row)) {
            let pose = turned(turn, axis + Vec3::Z * z);
            self.solid(mill, kit.spikes, None, number + 1 + 1000 * (1 + row as u32), pose);
        }
        if as_atoms(ROWS) {
            self.group(mill, kit.drum.atoms, [(number, turned(turn, axis))], SOLID);
        } else {
            self.solid(mill, kit.drum.meshes[0], None, number, turned(turn, axis));
        }
        if !as_atoms(0) {
            return;
        }
        let front = ROWS - 1;
        let nearest = axis + Vec3::Z * front as f32 * 0.5 * ROW;
        // How much the tools there look as they were recorded: all of it, if they are close and in the middle of the view.
        let close = ramp(RECORDED_FROM, 1.3 * RECORDED_FROM, self.sharpness(mill, nearest));
        let aside = (self.looks_at(mill, nearest) - x).abs() / PAIR;
        let recorded = close * (1.0 - ramp(0.35, 0.45, aside));
        for tool in 0..TIPS as i64 {
            // Beats since it met the block. The tools on the other half of the drum have yet to meet it.
            let ago = since + tool as f32;
            // Numbered in the order in which they meet it, so that tools at work at the same time have numbers in a row.
            let (age, count) =
                if ago < CARRIED { (ago, met - tool) } else { (ago - TIPS as f32, met - tool + TIPS as i64) };
            let tag = number + 97 * count.rem_euclid(TIPS as i64) as u32;
            let pose = tool_at(age * STEP);
            for (row, z) in rows().enumerate().filter(|(row, _)| as_atoms(*row)) {
                let shift = Affine3A::from_translation(axis + Vec3::Z * z);
                let is_recorded = recorded > 0.0 && row == front;
                if !(is_recorded && self.at_work(mill, Vec3::new(x, y, z), (age, count), shift * pose, recorded)) {
                    let look = tools[usize::from(ago < beats)];
                    self.group(mill, look, [(tag + 11 * row as u32, shift * pose)], SOLID);
                }
                self.stem(mill, age * STEP, shift, 40_000 + tag + 11 * row as u32);
            }
        }
        if recorded > 0.0 && y > DRUMS {
            self.opened(mill, x);
        }
    }

    /// What holds a tool that does not point straight away from the axis: a short rod from its socket.
    fn stem(&mut self, mill: &Mill, angle: f32, shift: Affine3A, number: u32) {
        let from = SOCKET[0] * Vec3::new(angle.sin(), -angle.cos(), 0.0);
        let to = tool_at(angle).transform_point3(Vec3::Y * SOCKET[1]);
        let reach = (to - from).length();
        if reach < 0.12 {
            return;
        }
        let along = Quat::from_rotation_arc(Vec3::Y, (to - from) / reach);
        let size = Vec3::new(0.42, reach + 0.3, 0.42);
        let rod = Affine3A::from_scale_rotation_translation(size, along, 0.5 * (from + to));
        self.solid(mill, self.kits.mill.slab, Some(Paint::Slate), number, shift * rod);
    }

    /// Shows a tool as it was recorded, together with the surface under it. It is in row z of the drum with this `axis`, met
    /// the block `age` beats ago, and is the one numbered `count`. False if that is not when it is at work. Over the first
    /// part of its way down, and the last of its way up, it turns from the drawn tool, which is at `pose`, into the
    /// recorded one and back; and so it does as `recorded` goes from 0 to 1.
    fn at_work(
        &mut self,
        mill: &Mill,
        axis: Vec3,
        (age, count): (f32, i64),
        pose: Affine3A,
        recorded: f32,
    ) -> bool {
        let [x, y, z] = axis.to_array();
        // Around its lowest point, a tool on a drum hardly moves up or down. That is when the recorded one rests.
        const REST: f32 = 0.05;
        let name = if y > DRUMS { "abstract" } else { "place" };
        let Some(recording) = self.kits.lab.iter().find(|recording| recording.name == name) else { return false };
        let rise = DRUM * (1.0 - ((age.abs() - REST).max(0.0) * STEP).cos());
        let dwell = (age + REST) / (2.0 * REST);
        let Some(moment) = recording.moment(rise, age < 0.0, dwell) else { return false };
        let Some((site, paint)) = self.site(x, z, age) else { return false };
        let atoms = recording.atoms[count.rem_euclid(3) as usize];
        let share = recorded * (1.0 - ramp(0.6 * recording.height(), recording.height(), rise));
        let instead = (site.inverse() * pose, share);
        self.out.atom_updates.push((atoms, recording.atoms_at(moment, paint, Some(instead))));
        self.hole(mill, site);
        // The recording trembles by itself.
        self.group(mill, atoms, [(1, site)], 0.0);
        true
    }

    /// The places in the front row where hydrogen has been taken off by the drum at `x`, and nothing put down yet.
    fn opened(&mut self, mill: &Mill, x: f32) {
        let Some(recording) = self.kits.lab.iter().find(|recording| recording.name == "abstract") else { return };
        let (_, since) = mill.meets(x);
        let z = 0.5 * (ROWS - 1) as f32 * ROW;
        // From where the recording ends to where the next one begins.
        let first = (0..)
            .map(|n| since + n as f32)
            .find(|age| recording.moment(DRUM * (1.0 - (age * STEP).cos()), false, 0.0).is_none());
        let Some(first) = first else { return };
        for age in (0..TIPS_PER_BLOCK)
            .map(|n| first + n as f32)
            .take_while(|age| *age < 0.5 * TIPS_PER_BLOCK as f32 - 0.70)
        {
            if let Some((site, paint)) = self.site(x, z, age) {
                self.hole(mill, site);
                self.gather(recording.after, [Instance::of_atoms(mill.put(site), SOLID, 2).paint(paint)]);
            }
        }
    }

    /// Where a surface carbon is that a tool in row `z` of the drum at `x` met `age` beats ago, and the paint of its
    /// block. None between two blocks.
    fn site(&self, x: f32, z: f32, age: f32) -> Option<(Affine3A, Paint)> {
        let at = x + age * PITCH;
        let block = self.on_belt.iter().find(|block| (at - block.x).abs() < block.half.x - PATCH)?;
        // The atom that is nearest to where the tool comes down.
        let corner = Vec2::new(block.half.x, block.half.z);
        let wanted = Vec2::new(at - block.x, z) - corner;
        let cell = TOP.cell;
        let near = |atom: &Vec2| {
            let away = Vec2::new(wanted.y, wanted.x) - *atom;
            *atom + cell * (away / cell).round()
        };
        let spots = TOP.atoms.iter().filter(|atom| atom.hydrogen).map(|atom| near(&atom.at));
        let gap = |spot: &Vec2| spot.distance(Vec2::new(wanted.y, wanted.x));
        let spot = spots.min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
        // It stays in the layer that the drum came down on, also when the next one has covered it.
        let top = block.top + if x > block.step { LAYER } else { 0.0 };
        let on_block = Vec3::new(spot.y + corner.x, top - SUNK, spot.x + corner.y);
        Some((block.pose * Affine3A::from_translation(on_block), block.paint))
    }

    /// Leaves room for recorded atoms in the top of a block.
    fn hole(&mut self, mill: &Mill, site: Affine3A) {
        if self.out.holes.len() < crate::Frame::MOST_HOLES {
            self.out.holes.push((mill.point(site.transform_point3(Vec3::Y * SUNK)), PATCH));
        }
    }

    /// The roller beside the first drum of a pair. It takes the hydrogen off the tools and carries it into a housing, from
    /// where it leaves through the back.
    fn takeoff(&mut self, mill: &Mill, pair: usize, number: u32) {
        /// How much of the roller is under the housing, and how wide that is, nm.
        const HOUSING: [f32; 2] = [-0.9, -3.0];
        let drum = placer(pair) - 0.5 * PAIR;
        let axis = takeoff_axis(drum);
        // Where tools and pockets meet, seen from the roller. It turns the other way than the drum.
        let meeting = GIVEN * STEP + 0.5 * PI;
        let (tool, since) = mill.meets(drum + GIVEN * PITCH);
        let kit = self.kits.mill;
        let roll = meeting - mill.turned(drum + GIVEN * PITCH);
        self.part_of_mill(mill, kit.roller, number, turned(roll, axis));
        self.bearing(mill, axis.x, [axis.y; 2], number);
        let (wall, front) = (0.8 - 0.5 * DEPTH * BAY, LONG + 0.3);
        let half = DRUM - 0.02;
        let housing = span(
            Vec3::new(axis.x + HOUSING[1], axis.y - half, wall),
            Vec3::new(axis.x + HOUSING[0], axis.y + half, front),
        );
        self.solid(mill, kit.slab, Some(Paint::Slate), 31_000 + number, housing);

        let sharp = self.sharpness(mill, axis);
        if !mill.is_front || sharp <= MOLECULES_FROM[0] {
            return;
        }
        // Half a turn takes them well into the housing.
        let poses: Vec<_> = (0..=TIPS as i64 / 2)
            .flat_map(|n| rows().enumerate().map(move |(row, z)| (n, row, z)))
            .map(|(n, row, z)| {
                let angle = meeting - (since + n as f32) * STEP;
                let at = axis + POCKET * Vec3::new(angle.cos(), angle.sin(), 0.0) + Vec3::Z * z;
                (700_000 + seed(tool - n, row as i64, pair), Affine3A::from_translation(at))
            })
            .collect();
        self.molecules(mill, kit.hydrogen, sharp, poses);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_drum_finds_the_block_at_its_height() {
        for pair in 0..LAYERS {
            let done = (LAYERS - 1 - pair) as f32 * LAYER;
            let top = belt(placer(pair)).0 + done;
            assert!((top - (WORK - LAYER)).abs() < 0.02, "drum {pair}: {top} instead of {}", WORK - LAYER);
        }
    }

    /// It has room between the block, the duct and the next drum, and takes each hydrogen where the tool holds it.
    #[test]
    fn the_takeoff_roller_fits_and_meets_the_tools() {
        const HYDROGEN: f32 = 0.106;
        let drum = Vec3::new(placer(7) - 0.5 * PAIR, DRUMS + 0.5 * LAYER, 0.0);
        let axis = takeoff_axis(drum.x);
        assert!(axis.y - DRUM > WORK + 0.2, "{} nm above the block", axis.y - DRUM - WORK);
        assert!(
            axis.y + DRUM < DUCT[0] - DUCT[1] - 0.1,
            "{} nm below the duct",
            DUCT[0] - DUCT[1] - axis.y - DRUM
        );
        assert!(axis.x - 3.0 > placer(8) + DRUM + 1.0);
        let held = drum + Vec3::from(tool_at(GIVEN * STEP).translation) * (1.0 + HYDROGEN / DRUM);
        let pocket = axis + (drum - axis).normalize() * POCKET;
        assert!(held.distance(pocket) < 0.1, "{held} {pocket}");
    }
}
