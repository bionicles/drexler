//! The oven at the end of the recycler, where damaged blocks turn back into molecules.
//!
//! Section through the transfer shaft and the edge of the sapphire window.
//! Lengths are in chambers of the first press unless marked otherwise.

use apm_core::recycle;
use apm_geom::{
    Paint,
    machines::{DEPTH, HEIGHT, TABLE},
    mill::{BAY, ROTORS, TALL},
};
use glam::{Affine3A, DVec3, Quat, Vec3};

mod apart;

use super::{
    Bars, Factory, Framework, Kits, LANE, MIRROR, Moment, Painter, Place, QUEUE, QUEUED, RATIO, Row, WORKS_AT,
    Work, check, long,
    mills::{self, noise},
};
use crate::{
    ease::ramp,
    factory::Eye,
    frame::{Frame, Instance},
    journey::{Eyepoint, WORKS},
    library::ProductKit,
    shot::Shot,
};

// Section specified in recycle::furnace. Promat (2024), microporous panels,
// https://media.promat.com/pd55949/original/143939729/microporous-products_brochure_en.pdf
// The cold cover uses the same sheet thickness as the liner. It is outside
// the fixed-temperature boundary of the heat calculation.
const METRE: f64 = 1e9 / WORKS;
const LINER: f64 = 0.002 * METRE;
const INSULATION: f64 = 0.10 * METRE;
const GLASS: f64 = 0.05 * METRE;
/// Distance along the shaft, including the cold cover.
pub const THICK: f64 = LINER + INSULATION + LINER;
const INSIDE: f64 = recycle::DEPTH * METRE;
/// Between the rows of blocks and the wall.
const GAP: f64 = 9.0;
/// Where the row that we follow comes out of the wall.
pub const PORT: DVec3 = DVec3::new(-0.5 - GAP - THICK, 0.0, 0.0);
/// Stripes in which the wall is drawn, each as warm as it would be: evenly from cold to hot.
const STRIPES: usize = 28;
/// Waiting places between the shelf and the lock, excluding the lock itself.
const COLD: i64 = (GAP / QUEUE as f64) as i64;
const LOCK: f32 = -WORKS_AT - 0.5 - GAP as f32;

// Give the lock half a cycle's lead. The shelf never pauses for a door.
const LEAD: f32 = 0.5;

/// The lock holds one piece. Empty it in the first half of a step,
/// refill it in the second. The rest of each half is for the doors.
fn index(pitch: i64, phase: f32) -> f32 {
    let t = phase - if pitch < 0 { 0.5 } else { 0.0 };
    let step = pitch as f32 + ramp(0.1, 0.4, t).clamp(0.0, 1.0);
    if pitch >= -1 {
        return step;
    }
    // Spread the pause across the gaps. At the shelf match its speed
    // and position. At the last waiting place follow the inlet door.
    let incoming = pitch as f32 + phase - LEAD;
    let buffer = COLD as f32;
    let share = ((buffer + incoming) / (buffer - 1.0 - LEAD)).clamp(0.0, 1.0);
    incoming + (step - incoming) * share
}

fn door(phase: f32, inlet: bool) -> f32 {
    let t = phase - if inlet { 0.5 } else { 0.0 };
    (ramp(0.0, 0.1, t) * (1.0 - ramp(0.4, 0.5, t))).clamp(0.0, 1.0)
}

/// A sensitivity example. Vary time by up to one third about the clock
/// for this thickness. Pair fast and slow specimens so the mean is unchanged.
/// Gaebel et al. (2011), https://arxiv.org/abs/1104.5075 fig. 4, show
/// differences in air. The size of the spread in oxygen is unknown.
fn duration(seed: u32) -> f64 {
    let spread = f64::from(noise(seed / 2, 1)) / 3.0;
    if seed.is_multiple_of(2) { 1.0 - spread } else { 1.0 + spread }
}

/// Seconds until the two nearest faces meet at the mean speed.
pub fn lifetime(half: Vec3) -> f64 {
    f64::from(half.min_element()) / METRE / recycle::burns(recycle::OVEN)
}

