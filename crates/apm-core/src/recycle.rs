//! Closing the loop: assembly run backwards, then the few bad blocks taken back to molecules.

use serde::Serialize;

use crate::energy::EnergyLedger;

/// What happens to a retired product, by mass.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Recycler {
    /// Share of blocks that pass inspection and go straight back to the stockpile.
    pub reuse: f64,
}

impl Default for Recycler {
    /// An assumption, not a measurement: blocks are sealed and unworn, so nearly all pass.
    fn default() -> Self {
        Self { reuse: 0.98 }
    }
}

/// Mass and energy for one trip round the loop, per kilogram of retired product.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Loop {
    /// Blocks returned to the stockpile, kg.
    pub blocks: f64,
    /// Material broken down to feedstock molecules and rebuilt, kg.
    pub molecules: f64,
    /// Material lost from the loop, kg. Zero by construction: every atom is accounted for.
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
        let molecules = 1.0 - blocks;
        Loop {
            blocks,
            molecules,
            lost: 1.0 - blocks - molecules,
            // Down through the stages and up again. Rejected blocks also go through the oven, and pay the molecular toll.
            energy: 2.0 * from_blocks.motion
                + molecules * (BACK_TO_GAS + from_feedstock.bonding + from_feedstock.purification),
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
        assert!(ledger.lost.abs() < 1e-12);
        assert!(ledger.energy < 0.06 * ledger.virgin_energy, "{ledger:?}");
    }
}
