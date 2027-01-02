//! Carbon for the factory from the air, instead of from natural gas.
//!
//! Filters catch carbon dioxide, and let go of it when they are warmed to about 100 °C. That takes about as much heat as the
//! factory has to get rid of anyway ([`crate::heat::Uses`]), but its water is not that hot: a heat pump has to help. Turning it into acetylene takes electricity, and far more of it.

use serde::Serialize;

use crate::{energy::EnergyLedger, mill};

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
/// Atomic weight of oxygen. CIAAW (2024), https://ciaaw.org/abridged-atomic-weights.htm
const O: f64 = 15.999;
/// kg O₂/kg C.
pub const OXYGEN: f64 = 2.0 * O / crate::material::Element::C.weight();

/// Hydrogen released in the mills and when matched sites bond in the presses.
/// Ignore the small outside area of the finished struts.
pub const RELEASED: f64 = mill::SURPLUS + (1. - mill::SURPLUS) * crate::strategy::latch::MATCH;
/// Wall proxy for the grown solid. The planner uses each material's composition.
pub const DIAMOND_C: f64 = 1. / (1. + HYDROGEN * (1. - RELEASED));

/// Acetylene supplied to the purifier outside the locks. Assume rejected
/// loads can be recovered inside the lock. Count the separation work in energy.rs.
#[derive(Clone, Copy)]
pub enum Feed {
    /// Buy the raw gas.
    Bought,
    /// Make it from captured CO₂.
    Air,
    /// Burn the batch being replaced and capture this fraction of its CO₂.
    Oven(f64),
    /// Burn only. Store the sorted acetylene until needed.
    Salvage(f64),
}

/// Kilograms per batch. Track the acetylene component. Assume inert dirt
/// leaves unchanged in the waste. Its identity and the leaks need measurement.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Balance {
    /// Carbon and hydrogen retained in blocks.
    pub solid: [f64; 2],
    /// Acetylene entering, sent back within the sorter, discarded and delivered.
    pub raw: f64,
    /// Internal returns count each pass.
    pub returned: f64,
    /// Acetylene sent to waste.
    pub purge: f64,
    /// Sorted acetylene to mills or storage.
    pub delivered: f64,
    /// Carbon in synthesized acetylene.
    pub synthesized: f64,
    /// Carbon from the oven delivered after sorting.
    pub recovered: f64,
    /// CO₂ from outside and unused CO₂ (vented or awaiting conversion).
    pub dioxide: [f64; 2],
    /// Oxygen for combustion and oxygen from synthesis.
    pub oxygen: [f64; 2],
    /// Water for synthesis and water from combustion.
    pub water: [f64; 2],
    /// Net H₂ export. Negative means import.
    pub hydrogen: f64,
}

impl Balance {
    /// How much the sorter takes in and how much comes from the oven.
    pub fn new(solid: [f64; 2], feed: Feed) -> Self {
        let raw = solid[0] * mill::SORTER.balance(mill::STAGES)[0];
        let empty = [0.0; 2];
        match feed {
            Feed::Bought => Self::flows(solid, empty, raw, 0.0, 0.0),
            Feed::Air => Self::flows(solid, empty, raw, raw, 0.0),
            Feed::Oven(share) => Self::flows(solid, solid, raw, raw, solid[0] * share),
            Feed::Salvage(share) => {
                let captured = solid[0] * share;
                Self::flows(empty, solid, captured, captured, captured)
            }
        }
    }

    /// C + O₂ → CO₂, 2 H₂ + O₂ → 2 H₂O, 2 CO₂ + H₂O → C₂H₂ + 5/2 O₂.
    /// Atomic weights above. Complete oxidation and conversion are assumptions.
    /// Feed quantities here are kg of carbon, before sorting.
    fn flows(
        solid: [f64; 2],
        [burned, steam_h]: [f64; 2],
        incoming: f64,
        synthesized: f64,
        captured: f64,
    ) -> Self {
        let [ratio, _, visits] = mill::SORTER.balance(mill::STAGES);
        let raw = incoming * (1.0 + HYDROGEN);
        let delivered = raw / ratio;
        let purge = raw - delivered;
        let steam_o = steam_h * OXYGEN / (4.0 * HYDROGEN);
        Self {
            solid,
            raw,
            delivered,
            purge,
            synthesized,
            returned: delivered * visits * (1.0 - mill::PASS) - purge,
            recovered: captured / ratio,
            dioxide: [(synthesized - captured) * DIOXIDE, (burned - captured) * DIOXIDE],
            oxygen: [burned * OXYGEN + steam_o, synthesized * 1.25 * OXYGEN],
            water: [synthesized * (HYDROGEN + OXYGEN / 4.0), steam_h + steam_o],
            hydrogen: solid[0] * HYDROGEN - solid[1],
        }
    }