/// The row of blocks is drawn while they are more than so many pixels apart, and is quite clear from twice as many on.
const THINNEST: f32 = 3.0;
/// Molecules are drawn from so many pixels a nanometre on.
const NANOMETRE: f32 = 6.0;
/// How red things look at the temperature inside: a dull red.
const RED: f32 = 0.52;

/// The upper corner, at the front, of the block that we follow, seen from the port: in front of the others.
const CORNER: DVec3 = DVec3::new(-5.0, 0.34, 1.0);
/// A view of the whole block, nanometres.
pub const BLOCK: Shot = nanometres(Vec3::new(640.0, 435.0, 307.0), [22.0, 30.0], [12.0, 16.0]);
/// A view of its corner, nanometres.
pub const ATOMS: [Shot; 2] = [
    nanometres(Vec3::new(3.8, 2.5, 1.8), [26.0, 32.0], [16.0, 20.0]),
    nanometres(Vec3::new(3.0, 2.0, 1.5), [36.0, 42.0], [22.0, 26.0]),
];
/// A view of the sorting rotors.
pub const WHEELS: Shot = nanometres(Vec3::new(28.0, 12.0, 9.0), [10.0, 20.0], [5.0, 8.0]);
/// Where the sorting rotors are, seen from the port: on the cold side of the wall, below the row.
const SORTER: DVec3 = DVec3::new(THICK + 3.0, -1.6, 0.0);

const fn nanometres(half: Vec3, yaw: [f32; 2], pitch: [f32; 2]) -> Shot {
    let unit = 1.0 / WORKS as f32;
    Shot::new(Vec3::ZERO, Vec3::new(half.x * unit, half.y * unit, half.z * unit), yaw, pitch)
}

/// Where that corner is.
pub fn corner() -> DVec3 {
    PORT + CORNER
}
/// Where the middle of that block is, if half its size is this.
pub fn middle(half: Vec3) -> DVec3 {
    corner() - half.as_dvec3()
}
/// How much the row in the wall blurs as we rush past it, seen from a place so far from the port.
pub fn blur(from_port: f64) -> f32 {
    // It sets in as soon as we leave the corridor, and lasts until we are nearly there.
    let from = |ends: [f64; 2]| ramp(ends[0] as f32, ends[1] as f32, from_port as f32);
    from([1.0, 4.0]) * (1.0 - from([THICK - 2.0, THICK + 1.0]))
}

/// Where the rotors are that we look at.
pub fn wheels() -> DVec3 {
    PORT + SORTER + DVec3::Z * f64::from(ROTORS[0]) / WORKS
}

/// Where the clean gas meets the first tools behind them.
pub fn tools() -> DVec3 {
    wheels() + DVec3::X * f64::from(mills::sights::first_roller().x - mills::sights::rotors().x) / WORKS
}

/// What is in the oven.
#[derive(Clone, Copy, Debug)]
pub struct Batch {
    /// The kind of block.
    pub paint: Paint,
    /// Half its size, in units of the chamber that puts it down.
    pub half: Vec3,
    /// How far the corner of the block that we follow has worn away, 0–1, while we see its atoms.
    pub worn: f32,
    /// How much of its thickness is left, once we see all of it again.
    pub left: f32,
    /// Seconds on the hot tray.
    pub elapsed: f64,
    /// How much the row blurs as we pass it, 0–1.
    pub blur: f32,
}

/// Numbers for the tags of things here, apart from those in the factory.
const NUMBERS: u32 = 9_000_000;

