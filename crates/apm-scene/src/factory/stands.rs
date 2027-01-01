//! A bed of lifting pads supports a piece where there is nothing below it.
//! Each pad rises to the first surface above it. In a feeder the bed rides
//! out on a tray, which slides home once the next hand has the part.
//! Short bolts bridge loose pieces inside a cell until the joints close.

use super::{
    EXIT, EXIT_AT, LIFT, Method, Painter, Part, Place, RATIO, Work, feeder_center, home, mills, slide, slot,
    split, waiting,
};
use crate::{
    ease::ramp,
    library::{BED, BlockKit, Cubes},
};
use apm_geom::{Aabb, Paint, machines::TABLE};
use glam::{Affine3A, Quat, Vec3};

/// Half the width of a bolt.
const BOLT: f32 = 0.006;
/// How far the bolts are out that hold loose pieces together: until everything is in its place.
pub(super) fn locked(phase: f32) -> f32 {
    1.0 - ramp(EXIT[0] - 3.0 * LIFT, EXIT[0] - 2.0 * LIFT, phase)
}

/// How far the posts under a product are up. The one for a part comes just before that.
pub(super) fn risen(stage: i32, placed_at: f32, phase: f32) -> f32 {
    // Let the preceding hand pass before exposing this cradle.
    let rising = ramp(placed_at - LIFT, placed_at, phase);
    let sinking = if stage == 0 { ramp(EXIT[0] - LIFT, EXIT[0], phase) } else { 0.0 };
    rising * (1.0 - sinking)
}

/// The first piece above each spot on the bench needs its own seat.
pub(super) fn first(work: Work<'_>, cell: usize, mirror: bool) -> bool {
    (1..=split(cell)[1]).all(|n| work.part(cell - RATIO * n, Cubes::NONE, mirror).is_none())
}

pub(super) fn pickup(pick: f32, phase: f32) -> f32 {
    1. - ramp(pick, pick + 0.25 * LIFT, phase)
}

/// A tray in the receiving room. The nose reaches the far edge of the load.
/// The rails are flush with the table, so the pads and the tray move as one.
pub(super) fn tray(hatch: usize, part: &Part, phase: f32, presented: f32, pick: f32) -> Option<Aabb> {
    let extend = (EXIT[1] - EXIT[0]) / RATIO as f32;
    // First lower the pads, then retract the tray under them.
    let out =
        ramp(presented - extend, presented, phase) * (1. - ramp(pick + LIFT * 0.25, pick + LIFT * 0.5, phase));
    if out <= 0. {
        return None;
    }
    let root = feeder_center(hatch) + Vec3::new(0.5, TABLE, 0.) / RATIO as f32;
    let reach = (EXIT_AT as f32 - 0.5) / RATIO as f32 + part.half.x;
    let width = part.half.z;
    Some(Aabb {
        min: root - Vec3::new(0., 0.010 / RATIO as f32, width),
        max: root + Vec3::new(reach * out, 0., width),
    })
}

impl Part {
    /// Highest or lowest point on a flat cut, even on a sliver too
    /// narrow to hit with a sample grid. At a given height y, n·p ranges
    /// from n.y*y - reach to n.y*y + reach.
    pub(super) fn surface(&self, side: f32) -> Vec3 {
        let Some(layers) = self.layers else {
            return Vec3::Y * side * self.half.y;
        };
        let n = layers.across;
        let reach = n.x.abs() + n.z.abs();
        let points = layers.solid().filter_map(|(_, [low, high])| {
            if low >= high {
                return None;
            }
            let y = if n.y == 0. {
                side
            } else {
                let (a, b) = ((low - reach) / n.y, (high + reach) / n.y);
                if a.min(b) > 1. || a.max(b) < -1. {
                    return None;
                }
                side * (side * a).max(side * b).min(1.)
            };
            let level = n.y * y;
            let across = level.clamp(low, high) - level;
            if across.abs() > reach + 1e-6 {
                return None;
            }
            let t = across / reach.max(f32::EPSILON);
            let p = Vec3::new(n.x.signum() * t, y, n.z.signum() * t);
            Some(self.home.transform_vector3(0.5 * p))
        });
        points.max_by(|a, b| (a.y * side).total_cmp(&(b.y * side))).unwrap_or(self.half.y * side * Vec3::Y)
    }
}

/// Pad and stem share one footprint. They telescope vertically inside the cell.
pub(super) fn pads(
    part: &Part,
    kit: Option<&BlockKit>,
    at: Vec3,
    table: f32,
    up: f32,
    mut draw: impl FnMut(Aabb),
) {
    let half = (part.half / BED as f32).with_y(0.);
    let mut lift = |p: Vec3| {
        let foot = at + p;
        let height = (foot.y - table) * up;
        if height > 1e-5 {
            let base = foot.with_y(table);
            draw(Aabb { min: base - half, max: base + half + Vec3::Y * height });
        }
    };
    if let Some(kit) = kit {
        for &p in &kit.feet {
            lift(part.home.transform_vector3(p));
        }
    } else {
        let limit = part.half - half;
        let foot = part.surface(-1.).clamp(-limit, limit);
        lift(foot);
    }
}

