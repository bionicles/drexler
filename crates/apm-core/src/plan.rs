//! From a design to a build plan: blocks, atoms, seconds, joules.

use serde::Serialize;

use crate::{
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
    /// The factory used.
    pub factory: Factory,
    /// Its stages, outermost first.
    pub stages: Vec<Stage>,
    /// Largest solid fraction beside a feed pipe.
    pub max_fill: f64,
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
    /// Delivered acetylene, net hydrogen export (negative means import) and rejected acetylene, kg.
    pub streams: [f64; 3],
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
        let max_fill = 1.0 - crate::twin::works::piped();
        let materials: Vec<MaterialLine> = design
            .volumes
            .iter()
            .filter(|(_, volume, _)| *volume > 0.0)
            .map(|&(id, volume, fill)| {
                let material = id.get();
                let fill = fill.unwrap_or(material.fill).min(max_fill);
                let lattice = material.lattice(fill);
                MaterialLine {
                    material: id,
                    name: material.name,
                    mass: volume * lattice.density(),
                    blocks: volume / block_volume,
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
        let hydrogen = carbon * crate::carbon::HYDROGEN;
        let delivered = carbon + hydrogen;
        let purge = delivered * (mill::SORTER.balance(mill::STAGES)[0] - 1.0);
        let streams = [delivered, hydrogen - kg(Element::H), purge];
        // Price the carbon route only. Chemistry to make other materials is unknown.
        let mut energy = EnergyLedger::from_feedstock(&factory, &Purifier::default());
        let book_ratio = (energy.bonding + energy.purification) / crate::energy::BOOK;
        let fraction = if mass > 0.0 { carbon / mass } else { 0.0 };
        energy.bonding *= fraction;
        energy.purification *= fraction;
        let recycling = Recycler::default().product(&energy, &EnergyLedger::from_blocks(&factory), fraction);
        let placements = atoms / mill::ATOMS_PER_MONOMER;
        let period = factory.stage(0).period;
        Self {
            max_fill,
            stages: factory.all_stages().collect(),
            materials,
            feedstock,
            mass,
            atoms,
            blocks: design.volumes.iter().map(|(_, volume, _)| volume).sum::<f64>() / block_volume,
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

/// Mass of the car that the film shows, kg, to the nearest hundred. A test in `apm-geom` weighs it.
pub const CAR: f64 = 1300.0;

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
        let [feed, out, _] = plan.streams;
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
            let [gas, net, purge] = plan.streams;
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