impl Factory {
    /// Draws the oven behind the recycler, and what is on the way to it and from it. `from`: where the eye is.
    pub fn draw_oven(
        &self,
        kits: &Kits,
        product: &ProductKit,
        batch: Batch,
        moment: &Moment,
        (from, eye): (Eyepoint, Eye),
        out: &mut Frame,
    ) {
        let mut painter = Painter::new(self, kits, product, moment, eye, out);
        painter.wall_of_oven(&from, moment.stages);
        painter.conveyor(&from, self.hero_cycles(moment.cycles, moment.stages as u32) - QUEUED, &batch);
        let place = around(&from, corner(), 1.0);
        let block = apart::Piece { left: batch.left, ..apart::block(batch.half, batch.paint, -batch.half) };
        if batch.left > 0.0 {
            // Single atoms do not glow, so this fades as we get close to them.
            let near = painter.eye.pixels(place.at, place.scale / WORKS as f32);
            let red = RED * (1.0 - ramp(0.5, NANOMETRE, near));
            painter.corner(&place, &block, batch.worn, &|part| part.heat(red));
            painter.gas(&from);
        }
        painter.sorter(&from, self.hero_cycles(moment.cycles, self.deepest() + 1), &batch);
        painter.finish();
    }
}

/// The surroundings of `point`, for drawing things in units of `size`.
fn around(from: &Eyepoint, point: DVec3, size: f64) -> Place {
    Place {
        at: MIRROR * from.sees(point),
        scale: from.size(size),
        mirrored: true,
        stretch: 1.0,
        number: 0,
        is_behind: false,
        floor: 0,
    }
}

impl<'w> Painter<'w> {
    /// Draws a box from `low` to `high` in `place`.
    fn slab(
        &mut self,
        place: &Place,
        low: Vec3,
        high: Vec3,
        number: u32,
        look: impl FnOnce(Instance) -> Instance,
    ) {
        let pose = Affine3A::from_scale_rotation_translation(high - low, Quat::IDENTITY, 0.5 * (low + high));
        let (center, half) = (place.point(0.5 * (low + high)), 0.5 * (high - low) * place.scale);
        if self.eye.sees_box(center, half) {
            self.out.draw(self.kits.mill.slab, look(Instance::new(place.put(pose)).tag(NUMBERS + number)));
        }
    }

