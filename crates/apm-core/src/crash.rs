//! A car that hits a wall. Its frame must not take the blow: a hollow block with a crack tears more easily than the joints
//! between blocks do. So two rails at the front give way before that. They are made of blocks that slide past each other, on
//! planes that lie across the rail at 45 degrees. Bolts would not do on these planes: each can only be sheared once, and all of
//! them together would take up half of the energy at best. Springy tongues can do it again and again: each snaps over one ridge
//! after the other, and every snap turns its bending into heat.

use serde::Serialize;

use crate::material::MaterialId;

/// Two rails that are pushed together by a car. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Rails {
    /// Side of each, seen from the front.
    pub side: f64,
    /// How long they are, and by how much they get shorter at most.
    pub long: f64,
    /// See above.
    pub gives: f64,
    /// Length of the blocks that slide.
    pub block: f64,
}

/// Those that we would try.
pub const RAILS: Rails = Rails { side: 0.11, long: 0.8, gives: 0.5, block: 1e-6 };

/// A tongue of diamond that is held at one end, and whose tip snaps over ridges on the block across from it. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Tongue {
    /// Length, thickness and width.
    pub size: [f64; 3],
    /// Height of the highest ridge.
    pub ridge: f64,
    /// From one ridge to the next.
    pub pitch: f64,
    /// Area of the plane that belongs to it, m².
    pub area: f64,
    /// Height of the first ridge, as a share of the highest. They get higher along the way, so that a plane which has slid
    /// further than the others holds more firmly than they do. Otherwise one of them would run away.
    pub first: f64,
}

/// The one that we would try. It reaches 12 nm, and is as thick as twelve layers of atoms.
pub const TONGUE: Tongue =
    Tongue { size: [12e-9, 2.5e-9, 10e-9], ridge: 0.73e-9, pitch: 4e-9, area: 15e-9 * 12e-9, first: 0.7 };

impl Tongue {
    /// How hard it pushes back when its tip is pushed aside, N/m.
    pub fn stiffness(&self) -> f64 {
        let [long, thick, wide] = self.size;
        MaterialId::Frame.get().modulus * wide * thick.powi(3) / (4.0 * long.powi(3))
    }
    /// The highest stress in it, on the highest ridge, Pa.
    pub fn stress(&self) -> f64 {
        let [long, thick, _] = self.size;
        1.5 * MaterialId::Frame.get().modulus * thick * self.ridge / (long * long)
    }
    /// Energy that it gives off as heat when it snaps off the highest ridge, J.
    pub fn snap(&self) -> f64 {
        0.5 * self.stiffness() * self.ridge * self.ridge
    }
    /// Load with which a plane full of them resists, after so much of its way, 0 to 1, Pa.
    pub fn resists(&self, way: f64) -> f64 {
        let height = self.first + (1.0 - self.first) * way;
        self.snap() * height * height / (self.area * self.pitch)
    }
    /// The same on average.
    pub fn resists_on_average(&self) -> f64 {
        let first = self.first;
        self.resists(1.0) * (first * first + first + 1.0) / 3.0
    }
}

/// Energy of a moving car, J.
pub fn energy(mass: f64, speed: f64) -> f64 {
    0.5 * mass * speed * speed
}

impl Rails {
    /// Force with which both of them have to push back on average, so that a car of `mass` kilograms stops from this `speed`, N.
    pub fn force(&self, mass: f64, speed: f64) -> f64 {
        energy(mass, speed) / self.gives
    }
    /// How hard the car is stopped, m/s².
    pub fn stop(&self, speed: f64) -> f64 {
        speed * speed / (2.0 * self.gives)
    }
    /// Load under which they have to slip on average, Pa.
    pub fn yields_at(&self, mass: f64, speed: f64) -> f64 {
        self.force(mass, speed) / (2.0 * self.side * self.side)
    }
    /// Share of the places for tongues that have to hold one. The planes that slip feel half of the load on the rail.
    pub fn tongues(&self, mass: f64, speed: f64) -> f64 {
        0.5 * self.yields_at(mass, speed) / TONGUE.resists_on_average()
    }
    /// How far every plane slides, m, if there is one for each length of a block, and all do the same.
    pub fn slides(&self) -> f64 {
        // Shortened by so much, a rail with planes at 45 degrees has slid by the square root of two of that along them.
        2f64.sqrt() * self.gives / (self.long / self.block)
    }
    /// By which share of its way a plane runs ahead of the others, if it holds this much less firmly than they do.
    pub fn ahead(weaker: f64) -> f64 {
        let [low, high] = [TONGUE.resists(0.0), TONGUE.resists(1.0)];
        weaker * 0.5 * (low + high) / (high - low)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        plan::CAR,
        strategy::latch::{BOLT, NEEDED},
        units::{K_B, T_ROOM},
    };

