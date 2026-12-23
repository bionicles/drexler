//! Where the joules go (C42–C46).

use serde::Serialize;

use crate::{
    factory::Factory,
    mill::Purifier,
    units::{DALTON, KWH, T_ROOM, thermal_energy},
};

/// Chemical energy to turn feedstock into bonded product, per kilogram of carbon-rich solid (C44).
pub const BONDING_PER_KG: f64 = 30e6;
/// Heat of combustion of carbon to CO₂, J/kg (393.5 kJ/mol): the page's yardstick.
pub const CARBON_COMBUSTION: f64 = 393.5e3 / 12.011e-3;
/// Drive losses as a multiple of the kinetic energy a part has in transit. Conservative: nothing is
/// recovered when it stops.
const DRIVE_LOSS: f64 = 10.0;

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

/// Every stage lifts every gram once, at the same speed: ½v² per stage, times the loss factor.
fn motion(factory: &Factory) -> f64 {
    f64::from(factory.stages) * DRIVE_LOSS * 0.5 * factory.speed * factory.speed
}

/// Upper bound for sorting: telling target from impurity to within `leak` takes a binding free-energy
/// difference of k_BT·ln(1/leak), and we assume none of it is ever recovered. Per 26-Da acetylene.
fn purification(purifier: &Purifier) -> f64 {
    let per_molecule = thermal_energy(T_ROOM) * (1.0 / purifier.leak).ln();
    f64::from(purifier.stages_for(1e-15)) * per_molecule / (26.04 * DALTON)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c44_burning_carbon_gives_about_thirty_megajoules_or_eight_kilowatt_hours() {
        assert!((CARBON_COMBUSTION / 32.8e6 - 1.0).abs() < 0.01);
        assert!((BONDING_PER_KG / KWH - 8.33).abs() < 0.01);
    }

    #[test]
    fn c42_bonding_dominates_and_motion_is_negligible() {
        let ledger = EnergyLedger::from_feedstock(&Factory::demo(), &Purifier::default());
        assert!(ledger.bonding > 0.8 * ledger.total(), "{ledger:?}");
        assert!(ledger.motion < 1e-4 * ledger.total(), "{ledger:?}");
        assert!(ledger.motion < 100.0, "the narrator says less than a hundred joules a kilogram");
    }

    #[test]
    fn c46_building_from_blocks_skips_the_molecular_toll() {
        let factory = Factory::demo();
        let from_blocks = EnergyLedger::from_blocks(&factory).total();
        let from_scratch = EnergyLedger::from_feedstock(&factory, &Purifier::default()).total();
        assert!(from_scratch / from_blocks > 1e5);
    }
}
