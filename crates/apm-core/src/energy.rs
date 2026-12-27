//! Where the joules go (C42–C46).

use serde::Serialize;

use crate::{
    factory::{Factory, REFERENCE_SPEED},
    mill::Purifier,
    units::{DALTON, EV, KWH, N_A, T_ROOM, thermal_energy},
};

/// Chemical energy to turn feedstock into bonded product, per kilogram of carbon-rich solid (C44). This is the book's
/// figure: a comparison with burning fuel, not a calculation. It lies between [`least_bonding`] and [`published_steps`].
pub const BONDING_PER_KG: f64 = 30e6;
/// Heat of combustion of carbon to CO₂, J/kg (393.5 kJ/mol): the page's yardstick.
pub const CARBON_COMBUSTION: f64 = 393.5e3 / 12.011e-3;
/// Fastest that the hands of the arms move, m/s, at every stage alike. On average it is a little more than half of that.
pub const HAND_SPEED: f64 = 6.2;
/// Mass that is swung about for each kilogram of part: the part, and its share of the arm, there and back.
const SWUNG: f64 = 2.1;
/// How hard surfaces that slide on each other resist, Pa. Measured: 0.02 million for flakes of graphite, at up to 2.5 m/s.
/// Nobody has measured it for diamond on diamond at this speed.
const SLIDING: f64 = 0.1e6;
/// How much surface slides how far in rails and joints, at each stage, for each kilogram of product: m³.
const SLID: f64 = 0.036;

/// The least that bonding can give off, J/kg: what is left over when acetylene becomes diamond and hydrogen, from their
/// heats of formation.
pub fn least_bonding() -> f64 {
    const ACETYLENE: f64 = 226.7e3;
    const DIAMOND: f64 = 1.9e3;
    (ACETYLENE - 2.0 * DIAMOND) / (2.0 * 12.011e-3)
}

/// What published reaction steps give off, J/kg, if the machine gets back this share of the work of pulling bonds apart, as a
/// spring would. For each pair of carbon atoms, one tool sets it down and three are made ready again, and each of these four
/// ends with a bond to germanium that is pulled apart. Then two hydrogens have to leave, and acetylene itself brings some
/// energy in.
pub fn published_steps(recovered: f64) -> f64 {
    const PULLED_APART: f64 = 4.8 * EV;
    const HYDROGEN_FREED: f64 = 2.5 * EV;
    const FROM_FEEDSTOCK: f64 = 2.3 * EV;
    (4.0 * PULLED_APART * (1.0 - recovered) + HYDROGEN_FREED + FROM_FEEDSTOCK) * N_A / (2.0 * 12.011e-3)
}

/// Energy per kilogram of product, by where it is spent. All J/kg.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct EnergyLedger {
    /// Preparing and bonding monomers.
    pub bonding: f64,
    /// Sorting feedstock molecules from impurities.
    pub purification: f64,
    /// Swinging parts through every arm-built stage.
    pub motion: f64,
}

impl EnergyLedger {
    /// The ledger for product built from raw feedstock.
    pub fn from_feedstock(factory: &Factory, purifier: &Purifier) -> Self {
        Self { bonding: BONDING_PER_KG, purification: purification(purifier), motion: motion(factory) }
    }
    /// The same for the factory that the film shows.
    pub fn demo() -> Self {
        Self::from_feedstock(&Factory::demo(), &Purifier::default())
    }
    /// The ledger for product built from blocks already in the stockpile.
    pub fn from_blocks(factory: &Factory) -> Self {
        Self { motion: motion(factory), ..Self::default() }
    }
    /// Sum over all uses.
    pub fn total(&self) -> f64 {
        self.bonding + self.purification + self.motion
    }
    /// Sum in kilowatt-hours per kilogram.
    pub fn total_kwh(&self) -> f64 {
        self.total() / KWH
    }
}

/// What `mass` kilograms cost at 2026 prices in the United States, dollars: electricity for bonding, and acetylene, as if
/// all of it were carbon.
pub fn price(mass: f64) -> [f64; 2] {
    const PER_KWH: f64 = 0.0914;
    const PER_KILOGRAM: f64 = 1.02;
    const ACETYLENE_FOR_CARBON: f64 = 26.04 / 24.02;
    [BONDING_PER_KG / KWH * PER_KWH * mass, ACETYLENE_FOR_CARBON * PER_KILOGRAM * mass]
}

/// At every stage, every gram is lifted once, with the arm that does it, and everything slides in rails and joints. We
/// assume that nothing is recovered when things stop.
fn motion(factory: &Factory) -> f64 {
    let swinging = SWUNG * 0.5 * (HAND_SPEED * factory.speed / REFERENCE_SPEED).powi(2);
    f64::from(factory.stages) * (swinging + SLIDING * SLID)
}

/// Upper bound for sorting: telling target from impurity to within `leak` takes a binding free-energy
/// difference of k_BT·ln(1/leak), and we assume none of it is ever recovered. Per kilogram of the carbon in it.
fn purification(purifier: &Purifier) -> f64 {
    let per_molecule = thermal_energy(T_ROOM) * (1.0 / purifier.leak).ln();
    f64::from(purifier.stages_for(1e-15)) * per_molecule / (2.0 * 12.011 * DALTON)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c44_burning_carbon_gives_about_thirty_megajoules_or_eight_kilowatt_hours() {
        assert!((CARBON_COMBUSTION / 32.8e6 - 1.0).abs() < 0.01);
        assert!((BONDING_PER_KG / KWH - 8.33).abs() < 0.01);
    }

    /// What the narrator says: up to three times as much as the book reckons with.
    #[test]
    fn c44_the_books_figure_lies_between_chemistry_and_published_steps() {
        assert!((least_bonding() / 9.3e6 - 1.0).abs() < 0.01, "{}", least_bonding());
        let none = published_steps(0.0);
        assert!((none / 96e6 - 1.0).abs() < 0.01, "{none}");
        assert!((3.0..3.5).contains(&(none / BONDING_PER_KG)));
    }

    /// What the list of gaps says about getting work back.
    #[test]
    fn a_machine_that_recovers_work_needs_a_third() {
        let [none, most, all] = [0.0, 0.8, 1.0].map(published_steps);
        assert!(((none - all) / 77e6 - 1.0).abs() < 0.01, "{}", none - all);
        assert!((most / 35e6 - 1.0).abs() < 0.02, "{most}");
    }

    /// What the list of gaps says about the price of the car.
    #[test]
    fn c09_the_car_costs_more_than_a_dinner() {
        let [electricity, acetylene] = price(crate::plan::CAR);
        assert!((940.0..1040.0).contains(&electricity), "{electricity}");
        assert!((1390.0..1490.0).contains(&acetylene), "{acetylene}");
    }

    #[test]
    fn c42_bonding_dominates_and_motion_is_negligible() {
        let ledger = EnergyLedger::demo();
        assert!(ledger.bonding > 0.8 * ledger.total(), "{ledger:?}");
        assert!(ledger.motion < 3e-3 * ledger.total(), "the narrator says hardly any: {ledger:?}");
    }

    #[test]
    fn c46_building_from_blocks_skips_the_molecular_toll() {
        let factory = Factory::demo();
        let from_blocks = EnergyLedger::from_blocks(&factory).total();
        let from_scratch = EnergyLedger::from_feedstock(&factory, &Purifier::default()).total();
        assert!(from_scratch / from_blocks > 300.0);
    }
}
