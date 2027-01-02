//! Where the joules go (C42–C46).

use serde::Serialize;

use crate::{
    carbon, exhaust,
    factory::{Factory, REFERENCE_SPEED},
    mill::{Purifier, SORTER, STAGES},
    supply::CARBON,
    units::{EV, KWH, T_ROOM, thermal_energy},
};

/// Chemical energy to turn feedstock into bonded product, per kilogram of carbon-rich solid (C44). This is the book's
/// figure: a comparison with burning fuel, not a calculation. It lies between [`REACTION`] and [`HEAT`].
pub const BOOK: f64 = 30e6;
/// Heat of combustion of carbon to CO₂, J/kg (393.5 kJ/mol): the page's yardstick.
pub const CARBON_COMBUSTION: f64 = -carbon::CO2 / carbon::MOL;
/// Fastest that the hands of the arms move, m/s, at every stage alike. On average it is a little more than half of that.
pub const HAND_SPEED: f64 = 7.3;
/// Mass that is swung about for each kilogram of part: the part, and its share of the arm, which is solid, there and back.
const SWUNG: f64 = 3.7;
/// How hard surfaces that slide on each other resist, Pa. Measured: 0.02 million for flakes of graphite, at up to 2.5 m/s.
/// Nobody has measured it for diamond on diamond at this speed.
pub(crate) const SLIDING: f64 = crate::strategy::grip::SLIDING;
/// How much surface slides how far in rails and joints, at each stage, for each kilogram of product: m³.
const SLID: f64 = 0.036;

/// What is left over when acetylene becomes diamond and hydrogen, J/kg, from their heats of formation.
pub const REACTION: f64 = (carbon::ACETYLENE - 2.0 * carbon::DIAMOND) / (2.0 * carbon::MOL);

/// Taker releases per pair. Strip both H, cap every new C, then clear
/// only the sites with a partner above. The missing clears on the slopes
/// and top balance the extra caps below and on the underside.
pub const FREED: f64 = 6.0 + crate::mill::CAPS.sides / crate::mill::BLOCK_PAIRS;

/// An electronvolt for each pair of carbon atoms, in J for each kilogram.
const PER_PAIR: f64 = EV / CARBON;

/// Cost of resetting one taker, eV. Trial from the same drive estimate.
const RESET: f64 = 4.8;
/// Clear both sides of every internal face once, all-diamond upper estimate.
/// The small share of caps left on exterior faces is neglected.
pub const PRESS: f64 =
    crate::mill::CAPS.total() * crate::strategy::latch::MATCH * RESET * PER_PAIR / crate::mill::BLOCK_PAIRS;

/// Trial work to seat one head, J/kg. Check by measuring the powered index.
pub const INDEXING: f64 = EV / CARBON;
/// Rolling guides. One contact a cell square at each edge. Both ways
/// to the last drum, at the slip assumed for the rest of the plant.
pub const TRANSPORT: f64 = INDEXING
    + SLIDING
        * crate::strategy::grip::SLIP
        * (2.0 * crate::mill::DIAMOND * crate::mill::DIAMOND)
        * (2.0 * (exhaust::PASSAGE.long + crate::mill::LONG_BELT))
        / (crate::supply::HEADS * CARBON);
/// Positive handle work per placement, eV. Integrate the three slab strokes
/// in close_grip.txt. The two taker cycles are separate trials in printing.txt.
const PLACE: f64 = (1.34372 + 1.30152 + 1.09993) / 3.0 + (0.251 + 0.266) / 2.0;
/// Work for placement, resetting the takers, joining pieces and carrying the strips, J/kg.
pub const DRIVE: f64 = (PLACE + FREED * RESET) * PER_PAIR + PRESS + TRANSPORT;

/// Isothermal compression from one pascal to one bar at half ideal efficiency (design assumption).
pub const COMPRESSION: f64 = thermal_energy(T_ROOM) * exhaust::LOG_RATIO / CARBON / 0.5;
// Reclaim one molecule per rejected head. Budget its binding energy and
// compression, plus returning the free gas. Test on damaged loads too.
const RECOVERY: f64 = (exhaust::RESERVE - 1.0) * (exhaust::BINDING / CARBON + COMPRESSION)
    + exhaust::RESERVE * exhaust::GAS * COMPRESSION;
/// Electricity for the cold transfer and hot locks, J/kg. Assume electric resistance heaters.
pub const EXHAUST: f64 = crate::carbon::RELEASED * PER_MOLECULE + exhaust::SENSIBLE + RECOVERY;
const PER_MOLECULE: f64 = exhaust::GRIP / CARBON + COMPRESSION;

/// Charge kT ln(selectivity) on every stage feed, including recirculation. ln(50) = 2 ln(10) − ln(2).
pub(crate) const SORTING: f64 =
    SORTER.balance(STAGES)[2] * thermal_energy(T_ROOM) * (2.0 * std::f64::consts::LN_10 - std::f64::consts::LN_2)
        / CARBON;

/// Heat rejected outside the mill wall per kg, J.
// Adsorption transfers part of the reaction heat to the lock.
pub const EXTERNAL: f64 = EXHAUST + SORTING + exhaust::BINDING / CARBON;
/// Total heat rejected per kg, J.
pub const HEAT: f64 = REACTION + DRIVE + EXHAUST + SORTING;

/// The same if half of the drive's work came back, by springs that are wound up while a tool is pulled, J. That is the most one can hope for: in the
/// two rounds, more than nine tenths of all falls in energy were sudden, when a bond closes or a hydrogen jumps, and a jump winds up no spring. Nobody
/// has designed such a drive.
pub const SPARING: f64 = HEAT - 0.5 * DRIVE;

