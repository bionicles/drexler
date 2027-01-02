//! How to get from today's laboratories to a first factory.
//!
//! The factory can be built from both ends. Its large stages are ordinary robots, and can be built, sold and improved now,
//! on blocks that are made in other ways. Its small end has to begin with one tool in one laboratory. The two meet at
//! blocks of half a micron.

use serde::Serialize;

use crate::{
    Factory,
    material::{Element, MaterialId},
    mill::{ATOMS_PER_MONOMER, BLOCK_PAIRS, DAY, GERMANIUM},
    units::DALTON,
};

/// Stages without arms behind the stockroom.
const WORKS: u32 = 3;

/// Who can build machines of a certain size today.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Maker {
    /// Industrial robots and machine shops.
    Workshop,
    /// Watchmakers and makers of small robots. Pick-and-place machines set down parts of 0.2 mm.
    Watchmaker,
    /// Foundries that etch moving parts in silicon. They move, but cannot yet put parts together.
    Foundry,
    /// Beams of electrons and ions can carve single parts of this size, one by one.
    Beam,
    /// Nobody: only machines that build with atoms.
    Nobody,
}

impl Maker {
    /// Who can build a chamber `size` metres long. The arms in it are a quarter as long, and their joints a tenth of that.
    pub fn of(size: f64) -> Self {
        match size {
            0.05.. => Self::Workshop,
            5e-3.. => Self::Watchmaker,
            3e-5.. => Self::Foundry,
            5e-7.. => Self::Beam,
            _ => Self::Nobody,
        }
    }

    /// In words, with what is missing.
    pub const fn describe(self) -> (&'static str, &'static str) {
        match self {
            Self::Workshop => (
                "Any builder of robots",
                "Nothing. Seating parts to a micron at this pace is hard, and worth money by itself.",
            ),
            Self::Watchmaker => (
                "Makers of small robots and of machines that place electronic parts",
                "Hands that pick up and let go without glue or suction, in vacuum.",
            ),
            Self::Foundry => (
                "Foundries for microscopic machines in silicon",
                "Arms with several joints, and parts that do not stick or wear. Nobody has put 27 parts together at this size.",
            ),
            Self::Beam => (
                "Single pieces, carved with beams of ions",
                "Everything that moves and lasts. From here down, it is cheaper to have parts made by the mills.",
            ),
            Self::Nobody => ("Nobody", "Tools that build with atoms."),
        }
    }
}

/// One size of machine in the factory.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Size {
    /// What it is.
    pub name: &'static str,
    /// Length of its chambers, m.
    pub chamber: f64,
    /// Length of the parts that it puts together, m.
    pub part: f64,
    /// Who could build it today.
    pub maker: Maker,
}

/// All sizes of machine, from the largest down.
pub fn sizes(factory: &Factory) -> Vec<Size> {
    let ratio = f64::from(factory.ratio);
    let size = |name, chamber: f64, part: f64| Size { name, chamber, part, maker: Maker::of(chamber) };
    let arms =
        factory.all_stages().map(|stage| size("Chamber with arms", stage.chamber[0], stage.product / ratio));
    let last = factory.stage(factory.stages - 1);
    let works = (1..=WORKS).map(|n| {
        let shrink = ratio.powi(n as i32);
        size("Chamber with presses", last.chamber[0] / shrink, last.product / shrink / ratio)
    });
    let mill = [size("Mill", 50e-9, 0.15e-9)];
    arms.chain(works).chain(mill).collect()
}

/// Atoms in the first arm that could copy itself. An atom-by-atom drawing of Drexler's arm by the community has 6.4 million,
/// without what feeds and steers it.
pub const FIRST_ARM: f64 = 1e7;

/// A step on the way up from one tool.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Rung {
    /// What is there to work with.
    pub name: &'static str,
    /// How many tools work side by side.
    pub tools: f64,
    /// Atoms that each of them puts in place per second.
    pub pace: f64,
    /// What they make first.
    pub makes: &'static str,
    /// Atoms in it.
    pub atoms: f64,
    /// Pieces that are checked one by one before they go in.
    pub pieces: f64,
    /// What has to be shown before the next step gets any money.
    pub gate: &'static str,
}

