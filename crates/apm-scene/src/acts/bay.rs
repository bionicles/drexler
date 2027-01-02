//! In metres, relative to the sill supports in the service bay.
use super::recycler::ARRIVING;
use crate::{
    Frame, Instance,
    ease::{ramp, window},
    factory::DOCKED,
    library::Kits,
    service::{
        Bench,
        rack::{DOCK, Pose, TEST},
    },
    shot::{Reel, Shot},
    timeline::Cues,
};
use Vec3 as V;
use apm_geom::{Paint::*, machines::TABLE};
use glam::{Affine3A, Quat, Vec3};

const M: f32 = 1. / 6.4;
const RUN: f32 = -DOCK;

const ORIGIN: Vec3 = Vec3::new(DOCKED + RUN * M, TABLE, 0.);
const MILL: f32 = 7.65;
const AXLE: Vec3 = Vec3::new(1.3, 0.31, 0.82);

pub(super) fn camera(cues: &Cues, reel: Reel) -> Reel {
    let within = |line: &str, f: f32| cues.start(line) + f * (cues.end(line) - cues.start(line));
    let view = |center: Vec3, w: f32, yaw: f32, up: f32| {
        Shot::new(ORIGIN + center * M, Vec3::new(w, 0.53 * w, 0.46 * w) * M, [yaw, yaw * 1.35], [up, up + 4.])
    };
    let wheel = |w| view(AXLE, w, 14., 6.);
    let whole = |w| view(V::new(0., 0.68, 0.), w, 23., 16.);
    let test = |x, w| view(V::new(x, 1., 0.), w, 14., 8.);
    let bank = |w| view(V::new(3.91, 0.67, -0.12), w, 27., 17.);
    reel.at(within("reverse", 0.23), ARRIVING)
        .at(within("reverse", 0.32), whole(2.36))
        .at(within("reverse", 0.382), wheel(0.35))
        .at(within("reverse", 0.43), view(AXLE + V::Y * 0.083, 0.078, 23., 10.))
        .at(within("reverse", 0.483), view(AXLE + V::Y * 0.083, 0.088, 27., 10.))
        .at(within("reverse", 0.54), wheel(0.42))
        .at(within("reverse", 0.61), view(V::new(0.8, 0.52, 0.9), 1.6, 32., 22.))
        .at(within("reverse", 0.72), whole(3.15))
        .at(within("reverse", 0.96), view(V::new(0., 0.89, 0.), 3.42, 27., 15.))
        .at(within("parts", 0.12), view(V::new(0.30, 1.04, 1.63), 1.86, 12., 9.))
        .at(within("parts", 0.21), whole(3.))
        .at(within("parts", 0.32), bank(1.52))
        .at(within("parts", 0.45), bank(0.96))
        .at(within("parts", 0.6), bank(1.17))
        .at(within("parts", 0.84), bank(1.8))
        .at(within("parts", 0.96), view(V::new(1.45, 0.83, 0.), 3.2, 31., 14.))
        .at(within("check", 0.10), test(TEST, 2.35))
        .at(within("check", 0.30), view(V::new(TEST - 0.54, 0.91, 0.52), 1.20, 24., 14.))
        .at(within("check", 0.49), test(TEST, 2.21))
        .at(within("check", 0.63), test(TEST, 2.52))
        .at(within("check", 0.705), test(TEST + 0.52, 1.91))
        .at(within("check", 0.94), test(TEST, 2.52))
        .at(within("shelf", 0.08), test(TEST, 2.85))
        .at(within("shelf", 0.41), test(-RUN, 2.68))
        .at(within("shelf", 0.72), view(V::new(-6.1, 0.82, 0.), 5.35, 17., 14.))
        .at(within("worn", 0.11), test(MILL - 1.0, 3.42))
        .at(within("worn", 0.39), test(MILL, 2.46))
        .at(within("worn", 0.63), view(V::new(MILL + 1.03, 0., 0.), 3.16, 18., 12.))
        .at(within("worn", 0.755), view(V::new(MILL + 2.6, -0.66, 0.), 2.42, 24., 8.))
        .at(within("worn", 0.90), view(V::new(MILL + 3.86, -1.99, 0.), 0.65, 31., 16.))
        .at(cues.end("worn"), view(V::new(MILL + 6.05, -1.99, 0.), 0.33, 21., 11.))
}

#[derive(Clone)]
pub(super) struct Bay {
    cues: Cues,
}
impl Bay {
    pub fn new(cues: &Cues) -> Self {
        Self { cues: cues.clone() }
    }
    fn phase(&self, id: &str, t: f32) -> f32 {
        (t - self.cues.start(id)) / (self.cues.end(id) - self.cues.start(id))
    }

