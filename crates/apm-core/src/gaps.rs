//! The gap ledger: what is shown, how sure we are, and what would close the distance.
//!
//! This is the single source for both `docs/GAPS.md` and the in-app "What's real?" panel.

use serde::{Serialize, Serializer};

use crate::{
    Factory, Method,
    body::CAR,
    carbon, crash, energy, exhaust,
    factory::GARAGE_PERIOD,
    heat, mill,
    mill::{DAY, MILLS_AT},
    power::Source,
    recycle, schedule, store,
    strategy::{grip, latch},
    supply,
    twin::{self, Line, shelves, stock, wear},
    units::{EV, KWH, YEAR, thermal_energy},
};

// The app and the printed ledger run the same calculations.
fn describe<S: Serializer>(shown: &fn() -> String, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&shown())
}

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
    #[serde(serialize_with = "describe")]
    pub shown: fn() -> String,
    /// What is missing between this and a working machine.
    pub missing: &'static str,
    /// What would settle it.
    pub closes_with: &'static str,
}

/// Transfer from a tray.
pub fn garage_transfer(factory: &Factory) -> grip::Trial {
    grip::trials(&grip::Carrier, factory)[0]
}

/// Openings of the busiest hand in five years at one car a day.
pub fn hand_cycles(f: &Factory) -> f64 {
    schedule::busiest_hand() as f64 * f.stage(0).period / f.stage(f.stages - 1).period * 5.0 * YEAR / DAY
}

// One wall making a full set of new blocks each day.
pub(crate) static DAILY: std::sync::LazyLock<twin::Reading> =
    std::sync::LazyLock::new(|| Line::demo().forecast(1.0));

/// Seconds from one drum to the next at one car a day.
pub fn between_drums() -> f64 {
    // Three stations per bay (apm-scene factory/mills), six lattice spacings per tool (apm-geom mill).
    let speed = mill::TILE * mill::DIAMOND * mill::TOOLS_AROUND * DAILY.tools;
    supply::BAY / 3.0 / speed
}

