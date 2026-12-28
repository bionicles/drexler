//! Mills at full speed: as many sheets of them, one behind the other, as it takes for the arms never to wait.
//!
//! A sheet is a wall of mills with its film of water and its ribs for gas, and thinner than a hair. A stack of thousands stands
//! where the shelves are. Pipes for water and gas run through it from back to front, and so do the rows of blocks. What they
//! take up of the face is lost for mills. The hotter the water may leave, the thinner its pipes, but the more blocks fail.

use serde::Serialize;

use super::Line;
use crate::{
    mill::{BELT, DAY},
    supply::{self, PRESSURE, RIBS},
};

/// Share of the face that rows of blocks take up on their way to the hatches, with room to move.
const ROWS: f64 = 0.25;
/// How fast water and gas flow in their pipes, m/s.
const FLOWS: [f64; 2] = [5.0, 25.0];
/// Heat to warm a cubic metre of water by 1 K, J.
const WATER_HEAT: f64 = 4.17e6;
/// How much hotter than the water the mills are, K.
const HOTTER: f64 = 2.0;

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

/// Thickness of a sheet, m: a belt, and behind it the film of water with a wall on either side. The ribs that bring the gas run
/// through all three.
pub fn sheet() -> f64 {
    BELT + RIBS.long
}

impl Line {
    /// The shallowest stack for so many `cars` a day, if there is any through which its water and its gas fit.
    pub fn stack(&self, cars: f64) -> Option<Stack> {
        let warm = (1..=100).map(|n| self.water[0] + 0.5 * f64::from(n));
        // The mills may not get hotter than on the wall of now.
        let warm = warm.filter(|celsius| *celsius + HOTTER <= self.water[1]);
        let stacks = warm.filter_map(|celsius| self.stack_at(cars, celsius));
        stacks.min_by(|a, b| a.depth.total_cmp(&b.depth))
    }

    /// The one from which the water leaves at so many °C.
    fn stack_at(&self, cars: f64, celsius: f64) -> Option<Stack> {
        let [height, width] = Self::wall();
        let face = height * width;
        let scrap = self.scrap(celsius + HOTTER);
        let kilograms = self.laid(scrap) * cars;
        let heat = self.heat * kilograms / DAY;
        let water = heat / (WATER_HEAT * (celsius - self.water[0]));
        // Acetylene goes in, and as many molecules of hydrogen come out again.
        let gas = supply::volume(kilograms / DAY, self.gas.max(PRESSURE), celsius);
        let pipes = 2.0 * (water / FLOWS[0] + gas / FLOWS[1]) / face;
        let left = 1.0 - ROWS - pipes;
        if left <= 0.05 {
            return None;
        }
        // What the tools of one sheet lay in a day, if they never have to wait but for spares.
        let one = kilograms * self.tools * self.pace(scrap) / self.rate(kilograms) / self.walls;
        let sheets = kilograms / (one * left);
        Some(Stack { sheets, depth: sheets * sheet(), left, heat, water: [water, celsius], scrap })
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
    use crate::energy::{BONDING_PER_KG, our_steps};

    /// A car every thirty seconds.
    const FULL: f64 = 2880.0;

    fn line() -> Line {
        Line { gas: 3.0 * PRESSURE, ..Line::demo() }
    }

    /// What the narrator and the list of gaps say.
    #[test]
    fn at_full_speed_the_mills_for_a_light_car_are_less_than_a_metre_deep() {
        assert!((90e-6..96e-6).contains(&sheet()), "{}", sheet());
        let heavy = line().stack(FULL).expect("it fits");
        assert!((0.9..1.4).contains(&heavy.depth) && (1.2e9..1.7e9).contains(&heavy.heat), "{heavy:?}");
        for heat in [BONDING_PER_KG, our_steps(0.0)] {
            let light = Line { heat, ..line().lighter() }.stack(FULL).expect("it fits");
            assert!((0.3..1.0).contains(&light.depth), "{light:?}");
        }
        // With our own sum of the heat, the water for the heavy car does not fit through.
        assert_eq!(Line { heat: 96e6, ..line() }.stack(FULL), None);
    }

    #[test]
    fn old_cars_make_it_thin() {
        let used = Line { renewed: 0.02, ..line() }.stack(FULL).expect("it fits");
        assert!(used.depth < 0.02 && used.heat < 4e7, "{used:?}");
    }

    #[test]
    fn one_sheet_is_what_the_film_shows() {
        let line = Line::demo();
        let stack = line.stack(1.0).expect("it fits");
        // Pipes and rows leave less than the whole face.
        assert!((0.8..1.8).contains(&stack.sheets), "{stack:?}");
    }
}
