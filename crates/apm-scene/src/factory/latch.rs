//! The latch between two blocks, where we look closely enough to see one: bolts on rails, and a key that pushes the rails
//! aside before the arm lifts the block.
//!
//! Every joint between blocks would have one. We draw it in the joint that opens before our eyes.

use apm_core::strategy::latch::{
    FILMED, Panel,
    pattern::{ENDS, SEAT, STOP, advance},
};
use apm_geom::{
    Paint,
    latch::{CROSSBAR, DEEP, LIFT, PITCH, SLOT_DEPTH, STEM, STOP_BAND, TRAVEL, pins, size},
};
use glam::{Affine3A, Quat, Vec3};

use super::{Factory, Painter, Part, Place, split};
use crate::{
    ease::ramp,
    frame::{Instance, MeshId},
};

/// How many pixels apart two rails are where a face is still flat, and where its slots are as deep as they should be. In
/// between, they get deeper: so a face keeps its colour on the way, and does not flicker.
const SUNK: [f32; 2] = [1.5, 4.0];
/// When the rails slide, in cycles since the part was put down, and when the key is on its way.
const SLIDES: [f32; 2] = [SEAT, apm_core::schedule::KEY];
const COMES: [f32; 2] = [0.0024, 0.0060];
/// From how far away it comes, nm.
const AWAY: f32 = 16.0;
/// It hangs from the hand, and leaves with it. So far away, in chamber lengths, it fades.
const LEAVES: [f32; 2] = [0.25, 0.35];
/// How high above the joint the key's fingers end, nm, and the bar that joins them.
pub const KEY: [f32; 2] = CROSSBAR;
const PLATE: f32 = 4.0;
/// Length of the outermost chamber, nm.
const OUTERMOST: f32 = (apm_core::factory::GARAGE[0] * 1e9) as f32;

/// Room behind the rails into which they move when they are pushed aside, nm.
const CAP: f32 = (STOP * 1e9) as f32;
const POCKET: f32 = TRAVEL + ((ENDS - STOP) * 1e9) as f32;

/// Which side of the joint a part is on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Above,
    Below,
}

/// The side of the joint that a part in this cell is on. It is the joint that [`Factory::seam`](super::Factory::seam)
/// describes, and what is left bare beside it.
fn side(cell: usize) -> Option<Side> {
    match split(cell) {
        [1, 2, 2] => Some(Side::Above),
        [0 | 1, 1, 2] => Some(Side::Below),
        _ => None,
    }
}

/// One face of a part, with half a latch on it.
struct Face {
    place: Place,
    /// From nanometres to the chamber. The origin is the lower left corner of the face, at the front. *x* runs along the
    /// front edge, and *y* is up.
    axes: Affine3A,
    /// Length and width, nm.
    size: [f32; 2],
    haze: f32,
    /// How deep the slots are drawn, as a share of how deep they are: see [`SUNK`].
    relief: f32,
}

