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
        shown: "Hands move at the same speed at every stage: 3.6 metres a second on average, and about 6 at most. So each stage works three times as fast as the one it feeds.",
        missing: "Nothing in principle: this is geometry plus constant speed. But small arms get jerked harder, the smaller they are, and nobody has tried.",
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
        missing: "Paths are drawn, not driven: vibration, motors and control are not simulated. The garage-sized arms jerk parts of up to 50 kilograms with more than 30 times gravity, for hundredths of a second. That is about as long as such an arm takes to swing once, so it would ring, and the same is true at every size. No motor or grip that is strong enough for it exists at the small sizes. In a few block-building chambers a forearm grazes a shelf by up to 1 % of the chamber's length. With products other than the car, parts and arms can still touch. From the third stage inwards, each block follows the car's surface as a flat cut, not a curved one.",
        closes_with: "Slower, smoother paths and lighter parts, then a dynamics model of one chamber with flexible links, then a chamber on a bench.",
    },
    Gap {
        title: "Keeping the dust out",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: "The car leaves through a gate no bigger than itself, into a sleeve that seals the gate. The sleeve opens only when the gate has shut. The recycler takes cars in the same way.",
        missing: "The front of the sleeve is left out, so that you can see the car. Pumps and filters that clean it are not drawn. A used car brings its own dirt, and nothing here washes it. And machines that rub make dust of their own, inside, where no gate helps.",
        closes_with: "Counting particles in a closed chamber while arms work in it, and a wash for cars that come back.",
    },
    Gap {
        title: "Friction and wear",
        chapter: "Factory",
        evidence: Evidence::Open,
        shown: "Rails, joints and shafts slide without wearing out, for as long as you like.",
        missing: "A foot slides 43 metres for every car, at every stage: 78 kilometres in five years at a car a day. Flakes of graphite a few microns wide have done 100 kilometres without visible wear. Rubbing silicon parts of that size can fail after a tiny part of it. We know of no measurement of diamond on diamond at these speeds.",
        closes_with: "Running tests of clean, flat diamond faces, a few microns wide, over kilometres.",
    },
    Gap {
        title: "Machines that break",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: "Every chamber works, all the time. Each hatch is fed by one chamber alone.",
        missing: "Among trillions of chambers, some are always broken. One dead chamber leaves the same hole in every product. Background radiation alone may break up to 3 % of the smallest ones each year. A real factory needs spare chambers at every stage, and a way to swap them. We have drawn neither.",
        closes_with: "Ageing tests that say how often small parts fail, then a design with spares: about one chamber in nine.",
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
        shown: "A car whose shape is computed, cut into blocks, and weighed from each material's density and fill. All of it is carbon and hydrogen, because our mills can place nothing else.",
        missing: "It is not crash-tested. Motors, computers, lamps and energy cells of carbon alone are stand-ins: they have a place, a weight and a colour, but no designed interior. In the picture, their pieces are plain bricks of diamond, and they would really differ in which atoms are left out. The nearest thing in a laboratory is an energy store of twisted nanotube ropes, which held up to 2.1 megajoules a kilogram. The strength that we give for a block is what its struts bear under pressure before they buckle. The joints between blocks bear far less when they are pulled. Materials that expand differently when they warm up can also peel off each other. At 1,300 kilograms our car is no lighter than one made of steel, though the book's prices count on a light one.",
        closes_with: "Structural analysis of the block lattice, with its joints; real designs for each functional block; and a lighter car.",
    },
    Gap {
        title: "Blocks that snap together",
        chapter: "Microblocks",
        evidence: Evidence::Simulated,
        shown: "Two diamond nanoblocks, released half a nanometre apart, pull each other in. It worked in 8 of 8 simulated runs, and no chemical bond changed.",
        missing: "Our model overestimates the pull, by up to three times, and its blocks are six-sided, not cubes. Real faces must be clean, flat and aligned: one stray particle spoils a joint. And only small parts slide into place by themselves. Friction stops that at a few microns, so nearly all of our arms have to place their parts exactly.",
        closes_with: "Adhesion measurements between atomically flat, passivated micron-scale faces.",
    },
    Gap {
        title: "A car that holds together",
        chapter: "Microblocks",
        evidence: Evidence::Simulated,
        shown: "Blocks are latched, with bolts on rails that slide. We watch one such joint open, drawn to scale. In our simulation, one bolt bore 137 billionths of a newton before its neck broke. By calculation, a face full of them stops a crack a millimetre wide in a hard stop, with a fifth to spare. Six other ideas failed the same test, glue among them.",
        missing: "We pulled a single bolt, far faster than any real crash. A crack that runs from one bolt to the next may find it easier, and so may one that runs through the hollow inside of a block, beside the joint. The bolts are drawn in one joint only, but every joint needs them. Nobody has built one. And whether they stick, or slide by themselves, after years on the road, nobody knows yet.",
        closes_with: "Simulating a crack along a whole row of bolts. Then etching larger ones into silicon and tearing them.",
    },
    Gap {
        title: "Works that make the blocks",
        chapter: "Microblocks",
        evidence: Evidence::Assumed,
        shown: "Behind the stockroom, three more stages without arms: tongues bring pieces out, presses close them up, pushers send them on. The last chambers are 150 nanometres long.",
        missing: "The book says that microblocks come from elsewhere, not how. These machines have fixed motions, checked for collisions in a test. Their rods, tongues and walls are as thick as our sums ask: heat shakes them by less than an atom's width, and they come off again if they touch something. But nothing has been simulated atom by atom, nor have friction and wear. Nobody has designed the grips that let go.",
        closes_with: "Molecular dynamics of one press, with real walls and a real grip.",
    },
    Gap {
        title: "A stockroom that is big enough",
        chapter: "Microblocks",
        evidence: Evidence::Assumed,
        shown: "Behind every hatch runs a shelf 75 centimetres deep. Together, the shelves hold a whole car's worth of blocks, in the order in which the arms will need them. We ride along one of them, from the hatch to the works that make its blocks.",
        missing: "Only the two ends of the shelf are drawn block by block. What is in between looks alike, so it goes by in a blur. The order on the shelves is that of one kind of car. For any other product, the blocks have to be sorted anew, and we have no machine for that. The few blocks of other kinds that stand beside the row are for show.",
        closes_with: "A sorting yard for blocks, and a simulation of a day in which orders change.",
    },
    Gap {
        title: "Taking blocks apart again",
        chapter: "Recycling",
        evidence: Evidence::Open,
        shown: "Recycling runs the assembly schedule in reverse, block by block. A key pushes the rails in a joint aside by two nanometres, so that every bolt stands under a wide hole. Then an arm lifts the block. A shuttle pulls each product in, and arms take the parts to the hatches.",
        missing: "In our simulation, a bolt slides out with 3 billionths of a newton, a fortieth of what it holds. But a block is latched on up to five more faces. There, the holes have to be longer, and the block has to go up, to the left, and away from its last neighbour, a few nanometres each. A test checks that these ways are free, and that a key can reach all rails, but we show only the lower face. Nothing holds the rails in place yet while nobody pushes them. The shuttle's grip is not designed.",
        closes_with: "Simulating a whole block that is latched on all sides, and a catch for the rails.",
    },
    Gap {
        title: "Finding the damaged blocks",
        chapter: "Recycling",
        evidence: Evidence::Assumed,
        shown: "On its way back to the shelf, every block passes through a gate lined with needles, and a comb checks its two ends. If a needle jumps, a lamp lights up, and a tongue pushes the block over to the lane that leads to the oven.",
        missing: "We draw a few dozen needles. It takes more than 5,000, one for each row of atoms around the block. When a car is taken apart in thirty seconds, each has to feel almost three billion atoms a second. By our estimate a needle rings ten times as fast as that, so it can keep up, but nobody has built such a row. Needles feel the surface: damage inside a block stays hidden, and motors and computers need a test of their own. Which block fails here is our choice, one in fifty. So the queue in front of the oven hardly moves, and we let time pass up to fifty times faster on the way there.",
        closes_with: "A row of needles over diamond with known flaws, and a way to find flaws inside a block.",
    },
    Gap {
        title: "Turning damaged blocks into gas",
        chapter: "Recycling",
        evidence: Evidence::Simulated,
        shown: "Damaged blocks go into hot hydrogen behind a wall a millimetre thick. A block falls into the pieces that it was pressed together from. Each piece wears away, and we follow the last one atom by atom, down to a crumb of 186 carbon atoms. That crumb is a recorded simulation: it turned to gas in 240 trillionths of a second, and 46 % of its carbon ended up as acetylene. It worked in 4 of 4 runs.",
        missing: "To see the crumb go at all, we made it hotter and far denser than a real oven: 4,000 kelvin at about 5,000 bar. Industrial arcs make acetylene from coal at 1,800 to 3,300 kelvin and 1 bar, in a millisecond or two. That a block falls apart at its joints first is an assumption. How the last piece wears follows a simple rule: with each neighbour that holds it, an atom stays 14 times longer. In our tests with all forces, pieces of 614 atoms kept their shape at 3,500 kelvin, but at 4,200 they melted before they wore away. A piece loses exactly as much as it shrinks by, but only one in about forty of the molecules that leave it is drawn, one in six for the last of it, and no hydrogen in front of the crumb. More than half the carbon turns into other molecules, which have to go round again. Blocks that contain other elements are not simulated. How the gas is cooled fast enough to keep its acetylene is not designed, and nor is the way through the wall.",
        closes_with: "A model of the oven with real pressure and cooling, checked against arc reactors in industry.",
    },
    Gap {
        title: "Reuse without wear",
        chapter: "Recycling",
        evidence: Evidence::Assumed,
        shown: "98 % of blocks pass inspection and are used again.",
        missing: "The number is a guess. Background radiation alone would hit about 2 % of frame blocks in fifteen years, and more than 10 % of the heavy ones, such as motors. How many of those hits do harm is unknown. Impact and oxidation are not modelled either. Turning damaged blocks back into gas takes even more energy than bonding them did. In all, a trip round the loop costs about 5 % of the energy for a new car.",
        closes_with: "Ageing diamond surfaces with gamma rays: years of damage in days.",
    },
    Gap {
        title: "Purifying the feedstock",
        chapter: "Molecules",
        evidence: Evidence::Calculated,
        shown: "Impurities fall by a constant factor at every sorting stage.",
        missing: "The rotors that do the sorting are drawn, not designed. Their selectivity (1 in 1,000) is assumed. Each one you see stands for about forty, and we show far more impurities than would get through. Pockets can also stay empty, and gas can leak past a roller. Either would leave a flaw in the block, and we found no measured number for it.",
        closes_with: "Computed binding energies for real pocket designs. Zeolite and membrane separations are today's analogue.",
    },
    Gap {
        title: "Handling acetylene",
        chapter: "Molecules",
        evidence: Evidence::Assumed,
        shown: "Acetylene flows over the drums as a gas, as dense as at about 1.5 bar, and comes in mixed with others at about 3. Every section of a mill has gas of its own. By a simple sum, its duct can carry eighty thousand times what a car a day takes.",
        missing: "At the book's rate of ten million steps a second, the duct could only just carry enough. Pure acetylene can explode above about 2 bar, and mixtures at higher pressure. In channels a few nanometres high it should be safe, because the walls take up heat at once: crystals with pores that small hold it stably. The danger is in the pipes and valves outside.",
        closes_with: "Mixing it with another gas in the supply pipes, and a safety test of the whole line.",
    },
    Gap {
        title: "Molecular machine parts",
        chapter: "Molecules",
        evidence: Evidence::Assumed,
        shown: "Wheels and belts carved from a true diamond lattice, with hydrogen on every surface.",
        missing: "The carved shapes are not energy-minimised, and curved surfaces would relax or rearrange. Each tool hangs on a stem that bends as the tool swings, so that it stands upright on the block. A test checks that tools stay clear of their drum and of each other, but we draw the stem as a straight rod, and what bends it is not designed. Drums turn in bearings at both ends. You see only the rear ones: the front ones are cut away, like the wall they stand on.",
        closes_with: "Relaxing each part with a quantum-derived force field.",
    },
    Gap {
        title: "Adding atoms with a tool",
        chapter: "Bonding",
        evidence: Evidence::Simulated,
        shown: "In our first trials, on diamond's flat face, one tool pulled a hydrogen off, and another left two carbon atoms in its place. Each step worked in 24 of 24 simulated runs at room temperature. But beside a finished row, no pair ever bonded as it should, in 41 runs. So the film now shows another face and another tool. Its close-up plays one of the trials that went well, beside a finished row.",
        missing: "The force field approximates quantum mechanics. It makes it 0.8 to 1.0 eV too hard for a hydrogen to pass from one atom to another. With that put right, both steps still worked in 24 of 24 runs. The tools are aligned perfectly, and a carbon atom, with its bond made as long and as soft as that of germanium, stands in for it. They move at 50 m/s, far faster than real ones. That leaves unwanted reactions, which take time, no chance to show up. With 24 runs, a failure rate of up to about 12 % could go unseen.",
        closes_with: "Quantum-chemistry checks of each step, then experiments on diamond.",
    },
    Gap {
        title: "Growing a whole block",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: "Every atom is put there by a tool. On a belt 0.06 millimetres long, each drum does one thing in one place on every tile of the block: it lays two carbon atoms on a bare, ridged face of diamond, or closes the finished top with a hydrogen. 36 drums make a layer, and 88 layers a block. In each row, every second pair is laid first, and then those in the gaps. Where each atom sits after every step comes from our simulation of a whole tile. No bond is ever missing, and at the end, all 72 new atoms have the bonds of diamond.",
        missing: "That simulation puts each pair where it belongs, and lets it settle. Whether a tool can do that, we test in fast, approximate quantum mechanics, a few trials at a time. The tool let go every time it went straight up. On open ground, 2 of 3 pairs lay down in their places. In the order that the film shows, 8 of 8 did beside a finished row, 2 of 2 between two finished rows, and 2 of 2 at the end of a row, where the block ends. If each pair is laid next to the last one instead, only 1 of 4 did, beside a finished row. Two leaned on their neighbour, and one went astray. A fifth, which we stopped early, stood half on a wrong place. A leaning pair needs at least 1.15 electronvolts to lie down. That takes far longer than a tool has, at room temperature and also at 180 degrees Celsius, where 1 of 3 did. With a tool that holds the pair in a cage, 2 of 3 lay down in that order. In 13 of the 36 states in between, an atom or two at the open end of a row has a wrong bond, until the row is finished. The first hydrogen on a bare pair gains nothing, and only the second holds it there. What the very first layer grows on is not simulated, nor are the other edges of a block: where a row begins, and its first and last rows. In each layer, one of these sticks out over the layer below, so that every second atom has nothing to stand on, and the tool may not let go of it. And the sides of a block are drawn with hydrogen on every atom, but no tool in the film puts it there. A bare face takes whatever hits it, so the vacuum has to be about five times better than for a covered one.",
        closes_with: "Many more trials in this order, also at the other edges of a block, and in better quantum chemistry. Drums that give hydrogen to the sides. Then a scanning probe.",
    },
    Gap {
        title: "Getting tools ready again",
        chapter: "Bonding",
        evidence: Evidence::Calculated,
        shown: "Rollers press acetylene on to the empty tools, and keep its two hydrogens. By our quantum chemistry, the end of the tool can do its part. The molecule has to get over about 0.5 electronvolts, and is then held by 1. Something with an open bond that is hungry enough takes both hydrogens off again, without any barrier. What is left is a loaded tool.",
        missing: "We followed each step along one straight way, for the last 39 atoms of the tool and without heat. The pocket that holds the molecule and takes its hydrogens is drawn, but not worked out. Each time, its own open bonds have to be freed of hydrogen, and that takes energy from the drive.",
        closes_with: "The whole round in quantum chemistry, with a pocket made of real atoms. Then one tool on a scanning probe that is loaded a thousand times.",
    },
    Gap {
        title: "Carbon placed by a tool, in a laboratory",
        chapter: "Bonding",
        evidence: Evidence::Demonstrated,
        shown: "The tool copies a real idea. In 2026 a laboratory reported moving pairs of carbon atoms, one pair at a time, with a molecular tool that holds them by a germanium atom. On sites made ready for it, each step worked 84 to 97 % of the time (Cowie et al., arXiv:2605.27250). The same laboratory pulled single hydrogen atoms off silicon, and hit the intended one 41 of 52 times (arXiv:2512.24431).",
        missing: "That was on silicon, not diamond, at 4 kelvin. On bare silicon it worked about half the time (107 of 197, arXiv:2606.13876). It is a preprint from one company, not yet confirmed by others. As far as we know, nobody has yet placed carbon on diamond with a tool.",
        closes_with: "The same in a second laboratory, and then on diamond.",
    },
    Gap {
        title: "Doing it ten million times a second",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: "The book's rate for one tool.",
        missing: "Nothing in a laboratory comes near this rate, and today single bonds are made one tip at a time. But this factory does not need it. It has so many tools that for a car a day, each has to act about 125 times a second.",
        closes_with: "Stiff, parallel molecular mechanisms in place of single scanning-probe tips.",
    },
    Gap {
        title: "The first step on the way there",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: "A mature factory, as the book imagines it, with nothing about how to get there.",
        missing: "The most detailed plan for a first nanofactory that we know of aims far lower: about 100 milligrams a day, for 325 kilowatts, from blocks of up to 1,000 atoms (Merkle, arXiv:2612.32718, December 2026). For each kilogram that is nine million times the energy that we reckon with here. It is itself a design on paper.",
        closes_with: "The first five milestones of our roadmap. None of them needs a factory.",
    },
    Gap {
        title: "Almost never making a mistake",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: "Billions of atoms in a row, without a mistake.",
        missing: "If bad blocks from the mill are sorted out, one mistake in six million steps still leaves half of them good. In the laboratory, it is about one in ten. Our own simulated tools are too soft. By thermal motion alone, the one that places carbon would reach the wrong atom about once in 80,000 steps. That is some seventy times too often, give or take a factor of four. Quantum chemistry on a small piece of it confirms that it is so soft. The best published set of reactions just meets the limit, on paper. Excited tools, empty pockets and stray molecules add to it.",
        closes_with: "Quantum chemistry of every step and its side reactions, then error rates measured over long sequences.",
    },
    Gap {
        title: "Energy per kilogram",
        chapter: "Energy",
        evidence: Evidence::Assumed,
        shown: "30 megajoules for each kilogram, nearly all of it for bonding atoms.",
        missing: "This is the book's comparison with burning coal, not a calculation. Chemistry sets a floor of 9. Reactions published so far add up to 96, if none of the work of pulling bonds apart is recovered. Every figure here for heat, power and cost grows with it. The energy inside the acetylene itself is not counted; it is part of its price.",
        closes_with: "A complete, step-by-step reaction sequence with computed energies.",
    },
    Gap {
        title: "What a car would cost",
        chapter: "Energy",
        evidence: Evidence::Assumed,
        shown: "The book says that a car could cost no more than a good dinner.",
        missing: "Not this car. At 2026 prices, electricity for bonding comes to about 1,000 dollars, and the acetylene to about 1,500. With the reactions published so far, electricity would be three times that. A dinner's price needs a car about ten times as light, or one made almost wholly from used blocks.",
        closes_with: "The same experiments that settle the energy, and a lighter design.",
    },
    Gap {
        title: "Getting rid of the heat",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: "At one car a day, water behind the factory leaves about 9 degrees warmer. If bonding gives off three times as much as the book reckons, as published reactions do, it is 29 degrees. Tests check the sums against a small simulation of heat flow.",
        missing: "This works because blocks are made ahead of time. At a car every 30 seconds, the mills would give off more than a gigawatt. One film of water could not carry that away, though mills spread out between many could. The pipes to and from the film are not designed. We assume that heat crosses the machines' joints as easily as glass. The mills are 0.06 millimetres deep, so their far end is then only about 1 degree hotter than the wall. If heat crossed ten times worse, that would be 11.",
        closes_with: "A full reaction sequence, which says how much heat there is. Then a cooled test plate.",
    },
    Gap {
        title: "Building the first one",
        chapter: "Beyond",
        evidence: Evidence::Open,
        shown: "A finished factory. A factory is itself one of the products you can choose.",
        missing: "The path from today's chemistry and scanning probes to the first mill. Others have tried parts of it. Our roadmap lists what they spent and found.",
        closes_with: "At least 80 of 100 chosen places on diamond that receive a pair of carbon atoms, shown by two laboratories. Until then, nobody can say what a factory would cost.",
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