    /// The wall, cut open at the window, and the far side of the oven.
    fn wall_of_oven(&mut self, from: &Eyepoint, stages: i32) {
        let port = around(from, PORT, 1.0);
        let (thick, inside) = (THICK as f32, INSIDE as f32);
        let front = 0.5 * DEPTH;
        // As much of it as the picture shows, and some more. It is as tall as the factory.
        let whole = 0.5 * HEIGHT * (RATIO as f32).powi(stages);
        let tall = 2.0 * self.eye.tan_half.y * port.point(Vec3::ZERO).length() / port.scale + 100.0;
        let middle = -port.at.y / port.scale;
        let deep = -(3.0 * tall).clamp(60.0, 0.5 * inside);
        // The way of the blocks is never thinner than this, pixels: thinner lines break up into dashes.
        const THIN: f32 = 3.0;
        let pixels = self.eye.pixels(port.at.with_x(0.0), port.scale);
        let half = 0.5 * HEIGHT.max(THIN / pixels);
        // Above and below it.
        let sides = [[half, (middle + tall).min(whole)], [(middle - tall).max(-whole), -half]];
        // The sight glass sits flush with the hot face. Leave a recess on
        // the cold side. The transfer shaft passes below it.
        let glass = GLASS as f32;
        let sill = glass * 0.15;
        let lintel = sill + glass;
        let skin = LINER as f32;
        let mut layer = |a, b, paint, heat| {
            let mut strip = |y0, y1, z| {
                if y1 > y0 && z > deep {
                    self.slab(&port, Vec3::new(a, y0, deep), Vec3::new(b, y1, z), 1, |slab| {
                        slab.paint(paint).heat(heat)
                    });
                }
            };
            strip(sides[1][0], -half, front);
            strip(-half, half, -front);
            strip(half, sides[0][1].min(sill), front);
            strip(sill, lintel, front - glass);
            strip(lintel, sides[0][1], front);
        };
        layer(0.0, skin, Paint::Coral, RED);
        for i in 0..STRIPES {
            let at = |n| skin + INSULATION as f32 * n as f32 / STRIPES as f32;
            layer(at(i), at(i + 1), Paint::Ivory, RED * (1.0 - (i as f32 + 0.5) / STRIPES as f32));
        }
        layer(thick - skin, thick, Paint::Slate, 0.0);
        // Sapphire is clear: the glow of the oven shines through it, and fades on its way.
        for i in 0..STRIPES {
            let share = |n: usize| n as f32 / STRIPES as f32;
            let [low, high] = [share(i), share(i + 1)].map(|at| at * glass);
            self.slab(&port, Vec3::new(low, sill, front - glass), Vec3::new(high, lintel, front), 2, |slab| {
                slab.paint(Paint::Floor).heat(RED * (0.55 - 0.45 * share(i)))
            });
        }
        // Section through the separate exhaust below the feed. Keep the
        // two passages distinguishable at wall scale. Conversion and
        // cooling between the exhaust and the mills are off screen.
        let y = (SORTER.y as f32).min(-4.0 * half);
        let edge = front + 0.1 * half;
        self.slab(&port, Vec3::new(0.0, y - half, front), Vec3::new(thick, y + half, edge), 7, |s| {
            s.paint(Paint::Slate)
        });
        for i in 0..STRIPES {
            let a = i as f32 / STRIPES as f32;
            let b = (i + 1) as f32 / STRIPES as f32;
            self.slab(
                &port,
                Vec3::new(a * thick, y - 0.6 * half, edge),
                Vec3::new(b * thick, y + 0.6 * half, edge + 0.05 * half),
                8,
                |s| s.paint(Paint::Ivory).heat(RED * (1.0 - a)),
            );
        }
        // The far side of the oven, which glows. The gas in between cannot be seen. In the corner next to us, it is darker.
        let back = deep;
        let reach = (1.2 * tall).min(inside);
        for stripe in 0..STRIPES {
            let share = |n: usize| n as f32 / STRIPES as f32;
            let left = if stripe + 1 == STRIPES { -inside } else { 5.0 - reach * share(stripe + 1) };
            let (low, high) =
                (Vec3::new(left, -inside, back - 2.0), Vec3::new(5.0 - reach * share(stripe), inside, back - 1.0));
            let warm = RED + 0.3 * ramp(0.0, 1.0, share(stripe));
            self.slab(&port, low, high, 3, |slab| slab.paint(Paint::Slate).heat(warm));
        }
        // What holds everything between the rows and the wall. The rooms of the wheels stand in front of it and its bars.
        let behind = SORTER.z as f32 - 0.6 * DEPTH * BAY / WORKS as f32 - super::STANDS_OUT;
        for [low, high] in sides.into_iter().filter(|[low, high]| low < high) {
            let (low, high) = (Vec3::new(thick, low, deep), Vec3::new(thick + GAP as f32, high, behind));
            self.slab(&port, low, high, 4, |slab| slab.haze(1.0));
            let ends = [low.with_z(high.z), high + Vec3::Z * super::STANDS_OUT].map(|end| port.point(end));
            let (low, high) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
            // Bars begin with ones that are far smaller than a bay, for the picture gets very narrow on its way through.
            const FINEST: f32 = 1.0 / 729.0;
            let middle = port.point(Vec3::X * (thick + 0.5 * GAP as f32));
            for (bars, middle, pitch) in [(Bars::Posts, middle.x, 1.0), (Bars::Beams, middle.y, HEIGHT)] {
                let (pitch, tag) = (FINEST * pitch * port.scale, NUMBERS + 6 + bars as u32);
                self.framework(Framework { bars, middle, pitch, low, high, sparse: 1.0, share: 1.0, tag });
            }
        }
    }

