//! Where everything is in a chamber of [`Method::Line`]: parts that close up while they flow through, and the
//! three presses that make them. A part slides out of its hatch on a tongue, or, from a bottom hatch, up a ramp. The
//! presses take the bars from there, and push them together. A pusher on the table brings the product out.
//!
//! What happens depends only on how far the product has come, so times are given as places: the position `x` of
//! the product's centre along the flow, in chamber units.
//!
//! [`Method::Line`]: apm_core::Method::Line

use apm_core::line;
use apm_geom::machines::{DEPTH, HEIGHT, PAD, RISE, STAND, TABLE};
use glam::{Affine3A, Vec2, Vec3};

use super::{Handling, Painter, Place, RATIO, Work, feeder_center, home, is_real, maker, slot, split, waiting};
use crate::{
    ease::{linstep, ramp, window},
    frame::Instance,
    library::ProductKit,
};

/// Where the last parts have come out of the hatches.
const OUT: f32 = -0.155;
/// The parts of each bar have closed up by here.
const BARS: f32 = -0.105;
/// The presses have taken hold of the bars' rear ends by here.
const HELD: f32 = -0.06;
/// Over this stretch, bars close sideways into slabs.
const SLABS: [f32; 2] = [HELD, 0.09];
/// Over this stretch, slabs close downwards into the product.
const PRODUCT: [f32; 2] = [-0.03, 0.14];
/// The presses follow the finished product until here, on their way out between the rows, and then turn back.
const BACK: f32 = 0.20;

/// How far a part comes along before it has caught up with the one ahead.
const CATCH: f32 = BARS - OUT;
/// Over this stretch the pusher comes up behind the product, and over this one it goes down again.
const PUSHED: [[f32; 2]; 2] = [[0.15, 0.20], [0.77, 0.82]];
/// The tongues under the parts from the upper hatches reach out along the first of these stretches, with the foremost
/// part. They draw back along the second: when the last part has joined the others, and before the bars move down.
const REACH: [[f32; 2]; 2] = [[-0.595, -0.325], [BARS, -0.015]];
/// How far the tongues reach out.
const TONGUE: f32 = 0.18;

/// How thick those tongues are compared with the ledge that they slide out of. Any thinner, the smallest would shake, and
/// stick to whatever they touch.
const THICK: f32 = 6.2;
/// How thick a ledge is.
const LEDGE: f32 = 0.010 / RATIO as f32;

/// Half the thickness of a press along the flow.
pub const PRESS: f32 = PAD.x;
/// Where the presses wait for a bar's rear end to pass.
const WAITING: f32 = -0.478;

/// Where the centre of a product is at `phase`.
pub fn center(phase: f32) -> f32 {
    line::center(f64::from(phase)) as f32
}

/// Phases since something was finished that ends when the product's centre is at `x`.
fn since(x: f32, phase: f32) -> f32 {
    phase - line::phase_at(f64::from(x)) as f32
}

/// How long ago the part in column `i` (2 is the foremost) was taken over from its feeder.
pub fn waited(i: usize, phase: f32) -> f32 {
    phase - line::taken_over(RATIO - 1 - i) as f32
}

/// How long ago each of the three joints of a product was closed: bars, slabs, and the whole.
pub fn joined(phase: f32) -> [f32; 3] {
    [BARS, SLABS[1], PRODUCT[1]].map(|x| since(x, phase))
}

/// Where the centre of a part is. It is taken over at `from`, and belongs at `home` in a product that stands at
/// [`STAND`]; `column` and `row` count along the flow and upwards.
pub fn part(from: Vec3, home: Vec3, [column, row]: [usize; 2], phase: f32) -> Vec3 {
    let x = center(phase);
    let taken = line::taken_over(RATIO - 1 - column) as f32;
    let seat = home + Vec3::X * (x - STAND);
    // How far from its seat it starts. That shrinks to nothing, along each axis in its own time.
    let gap = from - (home + Vec3::X * (center(taken) - STAND));
    let along = seat.x + gap.x * (1.0 - ramp(center(taken), center(taken) + CATCH, x));
    let settled = if row == 0 { ramp(RISE[0], RISE[1], along) } else { ramp(PRODUCT[0], PRODUCT[1], x) };
    Vec3::new(along, seat.y + gap.y * (1.0 - settled), seat.z + gap.z * (1.0 - ramp(SLABS[0], SLABS[1], x)))
}

