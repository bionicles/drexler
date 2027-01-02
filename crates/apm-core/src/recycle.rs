//! Unscrew and test each assembly. Crush failed bodies and parts for the oven.

use serde::Serialize;

use crate::{
    carbon::{Balance, DIAMOND_C, Feed},
    energy::EnergyLedger,
};

/// What happens to a retired product, by mass.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Recycler {
    /// Share of whole bodies passing inspection.
    pub bodies: f64,
    /// Share of detachable parts passing inspection.
    pub parts: f64,
    /// Assumed share of oven CO₂ captured before synthesis and sorting.
    pub recovered: f64,
}

impl Default for Recycler {
    /// Trial rates, pending checks on returned assemblies.
    fn default() -> Self {
        Self { bodies: 0.95, parts: 0.98, recovered: 0.9 }
    }
}

/// Mass and energy for one trip round the loop, per kilogram of retired product.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Loop {
    /// Assemblies returned to the stockpile, kg.
    pub blocks: f64,
    /// Burn and replace the failed share, kg.
    pub gases: Balance,
    /// Carbon recovered as feedstock, kg.
    pub molecules: f64,
    /// Carbon lost from the loop, kg. Replace it with captured CO₂.
    pub lost: f64,
    /// Energy for the round trip, J.
    pub energy: f64,
    /// Energy to make the same kilogram from raw feedstock instead, J.
    pub virgin_energy: f64,
}

impl Recycler {
    /// Mass share reusable on another car of the same design.
    pub fn reuse(&self) -> f64 {
        self.parts + (self.bodies - self.parts) * crate::body::SHELL / crate::body::CAR
    }

    /// Balances one kilogram.
    pub fn close(&self, from_feedstock: &EnergyLedger, from_blocks: &EnergyLedger) -> Loop {
        self.product(&from_feedstock.for_batch(Balance::diamond(1.0, Feed::Bought)), from_blocks, DIAMOND_C)
    }

    /// Carry the carbon fraction through synthesis. Count the other elements separately.
    pub fn product(&self, from_feedstock: &EnergyLedger, from_blocks: &EnergyLedger, carbon: f64) -> Loop {
        let blocks = self.reuse();
        let failed = 1.0 - blocks;
        let gases = Balance::new([failed * carbon, failed * (1.0 - carbon)], Feed::Oven(self.recovered));
        let molecules = gases.recovered;
        Loop {
            blocks,
            gases,
            molecules,
            lost: failed * carbon - molecules,
            // Upper estimate for handling. Charge two complete sets of moves including the reused assemblies.
            energy: 2.0 * from_blocks.motion
                + gases.electricity()
                + failed * (from_feedstock.bonding + from_feedstock.purification),
            virgin_energy: from_feedstock.total(),
        }
    }
}

/// How hot the oven is, K. It is full of oxygen, in which diamond burns.
pub const OVEN: f64 = 973.15;

/// Recession of one of two exposed faces, m/s. Gaebel et al. (2011) measured height loss of 10.6 nanometres an hour at 600 °C, on crystals of 50 nanometres (arXiv:1104.5075).
/// Johnson et al. (1990) give 213 kJ/mol between 600 and 750 °C in air, https://doi.org/10.1557/JMR.1990.2320.
/// Transfer to oxygen is unmeasured.
pub fn burns(kelvin: f64) -> f64 {
    const MEASURED: [f64; 2] = [873.15, 10.6e-9 / 3600.0];
    0.5 * MEASURED[1]
        * (213e3 / (crate::units::K_B * crate::units::N_A) * (1.0 / MEASURED[0] - 1.0 / kelvin)).exp()
}

/// Steady heat balance of a lined box. All rates in W.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Furnace {
    /// Heat escaping through all six faces, including the window.
    pub wall: f64,
    /// Electricity to hold temperature when combustion falls short.
    pub heater: f64,
    /// Surplus to take off inside, in addition to wall loss.
    pub cooler: f64,
}

/// Inside depth, m. Allow half of this space for gas and trays.
pub const DEPTH: f64 = 0.10;

/// One square sight port, 5 cm across, through 5 cm of sapphire. Elsewhere a 2 mm sapphire
/// liner and 10 cm of microporous panels. Assumed fixed skin temperatures, no thermal bridges.
/// Kyocera Fig. 2, https://germany.kyocera.com/products/fc/product/pdf/s_c_sapphire.pdf
/// Promat (2024), https://media.promat.com/pd55949/original/143939729/microporous-products_brochure_en.pdf
pub fn furnace(kg_per_second: f64) -> Furnace {
    let [_, h, w] = crate::Factory::demo().chamber;
    let area = 2.0 * (h * w + DEPTH * (h + w));
    let window = 0.05_f64.powi(2);
    let delta = OVEN - crate::mill::MILLS_AT[1];
    let wall = delta * ((area - window) / (0.002 / 8.0 + 0.10 / 0.04) + window * 8.0 / 0.05);
    // Credit only the carbon, through CO to cold CO₂. ATcT diamond, https://atct.anl.gov, species 1156.
    let released = kg_per_second
        * DIAMOND_C
        * (crate::energy::CARBON_COMBUSTION + crate::carbon::DIAMOND / crate::carbon::MOL);
    Furnace { wall, heater: (wall - released).max(0.0), cooler: (released - wall).max(0.0) }
}

impl Recycler {
    /// Burn and replace capped diamond pieces of this total mass, kg.
    pub fn gases(&self, burned: f64) -> Balance {
        Balance::diamond(burned, Feed::Oven(self.recovered))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{factory::Factory, mill::Purifier};

    #[test]
    fn two_faces_reproduce_the_measured_height_loss() {
        assert!((2.0 * burns(873.15) * 3600.0 / 10.6e-9 - 1.0).abs() < 1e-10);
        assert!(burns(OVEN) > burns(873.15));
    }

    #[test]
    fn the_loop_closes_and_costs_a_few_percent() {
        let recycler = Recycler::default();
        let burned = crate::body::CAR * (1.0 - recycler.reuse());
        let gases = recycler.gases(burned);
        assert!(gases.recovered < gases.solid[0] * recycler.recovered);
        assert!(gases.water[1] > 0.0 && gases.oxygen[1] > gases.oxygen[0]);
        let idle = furnace(0.0);
        let active = furnace(burned / crate::mill::DAY);
        println!("oven {active:?} streams {:?}", recycler.gases(burned));
        assert!(idle.heater == idle.wall && active.cooler > 0.0 && active.heater == 0.0);
        let factory = Factory::demo();
        let ledger = Recycler::default().close(
            &EnergyLedger::from_feedstock(&factory, &Purifier::default()),
            &EnergyLedger::from_blocks(&factory),
        );
        assert!((ledger.molecules * crate::body::CAR - gases.recovered).abs() < 1e-10);
        assert!(((1.0 - ledger.blocks) * DIAMOND_C - ledger.molecules - ledger.lost).abs() < 1e-12);
        assert!(ledger.energy < 0.06 * ledger.virgin_energy, "{ledger:?}");
    }
}