    /// The row of blocks that we follow: from the end of the stockroom through the wall, and into the oven.
    fn conveyor(&mut self, from: &Eyepoint, made: f64, batch: &Batch) {
        let row = around(from, DVec3::X * f64::from(WORKS_AT), 1.0);
        let port = around(from, PORT, 1.0);
        let pixels = self.eye.pixels(row.at.with_x(0.0), row.scale);
        if pixels < THINNEST {
            return;
        }
        let fade = 1.0 - ramp(THINNEST, 2.0 * THINNEST, pixels);
        // The stretch that can be seen, from the middle of the first bay.
        let distance = row.at.with_x(0.0).length() / row.scale + QUEUE;
        let reach = 1.3 * self.eye.tan_half.x * distance + 2.0;
        let middle = row.at.x / row.scale;
        let (near, far) = (middle + reach, middle - reach);
        let to_port = (PORT.x - f64::from(WORKS_AT)) as f32;
        let bays = [far.max(to_port), near.min(-WORKS_AT - 0.5)];
        if bays[0] < bays[1] {
            let floor = Vec3::new(bays[0], TABLE - 0.02, LANE - 0.12);
            self.slab(&row, floor, Vec3::new(bays[1], TABLE, LANE + 0.12), 5, |slab| slab.paint(Paint::Slate));
        }
        // The corridor from the last of the shared rooms to the wall.
        let haze = self.eye.least.dissolution(pixels);
        let bays = if haze < 1.0 { GAP as usize } else { 0 };
        for depth in (1..=bays).map(|bay| super::STOCK_BAYS + bay) {
            let room = Place { number: NUMBERS + depth as u32, ..row }.beyond(depth as f32);
            self.out.draw(self.kits.fixtures.frame, room.frame().haze(haze));
            self.out.draw(
                self.kits.fixtures.shell[1],
                room.instance(super::slot::SHELL, Affine3A::IDENTITY).haze(haze),
            );
        }
        // Both blades open upwards. Their thickness fits the gap between blocks.
        let gap = QUEUE - 2.0 * batch.half.x;
        let lead = LOCK + LEAD * QUEUE;
        let (front, first) = check::waiting(self.worn, made, lead).next().unwrap();
        // Both doors stay shut through the time lapse on the hot tray.
        let phase = if batch.elapsed > 0.0 { 0.0 } else { ((lead - first) / QUEUE).clamp(0.0, 1.0) };
        for (i, inlet) in [false, true].into_iter().enumerate() {
            let x = LOCK + if inlet { 0.5 * QUEUE } else { -0.5 * QUEUE };
            let y = TABLE + (2.0 * batch.half.y + gap) * door(phase, inlet);
            let low = Vec3::new(x - gap * 0.25, y, LANE - 0.15);
            self.slab(&row, low, low + Vec3::new(gap * 0.5, 0.5 * HEIGHT - TABLE, 0.30), 20 + i as u32, |slab| {
                slab.paint(Paint::Coral)
            });
        }
        let block = apart::block(batch.half, batch.paint, Vec3::ZERO);
        // At full speed, single blocks cannot be told apart: there is only the paint of their nine rows of pieces.
        if batch.blur > 0.95 {
            let [from, to] = [far, near].map(|x| x.clamp(to_port, -WORKS_AT - 0.5));
            let warm = RED * ramp(THICK as f32, 0.0, 0.5 * (from + to) - to_port);
            let piece = 2.0 * batch.half / 3.0;
            for (y, z) in (0..3).flat_map(|y| (0..3).map(move |z| (y, z))) {
                let low = Vec3::new(from, TABLE + piece.y * y as f32, LANE + piece.z * (z as f32 - 1.5));
                let high = (low + piece).with_x(to);
                if let (Work::Cube { paint, .. }, true) = (block.work.contents(3 * (y + 3 * z)), from < to) {
                    self.slab(&row, low, high, 99, |slab| slab.paint(paint).heat(warm));
                }
            }
            return;
        }
        // Index from the lock. Skip invisible pitches along the shaft.
        let start = (((LOCK - near) / QUEUE).floor() as i64 - 1).max(-COLD);
        let end = ((LOCK - far.max(to_port)) / QUEUE).ceil() as i64 + 1;
        for i in start..=end {
            let Some(whole) = block.work.lump(self.kits.cubes(0.0)) else { continue };
            let number = front + i * check::FAILS;
            let x = LOCK - index(i, phase) * QUEUE;
            if x >= -WORKS_AT - 0.5 {
                continue;
            }
            if x < to_port {
                break;
            }
            let seed = number.div_euclid(check::FAILS).rem_euclid(1 << 20) as u32;
            let warm = RED * ramp(THICK as f32, 0.0, x - to_port);
            let center = Vec3::new(x, TABLE + whole.half.y, LANE);
            let look = |slab: Instance| slab.heat(warm).fade(fade);
            let length = Vec3::new(self::long(batch.blur), 1.0, 1.0);
            let pose =
                Affine3A::from_translation(center - whole.center) * Affine3A::from_scale(length) * whole.home;
            let slab = Instance::new(row.put(pose)).tag(NUMBERS + 100 + seed % 4096);
            whole.draw(self.out, look(slab.seams(1.0 - batch.blur)));
        }

        // A tray of the same batch behind the specimen. Slots stay empty
        // once their blocks have gone. The camera skips loading the tray.
        let elapsed = batch.elapsed;
        let spacing = 2.0 * batch.half.length();
        let width = apart::runner(batch.half);
        let watched = CORNER.as_vec3() - batch.half;
        for (i, y, z) in [(39, TABLE, LANE), (40, watched.y - batch.half.y, watched.z)] {
            self.slab(
                &port,
                Vec3::new(CORNER.x as f32 - reach - spacing, y - width, z - width),
                Vec3::new(0.0, y, z + width),
                i,
                |s| s.paint(Paint::Slate).heat(RED),
            );
        }
        let n = ((-CORNER.x as f32 + reach) / spacing).ceil() as u32;
        for seed in 0..n {
            let center = Vec3::new(-batch.half.x - (seed as f32 + 0.5) * spacing, TABLE + batch.half.y, LANE);
            if !self.eye.sees(port.point(center), 0.5 * spacing * port.scale) {
                continue;
            }
            let left = (1.0 - elapsed / (lifetime(batch.half) * duration(seed))) as f32;
            if left <= 0.0 {
                continue;
            }
            let piece = apart::Piece { center, left, number: seed + 100, ..block };
            self.whole(&port, &piece, &|slab| slab.heat(RED).fade(fade));
        }
    }

