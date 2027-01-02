//! Service coordinates in metres. Each arm lives on a carriage on the
//! outside of a shelf. The same links are used by the film, the page and
//! the swept clearance test.
use super::{Bench, Part::*, Unit};
use crate::{
    Instance,
    ease::{ramp, window},
};
use apm_geom::Paint::{self, Coral, Ivory, Mustard, Skin, Slate};
use glam::{Affine3A, Quat, Vec3 as V};

const SIDE: f32 = 2.22;
const TOP: f32 = 3.03;
const BOTTOM: f32 = -1.02;
const END: f32 = 2.10;
pub(crate) const DOCK: f32 = -9.8;
pub(crate) const TEST: f32 = -4.95;

#[derive(Clone, Copy)]
pub(crate) struct Pose {
    pub t: f32,
    pub rack: f32,
    pub roll: f32,
    pub loaded: bool,
    pub incoming: V,
    pub body: V,
    pub shuttle: V,
    pub checked: f32,
    pub test: f32,
    pub reuse: f32,
    pub pulse: f32,
}

impl Unit {
    // Pad approach, withdrawal, horizontal reach and rise. Upper rows
    // clear first, before either of the two inner rows reaches in.
    fn pickup(&self) -> [f32; 5] {
        match self.part {
            Guard => [0.313, 0.343, 0.43, 1.12, 0.],
            Wheel => [0.317, 0.54, 0.627, 0.82, 1.12],
            Pane if self.side != 0. => [0.454, 0.546, 0.613, 0.93, 1.39],
            Pane | Lid | Lamp => [0.458, 0.584, 0.738, 1.36, 0.],
            Door => [0.512, 0.606, 0.675, 0.91, 0.84],
            Seat => [0.728, 0.776, 0.873, 1.18, 0.],
            Controls => [0.76, 0.827, 0.94, 1.405, 0.],
            Motor => [0.704, 0.785, 0.879, 1.24, 0.],
            Battery => [0.68, 0.804, 0.91, 0.84, 0.],
            Harness => [0.659, 0.836, 0.982, 0.8, 0.],
            _ => [0., 1., 2., 0., 0.],
        }
    }
    pub(super) fn travel(&self, t: f32) -> V {
        let [_, start, finish, reach, rise] = self.pickup();
        self.axis() * reach * ramp(start, finish, t) + V::Y * rise * ramp(finish, finish + 0.073, t)
    }
}

pub(crate) struct Link {
    pub a: V,
    pub b: V,
    pub width: f32,
    pub paint: Paint,
}
impl Link {
    pub(crate) fn show(self, b: &mut Bench) {
        b.bar(self.a, self.b, self.width, self.paint)
    }
}
impl Pose {
    pub fn bench(t: f32) -> Self {
        Self {
            t,
            rack: 0.,
            roll: 0.,
            loaded: true,
            incoming: V::ZERO,
            body: V::ZERO,
            shuttle: V::ZERO,
            checked: 0.,
            test: -1.,
            reuse: -1.,
            pulse: 0.,
        }
    }
    fn offset(&self, u: &Unit) -> V {
        if u.part == Body { self.body } else { self.incoming + V::X * self.rack + u.travel(self.t) }
    }
    // Fixed frame, outside posts, shelf lips, and the two sill carriers.
    pub(super) fn frame(&self, mut emit: impl FnMut(Link)) {
        let v = V::new;
        let mut bar = |a, b, width, paint| emit(Link { a, b, width, paint });
        for side in [-1., 1.] {
            let z = side * SIDE;
            let at = |x, y, z| v(x + self.rack, y, z);
            for x in [-END, END] {
                bar(at(x, BOTTOM, z), at(x, TOP, z), 0.048, Slate);
            }
            for y in [BOTTOM, TOP] {
                bar(at(-END, y, z), at(END, y, z), 0.078, Slate);
                bar(at(side * END, y, -SIDE), at(side * END, y, SIDE), 0.054, Slate);
            }
            // The trays telescope after the parts have cleared the aisles.
            let span = 0.062 + (END - 0.062) * ramp(0.894, 0.991, self.t);
            for y in [0.098, 1.056, 2.06] {
                for s in [-1., 1.] {
                    let x = s * END;
                    bar(at(x, y, z), at(x, y, 1.05 * side), 0.042, Slate);
                    for i in 0..5 {
                        let lane = side * (1.05 + 0.263 * i as f32);
                        bar(at(x, y, lane), at(x - s * span, y, lane), 0.034, if i == 4 { Slate } else { Ivory });
                    }
                }
            }
            let track = |x, y| self.shuttle + v(x, y, side * 0.687);
            bar(track(-1.59, -0.048), track(1.59, -0.048), 0.096, Slate);
            for s in [-1., 1.] {
                let foot = track(s * 0.754, 0.);
                bar(foot, foot + V::Y * 0.171, 0.082, Mustard);
                let tire = track(s * 1.30, -0.045);
                bar(tire, tire + V::Z * side * 0.154, 0.09, Slate);
            }
        }
    }