    pub fn label(&self, t: f32) -> &'static str {
        match self.phase("reverse", t) {
            f if f < 0.36 => "Return shuttle",
            f if f < 0.55 => "Wheel · quarter turn",
            f if f < 1. => "Service bay",
            _ if self.phase("parts", t) < 0.23 => "Parts rack",
            _ if self.phase("parts", t) < 1. => "Proposed crash brake",
            _ if self.phase("check", t) < 0.57 => "Suspended body",
            _ if self.phase("check", t) < 0.67 => "Load test",
            _ if self.phase("check", t) < 1. => "Tap test · vibration",
            _ if self.phase("shelf", t) < 1. => "Intact body for reuse",
            _ if self.phase("worn", t) < 0.70 => "Rejected body · crusher",
            _ => "Grain conveyor · enlarged",
        }
    }
    pub fn draw(
        &self,
        t: f32,
        turns: Option<f64>,
        remaining: Option<f32>,
        eye: Vec3,
        kits: &Kits,
        out: &mut Frame,
    ) {
        let base = Affine3A::from_translation(ORIGIN - eye) * Affine3A::from_scale(V::splat(M));
        let mut b = Bench { out, kits, base };
        let v = V::new;
        let car = &kits.products[0];
        let cycle = turns.map(|n| (n - 0.646).rem_euclid(1.) as f32);
        let [r, p, c, s, w] = ["reverse", "parts", "check", "shelf", "worn"].map(|id| self.phase(id, t));
        // Give the inner bank its cue as the voice reaches the seats.
        let r = r + 0.088 * window(0.55, 0.73, 0.81, 1.05, r);
        let mut pose = if let Some(q) = cycle { Pose::cycle(q) } else { Pose::tour(r, p, c, s) };
        if cycle.is_none()
            && let Some(distance) = remaining
        {
            let shift = V::X * (distance / M);
            pose.incoming -= shift;
            pose.body -= shift;
            pose.roll = shift.x / 0.31;
        }

        let rail_end = if cycle.is_some() { 11. } else { 2.4 };
        b.block(v(2.41, -1.22, 0.), v(9.83, 0.13, 4.83), Floor);
        let drop = cycle.map_or(0., |q| -5.4 * window(0.873, 0.99, 1.0, 1.1, q) - 5.4 * (1. - ramp(0., 0.1, q)));
        for side in [-1., 1.] {
            let z = side * 0.687;
            for (a, bx, y) in [(DOCK, TEST - 2.16, 0.), (TEST - 2.16, TEST + 2.16, drop), (TEST + 2.16, 1.72, 0.)]
            {
                b.bar(v(a, y - 0.15, z), v(bx, y - 0.15, z), 0.10, Slate);
                b.bar(v(a, y - 0.101, z), v(bx, y - 0.101, z), 0.014, Mustard);
            }
            b.bar(v(-2.38, -1.105, side * 2.22), v(rail_end, -1.105, side * 2.22), 0.09, Slate);
            b.bar(v(-RUN - 1., 2.84, side * 0.915), v(TEST + 1.18, 2.84, side * 0.915), 0.11, Slate);
        }
        for x in [DOCK - 0.97, TEST + 1.12] {
            b.bar(v(x, -1.21, -1.71), v(x, 2.84, -1.71), 0.13, Slate);
            b.bar(v(x, 2.84, -1.71), v(x, 2.84, 0.96), 0.13, Slate);
        }
        b.bar(v(DOCK - 1., -1.21, -1.71), v(-2.46, -1.21, -1.71), 0.15, Slate);
        if let Some(q) = cycle {
            // The parts train unloads inside the stores. Its return trip
            // begins with all the telescopes stowed and the shelves empty.
            b.block(v(7.9, 1.08, 2.48), v(9.6, 4.64, 0.19), Wall);
            b.block(v(7.9, 3.33, 0.), v(9.6, 0.14, 5.0), Slate);
            for z in [-2.45, 2.45] {
                b.bar(v(3.11, -1.19, z), v(3.11, 3.30, z), 0.132, Mustard);
            }
            // A lift below the weighing station feeds the body store.
            for z in [-1.28, 1.28] {
                b.block(v(TEST, -3.13, z), v(4.5, 6.02, 0.14), Wall);
            }
            for x in [TEST - 2.22, TEST + 2.22] {
                b.block(v(x, -3.2, 0.), v(0.10, 5.98, 2.52), Wall);
            }
            b.block(v(TEST, drop - 0.287, 0.), v(4.18, 0.17, 2.26), Slate);
            b.block(v(TEST, -0.18, 1.28), v(4.5, 0.08, 0.17), Mustard);
            // The exposed shelves are in front of the lift shaft.
            for x in [TEST - 2.16, TEST + 2.16] {
                for z in [1.42, 3.35] {
                    b.bar(v(x, -5.26, z), v(x, -0.39, z), 0.136, Slate);
                }
            }
            for y in [-5.19, -3.55, -1.91] {
                b.block(v(TEST, y, 2.36), v(4.4, 0.132, 2.04), Slate);
                let stock = car.body_mesh();
                let at = v(TEST, y - 0.104, 2.36);
                b.out.draw(
                    stock,
                    Instance::new(
                        base * Affine3A::from_translation(at) * Affine3A::from_scale(V::splat(car.chamber)),
                    )
                    .seams(0.)
                    .tag(740 + (y * -4.) as u32),
                );
            }
            for x in [-1.21, 1.21] {
                b.bar(v(DOCK + x, -0.18, 1.06), v(DOCK + x, -0.18, 34.), 0.134, Slate);
            }
            b.block(v(DOCK, -0.13, pose.incoming.z + 32. * ramp(0.24, 0.49, q)), v(3.58, 0.051, 1.88), Slate);
            // Continue the road behind the bay.
            b.block(v(18., -0.065, -3.2), v(40., 0.13, 1.80), Floor);
        } else {
            b.block(v(0., 0.78, -2.56), v(14.65, 4., 0.12), Wall);
        }
        if cycle.is_some() || remaining.is_some() {
            pose.show(&mut b, &car.service, car.chamber);
        } else {
            // The approaching car is still drawn by the builder.
            let mut empty = pose;
            empty.loaded = false;
            empty.show(&mut b, &car.service[1..], car.chamber);
        }
        pose.station(|l| l.show(&mut b));
        if cycle.is_some() {
            return;
        }
        // The unbuilt brake banks on a test stand beyond the nose.
        for side in [-1., 1.] {
            let hit = ramp(0.394, 0.535, p);
            for i in 0..6 {
                let collar = v(3.91, 0.46 + 0.20 * (i % 3) as f32, side * (0.23 + 0.18 * (i / 3) as f32));
                let left = collar - V::X * (0.19 + 1.59 * hit);
                b.rod(left, left + V::X * 1.94, 0.105, Ivory);
                b.rod(collar - V::X * 0.1, collar + V::X * 0.1, 0.16, if hit > 0.15 { Coral } else { Mustard });
            }
            b.block(v(3.91, 0.66, side * 0.32), v(0.095, 0.67, 0.44), Slate);
            b.bar(v(3.91, -0.89, side * 0.32), v(3.91, 0.35, side * 0.32), 0.09, Slate);
        }

        crusher(&mut b, car, w);
    }
}

