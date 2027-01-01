//! Rear routing. Cold carriers pass through every plate. Gas leaves only beyond the stack.
//! Budget a pair of transverse headers at each plate and size the trunks from actual film flow.

use serde::Serialize;

use super::Line;
use crate::{
    exhaust::{PASSAGE, escaped, mouths},
    heat::{Jacket, Manifold},
    mill::{DAY, LONG_BELT},
    supply::{self, RIBS},
};

/// Share of the face that rows of blocks take up on their way to the hatches, with room to move.
const ROWS: f64 = 0.25;
/// How fast water and gas flow in their pipes, m/s.
const FLOWS: [f64; 2] = [5.0, 25.0];
/// A stack that is just deep enough.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Stack {
    /// How many sheets.
    pub sheets: f64,
    /// How deep all of them are together, m.
    pub depth: f64,
    /// Share of the face that is left for mills.
    pub left: f64,
    /// Heat that the water carries away, W.
    pub heat: f64,
    /// How much water flows, m³/s, and how warm it leaves, °C.
    pub water: [f64; 2],
    /// Share of the blocks that fail.
    pub scrap: f64,
}

impl Line {
    /// One face shared by all plates. Hold the film speed fixed and solve its rise at the
    /// fastest continuous rate one plate supports. Fractional last plates can be blanked.
    pub fn stack(&self, cars: f64) -> Option<Stack> {
        let plate = Self { walls: 1.0, ..*self };
        self.sized(cars, plate.forecast(super::FULL_PACE))
    }

    fn sized(&self, cars: f64, rated: super::Reading) -> Option<Stack> {
        let [height, width] = Self::wall();
        let face = height * width;
        if cars <= 0.0 || cars * self.arm_period() > DAY || rated.blocks <= 0.0 {
            return None;
        }
        let scrap = rated.scrap;
        let mass = self.laid(scrap) * cars / DAY;
        // Even a separate suction face behind the last plate has finite area.
        let peak = mass / self.pace(scrap);
        if peak * mouths() > face {
            return None;
        }
        let heat = mass * (self.heat - crate::energy::EXTERNAL);
        let water = crate::heat::stream(heat, rated.water[0] - self.water[0]);
        let gas = supply::volume(peak, self.gas, rated.water[1]);
        let carriers = PASSAGE.share(supply::molecules(peak, 1.0) / face);
        let left = 1.0 - ROWS - carriers - (2.0 * water / FLOWS[0] + gas / FLOWS[1]) / face;
        if left <= 0.0 {
            return None;
        }
        let sheets = (cars / (rated.blocks * left)).ceil();
        let jacket =
            Jacket { length: self.film[0], speed: self.film[1], ..Jacket::behind([height, width], 0.0, DAY) };
        let depth = sheets * (LONG_BELT + RIBS.long + Manifold::behind(jacket, width).across[1]);
        let extra = depth * (1.0 - sheets.recip());
        let laid = supply::molecules(peak, 1.0) * rated.blocks / (cars * crate::mill::mills([height, width]));
        if laid * escaped(extra) > self.leak {
            return None;
        }
        Some(Stack { sheets, depth, left, heat, water: [water, rated.water[0]], scrap })
    }

    /// Optimistic ceiling for a chosen depth, cars/day. Each car adds a fixed trunk
    /// area and a share of each plate. Charge the farthest plate for the longest cold trip.
    pub fn depth_limit(&self, metres: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, self.rear_limit());
        let rated = Self { walls: 1.0, ..*self }.forecast(super::FULL_PACE);
        for _ in 0..40 {
            let mid = (lo + hi) / 2.0;
            if self.sized(mid, rated).is_some_and(|s| s.depth <= metres) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// Necessary bound, cars/day, even with no scrap and no pipes, for rear sheet transport.
    pub fn rear_limit(&self) -> f64 {
        let [h, w] = Self::wall();
        (1.0 - ROWS) / PASSAGE.share(supply::molecules(self.laid(0.0), DAY) / (h * w))
    }
}

/// Cars that weigh as much as the one in the film take three times as much of everything as light ones.
pub const LIGHT: f64 = 420.0;

impl Line {
    /// The same line for a car that weighs less, out of hollower blocks.
    pub fn lighter(mut self) -> Self {
        self.solid *= LIGHT / self.car;
        self.car = LIGHT;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sheets_alone_exclude_full_speed_even_with_reuse() {
        for line in [Line::demo(), Line::demo().lighter(), Line { renewed: 0.02, ..Line::demo() }] {
            let limit = line.rear_limit();
            println!("{} kg new, rear bound {limit}/day", line.car * line.renewed);
            assert!(limit < super::super::FULL_PACE);
            assert!(line.stack(limit).is_none());
            let rated = line.depth_limit(crate::store::DEEP);
            let slow = line.stack(rated).unwrap();
            println!("stack {rated} cars/day {slow:?}");
            assert!(line.stack(rated * 1.001).is_none_or(|s| s.depth > crate::store::DEEP));
            assert!(slow.left < 1.0 - ROWS && slow.depth > slow.sheets * LONG_BELT);
            assert!(
                (slow.water[0] * crate::heat::WATER_HEAT * (slow.water[1] - line.water[0]) / slow.heat - 1.0)
                    .abs()
                    < 1e-9
            );
        }
    }
}
