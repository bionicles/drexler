//! Convergent assembly as a repeated similarity transform.

use serde::Serialize;

use crate::units::VIOLET;

/// The final chamber of the book's demo: a one-car garage (length, height, depth in metres).
pub const GARAGE: [f64; 3] = [6.4, 3.2, 3.9];
/// Time the outermost chamber needs for one product (C15), at the reference arm speed.
pub const GARAGE_PERIOD: f64 = 30.0;
/// Average speed of a part in transit at which the garage takes [`GARAGE_PERIOD`], m/s.
pub const REFERENCE_SPEED: f64 = 1.1;
/// Fraction of the chamber's length that the product fills.
pub const PRODUCT_FILL: f64 = 3.9 / 6.4;

/// Parameters of a self-similar convergent-assembly factory.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Factory {
    /// Inner size of the outermost chamber (x: flow direction, y: up, z: towards the window), m.
    pub chamber: [f64; 3],
    /// Linear shrink factor between stages. 3 means each chamber is fed by 3×3 chambers ⅓ its size.
    pub ratio: u32,
    /// Number of arm-built stages, outermost first.
    pub stages: u32,
    /// Robot arms per chamber.
    pub arms: u32,
    /// Speed of parts in transit, m/s. The same at every stage: that is the scaling law.
    pub speed: f64,
}

/// One layer of the factory, fully derived from [`Factory`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Stage {
    /// 0 is the outermost chamber.
    pub index: u32,
    /// Inner chamber size, m.
    pub chamber: [f64; 3],
    /// Length of the thing each chamber makes, m.
    pub product: f64,
    /// Time to make one, s.
    pub period: f64,
    /// Cycles per second of a single arm.
    pub arm_hz: f64,
    /// How many identical chambers run in parallel.
    pub chambers: f64,
    /// Products completed per second by the whole stage.
    pub products_per_second: f64,
}

impl Factory {
    /// A factory for a product of the given length, down to blocks of about `microblock` metres.
    pub fn for_product(length: f64, microblock: f64, ratio: u32, speed: f64) -> Self {
        let scale = length / (GARAGE[0] * PRODUCT_FILL);
        let stages = ((length / microblock).ln() / f64::from(ratio).ln()).round().max(1.0) as u32;
        Self { chamber: GARAGE.map(|side| side * scale), ratio, stages, arms: 4, speed }
    }

    /// The book's demo: a car, from half-micron blocks, with ratio ⅓.
    pub fn demo() -> Self {
        Self { chamber: GARAGE, ratio: 3, stages: 14, arms: 4, speed: REFERENCE_SPEED }
    }

    /// Parts per product: a full `ratio³` grid.
    pub fn parts(&self) -> u32 {
        self.ratio.pow(3)
    }

    /// Stage `index`; every quantity is the outermost one times a power of the ratio.
    pub fn stage(&self, index: u32) -> Stage {
        let shrink = f64::from(self.ratio).powi(-(index as i32));
        let period = GARAGE_PERIOD * (self.chamber[0] / GARAGE[0]) * (REFERENCE_SPEED / self.speed) * shrink;
        let chambers = shrink.powi(-2);
        Stage {
            index,
            chamber: self.chamber.map(|side| side * shrink),
            product: self.chamber[0] * PRODUCT_FILL * shrink,
            period,
            arm_hz: f64::from(self.parts()) / f64::from(self.arms) / period,
            chambers,
            products_per_second: chambers / period,
        }
    }

    /// All stages, outermost first.
    pub fn all_stages(&self) -> impl Iterator<Item = Stage> + '_ {
        (0..self.stages).map(|index| self.stage(index))
    }

    /// Length of the blocks that the innermost stage picks from the stockpile, m.
    pub fn microblock(&self) -> f64 {
        self.stage(self.stages).product
    }

    /// Σ rⁿ over the stages: total length ÷ outermost length, and total time ÷ outermost time.
    pub fn series(&self) -> f64 {
        (0..self.stages).map(|n| f64::from(self.ratio).powi(-(n as i32))).sum()
    }

    /// Button to finished product, starting from an empty factory and a full stockpile, s (C17).
    pub fn latency(&self) -> f64 {
        self.stage(0).period * self.series()
    }

    /// How long the outermost machines wait for their first part, s (C4).
    pub fn fill_time(&self) -> f64 {
        self.latency() - self.stage(0).period
    }

    /// First stage whose *product* is too small to see with visible light.
    pub fn microscope_stage(&self) -> Option<u32> {
        self.all_stages().find(|stage| stage.product < VIOLET).map(|stage| stage.index)
    }

    /// Total parts snapped into place, over all stages, for one product.
    pub fn placements(&self) -> f64 {
        (1..=self.stages).map(|n| f64::from(self.parts()).powi(n as i32)).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) {
        assert!((a / b - 1.0).abs() < tolerance, "{a} vs {b}");
    }

    #[test]
    fn c14_c17_geometric_series_sets_length_and_latency() {
        let thirds = Factory { stages: 40, ..Factory::demo() };
        close(thirds.series(), 1.5, 1e-9);
        close(thirds.latency(), 45.0, 1e-9);
        let halves = Factory { ratio: 2, ..thirds };
        close(halves.series(), 2.0, 1e-9);
        close(halves.latency(), 60.0, 1e-9);
    }

    #[test]
    fn c4_large_machines_start_in_under_a_minute() {
        close(Factory::demo().fill_time(), 15.0, 1e-3);
    }

    #[test]
    fn c13_frequencies_pass_tens_hundreds_and_thousands() {
        let first_above = |hz: f64| Factory::demo().all_stages().find(|s| s.arm_hz > hz).unwrap().index;
        assert_eq!([first_above(10.0), first_above(100.0), first_above(1000.0)], [4, 6, 8]);
    }

    #[test]
    fn c16_every_stage_moves_equal_mass_at_equal_speed() {
        for ratio in [2, 3, 4] {
            let factory = Factory { ratio, ..Factory::demo() };
            let flow = |s: Stage| s.products_per_second * s.product.powi(3);
            let speed = |s: Stage| s.arm_hz * s.chamber[0];
            for stage in factory.all_stages() {
                close(flow(stage), flow(factory.stage(0)), 1e-9);
                close(speed(stage), speed(factory.stage(0)), 1e-9);
            }
        }
    }

    #[test]
    fn c16_feeders_deliver_exactly_what_their_parent_consumes() {
        for ratio in [2, 3, 4] {
            let factory = Factory { ratio, ..Factory::demo() };
            let feeders = f64::from(ratio * ratio);
            let cycles = factory.stage(0).period / factory.stage(1).period;
            close(feeders * cycles, f64::from(factory.parts()), 1e-9);
        }
    }

    #[test]
    fn c18_c19_demo_chain_ends_near_half_a_micron_after_a_millionfold_reduction() {
        let factory = Factory::demo();
        assert!((0.4e-6..1.0e-6).contains(&factory.microblock()), "{}", factory.microblock());
        let reduction = factory.chamber[0] / factory.stage(factory.stages - 1).chamber[0];
        assert!((0.5e6..2.0e6).contains(&reduction), "{reduction}");
    }

    #[test]
    fn small_products_are_faster_because_time_scales_with_length() {
        let desktop = Factory::for_product(0.39, 0.8e-6, 3, REFERENCE_SPEED);
        close(desktop.stage(0).period, 3.0, 1e-3);
    }
}