    /// The gas around the corner that we look at: oxygen, and what has burnt already. There would be far less of it: at
    /// this temperature, a molecule has a cube five nanometres wide to itself.
    fn gas(&mut self, from: &Eyepoint) {
        let place = around(from, corner(), 1.0 / WORKS);
        // It fades before we could see that there is only so much of it.
        let across = 2.0 * self.eye.tan_half * place.at.length() / place.scale;
        let large = 1.0 - ramp(12.0, 20.0, across.min_element());
        if large <= 0.0 {
            return;
        }
        /// So many of each, in a box around the corner, nm.
        const COUNT: [u32; 2] = [14, 6];
        const ROOM: Vec3 = Vec3::new(9.0, 6.0, 5.0);
        /// How far they stay away from the block.
        const AWAY: f32 = 0.45;
        let clock = self.out.jiggle_clock;
        for (kind, atoms) in [self.kits.mill.oxygen, self.kits.mill.impurities[0]].into_iter().enumerate() {
            let gas = (0..COUNT[kind]).filter_map(|n| {
                let seed = 1000 * kind as u32 + n;
                let home = Vec3::from_array([6, 7, 8].map(|stream| 2.0 * noise(seed, stream) - 1.0)) * ROOM;
                let at = home + 1.6 * mills::drift(seed, 9.0 * clock);
                let pose = Affine3A::from_scale_rotation_translation(
                    Vec3::splat(large),
                    mills::tumble(seed, 14.0 * clock),
                    at,
                );
                // As far as it may wander, it must not get into the block.
                (home.max_element() > 1.6 + AWAY)
                    .then(|| Instance::of_atoms(place.put(pose), 0.0, NUMBERS + 5000 + seed))
            });
            let gas: Vec<Instance> = gas.collect();
            self.gather(atoms, gas);
        }
    }