/// Energy per kilogram of product, by where it is spent. All J/kg.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct EnergyLedger {
    /// Bonding, making the tools ready again, and driving off the hydrogen. The feedstock's own energy comes on top.
    pub bonding: f64,
    /// Sorting feedstock molecules from impurities.
    pub purification: f64,
    /// Swinging parts through every arm-built stage.
    pub motion: f64,
}

impl EnergyLedger {
    /// The ledger for product built from raw feedstock.
    pub fn from_feedstock(factory: &Factory, purifier: &Purifier) -> Self {
        Self { bonding: DRIVE + EXHAUST, purification: purification(purifier), motion: motion(factory) }
    }
    /// The same for the factory that the film shows.
    pub fn demo() -> Self {
        Self::from_feedstock(&Factory::demo(), &Purifier::default())
    }
    /// The ledger for product built from blocks already in the stockpile.
    pub fn from_blocks(factory: &Factory) -> Self {
        Self { motion: motion(factory), ..Self::default() }
    }
    /// Scale the carbon recipe by carbon, pumps by exported H₂ and motion by total mass.
    pub fn for_batch(self, batch: carbon::Balance) -> Self {
        let [c, h] = batch.solid;
        Self {
            bonding: (self.bonding - crate::carbon::RELEASED * PER_MOLECULE) * c
                + PER_MOLECULE * batch.hydrogen.max(0.0) / carbon::HYDROGEN,
            purification: self.purification * c,
            motion: self.motion * (c + h),
        }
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

/// Dollars for mill electricity and raw acetylene for `mass` kg of capped diamond. Assumed US prices, 2026.
pub fn price(mass: f64) -> [f64; 2] {
    const PER_KWH: f64 = 0.0914;
    const PER_KILOGRAM: f64 = 1.02;
    let feed = carbon::Balance::diamond(mass, carbon::Feed::Bought);
    [EnergyLedger::demo().for_batch(feed).total() / KWH * PER_KWH, feed.raw * PER_KILOGRAM]
}

/// At every stage, every gram is lifted once, with the arm that does it, and everything slides in rails and joints. We
/// assume that nothing is recovered when things stop.
fn motion(factory: &Factory) -> f64 {
    let swinging = SWUNG * 0.5 * (HAND_SPEED * factory.speed / REFERENCE_SPEED).powi(2);
    f64::from(factory.stages) * (swinging + SLIDING * SLID)
}

/// Sorting: telling target from impurity to within `leak` takes a binding free-energy
/// difference of k_BT·ln(1/leak), and we assume none of it is ever recovered. Per kilogram of the carbon in it.
fn purification(purifier: &Purifier) -> f64 {
    let per_molecule = thermal_energy(T_ROOM) * (1.0 / purifier.leak).ln();
    purifier.balance(STAGES)[2] * per_molecule / CARBON
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_travel_in_energy_recovers_the_drive_work() {
        // Rises minus falls give the net change. Rises plus falls give total travel.
        let records = include_str!("../../apm-md/data/two_rounds.txt");
        let mut cost = 0.;
        for end in ["taker 1 ", "taker 2 "] {
            for turn in 1..=2 {
                let label = format!("{turn} {end}");
                let path: Vec<f64> = records
                    .lines()
                    .filter(|s| s.starts_with('{'))
                    .filter_map(|s| {
                        let point: serde_json::Value = serde_json::from_str(s).unwrap();
                        point["picture"].as_str()?.starts_with(&label).then(|| point["net"].as_f64().unwrap())
                    })
                    .collect();
                let travel: f64 = path.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
                cost += (travel + path.last().unwrap() - path[0]) / 2.;
            }
        }
        let mut strokes = 0;
        let mut placement = 0.;
        for line in include_str!("../../apm-md/data/close_grip.txt").lines().skip(1) {
            let row: Vec<_> = line.split_whitespace().collect();
            strokes += i32::from(row[1].ends_with("-at-3.00"));
            let step: f64 = row[6].parse().unwrap();
            placement += (step.abs() + step) / 2.;
        }
        assert!((cost / 2. + placement / f64::from(strokes) - PLACE).abs() < 1e-5);
    }

    #[test]
    fn c44_burning_carbon_gives_about_thirty_megajoules_or_eight_kilowatt_hours() {
        assert!((CARBON_COMBUSTION / 32.8e6 - 1.0).abs() < 0.01);
        assert!((BOOK / KWH - 8.33).abs() < 0.01);
    }

    /// What the narrator says: more than five times as much as the book reckons with, if nothing comes back.
    #[test]
    fn c44_the_books_figure_lies_between_the_reaction_and_our_recipe() {
        assert!((REACTION / 9.35e6 - 1.0).abs() < 0.01, "{REACTION}");
        let ledger = EnergyLedger::demo();
        println!("heat {HEAT} J/kg, ledger {ledger:?}, price {:?}", price(crate::plan::CAR));
        assert!((HEAT - ledger.bonding - ledger.purification - REACTION).abs() < 1e-6);
        assert!(SPARING > REACTION + EXHAUST + ledger.purification && SPARING < ledger.total());
    }

    /// What the list of gaps says about the price of the car.
    #[test]
    fn c09_the_car_costs_more_than_a_dinner() {
        let [electricity, acetylene] = price(crate::plan::CAR);
        assert!(electricity > acetylene);
        assert!(acetylene > crate::plan::CAR);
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
