//! A car that hits a wall. Its frame must not take the blow: a hollow block with a crack tears more easily than the joints
//! between blocks do. So two rails at the front give way before that. They are made of blocks that slide past each other, and
//! shear off weak bolts as they go. That is how metal gives way: many small slips, and no crack that runs through.

use serde::Serialize;

use crate::strategy::latch::BOLT;

/// Two rails that are pushed together by a car. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Rails {
    /// Side of each, seen from the front.
    pub side: f64,
    /// By how much they get shorter at most.
    pub gives: f64,
    /// Length of the blocks that slide, and how far each slides for every length that it gives.
    pub block: f64,
}

/// Those that we would try.
pub const RAILS: Rails = Rails { side: 0.07, gives: 0.5, block: 1e-6 };

/// Energy of a moving car, J.
pub fn energy(mass: f64, speed: f64) -> f64 {
    0.5 * mass * speed * speed
}

impl Rails {
    /// Force with which both of them have to push back, so that a car of `mass` kilograms stops from this `speed`, N.
    pub fn force(&self, mass: f64, speed: f64) -> f64 {
        energy(mass, speed) / self.gives
    }
    /// How hard the car is stopped, m/s².
    pub fn stop(&self, speed: f64) -> f64 {
        speed * speed / (2.0 * self.gives)
    }
    /// Load at which they have to begin to slip, Pa.
    pub fn yields_at(&self, mass: f64, speed: f64) -> f64 {
        self.force(mass, speed) / (2.0 * self.side * self.side)
    }
    /// Share of the places for bolts on the planes that slip which hold one. The planes lie across the rail at 45 degrees, so
    /// they feel half of its load. A block that slides on by one pitch meets the next bolts, and shears them too.
    pub fn bolts(&self, mass: f64, speed: f64) -> f64 {
        // A bolt takes this much work, and then the next is a pitch further on: that is the mean force on it.
        let mean = BOLT.work / BOLT.pitch / BOLT.area;
        0.5 * self.yields_at(mass, speed) / mean
    }
    /// How many times a plane slips by a pitch, if every plane between two blocks takes its part.
    pub fn slips(&self, long: f64) -> f64 {
        // Shortened by so much, a rail with planes at 45 degrees has slid by the square root of two of that along them.
        2f64.sqrt() * self.gives / (long / self.block) / BOLT.pitch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{plan::CAR, strategy::latch::NEEDED};

    /// 50 kilometres an hour.
    const SPEED: f64 = 13.9;

    #[test]
    fn half_a_metre_is_enough_to_stop_a_car() {
        assert!((energy(CAR, SPEED) / 125e3 - 1.0).abs() < 0.02, "{}", energy(CAR, SPEED));
        let g = RAILS.stop(SPEED) / 9.81;
        assert!((15.0..25.0).contains(&g), "{g} times its weight");
    }

    /// They slip at a load that a frame of blocks can bear when it is pressed, and far above that of a hard stop.
    #[test]
    fn rails_slip_before_anything_else_breaks() {
        let load = RAILS.yields_at(CAR, SPEED);
        assert!(load > 4.0 * NEEDED && load < 40e6, "{load} Pa");
    }

    /// There is no time to give off heat.
    #[test]
    fn rails_get_hot_but_do_not_burn() {
        let volume = 2.0 * RAILS.side * RAILS.side * RAILS.gives;
        // A twentieth of it is diamond: density and specific heat.
        let warmer = energy(CAR, SPEED) / (volume * 0.05 * 3510.0 * 510.0);
        assert!((250.0..350.0).contains(&warmer), "{warmer} K");
    }

    #[test]
    fn one_bolt_in_forty_is_enough() {
        let share = RAILS.bolts(CAR, SPEED);
        assert!((1.0 / 60.0..1.0 / 30.0).contains(&share), "{share}");
        let slips = RAILS.slips(0.8);
        assert!((50.0..100.0).contains(&slips), "{slips}");
    }
}
