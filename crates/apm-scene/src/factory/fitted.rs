//! Blocks with slots in their front, on their way through the works. Mills make them ([`mills::latches`](super::mills)), and
//! presses put them together. They keep their slots and their rails until nobody could see them any more.

use apm_geom::{
    Paint,
    latch::{FITTED, Fitted},
};
use glam::{Affine3A, Quat, Vec3};

use super::{Painter, Part};
use crate::{ease::ramp, frame::Instance};

/// How far apart slots have to look, compared with the height of the picture, to be seen at all, and in their full depth. In
/// between, something fills them.
const SEEN: [f32; 2] = [0.007, 0.014];
/// How much smaller that is than the slots, so that no two faces are in the same place.
const INSET: f32 = 1e-3;
/// How far bolts stick out of the front of a block from a mill, compared with its depth, and a little more.
pub(super) const OUT: f32 = 0.34;

/// What fills the slots of a block, as boxes in a cube of size 1, while they show `full` of their depth.
fn fillings(kind: &Fitted, full: f32) -> impl Iterator<Item = [Vec3; 2]> {
    let (all, third) = (Vec3::splat(0.5 - INSET), 0.5 / 3.0 - INSET);
    let front =
        [(-all).with_z(0.5 - 1.0 / kind.edge as f32 + INSET), all.with_z(0.5 - kind.deep() * full - INSET)];
    // Where three blocks are missing.
    let top = [Vec3::new(-all.x, 0.5 / 3.0, -third), Vec3::new(all.x, all.y - full / 3.0, third)];
    [Some(front), kind.is_hollow.then_some(top)].into_iter().flatten()
}

impl Painter<'_> {
    /// How much of their depth slots show at `at`, if it is so far from one to the next.
    pub(super) fn slotted(&self, at: Vec3, apart: f32) -> f32 {
        ramp(SEEN[0], SEEN[1], self.eye.pixels(at, apart) / self.eye.height)
    }

    /// Draws a `part` with the slots that it has, if it is of a `kind` that has any. `look` says how it looks after a change
    /// within a cube of size 1.
    pub(super) fn fitted(&mut self, kind: Option<usize>, part: &Part, look: impl Fn(Affine3A) -> Instance) {
        let plain = look(Affine3A::IDENTITY);
        let slotted = kind.zip(part.paint).map(|(number, paint)| {
            let long = Vec3::from(plain.rows.map(|row| row[0])).length();
            (number, paint, self.slotted(plain.at(), FITTED[number].pitch() * long))
        });
        let Some((number, paint, full)) = slotted.filter(|(.., full)| *full > 0.0) else {
            return part.draw(self.out, plain);
        };
        let (kind, (block, rails)) = (&FITTED[number], self.kits.fixtures.fitted[number]);
        self.out.draw(block, plain.paint(paint));
        if let Some(rails) = rails {
            // They come out as the slots do.
            let hidden = Vec3::NEG_Z * (1.0 - full) * OUT / kind.edge as f32;
            self.out.draw(rails, look(Affine3A::from_translation(hidden)).paint(Paint::Mustard));
        }
        if full < 1.0 {
            for [low, high] in fillings(kind, full).filter(|[low, high]| low.cmplt(*high).all()) {
                let pose =
                    Affine3A::from_scale_rotation_translation(high - low, Quat::IDENTITY, 0.5 * (low + high));
                self.out.draw(part.mesh, look(pose).paint(paint));
            }
        }
    }
}