    /// Mills that take in the cooled gas. Their rotors sort it, and what comes out goes on to their tools: they make blocks of
    /// the same kind as those that went into the oven.
    fn sorter(&mut self, from: &Eyepoint, made: f64, batch: &Batch) {
        // The rotors stand where they do in a mill, so the mill's first bay is far to the right of them.
        let shift = DVec3::X * f64::from(mills::sights::rotors().x) / WORKS;
        /// From how many pixels on they are drawn, and how far to either side there is anything to be seen, in bays.
        const SEEN: f32 = 6.0;
        const REACH: f32 = 8.0;
        let size = self.eye.pixels(MIRROR * from.sees(wheels()), from.size(2.0 * f64::from(TALL) / WORKS));
        if size < SEEN {
            return;
        }
        // One above the other, as in the mills.
        for level in -4i32..=4 {
            let up = DVec3::Y * f64::from(level as f32 * HEIGHT * BAY) / WORKS;
            let number = NUMBERS + 100 * level.unsigned_abs() + u32::from(level < 0);
            let bay = Place { number, ..around(from, PORT + SORTER + up - shift, f64::from(BAY) / WORKS) };
            let middle = MIRROR * from.sees(wheels() + up);
            if self.eye.sees_box(middle, Vec3::new(REACH, 0.5 * HEIGHT, 0.5 * DEPTH) * bay.scale) {
                let feeders = self.eye.pixels(middle, bay.scale);
                let row = Row { hatch: 0, bay, near: self.eye.least.dissolution(feeders), feeders };
                self.mill(&row, None, made + 0.37 * f64::from(level), &|_| {
                    apart::block(batch.half, batch.paint, Vec3::ZERO).work
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apm_core::twin::stock;

    #[test]
    fn drawn_section_has_the_heat_loss_of_the_furnace() {
        // Fourier resistances per square metre. Sapphire at the design
        // temperature, Kyocera fig. 2, germany.kyocera.com/products/fc/product/pdf/s_c_sapphire.pdf
        let [_, h, w] = apm_core::Factory::demo().chamber;
        let area = 2.0 * (h * w + (h + w) * INSIDE / METRE);
        let delta = recycle::OVEN - apm_core::mill::MILLS_AT[1];
        let port = GLASS / METRE;
        let loss = delta * (area - port * port) * METRE / (LINER / 8.0 + INSULATION / 0.04) + delta * 8.0 * port;
        assert!((loss / recycle::furnace(0.0).heater - 1.0).abs() < 1e-10);
    }

    #[test]
    fn a_block_can_only_pass_an_open_door() {
        assert!(COLD as f64 * f64::from(QUEUE) <= GAP);
        assert!((COLD + 1) as f64 * f64::from(QUEUE) > GAP);
        for seat in -COLD - 1..=0 {
            assert!((index(seat, 1.0) - index(seat + 1, 0.0)).abs() < 1e-5);
        }
        for frame in 0..1000 {
            let phase = frame as f32 / 1000.0;
            let centers = (-COLD - 1..=1).map(|p| index(p, phase));
            let shelf = centers.clone().next().unwrap();
            assert!((shelf + (COLD + 1) as f32 - phase + LEAD).abs() < 1e-5);
            for (a, b) in centers.clone().zip(centers.clone().skip(1)) {
                assert!((b - a) * QUEUE >= apm_core::factory::PRODUCT_FILL as f32);
            }
            assert_eq!(door(phase, true) * door(phase, false), 0.0);
            for x in centers {
                for (inlet, gate) in [(true, -0.5), (false, 0.5)] {
                    if (x - gate).abs() < 0.5 {
                        assert_eq!(door(phase, inlet), 1.0, "phase {phase}, center {x}, gate {gate}");
                    }
                }
            }
        }
    }

    #[test]
    fn faster_and_slower_grains_share_the_stock_mean() {
        let seconds = lifetime(Vec3::splat((0.5 * METRE * 0.3e-6) as f32));
        let finish = |n| duration(n) * seconds;
        assert!(finish(0) < seconds && finish(1) > seconds);
        let mean = (0..100).map(finish).sum::<f64>() / 100.0;
        assert!((mean / (stock::in_oven() * apm_core::mill::DAY) - 1.0).abs() < 1e-6);
    }

    /// From the wheels, the eye goes on to the first tools that get their gas: the mill has to be drawn that far.
    #[test]
    fn the_first_tools_stand_next_to_the_wheels() {
        let away = (tools() - wheels()) * WORKS;
        assert!((20.0..6.0 * f64::from(BAY)).contains(&away.length()), "{} nm", away.length());
    }
}