/// How far the tongues under the upper hatches have been put out.
pub fn tongue(x: f32) -> f32 {
    let [[a, b], [c, d]] = REACH;
    TONGUE * window(a, b, c, d, x)
}

/// How far the pusher behind a product is up.
fn pushed(x: f32) -> f32 {
    let [[a, b], [c, d]] = PUSHED;
    window(a, b, c, d, x)
}

/// Where the three pads of a press are, for the bars in one row.
pub struct Press {
    /// Along the flow, and up.
    pub at: [f32; 2],
    /// Where each pad is along the rod: a fraction of the way from the hatches' spacing to the bars' own.
    pub closed: f32,
}

/// How far a product moves on while the presses get out of the way of the next.
const CLEARING: f32 = 0.145;

/// Where the press for a row of bars is. It takes hold of their rear ends, which are at `rear` along the flow, moves
/// with them until the product is whole, and then goes back between the rows
/// to wait for the next. The middles of the bars came out of the hatches at height `out`, are now at `bar`, and will
/// end up at `seat`. `phase` runs from [`grasp`].
pub fn press(rear: f32, [out, bar, seat]: [f32; 3], phase: f32) -> Press {
    let x = center(phase);
    // Halfway between the parts of this row and the tongues of the next one up, or below the ceiling. (Some rows rise a
    // little on their way.)
    let room = 0.5 * (HEIGHT / RATIO as f32 - THICK * LEDGE);
    let above = (0.5 * (out + out.max(seat)) + room).min(0.5 * HEIGHT - 0.036);
    let next = OUT + line::PITCH as f32;
    // Out of the way before the next product arrives. All rows let go at the same pace, or one would run into the next.
    let clear = PRODUCT[1] + CLEARING;
    let hold = ramp(OUT, HELD, x) * (1.0 - ramp(PRODUCT[1], clear, x));
    let back = ramp(BACK, next, x);
    let held = rear - PRESS - 0.001;
    Press {
        // It follows a bar as soon as that has passed, and then moves up or down behind it.
        at: [held.max(WAITING) * (1.0 - back) + WAITING * back, above + (bar - above) * hold],
        closed: ramp(SLABS[0], SLABS[1], x) * (1.0 - ramp(BACK, next, x)),
    }
}

/// The phase at which presses take hold: they serve the product that passed it last.
pub fn grasp() -> f64 {
    line::phase_at(f64::from(OUT))
}

/// Distance from the centre line of the bar in depth column `k` (0 is at the back), when `closed` by a press.
pub fn lane(k: usize, width: f32, closed: f32) -> f32 {
    let apart = DEPTH / RATIO as f32;
    (k as f32 - 1.0) * (apart + (width - apart) * closed)
}

/// How quickly a part gets over being new, compared with a chamber that has arms: there is less time.
const HASTE: f32 = 0.3;
/// How long the light of a new joint lasts, in periods.
const GLOW: f32 = 0.10;
/// Where a finished product has gone from view: it leaves over the dock.
pub(super) const GONE: [f32; 2] = [0.87, 1.22];

/// Pushers go round: down at the exit, back under the table, and up behind the next product but a few.
fn pusher_number(product: i64) -> u32 {
    product.rem_euclid(4) as u32
}