impl Pose {
    pub(crate) fn tour(r: f32, p: f32, c: f32, s: f32) -> Self {
        let incoming = V::X * DOCK * (1. - ramp(0.195, 0.32, r));
        let shuttle = incoming + V::X * TEST * ramp(-0.21, -0.052, c);
        let body = shuttle + V::X * (DOCK - TEST) * ramp(0.08, 0.41, s) + V::Y * 0.42 * ramp(0.026, 0.106, c);
        Self {
            incoming,
            body,
            shuttle,
            test: c,
            reuse: s,
            checked: ramp(0., 0.072, p),
            pulse: (c - 0.692) / 0.265,
            ..Self::bench(r)
        }
    }
    pub(crate) fn cycle(q: f32) -> Self {
        let t = 0.31 + 0.69 * ((q - 0.239) / 0.397).clamp(0., 1.);
        let rack = 9.6 * window(0.667, 0.829, 0.88, 1., q);
        let incoming = V::Z * 32. * (1. - ramp(0., 0.114, q)) + V::X * DOCK * (1. - ramp(0.114, 0.239, q));
        let shuttle = incoming + V::X * TEST * ramp(0.641, 0.725, q) - V::Y * 5.4 * ramp(0.873, 0.99, q);
        let body = shuttle + V::Y * 0.42 * window(0.74, 0.767, 0.818, 0.851, q);
        Self {
            roll: 0.,
            test: (q - 0.737) * 10.,
            reuse: -2.,
            t: if q < 0.857 { t } else { 0.31 },
            rack,
            loaded: q < 0.857,
            incoming,
            shuttle,
            body,
            checked: ramp(0.633, 0.666, q),
            pulse: (q - 0.8062) / 0.022,
        }
    }
}

