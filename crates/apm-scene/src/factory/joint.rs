//! How blocks are joined and parted: like the pages of a book.
//!
//! Lifted straight up, all of a face would have to let go at once. So an arm tips a part first, and the joint opens
//! from one edge. A part can always tip towards the feeder wall: whatever stands on that side of it comes later.

use apm_core::Task;
use apm_geom::Paint;
use glam::Vec3;

use super::{Factory, Part, Work, home, split};
use crate::{ease::ramp, library::Cubes};

/// While a part is lifted by less than this, most of the way goes into tipping it. Lengths are in chamber units.
const TIPS: f32 = 0.02;
/// A part comes straight down for at least this last share of a cycle. Before that, it moves in from the side.
const DOWN: f32 = 6e-4;
/// It is upright again between these heights.
const UPRIGHT: [f32; 2] = [0.01, 0.05];

/// Further than this from being above its seat, it has not begun to tip.
const NEAR: [f32; 2] = [0.01, 0.06];

/// How far a part has tipped, in radians, when it is `shift` away from its seat. `half`: half its length.
pub(super) fn tipped(shift: Vec3, half: f32) -> f32 {
    let (lift, aside) = (shift.y.max(0.0), shift.with_y(0.0).length());
    let close = (1.0 - ramp(UPRIGHT[0], UPRIGHT[1], lift)) * (1.0 - ramp(NEAR[0], NEAR[1], aside));
    (lift * TIPS / (lift + TIPS) * close / half).asin()
}

/// The part for a cell of a full block.
fn part(half: Vec3, cell: usize) -> Part {
    Work::Cube { half, paint: Paint::Skin, parts: super::Parts::Alike }
        .part(cell, Cubes::NONE, false)
        .expect("a cube is full")
}

/// The joint under one part of a block, next to the window.
#[derive(Clone, Copy, Debug)]
pub struct Seam {
    task: Task,
    /// Half the size of the part.
    pub half: Vec3,
    /// The corner that it tips over, in units of the chamber.
    pub hinge: Vec3,
}

impl Factory {
    /// The joint under the part in the middle of the top layer of a block with parts of `half` this size.
    pub fn seam(&self, half: Vec3) -> Seam {
        let task =
            *self.schedule.tasks.iter().find(|task| split(task.cell) == [1, 2, 2]).expect("every cell is filled");
        let corner = Vec3::new(-half.x, -half.y, half.z);
        Seam { task, half, hinge: home(&part(half, task.cell)) + corner }
    }

    /// The phase of the chamber at which the part above `seam` is still `lift` above its place.
    pub fn parted(&self, seam: &Seam, lift: f32) -> f32 {
        let Seam { task, half, .. } = seam;
        let part = part(*half, task.cell);
        let above = |phase: f32| self.work(task, Some(&part), phase).part.map_or(0.0, |shift| shift.y);
        let mut span = [task.place - DOWN, task.place];
        for _ in 0..40 {
            let middle = 0.5 * (span[0] + span[1]);
            span[usize::from(above(middle) < lift)] = middle;
        }
        span[1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The corner that a part tips over must not dig into what is below.
    #[test]
    fn a_tipped_part_never_sinks_in() {
        let half = 0.15;
        for lift in (0..400).map(|n| n as f32 * 2.5e-4) {
            let low = lift - half * tipped(Vec3::Y * lift, half).sin();
            assert!(low >= 0.0, "{low} at {lift}");
        }
    }

    /// Where it is picked up, it stands upright, however high that is.
    #[test]
    fn no_part_is_tipped_at_its_hatch() {
        let factory = Factory::default();
        for task in &factory.schedule.tasks {
            let part = part(Vec3::new(0.10, 0.05, 0.045), task.cell);
            let shift = factory.work(task, Some(&part), task.pick).part.expect("the arm holds it");
            assert_eq!(tipped(shift, part.half.x), 0.0, "cell {} at {shift}", task.cell);
        }
    }

    #[test]
    fn whatever_is_on_the_side_that_a_part_tips_to_comes_later() {
        let factory = Factory::default();
        let place = |cell: usize| factory.schedule.tasks.iter().find(|task| task.cell == cell).unwrap().place;
        for cell in (0..super::super::RATIO.pow(3)).filter(|cell| split(*cell)[0] > 0) {
            assert!(place(cell - 1) > place(cell), "cell {cell}");
        }
    }

    /// The key that opens the latches pushes their rails from in front or from behind, whichever is free. Then the part
    /// moves up and to the left, away from what it was latched to.
    #[test]
    fn a_key_can_reach_every_part() {
        let factory = Factory::default();
        let place = |cell: usize| factory.schedule.tasks.iter().find(|task| task.cell == cell).unwrap().place;
        for cell in 0..super::super::RATIO.pow(3) {
            let [left, up, back] = split(cell);
            let gone = |neighbour: usize| place(neighbour) > place(cell);
            assert!(left == 0 || gone(cell - 1), "nothing on the left of {cell}");
            assert!(up == 2 || gone(cell + 3), "nothing on top of {cell}");
            assert!(back == 0 || back == 2 || gone(cell - 9) || gone(cell + 9), "a free end of {cell}");
        }
    }

    #[test]
    fn a_joint_opens_a_little_at_a_time() {
        let factory = Factory::default();
        let seam = factory.seam(Vec3::new(0.10, 0.05, 0.045));
        let phases = [0.0, 0.0005, 0.001, 0.002, 0.0036].map(|lift| factory.parted(&seam, lift));
        assert!(phases.windows(2).all(|pair| pair[1] < pair[0]), "{phases:?}");
        let part = part(seam.half, seam.task.cell);
        for (phase, lift) in phases.into_iter().zip([0.0, 0.0005, 0.001, 0.002, 0.0036]).skip(1) {
            let shift = factory.work(&seam.task, Some(&part), phase).part.expect("the arm holds it");
            assert!((shift.y - lift).abs() < 1e-4 && shift.x.abs() < 2e-4, "{shift} instead of {lift}");
        }
    }
}
