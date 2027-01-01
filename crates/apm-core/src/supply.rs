//! How acetylene gets to the mills, and what keeps it where it belongs. They end at a wall with a film of water behind it, so it has to
//! come through that; and then it has to get along them, in pipes so narrow that molecules hit the walls nearly as often as each other.

use std::f64::consts::PI;

use serde::Serialize;

use crate::{
    material::Element,
    mill::{MAX_LAYERS, MILLS_AT, PAIRS_PER_TILE},
    plan::CAR,
    units::{DALTON, EV, K_B, T_ROOM},
};

/// Pressure of the gas, Pa, from the pipe outside to the drums, but for what it loses on the way. Whether it could explode depends on how
/// wide a pipe is, too: see [`OBSERVATIONS`].
pub const PRESSURE: f64 = 1e5;
/// Width of the pipe that brings it to the factory, m.
pub const FEED: f64 = 0.03;
/// Mass of a molecule of acetylene, kg; and of the two carbon atoms in it. Some hydrogen stays in the caps.
pub(crate) const MOLECULE: f64 = CARBON + 2.0 * Element::H.weight() * DALTON;
pub(crate) const CARBON: f64 = 2.0 * Element::C.weight() * DALTON;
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
    molecules(CAR * crate::carbon::DIAMOND_C, crate::mill::DAY) / (height * width)
}

/// How fast the gas goes through the ribs behind them then, m/s.
pub fn speed_a_day() -> f64 {
    RIBS.speed(flux_a_day())
}

/// How far a molecule gets before it hits another, m.
pub fn free_path() -> f64 {
    K_B * T_ROOM / (2f64.sqrt() * PI * WIDTH * WIDTH * PRESSURE)
}

/// Long-pipe observations (Pa, m), Sargent, https://www.icheme.org/media/10611/iv-paper-08.pdf.
/// Ignition, fittings and length matter. Require a system hazard assessment (EIGA Doc 123 §11).
pub const OBSERVATIONS: [[f64; 2]; 2] = [[PRESSURE, 0.25], [2.0 * PRESSURE, 0.04]];

/// Knudsen free molecular conductance, m³/s. An extrapolation at a mean free path smaller than the bore.
fn passes([high, wide]: [f64; 2], long: f64) -> f64 {
    let (area, around) = (high * wide, 2.0 * (high + wide));
    let fast = (8.0 * K_B * T_ROOM / (PI * MOLECULE)).sqrt();
    4.0 * fast * area * area / (3.0 * around * long)
}

/// How close the wall has to fit around a roller, so that no gas gets past it to the bare blocks: at most so far from the hydrogens of one to
/// those of the other, m. Where faces touch, it is about 0.25 nm. It has to reach around the roller for more than a pocket is wide,
/// or a pocket would let gas through as it passes.
pub const SEAL: f64 = 0.34e-9;

/// What acetylene has to climb, eV, to get in between two faces of diamond whose hydrogens are so far apart, m. Our sum, with
/// rigid faces and the force field OPLS, which may well come out twice too high.
pub const SQUEEZES: [[f64; 2]; 6] =
    [[0.34e-9, 2.05], [0.35e-9, 1.49], [0.36e-9, 1.06], [0.37e-9, 0.72], [0.38e-9, 0.46], [0.40e-9, 0.11]];

/// Molecules of acetylene that get past all rollers of a mill in a second, if the slits on both sides of each are so wide, m, and the hill at
/// their mouths is so high, eV.
pub fn strays(wide: f64, hill: f64) -> f64 {
    /// How long a slit is, along the roller, m.
    const LONG: f64 = 28e-9;
    let heat = K_B * MILLS_AT[1];
    let slits = 2.0 * PAIRS_PER_TILE * MAX_LAYERS * LONG * wide;
    slits * PRESSURE / (2.0 * PI * MOLECULE * heat).sqrt() * (-hill * EV / heat).exp()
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

/// A pipe along the mills that takes the place of some of them. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Pipe {
    /// Height and width inside.
    pub inside: [f64; 2],
    /// As long as the mills are.
    pub long: f64,
    /// How many mills live on it. They take their share evenly all along.
    pub serves: f64,
}

/// One place in so many belongs to a pipe for what the mills need, and another to one for what their sorting wheels turn away.
pub const PLACES: usize = 27;
/// Pitch from the stage geometry, m. See apm-geom/src/mill.rs.
pub(crate) const BAY: f64 = 6.4 / 3_u32.pow(17) as f64;
/// A mill takes up so much of the wall, m. 1.6 nanometres of each side are walls of its own.
pub(crate) const PLACE: [f64; 2] = [0.5 * BAY, 30.2e-9];
/// So many places wide and high is a pipe: the wider, the less the gas loses.
const WIDE: f64 = 8.0;
/// How thick its walls are, m. They are solid diamond from end to end, and lead heat to the water.
pub(crate) const PIPE_WALL: f64 = 20e-9;
/// One that brings gas, when another one leads back what is turned away.
pub const PIPE: Pipe = Pipe::one_in(PLACES as f64);