    /// Wall reference after pressing.
    pub fn diamond(mass: f64, feed: Feed) -> Self {
        Self::new(Self::piece(mass), feed)
    }

    fn piece(mass: f64) -> [f64; 2] {
        let carbon = mass * DIAMOND_C;
        [carbon, mass - carbon]
    }

    /// Dock totals in kg. Charge sorting when gas is made or bought.
    /// Delayed feed stays in the tank until it is turned into blocks.
    pub(crate) fn dock(laid: f64, burned: f64, bought_c: f64, converted_c: f64) -> Self {
        Self::flows(Self::piece(laid), Self::piece(burned), bought_c + converted_c, converted_c, converted_c)
    }

    /// Synthesis plus the heat pump for outside CO₂, J.
    pub fn electricity(&self) -> f64 {
        FROM_DIOXIDE * self.synthesized + pumped(self.dioxide[0] * LETTING_GO, FILTERS)
    }
}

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
    /// All streams including sorter waste.
    pub gases: Balance,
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
    /// For a batch of grown diamond, including synthesis of the discarded gas.
    pub fn of(mass: f64) -> Self {
        let gases = Balance::diamond(mass, Feed::Air);
        let filters = LETTING_GO * gases.dioxide[0];
        let carbon = gases.solid[0];
        Self {
            gases,
            held: DIOXIDE * carbon,
            least: LEAST * gases.synthesized,
            electricity: gases.electricity() + EnergyLedger::demo().for_batch(gases).total(),
            cooling: [
                crate::energy::HEAT * carbon - (filters - pumped(filters, FILTERS)),
                SYNTHESIS_HEAT * gases.synthesized,
            ]
            .map(|heat| heat / mill::DAY),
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
    kilograms / (0.6 * IN_AIR) / mill::DAY
}

/// Heat that a cubic metre of a store takes up when it is warmed by so many kelvin, J: of water, and of dry sand.
pub fn stored(warmed: f64) -> [f64; 2] {
    [4.17e6, 1600.0 * 830.0].map(|each| each * warmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_routes_close_each_element() {
        // Disassemble the external streams by molecular weight, independently
        // of the process ratios. Include both H import and export.
        use crate::Element::{C, H};
        let (c, h, o) = (C.weight(), H.weight(), O);
        for material in crate::material::MATERIALS {
            let mut solid = [0.0; 2];
            for &(element, share) in material.composition {
                solid[usize::from(element == H)] += share;
            }
            for feed in
                [Feed::Bought, Feed::Air, Feed::Oven(0.0), Feed::Oven(0.9), Feed::Oven(1.0), Feed::Salvage(0.9)]
            {
                let b = Balance::new(solid, feed);
                let bought = if matches!(feed, Feed::Bought) { b.raw } else { 0.0 };
                let fresh = match feed {
                    Feed::Oven(_) => 0.0,
                    Feed::Salvage(_) => -1.0,
                    _ => 1.0,
                };
                let stored = if fresh < 0.0 { b.delivered } else { 0.0 };
                let gas = (bought - b.purge - stored) / (2.0 * (c + h));
                let net = |[used, made]: [f64; 2]| used - made;
                let co2 = net(b.dioxide) / (c + 2.0 * o);
                let water = net(b.water) / (2.0 * h + o);
                let residual = [
                    c * (2.0 * gas + co2) - fresh * solid[0],
                    h * (2.0 * gas + 2.0 * water) - fresh * solid[1] - b.hydrogen,
                    o * (2.0 * co2 + water) + net(b.oxygen),
                ];
                assert!(residual.iter().all(|v| v.abs() < 1e-12), "{b:?} {residual:?}");
                // Each forward cut except the last feeds another stage.
                let visits = b.raw + 2.0 * b.returned + (mill::STAGES - 1) as f64 * b.delivered;
                assert!((visits * mill::PASS - b.returned - mill::STAGES as f64 * b.delivered).abs() < 1e-12);
            }
        }
    }

    /// What the list of gaps says about the car in the tour.
    #[test]
    fn a_car_holds_the_carbon_of_five_tons_of_carbon_dioxide() {
        let car = FromAir::of(crate::plan::CAR);
        assert!((4.7e3..4.8e3).contains(&car.held), "{} kg", car.held);
        assert!(car.least > LEAST * crate::plan::CAR);
        let hours = car.electricity / 3.6e9;
        println!("air {hours} MWh, {} g/kWh, synthesis {} W", car.cleanest_needed(), car.cooling[1]);
        assert!(car.electricity > car.least + crate::plan::CAR * EnergyLedger::demo().total());
        let pump = pumped(LETTING_GO * car.gases.dioxide[0], FILTERS);
        assert!(
            pump > 0.0
                && LETTING_GO * car.gases.dioxide[0] - pump
                    < mill::DAY * crate::heat::load(car.gases.solid[0], mill::DAY)
        );
        assert!(draught(car.gases.dioxide[0]) > draught(car.held));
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
