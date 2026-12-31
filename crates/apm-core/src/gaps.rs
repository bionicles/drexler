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
        shown: "Hands move at the same speed at every stage: 3.6 metres a second on average, and mostly about 7 at most. So each stage works three times as fast as the one it feeds.",
        missing: "That is geometry, if arms of every size can move at the same speed. The smaller they are, the harder they get jerked, the more they stick, and the more heat makes them tremble. Nobody has tried it over so many sizes.",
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
        missing: "Paths are drawn, not driven: there are no motors in our arms, and no computer. By our sums, the pace is possible. Where a car takes 30 seconds, the garage-sized arms push parts of up to 50 kilograms so hard that these tear at the edge of a hand with 1.5 megapascals. A hand that latches, with the same bolts as a joint, bears twice as much, even with a flaw of a millimetre. An arm also bends, and would swing on when it stops. So its shoulder goes ahead by as much as it will bend, in every pose. Such ways can be reckoned once and stored, for the same moves come again and again. If load, stiffness and mount are known to a hundredth, the hand of the largest arm then still swings by 7 millimetres at worst, and if they are known to a thousandth, by 0.7. We know what a part weighs far better than that, for we count its atoms. How a joint catches a part that is a few millimetres off is only sketched. The model behind this comes from a reviewer, another AI, and leaves out motors, bearings and how the arm itself trembles. In a few block-building chambers a forearm grazes a shelf by up to 1 % of the chamber's length. With products other than the car, parts and arms can still touch. From the third stage inwards, each block follows the car's surface as a flat cut, not a curved one.",
        closes_with: "Slower, smoother paths and lighter parts, then a dynamics model of one chamber with flexible links, then a chamber on a bench.",
    },
    Gap {
        title: "Keeping the dust out",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: "The car leaves through a gate no bigger than itself, into a sleeve that seals the gate. The sleeve opens only when the gate has shut. Then a platform moves the car aside, so that it can drive off past the recycler, which takes cars in the same way.",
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
        missing: "Among trillions of chambers, some are always broken. One dead chamber leaves the same hole in every product. Background radiation alone may break up to 3 % of the smallest ones each year. A real factory needs spare chambers at every stage, and a way to swap them. We have drawn neither. For the mills, that seems within reach: all of them together weigh less than a kilogram. Without any spares, one shelf in a hundred would get no more blocks after some ten days, so they would have to be replaced every week. With a tenth mill beside every nine, it would take more than a year.",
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
        evidence: Evidence::Open,
        shown: "A car whose shape is computed, cut into blocks, and weighed from each material's density and fill. All of it is carbon and hydrogen, because our mills can place nothing else.",
        missing: "Our mills lay solid diamond, and nothing else. The car needs at least two more families of carbon: one like graphite, for wires, energy cells and electronics, and one like rubber, for tyres and seals. Each takes its own tools, its own recipe and its own way to be tested, and none of that is designed. Diamond alone will not do for everything: it does not conduct, a diode made of it shines in ultraviolet, and at the stress that we allow, springs of diamond for a hundred kilometres would weigh over 700 kilograms. The frame has a gap of its own: latches on all six faces of a small block take up as much diamond as we allow for the whole block. So only bigger units can be latched, and the smaller blocks inside them have to be joined for good. That goes for the drone, the rocket and the humanoid robot, too, which you can build instead. Motors, computers, lamps and energy cells are stand-ins: they have a place, a weight and a colour, but no designed interior. In the picture, their pieces are plain bricks of diamond. The nearest thing to our energy cells in a laboratory is a rope of twisted nanotubes. With a coat of carbon, it held 1.35 megajoules a kilogram, and more only with plastic in it. In a first trial with a load, a fifth of that came out as motion. A window of stacked blocks would be dim, because every joint reflects a little. Cables run there and back to every energy cell and motor, and the front wheels have room to steer, but brakes, springs and the steering itself are not drawn. The softness of a tyre says nothing yet about its grip in the rain. And the car is not crash-tested. Joints between blocks bear far less when they are pulled than when they are pressed, and materials that expand differently when they warm up can peel off each other. At 1,300 kilograms, our car is no lighter than one made of steel, though the book's prices count on a light one.",
        closes_with: "Tools and recipes for graphite-like and rubber-like carbon. A real design for each functional block. Structural analysis of the block lattice, with its joints. And a lighter car.",
    },
    Gap {
        title: "What a chip is made of",
        chapter: "Car",
        evidence: Evidence::Open,
        shown: "Instead of a car, you can have the factory build a chip for artificial intelligence: 24 tiles that compute, eight stacks of memory, wires, and a body of diamond that spreads the heat. It resembles such modules in general, and no particular one.",
        missing: "Only the body is made of what our mills lay. The tiles, the memory and the wires have a place, a weight and a colour, but no design. Carbon and hydrogen alone may be enough for them. Ribbons of graphene a few atoms wide can switch, and one with a special pattern at its edges conducts like a metal, as a laboratory in Berkeley has shown (Rizzo et al., arXiv:1911.00601). Diamond insulates. Transistors with such ribbons exist, but as far as we found, none is made of carbon alone. Our mills have no tools for ribbons. How fast such a chip would be, and how much heat it would make, nobody can say before one switch of it is designed.",
        closes_with: "One switch of ribbons between two wires of ribbons: first in accurate calculations, then in a laboratory. Then tools that lay ribbons on diamond.",
    },
    Gap {
        title: "Blocks that snap together",
        chapter: "Microblocks",
        evidence: Evidence::Simulated,
        shown: "Two diamond nanoblocks, released half a nanometre apart, pull each other in. It worked in 8 of 8 simulated runs, and in the end, all chemical bonds were as before.",
        missing: "The blocks faced each other from the start. Our model overestimates the pull, by up to three times, and its blocks are six-sided, not cubes. Real faces must be clean, flat and aligned: one stray particle spoils a joint. And only small parts slide into place by themselves. Friction stops that at a few microns, so nearly all of our arms have to place their parts exactly.",
        closes_with: "Adhesion measurements between atomically flat, passivated micron-scale faces.",
    },
    Gap {
        title: "A car that holds together",
        chapter: "Microblocks",
        evidence: Evidence::Open,
        shown: "Blocks are latched, with bolts on rails that slide. We watch how mills make them: slots where the tools come empty, and rails with bolts, which a chain slides into the blocks. Everything stands on end there and gets narrower upwards, so no atom is laid over an edge. A test checks that, and that the parts fit. From there on, every block keeps its slots and rails, press after press, until they are too small to be seen. Then we watch one joint being shut in the factory, and opened in the recycler, drawn to scale. In our simulation, two slices of a bolt broke at the neck, and not at the head or the lips. A whole one would bear 470 billionths of a newton. By calculation from that, a face full of them stops a crack a millimetre wide in the middle of a joint in a hard stop, with a fifth to spare, if only the energy of the bolts counts. At an edge, the same sum falls short by a fifth. We also computed a whole row of bolts with some missing. The first bolt beside a gap can only be pulled off if the frame around it is stretched as well, and that takes some 35 times as much energy. So with a crack of a millimetre at an edge, the row bears 19 megapascals, and a hard stop asks for 4. Six other ideas failed the simpler test, glue among them.",
        missing: "The blocks are weaker than the row of bolts between them. By our estimate, a hollow block with a crack of a millimetre at its edge tears at 3.4 megapascals, which is less than the 4 of a hard stop. So a car needs parts that give way before its frame is loaded like that. By calculation, four smooth tubes of diamond at the front could do it, 8 centimetres wide. In a crash, they slide through collars that are 19 thousandths of a millimetre too tight, and rubbing turns the blow into heat. That stops a full car from 56 kilometres an hour within about half a metre, and warms the collars by some 60 degrees. But it only works if the tubes rub neither too little nor too much: the friction has to lie between 0.06 and 0.085. For diamond on diamond, less and far more has been measured, depending on the gas around it. And if the car hits something with one side only, the tubes need guides, which we have not worked out. The car in the film does not have them, and its motors and energy cells would have to make room. And its frame still needs something that stops cracks. The calculation for the row treats the frame as even matter, and leaves out heat, sideways load and the speed of a crash. The latch reaches 6 nanometres deep into each block. So it only fits blocks from about 0.3 microns up, which is 15 of the 17 sizes. Smaller pieces are pressed together for good, by a bond that we have not designed. A slow key can push a rail over some 300 bolts, or 4 microns, before it bends. So a long face needs many rails, and a key for each, and we have not drawn them. The walls of the slots take more tools than an ordinary block: 18 drums in every layer instead of 6. The film shows no more of them than for a plain block. Only one mill in 27 makes slots there, and one makes guides for rails, so a joint would have bolts on a ninth of its height at most. That bears only two fifths of the load. For the strength above, all mills along that face have to make them. And the mill for the rails makes no blocks. So the press takes some from the lane behind it, and leaves out three of 27 in the middle of a block, where nobody sees them. What such a cavity does to the strength, we have not worked out. Nor does the film show how the finished blocks are turned from the way they stand in the mill to the way they lie in the joint, or what closes the tops of the lips with hydrogen. We pulled single bolts, far faster than any real crash. A crack that runs from one bolt to the next may find it easier, and so may one that runs through the hollow inside of a block, beside the joint. The bolts are drawn in one joint only, but every joint needs them. Nobody has built one. And whether they stick, or slide by themselves, after years on the road, nobody knows yet.",
        closes_with: "Simulating a crack that can choose between the row of bolts and the struts of the blocks. A tube in a collar, one tenth as large, that is pushed in as fast as in a crash. Then etching larger ones into silicon and tearing them.",
    },
    Gap {
        title: "Works that make the blocks",
        chapter: "Microblocks",
        evidence: Evidence::Assumed,
        shown: "Behind the stockroom, three more stages without arms: tongues bring pieces out, presses close them up, pushers send them on. The last chambers are 150 nanometres long.",
        missing: "The book says that microblocks come from elsewhere, not how. These machines have fixed motions, checked for collisions in a test. Their rods, tongues and walls are as thick as our sums ask: heat shakes them by less than an atom's width, and they come off again if they touch something. But nothing has been simulated atom by atom, nor have friction and wear. For the grips that let go, we have an answer in sums only: a shelf touches less of a part than a hand, and a hand less than a joint, so that the part goes on by itself.",
        closes_with: "Molecular dynamics of one press, with real walls and a real grip.",
    },
    Gap {
        title: "Scrap",
        chapter: "Microblocks",
        evidence: Evidence::Assumed,
        shown: "Behind the tools of every layer, a row of needles feels its way over the new atoms. If one jumps, a flag goes up beside the block. At the end of the belt, clamps lift every flagged block out of the row, and a spare comes down into its place. Scrap and spares have a lane each, which goes one way: scrap leaves through one hatch, for the same oven as worn-out blocks, and spares come in through another, from mills that make nothing else. Tests check that nothing collides, that mills behind each other never use a lane at the same time, and that a spare is waiting whenever one is needed.",
        missing: "How much scrap there would be, nobody knows. In the film it is one block in 74, evenly spread, and that is our choice. It takes about 14 blocks until the next spare hangs ready. If a second bad block comes sooner and finds no other gate, the belt has to stop, and with it the 728 other mills that work for the same shelf. We let blocks fail at random and simulated that: with a single gate, the works would run at only about half their pace. So there are three in a row, each with a spare, and that brings it to 94 % or more. In the film, two of them have something to do. The mills for spares and the lanes to the oven are not drawn. As far as we know, nobody has laid carbon on diamond with a tool, so nobody can say how often it goes wrong. One mistake in 575,000 pairs spoils half of the blocks. Then every kilogram takes twice the energy, heat and acetylene, and our other figures leave that out. One in 100,000 spoils nearly all, and it takes more than fifty times as much. The needles feel only what sticks out or is missing on top. They have bare diamond under them, and might react with it. Nothing is mended: a machine that takes a wrong pair off again would help most, and we have none. Pieces for the tallest blocks of a car do not get past each other in that loft: there is room for two pieces of 88 layers, one above the other, but some need up to 116. Further on, where pieces are pressed together, nothing is inspected.",
        closes_with: "Error rates from the first hundred placements on diamond. A tool that checks each pair and takes a wrong one off. Smaller blocks, of which fewer are spoilt.",
    },
    Gap {
        title: "A stockroom that is big enough",
        chapter: "Microblocks",
        evidence: Evidence::Assumed,
        shown: "Behind every hatch runs a shelf one and a half metres deep. Together, the shelves hold a whole car's worth of blocks, in the order in which the arms will need them. We ride along one of them, from the hatch to the works that make its blocks.",
        missing: "That depth is an average. Each shelf serves places all over the car, and some of these are solid, while others are empty. We counted that on the car's shape: the busiest shelf needs more than three metres of blocks, and some need next to none. If all were equally deep, the first would run empty after 14 seconds, and more than four in ten before the car is done. So they have to be cut to measure, and we draw them all alike. Only the two ends of the shelf are drawn block by block. What is in between looks alike, so it goes by in a blur. The order on the shelves is that of one kind of car, and neighbours on a shelf often go to different heights in it, so they are of different sizes and kinds. For any other product, the blocks have to be sorted anew, and we have no machine for that. The few blocks of other kinds that stand beside the row are for show.",
        closes_with: "A sorting yard for blocks, and a simulation of a day in which orders change.",
    },
    Gap {
        title: "Taking blocks apart again",
        chapter: "Recycling",
        evidence: Evidence::Open,
        shown: "Recycling runs the assembly schedule in reverse, block by block. A key pushes the rails in a joint aside by five and a half nanometres, so that every bolt stands under a wide hole. Then an arm lifts the block. A shuttle pulls each product in, and arms take the parts to the hatches.",
        missing: "In our simulation, a bolt slides the more easily the slower it goes: half the speed, half the force. At the speed of a real key, that leaves next to nothing. But whether a rail sticks before it starts to move, we could not see: a force below some 3 billionths of a newton for each bolt is lost in the noise. And a block is latched on up to five more faces. There, the holes have to be longer, and the block has to go up, to the left, and away from its last neighbour, a few nanometres each. A test checks that these ways are free, but we show only the lower face. And that only works from the outside inwards: a block in the middle of a stack cannot be taken out, and a key does not get there either. One way out would be straight rods through groups of 27 blocks, with all their keys outside. Nothing holds the rails in place yet while nobody pushes them. The shuttle's grip is not designed.",
        closes_with: "Simulating a whole block that is latched on all sides, and a catch for the rails.",
    },
    Gap {
        title: "Blocks that find their way back",
        chapter: "Recycling",
        evidence: Evidence::Assumed,
        shown: "Nothing carries blocks from a recycler back to a factory. Every machine is both. It takes an old car apart, and each block goes back to the place on the shelf that it came from, last one first. Then the machine runs forwards again, and builds the next car from that shelf. In the last scene, two of them take turns at one dock: a new car drives off, an old one backs in, and one machine builds while the other takes apart. Tests check that they never need the dock at the same time, and that even the smallest rooms are at rest when a machine turns around.",
        missing: "This only works for the same product over and over. For another one, the blocks have to be sorted first. A block that fails is taken out of the row, and its place has to be filled with a new one of just the same kind. We do not show that: spares would have to wait beside the gate. So every machine needs both an oven and mills behind its shelves. We show the mills in one machine and the oven in the other. And old cars would not come back in one piece, clean and all alike.",
        closes_with: "A gate that puts a spare into the gap, and a simulation of a shelf after a hundred cars.",
    },
    Gap {
        title: "Finding the damaged blocks",
        chapter: "Recycling",
        evidence: Evidence::Assumed,
        shown: "On its way back to the shelf, every block passes through a gate lined with needles, and a comb checks its two ends. If a needle jumps, a lamp lights up, and a tongue pushes the block over to the lane that leads to the oven.",
        missing: "We draw a few dozen needles. It takes more than 5,000, one for each row of atoms around the block. When a car is taken apart in thirty seconds, each has to feel up to four billion atoms a second. By our estimate a needle rings nearly nine times as fast as that, so it can keep up, but nobody has built such a row. Needles feel the surface: damage inside a block stays hidden, and motors and computers need a test of their own. Which block fails here is our choice, one in fifty. So the queue in front of the oven hardly moves, and we let time pass up to fifty times faster on the way there.",
        closes_with: "A row of needles over diamond with known flaws, and a way to find flaws inside a block.",
    },
    Gap {
        title: "Turning damaged blocks into gas",
        chapter: "Recycling",
        evidence: Evidence::Assumed,
        shown: "Damaged blocks go into an oven behind a wall five centimetres thick, where hydrogen glows. Single hydrogen atoms pick the carbon off, one atom at a time. We follow the corner of a block while 9,000 atoms leave it. Each leaves as methane, and in the hottest part of the gas that turns into acetylene. From afar, the block shrinks, and stays a block.",
        missing: "The corner is not simulated with forces. It follows a simple rule: at 1,100 kelvin, each neighbour that holds an atom makes it stay about 4,600 times longer. That rule lets rows unzip from their ends. In a laboratory, hydrogen like this takes between 3 and 100 nanometres an hour off diamond, depending on the face and the heat. We show 10. So a block a few hundred nanometres wide is gone in a day, and the oven has to hold a day's worth of them. That all six sides go equally fast is a simplification. We draw one in nine of the methane molecules, and too many of hydrogen. How much of the methane becomes acetylene, and how the gas is cooled fast enough to keep it, is not designed. We assume that nine tenths of the carbon come back, and that two kilograms in a thousand are made up from outside. Nor is the lock that lets blocks through the wall while hydrogen stays in. Blocks that contain other elements are not simulated. The gas has the colour of hydrogen's own light, worked out from its lines. Carbon in it would add green, and we have not worked out how much.",
        closes_with: "Etching diamond grains a few hundred nanometres wide in a hydrogen plasma, and weighing what comes off. Then a model of the gas, checked against reactors in industry.",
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
        evidence: Evidence::Assumed,
        shown: "Impurities fall by a constant factor at every sorting stage.",
        missing: "The rotors that do the sorting are drawn, not designed. Their selectivity (1 in 1,000) is assumed. Even after five of them, some 300 billion wrong molecules would get in for every car, and we have not worked out how many of them would spoil a block. Each one you see stands for about forty, and we show far more impurities than would get through. Each rotor is solid, and a test checks that no molecule fits between it and its wall. But pockets can stay empty, and gas can leak past a roller. Either would leave a flaw in the block, and we found no measured number for it.",
        closes_with: "Computed binding energies for real pocket designs. Zeolite and membrane separations are today's analogue.",
    },
    Gap {
        title: "Gas for every mill",
        chapter: "Molecules",
        evidence: Evidence::Calculated,
        shown: "All mills end at a wall, and behind that flows the water that cools them. The acetylene comes through the same wall. The film of water needs ribs that hold its two sides apart, and these are hollow: 2 micrometres wide inside, one every 20. They take up less than a hundredth of the wall, and for a car a day, the gas goes through them at less than 0.2 metres a second.",
        missing: "From there on, the gas has to get 0.07 millimetres along the mills, and that is not drawn. In spaces so narrow, molecules hit the walls more often than each other, and do not flow, but wander. By our calculation, a pipe that takes the place of one mill in 27 can supply the others. On its way it loses a third of its pressure at 1 bar, and a tenth at 3. A second pipe has to take away what the sorting wheels turn back, or it would pile up in front of them. So 2 places in 27 make no blocks, and our other figures leave that out. How the gas spreads from the ribs to these pipes is not designed either.",
        closes_with: "A drawing of the pipes between the mills. Measured flow of acetylene through channels 20 nanometres wide, which can be etched today.",
    },
    Gap {
        title: "Handling acetylene",
        chapter: "Molecules",
        evidence: Evidence::Assumed,
        shown: "Acetylene flows over the drums as a gas, as dense as at about 1.5 bar, and comes in mixed with others at about 3. Every section of a mill has gas of its own. By a simple sum, its duct can carry eight hundred times what a car a day takes.",
        missing: "At the book's rate of ten million steps a second, the duct could carry only a fourteenth of what the tools take. Pure acetylene can explode above about 2 bar, and mixtures at higher pressure. In channels a few nanometres high, the walls take up heat at once, and crystals with pores that small hold it stably. But nobody has tested such a machine, and the pipes and valves outside are dangerous in any case. And right beside this gas are bare faces of diamond that must not meet it. The drawing keeps them apart by rollers in close walls. How much leaks past them, we do not know.",
        closes_with: "Mixing it with another gas in the supply pipes, and a safety test of the whole line.",
    },
    Gap {
        title: "Molecular machine parts",
        chapter: "Molecules",
        evidence: Evidence::Assumed,
        shown: "Wheels, drums and rollers cut out of single crystals of diamond. Where two atoms of the surface would put their hydrogens into the same place, they pair up instead, as on real diamond. Then the outer half nanometre relaxes, in the force field of our simulations. Every carbon atom has four bonds, and no two hydrogens are closer to each other than 0.16 nanometres. A test checks that the sorting wheels turn without touching their axles.",
        missing: "Walls, floors and belts show the pattern of an ideal crystal, and are not relaxed. A force field only finds the nearest shape that holds, and there may be better ones. Each tool hangs on a stem that bends as the tool swings, so that it stands upright on the block. A test checks that tools stay clear of their drum and of each other, but we draw the stem as a straight rod that gets more than twice as long and short again. No rod does that. What bends it instead is not designed. Drums turn in bearings at both ends, plain holes with a third of a nanometre of room around the shaft. You see only the rear ones: the front ones are cut away, like the wall they stand on. When nine tools of a drum let go of their pairs at the same moment, and each pulls with some 5 billionths of a newton, the drum bends by 0.05 nanometres in the middle. That is a third of the way from one atom to the next, and too much. If its rows pulled one after another, it would be about 0.01. We have not drawn that yet.",
        closes_with: "Checking each part with quantum chemistry, at its corners first. A mechanism that turns the tools without stretching.",
    },
    Gap {
        title: "Adding atoms with a tool",
        chapter: "Bonding",
        evidence: Evidence::Simulated,
        shown: "A tool lays two carbon atoms on a bare, ridged face of diamond, beside a finished row. The close-up plays one of our trials that went well. On diamond's flat face, one tool can pull a hydrogen off, and another can leave two carbon atoms in its place: each step works in 24 of 24 simulated runs at room temperature. But beside a finished row, none of 41 pairs bonds there as it should. That is why the factory builds on the ridged face.",
        missing: "The runs on the flat face use a force field, which only approximates quantum mechanics. It makes it 0.8 to 1.0 eV too hard for a hydrogen to pass from one atom to another. With that put right, both steps still work in 24 of 24 runs. The tools are aligned perfectly, and a carbon atom, with its bond made as long and as soft as that of germanium, stands in for it. They move at 50 m/s, far faster than real ones. That leaves unwanted reactions, which take time, no chance to show up. With 24 runs, a failure rate of up to about 12 % could go unseen.",
        closes_with: "Quantum-chemistry checks of each step, then experiments on diamond.",
    },
    Gap {
        title: "An empty space for bare diamond",
        chapter: "Microblocks",
        evidence: Evidence::Open,
        shown: "Not shown. Finished blocks are covered with hydrogen and do not react, so the rooms with arms only need clean, dry gas, such as nitrogen. But in the mills, blocks are bare on top while they grow, and there must be nothing that could stick to them.",
        missing: "In air, something would hit every bare atom a hundred million times a second, and a layer stays bare for a twentieth of a second at a car a day. So the mills have to be pumped empty, and stay so. If every stray molecule spoils a block, and one block in a hundred may be lost that way, only about five such molecules may get into each mill in a second. Yet right beside the bare blocks is acetylene at more than the pressure of air: some billions of its molecules hit each square nanometre of a seal every second. The seals are rollers in close walls and faces that touch. Nobody has built any as tight. Wheels like those for sorting could take stray molecules out again, but we have not designed them.",
        closes_with: "Measuring whether gas creeps through two flat faces that touch: it is one of our 24 experiments. Then a sealed channel with a bare face inside, looked at again after a day.",
    },
    Gap {
        title: "Growing a whole block",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: "Every atom is put there by a tool. On a belt 0.07 millimetres long, each drum does one thing in one place on every tile of the block: it lays two carbon atoms on a bare, ridged face of diamond, or closes the finished top with a hydrogen. 36 drums make a layer, 6 more close its sides with whole acetylene, and 88 layers make a block. In each row, every second pair is laid first, and then those in the gaps. Where each atom sits after every step comes from our simulation of a whole tile.",
        missing: "We have not simulated the building of a whole block. We simulated one tile of one layer, a 14th of the block's length, and the film repeats it. That simulation puts each pair where it belongs, and lets it settle. In 13 of its 36 states in between, up to 6 atoms at the open end of a row have a wrong bond, until the row is finished. Whether a tool can put a pair there, we test in fast, approximate quantum mechanics. We count a pair as right if both ends sit in their places, and no bond of the diamond below is lost. Beside a finished row, 5 of 5 pairs that are laid first are right, with heat. Then come the gaps between them, and there the tool has to be turned by the right angle. Without heat, 3 of 3 pairs then go into a gap between two single pairs, and 3 of 3 into one that has a longer stretch on one side, even if the tool aims 0.03 nanometres to either side. With heat, a bare face does not work: 5 of 5 pairs find their places, but each time one or two bonds open in the diamond below. On a smaller piece of diamond, that did not happen, in one trial, and we do not know yet which size speaks for a whole block. With hydrogen on just two atoms of the next groove, which is still empty, the diamond stays whole: 5 of 5 with heat. With hydrogen everywhere but in the two places themselves, two trials tore a bond of the pair next door before they were interrupted. Two of these filled the last gap of a row, between two longer stretches. Without the two hydrogens, 2 of 2 pairs fail there even without heat. In those two runs, one hydrogen at the rim of our small piece of diamond hopped to a neighbour. It stands for diamond that goes on, so we do the runs again with a firm rim. A mill could have hydrogen in the right places if all of the face kept it, and only the groove that is being filled were cleared. With heat, that works in 2 of 2 trials: one in a gap, and one in the last gap of a row. The rim was firm this time, and no hydrogen hopped. The drums in the film do not do that yet: they lay pairs on a bare face. For each pair, two hydrogens would have to come off before, and two go on again after, which are up to four more steps. All these are few trials: 5 of 5 could still mean that two pairs in five fail. All of them are published, the bad ones too, with their settings. An accurate method has checked one landing between two pairs, without heat, in 16 pictures of its way. In the first of them, one of the four bonds to the diamond is there already. It forms when the end of the pair swings over from the germanium. From the deepest state of the loaded tool, that climbs 0.54 electronvolts if the tool is as high as in those pictures, and 0.25 if it is 0.08 nanometres lower. At 75 degrees, 0.46 would do, if the tool stays for 12 microseconds. So it has to go lower than the film shows. But in the pose of the film, a wrong bond is then as easy as the right one, by a learned force field: 0.30 against 0.34. One end of the pair hangs as far from the wrong neighbour as from the right one, and a pair that has gone wrong stays there. So the tool has to come turned, with the pair already pointing to its places. Right above the pair's place, by the same force field and without heat, the wrong bond closes by itself if the tool is not turned. Turned by 35 or 50 degrees, the right one does, and turned by 65, both ends of the pair close their right bonds at once. So the pose decides. In that last pose, we let the tool come down from above and go up again, with nothing pulled. One after another, three right bonds closed on the way down. On the way up, the tool let go of the pair, and the fourth closed. No wrong neighbour came nearer than 0.24 nanometres, and the diamond and the tool kept their bonds. The accurate check, and how exactly the tool has to aim, are being calculated now. With an atom of silicon in place of one of germanium, the first bond would still climb 0.51. If the tool then comes 0.06 nanometres closer before the second bond closes, that one takes 0.20, and the fourth 0.16. A second accurate method says 0.20 for the fourth, too, and has still to check the first two. With the tool further up, the second bond would be harder: 0.34 by one method and 0.40 by the other on a straight way, and up to 0.5 where the electrons change over from one state to another. Such methods often find hills too low, by 0.1 to 0.2 and sometimes more. A better one is checking the highest of them now. When the tool has been pulled off, the energy is 3.3 electronvolts lower than in the first picture. Left to itself, the tool then goes back to the shape that it had before it was loaded, by the learned force field: no two of its atoms are closer or farther apart than before by more than 0.003 nanometres. So the next loading begins where the first one did. In the heated ones, hydrogen counts as four times as heavy as it is, the electrons as warmer than the atoms, and the tool moves at 200 metres a second, while a mill needs only some microns a second. Whole acetylene closes the sides in 4 of 4 runs, from a tool that leans by 30 to 45 degrees. On top of such a side, in the next layer, the tool has to aim 0.03 nanometres further out, turn by 10 degrees and press harder. Then 5 of 5 pairs that are laid first are right. In the gaps, the tool has to press almost twice as far. Then 5 of 5 pairs lie down, but every time two bonds tear below. Right beside the side, in the same layer, the first pair works in 1 of 1 trial. The one in the gap cannot: the closed side has bonded to one of its two places before the tool comes. So the side has to be closed after that row, or in another pattern. We tried the first. The side then closes without harm, in 1 of 1 trial. But the last pair of the row, laid beside the open side, tore a bond below it when the tool left. The drums in the film do not aim or press differently at the edges. The trouble comes from the shape. If every atom of such an upright side were closed with hydrogen, hydrogens of every second layer would be only 0.07 nanometres apart, and that cannot be. So atoms there have to bond to each other instead. A side that leans outwards or inwards by half a row in each layer is a natural face of diamond: by our count, atom by atom, each of its atoms needs just one hydrogen, and none is closer to the next than 0.25 nanometres. So the ends of a better block go out for four layers, and back for four. That makes notches 0.7 nanometres deep, into which the next block fits. At the tips between them, every second atom takes two hydrogens, which have room there. Where a layer goes back, each pair stands on two feet, and the row outside keeps its hydrogen. Where it reaches out, the steps are those of the very first layer. Only at the bottom of a notch do two rows of atoms face each other so closely. Left open, they bond to each other, by the learned force field, 0.16 to 0.17 nanometres apart. The film still shows upright sides. At the end of the belt, it also makes every block up to 0.07 nanometres thicker or thinner, so that it fits its place in the product exactly. A real block can only be a whole number of layers thick, so the sizes of products would have to follow that. In earlier trials on such slopes, before we had that order of steps, 5 of 8 pairs worked. Laying each pair next to the last one is no way out: that works in 1 of 4 trials beside a finished row, and in 0 of 4 at the sides. A bare face takes whatever hits it, so the vacuum has to be about five times better than for a covered one.",
        closes_with: "The same with only one groove cleared, for every place in a row, and then many trials of each kind. Accurate heights for all hills, those of the wrong ways too. A whole row at the edge of a leaning side. Drums that check their work. Then a scanning probe.",
    },
    Gap {
        title: "The very first layer",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: "A block comes into view when it has some layers already. What the first one grows on can be seen here, but not in the film.",
        missing: "Every layer grows on the one below, so the first one needs bare diamond under it, and the finished block has to come off again. We have a design, and part of a proof. The belt carries rails of diamond with ridges, each of which ends in a single bare row of atoms. On each, the block begins with one row, and every layer reaches half a row further out on both sides, so that its slopes are natural faces of diamond. If they are 1.4 nanometres apart, they meet after four layers, and from there on the face is full. We checked atom by atom that every pair stands on something when it is laid. Right above the rail, there is only one bond where all other layers have two. In molecular dynamics, we tore a small piece with three ridges off its rail, twice. Both times, it came off just there: every atom of the rail stayed on the rail, and every atom of the block went with the block. So the next one can begin on the same rows. The step with which a layer reaches further out needs an order of its own, for the end of such a row has no foot under it. If the next foot is bare too early, that end swings on to it, and a new pair finds no place. So the end of the row is closed with hydrogen first. Then the next foot is cleared, and a pair is set on it alone: it stands there, and the tool lets go of it. Then a taker fetches one hydrogen from the end of the row, and the two bond, over a hill of about 0.24 electronvolts, and 1.4 downhill. The end could also bond to the upper carbon of the standing pair, which is hardly more difficult. But if a blunt tip holds that 0.06 nanometres aside, this way is closed: then even a forced approach ended in the right place. All that is from a learned force field, without heat. Accurate calculations and trials with heat are running. The bonds that tear when a block comes off have to be closed with hydrogen from below. And nobody has worked out how to make the first rail.",
        closes_with: "Accurate quantum chemistry of how a pair bonds to its row, trials with heat, and a whole row laid that way.",
    },
    Gap {
        title: "Getting tools ready again",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: "Rollers press acetylene on to the empty tools, and keep its two hydrogens. By our quantum chemistry, the end of the tool can do its part. The molecule has to get over 0.7 electronvolts at most, or 0.25 if the roller presses it on with one nanonewton. In the 12 microseconds that they touch, 0.42 would do even at 45 degrees, the coldest place of a mill. Then the two atoms of germanium bond to each other, too, so that four atoms make a ring. That is the deepest of three states in which the tool can hold its molecule, by 0.3 to 0.4 electronvolts. If the hills between them are as low as our methods say, it falls into it within a millionth of a second, whichever way it has come. It is then held by 1.5 to 1.7, by three accurate methods. At 75 degrees, the first taker comes after 0.19 thousandths of a second, and to lose no more than one molecule in ten million until then takes 1.16. With an atom of silicon in place of one of germanium, the tool would hold on by another 0.3, by all three methods, but nothing else would get easier. What the tool carries cannot break into the tool either: that would take 1.8 electronvolts.",
        missing: "Two hydrogens have to come off the molecule. What pulls hardest on them is a taker that ends in two carbon atoms with a triple bond. From the deepest state of the loaded tool, the first hydrogen climbs at most 0.1 electronvolts, by the learned force field, and nothing at all if the taker simply comes closer, as in a mill. By an accurate method, which began in a higher state, it was 0.06, and then downhill by 3.1. That method is repeating it from the deepest one. What is left then leans over by itself, so that the carbon that still has its hydrogen touches one atom of germanium. A second taker then fetches that hydrogen from below. By the learned force field, this way leads downhill all along, and an accurate method agrees in all five pictures that it checked, down to 1.5 electronvolts below the start. In a calculation without a break, by the learned force field and without heat, one tool then went through its whole round, each step beginning where the last one had ended. Neither taker met a hill. The pair landed with all four bonds right, and the tool was empty again, with the bonds that it had before. All that we have calculated accurately so far begins with the rest standing upright. From there, the hill would be 0.35 electronvolts by one method and 0.31 by another, and up to 0.46 would do, if the taker stays for 12 microseconds. But to stand up, it would first have to climb 0.7, so hardly any does. The trials with heat began upright, too. In fast, approximate quantum mechanics, the step worked in 6 of 6, and the pair lay ready across the tool, or slid there by itself. The taker could also grip the pair instead of its hydrogen, and stay stuck to it. A force field that has learned from accurate quantum chemistry ran the step with heat for ten takers, each aimed a little differently: all ten fetched the hydrogen and kept it on the way back, and none gripped the pair. How high the hill before that wrong way is, we have not worked out accurately. If both takers come at the same moment, 1 of 3 fails. Then the takers have to be freed. A germanium atom bonds to one from the side, another takes the hydrogen, and the first is pulled off again, which takes 4.8 electronvolts and some 5 nanonewtons. By the learned force field, the germanium stays on its arm while that happens: its own three bonds stretch by 0.004 nanometres at most, and the one to the taker gives way. A spring could give back a part of the work. Now the other germanium has the hydrogen, and it does not get rid of it: to leave a tool like ours as a molecule, two hydrogens would need 3 electronvolts, by two accurate methods. Two used takers could also meet nose to nose, each still held by its germanium, and let go of both hydrogens as a molecule. But that takes 1.6 to 1.75 electronvolts, by two accurate methods, and the queue would need more room than the whole mill. Flat metals fail as well. Without its germanium, the taker tears atoms out of silver and gold, by our own calculation. With it, one of its carbons has a loose electron: in trials with a learned force field, without heat, that carbon pulled an atom out of silver, copper and palladium, and the hydrogen stayed where it was. A crystal of germanium does better. On its face, the atoms stand in pairs. The used taker keeps its germanium on, and puts its hydrogen on one atom of such a pair. By two accurate methods, that takes only 0.05 or 0.17 electronvolts in the shapes we looked at, and ends 0.7 to 0.8 lower. There, the taker's germanium sat on three hydrogens. On the three carbons of a real arm, the first hydrogen climbs nothing at all, and ends 1.2 lower. The next taker then puts a second hydrogen beside it, over 0.12 or 0.19. Up to 0.46 would do. For a carbon of the taker to grip the crystal instead, it would take 0.9 electronvolts at the very least, and mostly more than 2. The learned force field also ran the first step with heat, for ten takers at a time. Within two trillionths of a second, 1 of 10 had let go of its hydrogen, and within four, pressed on a little harder, 5 of 10. None did anything else. In the mill, each would have millions of times as long. Then the crystal moves on to a small hot station. As measured in a laboratory, such pairs leave germanium as gas, over 1.65 electronvolts (Journal of Chemical Physics 118, 2003, doi.org/10.1063/1.1531662). At 550 degrees, that would take nine thousandths of a second for a crystal with two pairs, and what is hot would need about a quarter of one side of the mill. On larger crystals, it takes longer, for hydrogens wander from pair to pair, and the last two have to find each other. The crystal comes back empty, and the taker is pulled off its germanium where there is no hydrogen to catch. So there is a way out on paper. It does not save energy, because pulling off the germanium costs as much as before. Takers that were 0.03 nanometres off did as well, and in the trials with heat, they hung on springs about as stiff as those of the mill. But the measurement was made on a large crystal. Germanium melts at 938 degrees, and pieces as small as those in the film would probably lose their shape long before that if they stood free. The hydrogens that close their sides would leave in the heat, too. So each crystal has to sit in a hard frame that leaves only its pairs open. Wires of germanium 2 nanometres thick that were enclosed in silica melted even later than large pieces (Journal of Materials Chemistry 17, 2007, doi.org/10.1039/b616216a). How a frame would hold the crystal is open: the lattice of diamond hardly fits, with 3 of 16 bonds at best. The film does not show frames yet. At 550 degrees, hardly an atom would evaporate in a thousand years, as on large crystals. But inside a crystal, atoms change places: they wander about 3 nanometres within a few hours of heat (Applied Physics Letters 93, 2008, doi.org/10.1063/1.3002294). Whether the open face keeps its shape, nobody has measured. With pairs of tin instead, little would be won, by our first accurate numbers: it takes 2.0 electronvolts for two hydrogens to leave them together, and 2.1 for germanium. How many rounds a crystal really lasts, we do not know. Some of the takers may not be needed at all. The loaded tool can press on a finished row that still lacks hydrogen, until its own two hydrogens are 0.18 nanometres from the carbons below. Then both go over, and one touch has emptied the tool and covered the diamond. By two accurate methods, the first has a hill of 0.34 or 0.42 electronvolts before it, and the second 0.04 at most in the shapes we looked at. The pair could also grip the diamond itself. The lowest hills we found before that are 0.57 to 0.67 electronvolts higher than the right ones. For one error in 30 million, 0.52 would do. In fast, approximate quantum mechanics, 2 of 2 trials with heat were right, until the tool had left with its bare pair. But there, the places around were covered already. Beside open ones, 1 of 1 failed: the pair swung aside, and bonded to a neighbour. So one touch can cover every second place at best, once the ones between are covered. Used takers could do that first: their hydrogen goes over to the diamond across a hill of 0.16 or 0.21 electronvolts. The film shows the takers, their germanium and the crystals, with every atom, but the machine around them is only our sketch: how a wheel moves the germanium, how a chain of links that small runs without wear, and what the hot station looks like, all that still has to be designed. Full crystals also serve the wheels that close the top of a block, before they get hot. These wheels empty each crystal that they use completely: hydrogens leave in twos, so a single one that stays behind would never leave. A bare taker pulls a hydrogen off a full pair without any hill, by the learned force field, and gains 1.9 electronvolts. Above the block, a germanium atom loosens it, as at the crystals, and it goes over to the diamond. Where the neighbours are covered, that has a low hill of 0.16 or 0.21, by two accurate methods. In a row of open carbons, diamond holds a hydrogen 0.7 less firmly, so there it would gain only about 1.1. That is still enough. Nothing simpler will do: a tool that holds its hydrogen by a germanium atom would lose 0.17 in such a row, and gain only 0.08 or 0.17 at the place beside it, by the same two methods. We have not run these steps with heat yet.",
        closes_with: "The whole round in one simulation, from an empty tool to an empty tool, with pockets and takers made of real atoms, and accurate heights for every hill. Then one tool on a scanning probe that is loaded a thousand times.",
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
        missing: "Nothing in a laboratory comes near this rate, and today single bonds are made one tip at a time. But this factory does not need it. It has so many tools that for a car a day, each has to act about 930 times a second, with empty places, bad blocks and waits included. That is still ten thousand times slower.",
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
        missing: "If bad blocks from the mill are sorted out, one mistake in six million steps still leaves half of them good. For 99 good ones in a hundred, it has to be one in 400 million. In the laboratory, it is about one in ten. And at least five kinds of mistakes have to share what is allowed: unwanted reactions, tools that heat shakes on to the wrong atom, tools that are excited and do not react, empty pockets, and stray molecules. For half of the blocks, each kind may only happen once in 29 million steps. Our own simulated tools are too soft for that. By thermal motion alone, the one that places carbon would get closer to the wrong atom than to the right one about once in 80,000 steps. And a step may already fail when the tool is off by less: quantum chemistry of a related tool allows 0.03 to 0.1 nanometres. At 0.07, a tool has to be five times as stiff as ours. The best published set of reactions, on paper, keeps unwanted ones 0.40 electronvolts behind, and it should be 0.44. Cooling the mills helps against all of this.",
        closes_with: "Quantum chemistry of every step and its side reactions, then error rates measured over long sequences.",
    },
    Gap {
        title: "Energy per kilogram",
        chapter: "Energy",
        evidence: Evidence::Assumed,
        shown: "30 megajoules for each kilogram, nearly all of it for bonding atoms.",
        missing: "This is the book's comparison with burning coal, not a calculation. The reaction as a whole, from acetylene to diamond and hydrogen, gives off 9. In our own trials, tools need work to take up acetylene, to let go of it, and to lose its hydrogens, and molecules of hydrogen have to be split into atoms to free what took them. That adds up to 56, if none of the work is recovered. But such atoms would also stick to what they have just freed, so that step needs another way. A machine that got 80 % of it back, as a spring does, would come to 35. What works with heat in our newest trials may cost more: hydrogen stays on the face until its groove is filled, and what takes it off has to be freed with a strong pull each time. That would come to 100, or to 55 if half of the work came back. If one touch emptied the tool and covered every second place as well, it would be 80. The crystal that takes the hydrogen away has to be heated along: that adds 8 for each nanometre of its thickness, unless the part that cools down hands its heat on to the part that heats up. But we tried these steps one by one, and not all with the same tool, so none of this is a forecast. A poor way of splitting hydrogen would take more electricity still, outside the mills. Nobody has measured any of it. Scrap is not counted either. Every figure here for heat, power and cost grows with it. The energy inside the acetylene itself is not counted; it is part of its price.",
        closes_with: "A complete, step-by-step reaction sequence with computed energies.",
    },
    Gap {
        title: "A twin of the line",
        chapter: "Energy",
        evidence: Evidence::Assumed,
        shown: "In the control room, a twin of the line says how many cars it can make and what holds it back. It finds out from its gauges what is broken, and which changes lead to more cars. It simulates a mill that waits for a spare, a chamber that is late, and a day at the dock, with every bit of carbon accounted for. Tests check all of that.",
        missing: "Blocks are hollow: on average, only about a tenth of their places hold carbon. Our mills need as long for an empty place as for a full one, and the twin counts that. It would be better to make solid pieces only, and to let the presses leave places empty. We have such a layout for a grey block, of 984 pieces where 19,683 would fit. But nobody has worked out the timetable that shares the mills among so many more presses. There is no real line to compare it with. These are assumptions: how often a tool goes wrong, and by how much more often if it is warmer; that the gas may lose 40 % of its pressure; that one stray molecule gets into each mill in twenty seconds; that something breaks every five days on average, each of six kinds of trouble once a month, and that it is repaired within hours. Sorting, and two faults at once, are not in it.",
        closes_with: "The first three experiments, which replace guesses by measured numbers. Then a small line with gauges, and a forecast of what it will do before it is switched on.",
    },
    Gap {
        title: "What a car would cost",
        chapter: "Energy",
        evidence: Evidence::Assumed,
        shown: "The book says that a car could cost no more than a good dinner.",
        missing: "Not this car. At 2026 prices, electricity for bonding comes to about 1,000 dollars, and the acetylene to about 1,500. With the heat of our own steps, electricity would be almost twice that. A dinner's price needs a car about ten times as light, or one made almost wholly from used blocks.",
        closes_with: "The same experiments that settle the energy, and a lighter design.",
    },
    Gap {
        title: "Getting rid of the heat",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: "At one car a day, day and night, the mills give off 450 kilowatts. Per square metre of the factory's back wall, that is half as much as a cooker's plate. A film of water behind the wall comes in at 45 degrees and leaves about 9 degrees warmer, and two fans outside cool it again. If bonding gives off almost twice as much as the book reckons, as in the sum of our own steps, it is 16 degrees, and takes two such coolers. The hottest mills then still stay below the 75 degrees that we allow. Tests check the method against a small simulation of heat flow, for a plate that is cooled on both sides, and that every part of the film gets its water to within two percent.",
        missing: "Speed does not come from cooling. A car every 30 seconds, all from new blocks, would give off more than a gigawatt. That would take almost 2,900 such machines, each with a film of its own, and 36 tonnes of water a second. So blocks are made ahead of time, and used again. If two in a hundred have to be replaced, as the narrator says, one machine can take apart and rebuild 50 cars a day, and 58 machines make one every 30 seconds. In the last scene, sped up five times, each of the two makes one every 140 seconds. That is a short spell from stock: it could only last if fewer than one block in 600 had to be made anew. Sorting molecules adds up to a tenth to the heat. We assume that heat crosses the machines' joints as easily as glass. The mills are 0.07 millimetres deep, so their far end is then only about 1 degree hotter than the wall. If heat crossed ten times worse, that would be 12. And if a film of water dries out in one place, the mills there are too hot after 20 thousandths of a second. No pump and no computer far away is that fast, so they have to stop by themselves. By calculation, a flat cell with a little hexane in it could do that. It is a third of a thousandth of a millimetre wide, and when it gets as warm as 70 degrees, the vapour lifts its thin lid by almost a nanometre more than on a usual day. That pulls a tooth out of the drive of the hundred mills around it. What is left on their tools then warms them by less than half a degree. It is not drawn, and nobody has built one.",
        closes_with: "A full reaction sequence, which says how much heat there is. Then a cooled test plate, on which the water is stopped on purpose.",
    },
    Gap {
        title: "Using the heat",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: "The mills give off 450 kilowatts. That could warm about 270 homes, by the figures of a data centre in Denmark that does so, or make some 240 cubic metres of fresh water a day from the sea. But the film shows a better use: it lets filters give up the carbon dioxide that they have caught from the air. There are 8.2 million joules for every kilogram of it that holds the car's carbon, and such filters take 3 to 7. As the factory never stops, neither do they.",
        missing: "It is best not to make the heat in the first place: chemistry asks for 9 of the 30 million joules per kilogram, and tools that let new bonds pull the machine along could win some of the rest back. Nobody knows how. Engines would turn no more than a tenth of such heat into electricity. And a store is of little use to a factory that never stops, but for homes in winter. A tank of water would do: hot sand only beats it at several hundred degrees.",
        closes_with: "The full reaction sequence, and tools that are pulled by the bonds that they make.",
    },
    Gap {
        title: "A power station",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: "Not shown. How much electricity a machine needs depends on where its blocks come from. A car a day out of used ones takes 25 kilowatts on average, and a tenth of a megawatt of solar panels supplies that. Out of new ones, with acetylene from a pipe, it is 500 kilowatts, less than one wind turbine makes. With carbon from the air, it is 2.2 megawatts: two wind turbines, or 9 megawatts of panels. Two would also do with the heat of our own steps. A nuclear reactor is only worth it for thousands of machines. A car every 30 seconds, all from new blocks, would take one or two large reactors, or six with carbon from the air.",
        missing: "Sun and wind come and go. The shelves help: mills can make blocks while there is power, and arms put cars together at any time. But mills that only run while the sun shines need four times as many walls and films of water. Or it takes batteries for about 30 megawatt hours, for a car a day with carbon from the air. We have not worked out which is cheaper, nor what starts the mills and stops them.",
        closes_with: "A year of weather for one place, and a simulation of mills, shelves and batteries that go with it.",
    },
    Gap {
        title: "Carbon from the air",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: "Behind the factory stand filters that catch carbon dioxide from the air, twenty fans, and two tanks in which it turns into acetylene. The car is made of carbon, and holds what was in five tonnes of carbon dioxide for as long as it lasts. The filters let go of it when they are warmed, and the factory's own heat is enough for that. But its water leaves the mills at 54 degrees, and filters need about 100. So a heat pump has to help, which takes a twentieth of the electricity.",
        missing: "The heat pump is not drawn. We reckon that it gets half of what nature allows, and solid filters of today need 80 to 120 degrees, the coolest ones a vacuum as well. But the heat is the smaller part. To turn carbon dioxide into acetylene takes at least 70 billion joules of electricity for each car, almost twice as much as bonding. With today's losses, a car would need some 53 megawatt hours in all, about 5,000 dollars' worth. More carbon dioxide is held than given off only if a kilowatt hour causes less than 90 grams of it: with wind or sun, but not with gas or coal. The filters are drawn about half as large as today's would be for five tonnes a day. What is in the tanks is not designed: every step has been done, but nobody makes acetylene from carbon dioxide in one plant.",
        closes_with: "A pilot plant that makes a kilogram of clean acetylene from air, water and electricity.",
    },
    Gap {
        title: "Building the first one",
        chapter: "Beyond",
        evidence: Evidence::Open,
        shown: "A finished factory. A factory is itself one of the products you can choose.",
        missing: "The path from today's chemistry and scanning probes to the first mill. Others have tried parts of it. Our roadmap lists what they spent and found.",
        closes_with: "At least 72 of 100 chosen places on diamond that receive a pair of carbon atoms, in each of two laboratories. If the method works four times in five, both see that 19 times in 20. Until then, nobody can say what a factory would cost.",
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
