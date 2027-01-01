//! Closing the loop: assembly run backwards, then the few bad blocks burnt, and their carbon made into acetylene again.

use serde::Serialize;

use crate::{carbon::FROM_DIOXIDE, energy::EnergyLedger};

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
    /// Balances one kilogram.
    pub fn close(&self, from_feedstock: &EnergyLedger, from_blocks: &EnergyLedger) -> Loop {
        self.product(from_feedstock, from_blocks, 1.0)
    }

    /// Carry the carbon fraction through synthesis. Count the other elements separately.
    pub fn product(&self, from_feedstock: &EnergyLedger, from_blocks: &EnergyLedger, carbon: f64) -> Loop {
        let blocks = self.reuse;
        let failed = 1.0 - blocks;
        let molecules = failed * carbon * self.recovered;
        Loop {
            blocks,
            molecules,
            lost: failed * carbon - molecules,
            // Down through the stages and up again. Rejected blocks also go through the oven, and as many are made anew.
            energy: 2.0 * from_blocks.motion
                + failed * (carbon * BACK_TO_GAS + from_feedstock.bonding + from_feedstock.purification),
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
    // Complete oxidation through CO to cold CO₂. ATcT diamond, https://atct.anl.gov, species 1156.
    let released =
        kg_per_second * (crate::energy::CARBON_COMBUSTION + crate::carbon::DIAMOND / crate::carbon::MOL);
    Furnace { wall, heater: (wall - released).max(0.0), cooler: (released - wall).max(0.0) }
}

/// Gas masses for burning carbon, recovering CO₂ and adding enough pure CO₂ to replace losses.
/// 2 CO₂ + H₂O → C₂H₂ + 5/2 O₂. Hydrogen leaves separately after deposition.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Gases {
    /// Oxygen consumed, makeup CO₂, water consumed, oxygen evolved, hydrogen evolved, kg.
    pub masses: [f64; 5],
}
impl Recycler {
    /// All five streams per batch.
    pub fn gases(&self, burned: f64) -> Gases {
        use crate::carbon::{DIOXIDE, HYDROGEN, OXYGEN};
        Gases {
            masses: [OXYGEN, (1.0 - self.recovered) * DIOXIDE, HYDROGEN + OXYGEN / 4.0, 1.25 * OXYGEN, HYDROGEN]
                .map(|x| burned * x),
        }
    }
}

/// Energy to turn a kilogram of carbon back into acetylene, J. Burning it gives heat, and the rest is as for carbon from the air.
const BACK_TO_GAS: f64 = FROM_DIOXIDE;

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
        let burned = crate::plan::CAR * (1.0 - recycler.reuse);
        let [oxygen, makeup, water, out, h] = recycler.gases(burned).masses;
        assert!(((burned + oxygen) * recycler.recovered + makeup + water - burned - out - h).abs() < 1e-10);
        // Check each element separately using atomic weights.
        let (c, h_atom, o) = (crate::material::Element::C.weight(), crate::material::Element::H.weight(), 15.999);
        let co2 = (burned + oxygen) * recycler.recovered + makeup;
        let atoms = co2 / (c + 2.0 * o);
        assert!((atoms * c - burned).abs() < 1e-10);
        assert!((2.0 * water / (2.0 * h_atom + o) - h / h_atom).abs() < 1e-10);
        assert!((2.0 * atoms + water / (2.0 * h_atom + o) - out / o).abs() < 1e-10);
        let idle = furnace(0.0);
        let active = furnace(burned / crate::mill::DAY);
        println!("oven {active:?} streams {:?}", recycler.gases(burned));
        assert!(idle.heater == idle.wall && active.cooler > 0.0 && active.heater == 0.0);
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
