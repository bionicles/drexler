//! A car that hits a wall. Its frame must not take the blow: a hollow block with a crack tears more easily than the joints
//! between blocks do. So something at the front has to give way before that, and turn the blow into heat. Bolts would not do:
//! each breaks only once. Smooth tubes that slide through tight collars rub on every millimetre of their way, and what they
//! have taken up does not come back.

use std::f64::consts::PI;

use serde::Serialize;

use crate::{heat::DIAMOND_HEAT, material::MaterialId};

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

/// The one that we would try, at the front. The collars are built from blocks with bolts, so they may have a spot that has not bonded. That is
/// why they are thick and long, and do not press hard.
pub const BRAKE: Brake = {
    // Choose pressure so the peak push at a hole stays under 1.5 MPa in the
    // frame. Round the stroke up to the next cm for a stop on six tubes.
    let mut brake = Brake {
        tubes: 12.0,
        tube: [0.020, 0.004],
        collar: [0.012, 0.30],
        pressure: 9.0e6,
        friction: 0.08,
        way: 0.0,
    };
    let need = 2.0 * energy(LADEN, SPEED) * brake.friction / (LOW * brake.force());
    brake.way = (need * 100.0).ceil() / 100.0;
    brake
};

/// Design case and friction range for the tube test. Allow a 15% force peak.
pub const SPEED: f64 = 56.0 / 3.6;
/// Mass including passengers and brake, kg.
pub const LADEN: f64 = 1600.0;
/// Distance of a bank from the centre line, m.
pub const OFFSET: f64 = 0.40;
/// Yaw inertia of the car on the 10 mm grid in scripts/weigh_car.py, kg m².
/// Put the extra mass at the centre for this test.
pub const YAW: f64 = 1571.566;
/// Ratio of peak to steady force, assumed.
pub const JOLT: f64 = 1.15;
/// Lowest friction for which we size the stroke.
pub const LOW: f64 = 0.060;
/// Highest friction for which we size the body.
pub const HIGH: f64 = 0.085;
/// Energy of a moving car, J.
pub const fn energy(mass: f64, speed: f64) -> f64 {
    0.5 * mass * speed * speed
}

impl Brake {
    /// Force with which all tubes together push back, N.
    pub const fn force(&self) -> f64 {
        self.tubes * 2.0 * PI * self.tube[0] * self.collar[1] * self.pressure * self.friction
    }
    /// Only one side meets the obstacle.
    pub fn bank(self) -> Self {
        Self { tubes: self.tubes / 2.0, ..self }
    }

    /// Stroke and residual energy at first loss of contact, m and J. A free car with yaw
    /// inertia I gets impulse P and angular impulse P times offset. The struck point stops
    /// when P/m + P offset²/I reaches the incoming speed. Fixed lever, small angles only.
    /// Angular momentum, Ling, Sanny & Moebs (2016), University Physics 1.
    /// https://openstax.org/books/university-physics-volume-1/pages/11-2-angular-momentum
    pub fn offset_hit(self, mass: f64, speed: f64, inertia: f64) -> [f64; 2] {
        let effective = (mass.recip() + OFFSET.powi(2) / inertia).recip();
        let bank = self.bank();
        let stroke = bank.slides(effective, speed).min(self.way);
        [stroke, energy(mass, speed) - bank.force() * stroke]
    }

    /// A step in the wall. The second bank hits after crossing a gap, m.
    /// Return both strokes and the energy left after the second contact ends.
    /// Stop at the first bank if it bottoms out, or the far side never hits.
    /// Both points slow down under either force when I > m offset².
    pub fn stepped_hit(self, gap: f64) -> ([f64; 2], f64) {
        let bank = self.bank().force();
        let forward = bank / LADEN;
        let turn = bank * OFFSET.powi(2) / YAW;
        let (near, far) = (forward + turn, forward - turn);
        // Until the far bank touches, the near point slows more quickly.
        let [first, left] = self.offset_hit(LADEN, SPEED, YAW);
        let first_end = 2.0 * first / (SPEED + (SPEED.powi(2) - 2.0 * near * first).max(0.0).sqrt());
        let advance = |t: f64| t * (SPEED - 0.5 * far * t);
        if gap > advance(first_end) {
            // Once the first bank releases, the other can coast to the wall.
            if first >= self.way || !gap.is_finite() {
                return ([first, 0.0], left);
            }
            let second = (0.5 * (SPEED - far * first_end).powi(2) / near).min(self.way);
            return ([first, second], left - bank * second);
        }
        let delay = 2.0 * gap / (SPEED + (SPEED.powi(2) - 2.0 * far * gap).sqrt());
        let one = SPEED - near * delay;
        let two = SPEED - far * delay;
        // With both in contact there is no net torque. Then only the far
        // point is still moving into the wall, with speed two minus one.
        let both = one / (2.0 * forward);
        let a = delay * (SPEED + one) / 2.0 + 0.5 * one * both;
        let b = (two - 0.5 * one) * both + 0.5 * (two - one).powi(2) / near;
        ([a, b], energy(LADEN, SPEED) - bank * (a + b))
    }

