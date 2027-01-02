//! The film of water behind the works that carries their heat away, and the ribs in it that let acetylene through to them.
//!
//! Every row of blocks in the factory is as long as the next, so all mills end at one plane: the back of the factory.
//! Lengths are those of the first chamber of the works, 1.3 micrometres, unless they say otherwise.

use apm_core::{
    heat::{self, Jacket},
    supply::{self, RIBS},
};
use apm_geom::{Paint, machines::DEPTH};
use glam::{Affine3A, Quat, Vec3};

use super::{Painter, Place, mills};
use crate::{ease::ramp, frame::Instance, journey::WORKS};

/// Where the wall begins that all mills end at, how thick it is, and how thick the film is. It is as close as the mills allow:
/// heat has to cross whatever is in between.
pub(crate) const WALL: [f32; 2] = [-224.0, 0.30];
const FILM: f32 = length(heat::GAP);
/// The outer wall.
const OUTER: f32 = 1.2;
/// The radius of a rib inside, how thick its wall is, and from one to the next.
const RIB: [f32; 3] = [0.5 * length(RIBS.wide), 0.16, length(RIBS.apart)];
/// Where the middle of one of them is: where it does not hide the middle of the picture.
const RIB_AT: f32 = -2.9;
/// How many specks of gas there are in each stretch of one.
const GAS: u32 = 90;
/// Stripes of water, each as warm as the simulation says.
const STRIPES: usize = 96;
/// Specks that drift with the water: so many in each stretch of this length. It must not depend on the view. The water has
/// come so far that all of them would change places with the slightest change.
const SPECKS: u32 = 260;
const STRETCH: f64 = 24.0;
/// They are drawn if the film is so many pixels thick.
const SPECKS_FROM: [f32; 2] = [60.0, 140.0];
/// The film is drawn from so many pixels on.
const THINNEST: [f32; 2] = [5.0, 16.0];
/// It is left out if its near edge is further to the side than this, compared to how far away it is.
const ASIDE: [f32; 2] = [3.0, 4.0];

/// Metres in the lengths used here.
const fn length(metres: f64) -> f32 {
    (metres / (WORKS * 1e-9)) as f32
}

impl Painter<'_> {
    /// Draws the film behind the works, whose first chamber is, or would be, at `works`.
    pub(super) fn jacket(&mut self, works: &Place, cycles: f64) {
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
            self.out.draw(slab, look(Instance::new(works.put(pose)).fade(fade)));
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
        let speed = f64::from(length(heat::FILM[1]));
        let faint = fade.max(1.0 - ramp(SPECKS_FROM[0], SPECKS_FROM[1], width));
        let specks = if faint < 1.0 { 0..SPECKS } else { 0..0 };
        for speck in specks {
            let random = |stream: u32| mills::noise(speck, stream);
            let across = 0.03 + 0.94 * random(1);
            let flow = Jacket::flow(f64::from(across));
            let gone = seconds * speed * flow + f64::from(random(2)) * STRETCH;
            let x = hot - FILM * across;
            // Drawn out as far as they move in a moment.
            let size = [0.05, 0.05 + 0.32 * flow as f32];
            let z = [cut[1], cut[1] + 0.03];
            for (number, y) in in_sight(gone, sheet.0) {
                let look = tag(100 + speck + SPECKS * number, Paint::Hydrogen);
                draw(x, x - size[0], [y, y + size[1]], z, &|i| look(i).fade(faint));
            }
        }
        // Ribs are cut open as well: we see into them, a hair in front of everything else.
        let front = |layer: f32| [0.5 * DEPTH, 0.5 * DEPTH + 0.004 * layer];
        let ends = [WALL[0], hot - FILM - OUTER];
        let ribs =
            ((sheet.0[0] - RIB_AT) / RIB[2]).ceil() as i32..=((sheet.0[1] - RIB_AT) / RIB[2]).floor() as i32;
        for (number, rib) in (0..).zip(ribs) {
            let middle = RIB_AT + RIB[2] * rib as f32;
            let tag = |part: u32, paint: Paint| tag(1_000_000 + 10_000 * number + part, paint);
            draw(ends[0], ends[1], [middle - RIB[0], middle + RIB[0]], front(1.0), &tag(0, Paint::Frame));
            for (part, side) in [(1, -1.0), (2, 1.0)] {
                let y = [middle + side * RIB[0], middle + side * (RIB[0] + RIB[1])];
                let y = [y[0].min(y[1]), y[0].max(y[1])];
                draw(ends[0], ends[1], y, front(2.0), &tag(part, Paint::Ivory));
            }
            for speck in if faint < 1.0 { 0..GAS } else { 0..0 } {
                let random = |stream: u32| mills::noise(10_000 + speck + GAS * number, stream);
                let off = 1.8 * random(1) - 0.9;
                // Fastest in the middle, and not at all at the wall.
                let gone = seconds * f64::from(length(supply::speed_a_day())) * f64::from(2.0 * (1.0 - off * off));
                let y = middle + RIB[0] * off;
                for (number, x) in in_sight(gone + f64::from(random(2)) * STRETCH, [ends[1], ends[0] - 0.1]) {
                    let look = tag(10 + speck + GAS * (number % 256), Paint::Carbon);
                    draw(x + 0.12, x, [y - 0.03, y + 0.03], front(3.0), &|i| look(i).fade(faint));
                }
            }
        }
    }
}

/// Where in the picture the copies of a speck are, one in each stretch of water, when it has `gone` so far. Each has a
/// number that it keeps.
fn in_sight(gone: f64, [low, high]: [f32; 2]) -> impl Iterator<Item = (u32, f32)> {
    let first = ((f64::from(low) - gone) / STRETCH).ceil() as i64;
    (first..)
        .map(move |n| (n.rem_euclid(1 << 10) as u32, (gone + n as f64 * STRETCH) as f32))
        .take_while(move |(_, y)| *y < high)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mills grow with every step that is added to a row. Then the wall has to move as well.
    #[test]
    fn the_wall_stands_right_behind_the_mills() {
        let room = mills::end_in_works() - WALL[0];
        assert!((0.0..1.0).contains(&room), "{room}");
    }

    #[test]
    fn specks_stay_where_they_are_when_the_view_changes() {
        // About as far as the water has come when we look at it in the tour.
        let gone = 14_355_962.424;
        let seen = |half: f32| in_sight(gone, [-half, half]).collect::<Vec<_>>();
        let wide = seen(100.0);
        for half in (1..100).map(|n| n as f32) {
            assert!(seen(half).iter().all(|speck| wide.contains(speck)), "{half}");
        }
        let count = wide.len() as f64;
        assert!((count * STRETCH - 200.0).abs() <= STRETCH, "{count}");
    }
}