impl Painter<'_> {
    /// The parts and the presses of a chamber.
    pub(super) fn line<'w>(
        &mut self,
        stage: i32,
        place: &Place,
        cycles: f64,
        work: &dyn Fn(i64) -> Work<'w>,
        width: f32,
        haze: f32,
    ) {
        // Every product that has parts in the chamber and has not been handed on.
        let first = (cycles - 1.0).floor() as i64 + 1;
        for product in first..=(cycles - line::FIRST_PART).floor() as i64 {
            let phase = (cycles - product as f64) as f32;
            self.flowing(stage, place, (work(product), pusher_number(product)), phase, width, haze);
        }
        if width > self.eye.least.joints {
            let product = (cycles - grasp()).floor();
            self.presses(place, work(product as i64), (cycles - product) as f32, width, haze);
            self.tongues(place, cycles, width, haze);
        }
    }

    /// The parts of one product.
    fn flowing(
        &mut self,
        stage: i32,
        place: &Place,
        (work, number): (Work<'_>, u32),
        phase: f32,
        width: f32,
        haze: f32,
    ) {
        let cubes = self.cubes(stage, width, place.mirrored);
        let x = center(phase);
        if width > self.eye.least.joints && is_real(work) {
            let up = if stage == 0 { ramp(PUSHED[0][0], PUSHED[0][1], x) } else { pushed(x) };
            let rear = self.rear(work, place, width) + x - STAND;
            self.pusher(place, number, Vec2::X * rear, up, width, |part| part.haze(haze));
        }
        for cell in 0..RATIO.pow(3) {
            let [i, j, k] = split(cell);
            let waited = waited(i, phase);
            if waited < 0.0 {
                continue;
            }
            // The mill behind this hatch may work for the next one.
            if self.is_works && self.latches.lends(maker(place, cell)) {
                continue;
            }
            let Some(kit) = work.part(cell, cubes, place.mirrored) else { continue };
            let home = home(&kit);
            let shift = part(waiting(k + RATIO * j, &kit), home, [i, j], phase) - home;
            let light = |since: f32| linstep(-0.03, 0.0, since) * (1.0 - linstep(0.0, GLOW, since));
            let glow = joined(phase).map(light).into_iter().fold(0.0, f32::max);
            // Once everything is bonded, the outermost product's joints are no longer visible.
            let bonded = if stage == 0 { ramp(0.25, 0.60, center(phase)) } else { 0.0 };
            let handling = Handling {
                shift,
                tipped: 0.0,
                size: 1.0,
                waited: waited * HASTE,
                placed: x - BARS,
                glow,
                bonded,
                locked: 1.0 - ramp(0.10, 0.20, center(phase)),
            };
            self.part(stage, place, work, (cell, kit), handling, width, haze);
        }
    }

    /// What the parts from the upper hatches slide out on: a longer tongue inside each feeder's ledge.
    fn tongues(&mut self, place: &Place, cycles: f64, width: f32, haze: f32) {
        let start = line::phase_at(f64::from(REACH[0][0]));
        let out = tongue(center((start + (cycles - start).rem_euclid(1.0)) as f32));
        let shrink = 1.0 / RATIO as f32;
        for hatch in RATIO..RATIO * RATIO {
            // A little narrower than the ledge, and a hair lower.
            let size = Vec3::new(1.0, THICK, 0.8) * shrink * self.eye.least.emergence(width).max(1e-3);
            let at =
                feeder_center(hatch) + Vec3::new(0.5, TABLE, 0.0) * shrink + Vec3::new(out - 0.002, -4e-4, 0.0);
            let pose = Affine3A::from_scale_rotation_translation(size, glam::Quat::IDENTITY, at);
            let slot = slot::TONGUES + (hatch - RATIO) as u32;
            self.out.draw(self.kits.fixtures.ledge, place.instance(slot, pose).haze(haze));
        }
    }

    /// Three rods with three pads each, and the carriages that move them along the back wall.
    fn presses(&mut self, place: &Place, work: Work<'_>, phase: f32, width: f32, haze: f32) {
        let [rod, pad] = self.kits.fixtures.press;
        let small = Vec3::splat(self.eye.least.emergence(width).max(1e-3));
        for row in 0..RATIO {
            // Any part in the row shows where its bars are. Without one there is nothing to press: wait.
            let bars = |k: usize| {
                (0..RATIO)
                    .find_map(|i| work.part(i + RATIO * (row + RATIO * k), self.kits.cubes(width), place.mirrored))
            };
            let bar = (0..RATIO).find_map(bars);
            let (press, wide) = match &bar {
                Some(kit) => {
                    let hatch = RATIO * row + 1;
                    let bar = |phase: f32| part(waiting(hatch, kit), home(kit), [0, row], phase);
                    let heights = [line::taken_over(RATIO - 1) as f32, phase, 1.0].map(|phase| bar(phase).y);
                    (press(bar(phase).x - kit.half.x, heights, phase), 2.0 * kit.half.z)
                }
                None => {
                    let out = feeder_center(RATIO * row).y;
                    (press(WAITING, [out; 3], grasp() as f32), DEPTH / RATIO as f32)
                }
            };
            let [x, y] = press.at;
            let at = |z: f32| {
                Affine3A::from_scale_rotation_translation(small, glam::Quat::IDENTITY, Vec3::new(x, y, z))
            };
            let slot = slot::ARMS + 4 * row as u32;
            self.out.draw(rod, place.instance(slot, at(0.0)).haze(haze));
            for k in 0..RATIO {
                let pose = at(lane(k, wide, press.closed));
                self.out.draw(pad, place.instance(slot + 1 + k as u32, pose).haze(haze));
            }
        }
    }

    /// Finished products on their way over the dock.
    pub(super) fn leaving<'w>(&mut self, place: &Place, cycles: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let oldest = (cycles - line::phase_at(f64::from(GONE[1]))).floor() as i64 + 1;
        for product in oldest..=(cycles - 1.0).floor() as i64 {
            let x = center((cycles - product as f64) as f32);
            if is_real(work(product)) {
                let rear = self.rear(work(product), place, f32::INFINITY) + x - STAND;
                let veil = |part: Instance| part.fade(ramp(GONE[0], GONE[1], x));
                self.pusher(place, pusher_number(product), Vec2::X * rear, 1.0, f32::INFINITY, veil);
            }
            for cell in 0..RATIO.pow(3) {
                let Some(part) = work(product).part(cell, self.kits.cubes[0], place.mirrored) else { continue };
                let pose = Affine3A::from_translation(ProductKit::STAND + Vec3::X * (x - STAND)) * part.home;
                let instance = place.instance(slot::PARTS + cell as u32, pose).seams(0.0);
                part.draw(self.out, instance.fade(ramp(GONE[0], GONE[1], x)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use apm_geom::machines::{CARRIAGE, PUSHER};

    use super::*;

    /// Half the size of a part of the car.
    const HALF: Vec3 = Vec3::new(0.1016, 0.0375, 0.0455);

    fn home(cell: [usize; 3]) -> Vec3 {
        let [i, j, k] = cell.map(|index| index as f32 - 1.0);
        Vec3::new(STAND, TABLE + 3.0 * HALF.y, 0.0) + 2.0 * HALF * Vec3::new(i, j, k)
    }
    fn at([i, j, k]: [usize; 3], phase: f32) -> Vec3 {
        let hatch = feeder_center(k + 3 * j);
        let from = Vec3::new(line::TAKEN_OVER as f32, hatch.y + TABLE / 3.0 + HALF.y, hatch.z);
        part(from, home([i, j, k]), [i, j], phase)
    }
    fn heights(row: usize, phase: f32) -> [f32; 3] {
        [line::taken_over(2) as f32, phase, 1.0].map(|phase| at([0, row, 0], phase).y)
    }
    fn cells() -> impl Iterator<Item = [usize; 3]> {
        (0..27).map(|cell| [cell % 3, cell / 3 % 3, cell / 9])
    }

    #[test]
    fn parts_start_at_the_hatch_and_end_up_in_the_product() {
        for cell in cells() {
            let taken = line::taken_over(2 - cell[0]) as f32;
            assert!((at(cell, taken).x - line::TAKEN_OVER as f32).abs() < 1e-5, "{cell:?}");
            let done = home(cell) + Vec3::X * (center(1.0) - STAND);
            assert!(at(cell, 1.0).distance(done) < 1e-6, "{cell:?}");
        }
    }

    #[test]
    fn nothing_moves_much_faster_than_the_flow() {
        let step = 1e-3;
        for cell in cells() {
            let taken = line::taken_over(2 - cell[0]) as f32;
            let steps = ((1.0 - taken) / step) as usize;
            for phase in (0..steps).map(|i| taken + i as f32 * step) {
                let speed = at(cell, phase).distance(at(cell, phase + step)) / step / line::PITCH as f32;
                assert!(speed < 2.6, "{cell:?} goes {speed} times as fast at {phase}");
            }
        }
        for (row, step_at) in (0..3).flat_map(|row| (0..1000).map(move |i| (row, i as f32 * step))) {
            let place = |phase: f32| {
                let Press { at: [x, y], .. } =
                    press(at([0, row, 0], phase).x - HALF.x, heights(row, phase), phase);
                Vec3::new(x, y, 0.0)
            };
            let phase = grasp() as f32 + step_at;
            let speed = place(phase).distance(place(phase + step)) / step / line::PITCH as f32;
            assert!(speed < 3.2, "press {row} goes {speed} times as fast at {phase}");
        }
    }

    #[test]
    fn parts_and_presses_never_run_into_each_other() {
        let overlap = |a: Vec3, half_a: Vec3, b: Vec3, half_b: Vec3| {
            ((half_a + half_b) - (a - b).abs()).min_element() // positive when they do
        };
        for step in 0..400 {
            let phase = step as f32 / 400.0 + grasp() as f32;
            // This product, the ones around it, and the presses.
            let mut boxes = Vec::new();
            for product in -1..=2 {
                let phase = phase + product as f32;
                boxes.extend(
                    cells()
                        .filter(|cell| waited(cell[0], phase) >= 0.0 && phase <= 1.0)
                        .map(|cell| (format!("{product}: {cell:?}"), at(cell, phase), HALF)),
                );
            }
            for product in -1..=2 {
                let x = center(phase + product as f32);
                if pushed(x) > 0.0 {
                    boxes.push((format!("pusher of {product}"), pusher(x).0, pusher(x).1));
                }
            }
            for row in 0..3 {
                let press = press(at([0, row, 0], phase).x - HALF.x, heights(row, phase), phase);
                for k in 0..3 {
                    let pad = Vec3::new(press.at[0], press.at[1], lane(k, 2.0 * HALF.z, press.closed));
                    boxes.push((format!("pad {row} {k}"), pad, PAD));
                }
            }
            for (i, (a, at_a, half_a)) in boxes.iter().enumerate() {
                for (b, at_b, half_b) in &boxes[i + 1..] {
                    let depth = overlap(*at_a, *half_a, *at_b, *half_b);
                    assert!(depth < 1e-4, "{a} and {b} overlap by {depth} at {phase}");
                }
            }
        }
    }

    /// Whatever the size of the parts: the flatter they are, the closer the rods of two rows come to each other.
    #[test]
    fn carriages_of_presses_never_run_into_each_other() {
        let sizes = [HALF].into_iter().chain(crate::factory::clearance::PLAIN);
        let mut closest = f32::MAX;
        for half in sizes {
            for step in 0..=1000 {
                let phase = step as f32 / 1000.0 + grasp() as f32;
                let rows = [0, 1, 2].map(|row| {
                    let hatch = feeder_center(1 + 3 * row);
                    let from = Vec3::new(line::TAKEN_OVER as f32, hatch.y + TABLE / 3.0 + half.y, hatch.z);
                    let home = Vec3::new(STAND - 2.0 * half.x, TABLE + (2 * row + 1) as f32 * half.y, 0.0);
                    let bar = |phase: f32| part(from, home, [0, row], phase);
                    let heights = [line::taken_over(2) as f32, phase, 1.0].map(|phase| bar(phase).y);
                    press(bar(phase).x - half.x, heights, phase).at
                });
                for (low, high) in [(rows[0], rows[1]), (rows[1], rows[2])] {
                    let apart = [high[0] - low[0], high[1] - low[1]].map(f32::abs);
                    if apart[0] < 2.0 * CARRIAGE.x {
                        closest = closest.min(apart[1]);
                    }
                }
            }
        }
        assert!(closest > 2.0 * CARRIAGE.y + 0.002, "{closest} apart");
    }

    /// The pusher behind the product at `x`: centre and half size.
    fn pusher(x: f32) -> (Vec3, Vec3) {
        let height = PUSHER.y * pushed(x);
        let rear = x - 3.0 * HALF.x;
        let half = Vec3::new(0.5 * PUSHER.x, 0.5 * height, PUSHER.z);
        (Vec3::new(rear - half.x - 5e-4, TABLE + half.y, 0.0), half)
    }

    /// The smallest works: heat may not shake their rods and tongues by more than an atom's width, and whatever touches
    /// something has to come off again.
    #[test]
    fn the_smallest_works_are_stiff_enough() {
        use apm_core::{
            beam::{Beam, Held, flat, sticks_beyond},
            joint::{DIAMOND_MODULUS, Faces},
        };
        use apm_geom::machines::{ROD, WALL};
        let size = 3.0 * f64::from(apm_geom::mill::BAY) * 1e-9;
        let metres = |units: f32| f64::from(units) * size;
        let modulus = DIAMOND_MODULUS;
        let rod = Beam {
            length: metres(0.5 * DEPTH - WALL + ROD.z),
            inertia: flat(metres(2.0 * ROD.y), metres(2.0 * ROD.x)),
            modulus,
            held: Held::AtBothEnds,
        };
        assert!(rod.wobble() < 0.12e-9, "rods shake by {} m", rod.wobble());
        // The ledge's two bars, in a feeder.
        let [wide, thick] = [0.8 * 0.030 / 3.0, THICK * LEDGE].map(metres);
        let tongue =
            Beam { length: metres(TONGUE), inertia: 2.0 * flat(wide, thick), modulus, held: Held::AtOneEnd };
        assert!(tongue.wobble() < 0.12e-9, "tongues shake by {} m", tongue.wobble());
        let free = |held, thick| sticks_beyond(held, thick, 1e-9, modulus, Faces::clean().energy);
        assert!(free(Held::AtOneEnd, thick) > tongue.length, "tongues stick");
        // Walls of neighbours lie back to back.
        assert!(free(Held::AtBothEnds, 2.0 * metres(WALL)) > metres(HEIGHT - 2.0 * WALL), "walls stick");
    }

    /// Tongues are thick, but still pass over the presses of the row below.
    #[test]
    fn tongues_clear_the_presses_below() {
        for row in 0..2 {
            let under = feeder_center(3 * (row + 1)).y + TABLE / 3.0 - THICK * LEDGE;
            for step in 0..1000 {
                let phase = grasp() as f32 + step as f32 * 1e-3;
                let press = press(at([0, row, 0], phase).x - HALF.x, heights(row, phase), phase);
                assert!(press.at[1] + PAD.y < under, "{} over {under}", press.at[1] + PAD.y);
            }
        }
    }

    /// No part floats: each lies on something, is held by a press, or sticks to one that does or is.
    #[test]
    fn something_holds_every_part() {
        let touch =
            |a: Vec3, half_a: Vec3, b: Vec3, half_b: Vec3| ((a - b).abs() - half_a - half_b).max_element() < 2e-3;
        let ends = |min: Vec3, max: Vec3| (0.5 * (min + max), 0.5 * (max - min));
        let taken = line::taken_over(0) as f32;
        for step in 0..=1000 {
            let phase = taken + (1.0 - taken) * step as f32 / 1000.0;
            let x = center(phase);
            // The table with the plates beside it, and the ramp that leads up to it.
            let mut holds = vec![ends(Vec3::new(-0.17, TABLE - 0.01, -0.26), Vec3::new(0.88, TABLE, 0.26))];
            holds.push(ends(Vec3::new(-0.5, TABLE - 0.031, -0.26), Vec3::new(-0.17, TABLE, 0.26)));
            for hatch in 3..9 {
                let middle = feeder_center(hatch) + Vec3::Y * TABLE / 3.0;
                let tip = -0.5 + 0.38 / 3.0 + tongue(x);
                let (from, to) = (Vec3::new(-0.5, middle.y - 0.003, middle.z - 0.02), middle + Vec3::Z * 0.02);
                holds.push(ends(from, Vec3::new(tip, to.y, to.z)));
            }
            if (HELD - 0.02..=PRODUCT[1]).contains(&x) {
                for row in 0..3 {
                    let press = press(at([0, row, 0], phase).x - HALF.x, heights(row, phase), phase);
                    let pad = |k| Vec3::new(press.at[0], press.at[1], lane(k, 2.0 * HALF.z, press.closed));
                    holds.extend((0..3).map(|k| (pad(k), PAD)));
                }
            }
            let parts: Vec<_> = cells().filter(|cell| waited(cell[0], phase) >= 0.0).collect();
            let place = |cell: &[usize; 3]| at(*cell, phase);
            let mut held: Vec<bool> = parts
                .iter()
                .map(|cell| holds.iter().any(|&(b, half)| touch(place(cell), HALF, b, half)))
                .collect();
            for _ in 0..parts.len() {
                for (n, cell) in parts.iter().enumerate() {
                    let sticks = |(other, held): (&[usize; 3], &bool)| {
                        *held && touch(place(cell), HALF, place(other), HALF)
                    };
                    held[n] = held[n] || parts.iter().zip(&held).any(sticks);
                }
            }
            let floating: Vec<_> = parts.iter().zip(&held).filter(|(_, held)| !**held).collect();
            assert!(floating.is_empty(), "at {x}: {floating:?}");
        }
    }
}
