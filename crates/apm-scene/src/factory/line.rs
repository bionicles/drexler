//! Where everything is in a chamber of [`Method::Line`]: parts that close up while they flow through, and the
//! three presses that make them.
//!
//! What happens depends only on how far the product has come, so times are given as places: the position `x` of
//! the product's centre along the flow, in chamber units.
//!
//! [`Method::Line`]: apm_core::Method::Line

use apm_core::line;
use apm_geom::machines::{DEPTH, HEIGHT, STAND};
use glam::{Affine3A, Vec3};

use super::{
    Handling, LINKS_ONLY, Painter, Place, RATIO, Work, emergence, feeder_center, home, slot, split, waiting,
};
use crate::{
    ease::{linstep, ramp},
    library::ProductKit,
};

/// Where the last parts have come out of the hatches.
const OUT: f32 = -0.155;
/// The parts of each bar have closed up by here.
const BARS: f32 = -0.08;
/// The presses have taken hold of the bars' rear ends by here.
const HELD: f32 = -0.06;
/// Over this stretch, bars close sideways into slabs.
const SLABS: [f32; 2] = [HELD, 0.09];
/// Over this stretch, slabs close downwards into the product.
const PRODUCT: [f32; 2] = [-0.06, 0.13];
/// The presses follow the finished product until here, on their way out between the rows, and then turn back.
const BACK: f32 = 0.20;
/// Over this stretch, a part from the bottom hatches rises to the height of the table: its own position.
const RISE: [f32; 2] = [-0.390, -0.285];

/// Half the thickness of a press along the flow.
pub const PRESS: f32 = 0.006;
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
    let along = seat.x + gap.x * (1.0 - ramp(center(taken), BARS, x));
    let settled = if row == 0 { ramp(RISE[0], RISE[1], along) } else { ramp(PRODUCT[0], PRODUCT[1], x) };
    Vec3::new(along, seat.y + gap.y * (1.0 - settled), seat.z + gap.z * (1.0 - ramp(SLABS[0], SLABS[1], x)))
}

/// Where the three pads of a press are, for the bars in one row.
pub struct Press {
    /// Along the flow, and up.
    pub at: [f32; 2],
    /// Where each pad is along the rod: a fraction of the way from the hatches' spacing to the bars' own.
    pub closed: f32,
}

/// Where the press for a row of bars is. It takes hold of their rear ends, which are at `rear` along the flow, moves
/// with them until the product is whole, and then goes back between the rows
/// to wait for the next. The middles of the bars came out of the hatches at height `out`, are now at `bar`, and will
/// end up at `seat`. `phase` runs from [`grasp`].
pub fn press(rear: f32, [out, bar, seat]: [f32; 3], phase: f32) -> Press {
    let x = center(phase);
    // Halfway between this row and the next one up, or below the ceiling. (Some rows rise a little on their way.)
    let above = (0.5 * (out + out.max(seat)) + 0.5 * HEIGHT / RATIO as f32).min(0.5 * HEIGHT - 0.036);
    let next = OUT + line::PITCH as f32;
    // Out of the way before the next product arrives: the shorter the way, the sooner.
    let clear = PRODUCT[1] + 0.02 + 0.6 * (above - bar).abs();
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
const GONE: [f32; 2] = [0.87, 1.22];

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
            self.flowing(stage, place, work(product), (cycles - product as f64) as f32, width, haze);
        }
        if width > LINKS_ONLY {
            let product = (cycles - grasp()).floor();
            self.presses(place, work(product as i64), (cycles - product) as f32, width, haze);
        }
    }

    /// The parts of one product.
    fn flowing(&mut self, stage: i32, place: &Place, work: Work<'_>, phase: f32, width: f32, haze: f32) {
        let cubes = self.kits.cubes(width);
        for cell in 0..RATIO.pow(3) {
            let [i, j, k] = split(cell);
            let waited = waited(i, phase);
            if waited < 0.0 {
                continue;
            }
            let Some(kit) = work.part(cell, cubes, place.mirrored) else { continue };
            let home = home(&kit);
            let shift = part(waiting(k + RATIO * j, &kit), home, [i, j], phase) - home;
            let light = |since: f32| linstep(-0.03, 0.0, since) * (1.0 - linstep(0.0, GLOW, since));
            let glow = joined(phase).map(light).into_iter().fold(0.0, f32::max);
            // Once everything is bonded, the outermost product's joints are no longer visible.
            let bonded = if stage == 0 { ramp(0.25, 0.60, center(phase)) } else { 0.0 };
            let handling = Handling { shift, size: 1.0, waited: waited * HASTE, glow, bonded };
            self.part(stage, place, work, (cell, kit), handling, width, haze);
        }
    }

    /// Three rods with three pads each, and the carriages that move them along the back wall.
    fn presses(&mut self, place: &Place, work: Work<'_>, phase: f32, width: f32, haze: f32) {
        let [rod, pad] = self.kits.fixtures.press;
        let small = Vec3::splat(emergence(width).max(1e-3));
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
            for cell in 0..RATIO.pow(3) {
                let Some(part) = work(product).part(cell, self.kits.cubes[0], place.mirrored) else { continue };
                let pose = Affine3A::from_translation(ProductKit::STAND + Vec3::X * (x - STAND)) * part.home;
                let instance = place.instance(slot::PARTS + cell as u32, pose).seams(0.0).cells(part.cells);
                self.out.draw(part.mesh, part.painted(instance).fade(ramp(GONE[0], GONE[1], x)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use apm_geom::machines::TABLE;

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
                assert!(speed < 2.3, "{cell:?} goes {speed} times as fast at {phase}");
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
            assert!(speed < 3.0, "press {row} goes {speed} times as fast at {phase}");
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
            for row in 0..3 {
                let press = press(at([0, row, 0], phase).x - HALF.x, heights(row, phase), phase);
                for k in 0..3 {
                    let pad = Vec3::new(press.at[0], press.at[1], lane(k, 2.0 * HALF.z, press.closed));
                    boxes.push((format!("pad {row} {k}"), pad, Vec3::new(PRESS, 0.018, 0.022)));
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
}
