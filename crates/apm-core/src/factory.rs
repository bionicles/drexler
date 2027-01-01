//! Convergent assembly as a repeated similarity transform.

use serde::Serialize;

use crate::{line, strategy::grip, units::VIOLET};

/// The final chamber of the book's demo: a one-car garage (length, height, depth in metres).
pub const GARAGE: [f64; 3] = [6.4, 3.2, 3.9];
/// Time the outermost chamber needs for one product (C15), at the reference arm speed.
pub const GARAGE_PERIOD: f64 = 30.0;
/// Chambers with arms from the garage down to stock.
pub const CAR_STAGES: u32 = 14;
/// Line speed, m/s. In the arm film this setting gives 3.6 m/s mean loaded speed,
/// 7.3 m/s median peak and 10.3 m/s fastest carry (apm-scene arm tests).
pub const REFERENCE_SPEED: f64 = 1.1;
/// Fraction of the chamber's length that the product fills.
pub const PRODUCT_FILL: f64 = 3.9 / 6.4;

/// How a chamber puts its product together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum Method {
    /// As in the book: four robot arms place 27 parts, one after another.
    #[default]
    Arms,
    /// Our own: all parts are pressed together at once, on the move. See [`line`].
    Line,
}

/// Parameters of a self-similar convergent-assembly factory.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Factory {
    /// Inner size of the outermost chamber (x: flow direction, y: up, z: towards the window), m.
    pub chamber: [f64; 3],
    /// Linear shrink factor between stages. 3 means each chamber is fed by 3×3 chambers ⅓ its size.
    pub ratio: u32,
    /// Number of arm-built stages, outermost first.
    pub stages: u32,
    /// How its chambers work.
    pub method: Method,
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
    /// Cycles per second of a single arm, or press.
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
        Self { chamber: GARAGE.map(|side| side * scale), ratio, stages, method: Method::Arms, arms: 4, speed }
    }

    /// The book's demo: a car, from half-micron blocks, with ratio ⅓.
    pub fn demo() -> Self {
        Self {
            chamber: GARAGE,
            ratio: 3,
            stages: CAR_STAGES,
            method: Method::Arms,
            arms: 4,
            speed: REFERENCE_SPEED,
        }
    }

    /// Car assembly from stocked shelves. The slowest room sets the clock for all
    /// feeders. The film clock remains available through demo().
    pub fn stocked() -> Self {
        let demo = Self::demo();
        let slowest = demo.all_stages().map(|stage| grip::car_period(&stage)).fold(0.0, f64::max);
        // Run to whole minutes, preserving every delivery and placement phase.
        let period = 60.0 * (slowest / 60.0).ceil();
        Self { speed: REFERENCE_SPEED * GARAGE_PERIOD / period, ..demo }
    }

    /// Per-stage loads at this car period. The envelope applies to the car and
    /// its four arms only. It excludes the press line and mill replenishment.
    pub fn arm_loads(&self) -> impl Iterator<Item = (Stage, grip::Load)> + '_ {
        let period = self.stage(0).period;
        self.all_stages().map(move |stage| (stage, grip::load(stage.chamber[0], period)))
    }

    /// Work in J/kg for the car paths, before sliding and drive losses.
    /// scripts/carry.py 2400 30 integrates each link, wrist, sled, turret
    /// and load through reach, carry and return. Round positive rises up.
    /// In feeders count even empty moves and use the dearest payload path.
    /// Kinetic work scales as speed squared. Lift scales as chamber size.
    pub fn arm_work(&self) -> f64 {
        if self.method != Method::Arms {
            return 0.0;
        }
        let speed = self.speed / REFERENCE_SPEED;
        self.all_stages()
            .map(|stage| {
                let (kinetic, lift) = if stage.index == 0 { (716.0, 28.1) } else { (778.0, 44.1) };
                kinetic * speed * speed + lift * stage.chamber[0] / GARAGE[0]
            })
            .sum()
    }

    /// The same factory with chambers that work another way. On a line, parts move at a third of the speed that they have in the hand of an arm.
    pub fn with(self, method: Method) -> Self {
        let arms = if method == Method::Line { 0 } else { Self::demo().arms };
        Self { method, arms, ..self }
    }

    /// Parts per product: a full `ratio³` grid.
    pub fn parts(&self) -> u32 {
        self.ratio.pow(3)
    }

    /// Stage `index`; every quantity is the outermost one times a power of the ratio.
    pub fn stage(&self, index: u32) -> Stage {
        let shrink = f64::from(self.ratio).powi(-(index as i32));
        let period = match self.method {
            Method::Arms => {
                GARAGE_PERIOD * (self.chamber[0] / GARAGE[0]) * (REFERENCE_SPEED / self.speed) * shrink
            }
            Method::Line => line::PITCH * self.chamber[0] / self.speed * shrink,
        };
        let chambers = shrink.powi(-2);
        Stage {
            index,
            chamber: self.chamber.map(|side| side * shrink),
            product: self.chamber[0] * PRODUCT_FILL * shrink,
            period,
            // On a line, every press closes once for each product.
            arm_hz: if self.arms == 0 { 1.0 } else { f64::from(self.parts()) / f64::from(self.arms) } / period,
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
        if self.method == Method::Line {
            return self.stage(0).period * self.series() * line::LEAD;
        }
        self.stage(0).period + self.fill_time()
    }

    /// How long the smaller machines are at work before the outermost ones begin with a product, s (C4).
    pub fn fill_time(&self) -> f64 {
        /// Arms lift every part a while before it has to be in its place, and that adds up from room to room: it takes them so
        /// much longer than the sum of the periods says. A test in `apm-scene` compares it to their schedule.
        const EARLIER: f64 = 1.265;
        let series = self.stage(0).period * (self.series() - 1.0);
        if self.method == Method::Line { series * line::LEAD } else { series * EARLIER }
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

    #[test]
    fn slowing_down_does_not_save_lifting_work() {
        let mut f = Factory::demo();
        let full = f.arm_work();
        f.speed *= 0.5;
        let half = f.arm_work();
        f.speed = 0.0;
        let lift = f.arm_work();
        assert!(lift > 0.0 && lift < half);
        assert!((full - lift - 4.0 * (half - lift)).abs() < 1e-8);
    }

    fn close(a: f64, b: f64, tolerance: f64) {
        assert!((a / b - 1.0).abs() < tolerance, "{a} vs {b}");
    }

    #[test]
    fn c14_c17_geometric_series_sets_length_and_latency() {
        let thirds = Factory { stages: 40, ..Factory::demo() };
        close(thirds.series(), 1.5, 1e-9);
        let halves = Factory { ratio: 2, ..thirds };
        close(halves.series(), 2.0, 1e-9);
        // By the series alone, that would be 45 seconds and 60. Our arms need a little longer.
        for (factory, seconds) in [(thirds, 45.0), (halves, 60.0)] {
            close(factory.stage(0).period * factory.series(), seconds, 1e-9);
            assert!((1.0..1.15).contains(&(factory.latency() / seconds)), "{} s", factory.latency());
        }
    }

    #[test]
    fn c4_large_machines_start_in_under_a_minute() {
        close(Factory::demo().fill_time(), 19.0, 2e-3);
    }

    #[test]
    fn joining_everything_at_once_is_eight_times_as_quick() {
        let arms = Factory::demo();
        let line = arms.with(Method::Line);
        close(line.stage(0).period, 3.77, 0.01);
        close(arms.stage(0).period / line.stage(0).period, 7.96, 0.01);
        close(line.latency(), 12.4, 0.01);
        // Both obey the scaling law: every stage delivers the same mass per second.
        let volume_rate = |stage: Stage| stage.products_per_second * stage.product.powi(3);
        for stage in line.all_stages() {
            close(volume_rate(stage), volume_rate(line.stage(0)), 1e-9);
        }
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