    pub(super) fn hand(&self, u: &Unit, chamber: f32, mut emit: impl FnMut(Link)) {
        let v = V::new;
        let dx = V::X * self.rack;
        let mut bar = |a, b, width, paint| emit(Link { a: a + dx, b: b + dx, width, paint });
        let axis = u.axis();
        let [start, take, ..] = u.pickup();
        let travel = u.travel(self.t);
        let grip = u.grip * chamber;
        let lamp = if self.checked > 0.5 { Skin } else { Mustard };
        if u.part == Wheel {
            let hub = v(u.end * 1.30, 0.31, u.side * 0.82) + travel;
            let reach = 0.746 * (1. - ramp(start, 0.393, self.t));
            let pad = hub + axis * (0.019 + reach);
            let cross = pad + axis * 0.093 + V::Y * 0.42;
            for sign in [-1., 1.] {
                let offset = V::X * (sign * 0.27);
                bar(pad + offset, pad + offset + axis * 0.094, 0.086, lamp);
                bar(pad + offset + axis * 0.093, cross + offset, 0.042, Ivory);
            }
            bar(cross - V::X * 0.29, cross + V::X * 0.29, 0.054, Slate);
            let mount = hub + axis * (0.285 + reach);
            bar(mount, mount + V::Y * 0.42, 0.044, Slate);
            bar(cross, cross.with_z(SIDE * u.side), 0.045, Ivory);
            let a = cross.with_z(SIDE * u.side);
            bar(a, a.with_y(TOP), 0.021, Ivory);
        } else {
            let far = if axis.y > 0. {
                TOP
            } else if axis.y < 0. {
                BOTTOM
            } else {
                SIDE
            };
            let remain = 1. - ramp(start, take.min(start + 0.082), self.t);
            let at = grip + travel + axis * ((far.abs() - 0.20 - axis.dot(grip)) * remain);
            let carriage = at + axis * (far.abs() - axis.dot(at));
            bar(at, at + axis * 0.048, if u.part == Harness { 0.036 } else { 0.083 }, lamp);
            bar(at + axis * 0.048, carriage, 0.031, Ivory);
            if axis.y == 0. {
                let rail = if matches!(u.part, Door | Pane) { TOP } else { BOTTOM };
                bar(carriage, carriage.with_y(rail), 0.018, Ivory);
            } else {
                if u.side == 0. {
                    bar(carriage.with_z(-SIDE), carriage.with_z(SIDE), 0.024, Slate);
                } else {
                    bar(carriage, carriage.with_z(SIDE * u.side), 0.024, Slate);
                }
            }
        }
    }

    pub fn show(&self, b: &mut Bench, units: &[Unit], chamber: f32) {
        self.frame(|link| link.show(b));
        for u in units {
            if u.part != Body {
                self.hand(u, chamber, |link| link.show(b));
                if u.part == Wheel {
                    self.driver(b, u);
                }
                if !self.loaded {
                    continue;
                }
            }
            let at = self.offset(u);
            let pose = b.base * Affine3A::from_translation(at) * Affine3A::from_scale(V::splat(chamber));
            let mut instance = Instance::new(pose).seams(0.).tag(u.mesh.0);
            if u.part == Wheel && self.roll != 0. {
                let axle = Affine3A::from_translation(V::new(u.end * 1.30, 0.31, 0.) / chamber);
                instance = instance.moved(axle * Affine3A::from_rotation_z(self.roll) * axle.inverse());
            }
            // A separate slate finish identifies the six outer shields.
            if u.part == Guard {
                instance = instance.paint(Slate);
            }
            if u.part == Body && self.pulse > 0. && self.pulse < 1. {
                instance.extent = [(self.pulse * 65535.) as u16, 0xa701];
            }
            b.out.draw(u.mesh, instance);
        }
    }