    /// 50 kilometres an hour.
    const SPEED: f64 = 13.9;

    #[test]
    fn half_a_metre_is_enough_to_stop_a_car() {
        assert!((energy(CAR, SPEED) / 125e3 - 1.0).abs() < 0.02, "{}", energy(CAR, SPEED));
        let g = RAILS.stop(SPEED) / 9.81;
        assert!((15.0..25.0).contains(&g), "{g} times its weight");
    }

    /// They slip under a load that a frame of blocks can bear when it is pressed, and above that of a hard stop.
    #[test]
    fn rails_slip_before_anything_else_breaks() {
        let first = 2.0 * TONGUE.resists(0.0);
        let last = 2.0 * TONGUE.resists(1.0);
        assert!(first > 2.0 * NEEDED, "{first} Pa");
        let frame = MaterialId::Frame.get();
        assert!(last < 0.3 * frame.lattice(frame.fill).strength(), "{last} Pa");
    }

    /// There is no time to give off heat.
    #[test]
    fn rails_get_warm_but_do_not_burn() {
        let volume = 2.0 * RAILS.side * RAILS.side * RAILS.gives;
        // A twentieth of it is diamond: density and specific heat.
        let warmer = energy(CAR, SPEED) / (volume * 0.05 * 3510.0 * 510.0);
        assert!((100.0..130.0).contains(&warmer), "{warmer} K");
    }

    /// What the list of gaps says. The energy is counted over all snaps, and once more by the load on the planes.
    #[test]
    fn tongues_take_up_all_of_the_energy() {
        let share = RAILS.tongues(CAR, SPEED);
        assert!((0.75..0.9).contains(&share), "{share} of the places");
        let planes = 2.0 * RAILS.long / RAILS.block * RAILS.side * RAILS.side * 2f64.sqrt();
        let ridges = RAILS.slides() / TONGUE.pitch;
        let taken = share * planes / TONGUE.area * ridges * TONGUE.snap() * TONGUE.resists_on_average()
            / TONGUE.resists(1.0);
        assert!((taken / energy(CAR, SPEED) - 1.0).abs() < 1e-9, "{taken} J");
        assert!((200.0..250.0).contains(&ridges), "{ridges}");
    }

    /// Why there are no bolts on these planes.
    #[test]
    fn bolts_would_not_do_because_each_breaks_only_once() {
        let planes = 2.0 * RAILS.long / RAILS.block * RAILS.side * RAILS.side * 2f64.sqrt();
        let one_in_forty = planes / BOLT.area * BOLT.work / 40.0;
        assert!(one_in_forty < 0.05 * energy(CAR, SPEED), "{one_in_forty} J");
    }

    #[test]
    fn tongues_bend_but_neither_break_nor_tremble() {
        let frame = MaterialId::Frame.get();
        assert!(TONGUE.stress() < 1.01 * frame.strength, "{} Pa", TONGUE.stress());
        let trembles = (K_B * T_ROOM / TONGUE.stiffness()).sqrt();
        assert!(trembles < 0.03 * TONGUE.first * TONGUE.ridge, "{trembles} m");
        assert!(TONGUE.snap() > 1000.0 * K_B * T_ROOM);
        // A plane slides so slowly that a tongue is at rest again long before the next ridge.
        let speed = 2f64.sqrt() * SPEED * RAILS.block / RAILS.long;
        assert!(speed / TONGUE.pitch < 1e4, "{} snaps a second", speed / TONGUE.pitch);
    }

    /// A plane that holds a tenth less firmly must not slide off its neighbour.
    #[test]
    fn no_plane_runs_away() {
        let slid = RAILS.slides() * (1.0 + Rails::ahead(0.1));
        assert!(slid < 1.05 * RAILS.block, "{slid} m");
    }
}