impl Rung {
    /// Seconds to make it, if nothing goes wrong. A piece is hardly wider than a tool: so only one at a time gets at it.
    pub fn time(&self) -> f64 {
        self.atoms / (self.tools.min(self.pieces) * self.pace)
    }

    /// How often an atom may be put in the wrong place, if half of the pieces are to be right.
    pub fn error(&self) -> f64 {
        crate::mill::error_budget(self.atoms / self.pieces, 0.5)
    }
}

/// The way up. The paces are what we would ask for, not what anyone has reached.
pub const RUNGS: &[Rung] = &[
    Rung {
        name: "One tool, moved by a person",
        tools: 1.0,
        pace: 2.0 / 600.0,
        makes: "A small block, three layers high",
        atoms: 100.0,
        pieces: 1.0,
        gate: "Demonstrate placement in two labs with 72 successes in 100 each. Half yield over 50 independent pairs needs 98.63% per pair rounded up. One way to show that before funding a block build is a fixed test of 218 fresh placements with no failures. That gives a one-sided 95% lower bound.",
    },
    Rung {
        name: "One tool, moved by a program, with tools that are filled again",
        tools: 1.0,
        pace: 1.0,
        makes: "A bearing that turns",
        atoms: 1e4,
        pieces: 2.0,
        gate: "One tool used 100 times. A bearing that turns 1,000 times.",
    },
    Rung {
        name: "Ten thousand tools on one chip",
        tools: 1e4,
        pace: 1.0,
        makes: "The parts of a first arm",
        atoms: FIRST_ARM,
        pieces: 1000.0,
        gate: "A thousand pieces of 10,000 atoms each, every one of them checked, fit together and move.",
    },
    Rung {
        name: "One arm with a belt of tools",
        tools: 1.0,
        pace: 1e3,
        makes: "Another arm like itself",
        atoms: FIRST_ARM,
        pieces: 100.0,
        gate: "It makes a second arm before it breaks, and that one works.",
    },
    Rung {
        name: "An arm that was made by an arm",
        tools: 1.0,
        pace: 1e3,
        makes: "A third one",
        atoms: FIRST_ARM,
        pieces: 100.0,
        gate: "The third works as well as the first, and nothing in it comes from a laboratory: all of its atoms came in as gas, those of its tools as well. From here on, numbers double.",
    },
];

/// How long it takes one arm to become all the machines that a factory needs, if each makes others like itself, and those
/// make more.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Growth {
    /// Seconds for an arm to put as many atoms in place as it has.
    pub copy: f64,
    /// Mass of the machines that build with atoms in the whole factory, kg.
    pub mass: f64,
    /// How often their number has to double.
    pub doublings: f64,
    /// Seconds until then.
    pub time: f64,
}

/// See [`Growth`]. The factory makes `per_day` kilograms a day, and of each copy's time, only a tenth is spent on placing atoms.
pub fn growth(per_day: f64) -> Growth {
    const DAY: f64 = 86_400.0;
    const BUSY: f64 = 0.1;
    let arm = RUNGS[RUNGS.len() - 1];
    let copy = arm.time();
    let mass = per_day * copy / (DAY * BUSY);
    let doublings = (mass / (FIRST_ARM * Element::C.weight() * DALTON)).log2();
    Growth { copy, mass, doublings, time: doublings * copy / BUSY }
}

/// Atoms in a block from a mill.
pub const BLOCK_ATOMS: f64 = BLOCK_PAIRS * ATOMS_PER_MONOMER;

/// Mass of the factory without what is in stock, kg: floors, walls and arms take up a tenth of every chamber, and are made of
/// the same hollow blocks as the frame of the car.
pub fn mass(factory: &Factory) -> f64 {
    const TAKEN_UP: f64 = 0.1;
    let [length, height, width] = factory.chamber;
    let volume = length * height * width * factory.series();
    let frame = MaterialId::Frame.get();
    TAKEN_UP * volume * frame.lattice(frame.fill).density()
}