impl Painter<'_> {
    pub(super) fn posts(&mut self, stage: i32, place: &Place, work: Work<'_>, phase: f32, width: f32, haze: f32) {
        if width <= self.eye.least.joints {
            return;
        }
        let gone = Vec3::X * slide(stage) * ramp(EXIT[0], EXIT[1], phase);
        for task in &self.factory.schedule.tasks {
            let presented = self.factory.schedule.presented(task);
            let up = risen(stage, task.place, phase);
            let seat = up > 0. && !matches!(work, Work::Cube { .. }) && first(work, task.cell, place.mirrored);
            if !seat && !(presented - (EXIT[1] - EXIT[0]) / RATIO as f32..task.pick + LIFT).contains(&phase) {
                continue;
            }
            let Some(part) = work.part(task.cell, Cubes::NONE, place.mirrored) else { continue };
            let kit = work.kit(task.cell, place.mirrored, Method::Arms);
            if seat {
                self.nest(place, &part, kit, home(&part) + gone, TABLE, up, haze);
            }
            let Some(bed) = tray(task.hatch, &part, phase, presented, task.pick) else { continue };
            let pose = mills::span(bed.min, bed.max);
            self.out.draw(self.kits.mill.slab, place.instance(slot::LEDGE, pose).paint(Paint::Slate).haze(haze));
            if phase >= presented {
                let up = pickup(task.pick, phase);
                self.nest(place, &part, kit, waiting(task.hatch, &part), bed.max.y, up, haze);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn nest(
        &mut self,
        place: &Place,
        part: &Part,
        kit: Option<&BlockKit>,
        at: Vec3,
        table: f32,
        up: f32,
        haze: f32,
    ) {
        pads(part, kit, at, table, up, |pad| {
            let pose = mills::span(pad.min, pad.max);
            self.out
                .draw(self.kits.mill.slab, place.instance(slot::STANDS, pose).paint(Paint::Mustard).haze(haze));
        });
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

    /// Cut just the tip off a cube with an inclined plane. The top of the
    /// remaining wedge lies on the plane even when no sample hits it.
    #[test]
    fn a_shoe_finds_a_thin_corner() {
        use crate::cut::Layers;
        let n = Vec3::ONE.normalize();
        let layers = Layers { across: n, borders: [-1.731, 0.], paints: [Some(Paint::Frame), None, None] };
        let half = Vec3::new(0.1, 0.05, 0.04);
        let wedge = Work::Cut { half, layers, parts: super::super::Parts::Alike };
        let p = wedge.block(half, Vec3::ZERO, Vec3::ZERO, Cubes::NONE).unwrap();
        let top = p.surface(1.) / half;
        assert!((n.dot(top) - layers.borders[0]).abs() < 1e-6);
        assert!(top.x < -0.99 && top.z < -0.99);
        assert!((p.surface(-1.).y + half.y).abs() < 1e-6);
    }

    #[test]
    fn every_seat_is_ready_on_arrival_and_clears_before_departure() {
        for task in &Factory::default().schedule.tasks {
            assert_eq!(risen(0, task.place, 0.), 0.);
            assert_eq!(risen(0, task.place, task.place), 1.);
            assert_eq!(risen(0, task.place, EXIT[0]), 0.);
            assert_eq!(risen(1, task.place, EXIT[1]), 1.);
        }
    }

    #[test]
    fn wheels_legs_and_camera_have_seats_on_both_axes() {
        for kit in
            crate::library::tests::cut_products().iter().filter(|kit| matches!(kit.id.as_str(), "car" | "drone"))
        {
            let work = Work::Product(kit);
            for (cell, block) in kit.blocks.iter().enumerate() {
                let Some(block) = block else { continue };
                if split(cell)[1] != 0 {
                    continue;
                }
                let part = work.part(cell, Cubes::NONE, false).unwrap();
                let mut points = Vec::new();
                pads(&part, Some(block), home(&part), TABLE, 1., |pad| {
                    assert!(pad.min.y == TABLE && pad.max.y <= home(&part).y + part.half.y);
                    points.push(pad.center().with_y(0.));
                });
                // Three collinear contacts still leave a pivot.
                assert!(
                    points
                        .iter()
                        .any(|p| points.iter().any(|q| (*p - points[0]).cross(*q - points[0]).length() > 1e-6)),
                    "{} {cell}: {points:?}",
                    kit.id
                );
            }
        }
    }

    #[test]
    fn every_tray_takes_the_whole_footprint_then_leaves_before_the_next_delivery() {
        let factory = Factory::default();
        for kit in crate::library::tests::cut_products() {
            for task in &factory.schedule.tasks {
                let Some(part) = Work::Product(kit).part(task.cell, Cubes::NONE, false) else { continue };
                let arrives = factory.schedule.presented(task);
                let bed = |phase| tray(task.hatch, &part, phase, arrives, task.pick);
                let base = waiting(task.hatch, &part) - part.aside - Vec3::Y * part.half.y;
                // The tray must lead the load as it comes through the wall.
                for n in 1..=32 {
                    let time = n as f32 / 32.;
                    let now = arrives - (1. - time) * (EXIT[1] - EXIT[0]) / RATIO as f32;
                    let nose =
                        base.x + part.half.x - (1. - ramp(0., 1., time)) * super::super::SLIDE / RATIO as f32;
                    assert!(nose <= bed(now).unwrap().max.x + 1e-6);
                }
                for now in [arrives, task.pick] {
                    let deck = bed(now).expect("load has a tray");
                    if task.hatch < RATIO {
                        let slot = apm_geom::machines::tray_slot();
                        assert!(slot.distance(deck.min) < 1e-6 && slot.distance(deck.max) < 1e-6);
                    }
                    let block = kit.blocks[task.cell].as_ref().unwrap();
                    pads(&part, Some(block), waiting(task.hatch, &part), deck.max.y, 1., |pad| {
                        assert!(deck.distance(pad.min) < 1e-6 && deck.distance(pad.max.with_y(deck.max.y)) < 1e-6);
                    });
                    let ends = part.half.with_y(0.);
                    for p in [base - ends, base + ends] {
                        assert!(deck.distance(p) < 1e-6, "{} {:?}: {p} at {now}", kit.id, task);
                    }
                }
                let next = arrives + EXIT[0] / RATIO as f32;
                assert!(bed(next).is_none());
            }
        }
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
