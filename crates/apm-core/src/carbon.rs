//! Carbon for the factory from the air, instead of from natural gas.
//!
//! Filters catch carbon dioxide, and let go of it when they are warmed to about 100 °C. That takes about as much heat as the
//! factory has to get rid of anyway ([`crate::heat::Uses`]), but its water is not that hot: a heat pump has to help. Turning it into acetylene takes electricity, and far more of it.

use serde::Serialize;

use crate::energy::EnergyLedger;

/// Molar mass of carbon, kg/mol.
pub(crate) const MOL: f64 = crate::material::Element::C.weight() * 1e-3;
/// Molar enthalpies of formation at 298 K, J/mol, from ATcT, https://atct.anl.gov
pub(crate) const ACETYLENE: f64 = 228.23e3;
pub(crate) const DIAMOND: f64 = 1.863e3;
pub(crate) const CO2: f64 = -393.51e3;
/// Carbon dioxide that holds a kilogram of carbon, kg.
pub const DIOXIDE: f64 = 1.0 + OXYGEN;
/// Hydrogen in the acetylene and oxygen for combustion per kg C. CIAAW standard atomic weights.
pub const HYDROGEN: f64 = crate::material::Element::H.weight() / crate::material::Element::C.weight();
/// kg O₂/kg C.
pub const OXYGEN: f64 = 2.0 * 15.999 / crate::material::Element::C.weight();

/// The least work that makes acetylene from carbon dioxide and water, for each kilogram of carbon in it, J: its free energy of burning.
// NIST Chemistry WebBook, Chase (1998), https://webbook.nist.gov/chemistry/ and ATcT acetylene.
const LEAST: f64 = (2.0 * 394.36 + 237.13 + 209.2) * 1e3 / (2.0 * MOL);
/// Heat to a separate synthesis cooler, J/kg C, after all streams return to room temperature.
pub const SYNTHESIS_HEAT: f64 = FROM_DIOXIDE - (ACETYLENE - 2.0 * CO2 + 285.83e3) / (2.0 * MOL);

/// Share of the electricity that ends up in the acetylene: what is common for making hydrogen from water, and fuel from that.
/// Nobody makes acetylene this way yet.
const EFFICIENCY: f64 = 0.5;

/// Electricity that turns a kilogram of carbon, as carbon dioxide, into acetylene, J. It gives off as much oxygen as burning that carbon takes, and
/// more.
pub const FROM_DIOXIDE: f64 = LEAST / EFFICIENCY;

/// Heat that filters take to let go of a kilogram of carbon dioxide, J: in the middle between good ones and common ones.
const LETTING_GO: f64 = 5e6;
/// How hot they have to get, and how cool the factory's water has to be when it comes back to the mills, °C.
const FILTERS: [f64; 2] = [45.0, 100.0];

/// Electricity for a heat pump that delivers so much `heat` at the second of these temperatures, and takes what it can from
/// something at the first, both in °C, J. Good machines get about half of what nature allows.
pub fn pumped(heat: f64, [cool, hot]: [f64; 2]) -> f64 {
    heat * (hot - cool) / (hot + 273.15) / 0.5
}

/// What it takes to build something out of carbon from the air.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct FromAir {
    /// Carbon dioxide that it holds afterwards, kg.
    pub held: f64,
    /// The least energy for its acetylene, J.
    pub least: f64,
    /// Electricity for all of it, J, with that for sorting, bonding and moving, and for the heat pump.
    pub electricity: f64,
    /// Average heat to remove from mill equipment and synthesis for one batch a day, W.
    pub cooling: [f64; 2],
}

impl FromAir {
    /// For `mass` kilograms, all of it carbon.
    pub fn of(mass: f64) -> Self {
        let least = LEAST * mass;
        let filters = LETTING_GO * DIOXIDE * mass;
        let pump = pumped(filters, FILTERS);
        Self {
            held: DIOXIDE * mass,
            least,
            electricity: FROM_DIOXIDE * mass + EnergyLedger::demo().total() * mass + pump,
            cooling: [crate::energy::HEAT * mass - (filters - pump), SYNTHESIS_HEAT * mass]
                .map(|heat| heat / crate::mill::DAY),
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
        assert!((66e9..68e9).contains(&car.least), "{} J", car.least);
        let hours = car.electricity / 3.6e9;
        println!(
            "air {hours} MWh, {} g/kWh, synthesis {} W",
            car.cleanest_needed(),
            SYNTHESIS_HEAT * crate::plan::CAR / crate::mill::DAY
        );
        assert!(car.electricity > car.least + crate::plan::CAR * EnergyLedger::demo().total());
        let fan = crate::heat::Cooler::default();
        assert!(fan.draught(SYNTHESIS_HEAT * crate::plan::CAR / crate::mill::DAY / 2.0) < 10.0);
        // The heat pump takes less than a thirtieth of that, and there is more than enough heat for it.
        let pump = pumped(LETTING_GO * car.held, FILTERS);
        assert!((0.015..0.03).contains(&(pump / car.electricity)), "{} MWh", pump / 3.6e9);
        assert!(LETTING_GO * car.held - pump < crate::heat::load(crate::plan::CAR, 1.0));
        // Twenty fans of 1.24 metres blow it through at a moderate pace.
        let each = draught(car.held) / (20.0 * std::f64::consts::PI * 0.62 * 0.62);
        assert!((4.0..6.0).contains(&each), "{each} m/s");
        // Wind and sun cause some 10 to 50 grams, and gas about 400.
        assert!((car.cleanest_needed() * hours - car.held).abs() < 1e-9);
    }

    #[test]
    fn at_these_temperatures_water_stores_more_than_sand() {
        let [water, sand] = stored(50.0);
        assert!((3.0..3.3).contains(&(water / sand)));
        // A day's heat of the factory.
        let day = crate::heat::load(crate::plan::CAR, 1.0);
        assert!(day / water < day / sand);
    }
}
