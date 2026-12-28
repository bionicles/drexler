//! What holds things that cannot do it by themselves yet: posts under parts that would hang in the air, and bolts between loose
//! pieces of a part.
//!
//! A car stands on its wheels, but its nose is put in place before them. So posts come up out of the table, exactly as high as
//! each lower part needs. In the garage, they sink before the car leaves. In smaller chambers, they go out with the part, and
//! hold it until an arm takes it.
//!
//! If one cuts a wheel arch into small parts, some hold a piece of the arch and a piece of the tyre, with a gap between them.
//! Bolts bridge that until the block is finished, and its wheel hangs on an axle. Then they are drawn back.

use glam::{Affine3A, Quat, Vec3};

use super::{EXIT, LIFT, Painter, Place, RATIO, Work, feeder_center, mills, slide, slot, split, waiting};
use crate::{
    ease::ramp,
    library::{BlockKit, ProductKit},
};
use apm_geom::{Paint, machines::TABLE};

/// Half the width of a post, and of the pad on top of it, in lengths of the chamber.
const POST: f32 = 0.0045;
const PAD: [f32; 2] = [0.011, 0.003];
/// Parts that are closer to the table than this need none.
const LOW: f32 = 0.008;
/// Half the width of a bolt.
const BOLT: f32 = 0.006;
/// How far the bolts are out that hold loose pieces together: until everything is in its place.
pub(super) fn locked(phase: f32) -> f32 {
    1.0 - ramp(EXIT[0] - 3.0 * LIFT, EXIT[0] - 2.0 * LIFT, phase)
}

/// How far the posts under a product are up. The one for a part comes just before that.
fn risen(stage: i32, placed_at: f32, phase: f32) -> f32 {
    let rising = ramp(placed_at - 3.0 * LIFT, placed_at - 2.0 * LIFT, phase);
    let sinking = if stage == 0 { ramp(EXIT[0] - 2.0 * LIFT, EXIT[0] - LIFT, phase) } else { 0.0 };
    rising * (1.0 - sinking)
}

impl Painter<'_> {
    /// The posts under the product on the table, and under the parts that wait at the hatches.
    pub(super) fn posts(&mut self, stage: i32, place: &Place, work: Work<'_>, phase: f32, width: f32, haze: f32) {
        if !matches!(work, Work::Product(_) | Work::Block(_)) || width * POST < 0.3 {
            return;
        }
        let gone = Vec3::X * slide(stage) * ramp(EXIT[0], EXIT[1], phase);
        for task in &self.factory.schedule.tasks {
            let cubes = self.kits.cubes(width);
            let parts = work.kit(task.cell, place.mirrored).zip(work.part(task.cell, cubes, place.mirrored));
            let Some((kit, part)) = parts else { continue };
            if part.center.y - part.half.y < LOW {
                let foot = ProductKit::STAND + part.home.transform_point3(kit.foot);
                self.post(place, foot + gone, TABLE, risen(stage, task.place, phase), haze);
            }
            // Those under a part that waits came with it, and stay until it is lifted.
            let up = 1.0 - ramp(task.pick, task.pick + LIFT, phase);
            if phase < self.factory.schedule.presented(task) || up <= 0.0 {
                continue;
            }
            let ledge = feeder_center(task.hatch).y + TABLE / RATIO as f32;
            let lowest = usize::from(kit.span[1][0]);
            let bottom = kit.parts.iter().enumerate().filter(|(cell, _)| split(*cell)[1] == lowest);
            for inner in bottom.filter_map(|(_, inner)| inner.as_ref()) {
                // What a feeder makes is measured from the middle of its floor.
                let at = (inner.center + inner.foot) / RATIO as f32 - Vec3::Y * part.half.y;
                let foot = waiting(task.hatch, &part) + part.home.transform_vector3(at);
                self.post(place, foot, ledge, up, haze);
            }
        }
    }

    /// A post from the `table` to a `foot` above it, if there is room for one.
    fn post(&mut self, place: &Place, foot: Vec3, table: f32, up: f32, haze: f32) {
        let high = foot.y - table;
        if high < LOW || up <= 0.0 {
            return;
        }
        let top = foot - Vec3::Y * high * (1.0 - up);
        let slab = self.kits.mill.slab;
        // It sinks into the table, which is thick enough only for a short piece: it folds like a telescope.
        let post = [
            Vec3::new(top.x - POST, table - 0.001, top.z - POST),
            Vec3::new(top.x + POST, top.y - PAD[1], top.z + POST),
        ];
        let pad = [top - Vec3::new(PAD[0], PAD[1].min(high * up), PAD[0]), top + Vec3::new(PAD[0], 0.0, PAD[0])];
        for (paint, [low, high]) in [(Paint::Slate, post), (Paint::Mustard, pad)] {
            if low.y < high.y {
                self.out.draw(slab, place.instance(slot::STANDS, mills::span(low, high)).paint(paint).haze(haze));
            }
        }
    }

    /// The bolts between the loose pieces of a part whose middle is where `pose` puts the origin.
    pub(super) fn locks(
        &mut self,
        place: &Place,
        cell: usize,
        kit: &BlockKit,
        pose: Affine3A,
        out: f32,
        haze: f32,
    ) {
        for [from, to] in &kit.locks {
            let along = (to - from) * out;
            let turn = Quat::from_rotation_arc(Vec3::X, along.normalize_or(Vec3::X));
            let size = Vec3::new(along.length(), 2.0 * BOLT, 2.0 * BOLT);
            let bolt = Affine3A::from_scale_rotation_translation(size, turn, from + 0.5 * along);
            let instance = place.instance(slot::LOCKS + cell as u32, pose * bolt).paint(Paint::Mustard).haze(haze);
            self.out.draw(self.kits.mill.slab, instance);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{factory::Factory, library::tests::outline_of_car};

    /// Whatever is put on the table touches it, or has a post under it by then, which is gone when the car leaves.
    #[test]
    fn nothing_hangs_in_the_air() {
        let (car, factory) = (outline_of_car(), Factory::default());
        let mut held = 0;
        for task in &factory.schedule.tasks {
            let Some(kit) = &car.blocks[task.cell] else { continue };
            if kit.center.y - kit.half.y > LOW {
                continue;
            }
            let high = kit.center.y + kit.foot.y;
            held += usize::from(high >= LOW);
            assert!(risen(0, task.place, task.place) == 1.0 && risen(0, task.place, EXIT[0]) == 0.0);
            assert!(task.place > 3.0 * LIFT, "it would have to rise while the last car leaves");
        }
        // The four with wheels stand by themselves.
        assert_eq!(held, 5, "posts under a car");
    }

    /// In each part of the car, bolts connect as many loose pieces as there are.
    #[test]
    fn bolts_are_short_and_only_where_something_is_loose() {
        let car = outline_of_car();
        let whole = car.blocks.iter().flatten().filter(|block| !block.locks.is_empty()).count();
        assert_eq!(whole, 0, "the 27 parts of the car are in one piece each");
        let inner = || car.blocks.iter().flatten().flat_map(|block| block.parts.iter().flatten());
        let loose = inner().filter(|part| !part.locks.is_empty()).count();
        assert!((10..200).contains(&loose), "{loose} parts with loose pieces");
        for part in inner() {
            for [a, b] in &part.locks {
                assert!(a.distance(*b) < 1.8 * part.half.max_element(), "{} long", a.distance(*b));
            }
        }
    }
}
