//! The questions, the experiments, and what others have tried.
//!
//! Ranges and prices come from an audit of this project in December 2026, which read the literature with the aim of
//! proving us wrong. Prices are estimates, not quotes.

use super::{Experiment, Kind, Later, Limit, Precedent, Prior, Question, Reading, Stake};
use crate::strategy::grip::NEEDED;
use Kind::{Bench, CleanRoom, Computed, Probe};
use Limit::{AtLeast, AtMost};
use Prior::{Decades, Plain};
use Stake::{Everything, Redesign, Slower};

/// The highest barrier that acetylene may have to get over, eV: see [`crate::mill::Press`].
pub(super) const LOADING: f64 = 0.87;

/// What has to be known.
pub const QUESTIONS: &[Question] = &[
    // Does the chemistry work at all?
    Question {
        id: "repeatable",
        ask: "Can another laboratory place carbon on silicon, too?",
        unit: "",
        prior: Prior::Yes(0.75),
        limit: Limit::Yes,
        stake: Everything,
        otherwise: "All that is known about placing carbon with a tool comes from one company. If others cannot repeat it, there is nothing to build on.",
        basis: "One group, several papers, one of them peer-reviewed. The chance is our judgement.",
    },
    Question {
        id: "hydrogen-off",
        ask: "Can a tool take a chosen hydrogen atom off diamond?",
        unit: "",
        prior: Prior::Yes(0.6),
        limit: Limit::Yes,
        stake: Everything,
        otherwise: "Diamond is then the wrong material to build with.",
        basis: "Done on silicon at 4 K. On diamond, single hydrogens have been removed with the current of a microscope (Bobrov et al., 2003), but nobody has reported how often it hits the chosen one. A British group spent ten months on diamond, got no more than a few poor images, and went on with silicon.",
    },
    Question {
        id: "carbon-on",
        ask: "Can a tool put carbon on diamond, where we choose?",
        unit: "",
        prior: Prior::Yes(0.55),
        limit: Limit::Yes,
        stake: Everything,
        otherwise: "Diamond is then the wrong material to build with.",
        basis: "Only computed so far, as far as we know. The chance holds if hydrogen can be taken off.",
    },
    // Can it be done without mistakes?
    Question {
        id: "side-reactions",
        ask: "How far ahead of the worst unwanted reaction is the wanted one?",
        unit: "eV",
        prior: Plain([0.15, 0.33, 0.60]),
        limit: AtLeast(0.444),
        stake: Everything,
        otherwise: "More than half of the blocks from the mill have a flaw. Working at 80 kelvin would allow 0.12 eV, but costs three to seven watts of cooling for every watt of heat.",
        basis: "The one complete set of tools on paper asks for 0.40 eV and lists several reactions with less. The closest relative of our own step has 0.33 eV.",
    },
    Question {
        id: "tool-stiffness",
        ask: "How stiff is the tip of the tool?",
        unit: "N/m",
        prior: Decades([4.0, 6.0, 10.0]),
        limit: AtLeast(9.0),
        stake: Redesign,
        otherwise: "Heat shakes the tool on to the wrong atom too often, unless a step still goes well when it is off by more. Tools held by two bonds would be stiffer.",
        basis: "The ridge that lays pairs in the film is stiff enough: 11 in its softest direction, in fast quantum chemistry, and a larger piece of it gives the same. The thin tools that take or give hydrogen are not: 7.3 in our molecular dynamics. The softest one counts.",
    },
    Question {
        id: "tolerance",
        ask: "How far may the tool be off?",
        unit: "Å",
        prior: Plain([0.3, 0.5, 1.0]),
        limit: AtLeast(1.26),
        stake: Redesign,
        otherwise: "Even the stiffest tool of this kind misses too often at room temperature. It takes tools with two bonds, guides, or cold.",
        basis: "What counts is this together with the stiffness: a tool half as stiff has to be allowed to be off by 1.4 times as much. Computed for a related tool: 0.5 to 1.0 for a lone pair of atoms, 0.3 between two others.",
    },
    Question {
        id: "idle-tools",
        ask: "How often is a tool in a state in which it does not react?",
        unit: "per step",
        prior: Decades([1e-12, 1e-7, 8e-4]),
        limit: AtMost(3.5e-8),
        stake: Slower,
        otherwise: "Tools have to wait at each atom until they have calmed down: ten thousand steps a second instead of ten million.",
        basis: "Up to 0.08 % of these tools are in an excited state at room temperature. Nobody has computed how fast they leave it.",
    },
    Question {
        id: "steps-per-pair",
        ask: "How many steps does it take to add two carbon atoms?",
        unit: "steps",
        prior: Decades([6.0, 14.0, 40.0]),
        limit: AtMost(10.0),
        stake: Redesign,
        otherwise: "Each step adds its own mistakes, so more than half of the blocks have a flaw, even with the best steps on paper. Smaller blocks from the mill would help.",
        basis: "Our count of published steps gives about fourteen. A rule of thumb says ten for each atom, and half that with pairs. Our own simulated layer takes 4.8 on the surface, but that leaves out everything that makes tools ready again, and no tool has done all of them yet.",
    },
    Question {
        id: "loading",
        ask: "How high is the barrier to get acetylene on to a tool?",
        unit: "eV",
        prior: Plain([0.5, 0.72, 0.95]),
        limit: AtMost(LOADING),
        stake: Redesign,
        otherwise: "The mill needs another feedstock, or a detour to prepare it.",
        basis: "At most 0.72 for our own tool, along the way that we followed in density functional theory, which is often off by 0.1 or 0.2. Pressed on with one nanonewton, 0.25 is left. For another tool with two germanium atoms, 1.49 has been published.",
    },
    Question {
        id: "empty-pockets",
        ask: "How often does a pocket come round empty?",
        unit: "per turn",
        prior: Decades([1e-4, 3e-3, 5e-2]),
        limit: AtMost(7.0e-3),
        stake: Redesign,
        otherwise: "A missing molecule is a flaw in the block. Even three chances to fill each tool are then too few.",
        basis: "Extrapolated from the best crystal that traps acetylene. Moving pockets have a tenth of a microsecond to fill.",
    },
    Question {
        id: "stray-gas",
        ask: "How often does a stray molecule reach an open tool?",
        unit: "per step",
        prior: Decades([1e-14, 1e-7, 1e-3]),
        limit: AtMost(3.5e-7),
        stake: Redesign,
        otherwise: "Every stray molecule leaves a flaw. The mill needs pumped rooms between the gas and the tools.",
        basis: "Our estimate for the gap beside a roller. Nobody has measured one.",
    },
    Question {
        id: "heat-per-kilogram",
        ask: "How much heat does bonding give off?",
        unit: "MJ/kg",
        prior: Decades([20.0, 70.0, 160.0]),
        limit: AtMost(96.0),
        stake: Slower,
        otherwise: "Water would boil in mills that are packed as closely as we assume. They have to run slower, or be spread out.",
        basis: "Chemistry sets a floor of 9. Published steps add up to 96 if no work is recovered.",
    },
    // Do the parts hold together, and come apart?
    Question {
        id: "tough-joints",
        ask: "How much energy does it take to tear a joint with latches?",
        unit: "J/m²",
        prior: Decades([0.2, 3.0, 100.0]),
        limit: AtLeast(4.3),
        stake: Everything,
        otherwise: "A hard stop runs a crack through the car, from any spot of a millimetre that has not bonded.",
        basis: "Bare faces have 0.09. Solid diamond has about 24, and a hollow block about 7.",
    },
    Question {
        id: "adhesion",
        ask: "How strongly do two clean, flat diamond faces hold each other?",
        unit: "J/m²",
        prior: Decades([0.01, 0.07, 0.25]),
        limit: AtLeast(0.027),
        stake: Redesign,
        otherwise: "Not even everyday loads hold, if a spot of a tenth of a millimetre has not bonded. Every joint then needs latches from the start.",
        basis: "0.09 by theory, 0.14 to 0.27 simulated, 0.004 to 0.06 measured on faces that were not quite flat.",
    },
    Question {
        id: "dirt",
        ask: "How many particles land on a square metre of joint?",
        unit: "per m²",
        prior: Decades([0.3, 100.0, 3000.0]),
        limit: AtMost(1.0),
        stake: Redesign,
        otherwise: "Nearly every large joint has a spot that did not bond. Joints have to bear that, or be opened and closed again.",
        basis: "100 to 1,000 in the best clean rooms. A sealed chamber could do far better, and one with rubbing parts worse.",
    },
    Question {
        id: "seating",
        ask: "How exactly does a part of a millimetre fall into place?",
        unit: "m",
        prior: Decades([1e-8, 3e-7, 2e-6]),
        limit: AtMost(2e-7),
        stake: Redesign,
        otherwise: "The step between two parts stays open, and the next stage inherits it.",
        basis: "0.4 to 1 micron with silicon keys, placed slowly by hand.",
    },
    // Do the machines run?
    Question {
        id: "friction",
        ask: "How hard do sliding diamond faces resist?",
        unit: "Pa",
        prior: Decades([1e4, 1e5, 2e7]),
        limit: AtMost(2.3e5),
        stake: Slower,
        otherwise: "At a car every 30 seconds, friction alone gives off more heat than a film of water can carry away.",
        basis: "15,000 to 30,000 measured with graphite, tens of millions for ordinary hard contacts.",
    },
    Question {
        id: "wear",
        ask: "How far can a part slide before it wears out?",
        unit: "km",
        prior: Decades([1.0, 1e3, 1e6]),
        limit: AtLeast(78.0),
        stake: Everything,
        otherwise: "At a car a day, the factory wears out in less than five years.",
        basis: "Graphite has done 100 km without visible wear. Rubbing silicon parts fail far earlier.",
    },
    Question {
        id: "crystal-rounds",
        ask: "How often can a germanium crystal take hydrogen up and give it off as gas before it is worn?",
        unit: "rounds",
        prior: Decades([1e3, 1e6, 1e10]),
        limit: AtLeast(1.1e8),
        stake: Slower,
        otherwise: "The crystals that take hydrogen out of the mills last less than a year, and have to be replaced or grown afresh.",
        basis: "How fast hydrogen leaves germanium has been measured. How many rounds the crystal bears at 550 degrees, nobody has counted, as far as we know.",
    },
    Question {
        id: "grip",
        ask: "How hard can a gripper hold that can also let go?",
        unit: "Pa",
        prior: Decades([1e4, 1e5, 5e6]),
        limit: AtLeast(NEEDED),
        stake: Redesign,
        otherwise: "Parts are dropped, unless arms move much more slowly or grippers get larger.",
        basis: "A carpet of coated nanotubes holds 20,000 and lets go. By our sums, a hand that latches like the joints would hold 3 million, even with a flaw of a millimetre at its edge.",
    },
    Question {
        id: "motors",
        ask: "How hard can a small electric motor push?",
        unit: "Pa",
        prior: Decades([3e3, 3e4, 1e6]),
        limit: AtLeast(1.1e5),
        stake: Slower,
        otherwise: "Every joint needs gears, and more surfaces that rub.",
        basis: "1,400 to 14,000 measured. Gaps of nanometres in vacuum might allow a million.",
    },
    Question {
        id: "control",
        ask: "How much energy does it take to steer one arm through one movement?",
        unit: "J",
        prior: Decades([1e-14, 2e-11, 2e-9]),
        limit: AtMost(4.6e-13),
        stake: Slower,
        otherwise: "The smallest arms cannot be steered one by one. They have to follow fixed motions, as the works behind them do.",
        basis: "Today's chips need about a billionth of a joule for a closed loop. A fixed motion with one choice could need a hundred thousand times less.",
    },
    Question {
        id: "failures",
        ask: "How often does one of the smallest chambers break?",
        unit: "per year",
        prior: Decades([1e-3, 5e-2, 3.0]),
        limit: AtMost(0.38),
        stake: Redesign,
        otherwise: "Even with one spare in nine and repairs every month, holes in the products add up from stage to stage.",
        basis: "Radiation alone: up to 0.03 for each cubic micron of machinery, by an old estimate. Wear may be worse.",
    },
    Question {
        id: "radiation",
        ask: "How many flaws does radiation leave in a block?",
        unit: "per 100 eV",
        prior: Decades([1e-3, 0.1, 3.0]),
        limit: AtMost(0.26),
        stake: Slower,
        otherwise: "More than 2 % of the heavy blocks have to be made afresh after fifteen years.",
        basis: "An old rule of thumb counts 1.6. Plastics lose about 3 molecules of hydrogen; diamond should do better.",
    },
    Question {
        id: "conduction",
        ask: "How well does heat cross a stack of small parts?",
        unit: "W/(m·K)",
        prior: Decades([0.02, 0.2, 3.0]),
        limit: AtLeast(0.013),
        stake: Slower,
        otherwise: "The far end of the mills gets 100 degrees warmer than the water, even at a car a day.",
        basis: "Faces that only touch conduct 0.1 to 40 megawatts for each square metre and degree.",
    },
];

