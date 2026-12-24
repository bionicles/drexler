//! The latch between two blocks, where we look closely enough to see one: bolts on rails, and a key that pushes the rails
//! aside before the arm lifts the block.
//!
//! Every joint between blocks would have one. We draw it in the joint that opens before our eyes.

use apm_geom::{
    Paint,
    latch::{DEEP, PITCH, TRAVEL, size},
};
use glam::{Affine3A, Quat, Vec3};

use super::{Painter, Part, Place, split};
use crate::{ease::ramp, frame::MeshId};

/// Smallest distance between two rails at which they are drawn, pixels.
const VISIBLE: f32 = 2.0;
/// When the rails slide, in cycles since the part was put down, and when the key is on its way.
const SLIDES: [f32; 2] = [0.0002, 0.0020];
const COMES: [f32; 2] = [0.0024, 0.0060];
/// From how far away it comes, nm.
const AWAY: f32 = 16.0;
/// How high above the joint the key's fingers end, nm, and the bar that joins them.
pub const KEY: [f32; 2] = [15.0, 21.0];
/// Length of the outermost chamber, nm.
const OUTERMOST: f32 = 6.4e9;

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
        if self.eye.pixels(near, PITCH[0] * nm * place.scale) < VISIBLE {
            return Affine3A::IDENTITY;
        }

        let axes = carried * Affine3A::from_scale_rotation_translation(Vec3::splat(nm), Quat::IDENTITY, corner);
        let [long, tall, wide] = (2.0 * part.half / nm).to_array();
        let number = place.number.wrapping_add(10 * (60 + cell as u32));
        let face = Face { place: Place { number, ..*place }, axes, size: [long, wide], haze };
        let [slots, guides, rails, key] = self.kits.fixtures.latch;
        match side {
            Side::Below => {
                self.cover(&face, slots, 0.0, 0);
                self.rims(&face, [-DEEP, 0.0]);
            }
            Side::Above => {
                let pushed = 1.0 - ramp(SLIDES[0], SLIDES[1], placed);
                self.cover(&face, guides, 0.0, 0);
                self.cover(&face, rails, -TRAVEL * pushed, 1);
                self.rims(&face, [0.0, DEEP]);
                let away = ramp(COMES[0], COMES[1], placed);
                if away < 1.0 {
                    self.key(&face, key, AWAY * away - TRAVEL * pushed, tall);
                }
            }
        }
        // What is left of the part, squeezed towards its other end.
        let end = part.center - Vec3::Y * up * part.half.y;
        let scale = Vec3::new(1.0, 1.0 - DEEP / tall, 1.0);
        Affine3A::from_translation(end) * Affine3A::from_scale(scale) * Affine3A::from_translation(-end)
    }

    /// Covers a face with copies of a mesh, moved by `z`. `layer` keeps their numbers apart.
    fn cover(&mut self, face: &Face, mesh: MeshId, z: f32, layer: u32) {
        let (count, start) = face.tiles();
        for (i, k) in (0..count[0] as u32).flat_map(|i| (0..count[1] as u32).map(move |k| (i, k))) {
            let at = Vec3::new(start + i as f32 * size()[0], 0.0, z - k as f32 * size()[1]);
            let middle = at + 0.5 * Vec3::new(size()[0], 0.0, -size()[1]);
            let radius = 0.6 * size()[0] * face.axes.matrix3.x_axis.length() * face.place.scale;
            if self.eye.sees(face.place.point(face.axes.transform_point3(middle)), radius) {
                let pose = face.axes * Affine3A::from_translation(at);
                self.out.draw(mesh, face.place.instance(1000 * (1 + layer) + 40 * i + k, pose).haze(face.haze));
            }
        }
    }

    /// Closes the rims of a face, where no tile fits any more.
    fn rims(&mut self, face: &Face, [low, high]: [f32; 2]) {
        let (count, start) = face.tiles();
        let [long, wide] = face.size;
        let back = count[1] * size()[1];
        let v = Vec3::new;
        let bars = [
            [v(0.0, low, -wide), v(start, high, 0.0)],
            [v(long - start, low, -wide), v(long, high, 0.0)],
            [v(start, low, -wide), v(long - start, high, -back)],
        ];
        for (number, bar) in bars.into_iter().enumerate() {
            self.bar(face, number as u32, bar, Paint::Frame);
        }
    }

    /// The key in front of a block that is `tall` nanometres high, `z` in front of where it touches the rails.
    fn key(&mut self, face: &Face, mesh: MeshId, z: f32, tall: f32) {
        let (count, start) = face.tiles();
        for i in 0..count[0] as u32 {
            let at = Vec3::new(start + i as f32 * size()[0], 0.0, z);
            let pose = face.axes * Affine3A::from_translation(at);
            self.out.draw(mesh, face.place.instance(500 + i, pose).haze(face.haze));
        }
        // The plate that it hangs on, up to the hand.
        let [near, far] = [z + TRAVEL + 0.5, z + TRAVEL + 4.0];
        let plate = [Vec3::new(start, KEY[1], near), Vec3::new(face.size[0] - start, tall, far)];
        self.bar(face, 10, plate, Paint::Slate);
    }

    fn bar(&mut self, face: &Face, number: u32, [low, high]: [Vec3; 2], paint: Paint) {
        let pose = Affine3A::from_scale_rotation_translation(high - low, Quat::IDENTITY, 0.5 * (low + high));
        let bar = face.place.instance(400 + number, face.axes * pose).paint(paint).haze(face.haze);
        self.out.draw(self.kits.mill.slab, bar);
    }
}

impl Face {
    /// How many tiles fit on it along both edges, and how far from the left edge they begin.
    fn tiles(&self) -> ([f32; 2], f32) {
        let count = [0, 1].map(|axis| (self.size[axis] / size()[axis]).floor());
        (count, 0.5 * (self.size[0] - count[0] * size()[0]))
    }
}
