//! The film of water behind the works that carries their heat away.
//!
//! Every row of blocks in the factory is as long as the next, so all mills end at one plane: the back of the factory.
//! Lengths are those of the first chamber of the works, 1.3 micrometres, unless they say otherwise.

use apm_core::heat::Jacket;
use apm_geom::{Paint, machines::DEPTH};
use glam::{Affine3A, Quat, Vec3};

use super::{Painter, Place, mills};
use crate::{ease::ramp, frame::Instance, journey::WORKS};

/// Where the wall begins that all mills end at, how thick it is, and how thick the film is.
pub(super) const WALL: [f32; 2] = [-2.65, 0.30];
const FILM: f32 = (20e-6 / (WORKS * 1e-9)) as f32;
/// The outer wall.
const OUTER: f32 = 1.2;
/// Stripes of water, each as warm as the simulation says.
const STRIPES: usize = 96;
/// Specks that drift with the water.
const SPECKS: u32 = 260;
/// The film is drawn from so many pixels on.
const THINNEST: [f32; 2] = [5.0, 16.0];
/// It is left out if its near edge is further to the side than this, compared to how far away it is.
const ASIDE: [f32; 2] = [3.0, 4.0];

impl Painter<'_> {
    /// Draws the film behind the works, whose first chamber is, or would be, at `works`.
    pub(super) fn jacket(&mut self, works: &Place, cycles: f64) {
        debug_assert!(WALL[0] < mills::end_in_works());
        let face = Vec3::new(WALL[0] - 0.5 * FILM, 0.0, 0.5 * DEPTH);
        let width = self.eye.pixels(works.point(face.with_y(0.0)), FILM * works.scale);
        let fade = 1.0 - ramp(THINNEST[0], THINNEST[1], width);
        // From the chambers in front of the works it is too far to the side for any screen to show it.
        let edge = works.point(face.with_x(WALL[0]));
        let fade = fade.max(ramp(ASIDE[0], ASIDE[1], -edge.x / edge.z.abs()));
        if fade >= 1.0 {
            return;
        }
        // As much of it as the picture shows, and some more.
        let tall = 1.6 * self.eye.tan_half.y * works.point(face).length() / works.scale;
        let middle = -works.at.y / works.scale;
        let deep = 0.8 * tall;
        let slab = self.kits.mill.slab;
        let mut draw = |from: f32, to: f32, y: [f32; 2], z: [f32; 2], look: &dyn Fn(Instance) -> Instance| {
            let (low, high) = (Vec3::new(to, y[0], z[0]), Vec3::new(from, y[1], z[1]));
            let pose = Affine3A::from_scale_rotation_translation(high - low, Quat::IDENTITY, 0.5 * (low + high));
            self.out.draw(slab, look(Instance::new(works.put(pose))).fade(fade));
        };
        let sheet = ([middle - tall, middle + tall], [0.5 * DEPTH - deep, 0.5 * DEPTH]);
        let tag = |number: u32, paint: Paint| move |i: Instance| i.tag(7_000_000 + number).paint(paint);

        let hot = WALL[0] - WALL[1];
        draw(WALL[0], hot, sheet.0, sheet.1, &tag(0, Paint::Slate));
        draw(hot - FILM, hot - FILM - OUTER, sheet.0, sheet.1, &tag(1, Paint::Slate));
        // The water is cut open at the window, a little behind the walls.
        let cut = [sheet.1[0], sheet.1[1] - 0.05];
        for stripe in 0..STRIPES {
            let at = |n: usize| hot - FILM * n as f32 / STRIPES as f32;
            let warmth = Jacket::warmth((stripe as f64 + 0.5) / STRIPES as f64) as f32;
            let water = tag(2, Paint::Nitrogen);
            draw(at(stripe), at(stripe + 1), sheet.0, cut, &|i| water(i).heat(self.heat.max(0.25) * warmth));
        }
        // Real time, as the clock of a factory for cars tells it.
        let seconds = cycles * apm_core::Factory::demo().stage(0).period;
        let speed = 0.5 / (WORKS * 1e-9);
        let lap = f64::from(2.0 * tall);
        for speck in 0..SPECKS {
            let random = |stream: u32| mills::noise(speck, stream);
            let across = 0.03 + 0.94 * random(1);
            let gone = seconds * speed * Jacket::flow(f64::from(across));
            let y = (f64::from(random(2)) * lap + gone).rem_euclid(lap) as f32 + middle - tall;
            let x = hot - FILM * across;
            // Drawn out as far as they move in a moment.
            let long = 0.05 + 0.32 * Jacket::flow(f64::from(across)) as f32;
            let size = [0.05, long];
            let z = [cut[1], cut[1] + 0.03];
            draw(x, x - size[0], [y, y + size[1]], z, &tag(100 + speck, Paint::Hydrogen));
        }
    }
}