const fn reading(question: &'static str, error: f64) -> Reading {
    Reading { question, error }
}

/// What one could pay for.
pub const EXPERIMENTS: &[Experiment] = &[
    Experiment {
        id: "stiffness-computed",
        name: "Compute how stiff the tool is",
        how: "Bend every tool sideways with quantum chemistry, with the drum that it hangs on, and then stiffer ones for hydrogen, held by two bonds or three. So far we have done it for the ridge that lays pairs, and that one is stiff enough.",
        kind: Computed,
        readings: &[reading("tool-stiffness", 0.10)],
        chance: 0.95,
        cost: [2e3, 12e3],
        months: [0.5, 2.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "loading-computed",
        name: "Compute how acetylene gets on to the tool",
        how: "Barriers for every molecule that a tool meets: acetylene, what takes its two hydrogens, and a second molecule that attacks. So far we have followed the first of these steps for the tool of the film, and checked it with the usual accuracy. The others need better methods.",
        kind: Computed,
        readings: &[reading("loading", 0.10)],
        chance: 0.95,
        cost: [3e3, 20e3],
        months: [1.0, 3.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "idle-tools-computed",
        name: "Compute how fast an excited tool calms down",
        how: "Quantum chemistry of the excited state, then simulated tools that come down on a surface at 80 to 300 kelvin.",
        kind: Computed,
        readings: &[reading("idle-tools", 1.5)],
        chance: 0.7,
        cost: [20e3, 80e3],
        months: [3.0, 9.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "layer-computed",
        name: "Compute one whole layer of diamond, step by step",
        how: "Every reaction from acetylene to a finished layer: how it begins, ends and meets an edge, and how each tool is made ready again, with all unwanted reactions beside it. Our own trials are a start: they work beside finished rows, and fail at the edges of a block. A second group checks it without seeing the first one's numbers.",
        kind: Computed,
        readings: &[
            reading("side-reactions", 0.10),
            reading("tolerance", 0.12),
            reading("steps-per-pair", 0.15),
            reading("heat-per-kilogram", 0.12),
        ],
        chance: 0.75,
        cost: [300e3, 1.5e6],
        months: [9.0, 18.0],
        needs: &["stiffness-computed", "loading-computed"],
        only_if: None,
    },
    Experiment {
        id: "rare-errors-computed",
        name: "Simulate mistakes that happen once in a billion times",
        how: "Train a fast model on the layer's reactions, then sample rare events with it at the speed of a real machine.",
        kind: Computed,
        readings: &[reading("side-reactions", 0.08), reading("tolerance", 0.10)],
        chance: 0.55,
        cost: [80e3, 300e3],
        months: [8.0, 18.0],
        needs: &["layer-computed"],
        only_if: None,
    },
    Experiment {
        id: "pocket-computed",
        name: "Design a pocket that fills and a seam that holds",
        how: "Molecular dynamics of one pocket and one roller, with acetylene and its usual impurities.",
        kind: Computed,
        readings: &[reading("empty-pockets", 0.7), reading("stray-gas", 2.0)],
        chance: 0.8,
        cost: [20e3, 80e3],
        months: [3.0, 8.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "pocket-measured",
        name: "Measure how full the best acetylene trap gets",
        how: "Gas uptake of a porous crystal, and a search for the pockets that stay empty.",
        kind: Bench,
        readings: &[reading("empty-pockets", 0.6)],
        chance: 0.8,
        cost: [25e3, 100e3],
        months: [4.0, 9.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "seal-measured",
        name: "Measure whether gas creeps through a flat contact",
        how: "Tiny wells with a flat lid pressed on. If gas leaks in, a thin membrane above bulges.",
        kind: CleanRoom,
        readings: &[reading("stray-gas", 1.0)],
        chance: 0.45,
        cost: [150e3, 500e3],
        months: [10.0, 24.0],
        needs: &["pocket-computed"],
        only_if: None,
    },
    Experiment {
        id: "silicon-repeated",
        name: "Place carbon on silicon in a second laboratory",
        how: "100 attempts in a row at places chosen beforehand, scored by people who did not do them. At least 80 have to work. Then thousands more, aimed a little off on purpose.",
        kind: Probe,
        readings: &[reading("repeatable", 0.30), reading("tolerance", 0.15), reading("tool-stiffness", 0.15)],
        chance: 0.85,
        cost: [900e3, 3e6],
        months: [12.0, 24.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "hydrogen-off-diamond",
        name: "Take single hydrogen atoms off diamond",
        how: "100 places chosen beforehand, on three samples, at 77 kelvin or below. At least 90 have to lose just one atom. The first hurdle is a surface that is flat and clean enough to see atoms on.",
        kind: Probe,
        readings: &[reading("hydrogen-off", 0.30)],
        chance: 0.75,
        cost: [1.5e6, 5e6],
        months: [18.0, 30.0],
        needs: &["silicon-repeated"],
        only_if: Some("repeatable"),
    },
    Experiment {
        id: "carbon-on-diamond",
        name: "Put carbon on diamond with a tool",
        how: "100 places chosen beforehand. At least 72 have to hold a pair of carbon atoms afterwards, in each of two laboratories.",
        kind: Probe,
        readings: &[reading("carbon-on", 0.30), reading("tolerance", 0.15)],
        chance: 0.75,
        cost: [2e6, 7e6],
        months: [18.0, 36.0],
        needs: &["hydrogen-off-diamond"],
        only_if: Some("hydrogen-off"),
    },
    Experiment {
        id: "joints-computed",
        name: "Compute how joints tear, at every size",
        how: "Elastic blocks from 3 nanometres to a metre, with plain faces, ridges, hooks and latches, and with spots that have not bonded.",
        kind: Computed,
        readings: &[reading("tough-joints", 0.50)],
        chance: 0.95,
        cost: [5e3, 40e3],
        months: [1.0, 4.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "joints-torn",
        name: "Tear joints with latches",
        how: "Etch ridges, hooks and dovetails into silicon chips, press them together and split them with a blade.",
        kind: CleanRoom,
        readings: &[reading("tough-joints", 0.30)],
        chance: 0.75,
        cost: [50e3, 200e3],
        months: [6.0, 14.0],
        needs: &["joints-computed"],
        only_if: None,
    },
    Experiment {
        id: "faces-split",
        name: "Split two flat faces with a blade",
        how: "Silicon first, then polished diamond with hydrogen on its surface. The length of the crack says how strongly the faces hold.",
        kind: Bench,
        readings: &[reading("adhesion", 0.12)],
        chance: 0.6,
        cost: [60e3, 220e3],
        months: [6.0, 15.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "dirt-counted",
        name: "Count the joints that dirt spoils",
        how: "Close and open wafers hundreds of times in a sealed chamber, first empty, then with something rubbing beside them.",
        kind: Bench,
        readings: &[reading("dirt", 0.30)],
        chance: 0.8,
        cost: [50e3, 180e3],
        months: [5.0, 12.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "seating-measured",
        name: "Drop keyed parts into place",
        how: "Silicon blocks of a millimetre with matching grooves, placed a thousand times by a fast machine, then stacked ten high.",
        kind: Bench,
        readings: &[reading("seating", 0.15)],
        chance: 0.85,
        cost: [30e3, 110e3],
        months: [4.0, 9.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "one-chamber",
        name: "Build one working chamber the size of a matchbox",
        how: "Four small arms put 27 silicon parts together, up to 55 times a second, for 100,000 rounds.",
        kind: CleanRoom,
        readings: &[reading("seating", 0.15), reading("grip", 0.30), reading("motors", 0.30)],
        chance: 0.6,
        cost: [180e3, 600e3],
        months: [12.0, 24.0],
        needs: &["seating-measured"],
        only_if: None,
    },
    Experiment {
        id: "grips-tested",
        name: "Test grips that let go",
        how: "Small hands are pulled off silicon and diamond in vacuum, again and again. Some have rows of hooks that slide shut, like our bolts but a hundred times as large, and others have charged strips.",
        kind: CleanRoom,
        readings: &[reading("grip", 0.12)],
        chance: 0.7,
        cost: [60e3, 200e3],
        months: [6.0, 12.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "crystal-cycled",
        name: "Load and empty a germanium crystal, again and again",
        how: "In vacuum, atoms of hydrogen go on to a clean face of germanium, and heat drives them off as gas, thousands of times. A scanning tunnelling microscope counts what goes wrong: pairs that stay full, hydrogens on their own, and steps of the crystal that have moved.",
        kind: Bench,
        readings: &[reading("crystal-rounds", 0.8)],
        chance: 0.85,
        cost: [60e3, 250e3],
        months: [4.0, 10.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "sliding-marathon",
        name: "Slide for a thousand kilometres",
        how: "Twenty graphite and diamond sliders side by side on a turntable in vacuum, at up to 10 metres a second, until they fail.",
        kind: Bench,
        readings: &[reading("friction", 0.12), reading("wear", 0.40)],
        chance: 0.65,
        cost: [80e3, 280e3],
        months: [8.0, 18.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "motor-tested",
        name: "Test a motor with gaps of 50 nanometres",
        how: "Order electrostatic motors from a foundry, and raise the voltage in vacuum until they spark.",
        kind: CleanRoom,
        readings: &[reading("motors", 0.15)],
        chance: 0.6,
        cost: [60e3, 220e3],
        months: [8.0, 16.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "controller-designed",
        name: "Design the controller of the smallest arm",
        how: "Write the smallest circuit that makes one arm do its movements, with and without feedback, and simulate its size and power.",
        kind: Computed,
        readings: &[reading("control", 0.48)],
        chance: 0.85,
        cost: [10e3, 50e3],
        months: [2.0, 5.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "gamma-aged",
        name: "Age diamond with gamma rays",
        how: "Thousands of years of natural radiation in a day, on powder, flat faces and small resonators. Then count what has changed.",
        kind: Bench,
        readings: &[reading("radiation", 0.30), reading("failures", 0.70)],
        chance: 0.8,
        cost: [40e3, 170e3],
        months: [4.0, 10.0],
        needs: &[],
        only_if: None,
    },
    Experiment {
        id: "stack-heated",
        name: "Send heat through a stack of parts",
        how: "Thin membranes laid on each other, heated by a laser on one side.",
        kind: Bench,
        readings: &[reading("conduction", 0.10)],
        chance: 0.8,
        cost: [30e3, 100e3],
        months: [4.0, 10.0],
        needs: &[],
        only_if: None,
    },
];

/// What comes after, if all goes well.
pub const LATER: &[Later] = &[
    Later {
        name: "Use the same tool again and again",
        pass: "One tool is emptied, made ready and used 100 times, with at most one failure",
        cost: [2e6, 8e6],
    },
    Later {
        name: "Build a small block with every atom right",
        pass: "At least 100 atoms in at least three layers, made three times, once by a second laboratory",
        cost: [8e6, 30e6],
    },
    Later {
        name: "Many tools, and faster",
        pass: "Ten tools that each place one unit a second for a day, with at most one mistake in 1,000",
        cost: [15e6, 60e6],
    },
    Later {
        name: "A part that moves",
        pass: "A bearing of at least 1,000 atoms that turns 1,000 times, with about the friction that was computed",
        cost: [20e6, 80e6],
    },
    Later {
        name: "A first machine that builds with atoms",
        pass: "A mechanism made of such blocks places atoms to plan, and makes one of its own parts",
        cost: [120e6, 500e6],
    },
];

/// What others have tried.
pub const PRECEDENTS: &[Precedent] = &[
    Precedent {
        name: "Zyvex, with NIST: prototype assemblers",
        years: "2001 to about 2006",
        money: "$25 million, half of it public",
        outcome: "Small manipulators that laboratories bought. No assembler: the company turned to what it could sell.",
        source: "https://www.imm.org/Reports/rep058.pdf",
    },
    Precedent {
        name: "DARPA Tip-Based Nanofabrication",
        years: "2008 to 2011",
        money: "$33 million",
        outcome: "Many tips at once, but for patterns of tens of nanometres, not single bonds. It got one round of money.",
        source: "https://www.globalsecurity.org/military/library/budget/fy2013/dod/rdte-darpa.pdf",
    },
    Precedent {
        name: "Bobrov, Mayne, Hoffman and Dujardin",
        years: "2003",
        money: "not known",
        outcome: "Took single hydrogen atoms off diamond, with the current of a scanning tunnelling microscope. That it can be done is their result. Whether it works at a chosen atom, nearly every time, is still open.",
        source: "https://doi.org/10.1016/S0039-6028(02)02623-7",
    },
    Precedent {
        name: "Digital Matter, University of Nottingham",
        years: "2008 to 2014",
        money: "£1.7 million",
        outcome: "The one funded project that we know of to build with single atoms on diamond. After ten months it had no more than a few poor images, and went on with silicon. Much good probe physics came of that.",
        source: "https://www.theseedsofscience.pub/p/diamondoid-bacteria-nanobots-deadly",
    },
    Precedent {
        name: "DARPA Atoms to Product",
        years: "2015 to about 2019",
        money: "at least $31 million",
        outcome: "Small robots and printers that put small parts together: the other half of this vision. No second round that we know of.",
        source: "https://www.usaspending.gov/award/CONT_AWD_FA865015C7542_9700_-NONE-_-NONE-",
    },
    Precedent {
        name: "US Department of Energy, five projects",
        years: "2018 to 2024",
        money: "$6.7 million",
        outcome: "Better microscopes, two-dimensional materials, molecular catalysts. The one project on placing atoms published a calculation, as far as we found.",
        source: "https://www.usaspending.gov/award/ASST_NON_DEEE0008322_089",
    },
    Precedent {
        name: "CBN Nano Technologies, Ottawa",
        years: "about 2017 to today",
        money: "219 million Canadian dollars planned",
        outcome: "The best results so far, and those that we build on: pairs of carbon atoms placed on silicon, at 4 kelvin. Talk to them first.",
        source: "https://arxiv.org/abs/2605.27250",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Factory,
        energy::our_steps,
        heat::{Slab, load, power_density},
        joint::{DIAMOND_MODULUS, Faces},
        mill::{BELT, BLOCK_PAIRS, HALFWAY, ROLLER, STEPS_PER_PAIR, mistakes_allowed, stiffness_for, unhurried},
        units::{EV, T_ROOM, thermal_energy},
    };

    #[test]
    fn names_refer_to_something() {
        for experiment in EXPERIMENTS {
            assert!(!experiment.readings.is_empty() && experiment.cost[0] < experiment.cost[1]);
            let known = |id: &str| QUESTIONS.iter().any(|question| question.id == id);
            assert!(experiment.readings.iter().all(|reading| known(reading.question)), "{}", experiment.id);
            assert!(experiment.only_if.is_none_or(known), "{}", experiment.id);
            let exists = |id: &&str| EXPERIMENTS.iter().any(|other| other.id == *id);
            assert!(experiment.needs.iter().all(exists), "{}", experiment.id);
        }
        for question in QUESTIONS {
            let read = |experiment: &Experiment| experiment.readings.iter().any(|r| r.question == question.id);
            assert!(EXPERIMENTS.iter().any(read), "nothing would answer {}", question.id);
        }
    }

    /// The limits are what our own model of the factory asks for.
    #[test]
    fn limits_follow_from_the_model() {
        let limit = |id: &str| match QUESTIONS.iter().find(|question| question.id == id).unwrap().limit {
            AtMost(limit) | AtLeast(limit) => limit,
            Limit::Yes => panic!("{id} is a yes or no"),
        };
        let agrees = |id: &str, ours: f64| assert!((ours / limit(id) - 1.0).abs() < 0.05, "{id}: {ours}");
        // Half of the blocks from the mill have to be good, whatever goes wrong with the others.
        let per_pair = mistakes_allowed(BLOCK_PAIRS);
        let per_step = per_pair / STEPS_PER_PAIR;
        agrees("idle-tools", per_step);
        agrees("stray-gas", per_pair);
        agrees("empty-pockets", per_pair.cbrt());
        // The two belong together: a softer tool has to be allowed to miss by more.
        agrees("tool-stiffness", stiffness_for(per_step, limit("tolerance") * 1e-10));
        assert!(limit("tolerance") * 1e-10 <= HALFWAY, "from there on, the next place is closer");
        agrees("side-reactions", thermal_energy(T_ROOM) / EV * per_step.recip().ln());
        agrees("loading", ROLLER.overcomes(unhurried().recip(), per_step, T_ROOM) / EV);
        agrees("steps-per-pair", per_pair * (limit("side-reactions") * EV / thermal_energy(T_ROOM)).exp());
        // Water comes in at 25 °C and must not boil.
        let per_megajoule = Slab::default().rise(power_density()).total() / 30.0;
        agrees("heat-per-kilogram", 75.0 / per_megajoule);
        assert!(our_steps(0.0) / 1e6 < 0.6 * limit("heat-per-kilogram"));
        // Loads on joints of frame blocks: a crash with a flaw of 1 mm, and every day with one of 0.1 mm.
        let frame = DIAMOND_MODULUS * 0.05 / 9.0;
        let holds = |energy: f64, flaw: f64| Faces { energy, strength: f64::MAX }.strength_with_flaw(flaw, frame);
        assert!((holds(limit("tough-joints"), 1e-3) / 4e6 - 1.0).abs() < 0.05);
        assert!((holds(limit("adhesion"), 1e-4) / 1e6 - 1.0).abs() < 0.05);
        agrees("crystal-rounds", crate::exhaust::rounds_a_year());
        // The far end of the mills, at a car a day. They give off heat evenly all the way.
        let [_, height, width] = Factory::demo().stage(0).chamber;
        let flux = load(crate::plan::CAR, 86_400.0) / (height * width);
        agrees("conduction", flux * BELT / 2.0 / 100.0);
    }
}