// The feed plane is fixed to the bite. Each strip that reaches it
// supplies a shower of chips, then a band of the enlarged conveyor.
fn crusher(b: &mut Bench, car: &crate::library::ProductKit, w: f32) {
    let v = V::new;
    let bite = MILL + 1.80;
    let feed = ((w - 0.536) / 0.219).clamp(0., 1.);
    let at = v(bite - 2. + 4. * feed, 0., 0.);
    let mut shell =
        Instance::new(b.base * Affine3A::from_translation(at) * Affine3A::from_scale(V::splat(car.chamber)))
            .seams(0.)
            .tag(601)
            .heat(0.26 * ramp(0., 0.17, w));
    shell.extent = [(feed * 65535.) as u16, 0xa702];
    b.out.draw(car.body_mesh(), shell);
    for i in 0..14 {
        let p = v(bite - 0.46 - 0.305 * i as f32, 0.06, 0.);
        b.rod(p - V::Z, p + V::Z, 0.214, Slate);
    }
    for z in [-1., 1.] {
        b.bar(v(bite - 4.64, 0., z), v(bite, 0., z), 0.12, Slate);
        for x in [bite - 4.44, bite + 0.18] {
            b.bar(v(x, -2., z), v(x, 0., z), 0.118, Slate);
        }
        b.bar(v(bite + 0.475, 1.45, z), v(bite + 0.475, -2.15, z), 0.113, Slate);
    }
    for z in [-1., 1.] {
        b.bar(v(bite + 0.475, -1.38, z), v(bite + 1.34, -1.38, z), 0.088, Slate);
    }
    let turn = 57. * w.max(0.);
    for (x, y, r, sign) in
        [(0.475, 1.02, 0.46, 1.), (0.475, 0.13, 0.385, -1.), (0.86, -1.38, 0.192, -1.), (1.29, -1.38, 0.192, 1.)]
    {
        let hub = v(bite + x, y, 0.);
        b.rod(hub - V::Z * 0.95, hub + V::Z * 0.95, 1.77 * r, Slate);
        b.rod(hub - V::Z * 1.074, hub + V::Z * 1.074, 0.69 * r, Mustard);
        for i in 0..14 {
            let q = Quat::from_rotation_z(sign * (turn * 0.4 / r + i as f32 * std::f32::consts::TAU / 14.));
            b.mesh(b.kits.mill.slab, hub + q * V::X * r * 0.929, v(0.23 * r, 0.23 * r, 1.78), q, Coral);
        }
    }
    for sign in [-1., 1.] {
        for i in 0..9 {
            let z = 0.206 * (i as f32 - 4.);
            b.bar(v(bite + 1.075 + sign * 0.39, -0.71, z), v(bite + 1.075 + sign * 0.19, -1.145, z), 0.203, Slate);
        }
    }
    let y = -2.09;
    b.block(v(bite + 3., y - 0.1, 0.), v(7.22, 0.2, 1.93), Slate);
    b.block(v(bite + 6.3, y + 0.52, 0.), v(0.94, 0.27, 2.14), Wall);
    for side in [-1., 1.] {
        b.bar(v(bite + 6.3, y, side), v(bite + 6.3, y + 0.53, side), 0.10, Slate);
    }
    for i in 0..1830u32 {
        let d = |n: u32| crate::factory::mills::noise(i, n);
        // Consecutive slices feed consecutive belt rows. Twenty grains
        // across the belt, ten more in the interstices of the first layer.
        let col = i % 30;
        let age = w - 0.544 - (i / 30) as f32 * 0.00352 - 0.00027 * d(1);
        if age < 0. {
            continue;
        }
        // Scatter the flight times while retaining the belt pitch.
        let age = age + 0.004 * (d(8) - 0.5) * window(0., 0.019, 0.056, 0.075, age);
        let chip = age < 0.075;
        let x = if chip {
            0.475 + 0.60 * ramp(0., 0.038, age) + 0.25 * (d(3) - 0.5) * window(0.01, 0.03, 0.042, 0.072, age)
        } else {
            1.075 + 22. * (age - 0.101).max(0.)
        };
        if x > 6.32 {
            continue;
        }
        let (lane, high) = if col < 20 { (col as f32 - 9.5, 0.039) } else { (col as f32 - 24., 0.103) };
        let z = lane * 0.079 + 0.005 * (d(2) - 0.5);
        let h = if chip {
            0.59 - 1.97 * (age / 0.075).powi(2)
        } else {
            -1.38 + (y + high + 1.38) * ((age - 0.075) / 0.026).min(1.)
        };
        let a = v(bite + x, h, z);
        let q = Quat::from_rotation_y(d(4) * 6.) * Quat::from_rotation_x(75. * age * if chip { 1. } else { 0. });
        let size = if chip { v(0.057, 0.025, 0.038) } else { V::splat(0.039) };
        b.mesh(b.kits.grain.unwrap()[0], a, size, q, Ivory);
    }
}