impl Painter<'_> {
    /// Draws the latch on `part`, in the `cell` of a chamber, if it is near enough to be seen. The part was put down
    /// `placed` cycles ago, and `carried` is how it has moved since. Returns how much smaller it has to be drawn, to make
    /// room.
    pub(super) fn latch(
        &mut self,
        stage: i32,
        place: &Place,
        (cell, part): (usize, &Part),
        carried: Affine3A,
        placed: f32,
        haze: f32,
    ) -> Affine3A {
        let is_last = stage + 1 == self.stages && !self.is_works && place.number == self.followed;
        let Some(side) = side(cell).filter(|_| is_last) else { return Affine3A::IDENTITY };
        let nm = 3f32.powi(stage) / OUTERMOST;
        let up = if side == Side::Below { 1.0 } else { -1.0 };
        let corner = part.center + part.half * Vec3::new(-1.0, up, 1.0);
        let near = place.point(carried.transform_point3(corner));
        let apart = self.eye.pixels(near, PITCH[0] * nm * place.scale);
        let relief = ramp(SUNK[0], SUNK[1], apart);
        if relief <= 0.0 {
            return Affine3A::IDENTITY;
        }

        let axes = carried * Affine3A::from_scale_rotation_translation(Vec3::splat(nm), Quat::IDENTITY, corner);
        let [long, tall, wide] = (2.0 * part.half / nm).to_array();
        let number = place.number.wrapping_add(10 * (60 + cell as u32));
        let face = Face { place: Place { number, ..*place }, axes, size: [long, wide], haze, relief };
        let [slots, guides, rails, key] = self.kits.fixtures.latch;
        match side {
            Side::Below => {
                self.cover(&face, slots, 0.0, 0);
                self.rims(&face, [-SLOT_DEPTH, 0.0], 0.0);
            }
            Side::Above => {
                let pushed = 1.0 - ramp(SLIDES[0], SLIDES[1], placed);
                self.cover(&face, guides, 0.0, 0);
                self.cover(&face, rails, -TRAVEL * pushed, 1);
                self.rims(&face, [0.0, DEEP], POCKET);
                // Set the two pins before lifting the fork. In reverse,
                // the fork takes the load before the pins withdraw.
                let caught = SLIDES[1] + (COMES[0] - SLIDES[1]) / 2.0;
                let retract = LIFT * (1.0 - ramp(SLIDES[1], caught, placed));
                let (count, start) = tiles(face.size);
                for i in 0..count[0] as u32 {
                    let origin = Vec3::new(start + i as f32 * size()[0], 0.0, -CAP);
                    for (j, pin) in pins(retract).enumerate() {
                        let ends = pin.map(|v| origin + v.with_y(v.y * relief));
                        self.bar(
                            &face,
                            200 + i * (2 * apm_geom::latch::UNITS[0]) as u32 + j as u32,
                            ends,
                            Paint::Coral,
                        );
                    }
                }
                let gone = self.factory.withdrawn(cell, part, COMES[0], placed);
                let left = ramp(LEAVES[0], LEAVES[1], gone.length()).max(1.0 - relief);
                if left < 1.0 {
                    let forth = Vec3::Z * (AWAY * ramp(COMES[0], COMES[1], placed) - TRAVEL * pushed);
                    let lift = Vec3::Y * LIFT * ramp(caught, COMES[0], placed);
                    self.key(&face, key, gone / nm + forth + lift, (tall, left));
                }
            }
        }
        // What is left of the part, squeezed towards its other end.
        let end = part.center - Vec3::Y * up * part.half.y;
        let depth = if side == Side::Below { SLOT_DEPTH } else { DEEP };
        let scale = Vec3::new(1.0, 1.0 - relief * depth / tall, 1.0);
        Affine3A::from_translation(end) * Affine3A::from_scale(scale) * Affine3A::from_translation(-end)
    }

    /// Covers a face with copies of a mesh, moved by `z`. `layer` keeps their numbers apart.
    fn cover(&mut self, face: &Face, mesh: MeshId, z: f32, layer: u32) {
        let (count, start) = tiles(face.size);
        let sunk = face.axes * Affine3A::from_scale(Vec3::new(1.0, face.relief, 1.0));
        for (i, k) in (0..count[0] as u32).flat_map(|i| (0..count[1] as u32).map(move |k| (i, k))) {
            let offset = if mesh == self.kits.fixtures.latch[0] {
                advance(k as usize) as f32 * apm_geom::mill::LAYER
            } else {
                0.0
            };
            let at = Vec3::new(start + i as f32 * size()[0], 0.0, z - CAP - k as f32 * size()[1] + offset);
            let middle = at + 0.5 * Vec3::new(size()[0], 0.0, -size()[1]);
            let radius = 0.6 * size()[0] * face.axes.matrix3.x_axis.length() * face.place.scale;
            if self.eye.sees(face.place.point(face.axes.transform_point3(middle)), radius) {
                let pose = sunk * Affine3A::from_translation(at);
                self.out.draw(
                    mesh,
                    face.place
                        .instance(1000 + (layer * count[0] as u32 + i) * count[1] as u32 + k, pose)
                        .haze(face.haze),
                );
            }
        }
    }

    /// Closes the rims of a face, where no tile fits any more. Behind the tiles, a pocket stays open.
    fn rims(&mut self, face: &Face, [low, high]: [f32; 2], pocket: f32) {
        let (count, start) = tiles(face.size);
        let [long, wide] = face.size;
        let [low, high] = [low, high].map(|end| end * face.relief);
        let back = CAP + count[1] * size()[1] + pocket;
        // Leave a slot for the fingers. The front strip bears against the ends
        // of the rails as the comb pulls free. No head reaches the far pocket.
        let [base, stop] = STOP_BAND.map(|y| if pocket > 0.0 { y * face.relief } else { 0.0 });
        let v = Vec3::new;
        let bars = [
            [v(0.0, low, -wide), v(start, high, 0.0)],
            [v(long - start, low, -wide), v(long, high, 0.0)],
            [v(start, low, -wide), v(long - start, high, -back)],
            [v(start, base, -CAP), v(long - start, stop, 0.0)],
        ];
        for (number, bar) in bars.into_iter().enumerate() {
            if bar[0].cmplt(bar[1]).all() {
                self.bar(face, number as u32, bar, Paint::Frame);
            }
        }
    }

    /// The key in front of a block that is `tall` nanometres high, so far from where it touches the rails, nm. `left` of it
    /// has faded.
    fn key(&mut self, face: &Face, mesh: MeshId, from: Vec3, (tall, left): (f32, f32)) {
        let (count, start) = tiles(face.size);
        for i in 0..count[0] as u32 {
            let at = from - Vec3::Z * CAP + Vec3::X * (start + i as f32 * size()[0]);
            let pose = face.axes * Affine3A::from_translation(at);
            self.out.draw(mesh, face.place.instance(500 + i, pose).haze(face.haze).fade(left));
        }
        // The plate that it hangs on, up to the hand.
        let [near, far] = [STEM[0] - CAP, TRAVEL + PLATE - CAP];
        let plate = [Vec3::new(start, KEY[1], near), Vec3::new(face.size[0] - start, tall, far)];
        let plate = self.beam(face, 10, plate.map(|corner| from + corner), Paint::Slate);
        self.out.draw(self.kits.mill.slab, plate.fade(left));
    }

    fn bar(&mut self, face: &Face, number: u32, corners: [Vec3; 2], paint: Paint) {
        self.out.draw(self.kits.mill.slab, self.beam(face, number, corners, paint));
    }

    fn beam(&self, face: &Face, number: u32, [low, high]: [Vec3; 2], paint: Paint) -> Instance {
        let pose = Affine3A::from_scale_rotation_translation(high - low, Quat::IDENTITY, 0.5 * (low + high));
        face.place.instance(400 + number, face.axes * pose).paint(paint).haze(face.haze)
    }
}

