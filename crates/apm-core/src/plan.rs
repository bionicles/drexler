//! From a design to a build plan: blocks, atoms, seconds, joules.

use serde::Serialize;

use crate::{
    carbon::{Balance, Feed},
    energy::EnergyLedger,
    factory::{Factory, Stage},
    material::{Element, MaterialId},
    mill::{self, Purifier},
    recycle::{Loop, Recycler},
    units::YEAR,
};

/// What the planner needs to know about a product: how long it is, and how much of what is in it.
#[derive(Clone, Debug, Serialize)]
pub struct Design {
    /// Product name.
    pub name: String,
    /// Longest side, m.
    pub length: f64,
    /// Envelope volume of each kind of block, m³, with the fill to use (`None`: the default).
    pub volumes: Vec<(MaterialId, f64, Option<f64>)>,
}

/// One line of the bill of materials.
#[derive(Clone, Debug, Serialize)]
pub struct MaterialLine {
    /// Kind of block.
    pub material: MaterialId,
    /// Its name.
    pub name: &'static str,
    /// Mass, kg.
    pub mass: f64,
    /// Number of microblocks.
    pub blocks: f64,
    /// Fill used.
    pub fill: f64,
    /// Density of the filled block, kg/m³.
    pub density: f64,
    /// Its Young's modulus, Pa.
    pub modulus: f64,
    /// Its strength, Pa.
    pub strength: f64,
}

/// Mass of one element to supply.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct FeedLine {
    /// The element.
    pub element: Element,
    /// Mass, kg.
    pub mass: f64,
    /// Where it comes from.
    pub source: &'static str,
}

/// Everything derived from a design and a factory.
#[derive(Clone, Debug, Serialize)]
pub struct BuildPlan {
    /// Proposed boundary between permanent and replaceable assemblies.
    pub assembly: &'static str,
    /// The factory used.
    pub factory: Factory,
    /// Its stages, outermost first.
    pub stages: Vec<Stage>,
    /// Largest solid fraction beside a feed pipe.
    pub max_fill: f64,
    /// Occupied shelf slots including spaces in supported trays.
    pub trays: f64,
    /// Good new reference cars per day with the fitted wall.
    pub fresh_cars_per_day: f64,
    /// Bill of materials.
    pub materials: Vec<MaterialLine>,
    /// Feedstock by element.
    pub feedstock: Vec<FeedLine>,
    /// Product mass, kg.
    pub mass: f64,
    /// Atoms in the product.
    pub atoms: f64,
    /// Microblocks in the product.
    pub blocks: f64,
    /// Button to finished product, s.
    pub latency: f64,
    /// Time one tool tip working alone at 10⁷ placements a second would take, years.
    pub one_tip_years: f64,
    /// Tool tips needed to keep the mills level with the factory.
    pub tips_to_keep_pace: f64,
    /// Bought feed, returns, waste and product, kg.
    pub streams: Balance,
    /// Electricity compared with the book on the same carbon basis.
    pub book_ratio: f64,
    /// Energy per kilogram from raw feedstock.
    pub energy: EnergyLedger,
    /// Total energy from raw feedstock, J.
    pub energy_total: f64,
    /// Average heat load where molecules are bonded, if the mills keep pace with the factory, W (C45).
    pub mill_power: f64,
    /// The recycling loop, per kilogram.
    pub recycling: Loop,
}

