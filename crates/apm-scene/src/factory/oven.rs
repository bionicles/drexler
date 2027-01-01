//! The oven at the end of the recycler, where damaged blocks turn back into molecules.
//!
//! It is filled with oxygen, and so hot that diamond burns in it: 700 °C. The heat would leak through a thin
//! wall in no time, so this is the one machine that cannot be small: its walls are five centimetres thick, of sapphire, which does not burn, tens of thousands of
//! times as wide as the last chambers. Everything here is drawn to scale. Lengths are those of the first chamber of the works, 1.3 micrometres,
//! unless they say otherwise, and places are seen as if the recycler were not mirrored.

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

/// Thickness of the wall: five centimetres. Through a thinner one, too much heat would leak.
pub const THICK: f64 = 5e7 / WORKS;
/// How far it is across the inside: ten centimetres.
const INSIDE: f64 = 2.0 * THICK;
/// Between the rows of blocks and the wall.
const GAP: f64 = 9.0;
/// Where the row that we follow comes out of the wall.
pub const PORT: DVec3 = DVec3::new(-0.5 - GAP - THICK, 0.0, 0.0);
/// Stripes in which the wall is drawn, each as warm as it would be: evenly from cold to hot.
const STRIPES: usize = 28;
/// How many blocks further on a block is all gone.
const LIFE: f32 = 26.0;
/// How far blocks drift away from the eye in that time, at most. The picture shows a longer stretch of the row there.
const DRIFT: f32 = 4.0;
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
        let window = 0.5 * DEPTH;
        // As much of it as the picture shows, and some more. It is as tall as the factory.
        let whole = 0.5 * HEIGHT * (RATIO as f32).powi(stages);
        let tall = 2.0 * self.eye.tan_half.y * port.point(Vec3::ZERO).length() / port.scale + 100.0;
        let middle = -port.at.y / port.scale;
        let deep = -(3.0 * tall).clamp(60.0, 0.5 * inside);
        // The way of the blocks is never thinner than this, pixels: thinner lines break up into dashes.
        const THIN: f32 = 2.0;
        let pixels = self.eye.pixels(port.at.with_x(0.0), port.scale);
        let half = 0.5 * HEIGHT.max(THIN / pixels);
        // Above and below it.
        let sides = [[half, (middle + tall).min(whole)], [(middle - tall).max(-whole), -half]];
        for stripe in 0..STRIPES {
            let at = |n: usize| thick * n as f32 / STRIPES as f32;
            let warm = RED * (1.0 - (stripe as f32 + 0.5) / STRIPES as f32);
            for [low, high] in sides.into_iter().filter(|[low, high]| low < high) {
                let (low, high) = (Vec3::new(at(stripe), low, deep), Vec3::new(at(stripe + 1), high, window));
                self.slab(&port, low, high, 1, |slab| slab.paint(Paint::Wall).heat(warm));
            }
            let (low, high) = (Vec3::new(at(stripe), -half, deep), Vec3::new(at(stripe + 1), half, -0.5 * DEPTH));
            self.slab(&port, low, high, 2, |slab| slab.paint(Paint::Wall).heat(warm).haze(0.35));
        }
        // The far side of the oven, which glows. The gas in between cannot be seen. In the corner next to us, it is darker.
        let back = -(3.0 * tall).clamp(60.0, 0.5 * inside);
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
        let distance = row.at.with_x(0.0).length() / row.scale + DRIFT;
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
        let count = (2.0 * reach / QUEUE).ceil() as usize + 2;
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
        for (number, x) in check::waiting(self.worn, made, near.min(-WORKS_AT - 0.5)).take(count) {
            let Some(whole) = block.work.lump(self.kits.cubes(0.0)) else { continue };
            // How many blocks ago it came out of the wall.
            let age = (to_port - x) / QUEUE;
            let seed = number.div_euclid(check::FAILS).rem_euclid(1 << 20) as u32;
            let warm = RED * ramp(THICK as f32, 0.0, x - to_port).max(ramp(-1.0, 1.0, age));
            let center = Vec3::new(x, TABLE + whole.half.y, LANE);
            let look = |slab: Instance| slab.heat(warm).fade(fade);
            if age <= 0.0 {
                let long = Vec3::new(self::long(batch.blur), 1.0, 1.0);
                let pose =
                    Affine3A::from_translation(center - whole.center) * Affine3A::from_scale(long) * whole.home;
                let slab = Instance::new(row.put(pose)).tag(NUMBERS + 100 + seed % 4096);
                whole.draw(self.out, look(slab.seams(1.0 - batch.blur)));
                continue;
            }
            if age > LIFE {
                break;
            }
            // Adrift in the gas: it tumbles, and wastes away.
            let loose = ramp(0.0, 3.0, age);
            let path = |stream: u32| (noise(seed, stream) - 0.5) * loose * age.sqrt();
            let away = Vec3::new(0.0, 1.5 * path(1), LANE + 1.2 * path(2) - 0.8 * loose);
            let spin = |stream: u32| 0.5 * loose * age * (noise(seed, stream) - 0.5);
            // None gets in the way of the block that we follow.
            let followed = CORNER.as_vec3() - batch.half;
            let from = center.with_x(-age * QUEUE) + away - followed;
            let room = 2.0 * batch.half.length();
            let piece = apart::Piece {
                center: followed + from * (room / from.length().max(1e-3)).max(1.0),
                turn: Quat::from_euler(glam::EulerRot::XYZ, spin(3), spin(4), spin(5)),
                // All faces move inwards at an even pace.
                left: 1.0 - age / LIFE,
                number: seed,
                ..block
            };
            self.whole(&port, &piece, &look);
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

    /// From the wheels, the eye goes on to the first tools that get their gas: the mill has to be drawn that far.
    #[test]
    fn the_first_tools_stand_next_to_the_wheels() {
        let away = (tools() - wheels()) * WORKS;
        assert!((20.0..6.0 * f64::from(BAY)).contains(&away.length()), "{} nm", away.length());
    }
}