impl Factory {
    /// How far the hand that has put down this part has moved from when it was there for `since` cycles until `placed`, in
    /// lengths of the chamber.
    fn withdrawn(&self, cell: usize, part: &Part, since: f32, placed: f32) -> Vec3 {
        let task = self.schedule.tasks.iter().find(|task| task.cell == cell).expect("every cell is filled");
        let hand = |placed: f32| self.work(task, Some(part), task.place + placed).wrist;
        if placed > since { hand(placed) - hand(since) } else { Vec3::ZERO }
    }
}

/// How many tiles fit on a face of this size along both edges, with a pocket behind them, and how far from its left edge they
/// begin.
fn tiles([long, wide]: [f32; 2]) -> ([f32; 2], f32) {
    let panel = Panel::new([long, wide].map(|nm| f64::from(nm) * 1e-9), FILMED);
    let count = [panel.groups as f32, panel.heads as f32];
    (count, 0.5 * (long - count[0] * size()[0]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{factory::Work, library::Cubes};

    #[test]
    fn the_film_uses_whole_mill_pieces_on_the_whole_face() {
        use apm_core::strategy::latch::{pattern, samples};
        let [long, _, wide] = pattern::COMPUTER.map(|m| (m * 1e9) as f32);
        let ([across, along], rim) = tiles([long, wide]);
        let plate = (long - 2.0 * rim) * (pattern::COMPUTER[1] as f32 * 1e9 - KEY[1]) * (TRAVEL + PLATE - STEM[0]);
        let volume = plate + across * apm_geom::latch::comb_volume();
        let kg = f64::from(volume) * 1e-27 * apm_core::material::MaterialId::Frame.get().lattice(1.0).density();
        println!("comb incl plate {kg} kg");
        assert!(
            plate > 0.0
                && kg < apm_core::strategy::latch::Stock::for_block(pattern::COMPUTER, pattern::FILM).kg[2]
        );
        let heads = across * along * apm_geom::latch::UNITS[0] as f32;
        let work = f64::from(heads) * FILMED.work / (f64::from(long * wide) * 1e-18);
        assert!(work > apm_core::strategy::latch::required_energy());
        assert!((work - samples().joints[1].faces.energy).abs() < apm_core::joint::Faces::clean().energy);
        assert!(rim >= (pattern::BACK * 1e9) as f32 && 2.0 * rim < 2.0 * (pattern::BACK * 1e9) as f32 + size()[0]);
    }

    #[test]
    fn the_plate_needs_support_near_the_teeth() {
        use apm_core::{
            joint::DIAMOND_MODULUS,
            strategy::latch::{pattern::COMPUTER, release::hook},
        };
        // One strip of the plate per rail, fixed at the hand. Ignore
        // shear and take the comb below the plate as rigid. Integrating
        // M²/2EI with M = force × distance from the jaw gives the
        // bending term alone (Cowper 1966, doi:10.1115/1.3625046).
        let jaw = f64::from(STOP_BAND[1] + apm_geom::latch::ALONG / 2.0) * 1e-9;
        let span = (COMPUTER[1] - jaw).powi(3) - (f64::from(KEY[1]) * 1e-9 - jaw).powi(3);
        let width = FILMED.area / FILMED.pitch;
        let t = f64::from(TRAVEL + PLATE - STEM[0]) * 1e-9;
        let clearance = Panel::block(COMPUTER, FILMED)[1].clearance();
        let load = DIAMOND_MODULUS * width * t.powi(3) * clearance / (4.0 * span);
        let needed = t * (hook() / load).cbrt();
        println!("plate {t} m, load at clearance {load} N per tooth, thickness for a full hook {needed} m");
        assert!(load < hook() && needed > t + FILMED.pitch);
    }

    /// Rails that are pushed aside end in front of the rim, however long the face is.
    #[test]
    fn rails_have_room_to_move() {
        for wide in (400..4000).map(|n| 0.1 * n as f32) {
            let (count, _) = tiles([100.0, wide]);
            let end = CAP + count[1] * size()[1] + TRAVEL;
            assert!(end < wide && end + size()[1] + POCKET - TRAVEL > wide, "{wide}");
        }
    }

    /// The key moves on without a jump, and not back into the blocks. By the time that the hand has something else to do, it is
    /// not to be seen any more.
    #[test]
    fn the_key_leaves_with_the_hand() {
        let factory = Factory::default();
        let work = Work::Cube {
            half: Vec3::new(0.10, 0.05, 0.045),
            paint: Paint::Skin,
            parts: crate::factory::Parts::Alike,
        };
        let cell = (0..27).find(|cell| side(*cell) == Some(Side::Above)).unwrap();
        let part = work.part(cell, Cubes::NONE, false).unwrap();
        let gone = |placed: f32| factory.withdrawn(cell, &part, COMES[0], placed);
        assert_eq!(gone(COMES[0]), Vec3::ZERO);
        let steps: Vec<Vec3> = (0..=2000).map(|n| gone(COMES[0] + n as f32 * 5e-5)).collect();
        assert!(steps.windows(2).all(|pair| pair[0].distance(pair[1]) < 0.01));
        assert!(steps.iter().all(|gone| gone.z >= 0.0), "it stays in front of the blocks");
        assert!(steps.last().unwrap().length() > LEAVES[1], "{:?}", steps.last());
    }
}
