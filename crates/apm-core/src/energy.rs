//! Where the joules go (C42–C46).

use serde::Serialize;

use crate::{
    factory::{Factory, REFERENCE_SPEED},
    mill::Purifier,
    units::{DALTON, EV, KWH, N_A, T_ROOM, thermal_energy},
};

/// Chemical energy to turn feedstock into bonded product, per kilogram of carbon-rich solid (C44). This is the book's
/// figure: a comparison with burning fuel, not a calculation. It lies between [`least_bonding`] and [`our_steps`].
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

/// What bonding gives off if the drive neither puts work in nor gets any out, J/kg: what is left over when acetylene becomes
/// diamond and hydrogen, from their heats of formation.
pub fn least_bonding() -> f64 {
    const ACETYLENE: f64 = 228.23e3;
    const DIAMOND: f64 = 1.863e3;
    (ACETYLENE - 2.0 * DIAMOND) / (2.0 * 12.011e-3)
}

/// What the steps of our own trials give off in the mills, J/kg, if the drive gets back this share of its work, as with a
/// spring. All of them have only been tried on their own, and not with the same tool.
pub fn our_steps(recovered: f64) -> f64 {
    /// Work for each pair of carbon atoms, J: to press acetylene on to a tool, and to pull the tool off again.
    const PRESSED: f64 = 0.72 * EV;
    const PULLED_OFF: f64 = 2.55 * EV;
    /// To take both hydrogens away, and what comes back while what took them leaves.
    const TAKEN: [f64; 2] = [3.95 * EV, 3.28 * EV];
    /// Single atoms of hydrogen then free what took them. For each pair of carbon atoms, almost one molecule has to be split
    /// for that, and this heat is set free where they react.
    const SPLIT: f64 = 0.953 * 4.52 * EV;
    let [taken, back] = TAKEN;
    let drive = (PRESSED + PULLED_OFF) * (1.0 - recovered) + taken - recovered * back;
    least_bonding() + (drive + SPLIT) * N_A / (2.0 * 12.011e-3)
}

/// Hydrogens that takers have to fetch for each pair of carbon atoms: the two of the molecule, and those that keep the diamond
/// calm until their own groove is filled. The fewest: only the far side of each groove has them. The most: the whole face.
pub const FETCHED: [f64; 3] = [2.0, 3.0, 4.0];

/// What bonding gives off, J/kg, if takers of carbon with a triple bond fetch so many hydrogens for each pair, and the drive gets
/// back this share of its work. A germanium atom holds each taker while it lets go of its hydrogen, and is then pulled off. No
/// hydrogen has to be split for that. How the takers let go is still open: see "Getting tools ready again" in [`crate::gaps`].
pub fn with_takers(fetched: f64, recovered: f64) -> f64 {
    /// Work for each pair, J: to press the molecule on to the tool, and to pull the tool off the pair.
    const LAID: f64 = (0.72 + 2.55) * EV;
    /// To pull the germanium off again that held a taker while it lost its hydrogen: 4.64 and 4.76 eV by two accurate methods, and
    /// 4.81 published.
    const FREED: f64 = 4.8 * EV;
    least_bonding() + (LAID + fetched * FREED) * (1.0 - recovered) * N_A / (2.0 * 12.011e-3)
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
    fn hydrogen_on_the_face_has_its_price() {
        let [fewest, some, most] = FETCHED.map(|fetched| with_takers(fetched, 0.0) / 1e6);
        assert!((60.0..63.0).contains(&fewest) && (79.0..82.0).contains(&some), "{fewest} {some} MJ/kg");
        assert!((98.0..101.0).contains(&most), "{most} MJ/kg");
        // More than three times the book's figure, and nearly twice what the steps give off that the page counts with.
        assert!(most * 1e6 > 3.2 * BONDING_PER_KG && most * 1e6 < 2.0 * our_steps(0.0));
        // Springs that give back half of the work would make up for that.
        assert!(with_takers(FETCHED[2], 0.5) < our_steps(0.0));
        // With all of it, only the heat of the reaction itself is left.
        assert!((with_takers(FETCHED[2], 1.0) / least_bonding() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn c44_burning_carbon_gives_about_thirty_megajoules_or_eight_kilowatt_hours() {
        assert!((CARBON_COMBUSTION / 32.8e6 - 1.0).abs() < 0.01);
        assert!((BONDING_PER_KG / KWH - 8.33).abs() < 0.01);
    }

    /// What the narrator says: almost twice as much as the book reckons with.
    #[test]
    fn c44_the_books_figure_lies_between_chemistry_and_our_steps() {
        assert!((least_bonding() / 9.35e6 - 1.0).abs() < 0.01, "{}", least_bonding());
        let none = our_steps(0.0);
        assert!((none / 56e6 - 1.0).abs() < 0.01, "{none}");
        assert!((1.8..1.95).contains(&(none / BONDING_PER_KG)));
    }

    /// What the list of gaps says about getting work back.
    #[test]
    fn a_machine_that_recovers_work_needs_less() {
        let [most, all] = [0.8, 1.0].map(our_steps);
        assert!((most / 35e6 - 1.0).abs() < 0.02, "{most}");
        assert!((all / 29e6 - 1.0).abs() < 0.02, "{all}");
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
