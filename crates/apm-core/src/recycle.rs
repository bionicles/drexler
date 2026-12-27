//! Closing the loop: assembly run backwards, then the few bad blocks taken back to molecules.

use serde::Serialize;

use crate::energy::EnergyLedger;

/// What happens to a retired product, by mass.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Recycler {
    /// Share of blocks that pass inspection and go straight back to the stockpile.
    pub reuse: f64,
    /// Share of the carbon in all others that comes out of the oven as clean acetylene.
    pub recovered: f64,
}

impl Default for Recycler {
    /// Assumptions, not measurements: blocks are sealed and unworn, so nearly all pass. And no plant is without losses.
    fn default() -> Self {
        Self { reuse: 0.98, recovered: 0.9 }
    }
}

/// Mass and energy for one trip round the loop, per kilogram of retired product.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Loop {
    /// Blocks returned to the stockpile, kg.
    pub blocks: f64,
    /// Material broken down to feedstock molecules and rebuilt, kg.
    pub molecules: f64,
    /// Material lost from the loop, kg. As much acetylene has to come from outside.
    pub lost: f64,
    /// Energy for the round trip, J.
    pub energy: f64,
    /// Energy to make the same kilogram from raw feedstock instead, J.
    pub virgin_energy: f64,
}

impl Recycler {
    /// Balances one kilogram.
    pub fn close(&self, from_feedstock: &EnergyLedger, from_blocks: &EnergyLedger) -> Loop {
        let blocks = self.reuse;
        let failed = 1.0 - blocks;
        let molecules = failed * self.recovered;
        Loop {
            blocks,
            molecules,
            lost: failed - molecules,
            // Down through the stages and up again. Rejected blocks also go through the oven, and as many are made anew.
            energy: 2.0 * from_blocks.motion
                + failed * (BACK_TO_GAS + from_feedstock.bonding + from_feedstock.purification),
            virgin_energy: from_feedstock.total(),
        }
    }
}

/// Energy to turn a kilogram of carbon back into acetylene, J. Chemistry alone takes 9.5 million. Industrial arcs, which
/// also heat a lot of hydrogen, take 39 to 56 million, and they start from coal, not from diamond.
pub const BACK_TO_GAS: f64 = 45e6;

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{factory::Factory, mill::Purifier};

    #[test]
    fn the_loop_closes_and_costs_a_few_percent() {
        let factory = Factory::demo();
        let ledger = Recycler::default().close(
            &EnergyLedger::from_feedstock(&factory, &Purifier::default()),
            &EnergyLedger::from_blocks(&factory),
        );
        // What the narrator and the list of gaps say: two kilograms in a thousand have to be replaced.
        assert!(
            (ledger.lost - 0.002).abs() < 1e-9
                && (ledger.blocks + ledger.molecules + ledger.lost - 1.0).abs() < 1e-12
        );
        assert!(ledger.energy < 0.06 * ledger.virgin_energy, "{ledger:?}");
    }
}
