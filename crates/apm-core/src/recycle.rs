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
            // Down through the stages and up again; rejected blocks also pay the molecular toll.
            energy: 2.0 * from_blocks.motion + molecules * (from_feedstock.bonding + from_feedstock.purification),
            virgin_energy: from_feedstock.total(),
        }
    }
}

/// Force to open a joint between two stiff blocks from one edge, as a share of what it takes to pull them straight apart.
/// From our molecular dynamics (`peel`): the block turns about its far edge, so it is a lever, and does not get easier
/// for larger blocks.
pub const FROM_AN_EDGE: f64 = 0.46;

/// How many times too weak a solid diamond arm is to open a joint from one edge by brute force. Lengths are in units of
/// the chamber, and it is the same at every size, because both forces grow with the area.
///
/// * `face`: length and width of the joint.
/// * `reach`: horizontal distance from the shoulder to the part.
/// * `radius`: of the arm at the shoulder, where it bends most.
/// * `hold`: how hard the faces hold each other, Pa.
/// * `strength`: of the arm, Pa.
pub fn arm_falls_short(face: [f64; 2], reach: f64, radius: f64, hold: f64, strength: f64) -> f64 {
    let needed = FROM_AN_EDGE * hold * face[0] * face[1];
    let bearable = 0.25 * std::f64::consts::PI * radius.powi(3) * strength / reach;
    needed / bearable
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The narrator says that it is far too much for the arms.
    #[test]
    fn no_arm_can_pull_a_joint_open() {
        let diamond = 20e9;
        // The joint of a part of the car, held as this crate estimates and as in our molecular dynamics.
        for (hold, least) in [(crate::mill::adhesion_strength(0.3e-9), 5.0), (1.66e9, 14.0)] {
            let short = arm_falls_short([0.20, 0.09], 0.15, 0.0185, hold, diamond);
            assert!((least..30.0).contains(&short), "{short} times too weak at {hold:e} Pa");
        }
    }
    use crate::{factory::Factory, mill::Purifier};

    #[test]
    fn the_loop_closes_and_costs_a_few_percent() {
        let factory = Factory::demo();
        let ledger = Recycler::default().close(
            &EnergyLedger::from_feedstock(&factory, &Purifier::default()),
            &EnergyLedger::from_blocks(&factory),
        );
        assert!(ledger.lost.abs() < 1e-12);
        assert!(ledger.energy < 0.03 * ledger.virgin_energy, "{ledger:?}");
    }
}
