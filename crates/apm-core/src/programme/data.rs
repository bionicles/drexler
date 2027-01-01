//! The questions, the experiments, and what others have tried.
//!
//! The ranges summarise the evidence below. Prices are estimates for planning.

use super::{Experiment, Kind, Later, Limit, Precedent, Prior, Question, Reading, Stake};
use crate::strategy::grip::NEEDED;
use Kind::{Bench, CleanRoom, Computed, Probe};
use Limit::{AtLeast, AtMost};
use Prior::{Decades, Plain};
use Stake::{Everything, Redesign, Slower};

/// Loading limit in eV at one car per day, rounded for the question table. See `limits_follow_from_the_model`.
pub(super) const LOADING: f64 = 0.417;

/// Conservative two-term expansion of 1 − 2^(−1/N) for the static question table.
/// The test compares this with the full exponential.
const SHARE: f64 = {
    let x = std::f64::consts::LN_2 / crate::mill::MAX_PAIRS;
    (x - x * x / 2.0) / crate::mill::KINDS_OF_MISTAKES
};

// Rounded upward from −kT ln(SHARE/steps) at the hottest mill, checked below.
const MARGIN_EV: f64 = 0.537;
const REACH: f64 = crate::mill::HALFWAY;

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
        ask: "How much higher is the energy barrier for the easiest unwanted reaction?",
        unit: "eV",
        prior: Plain([0.15, 0.33, 0.60]),
        limit: AtLeast(MARGIN_EV),
        stake: Everything,
        otherwise: "More than half of the blocks from the mill have a flaw. At 80 kelvin, 0.12 eV would do. Cooling then takes about eight watts of electricity for each watt of heat.",
        basis: "The one complete set of tools on paper asks for 0.40 eV and lists several reactions with less. The closest relative of our own step has 0.33 eV.",
    },
    Question {
        id: "tool-stiffness",
        ask: "How stiff is the tip of the tool?",
        unit: "N/m",
        prior: Decades([4.0, 6.0, 10.0]),
        limit: AtLeast(2.0 * MARGIN_EV * crate::units::EV / (REACH * REACH)),
        stake: Redesign,
        otherwise: "Heat makes the tip miss its target too often unless the reaction tolerates a larger error. Two bonds could make the tool stiffer.",
        basis: "In approximate quantum chemistry the carbon tool reaches 11 N/m in its softest direction, even on a larger support. A thin hydrogen tool reaches only 7.3 N/m in molecular dynamics. The softest tool sets the limit.",
    },
    Question {
        id: "tolerance",
        ask: "How far can the tip miss its target and still work?",
        unit: "Å",
        prior: Plain([0.3, 0.5, 1.0]),
        limit: AtLeast(REACH * 1e10),
        stake: Redesign,
        otherwise: "Even the stiffest tool of this kind misses too often in a warm mill. We would need extra bonds, guides or cooling.",
        basis: "What counts is this together with the stiffness: a tool half as stiff has to be allowed to be off by 1.4 times as much. Computed for a related tool: 0.5 to 1.0 for a lone pair of atoms, 0.3 between two others.",
    },
    Question {
        id: "idle-tools",
        ask: "How often is a tool too excited to react?",
        unit: "per step",
        prior: Decades([1e-12, 1e-7, 8e-4]),
        limit: AtMost(SHARE / crate::mill::STEPS_PER_PAIR),
        stake: Slower,
        otherwise: "Tools must shed energy at each atom. That could cut the rate from ten million steps a second to ten thousand.",
        basis: "Up to 0.08 % of these tools are in an excited state at room temperature. Nobody has computed how fast they leave it.",
    },
    Question {
        id: "steps-per-pair",
        ask: "In how many steps for each pair of carbon atoms can a mistake spoil the block?",
        unit: "steps",
        prior: Decades([9.0, 13.0, 28.0]),
        limit: AtMost(crate::mill::STEPS_PER_PAIR),
        stake: Redesign,
        otherwise: "Each step adds its own mistakes, so more than half of the blocks have a flaw, even with the best steps on paper. Smaller blocks from the mill would help.",
        basis: "Our recipe has 28 steps for each pair, and 13 of them can spoil the block. The others happen at the crystals, where a taker that fails can try again, or when it is pulled off its germanium. If those counted as well, it would be 28. No tool has done all of them yet.",
    },
    Question {
        id: "loading",
        ask: "How high is the barrier with the pocket opening and the tool pressing at one nanonewton?",
        unit: "eV",
        prior: Plain([0.25, 0.77, 1.30]),
        limit: AtMost(LOADING),
        stake: Redesign,
        otherwise: "The mill needs another feedstock, or a detour to prepare it.",
        basis: "The sampled path for a free molecule gives 0.248 eV under load. If opening costs anywhere from zero to the proposed 1.05 eV grip before the peak, the sum spans 0.25 to 1.30 eV. The joint path is unknown.",
    },
    Question {
        id: "empty-pockets",
        ask: "How often does a pocket come round empty?",
        unit: "per turn",
        prior: Decades([4.8e-9, 8e-3, 5e-2]),
        limit: AtMost(SHARE),
        stake: Redesign,
        otherwise: "A missing molecule is a flaw in the block. The roller offers one pocket per tool.",
        basis: "At 75 degrees and 0.6 bar, with 100 ns to fill and every hit sticking, a 0.62 eV pocket misses eight in a thousand. A proposed 1.05 eV pocket misses five in a billion. The upper tail allows for bouncing.",
    },
    Question {
        id: "stray-gas",
        ask: "How often does a stray molecule get past a roller?",
        unit: "per pair",
        prior: Decades([3e-14, 2e-8, 1e-2]),
        limit: AtMost(SHARE),
        stake: Redesign,
        otherwise: "Every stray molecule leaves a flaw. The walls have to fit the rollers more closely, or the mill needs pumped rooms between the gas and the blocks.",
        basis: "Our sum for the slit beside a roller, for each pair of carbon atoms laid. Counting two 28 nm seals per roller, including the ends, open gaps of half a nanometre pass about thirteen million per pair at mean output. If molecules have to squeeze in, it depends on how hard that is: here, 0.6 to 1.4 eV. That goes with 0.36 nanometres between the hydrogens of both faces, give or take 0.02. Nobody has measured it.",
    },
    Question {
        id: "heat-per-kilogram",
        ask: "How much heat do the mills and their equipment give off per kilogram of carbon?",
        unit: "MJ/kg",
        prior: Decades([20.0, 80.0, 160.0]),
        // Floor of external heat plus wall heat times the daily cooling capacity, checked below.
        limit: AtMost(177.0),
        stake: Slower,
        otherwise: "At a car a day the hottest mills would exceed the 72 °C operating limit. Slow them down or add mills.",
        basis: "Chemistry sets a floor of 9. The steps of our recipe add up to 169 if no work is recovered.",
    },
    // Do the parts hold together, and come apart?
    Question {
        id: "tough-joints",
        ask: "How much energy per unit area does it take to tear a latched joint?",
        unit: "J/m²",
        prior: Decades([0.2, 3.0, 100.0]),
        limit: AtLeast(1.5),
        stake: Everything,
        otherwise: "A sudden stop could crack the car wherever a millimetre of the joint failed to bond.",
        basis: "The component test covers the frame. Bare faces give 0.09, solid diamond about 24 and a hollow block about 7. The car’s skin sets a higher requirement in the engineering plan.",
    },
    Question {
        id: "adhesion",
        ask: "How strongly do two clean, flat diamond faces hold each other?",
        unit: "J/m²",
        prior: Decades([0.01, 0.07, 0.25]),
        limit: AtLeast(0.004),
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
        ask: "How accurately can a millimetre-sized part settle into place?",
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
        ask: "How much friction per unit area do sliding diamond surfaces produce?",
        unit: "Pa",
        prior: Decades([1e4, 1e5, 2e7]),
        limit: AtMost(1.3e5),
        stake: Slower,
        otherwise: "At the film speed of one car every 30 seconds, friction alone would give off more heat than the water could carry away.",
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
        ask: "How many heating cycles can a germanium sheet survive?",
        unit: "rounds",
        prior: Decades([1e3, 1e6, 1e10]),
        limit: AtLeast(crate::exhaust::CYCLES),
        stake: Slower,
        otherwise: "The crystals that take hydrogen out of the mills last less than a year, and have to be replaced or grown afresh.",
        basis: "Count trips through the hot lock and hours at 550 °C separately from transfers on the cold crystal. We have no lifetime measurement for the sheet.",
    },
    Question {
        id: "grip",
        ask: "How firmly can a gripper hold a part and still release it?",
        unit: "Pa",
        prior: Decades([1e4, 1e5, 5e6]),
        limit: AtLeast(NEEDED),
        stake: Redesign,
        otherwise: "Parts are dropped, unless arms move much more slowly or grippers get larger.",
        basis: "A carpet of coated nanotubes holds 20,000 Pa and lets go. We estimate 2.8 million Pa for a latched pad with a millimetre flaw at the edge. No flaw may exceed a tenth of the pad width. The target here is for the film speed.",
    },
    // Average over a tooth pitch in web/src/benches/sparking.ts. Maxwell pressure
    // ε₀E²/2 times 0.0159 at E = 10.8 GV/m divided by 30. Copper data at larger gaps
    // from Descoeudres et al. (2009), doi:10.1103/PhysRevSTAB.12.092001.
    Question {
        id: "motors",
        ask: "How much thrust can a small motor deliver per unit area?",
        unit: "Pa",
        prior: Decades([3e3, 3e4, 1e6]),
        limit: AtLeast(1.1e5),
        stake: Slower,
        otherwise: "Every joint needs gears, and more surfaces that rub.",
        basis: "The target is for a single motor on the bench. If sharp points concentrate the field thirtyfold, the copper spark limit allows about 9,100 Pa on average per active face. We need to measure that limit at these gaps. The engineering plan counts the whole sled.",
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
        basis: "One radiation scenario gives about 0.014 for each cubic micron of solid diamond, if every hydrogen that it knocks off a face breaks something. Atoms knocked out of place are 200 times rarer. Wear may be worse.",
    },
    Question {
        id: "radiation",
        ask: "How many flaws does radiation leave in a block?",
        unit: "per 100 eV",
        prior: Decades([3e-4, 5e-3, 6e-2]),
        limit: AtMost(0.167),
        stake: Slower,
        otherwise: "More than 2 % of motor blocks at the design density have to be made afresh after fifteen years.",
        basis: "Atoms out of place: about 0.0003, nearly all by neutrons from space and by carbon-14, reckoned from measured yields. One measurement with slow electrons suggests about 0.06 lost hydrogens, with large uncertainty. Nobody has measured it on small blocks.",
    },
    Question {
        id: "conduction",
        ask: "How well does heat cross a stack of small parts?",
        unit: "W/(m·K)",
        prior: Decades([0.02, 0.2, 3.0]),
        limit: AtLeast(0.36),
        stake: Slower,
        otherwise: "The far end of the mills gets 100 degrees warmer than the water, even at a car a day.",
        basis: "Faces that only touch conduct 0.1 to 40 megawatts for each square metre and degree. Walls of diamond that go all the way through help.",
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
        how: "Use quantum chemistry to calculate how far each tool bends sideways on its drum. Then try stiffer hydrogen tools held by two or three bonds. The ridge that places carbon pairs passed this calculation.",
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
        how: "Calculate a path with a pocket that opens as the tool presses. Track where the pocket loses its grip, the work done by the drive and what happens if a second molecule arrives. The path for a free molecule is only a starting point.",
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
        name: "Calculate how fast a tool loses excess energy",
        how: "Calculate the excited state with quantum chemistry. Then simulate tools approaching a surface at 80 to 300 kelvin.",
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
        how: "Model every reaction from acetylene to a finished layer, including unwanted reactions and tool recovery. Single placements can work beside a finished row, but on small pieces the last two bonds close far too slowly. In slabs without edges they look fast enough. Lay a whole row in such a slab first, without any help. We still need a reliable way to finish the edges. Ask a second group to repeat the work independently.",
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
        how: "Follow one molecule from the gas to the tool, atom by atom. Include the usual impurities, the moving lid, and the time for which the pocket stays uncovered.",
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
        how: "Count empty pockets after 100 ns at 0.6 bar and 75 °C, and again when they reach the tool. Test stronger pockets with the tool opening them.",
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
        how: "Press a flat lid onto tiny wells. Look for a bulge in the thin membrane above each well as gas leaks in.",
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
        how: "Make 100 attempts in a row at sites chosen in advance. Ask independent observers to score them. At least 80 must succeed. Then try thousands more with deliberate aiming errors.",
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
        how: "Test 100 sites chosen in advance on three samples at 77 kelvin or below. At least 90 have to lose just one atom. The first hurdle is a surface that is flat and clean enough to see atoms on.",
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
        how: "Choose 100 sites in advance. In each of two laboratories, at least 72 sites must retain a pair of carbon atoms.",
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
        how: "Model blocks from 3 nanometres to a metre across. Compare flat faces, ridges, hooks and latches. Leave some patches unbonded.",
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
        how: "Try silicon first, then polished diamond with hydrogen on its surface. The length of the crack says how strongly the faces hold.",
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
        how: "Have a fast machine place millimetre-sized silicon blocks with matching grooves a thousand times. Then stack them ten high.",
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
        how: "Run four arms through 100,000 assemblies of 27 silicon parts. Aim for 55 assemblies a second. Test pickup, braking and release under load.",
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
        how: "Repeatedly pull grippers off silicon and diamond in a vacuum. Compare charged strips with sliding hooks a hundred times the size of our bolts.",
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
        how: "Put hydrogen on clean germanium in vacuum. Heat the sheet to 550 °C and pump the gas away at one pascal. Count cycles and hours at temperature. Use a scanning tunnelling microscope to find single atoms and pairs left behind, and steps that move on the surface.",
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
        how: "Run twenty graphite and diamond sliders side by side on a turntable in vacuum at up to 10 metres a second. Measure how far each travels before it fails.",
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
        how: "Measure thrust over a whole tooth spacing as the voltage switches on and off. Measure the spark limit in vacuum and compare one active face with two opposed drives.",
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
        how: "Design the smallest circuit that can guide an arm. Estimate its size and power use with and without feedback.",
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
        how: "Expose powder, flat surfaces and small resonators to millions of years of natural radiation in a day. Count the resulting defects.",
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
        how: "Stack thin membranes and heat one side with a laser. Measure the temperature rise.",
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
        energy::{EnergyLedger, HEAT},
        factory::GARAGE_PERIOD,
        heat::{Slab, WALL, power_density},
        joint::{DIAMOND_MODULUS, Faces},
        mill::{HALFWAY, LONG_BELT, MAX_PAIRS, MILLS_AT, ROLLER, STEPS_PER_PAIR, mistakes_allowed, stiffness_for},
        units::{EV, thermal_energy},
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

    /// What the narrator says: "The first three only need a computer."
    #[test]
    fn the_first_three_experiments_only_need_a_computer() {
        let plan = crate::programme::Programme::default().plan(1e9);
        let kind =
            |id: &str| EXPERIMENTS.iter().find(|experiment| experiment.id == id).expect("it is one of them").kind;
        let first: Vec<_> =
            plan.steps.iter().map(|step| (step.experiment, kind(step.experiment))).take(3).collect();
        assert!(first.iter().all(|(_, kind)| matches!(kind, Computed)), "{first:?}");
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
        let per_pair = mistakes_allowed(MAX_PAIRS);
        let per_step = per_pair / STEPS_PER_PAIR;
        agrees("idle-tools", per_step);
        agrees("stray-gas", per_pair);
        agrees("empty-pockets", per_pair);
        agrees("radiation", crate::twin::wear::limit(crate::twin::wear::motor_mass()));
        // The two belong together: a softer tool has to be allowed to miss by more.
        agrees("tool-stiffness", stiffness_for(per_step, limit("tolerance") * 1e-10));
        assert!(limit("tolerance") * 1e-10 <= HALFWAY, "from there on, the next place is closer");
        // Mistakes happen most often in the hottest mills, and molecules get on to tools most slowly in the coolest.
        let [cool, hot] = MILLS_AT;
        agrees("side-reactions", thermal_energy(hot) / EV * per_step.recip().ln());
        let line = crate::twin::Line::demo();
        let period = line.forecast(1.0).tools.recip();
        let loading = ROLLER.overcomes(period, per_step, cool) / EV;
        assert!((limit("loading") - loading).abs() <= 0.0005);
        agrees("steps-per-pair", per_pair * (limit("side-reactions") * EV / thermal_energy(hot)).exp());
        // At a car a day, no mill may get too warm.
        let (_, cars) = line
            .limits()
            .into_iter()
            .find(|limit| limit.0 == crate::twin::Station::Cooling)
            .expect("it has water");
        let external = crate::energy::EXTERNAL;
        agrees("heat-per-kilogram", (external + (HEAT - external) * cars) / 1e6);
        let warmest = crate::twin::Line { heat: limit("heat-per-kilogram") * 1e6, ..line };
        assert!(warmest.forecast(1.0).cars >= 1.0 - 1e-9);
        assert!(HEAT / 1e6 < limit("heat-per-kilogram"));
        // Loads on joints of frame blocks, with a flaw at their edge: a crash with one of 1 mm, and every day with one of 0.1 mm. Every day is
        // twice what a bump does that throws the car up with three times its weight: `scripts/weigh_car.py`.
        const EVERY_DAY: f64 = 2.0 * 0.12e6;
        let frame = DIAMOND_MODULUS * 0.05 / 9.0;
        let holds =
            |energy: f64, flaw: f64| Faces { energy, strength: f64::MAX }.strength_with_edge_flaw(flaw, frame);
        assert!((holds(limit("tough-joints"), 1e-3) / crate::strategy::latch::NEEDED - 1.0).abs() < 0.05);
        assert!((holds(limit("adhesion"), 1e-4) / EVERY_DAY - 1.0).abs() < 0.05);
        // Rubbing at all stages, at a car every 30 seconds, against what the film of water takes before it boils. The ledger reckons with the
        // middle of what we believe, and nearly all of its motion is rubbing.
        let question = QUESTIONS.iter().find(|question| question.id == "friction").unwrap();
        let Decades([_, usual, _]) = question.prior else { panic!("over factors of ten") };
        let taken =
            75.0 / Slab::default().rise(power_density()).total() * WALL * crate::plan::CAR / crate::mill::DAY;
        let rubbing = EnergyLedger::demo().motion * crate::plan::CAR / GARAGE_PERIOD;
        agrees("friction", usual * taken / rubbing);
        agrees("crystal-rounds", crate::units::YEAR / crate::exhaust::CIRCUIT);
        // The far end of the mills, at a car a day. They give off heat evenly all the way.
        let [_, height, width] = Factory::demo().stage(0).chamber;
        let flux = (HEAT - crate::energy::EXTERNAL) * crate::plan::CAR / (crate::mill::DAY * height * width);
        agrees("conduction", flux * LONG_BELT / 2.0 / 100.0);
    }
}
