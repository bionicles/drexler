//! How acetylene gets to the mills. They end at a wall with a film of water behind it, so it has to come through that; and then
//! it has to get along them, in pipes so narrow that molecules hit the walls more often than each other.

use std::f64::consts::PI;

use serde::Serialize;

use crate::{
    plan::CAR,
    units::{DALTON, K_B, T_ROOM},
};

/// Pressure of the gas, Pa: too little for it to explode.
pub const PRESSURE: f64 = 1e5;
/// Mass of a molecule of acetylene, kg; and of the two carbon atoms in it, which are all that stays.
const MOLECULE: f64 = 26.04 * DALTON;
const CARBON: f64 = 24.02 * DALTON;
/// Its width when two of them collide, m; and the viscosity of the gas, Pa·s.
const WIDTH: f64 = 0.45e-9;
const VISCOSITY: f64 = 1.0e-5;

/// Molecules a second that it takes to make blocks of `mass` kilograms in `seconds`.
pub fn molecules(mass: f64, seconds: f64) -> f64 {
    mass / CARBON / seconds
}

/// Room that the acetylene for so many kilograms of carbon takes up at a pressure and at so many °C, m³.
pub fn volume(carbon: f64, pressure: f64, celsius: f64) -> f64 {
    molecules(carbon, 1.0) * K_B * (celsius + 273.15) / pressure
}

/// Molecules that a square metre of the wall behind the mills needs in a second, if they make a car's blocks in a day.
pub fn flux_a_day() -> f64 {
    let [_, height, width] = crate::Factory::demo().chamber;
    molecules(CAR, 86_400.0) / (height * width)
}

/// How fast the gas goes through the ribs behind them then, m/s.
pub fn speed_a_day() -> f64 {
    RIBS.speed(flux_a_day())
}

/// How far a molecule gets before it hits another, m.
pub fn free_path() -> f64 {
    K_B * T_ROOM / (2f64.sqrt() * PI * WIDTH * WIDTH * PRESSURE)
}

/// Hollow ribs that hold the two walls of the film apart, and let the gas through. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Ribs {
    /// Inside.
    pub wide: f64,
    /// From one to the next, up and down and sideways.
    pub apart: f64,
    /// Through the film, and through the walls on both sides.
    pub long: f64,
}

/// Those behind our mills.
pub const RIBS: Ribs = Ribs { wide: 2e-6, apart: 20e-6, long: 23e-6 };

impl Ribs {
    /// Share of the wall that they take up.
    pub fn share(&self) -> f64 {
        0.25 * PI * (self.wide / self.apart).powi(2)
    }
    /// How fast the gas goes through them, m/s, if so many molecules a second are needed behind a square metre of wall.
    pub fn speed(&self, flux: f64) -> f64 {
        flux * K_B * T_ROOM / PRESSURE / self.share()
    }
    /// Share of its pressure that the gas loses in them: smooth flow through a round pipe.
    pub fn loss(&self, flux: f64) -> f64 {
        32.0 * VISCOSITY * self.long * self.speed(flux) / (self.wide * self.wide) / PRESSURE
    }
}

/// A pipe along the mills that takes the place of one of them. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Pipe {
    /// Height and width inside.
    pub inside: [f64; 2],
    /// As long as the mills are.
    pub long: f64,
    /// How many mills live on it. They take their share evenly all along.
    pub serves: f64,
}

/// One place in so many is a pipe for what the mills need, and another for what their sorting wheels turn away.
pub const PLACES: usize = 27;
/// A mill takes up so much of the wall, m. 1.6 nanometres of each side are walls of its own.
const PLACE: [f64; 2] = [24.8e-9, 30.2e-9];
/// One that takes the place of a mill, when another one leads back what is turned away.
pub const PIPE: Pipe =
    Pipe { inside: [PLACE[0] - 1.6e-9, PLACE[1] - 1.6e-9], long: crate::mill::BELT, serves: PLACES as f64 - 2.0 };

impl Pipe {
    /// Share of its pressure that the gas loses on the way to the far end, if every mill needs so many molecules a second. They
    /// fly from wall to wall, and off again in any direction.
    pub fn loss(&self, each: f64) -> f64 {
        let [high, wide] = self.inside;
        let (area, around) = (high * wide, 2.0 * (high + wide));
        let fast = (8.0 * K_B * T_ROOM / (PI * MOLECULE)).sqrt();
        // On average, a molecule goes half as far as the pipe is long.
        let denser = each * self.serves * 0.5 * self.long * 3.0 * around / (4.0 * fast * area * area);
        denser * K_B * T_ROOM / PRESSURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_a_day_takes_sixteen_litres_of_gas_a_second() {
        let litres = molecules(CAR, 86_400.0) * K_B * T_ROOM / PRESSURE * 1000.0;
        assert!((litres - 15.6).abs() < 0.3, "{litres}");
        assert!((40e-9..55e-9).contains(&free_path()), "{}", free_path());
    }

    #[test]
    fn gas_gets_through_the_water_easily() {
        assert!(RIBS.share() < 0.01 && speed_a_day() < 0.2, "{} m/s", speed_a_day());
        assert!(RIBS.loss(flux_a_day()) < 0.005, "{}", RIBS.loss(flux_a_day()));
    }

    #[test]
    fn one_place_in_27_is_enough_for_a_pipe() {
        let each = flux_a_day() * PLACE[0] * PLACE[1];
        let pipe = PIPE;
        assert!((0.25..0.33).contains(&pipe.loss(each)), "{}", pipe.loss(each));
        // Of twice as many places, it would lose twice as much.
        let crowded = Pipe { serves: 2.0 * pipe.serves, ..pipe };
        assert!((crowded.loss(each) / pipe.loss(each) - 2.0).abs() < 1e-9);
    }
}