/// What the factory itself adds to the price of each product, dollars: it is made of the same stuff, by machines like itself,
/// so that it costs about as much for each kilogram as what it makes. It lasts for so many `products`.
pub fn share_of_factory(factory: &Factory, per_kilogram: f64, products: f64) -> f64 {
    mass(factory) * per_kilogram / products
}

/// Germanium in the printing heads for one day’s output at the chosen rate, kg.
/// A queue lengthens the dwell at the lock. The travel time stays the same.
pub fn germanium(carbon_per_day: f64, queue: f64) -> f64 {
    let pairs = crate::supply::molecules(carbon_per_day, DAY);
    GERMANIUM * (crate::exhaust::inventory(pairs) + pairs * crate::supply::FILL * (queue - 1.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_of_the_stages_can_be_built_today() {
        let sizes = sizes(&Factory::demo());
        assert_eq!(sizes.len(), 14 + 3 + 1);
        assert!(sizes.windows(2).all(|pair| pair[1].chamber < pair[0].chamber), "{sizes:?}");
        let count = |maker: Maker| sizes.iter().filter(|size| size.maker == maker).count();
        println!("{:?}", sizes.iter().map(|size| (size.chamber, size.part, size.maker)).collect::<Vec<_>>());
        assert_eq!([Maker::Workshop, Maker::Watchmaker, Maker::Foundry].map(count), [5, 2, 5]);
    }

    /// Whoever climbs must be able to stay up: each step makes its thing in less than a day of work.
    #[test]
    fn no_rung_takes_forever() {
        for rung in RUNGS {
            println!("{}: {:.1} h, one mistake in {:.0}", rung.name, rung.time() / 3600.0, 1.0 / rung.error());
            assert!(rung.time() < 86_400.0, "{}: {} s", rung.name, rung.time());
        }
    }

    #[test]
    fn one_arm_becomes_a_factory_within_months() {
        let growth = growth(crate::plan::CAR);
        println!("{growth:?}");
        assert!((growth.mass * 0.1 * crate::mill::DAY / growth.copy - crate::plan::CAR).abs() < 1e-9);
        let block = RUNGS[0];
        let pairs = block.atoms / ATOMS_PER_MONOMER;
        let required = 1.0 - crate::mill::error_budget(pairs, 0.5);
        assert!((required.powf(pairs) - 0.5).abs() < 1e-12);
        assert!(0.80_f64.powf(pairs) < 0.001);
        let rounded = (required * 1e4).ceil() / 1e4;
        let attempts = (0.05_f64.ln() / rounded.ln()).ceil();
        assert!(block.gate.contains(&format!("{:.2}%", rounded * 100.0)));
        assert!(block.gate.contains(&format!("{attempts} fresh")));
        assert!(rounded.powf(attempts) <= 0.05 && rounded.powf(attempts - 1.0) > 0.05);
        assert!((30.0..120.0).contains(&(growth.time / 86_400.0)));
    }

    #[test]
    fn the_factory_is_cheap_once_it_exists() {
        let factory = Factory::demo();
        let kg = crate::body::CAR * crate::carbon::DIAMOND_C;
        let metal = germanium(kg, 1.);
        // A second dose needs exactly one further batch waiting.
        let extra_heads = (germanium(kg, 2.) - metal) / GERMANIUM;
        assert!((extra_heads * crate::supply::CARBON * DAY / crate::supply::FILL / kg - 1.).abs() < 1e-12);
        let (mass, germanium) = (mass(&factory), metal);
        println!("{mass} kg, {germanium} kg of germanium, ${}", share_of_factory(&factory, 3.0, 1826.0));
        assert!((1e3..1e4).contains(&mass));
        assert!(share_of_factory(&factory, 3.0, 1826.0) < 20.0);
    }
}
