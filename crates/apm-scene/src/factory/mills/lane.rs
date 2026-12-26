//! A mill that makes rails makes no blocks, but the press behind its hatch needs some. They come from the mill in the lane
//! behind it: next to the hatch, they are pushed to the front. The press goes without the ones that those had been for. They
//! would be in the middle of the top of what it makes, where nobody will see that something is missing.

use apm_geom::machines::WALL;

use super::{
    super::Work,
    blocks::{HALF, level},
    *,
};
use crate::ease::{linstep, smoother};

/// From where to where the middle of a block goes meanwhile, nm. It fits between two posts there.
pub(super) const CROSSES: [f32; 2] = [-7.0, 7.0];
/// From one lane to the next.
const LANE: f32 = DEPTH * BAY;
/// What pushes it comes up on this way before, and goes down on as long a way after.
const RISES: f32 = 2.0;
/// Height of that, and how thick it is. There has to be room for it between two blocks.
const HOOK: [f32; 2] = [3.0, 1.2];

/// How far a block is in front of its new lane when its middle is at `x`.
fn across(x: f32) -> f32 {
    LANE * (smoother(linstep(CROSSES[0], CROSSES[1], x)) - 1.0)
}

/// The two sides of the hook that pushes a block, from the middle of the bottom of that: behind it, and across its rear end.
fn hook() -> [[Vec3; 2]; 2] {
    let ([high, thick], hair) = (HOOK, 0.05);
    let [rear, back] = [-HALF.x - hair, -HALF.y - hair];
    [
        [Vec3::new(rear - thick, 0.0, back - thick), Vec3::new(0.7 * HALF.x, high, back)],
        [Vec3::new(rear - thick, 0.0, back), Vec3::new(rear, high, 0.3 * HALF.y)],
    ]
}

impl<'w> Painter<'w> {
    /// The blocks that come to the front, in the lane of the mill that has none.
    pub(super) fn lent(&mut self, mill: &Mill, made: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let slab = self.kits.mill.slab;
        let first = made.floor() as i64;
        for block in (first..).take_while(|block| mill.along(*block) > CROSSES[0] - RISES) {
            let x = mill.along(block);
            let Work::Cube { half, paint, .. } = work(block) else { continue };
            if (made - block as f64) > 1.0 {
                continue;
            }
            let at = Vec3::new(x, level(mill.layers, x).0, across(x));
            if x >= CROSSES[0] {
                self.finished_block(mill, block, (paint, half), at);
            }
            let up = ramp(CROSSES[0] - RISES, CROSSES[0], x) * (1.0 - ramp(CROSSES[1], CROSSES[1] + RISES, x));
            if up > 0.0 {
                for (side, [low, high]) in hook().into_iter().enumerate() {
                    let sunk = Vec3::NEG_Y * (HOOK[0] + 1.0) * (1.0 - up);
                    let pose = Affine3A::from_translation(at + sunk) * span(low, high);
                    self.solid(mill, slab, Some(Paint::Slate), 96_000 + side as u32, pose);
                }
            }
            self.pushes(mill, block, made, ramp(CROSSES[1], CROSSES[1] + RISES, x));
        }
        // The way between the two tables.
        let long = HALF.x - CROSSES[0];
        let way = span(Vec3::new(-long, FLOOR - 0.9, -LANE), Vec3::new(long, FLOOR - 0.05, 0.0));
        self.solid(mill, slab, Some(Paint::Ivory), 96_010, way);
    }

    /// A room without a wall to the lane behind.
    pub(super) fn passage(&mut self, bay: &Place, haze: f32, warmth: f32) {
        let (tall, deep) = (0.5 * HEIGHT, 0.5 * DEPTH);
        let sides = [(-tall, WALL - tall, Paint::Floor), (tall - WALL, tall, Paint::Slate)];
        for (number, (low, high, paint)) in sides.into_iter().enumerate() {
            let slab =
                span(Vec3::new(-0.498, low + 0.002, 0.002 - deep), Vec3::new(0.498, high - 0.002, deep - 0.002));
            let look = bay.instance(slot::SHELL + 100 * number as u32, slab).paint(paint);
            self.out.draw(self.kits.mill.slab, look.haze(haze).heat(warmth));
        }
    }
}

#[cfg(test)]
mod tests {
    use apm_geom::machines::BEAM;

    use super::*;

    /// From one block to the next along the belt.
    const APART: f32 = TIPS_PER_BLOCK as f32 * PITCH;

    #[test]
    fn blocks_fit_between_the_posts() {
        let hook = hook().into_iter().flatten().map(|at| at.x).fold(0.0, f32::min);
        let room = (0.5 - BEAM) * BAY;
        for step in 0..=1000 {
            let x = CROSSES[0] + (CROSSES[1] - CROSSES[0]) * step as f32 / 1000.0;
            let is_between_posts = (across(x) + 0.5 * LANE).abs() < HALF.y + 2.0;
            assert!(!is_between_posts || (x + hook > -room && x + HALF.x < room), "at {x}");
        }
    }

    /// Neither one block and the hook of the next, nor two blocks.
    #[test]
    fn blocks_do_not_touch_each_other() {
        let [_, [low, _]] = hook();
        assert!(low.x > HALF.x - APART + 0.5, "there is room for the hook: {}", low.x + APART - HALF.x);
        const { assert!(CROSSES[1] - CROSSES[0] + 2.0 * RISES < APART, "it is back in time for the next") };
    }
}
