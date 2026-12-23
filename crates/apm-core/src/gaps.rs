//! The gap ledger: what is shown, how sure we are, and what would close the distance.
//!
//! This is the single source for both `docs/GAPS.md` and the in-app "What's real?" panel.

use serde::Serialize;

/// How well supported something is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Evidence {
    /// Done in a laboratory or in industry.
    Demonstrated,
    /// Follows from established physics; a test in this repository reproduces it.
    Calculated,
    /// Simulated here with a published model that has known limits.
    Simulated,
    /// Our design choice. Plausible, but nobody has built it.
    Assumed,
    /// Unknown. Needs research before anyone could build it.
    Open,
}

/// One entry of the ledger.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Gap {
    /// Short name.
    pub title: &'static str,
    /// Which part of the story it belongs to.
    pub chapter: &'static str,
    /// How well supported it is.
    pub evidence: Evidence,
    /// What you see here.
    pub shown: &'static str,
    /// What is missing between this and a working machine.
    pub missing: &'static str,
    /// What would settle it.
    pub closes_with: &'static str,
}

/// The ledger, in story order.
pub const GAPS: &[Gap] = &[
    Gap {
        title: "Smaller machines run faster",
        chapter: "Factory",
        evidence: Evidence::Calculated,
        shown: "Every stage moves parts at the same 1.1 m/s, so each cycles three times as fast as the one it feeds.",
        missing: "Nothing in principle: this is geometry plus constant speed.",
        closes_with: "Already checked: tests in our code reproduce these numbers.",
    },
    Gap {
        title: "Fourteen nested stages",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: "Chambers shrink by ⅓ each time, down to machines a few microns across.",
        missing: "The book does not fix a ratio (it uses ½ and ⅓ as examples), and nobody has built micron-scale robot arms that do this.",
        closes_with: "Building and testing one middle stage: a millimetre chamber fed by tenth-millimetre parts.",
    },
    Gap {
        title: "Chambers with nothing to do",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: "Every chamber that the tour passes is at work, because we chose the moment. Free play skips ahead when the chamber in view has nothing to do.",
        missing: "A car is mostly hollow. If each small chamber only makes what belongs in its own place, most have nothing to do most of the time. Only 29 % of the time are all fourteen on our way in at work. The schedule has room for a solid block, so the factory is no slower for it. But a real one would share out the work better, and need fewer chambers.",
        closes_with: "A planner that gives idle chambers work from elsewhere, and the transport for it.",
    },
    Gap {
        title: "Arm motion",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: "Four arms on rails share the work without touching each other, for the car and for every block it is made of. Tests check 2,400 moments of each cycle.",
        missing: "Paths are drawn, not driven: vibration, motors and control are not simulated. In a few block-building chambers a forearm grazes a shelf by up to 1 % of the chamber's length. The paths were tuned for the car; with the other products, parts and arms can still touch. From the third stage inwards, each block follows the car's surface as a flat cut, not a curved one.",
        closes_with: "Tuning the paths for every product, then a dynamics model of one chamber with flexible links.",
    },
    Gap {
        title: "Joining all parts at once",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: "Our own second design, in the workshop: no arms, but presses that close 27 parts up while they move. At the same part speed it finishes a car every 3.8 seconds instead of 30. Tests check that nothing collides and that parts change hands without stopping.",
        missing: "Tongues carry the parts out of the hatches, presses close them up, and pushers bring the product out. But the presses hold bars by their rear ends only, with a grip that must let go on command: not designed. One bad joint stops the line. It can only make things that close up from the sides, and the mills would have to run, and be cooled, eight times as hard.",
        closes_with: "A model of one press with real stiffness and grip, then a way to swap out a bad part without stopping.",
    },
    Gap {
        title: "What the car is made of",
        chapter: "Car",
        evidence: Evidence::Assumed,
        shown: "A car whose shape is computed, cut into blocks, and weighed from each material's density and fill.",
        missing: "It is not crash-tested, and the energy-cell and motor blocks are stand-ins without a designed interior.",
        closes_with: "Structural analysis of the block lattice; real designs for each functional block.",
    },
    Gap {
        title: "Blocks that snap together",
        chapter: "Microblocks",
        evidence: Evidence::Simulated,
        shown: "Two diamond nanoblocks, released half a nanometre apart, pull each other in. It worked in 8 of 8 simulated runs, and no chemical bond changed.",
        missing: "Our model overestimates the pull, by up to three times, and its blocks are six-sided, not cubes. Real faces must be clean, flat and aligned: one stray particle spoils a joint.",
        closes_with: "Adhesion measurements between atomically flat, passivated micron-scale faces.",
    },
    Gap {
        title: "Works that make the blocks",
        chapter: "Microblocks",
        evidence: Evidence::Assumed,
        shown: "Behind the stockroom, three more stages without arms: tongues bring pieces out, presses close them up, pushers send them on. The last chambers are 150 nanometres long.",
        missing: "The book says that microblocks come from elsewhere, not how. These machines have fixed motions, checked for collisions in a test. Friction, stiffness and wear are not simulated. At this size, clean surfaces cling, so walls and pushers only nanometres thick may bend or stick.",
        closes_with: "Molecular dynamics of one press with real walls, and a way to let go of what it holds.",
    },
    Gap {
        title: "Taking blocks apart again",
        chapter: "Recycling",
        evidence: Evidence::Open,
        shown: "Recycling runs the assembly schedule in reverse, block by block. A shuttle pulls each product in, and arms take the parts to the hatches.",
        missing: "The energy is no problem: we estimate a few hundred joules a kilogram, against thirty million for making the blocks. The force is. Pulled straight, clean faces hold with about 600 megapascals, like good steel, so nobody takes such a car apart by hand. Opening a joint from one edge, as we draw it, helps less than we hoped: in our molecular simulation it still takes about half the force, at any size, and that is ten times or so more than our arms could bear. So joints have to release on command. We have not designed that release, nor the shuttle's grip.",
        closes_with: "A switchable joint: for example, mechanical latches inside the block faces.",
    },
    Gap {
        title: "Turning damaged blocks into gas",
        chapter: "Recycling",
        evidence: Evidence::Simulated,
        shown: "Damaged blocks go into hot hydrogen behind a wall a millimetre thick. In our simulation, a crumb of 186 carbon atoms turned to gas in 240 trillionths of a second. 46 % of its carbon ended up as acetylene. It worked in 4 of 4 runs.",
        missing: "To see it happen at all, we made it hotter and far denser than a real oven: 4,000 kelvin at about 5,000 bar. Industrial arcs make acetylene from coal at 1,800 to 3,300 kelvin and 1 bar, in a millisecond or two. More than half the carbon turns into other molecules, which have to go round again. Blocks that contain other elements are not simulated. How the gas is cooled fast enough to keep its acetylene is not designed, and nor is the way through the wall.",
        closes_with: "A model of the oven with real pressure and cooling, checked against arc reactors in industry.",
    },
    Gap {
        title: "Reuse without wear",
        chapter: "Recycling",
        evidence: Evidence::Assumed,
        shown: "98 % of blocks pass inspection and are used again.",
        missing: "The number is a guess. Radiation, impact and oxidation damage are not modelled.",
        closes_with: "Ageing data for sealed, atomically precise parts.",
    },
    Gap {
        title: "Purifying the feedstock",
        chapter: "Molecules",
        evidence: Evidence::Calculated,
        shown: "Impurities fall by a constant factor at every sorting stage.",
        missing: "The rotors that do the sorting are drawn, not designed. Their selectivity (1 in 1,000) is assumed. Each one you see stands for about forty, and we show far more impurities than would get through.",
        closes_with: "Computed binding energies for real pocket designs. Zeolite and membrane separations are today's analogue.",
    },
    Gap {
        title: "Acetylene in narrow channels",
        chapter: "Molecules",
        evidence: Evidence::Open,
        shown: "Acetylene flows over the drums as a gas, as dense as at about 3 bar, and comes in mixed with others at about 6.",
        missing: "The duct carries enough for the drums you see. For all the drums that they stand for, it would need about eighty times as much. And pure acetylene can explode above about 2 bar. Very narrow channels are known to put out such explosions, but nobody has tried channels this small, or walls like these.",
        closes_with: "Safety tests of acetylene in nanometre channels, or a carrier gas that dilutes it.",
    },
    Gap {
        title: "Molecular machine parts",
        chapter: "Molecules",
        evidence: Evidence::Assumed,
        shown: "Wheels and belts carved from a true diamond lattice, with hydrogen on every surface.",
        missing: "The carved shapes are not energy-minimised, and curved surfaces would relax or rearrange.",
        closes_with: "Relaxing each part with a quantum-derived force field.",
    },
    Gap {
        title: "Adding atoms with a tool",
        chapter: "Bonding",
        evidence: Evidence::Simulated,
        shown: "One tool pulls a hydrogen off diamond, and another leaves two carbon atoms in its place. Each step worked in 24 of 24 simulated runs at room temperature.",
        missing: "The force field approximates quantum mechanics. The tools are aligned perfectly and move at 50 m/s, far faster than real ones, and one carbon atom stands in for germanium. With 24 runs, a failure rate of up to about 12 % could go unseen.",
        closes_with: "Quantum-chemistry checks of each step, then experiments on diamond.",
    },
    Gap {
        title: "Growing a whole block",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: "On a belt, drums add 54 layers of atoms to each block, one after another. Every drum sets down 90 pairs of atoms on a block, but a full layer takes about 7,500. So each drum you see stands for about eighty.",
        missing: "Only a single step of each kind is simulated, not a layer, and not how a layer begins, ends or meets an edge. How tools give up their hydrogen, how acetylene loses its own and gets onto a tool, and how the belt is fastened to the block are drawn, not designed.",
        closes_with: "A complete reaction sequence for one layer of diamond, simulated step by step, and then tried with a scanning probe.",
    },
    Gap {
        title: "Carbon placed by a tool, in a laboratory",
        chapter: "Bonding",
        evidence: Evidence::Demonstrated,
        shown: "The second tool copies a real idea. In 2026 a laboratory reported moving pairs of carbon atoms, one pair at a time, with a molecular tool that holds them by a germanium atom. Each step worked 84 to 97 % of the time (Cowie et al., arXiv:2605.27250).",
        missing: "That was on silicon, not diamond, at 4 kelvin, with structures of up to eight carbon atoms. It is a preprint from one company, not yet confirmed by others.",
        closes_with: "The same on diamond, at room temperature, with many tools at once.",
    },
    Gap {
        title: "Doing it ten million times a second",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: "The book's rate, used in all throughput figures.",
        missing: "Nothing in a laboratory comes near this rate. Today's scanning probes work one tip at a time.",
        closes_with: "Stiff, parallel molecular mechanisms in place of single scanning-probe tips.",
    },
    Gap {
        title: "The first step on the way there",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: "A mature factory, as the book imagines it, with nothing about how to get there.",
        missing: "The most detailed plan for a first nanofactory that we know of aims far lower: about 100 milligrams a day, for 325 kilowatts, from blocks of up to 1,000 atoms (Merkle, arXiv:2612.32718, December 2026). It is itself a design on paper.",
        closes_with: "Building that first one. It is meant to make better ones.",
    },
    Gap {
        title: "Almost never making a mistake",
        chapter: "Bonding",
        evidence: Evidence::Calculated,
        shown: "Stiff tools and one-way reactions keep the error rate low enough to build billions of atoms.",
        missing: "Calculated for thermal misplacement only. Side reactions and radiation damage add to it.",
        closes_with: "Measured error rates over long sequences, plus testing and rejecting bad blocks.",
    },
    Gap {
        title: "Energy per kilogram",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: "About 30 MJ per kilogram, nearly all of it for bonding atoms.",
        missing: "The book calls energy use the hardest parameter to estimate. Real reaction paths could cost several times more.",
        closes_with: "A complete, step-by-step reaction sequence with computed energies.",
    },
    Gap {
        title: "Getting rid of the heat",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: "Bonding gives off 30 MJ per kilogram. Tests check the sums against a small simulation of heat flow: the hottest place in a packed mill is about 23 degrees warmer than the water, and water behind the factory leaves about 9 degrees warmer at one car a day.",
        missing: "This works because blocks are made ahead of time. At a car every 30 seconds, the mills would give off more than a gigawatt, and no water film could carry that away. The pipes to and from the film are not designed, and we assume that heat crosses the machines' joints as easily as it crosses glass.",
        closes_with: "Measured heat flow through stacks of nanometre-scale parts, then a cooled test plate.",
    },
    Gap {
        title: "Building the first one",
        chapter: "Beyond",
        evidence: Evidence::Open,
        shown: "A finished factory. A factory is itself one of the products you can choose.",
        missing: "The path from today's chemistry, biomolecules and scanning probes to the first mill.",
        closes_with: "The research programme itself, starting from small systems that can make slightly better ones.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gap_says_how_to_close_it() {
        for gap in GAPS {
            assert!(!gap.missing.is_empty() && !gap.closes_with.is_empty(), "{}", gap.title);
        }
    }
}