impl BuildPlan {
    /// Plans a build.
    pub fn new(design: &Design, factory: Factory) -> Self {
        let block_volume = Self::block_volume(&factory);
        let max_fill = 1.0;
        let car = design.name.eq_ignore_ascii_case("car");

        let materials: Vec<MaterialLine> = design
            .volumes
            .iter()
            .filter(|(_, volume, _)| *volume > 0.0)
            .map(|&(id, volume, fill)| {
                let material = id.get();
                let fill = fill.unwrap_or(material.fill).min(max_fill);
                let lattice = material.lattice(fill);
                let fixed = if car && id == MaterialId::Frame { crate::body::EXTRA } else { 0. };
                MaterialLine {
                    material: id,
                    name: material.name,
                    mass: volume * lattice.density() + fixed,
                    blocks: (volume * fill + fixed / material.density) / block_volume,
                    fill,
                    density: lattice.density(),
                    modulus: lattice.modulus(),
                    strength: lattice.strength(),
                }
            })
            .collect();

        let mass: f64 = materials.iter().map(|line| line.mass).sum();
        let atoms: f64 = materials.iter().map(|line| line.mass * line.material.get().atoms_per_kg()).sum();
        let feedstock: Vec<_> = Element::ALL
            .iter()
            .map(|&element| FeedLine {
                element,
                source: element.feedstock(),
                mass: materials.iter().map(|line| line.mass * share_of(line.material, element)).sum(),
            })
            .filter(|line| line.mass > 0.0)
            .collect();

        let kg =
            |element| feedstock.iter().filter(|line| line.element == element).map(|line| line.mass).sum::<f64>();
        let carbon = kg(Element::C);
        let streams = Balance::new([carbon, kg(Element::H)], Feed::Bought);
        // Price the carbon route only. Chemistry to make other materials is unknown.
        let mut energy = EnergyLedger::from_feedstock(&factory, &Purifier::default());
        let book_ratio = (energy.bonding + energy.purification) / crate::energy::BOOK;
        let fraction = if mass > 0.0 { carbon / mass } else { 0.0 };
        energy = energy.for_batch(Balance::new([fraction, 1.0 - fraction], Feed::Bought));
        let mut recycler = Recycler::default();
        if !car {
            // No measured return inventory for other designs. Price whole-unit reuse only.
            recycler.parts = recycler.bodies;
        }
        let recycling = recycler.product(&energy, &EnergyLedger::from_blocks(&factory), fraction);
        let placements = atoms / mill::ATOMS_PER_MONOMER;
        let period = factory.stage(0).period;
        Self {
            assembly: match design.name.to_ascii_lowercase().as_str() {
                "car" => crate::strategy::latch::CHOICE.name(),
                "drone" => "Grow the ducts with the frame. Fit four removable rotor rings and a battery.",
                "rocket" => {
                    "The shared tank dome needs a continuous pressure shell. Test seals and thermal loads before sizing engine mounts."
                }
                "cabin" | "house" => "Grow the cabin shell. Fasten the glazing and solar roof separately.",
                "humanoid" => "Grow each rigid link separately. The joints must move and need replaceable drives.",
                "ai chip" | "chip" => {
                    "Package the tiles on a heat spreader. The car fasteners are too large for the wiring layers."
                }
                "factory" => {
                    "Use serviceable arm and wall assemblies. The smallest drives need a separate fastening design."
                }
                _ => "No joint layout specified.",
            },
            max_fill,
            fresh_cars_per_day: crate::twin::Line::demo().forecast(f64::INFINITY).cars,
            stages: factory.all_stages().collect(),
            trays: design.volumes.iter().map(|(_, v, _)| v).sum::<f64>() / block_volume,
            blocks: materials.iter().map(|line| line.blocks).sum(),
            materials,
            feedstock,
            mass,
            atoms,
            latency: factory.latency(),
            one_tip_years: placements / mill::ENCOUNTERS_PER_SECOND / YEAR,
            tips_to_keep_pace: placements / mill::ENCOUNTERS_PER_SECOND / period,
            energy_total: energy.total() * mass,
            mill_power: crate::heat::load(carbon, period),
            streams,
            book_ratio,
            energy,
            recycling,
            factory,
        }
    }

    /// Volume of one microblock, m³: blocks keep the proportions of the chamber.
    pub(crate) fn block_volume(factory: &Factory) -> f64 {
        let length = factory.microblock();
        length.powi(3) * BLOCK_PROPORTIONS[1] * BLOCK_PROPORTIONS[2]
    }
}

/// Rounded drawing mass for single-wall component benchmarks.
/// The production line uses the complete assembly in body::CAR.
pub const CAR: f64 = ((crate::body::CAR - crate::body::EXTRA) / 100.).round() * 100.;

/// Block sides relative to the longest (x, y, z): one cell of a car-shaped grid.
pub const BLOCK_PROPORTIONS: [f64; 3] = [1.0, 0.36, 0.44];

fn share_of(material: MaterialId, element: Element) -> f64 {
    material.get().composition.iter().filter(|(e, _)| *e == element).map(|(_, share)| share).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small_car() -> BuildPlan {
        let design = Design {
            name: "car".into(),
            length: 3.9,
            volumes: vec![
                (MaterialId::Frame, 0.6, None),
                (MaterialId::Battery, 0.05, None),
                (MaterialId::Window, 0.02, None),
            ],
        };
        BuildPlan::new(&design, Factory::demo())
    }

    #[test]
    fn feedstock_balances_product_mass() {
        let plan = small_car();
        let supplied: f64 = plan.feedstock.iter().map(|line| line.mass).sum();
        let Balance { delivered: feed, hydrogen: out, .. } = plan.streams;
        assert!((feed - out - plan.mass).abs() < 1e-9);
        assert!(
            (plan.mill_power * plan.stages[0].period - plan.energy_total + plan.mass * plan.energy.motion) > 0.0
        );
        assert!((supplied / plan.mass - 1.0).abs() < 1e-9);
    }

    #[test]
    fn polymer_needs_extra_hydrogen_and_frame_returns_it() {
        for id in [MaterialId::Tread, MaterialId::Frame] {
            let design = Design { name: String::new(), length: 1.0, volumes: vec![(id, 1.0, None)] };
            let plan = BuildPlan::new(&design, Factory::demo());
            let Balance { delivered: gas, hydrogen: net, purge, .. } = plan.streams;
            let c = gas / (1.0 + crate::carbon::HYDROGEN);
            assert!((c - plan.mass * share_of(id, Element::C)).abs() < 1e-10);
            assert!((gas - c - net - plan.mass * share_of(id, Element::H)).abs() < 1e-10);
            assert_eq!(net > 0.0, id == MaterialId::Frame);
            assert!(purge > 0.0);
        }
    }

    #[test]
    fn one_tip_would_outlast_the_universe_by_far() {
        assert!(small_car().one_tip_years > 1e3 * 13.8e9);
    }

    #[test]
    fn c39_microblock_is_half_a_micron_across() {
        let edge = BuildPlan::block_volume(&Factory::demo()).cbrt();
        assert!((0.4e-6..0.5e-6).contains(&edge), "{edge}");
    }
}