    fn driver(&self, b: &mut Bench, u: &Unit) {
        let side = u.side;
        let r = self.t;
        let hub = V::new(1.3 * u.end + self.rack, 0.31, 0.82 * side) + u.travel(r);
        let wheel = self.loaded.then_some(self.incoming);
        let parked = 0.746 * (1. - ramp(u.pickup()[0], 0.393, r));
        let axis = V::Z * side;
        let count = apm_core::body::PARTS[0].screws;
        for i in 0..count {
            let at = hub
                + Quat::from_rotation_z(self.roll + i as f32 * std::f32::consts::TAU / count as f32)
                    * V::Y
                    * 0.083;
            let f = r - 0.004 * i as f32;
            let turn = ramp(0.432, 0.472, f) * std::f32::consts::FRAC_PI_2 * side;
            let q = Quat::from_rotation_z(turn + self.roll);
            if let Some(slide) = wheel {
                let at = at + slide;
                b.rod(at - axis * 0.032, at, 0.041, Slate);
                b.rod(at, at + axis * 0.011, 0.029, Mustard);
                b.mesh(b.kits.mill.slab, at + axis * 0.012, V::new(0.023, 0.005, 0.003), q, Slate);
            }
            let reach = (0.133 + parked) * (1. - window(0.37, 0.43, 0.474, 0.512, f));
            let tip = at + axis * (0.014 + reach);
            b.mesh(b.kits.mill.slab, tip + axis * 0.012, V::new(0.022, 0.005, 0.025), q, Coral);
            b.rod(tip + axis * 0.025, tip + axis * 0.096, 0.015, Slate);
            b.rod(tip + axis * 0.096, tip + axis * 0.132, 0.032, Ivory);
            b.rod(tip + axis * 0.132, at + axis * (0.285 + parked), 0.019, Slate);
        }
        let mount = hub + axis * (0.285 + parked);
        b.rod(mount, mount + axis * 0.041, 0.21, Ivory);
    }
}

#[cfg(test)]
mod clearance;

impl Pose {
    pub(crate) fn station(&self, mut emit: impl FnMut(Link)) {
        let v = V::new;
        let mut bar = |a, b, width, paint| emit(Link { a, b, width, paint });
        let (c, s) = (self.test, self.reuse);
        bar(v(TEST, 2.87, -1.24), v(TEST, 2.87, 1.24), 0.13, Slate);
        bar(v(TEST + 2.605, 1.35, -2.47), v(TEST + 2.605, 1.35, 0.), 0.08, Slate);
        bar(v(TEST + 2.605, -1.22, -2.47), v(TEST + 2.605, 1.35, -2.47), 0.10, Slate);
        for sign in [-1., 1.] {
            for x in [-0.78, 0.78] {
                let release = if s < -1.5 { ramp(1.14, 1.33, c) } else { 0. };
                let hook = ramp(-0.05, 0.026, c) * (1. - release);
                let center = TEST + (DOCK - TEST) * ramp(0.08, 0.41, s);
                let at = v(center + x, 2.53 + (self.body.y + 0.29 - 2.53) * hook, sign * (1.05 - 0.135 * hook));
                let beam = at.with_y(2.77);
                bar(at, beam, 0.017, Slate);
                bar(beam - V::Y * 0.095, beam + V::Y * 0.095, 0.17, if c < 0.60 { Mustard } else { Skin });
                bar(at - V::Y * 0.05, at + V::Y * 0.05, 0.08, Slate);
                bar(at, at - V::Z * sign * 0.068, 0.062, Mustard);
            }
        }
        let load = window(0.54, 0.635, 0.65, 0.68, c);
        let jack = v(TEST, 2.35 - 0.596 * load, 0.);
        bar(jack, jack.with_y(2.86), 0.125, Slate);
        bar(jack - V::Y * 0.06, jack + V::Y * 0.06, 0.54, Mustard);
        let pivot = v(TEST + 2.605, 1.35, 0.);
        let head = pivot
            + Quat::from_rotation_z(-3.12 + 2.224 * window(0.53, 0.65, 0.734, 0.815, c))
                * v(0., -0.37 - 0.39 * window(0.65, 0.692, 0.695, 0.734, c), 0.);
        bar(pivot, head, 0.058, Slate);
        bar(head - V::X * 0.086, head + V::X * 0.086, 0.144, Coral);
    }
}
