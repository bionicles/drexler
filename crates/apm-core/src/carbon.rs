//! Carbon for the factory from the air, instead of from natural gas.
//!
//! Filters catch carbon dioxide, and let go of it when they are warmed to about 100 °C. That takes about as much heat as the
//! factory has to get rid of anyway ([`crate::heat::Uses`]). Turning it into acetylene takes electricity, and far more of it.

use serde::Serialize;

use crate::energy::EnergyLedger;

/// Carbon dioxide that holds a kilogram of carbon, kg.
pub const DIOXIDE: f64 = 44.01 / 12.011;

/// Energy that burning acetylene gives off, for each kilogram of carbon in it, J. No way back from carbon dioxide and water can
/// take less.
const BURNING: f64 = 1.2996e6 / 0.024_022;

/// What it takes to build something out of carbon from the air.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct FromAir {
    /// Carbon dioxide that it holds afterwards, kg.
    pub held: f64,
    /// The least energy for its acetylene, J.
    pub least: f64,
    /// Electricity for all of it, J, with that for sorting, bonding and moving.
    pub electricity: f64,
}

impl FromAir {
    /// Share of the electricity that ends up in the acetylene: what is common for making hydrogen from water, and fuel from that.
    /// Nobody makes acetylene this way yet.
    const EFFICIENCY: f64 = 0.5;

    /// For `mass` kilograms, all of it carbon.
    pub fn of(mass: f64) -> Self {
        let least = BURNING * mass;
        Self {
            held: DIOXIDE * mass,
            least,
            electricity: least / Self::EFFICIENCY + EnergyLedger::demo().total() * mass,
        }
    }

    /// How much carbon dioxide a kilowatt hour may cause before more is given off than is held, g.
    pub fn cleanest_needed(&self) -> f64 {
        1000.0 * self.held / (self.electricity / 3.6e6)
    }
}

/// Air that filters have to draw in for so many kilograms of carbon dioxide a day, m³/s, if they catch six in ten.
pub fn draught(kilograms: f64) -> f64 {
    /// At 420 parts in a million, kg/m³.
    const IN_AIR: f64 = 0.77e-3;
    kilograms / (0.6 * IN_AIR) / 86_400.0
}

/// Heat that a cubic metre of a store takes up when it is warmed by so many kelvin, J: of water, and of dry sand.
pub fn stored(warmed: f64) -> [f64; 2] {
    [4.17e6, 1600.0 * 830.0].map(|each| each * warmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the list of gaps says about the car in the tour.
    #[test]
    fn a_car_holds_the_carbon_of_five_tons_of_carbon_dioxide() {
        let car = FromAir::of(crate::plan::CAR);
        assert!((4.7e3..4.8e3).contains(&car.held), "{} kg", car.held);
        assert!((69e9..71e9).contains(&car.least), "{} J", car.least);
        let hours = car.electricity / 3.6e9;
        assert!((50.0..52.5).contains(&hours), "{hours} MWh");
        // Twenty fans of 1.24 metres blow it through at a moderate pace.
        let each = draught(car.held) / (20.0 * std::f64::consts::PI * 0.62 * 0.62);
        assert!((4.0..6.0).contains(&each), "{each} m/s");
        // Wind and sun cause some 10 to 50 grams, and gas about 400.
        assert!((90.0..100.0).contains(&car.cleanest_needed()), "{} g/kWh", car.cleanest_needed());
    }

    #[test]
    fn at_these_temperatures_water_stores_more_than_sand() {
        let [water, sand] = stored(50.0);
        assert!((3.0..3.3).contains(&(water / sand)));
        // A day's heat of the factory.
        let day = crate::heat::load(crate::plan::CAR, 1.0);
        assert!((180.0..190.0).contains(&(day / water)), "{} m³", day / water);
    }
}