/// The ledger, in story order.
pub const GAPS: &[Gap] = &[
    Gap {
        title: "Smaller machines run faster",
        chapter: "Factory",
        evidence: Evidence::Calculated,
        shown: || {
            "In the film the hands carry parts at 3.6 metres a second on average. Half the moves peak below 7.3 and half above. The fastest reach 10.3. A room a third as long has a third as far to go, so it can repeat the motion three times as often.".into()
        },
        missing: "That is geometry, if arms of every size can move at the same speed. The smaller they are, the harder they get jerked, the more they stick, and the more heat makes them tremble. Nobody has tried it over so many sizes.",
        closes_with: "Time the same move in two sizes of chamber under load.",
    },
    Gap {
        title: "Fourteen nested stages",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: || {
            "Each stage has chambers ⅓ as wide as the last. The smallest machines are a few microns across.".into()
        },
        missing: "The book does not fix a ratio (it uses ½ and ⅓ as examples), and nobody has built micron-scale robot arms that do this.",
        closes_with: "Build and test a millimetre-wide chamber that takes parts a tenth of a millimetre across.",
    },
    Gap {
        title: "Chambers with nothing to do",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: || {
            "We leave out blocks between struts. In one sample with a cut through a node, 22 of 27 pieces at stage six have separate lengths. The tray needs up to four seats.".into()
        },
        missing: "We need to hold each length and withdraw the tray after the next press closes.",
        closes_with: "Hand a loaded tray from hatch to press and measure the movement of each loose end.",
    },
    Gap {
        title: "Arm motion",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: || {
            let factory = Factory::stocked();
            let garage = factory.stage(0);
            let (_, feeder) = factory.arm_loads().nth(1).unwrap();
            let motor = grip::load(factory.stage(grip::SMALL).chamber[0], GARAGE_PERIOD);
            let transfer = garage_transfer(&factory);
            format!(
                "Four arms share 27 moves. A tray supports each piece until a hand takes it. Pads rise from the bench to meet a wheel arch, a leg or a shell. The film gives the arms {GARAGE_PERIOD} seconds per car. Three stages in, a motor piece weighing {:.1} grams can pull at one edge of the hand with 15 megapascals. The pads cannot hold it at that speed. With full shelves we allow {:.0} minutes per car and a third as long at each smaller stage. The solid stem has a radius of {:.0} millimetres in the garage. Put a flat seat over the centre of mass where it fits. Allow for off-centre grips elsewhere. The first feeder asks the most of the pads. With the twist they need the equivalent of {:.0} newtons of straight pull. We estimate they bear {:.0}. In the garage, peel each pair off the supported piece with {:.0} newtons. Pickup from the shelf takes {:.0} newtons at the edge.",
                motor.mass * 1e3,
                garage.period / 60.0,
                grip::STEM * garage.chamber[0] * 1e3,
                feeder.pull,
                feeder.capacity,
                transfer.release,
                transfer.peel
            )
        },
        missing: "A flaw can be at most a millimetre wide and at most a tenth of a pad. We need fitted seats and side supports. At 2,400 points along the film paths we find forearms crossing into the shelf space by up to one percent of the room length. With a slimmer forearm tip, flat seats and wider turns past the ceiling rail, the sampled paths clear the garage and six sizes of feeder. The closest passes leave little room for error.",
        closes_with: "Test a loaded feeder through a whole cycle, including pickup, braking and release.",
    },
    Gap {
        title: "Driving the smallest arms",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: || {
            let f = Factory::stocked();
            let demand =
                grip::load(f.stage(grip::SMALL).chamber[0], f.stage(0).period).drive + grip::SLIP * grip::SLIDING;
            format!(
                "A steady voltage pulls the teeth back as hard as it pushes them forward. Switch four strips in turn on each of two opposed faces. At seven volts across 20 nanometres we estimate at least 10 kilopascals of thrust. The loaded sled needs {:.2}, allowing one percent slip on rollers.",
                demand / 1e3
            )
        },
        missing: "The spark limit comes from copper across much wider gaps. Bearing losses, bending and the time to seat each tray still need tests.",
        closes_with: "Measure the thrust through a full stroke and the voltage at which the teeth spark.",
    },
    Gap {
        title: "Keeping the dust out",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: || {
            "The car leaves through a gate no bigger than itself, into a sleeve that seals the gate. The sleeve opens only when the gate has shut. Then a platform moves the car aside, so that it can drive off past the recycler, which takes cars in the same way.".into()
        },
        missing: "The front of the sleeve is left out, so that you can see the car. Pumps and filters that clean it are not drawn. A used car brings its own dirt, and nothing here washes it. And machines that rub make dust of their own, inside, where no gate helps.",
        closes_with: "Count particles in a closed chamber while the arms work. Test a wash for returning cars.",
    },
    Gap {
        title: "Friction and wear",
        chapter: "Factory",
        evidence: Evidence::Open,
        shown: || {
            let f = Factory::stocked();
            format!(
                "At one car a day the busiest hand makes {:.1} billion transfers in five years.",
                hand_cycles(&f) / 1e9
            )
        },
        missing: "Flakes of graphite a few microns wide have travelled 100 kilometres without visible wear. Silicon parts of the same size can wear out over much shorter distances. We know of no measurement of diamond on diamond at these speeds.",
        closes_with: "Slide clean, flat diamond surfaces a few microns wide against each other for several kilometres. Measure the wear.",
    },
    Gap {
        title: "Machines that break",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: || {
            let days = |spares| wear::Care { spares, renewed: YEAR / DAY }.lasts(0.01);
            format!(
                "A dead chamber leaves the same hole in every product. Suppose each hydrogen lost to radiation disables a mill. With belts sized for the tallest pieces, the mills weigh {:.1} kilograms. One shelf in a hundred loses its supply in {:.1} days. With a spare for every nine mills it takes {:.0} days.",
                wear::weight(),
                days(0),
                days(1)
            )
        },
        missing: "We need to find out how often a missing hydrogen matters, how quickly the machines wear and how to replace them.",
        closes_with: "Age the parts under radiation. Test whether a spare can take over without interrupting the supply.",
    },
    Gap {
        title: "Joining all parts at once",
        chapter: "Factory",
        evidence: Evidence::Assumed,
        shown: || {
            let line = Factory::demo().with(Method::Line);
            format!(
                "Each of nine hatches sends out three pieces in succession. Three beams meet each layer. Each beam has three sliding shoes that hold the pieces from above. The bottom layer lands first. Its shoes lift and the beams draw back to make room for the next layer. A conveyor takes the product through the sleeve. The line moves at {:.1} metres a second. As the gaps close, the fastest car part reaches about two. With ready parts the film delivers a car every {:.1} seconds. Tests sample the clearances between parts, shoes and beams and compare weight and acceleration with the estimated strength of the grips.",
                line.speed,
                line.stage(0).period
            )
        },
        missing: "The shoes need a supported tray wherever several loose lengths arrive together.",
        closes_with: "A model of one beam with its shoes, with real stiffness and grip, then a way to swap out a bad part without stopping.",
    },
    Gap {
        title: "What the car is made of",
        chapter: "Car",
        evidence: Evidence::Open,
        shown: || {
            format!(
                "We cut the car into blocks and weigh each material from its density and how much of the block it fills. The weight changes with the design. For supply and energy estimates we use {CAR:.0} kilograms of carbon per car."
            )
        },
        missing: "The mills are designed for diamond. Nobody has a recipe for building wires, tyres, motors, batteries or computers atom by atom. Ordinary ones would do on paper: a 550 kilogram car could run on a 20 kilowatt motor and an 8 kilowatt-hour battery.",
        closes_with: "Tools and recipes for graphite-like and rubber-like carbon. A real design for each functional block. Structural analysis of the block lattice, with its joints. And a lighter car.",
    },
    Gap {
        title: "Taking the first blow",
        chapter: "Car",
        evidence: Evidence::Open,
        shown: || {
            use crash::{BRAKE, LADEN, SPEED};
            let [_, left] = BRAKE.offset_hit(LADEN, SPEED, crash::YAW);
            let (_, stepped) = BRAKE.stepped_hit(crash::OFFSET);
            format!(
                "The film leaves out the crash brake. We propose {:.0} tubes sliding through collars at {:.0} megapascals of pressure. Together they weigh {:.0} kilograms. For a {:.0} kilogram car with passengers and brake, a straight stop from {:.0} kilometres an hour takes {:.0} centimetres at a friction coefficient of {}. Allow {:.2} metres of travel so even six tubes can absorb the energy in a straight slide. We size the travel for friction of {} and the body for {}. A blow to one side turns the car. Of the original {:.0} kilojoules, {:.1} remain in motion. If the second bank hits a wall {:.0} centimetres farther back, about {:.0} joules remain.",
                BRAKE.tubes,
                BRAKE.pressure / 1e6,
                BRAKE.mass(),
                LADEN,
                SPEED * 3.6,
                BRAKE.slides(LADEN, SPEED) * 100.0,
                BRAKE.friction,
                BRAKE.way,
                crash::LOW,
                crash::HIGH,
                crash::energy(LADEN, SPEED) / 1e3,
                left / 1e3,
                crash::OFFSET * 100.0,
                stepped
            )
        },
        missing: "Both estimates hold the distance from each force to the centre line fixed. We need space for the brake and a crash model that follows the turning car, its mounts and its passengers.",
        closes_with: "Drive a tube through a collar at crash speed. Measure the friction and test a blow to one side.",
    },
    Gap {
        title: "What a chip is made of",
        chapter: "Car",
        evidence: Evidence::Open,
        shown: || {
            "Instead of a car, you can have the factory build a chip for artificial intelligence: 24 tiles that compute, eight stacks of memory, wires, and a body of diamond that spreads the heat. It resembles such modules in general, and no particular one.".into()
        },
        missing: "Only the body is made of what our mills lay. The tiles, the memory and the wires have a place, a weight and a colour, but no design. Carbon and hydrogen alone may be enough for them. Ribbons of graphene a few atoms wide can switch, and one with a special pattern at its edges conducts like a metal, as a laboratory in Berkeley has shown (Rizzo et al., arXiv:1911.00601). Diamond insulates. Transistors with such ribbons exist, but as far as we found, none is made of carbon alone. Our mills have no tools for ribbons. How fast such a chip would be, and how much heat it would make, nobody can say before one switch of it is designed.",
        closes_with: "One switch of ribbons between two wires of ribbons: first in accurate calculations, then in a laboratory. Then tools that lay ribbons on diamond.",
    },
    Gap {
        title: "Blocks that snap together",
        chapter: "Microblocks",
        evidence: Evidence::Simulated,
        shown: || {
            "Two diamond nanoblocks, released half a nanometre apart, pull each other in. It worked in 8 of 8 simulated runs, and in the end, all chemical bonds were as before.".into()
        },
        missing: "The blocks faced each other from the start. Our model overestimates the pull, by up to three times, and its blocks are six-sided, not cubes. Real faces must be clean, flat and aligned: one stray particle spoils a joint. And only small parts slide into place by themselves. Friction stops that at a few microns, so nearly all of our arms have to place their parts exactly.",
        closes_with: "Measure how firmly two surfaces a few microns across stick together. Make them flat to within an atom and cap their exposed bonds.",
    },
    Gap {
        title: "A car that holds together",
        chapter: "Microblocks",
        evidence: Evidence::Calculated,
        shown: || {
            format!(
                "The frame uses {:.0} mm struts and the skin uses crossed strips at {:.0} mm spacing. With a millimetre cut and a factor of 1.5 on seven loads, we need {:.2} joules per square metre at a one micrometre flaw. Pairing two sites in three gives at most {:.2}.",
                crate::material::MEMBER * 1e3,
                crate::material::STRIP * 1e3,
                latch::required_energy(),
                latch::grown_face(1.).energy
            )
        },
        missing: "A nine millimetre slit takes the strip stress to 3.76 gigapascals against 1.38 available. A replaceable shield must stop the damage short of the load path.",
        closes_with: "Strike a guarded window rim at five joules and load the damaged panel.",
    },
    Gap {
        title: "The last press",
        chapter: "Microblocks",
        evidence: Evidence::Open,
        shown: || {
            format!(
                "Takers clear both faces in vacuum. A full first press removes {:.0} hydrogens. At the last press attraction reaches about {:.1} nanometres. Even with a push, stretching the ends by {:.0} nanometres spends the spare bond energy.",
                latch::takers(0),
                latch::capture() * 1e9,
                latch::mismatch() * 1e9
            )
        },
        missing: "A metre of diamond changes length by that much in about 0.05 degrees. We need to measure what a twisted seam holds and keep water out until it closes.",
        closes_with: "Map the gaps, press two trusses at different angles and split the seam from an edge.",
    },
    Gap {
        title: "Works that make the blocks",
        chapter: "Microblocks",
        evidence: Evidence::Assumed,
        shown: || {
            "Behind the stockroom, three more stages use moving beams to bring the pieces together. Pushers send the finished blocks on. The last chambers are about 150 nanometres long. If the two halves of a beam lock together as stiffly as one bar, we calculate that heat shakes it by less than an atom’s width.".into()
        },
        missing: "The press needs tests for stiffness and grip. We also need to show that a shoe can release a part without pulling it out of place.",
        closes_with: "Molecular dynamics of one beam, with real walls and a real grip.",
    },
    Gap {
        title: "Scrap",
        chapter: "Microblocks",
        evidence: Evidence::Assumed,
        shown: || {
            format!(
                "A row of needles checks each new layer. If a needle jumps, a flag goes up beside the block. At the end of the belt, clamps lift out flagged blocks and lower spares into their places. Scrap goes to the oven in one lane. Spares arrive in another. Tests check the timing of the lanes and the gates. Two pieces of {:.0} layers collide in the space drawn for {:.0}. Put the gates of three belts one after another so only one belt needs an extra level at any point. Four loaded levels then fit in three storeys with {:.1} nanometres to spare.",
                mill::MAX_LAYERS,
                mill::LAYERS,
                mill::GALLERY_CLEARANCE * 1e9
            )
        },
        missing: "The film rejects two blocks in 108, five places apart. The model allows another two percent loss across the presses, since a late defect costs the whole piece.",
        closes_with: "Error rates from the first hundred placements on diamond. A tool that checks each pair and takes a wrong one off. Smaller blocks, of which fewer are spoilt.",
    },
    Gap {
        title: "A stockroom that is big enough",
        chapter: "Microblocks",
        evidence: Evidence::Assumed,
        shown: || {
            let line = Line::demo();
            let total = DAILY.arms;
            format!(
                "The shelves behind the hatches average {} metres deep. Together they hold blocks for {} cars. But demand varies across the shape of the car. For two cars the busiest shelf needs {:.1} metres of blocks. At equal depths the first missing batch comes {:.1} seconds into the film cycle. With room for only one order the first miss comes at {:.1} seconds and {:.0} percent of shelves run short. The mills work at the same rate everywhere. For fresh orders we allow the arms to carry about {:.0} percent of the new blocks up through the rooms and down to another shelf. That adds {:.0} seconds to the {:.0} seconds of assembly for a car made entirely from new blocks, giving {:.0} seconds in all.",
                store::DEEP,
                store::CARS,
                store::CARS * shelves::deepest(),
                shelves::order(store::DEEP).first.unwrap(),
                shelves::order(store::DEPTH).first.unwrap(),
                100.0 * shelves::order(store::DEPTH).empty,
                50.0 * shelves::evening_out(),
                total - line.arms,
                line.arms,
                total
            )
        },
        missing: "Size each shelf for its own orders. The film draws equal shelves, shows only their ends in detail and leaves out the transfers. The outside view also leaves out the depth of the stockroom. Another product needs a different order of blocks. We have no machine to sort them.",
        closes_with: "Route new orders through the arms with a time and a place for every transfer.",
    },
    Gap {
        title: "Taking parts off the body",
        chapter: "Recycling",
        evidence: Evidence::Calculated,
        shown: || {
            format!(
                "Undo {} fasteners from the outside or the cabin. At the proposed speed that takes at least {} drivers in the film and {} at the stock clock.",
                crate::body::SCREWS,
                crate::body::drivers(GARAGE_PERIOD),
                crate::body::drivers(Factory::stocked().stage(0).period)
            )
        },
        missing: "One brake screw can put 42 kilonewtons into the frame. We need to spread that over about 450 nodes and leave room for a driver.",
        closes_with: "Remove and refit a wheel, a battery and a brake bank on a loaded frame.",
    },
    Gap {
        title: "Whole bodies and parts on the shelf",
        chapter: "Recycling",
        evidence: Evidence::Assumed,
        shown: || {
            format!(
                "We keep a sound shell intact. It weighs {:.0} kilograms. Each part needs its own matching spare. The oven takes crushed rejects.",
                crate::body::SHELL
            )
        },
        missing: "A surface check misses buried cracks. Losing one shell costs the whole shell.",
        closes_with: "Hide a damaged strut, test the body and measure how long a spare takes to arrive.",
    },
    Gap {
        title: "Turning crushed parts into gas",
        chapter: "Recycling",
        evidence: Evidence::Assumed,
        shown: || {
            let kg = CAR * (1.0 - recycle::Recycler::default().reuse());
            let oven = recycle::furnace(kg / DAY);
            let gas = recycle::Recycler::default().gases(kg);
            format!(
                "In oxygen at {:.0} °C a carbon atom leaves as carbon monoxide. A second oxygen atom makes carbon dioxide. Water and electricity can turn that gas back into acetylene, with oxygen to spare. Extrapolating the measured height loss in air gives {:.0} nanometres an hour per face if two faces share the loss. A grain 300 nanometres across takes {:.0} minutes. How much these times spread in oxygen, nobody has measured. At one quarter solid packing the trays hold {:.3} of a car by mass. One cold rack holds another order. We stop accepting returns when there is no room. We allow a second batch time for conversion and sorting. The film shows a lock for one block at a time, a lining of two millimetres, ten centimetres of insulation, and one sapphire window, five centimetres square and as thick. Without what leaks through openings and supports, all six sides of such an oven lose {:.2} kilowatts at a skin temperature of 75 °C. Burning {kg:.0} kilograms of grown pieces daily gives {:.2} kilowatts from carbon alone. The oven consumes {:.2} kilograms of oxygen and makes {:.2} kilograms of water. To replace the blocks, add {:.2} kilograms of carbon dioxide. Synthesis takes {:.2} kilograms of water and makes {:.2} kilograms of oxygen.",
                recycle::OVEN - 273.15,
                recycle::burns(recycle::OVEN) * 3.6e12,
                stock::in_oven() * DAY / 60.0,
                stock::capacity(),
                oven.wall / 1e3,
                (oven.wall + oven.cooler - oven.heater) / 1e3,
                gas.oxygen[0],
                gas.water[1],
                gas.dioxide[0],
                gas.water[0],
                gas.oxygen[1]
            )
        },
        missing: "We count the neighbours left after oxygen opens surface bonds. An atom on a flat face may have as few neighbours as one on an edge. We cannot tell which leaves first. Measure the rate in oxygen and heat loss through the locks, window and hot gas. Remove excess heat or supply any shortfall electrically.",
        closes_with: "Burn diamond grains a few hundred nanometres wide in oxygen. Weigh what remains every few minutes.",
    },
    Gap {
        title: "Reuse without wear",
        chapter: "Recycling",
        evidence: Evidence::Assumed,
        shown: || {
            let recycler = recycle::Recycler::default();
            let gases = recycler.gases(1.0);
            let solid =
                crate::MaterialId::Frame.get().fill * crate::BuildPlan::block_volume(&Factory::demo()) * 15.0;
            format!(
                "We assume that {:.0}% of the mass comes back in usable parts and bodies. In fifteen years one radiation estimate gives a lost hydrogen per {:.0} frame blocks and a displaced atom per {:.0}. To lose at most two percent of the heavier motor blocks, radiation must leave fewer than {:.4} damaging events per hundred electronvolts. Assume we capture {:.0}% of the carbon dioxide. After sorting, {:.1}% of the burnt carbon reaches the mills. Replacing the rejects takes about {:.1}% of the electricity of a new carbon product at a car a day.",
                recycle::Recycler::default().reuse() * 100.0,
                (solid * wear::BREAKS).recip(),
                (solid * wear::OUT_OF_PLACE).recip(),
                wear::limit(wear::motor_mass()),
                recycler.recovered * 100.0,
                100.0 * gases.recovered / gases.solid[0],
                100.0 * Source::Used.electricity(CAR) / Source::New.electricity(CAR)
            )
        },
        missing: "We do not know when a missing hydrogen counts as damage. Wear and dirt can also spoil a block.",
        closes_with: "Ageing diamond faces with gamma rays: millions of years of them in a day. Neutrons, which knock out most of the atoms, take a trial of their own.",
    },
    Gap {
        title: "Purifying the feedstock",
        chapter: "Molecules",
        evidence: Evidence::Assumed,
        shown: || {
            let [feed, dirt, visits] = mill::SORTER.balance(mill::STAGES);
            format!(
                "Outside the mill we assume {} stages. Each passes three quarters of the acetylene and cuts the odds of dirt fiftyfold against its rejects. Returning rejects one stage gives {feed:.2} molecules in and {visits:.1} passes per molecule delivered. One percent dirt falls to {:.3} parts per trillion.",
                mill::STAGES,
                dirt * 1e12
            )
        },
        missing: "A loaded head is still in the gas. Water or oxygen may damage it. Even gas that slips in after sorting can harm every batch. We assume that rejected strips can be repaired and their carbon recovered.",
        closes_with: "Measure each impurity through the whole dose, including gas left after heating.",
    },
    Gap {
        title: "Loading the printing strip",
        chapter: "Molecules",
        evidence: Evidence::Open,
        shown: || {
            let [pass, bad] = supply::loading(supply::DOSE);
            format!(
                "Each head catches its own molecule. Assume {:.0}% of hits stick in {:.0} milliseconds at {} pascals. Allow {:.1}% of heads with hydrogen left and {:.1}% with a wrong load. If one fault in a million passes inspection, {:.2}% of strips pass and about {:.1} heads per billion arrive faulty, including dirt.",
                supply::STICK * 100.,
                supply::FILL * 1e3,
                supply::DOSE,
                exhaust::RESIDUE * 100.,
                supply::WRONG * 100.,
                pass * 100.,
                bad * 1e9
            )
        },
        missing: "Every one of these shares is assumed, none is measured. In 96 short simulated encounters no ring formed. Sixty molecules left and 36 were still undecided. A molecule that splits on the germanium binds more firmly than the ring we want, so heat cannot sort them. Equal masses can hide different bonds. A bare head can damage a taker.",
        closes_with: "Test the check blind on known faults. Print a row with checked heads and inspect the row and the takers.",
    },
    Gap {
        title: "Printing on a drum",
        chapter: "Molecules",
        evidence: Evidence::Calculated,
        shown: || {
            format!(
                "A short strip carries nine heads in a row. The drum supports each one from behind. Two guides serve four mills. At {:.0} millimetres a second, {:.1}% of their capacity is needed on a full beat. A continuous strip two nanometres thick would stretch about a third around the drum.",
                exhaust::PASSAGE.speed * 1e3,
                100. * DAILY.traffic
            )
        },
        missing: "The thin head misses its row about once in a hundred thousand attempts in the vibration estimate. A wider base looks stiff enough. A tilt of twelve degrees across the whole strip would put the outer heads nearly a nanometre out of line. Each head needs its own seat that can tilt and lock. The stops, moving guides and passage past the takers need testing.",
        closes_with: "Seat strips repeatedly within a tenth of a bond length. Measure drag, side motion and the damage from a jam.",
    },
    Gap {
        title: "Handling acetylene",
        chapter: "Molecules",
        evidence: Evidence::Assumed,
        shown: || {
            "Admit acetylene only to the cool, closed lock. Pump it away before opening the way to the mill. The diamond groove binds by only 0.039 electronvolts. A gas room on the drum leaks over 5,000 times too much through the turning door. A chain with long traps takes about 21 walls.".into()
        },
        missing: "A dilute lock still needs isolation from the supply. A jam could open a way to the mill.",
        closes_with: "Test isolation on loss of power and assess ignition along the whole supply.",
    },
    Gap {
        title: "Molecular machine parts",
        chapter: "Molecules",
        evidence: Evidence::Assumed,
        shown: || {
            "Wheels, drums and strips cut out of single crystals of diamond. Where two atoms of the surface would put their hydrogens into the same place, they pair up instead, as on real diamond. Then the outer half nanometre relaxes, in the force field of our simulations. Every carbon atom has four bonds, and no two hydrogens are closer to each other than 0.16 nanometres. The strip backing and its stops still need an atomic design.".into()
        },
        missing: "Walls, floors and belts show the pattern of an ideal crystal, and are not relaxed. A force field only finds the nearest shape that holds, and there may be better ones. The head needs a moving support. With nine heads pulling at three nanonewtons each, a solid core supported at its ends bends by about 0.44 nanometres in a beam estimate. A support every three heads brings that down to 0.006. The supports have to stay out of the way of the strip.",
        closes_with: "Check the shape of the supports through a turn. Measure the displacement at each tip under load.",
    },
    Gap {
        title: "Adding atoms with a tool",
        chapter: "Bonding",
        evidence: Evidence::Simulated,
        shown: || {
            "A tool lays two carbon atoms into the gap between two pairs, in a groove of diamond that has been cleared, beside a finished row. The film shows our calculation of it in the mill, where it belongs. On the flat face of diamond, one tool can pull a hydrogen off, and another can leave two carbon atoms in its place: each step works in 24 of 24 selected runs at room temperature, in a simplified model without the real atoms of the tool. But beside a finished row, none of 41 pairs bonds there as it should. That is why the factory builds on the ridged face.".into()
        },
        missing: "The runs on the flat face use a force field, which only approximates quantum mechanics. It makes it 0.8 to 1.0 eV too hard for a hydrogen to pass from one atom to another. With that put right, both steps still work in 24 of 24 runs. The tools are aligned perfectly, and a carbon atom, with its bond made as long and as soft as that of germanium, stands in for it. They move at 50 m/s, far faster than real ones. That leaves unwanted reactions, which take time, no chance to show up. With 24 runs, a failure rate of up to about 12 % could go unseen.",
        closes_with: "Quantum-chemistry checks of each step, then experiments on diamond.",
    },
    Gap {
        title: "An empty space for bare diamond",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: || {
            format!(
                "A row stays bare until it is complete. Allow {:.2} stray molecules per second per mill. With {:.0} volume changes for each gas and a {:.3} electronvolt hold, the busiest guide delivers about {:.3} per second to each mill.",
                DAILY.stray,
                exhaust::CHANGES,
                exhaust::BINDING / EV,
                supply::capacity() * exhaust::escaped(0.)
            )
        },
        missing: "The hold is an estimate for an isolated head. Gas on the backing, leaks around doors and a strip stalled in a warm mill can use up the margin.",
        closes_with: "Pass loaded strips over clean diamond. Count molecules left behind after normal trips and stops.",
    },
    Gap {
        title: "Growing a whole block",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: || {
            let missed = mill::mistakes_allowed(mill::MAX_PAIRS) / mill::STEPS_PER_PAIR;
            let barrier = mill::overcome(between_drums(), missed, MILLS_AT[1]) / EV;
            format!(
                "A belt about {:.1} millimetres long carries blocks past machines that each do one job on every tile. Wheels clear a groove of hydrogen, drums lay carbon pairs and more wheels cover the new row. Each layer has 198 tool positions. Some are idle at the edges. The film shows {:.0} layers. The tallest piece needs {:.0} layers, a belt {:.3} millimetres long and room for {:.0} pairs. Three drums show successive landings calculated with one tool on the same repeating piece of diamond (close_row.xyz). Ten takers clear a groove. The tool places pairs at sites 0 and 2, then fills site 1. Three new bonds form on the last press. The fourth closes on the first lift, in the same sampled step as the last contact with germanium breaks. No spring guides a carbon. The calculation tracks 275 numbered atoms and solves only the groups in contact. At one car a day the next drum arrives in {:.2} milliseconds. To close a bond in time at 75 °C as often as we need, the barrier must be below {barrier:.2} electronvolts.",
                mill::BELT * 1e3,
                mill::LAYERS,
                mill::MAX_LAYERS,
                mill::LONG_BELT * 1e3,
                mill::MAX_PAIRS,
                between_drums() * 1e3
            )
        },
        missing: "That calculation leaves out heat. When the atoms shake as they do at 75 °C, a tool put the pair into the gap correctly in 1 of 15 trials. In the others the pair took hold of a neighbour too early, or stayed tied to the germanium. Beside only one neighbour, 1 of 12 pairs landed in its place, and its open side then took hold of the next bare site. With hydrogen on that site, none of 12 did. These trials use a learned force field, and the tool moves millions of times too fast. So they show what can go wrong, not how often it would. Even without heat the aim is critical. Of eight small changes, by 0.01 nanometres or one degree, four leave a bond open. Of eight ways down into the gap, one works. The tool must turn back early to stay below three nanonewtons. Then the three landings take 2.40, 2.66 and 2.73, each calculated by itself. Six pictures of the last landing were checked with a more accurate method, r²SCAN. They show a rise of 0.26 electronvolts before contact. Energies still change by up to 0.9 electronvolts with the size of the piece, so this number may move. Two of five places remain bare. No calculation has yet laid and covered a whole row, gone on to the next, or finished an end or an underside. A row has to stay bare until it is complete, for hydrogen on a pair reaches into the gap beside it and keeps the next one out. But a face that is bare all over does not hold: bonds below it open by themselves. The ends of the blocks lean, four layers out and four back. Those slopes are natural faces of diamond, and one hydrogen for each atom closes them. At the tips, some atoms take two. At the bottom of each notch, two rows of atoms face each other so closely that they bond to each other, by the learned force field, 0.16 to 0.17 nanometres apart. Each of these places was calculated by itself, but not yet a whole end. At the end of the belt, the film also makes every block up to 0.07 nanometres thicker or thinner, so that it fits its place in the product exactly. A real block can only be a whole number of layers thick, so the sizes of products would have to follow that.",
        closes_with: "Find a way to lay a pair with heat that ends right every time. Perhaps in rows without gaps, with every next place covered until it is needed. Then a whole row with its clearing and covering, the next row, and an end that turns out and back. Then a scanning probe.",
    },
    Gap {
        title: "The very first layer",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: || {
            let caps = mill::CAPS;
            format!(
                "An uncut piece with {:.0} layers has {:.0} carbon atoms. We count {:.0} hydrogens on the sides and {:.0} on the slopes. The slopes include {:.0} on tips that take two. Bonds across the notches need none. The top takes {:.0} and the torn underside needs as many. That leaves {:.0} on the block and {:.0} hydrogen molecules to pump away.",
                mill::LAYERS,
                2.0 * mill::BLOCK_PAIRS,
                caps.sides,
                caps.ends,
                caps.tips,
                caps.face,
                caps.total(),
                mill::SURPLUS * mill::BLOCK_PAIRS
            )
        },
        missing: "The count assumes a solid piece. We still need to reach the underside with hydrogen. The proposed rail has bare ridges 1.4 nanometres apart. Rows growing out from them meet after four layers. We checked that each pair has support in the drawing. Twice a small simulated piece came off three ridges without taking rail atoms with it. At a growing edge an open bond can grab the next support too soon. Leaving hydrogen on the edge until the next pair stands on its own avoids this in a calculation without heat. Removing that hydrogen lets the row join the pair over a rise of 0.24 electronvolts and a drop of 1.4. The wrong bond costs about as little. A tip holding one atom 0.06 nanometres aside blocked it in that model.",
        closes_with: "Grow an edge with heat. Release the piece, cover the underside and use the same rail again. Show how to make the first rail.",
    },
    Gap {
        title: "Getting tools ready again",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: || {
            "The strip seats at the third beat. Two wheels take the hydrogens at beats four and a half and six and a half. The head lays its pair at beat nine. The strip leaves the drum and collects spare hydrogen in pairs. Local carriers supply the caps. Some heads leave bare to take hydrogen from the presses.".into()
        },
        missing: "No calculation has yet closed the round of a taker. Pulling the helper off again takes about 5.9 nanonewtons with one atom of germanium and 4.4 with one of bismuth. Held by two carbon legs, a bismuth atom should let go below three, for heat then has only 0.2 to 0.3 electronvolts left to climb. But a leg could open over 1.05 or 1.23 electronvolts, depending on the method, and 1.09 would be safe. Gas and light might free the takers without any pull. The slab test loads the head with a smooth wall, but printing needs the same ring without that push. In the gap the head comes free on the first lift without heat. With heat it often keeps its pair. Returning the second hydrogen may require a change of spin.",
        closes_with: "Follow one head through the lock, both takers, placement, hydrogen return and the next load. Measure peak handle force and check for a lone hydrogen.",
    },
    Gap {
        title: "Getting hydrogen out",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: || {
            format!(
                "The block keeps {:.2}% of the incoming hydrogen. The rest rides out on the same heads. Bake at {:.0} kelvin for {:.0} milliseconds. A rate measured on germanium and extrapolated to these heads leaves {:.2} parts per million covered after cooling. Each head faces {:.1} million cycles a year.",
                100. * (1. - mill::SURPLUS),
                exhaust::HOT,
                1e3 * exhaust::HOLD,
                exhaust::cycle(4096)[0] * 1e6,
                exhaust::CYCLES / 1e6
            )
        },
        missing: "Hydrogen may bind differently to the two atoms in the head. Its carbon cage may lose hydrogen. Germanium may move. Heating a damaged load may leave carbon.",
        closes_with: "Cycle the actual heads. Count missing neighbours, lingering gas and repairs. Check that heads left bare for the presses collect their two hydrogens on the way back.",
    },
    Gap {
        title: "Carbon placed by a tool, in a laboratory",
        chapter: "Bonding",
        evidence: Evidence::Demonstrated,
        shown: || {
            "The tool copies a real idea. In 2026 a laboratory reported moving pairs of carbon atoms, one pair at a time, with a molecular tool that holds them by a germanium atom. On sites made ready for it, each step worked 84 to 97 % of the time (Cowie et al., arXiv:2605.27250). The same laboratory pulled single hydrogen atoms off silicon, and hit the intended one 41 of 52 times (arXiv:2512.24431).".into()
        },
        missing: "That was on silicon, not diamond, at 4 kelvin. On bare silicon it worked about half the time (107 of 197, arXiv:2606.13876). It is a preprint from one company, not yet confirmed by others. As far as we know, nobody has yet placed carbon on diamond with a tool.",
        closes_with: "Repeat the experiment in a second laboratory. Then try it on diamond.",
    },
    Gap {
        title: "Doing it ten million times a second",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: || {
            format!(
                "The book suggests ten million steps a second for each tool. At one car a day a drum turns about {:.0} times a second. It offers {:.0} places for strips each second. One head can come round about {:.2} times a second.",
                DAILY.tools,
                DAILY.tools * mill::TOOLS_AROUND,
                exhaust::CIRCUIT.recip()
            )
        },
        missing: "Even this lower rate is beyond what a scanning probe has shown for repeated placement on diamond.",
        closes_with: "Stiff, parallel molecular mechanisms in place of single scanning-probe tips.",
    },
    Gap {
        title: "The first step on the way there",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: || {
            // Merkle (2026), https://arxiv.org/abs/2612.32718, proposed output and input power.
            let per_kg = 325e3 * DAY / 100e-6;
            format!(
                "One proposal for a first factory aims at 100 milligrams a day for 325 kilowatts, using blocks of up to 1,000 atoms (Merkle, 2026, arXiv:2612.32718). Per kilogram that is about {:.2} million times our estimate of purchased electricity for new carbon blocks.",
                per_kg / Source::New.electricity(1.0) / 1e6
            )
        },
        missing: "Both are designs on paper. The energy comparison depends on how reliably the tools can work and how many can work together.",
        closes_with: "The first five milestones of our roadmap. None of them needs a factory.",
    },
    Gap {
        title: "Almost never making a mistake",
        chapter: "Bonding",
        evidence: Evidence::Open,
        shown: || {
            let pair = mill::mistakes_allowed(mill::MAX_PAIRS);
            let step = pair / mill::STEPS_PER_PAIR;
            format!(
                "For half the largest pieces to pass, allow one mistake in about {:.0} pairs. Share that risk among unwanted reactions, bad aim, idle tools, bad loads, impurities and stray gas. Each gets one chance in {:.2} million per pair. Spread over {:.0} steps, that is one in {:.0} million per step. At {:.0} °C an unwanted reaction needs an extra {:.3} electronvolts. A tool allowed to miss by {:.3} nanometres needs a stiffness of {:.2} newtons per metre.",
                (pair * mill::KINDS_OF_MISTAKES).recip(),
                pair.recip() / 1e6,
                mill::STEPS_PER_PAIR,
                step.recip() / 1e6,
                MILLS_AT[1] - 273.15,
                thermal_energy(MILLS_AT[1]) * step.recip().ln() / EV,
                mill::HALFWAY * 1e9,
                mill::stiffness_for(step, mill::HALFWAY)
            )
        },
        missing: "That is a target. How likely a whole round is to work, and so a whole block, is not known. The thin hydrogen tools fall short. A smaller target, errors that happen together or a tool torn off its mounting could spoil many more pieces.",
        closes_with: "Quantum chemistry of every step and its side reactions, then error rates measured over long sequences.",
    },
    Gap {
        title: "Energy per kilogram",
        chapter: "Energy",
        evidence: Evidence::Assumed,
        shown: || {
            let work = energy::HEAT - energy::REACTION;
            format!(
                "We estimate that each kilogram of carbon laid gives off {:.1} megajoules. The reaction supplies {:.1}. The mill uses {:.3} taker releases per carbon pair. Preparing the seams adds {:.2} megajoules per kilogram to the drive. The drive takes {:.1}, the locks {:.1} and sorting {:.1}. The lock bill includes {:.1} to free the gas and {:.2} to heat the strips. Purchased work for these steps is {:.2} times the book’s comparison with coal at {:.0} megajoules per kilogram. If springs return half the drive work, {:.0} megajoules of heat remain.",
                energy::HEAT / 1e6,
                energy::REACTION / 1e6,
                energy::FREED,
                energy::PRESS / 1e6,
                energy::DRIVE / 1e6,
                energy::EXHAUST / 1e6,
                energy::SORTING / 1e6,
                carbon::RELEASED * exhaust::GRIP / supply::CARBON / 1e6,
                exhaust::SENSIBLE / 1e6,
                work / energy::BOOK,
                energy::BOOK / 1e6,
                energy::SPARING / 1e6
            )
        },
        missing: "For the three landings we count positive work at the handle, including its tilt. For each taker we add rises in energy while the drive moves the same atoms. We allow 4.8 electronvolts per pull. The cost of closing the last bonds and the heat of surface reactions need measurement. We need forces along the whole path to check the work. We allow one electronvolt per hydrogen molecule leaving germanium and assume that opposite flows return nine tenths of the heat of warming the strips. We allow one electronvolt to seat each head. With the assumed friction, a flat slide would take over ten thousand. Rolling guides with tiny contacts at the edges and one percent slip take about four. They must shed this heat all the way to the mill. The barrier to release sets the speed. Measure the heat separately. Scrap, making acetylene, water pumps, fans and construction cost extra.",
        closes_with: "A complete, step-by-step reaction sequence with computed energies.",
    },
    Gap {
        title: "A twin of the line",
        chapter: "Energy",
        evidence: Evidence::Assumed,
        shown: || {
            let line = Line::demo();
            let gas = line.feed(*DAILY);
            format!(
                "Assume {:.1} mistakes from heat per billion pairs at room temperature. With {:.0}% more wall the model gives {:.3} new cars a day if every bond closes in time. At one a day the drums turn {:.0} times a second while moving. The estimated reject rate is {:.2}%. Including rejects, make or buy {:.1} kilograms of acetylene per day. The sorter sends {:.1} kilograms back between stages, counting repeated passes. It discards {:.1} and delivers {:.1}. The pieces keep {:.2} kilograms of hydrogen and release {:.2}.",
                line.mistakes * 1e9,
                (line.walls - 1.) * 100.,
                line.bottleneck().1,
                DAILY.tools,
                DAILY.scrap * 100.0,
                gas.raw,
                gas.returned,
                gas.purge,
                gas.delivered,
                gas.solid[1],
                gas.hydrogen
            )
        },
        missing: "The wall prices all materials as grown diamond. The tested tools miss the bonding deadline, so we cannot count on this output.",
        closes_with: "Measure the error rates. Forecast a day on a small line before switching it on, then check the gauges against the forecast.",
    },
    Gap {
        title: "What a car would cost",
        chapter: "Energy",
        evidence: Evidence::Assumed,
        shown: || {
            let [power, gas] = energy::price(CAR);
            let recovered = (energy::HEAT - energy::SPARING) / energy::EnergyLedger::demo().total();
            format!(
                "The book compares the price of a car to a good dinner. At the assumed prices, {CAR:.0} kilograms of new carbon blocks take about {power:.0} dollars of electricity and {gas:.0} dollars of acetylene, including gas discarded during sorting. Returning half the drive work would cut the electricity bill to about {:.0} dollars.",
                power * (1.0 - recovered)
            )
        },
        missing: "That leaves out scrap, cooling equipment, construction and labour. The colder proposal in the engineering plan adds electricity for refrigeration.",
        closes_with: "The same experiments that settle the energy, and a lighter design.",
    },
    Gap {
        title: "Getting rid of the heat",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: || {
            let [_, h, w] = Factory::demo().chamber;
            let line = Line::demo();
            let kg = line.feed(*DAILY).solid[0];
            let peak = line.peak(DAILY.tools);
            let bare = Line { waiting: 0, ..line };
            let hz = DAILY.tools * line.pace(DAILY.scrap) / bare.pace(DAILY.scrap);
            let direct = bare.peak(hz);
            let jacket = heat::Jacket::behind([h, w * line.walls], kg, DAY);
            let channels = heat::Manifold::behind(jacket, w * line.walls);
            let dry = Line::demo().dry(1.0);
            use twin::trip::{BUBBLE, RUN};
            format!(
                "At one car a day the wall carries {:.2} megawatts including scrap. Water flows at {:.0} metres a second for {:.0} millimetres. It enters at 45 °C and leaves at {:.1} °C. Without waiting bays, making up the stops at this reject rate would bring the hottest tip to {:.2} °C. With one waiting set at each press the hottest tip reaches {:.2} °C at the outlet of the slowest channel. We set the speed so even a long run without stops stays below the limit. Supply and return channels are each {:.0} millimetres deep. The estimated variation in flow is {:.1}%. If the water stops, the hottest mill reaches 75 °C in about {:.1} milliseconds. Limit normal running to {RUN} °C. A hexane cell with a sealed space 30 nanometres deep then lifts its lid {:.2} nanometres. Before 75 °C it can lift a one nanometre catch against ten piconewtons.",
                heat::WALL * kg / DAY / 1e6,
                jacket.speed,
                jacket.length * 1e3,
                DAILY.water[0],
                direct.celsius,
                peak.celsius,
                channels.across[1] * 1e3,
                channels.uneven() * 100.0,
                dry.patience * 1e3,
                BUBBLE.lifts(RUN) * 1e9
            )
        },
        missing: "We treat each column as one thermal mass and spread the work evenly. Test local heating during stops and starts. Measure losses at the junctions. The drive must take its load off the catch. Test how far the lid shakes and how quickly the drive stops.",
        closes_with: "Measure heat from the whole reaction sequence. Stop the water on a cooled test plate and measure the response.",
    },
    Gap {
        title: "How many new cars can the wall supply?",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: || {
            let line = Line::demo();
            let light = twin::stack::LIGHT;
            let faces = exhaust::PASSAGE.share(supply::flux_a_day() * DAY / GARAGE_PERIOD);
            format!(
                "A new car every {GARAGE_PERIOD} seconds would give off {:.2} gigawatts before scrap. Printing strips alone would need {:.1} back walls. Even a {light} kilogram car needs {:.0}. Leave a quarter of the wall for blocks and ignore pipes. At most {:.0} heavy cars a day could pass. The pumps impose a tighter limit. For {CAR:.0} kilograms of grown pieces daily they must draw about {:.0} cubic metres a second at room temperature. Even if they catch three molecules in four, the openings need {:.2} square metres. With a separate pump face and room for pipes and scrap, a stack of plates can supply at most {:.2} new cars a day.",
                heat::load(CAR * carbon::DIAMOND_C, GARAGE_PERIOD) / 1e9,
                faces,
                faces * light / CAR,
                line.rear_limit(),
                exhaust::pumped() * CAR * carbon::DIAMOND_C / DAY,
                exhaust::mouths() * CAR * carbon::DIAMOND_C / DAY,
                line.depth_limit(store::DEEP)
            )
        },
        missing: "No layout here supplies a fresh car every thirty seconds. We need to measure how well the pumps capture hydrogen and how much gets back through the locks.",
        closes_with: "Run a stack of cooled plates with the feed, return and vacuum lines in place. Measure the steady output of good blocks.",
    },
    Gap {
        title: "Using the heat",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: || {
            let hot = DAILY.water[0];
            let uses = heat::Uses::of(Line::demo().feed(*DAILY).solid[0], DAY, hot);
            format!(
                "At one car a day including rejects, the water at the wall could warm about {:.0} homes or distil up to {:.0} cubic metres of water a day. The filters need 3 to 7 megajoules per kilogram of carbon dioxide. The wall supplies about {:.0}. A third option is an engine cooling the water from {:.1} °C to 45 °C against air at 20 °C. At half the ideal efficiency it would give about {:.0} kilowatts.",
                uses.homes,
                uses.water,
                uses.for_carbon / 1e6,
                hot,
                uses.electricity / 1e3
            )
        },
        missing: "These are alternative uses of the same heat. The filters need a heat pump to raise the temperature.",
        closes_with: "The full reaction sequence, and tools that are pulled by the bonds that they make.",
    },
    Gap {
        title: "A power station",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: || {
            let watts = |source: Source| source.watts(CAR / DAY);
            format!(
                "For {CAR:.0} kilograms a day allow about {:.0} kilowatts for reuse, {:.2} megawatts for new carbon blocks with bought acetylene or {:.2} megawatts with carbon from the air. These are averages before scrap, cooling fans and water pumps. The oven needs heat even when no blocks arrive.",
                watts(Source::Used) / 1e3,
                watts(Source::New) / 1e6,
                watts(Source::Air) / 1e6
            )
        },
        missing: "Sun and wind vary. Shelves can bridge a short interruption. To run only a quarter of the time at the same output takes at least four times as many mill walls. Storage, start-up and standby power need a design.",
        closes_with: "A year of weather for one place, and a simulation of mills, shelves and batteries that go with it.",
    },
    Gap {
        title: "Carbon from the air",
        chapter: "Energy",
        evidence: Evidence::Calculated,
        shown: || {
            let air = carbon::FromAir::of(CAR);
            // Use the fan pairs in heat::Cooler at an assumed air speed of at most 10 m/s.
            let [mills, plant] = air.cooling.map(|w| heat::Cooler::default().pairs(w));
            format!(
                "Before mill rejects the filters must catch {:.2} tonnes of carbon dioxide per car, including the gas lost in sorting. A heat pump uses the warm water to heat the filters to 100 °C. A car made of {CAR:.0} kilograms of grown diamond holds the carbon of {:.2} tonnes of carbon dioxide. Making acetylene alone takes at least {:.0} billion joules of work. With half the ideal efficiency for both the heat pump and synthesis, a car takes {:.1} megawatt hours of electricity in all. To hold more carbon than that electricity releases, emissions must stay below {:.0} grams of carbon dioxide per kilowatt hour. Synthesis gives off another {:.2} megawatts at a car a day. For cooling we draw one pair of fans. Allow {mills} pairs for mill equipment and {plant} more for synthesis.",
                air.gases.dioxide[0] / 1e3,
                air.held / 1e3,
                air.least / 1e9,
                air.electricity / KWH / 1e3,
                air.cleanest_needed(),
                air.cooling[1] / 1e6
            )
        },
        missing: "The same sorter handles bought and synthesized gas. Measure conversion, impurities and recovery. The calculation gives no credit for waste gas.",
        closes_with: "A pilot plant that makes a kilogram of clean acetylene from air, water and electricity.",
    },
    Gap {
        title: "Building the first one",
        chapter: "Beyond",
        evidence: Evidence::Open,
        shown: || "A finished factory. A factory is itself one of the products you can choose.".into(),
        missing: "Who makes the first tools? Each head is a small cage of diamond with two atoms of germanium, on a stiff holder, at a known place. The plan needs more than a billion billion of them, all alike. As far as we know, nobody has made and mounted a single one. Our roadmap lists what others have tried, spent and found.",
        closes_with: crate::ladder::RUNGS[0].gate,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gap_says_how_to_close_it() {
        for gap in GAPS {
            assert!(
                !(gap.shown)().is_empty() && !gap.missing.is_empty() && !gap.closes_with.is_empty(),
                "{}",
                gap.title
            );
        }
    }
}
