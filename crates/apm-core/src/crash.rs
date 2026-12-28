//! A car that hits a wall. Its frame must not take the blow: a hollow block with a crack tears more easily than the joints
//! between blocks do. So something at the front has to give way before that, and turn the blow into heat. Bolts would not do:
//! each breaks only once. Smooth tubes that slide through tight collars rub on every millimetre of their way, and what they
//! have taken up does not come back.

use std::f64::consts::PI;

use serde::Serialize;

use crate::{
    heat::{DIAMOND_DENSITY, DIAMOND_HEAT},
    material::MaterialId,
};

/// Tubes of solid diamond, each in a collar that is a little too tight for it. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Brake {
    /// How many there are, side by side.
    pub tubes: f64,
    /// Outer radius of a tube, and how thick its wall is.
    pub tube: [f64; 2],
    /// How thick the wall of a collar is, and how much of the tube it covers.
    pub collar: [f64; 2],
    /// How hard a collar presses on its tube, Pa.
    pub pressure: f64,
    /// Share of that which holds the tube back. An assumption, on which all depends: nobody has measured it for such a tube.
    pub friction: f64,
    /// How far the tubes can slide.
    pub way: f64,
}

/// The one that we would try, at the front.
pub const BRAKE: Brake =
    Brake { tubes: 4.0, tube: [0.040, 0.005], collar: [0.006, 0.14], pressure: 34e6, friction: 0.08, way: 0.8 };

/// Energy of a moving car, J.
pub fn energy(mass: f64, speed: f64) -> f64 {
    0.5 * mass * speed * speed
}

impl Brake {
    /// Force with which all tubes together push back, N.
    pub fn force(&self) -> f64 {
        self.tubes * 2.0 * PI * self.tube[0] * self.collar[1] * self.pressure * self.friction
    }
    /// How far they slide until a car of `mass` kilograms stops from this `speed`, m.
    pub fn slides(&self, mass: f64, speed: f64) -> f64 {
        energy(mass, speed) / self.force()
    }
    /// The least friction with which a car of `mass` kilograms still stops from this `speed` before the tubes come to their end.
    pub fn least_friction(&self, mass: f64, speed: f64) -> f64 {
        self.friction * self.slides(mass, speed) / self.way
    }
    /// The most friction with which the tubes stop a car of `mass` kilograms by no more than this, m/s².
    pub fn most_friction(&self, mass: f64, stop: f64) -> f64 {
        self.friction * mass * stop / self.force()
    }
    /// By how much a collar is narrower than its tube before it is put on, measured from the axis, m, and how hard it is
    /// stretched, Pa. Both follow from the pressure, as for any thick ring.
    pub fn collars(&self) -> [f64; 2] {
        let [outer, wall] = self.tube;
        let (inner, around) = (outer - wall, outer + self.collar[0]);
        let ring = |small: f64, large: f64| (large * large + small * small) / (large * large - small * small);
        let stretched = self.pressure * ring(outer, around);
        [outer * (stretched + self.pressure * ring(inner, outer)) / MaterialId::Frame.get().modulus, stretched]
    }
    /// By how much the collars get warmer if half of so much energy goes into them, K. There is no time to give any off.
    pub fn warmer(&self, energy: f64) -> f64 {
        let around = self.tube[0] + self.collar[0];
        let volume = self.tubes * PI * (around * around - self.tube[0] * self.tube[0]) * self.collar[1];
        0.5 * energy / (volume * DIAMOND_DENSITY * DIAMOND_HEAT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{plan::CAR, strategy::latch::BOLT};

    /// 56 kilometres an hour, as in many crash tests, with people and their things in the car.
    const SPEED: f64 = 56.0 / 3.6;
    const LADEN: f64 = 1600.0;
    const WEIGHT: f64 = 9.81;

    /// What the narrator and the list of gaps say.
    #[test]
    fn half_a_metre_is_enough_to_stop_a_car() {
        let slides = BRAKE.slides(LADEN, SPEED);
        assert!((0.48..0.53).contains(&slides), "{slides} m");
        for (mass, most) in [(LADEN, 26.0), (CAR, 31.0)] {
            let stop = BRAKE.force() / mass / WEIGHT;
            assert!((20.0..most).contains(&stop), "{stop} times its weight");
        }
    }

    /// A finer model, with jolts, belts and a passenger, asks for 0.060 to 0.085.
    #[test]
    fn it_only_works_in_a_narrow_range_of_friction() {
        let least = BRAKE.least_friction(LADEN, SPEED);
        // It must not stop an empty car harder than this, also when it jolts.
        let most = BRAKE.most_friction(CAR, 40.0 * WEIGHT / 1.15);
        assert!((0.045..0.060).contains(&least) && (0.085..0.1).contains(&most), "{least} to {most}");
    }

    #[test]
    fn collars_are_stretched_but_do_not_break_or_burn() {
        let [tighter, stretched] = BRAKE.collars();
        assert!((18e-6..20e-6).contains(&tighter), "{tighter} m");
        assert!(stretched < 0.02 * MaterialId::Frame.get().strength, "{stretched} Pa");
        let warmer = BRAKE.warmer(energy(LADEN, SPEED));
        assert!((55.0..65.0).contains(&warmer), "{warmer} K");
    }

    /// Why there are no bolts instead: a hollow beam, 11 cm wide and high on both sides of the car, that shears one plane of them in
    /// each micron, and gets the work of one in 40 out of them, as our simulation of a whole row does.
    #[test]
    fn bolts_would_not_do_because_each_breaks_only_once() {
        let planes = 2.0 * 0.8 / 1e-6 * 0.11 * 0.11 * 2f64.sqrt();
        let taken = planes / BOLT.area * BOLT.work / 40.0;
        assert!(taken < 0.05 * energy(LADEN, SPEED), "{taken} J");
    }
}