    /// Mass of tubes and collars, kg. Each tube must span the collar at full stroke.
    pub fn mass(self) -> f64 {
        let ring = |outer: f64, inner: f64| PI * (outer * outer - inner * inner);
        let Brake { tubes, tube: [outer, wall], collar: [thick, long], way, .. } = self;
        let volume = ring(outer + thick, outer) * long + ring(outer, outer - wall) * (long + way);
        tubes * volume * MaterialId::Frame.get().density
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
    /// W. H. Dornfeld (2004), https://faculty.fairfield.edu/wdornfeld/ME311/PressCylinderHam.pdf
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
        0.5 * energy / (volume * MaterialId::Frame.get().density * DIAMOND_HEAT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        joint::DIAMOND_MODULUS,
        plan::CAR,
        strategy::latch::{BOLT, Bolts, FLAW, Latch},
    };

    const WEIGHT: f64 = 9.81;

    /// What the narrator and the list of gaps say.
    #[test]
    fn straight_stop_fits_the_stroke() {
        let slides = BRAKE.slides(LADEN, SPEED);
        assert!(slides < BRAKE.way && (2.0 * slides * BRAKE.force() / LADEN - SPEED.powi(2)).abs() < 1e-8);
        for (mass, most) in [(LADEN, 26.0), (CAR, 31.0)] {
            let stop = BRAKE.force() / mass / WEIGHT;
            assert!((20.0..most).contains(&stop), "{stop} times its weight");
        }
    }

    /// A finer model, with jolts, belts and a passenger, asks for 0.060 to 0.085.
    #[test]
    fn it_only_works_in_a_narrow_range_of_friction() {
        let least = BRAKE.bank().least_friction(LADEN, SPEED);
        // It must not stop an empty car harder than this, also when it jolts.
        let most = BRAKE.most_friction(CAR, 40.0 * WEIGHT / JOLT);
        assert!(least <= LOW && HIGH <= most, "{least} to {most}");
    }

    #[test]
    fn one_bank_has_the_work_but_cannot_cancel_yaw() {
        let weak = Brake { friction: LOW, ..BRAKE };
        let required = energy(LADEN, SPEED) / weak.bank().force();
        assert!(required <= weak.way && required > weak.way - 0.01);
        let [stroke, remaining] = BRAKE.offset_hit(LADEN, SPEED, YAW);
        let impulse = BRAKE.bank().force() * 2.0 * stroke / SPEED;
        let after = energy(LADEN, SPEED - impulse / LADEN) + energy(YAW, impulse * OFFSET / YAW);
        assert!((remaining - after).abs() < 1e-8 && remaining > 0.0);
        assert!(weak.offset_hit(LADEN, SPEED, f64::INFINITY)[1].abs() < 1e-8);
    }

    #[test]
    fn collars_are_stretched_but_do_not_break_or_burn() {
        let [tighter, stretched] = BRAKE.collars();
        assert!(tighter > 0.0 && tighter < BRAKE.tube[1]);
        // Even if a millimetre of a joint at their edge has not bonded.
        let bears = Bolts.shut(1.0).strength_with_edge_flaw(FLAW, DIAMOND_MODULUS);
        assert!(bears > stretched, "{stretched} Pa of {bears}");
        let warmer = BRAKE.warmer(energy(LADEN, SPEED));
        assert!((7.0..9.0).contains(&warmer), "{warmer} K");
    }

    #[test]
    fn later_contact_limits_the_turn() {
        let ([a, b], rest) = BRAKE.stepped_hit(0.0);
        assert!((a - b).abs() < 1e-10 && rest.abs() < 1e-8);
        let (_, free) = BRAKE.stepped_hit(f64::INFINITY);
        for friction in [LOW, BRAKE.friction, HIGH] {
            let brake = Brake { friction, ..BRAKE };
            for gap in [0.10, OFFSET, 2.0] {
                let ([a, b], rest) = brake.stepped_hit(gap);
                println!("friction {friction}, gap {gap}, travel {a}, {b} m, {rest} J left");
                assert!(a > b && b > 0.0 && a <= brake.way);
                assert!(rest > 0.0 && rest < free);
            }
        }
        assert!(BRAKE.mass() < LADEN - CAR);
    }

    /// Why there are no bolts instead: a hollow beam, 11 cm wide and high on both sides of the car, that shears one plane of them in
    /// each micron. Assume that one bolt in 40 breaks.
    #[test]
    fn bolts_would_not_do_because_each_breaks_only_once() {
        let planes = 2.0 * 0.8 / 1e-6 * 0.11 * 0.11 * 2f64.sqrt();
        let taken = planes / BOLT.area * BOLT.work / 40.0;
        assert!(taken < 0.05 * energy(LADEN, SPEED), "{taken} J");
    }
}