impl Pipe {
    /// One that takes up one place in so many, like the one beside it that leads back what is turned away.
    pub const fn one_in(places: f64) -> Self {
        Self {
            inside: [WIDE * PLACE[0] - 2.0 * PIPE_WALL, WIDE * PLACE[1] - 2.0 * PIPE_WALL],
            long: crate::mill::LONG_BELT,
            serves: (places - 2.0) * WIDE * WIDE,
        }
    }

    /// Share of the wall behind the mills that such pipes' own walls take up, both kinds together.
    pub(crate) fn walls() -> f64 {
        let [high, wide] = PIPE.inside;
        2.0 * 2.0 * (high + wide) * PIPE_WALL / (PLACES as f64 * WIDE * WIDE * PLACE[0] * PLACE[1])
    }

    /// Share of its pressure that the gas loses on the way to the far end, if every mill needs so many molecules a second.
    pub fn loss(&self, each: f64) -> f64 {
        // On average, a molecule goes half as far as the pipe is long.
        each * self.serves / passes(self.inside, 0.5 * self.long) * K_B * T_ROOM / PRESSURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_a_day_takes_sixteen_litres_of_gas_a_second() {
        let litres =
            molecules(CAR * crate::carbon::DIAMOND_C, crate::mill::DAY) * K_B * T_ROOM / PRESSURE * 1000.0;
        assert!((litres - 15.6).abs() < 0.3, "{litres}");
        // What the list of gaps says: in the pipes, a molecule gets about a quarter as far as they are wide before it hits another.
        let [high, wide] = PIPE.inside;
        let share = free_path() / (2.0 * high * wide / (high + wide));
        assert!((0.2..0.3).contains(&share), "{share}");
    }

    /// What the list of gaps says about pipes that are safe.
    #[test]
    fn twice_the_pressure_halves_inlet_volume() {
        let flow = |p| volume(CAR * crate::carbon::DIAMOND_C / crate::mill::DAY, p, 45.0);
        assert_eq!(flow(PRESSURE), 2.0 * flow(2.0 * PRESSURE));
    }

    #[test]
    fn a_wall_that_hugs_the_roller_keeps_the_gas_out() {
        let pairs = flux_a_day() * crate::mill::MILL_FRONT * PLACES as f64 / (PLACES as f64 - 2.0);
        let open = strays(0.5e-9, 0.0);
        assert!((1e14..4e14).contains(&open) && open / pairs > 1e6, "{open} a second");
        // Even if the hill is only half as high as we reckon.
        let [apart, hill] = SQUEEZES[0];
        assert!(apart == SEAL && strays(SEAL, 0.5 * hill) < 5.0, "{}", strays(SEAL, 0.5 * hill));
        let budget = crate::twin::Line::demo().leak;
        let needed = K_B * MILLS_AT[1] / EV * (strays(SEAL, 0.0) / budget).ln();
        println!("seal needs {needed} eV, half barrier admits {}/s", strays(SEAL, 0.5 * hill));
        assert!(0.5 * hill < needed && hill > needed);
        let enough = SQUEEZES.iter().filter(|[apart, hill]| strays(*apart, *hill) < 5.0).count();
        assert_eq!(enough, 3, "up to 0.36 nm, if the hill is as high as we reckon");
        let least = K_B * MILLS_AT[1] / EV * (strays(0.36e-9, 0.0) / 5.0).ln();
        assert!((0.90..0.97).contains(&least), "{least} eV");
    }

    /// Every section has gas of its own, for all the tools around each of its drums, in every row.
    #[test]
    fn a_duct_carries_what_a_layer_takes() {
        use crate::mill::{BELT, LAYERS, TILES, TOOLS_AROUND, unhurried};
        let taken = |rate: f64| PAIRS_PER_TILE * TILES[1] * TOOLS_AROUND * rate;
        let carried = passes([3.5e-9, 28e-9], BELT / LAYERS) * PRESSURE / (K_B * T_ROOM);
        let enough = carried / taken(unhurried());
        assert!((230.0..280.0).contains(&enough), "{enough} times");
        assert!((0.022..0.028).contains(&(carried / taken(1e7))), "at the book's rate, it would not do");
    }

    #[test]
    fn gas_gets_through_the_water_easily() {
        assert!(RIBS.share() < 0.01 && speed_a_day() < 0.2, "{} m/s", speed_a_day());
        assert!(RIBS.loss(flux_a_day()) < 0.005, "{}", RIBS.loss(flux_a_day()));
    }

    #[test]
    fn one_place_in_27_is_enough_for_a_pipe() {
        let each = flux_a_day() * PLACE[0] * PLACE[1] * PLACES as f64 / (PLACES as f64 - 2.0);
        let pipe = PIPE;
        assert!(pipe.loss(each) < 1.0, "{}", pipe.loss(each));
        // Of twice as many places, it would lose twice as much.
        let crowded = Pipe { serves: 2.0 * pipe.serves, ..pipe };
        assert!((crowded.loss(each) / pipe.loss(each) - 2.0).abs() < 1e-9);
    }
}
