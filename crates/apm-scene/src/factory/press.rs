//! The press under the smallest arm.
use apm_core::Task;
use apm_geom::Paint;
use glam::Vec3;

use super::{Factory, Part, Work, home, split};
use crate::library::Cubes;

const DOWN: f32 = 0.01;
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
    /// Middle of the front edge, in chamber units.
    pub hinge: Vec3,
}

impl Factory {
    /// The joint under the part in the middle of the top layer of a block with parts of `half` this size.
    pub fn seam(&self, half: Vec3) -> Seam {
        let task =
            *self.schedule.tasks.iter().find(|task| split(task.cell) == [1, 2, 2]).expect("every cell is filled");
        let corner = Vec3::new(0., -half.y, half.z);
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

use crate::{
    ease::ramp,
    frame::{Form, Frame, Instance},
    journey::{Eyepoint, Look, WORKS},
    library::Kits,
};
use apm_geom::crystal::{CH_BOND, DIAMOND};
use glam::{Affine3A, Quat};

// Cleave between the widely spaced (111) planes. Each site has one vertical
// neighbour and three inclined neighbours in the adjoining bilayer.
const BOND: f32 = DIAMOND * 0.4330127;
const OPEN: f32 = 1.34;
const PITCH: f32 = DIAMOND * std::f32::consts::FRAC_1_SQRT_2;
const ROW: f32 = PITCH * 0.8660254;

fn site(i: i32, j: i32, k: i32) -> Vec3 {
    Vec3::new(
        (i as f32 + 0.5 * ((j + k) & 1) as f32) * PITCH,
        k as f32 * (4. * BOND / 3.),
        (k as f32 / 3. - j as f32) * ROW,
    )
}

/// How far a pair of opposed takers has moved from its point of contact.
/// The loaded tips withdraw along the open gap before the press advances.
fn tip(t: f32, x: f32) -> Vec3 {
    let sweep = t - 0.078 * (x / 3. + 0.5).clamp(0., 1.);
    let travel = 1. - ramp(0.346, 0.4, sweep) + ramp(0.439, 0.48, sweep);
    let across = ramp(0.346, 0.32, t) - ramp(0.559, 0.58, t);
    Vec3::new(10. * across, 0.118 * (1. - ramp(0.4, 0.414, sweep) + ramp(0.417, 0.439, sweep)), 1.65 * travel)
}
fn gap(t: f32) -> f32 {
    (OPEN - 0.237) * (1. - ramp(0.56, 0.677, t)) + 0.237 * (1. - ramp(0.708, 0.77, t))
}

impl Seam {
    /// A section of the contact, in nm. The tools, caps and substrate
    /// have independent transforms so a hydrogen only ever has one owner.
    pub(crate) fn draw(&self, t: f32, stages: i32, eye: Eyepoint, kits: &Kits, out: &mut Frame) {
        let origin = Look::at_joint(self, 0., stages).center();
        let nm = eye.size(1. / WORKS);
        let base = Affine3A::from_scale_rotation_translation(Vec3::splat(nm), Quat::IDENTITY, eye.sees(origin));
        let mut carbon = Vec::new();
        let mut caps = Vec::new();
        let mut tools = Vec::new();
        let atom = |at: Vec3, paint: Paint, size: f32| {
            let pose = base * Affine3A::from_translation(at) * Affine3A::from_scale(Vec3::splat(size));
            Instance::of_atoms(pose, 0., 0).paint(paint)
        };
        let lift = gap(t);
        let join = ramp(0.695, 0.735, t);
        let show = ramp(0.19, 0.229, t) * (1. - ramp(1.04, 1.11, t));
        let mut add = |p: Vec3, paint: Paint| {
            carbon.push(atom(p, paint, 0.685 * show));
        };
        for k in -10..=10 {
            for j in -5..=10 {
                for i in -15..=15 {
                    let p = site(i, j, k);
                    if p.z > 0.001 || p.z < -1.5 {
                        continue;
                    }
                    let front = p + Vec3::Z * (0.47 * show - 0.16);
                    for side in [0, 1] {
                        let upper = k > 0 || (k == 0 && side == 1);
                        let c = front + Vec3::Y * (side as f32 * BOND + if upper { lift } else { 0. });
                        if k != 0 {
                            add(c, Paint::Block);
                            continue;
                        }
                        let toward = if upper { -Vec3::Y } else { Vec3::Y };
                        let d = tip(t, p.x);
                        let taken = t > 0.416 + 0.078 * (p.x / 3. + 0.5).clamp(0., 1.);
                        let bare = taken && t < 0.765;
                        add(c, if bare { Paint::Coral } else { Paint::Block });
                        let h = c + toward * CH_BOND;
                        let slide = d.with_y(0.) + toward * d.y;
                        if !taken || t < 0.58 {
                            caps.push(atom(
                                h + if taken { slide } else { Vec3::ZERO },
                                Paint::Hydrogen,
                                0.83 * show,
                            ));
                        }
                        if (0.32..0.58).contains(&t) {
                            for n in 0..3 {
                                let at = h + slide + toward * (CH_BOND + [0., 0.121, 0.267][n]);
                                tools.push(atom(at, Paint::Tool, 0.585));
                            }
                        }
                        if k == 0 && side == 0 && join > 0. && t < 0.765 {
                            let length = (BOND + lift) * join;
                            let pose = Affine3A::from_scale_rotation_translation(
                                Vec3::new(0.055, length, 0.055),
                                Quat::IDENTITY,
                                c + Vec3::Y * length * 0.5,
                            );
                            out.draw(kits.mill.slab, Instance::new(base * pose).paint(Paint::Coral).glow(0.55));
                        }
                    }
                }
            }
        }
        let mill = &kits.mill;
        out.draw_atoms(mill.takers.carbon[0], Form::Ball, carbon);
        out.draw_atoms(mill.hydrogen, Form::Ball, caps);
        out.draw_atoms(mill.takers.carbon[1], Form::Ball, tools);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_equal_bonds_across_the_press() {
        let c = Vec3::Y * BOND;
        for p in [site(0, 0, 0), site(0, 0, 1), site(-1, 0, 1), site(0, 1, 1)] {
            assert!((p.distance(c) - BOND).abs() < 1e-6);
        }
        assert!(tip(0.56, 1.).z > 1.6 && gap(0.56) == OPEN && gap(0.78) == 0.);
    }
}
