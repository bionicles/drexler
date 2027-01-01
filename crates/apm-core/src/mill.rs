//! The molecular end: purification, binding, bonding, and why the numbers work out.

use std::f64::consts::PI;

use serde::Serialize;

use crate::{
    supply,
    units::{DALTON, H_BAR, rms, thermal_energy, thermal_rms},
};

/// Molecular encounters per second that one mechanism can guide (C35).
pub const ENCOUNTERS_PER_SECOND: f64 = 1e7;
/// Atoms in a machine that includes everything the job needs (C35).
pub const MACHINE_ATOMS: f64 = 1e7;
/// Atoms added per encounter: a carbon dimer.
pub const ATOMS_PER_MONOMER: f64 = 2.0;
/// Atoms in the nanoscale components a microblock is made of (C39).
pub const COMPONENT_ATOMS: f64 = 1000.0;
/// Tiles on the top of a block, one for each tool that a drum puts to it; the pairs of carbon atoms that a layer takes on
/// every tile; and the layers in a block.
pub const TILES: [f64; 2] = [14.0, 9.0];
/// See [`TILES`].
pub const PAIRS_PER_TILE: f64 = TILE * TILE;
// Rows per tile and pairs across each row. apm-geom/src/mill.rs, PITCH and ROW.
pub(crate) const TILE: f64 = 6.0;
/// Nominal layers for the mean output.
pub const LAYERS: f64 = 88.0;
/// The 0.63 m floor band of the car after sixteen three-way splits, rounded to diamond layers.
/// Geometry from products/car.rs and mill.rs in apm-geom. Allow this height even on a mixed belt.
pub const MAX_LAYERS: f64 = (0.63 / 3_u32.pow(16) as f64 / LAYER_HEIGHT).round();
/// Diamond lattice constant, m. Same crystal as apm-geom/src/mill.rs.
pub(crate) const DIAMOND: f64 = 0.3567e-9;
/// (110) half-spacing in diamond, m.
pub const LAYER_HEIGHT: f64 = DIAMOND * std::f64::consts::FRAC_1_SQRT_2 / 2.0;
/// Sites exposed to failure on the thickest piece.
pub const MAX_PAIRS: f64 = TILES[0] * TILES[1] * PAIRS_PER_TILE * MAX_LAYERS;
/// Permanent H on an uncut piece. Each zigzag shifts half a row per layer.
/// At each turn one half-row bonds across the notch, leaving a double cap
/// on the opposite tip. See apm-scene/src/layer.rs, begins, slope and closes.
#[derive(Clone, Copy, Debug)]
pub struct Caps {
    /// One at each end of every zigzag.
    pub sides: f64,
    /// Upward and downward bonds without partners on the two slopes, including tips.
    pub ends: f64,
    /// Of the end caps, both H on each outer tip at a turn.
    pub tips: f64,
    /// Top, or the equally large underside after release.
    pub face: f64,
}

impl Caps {
    /// Count a piece with the last layer halfway along a four-layer slope.
    pub const fn piece(layers: usize) -> Self {
        let rows = TILES[0] * TILE;
        let across = TILES[1] * TILE;
        assert!(layers > 0);
        let joins = layers - 1;
        // Layer indices 2, 6, ... from the top, excluding either outer face.
        let notches = (joins + 1) / 4;
        Self {
            sides: 2.0 * rows * layers as f64,
            ends: 2.0 * across * (joins - notches) as f64,
            tips: 2.0 * across * notches as f64,
            face: 2.0 * rows * across,
        }
    }

    /// H atoms still on the released piece.
    pub const fn total(self) -> f64 {
        self.sides + self.ends + 2.0 * self.face
    }
}

/// Reference piece for gas, mass and work per pair.
pub const CAPS: Caps = Caps::piece(LAYERS as usize);
/// Fraction of acetylene hydrogen left for the exhaust.
pub const SURPLUS: f64 = 1.0 - CAPS.total() / (2.0 * BLOCK_PAIRS);

/// Length with a section for every layer of that piece, m.
pub const LONG_BELT: f64 = BELT * MAX_LAYERS / LAYERS + EXTRA_GATES;
/// Route three belts through one gallery. Stagger their three four-bay gates
/// along the belt, so just one belt needs two levels at any cross section.
/// Allow one bay on either side of each bank for the belts to change height.
const EXTRA_GATES: f64 = (2.0 * 4.0 * crate::twin::works::GATES as f64 + 6.0) * supply::BAY;
/// Clearance across three storeys after four loaded belts and their floors, m.
/// Floor to floor allowance from apm-geom machines::TABLE and machines::HEIGHT.
pub const GALLERY_CLEARANCE: f64 =
    3.0 * supply::PLACE[0] - 4.0 * (MAX_LAYERS * LAYER_HEIGHT + 0.03e-9 + (0.25 - 0.205) * supply::BAY + 0.16e-9);
/// Tools around a drum, of which one after the other meets the block.
pub const TOOLS_AROUND: f64 = 9.0;
/// Pairs of carbon atoms in a block as it leaves a mill: 30.0 by 13.6 by 11.1 nm of diamond.
pub const BLOCK_PAIRS: f64 = TILES[0] * TILES[1] * PAIRS_PER_TILE * LAYERS;
/// How far the belt of a mill runs, m. A test in `apm-scene` compares it with the one that is drawn.
pub const BELT: f64 = 298e-6;
/// How much of the back wall belongs to one mill, m².
pub(crate) const MILL_FRONT: f64 = supply::PLACE[0] * supply::PLACE[1];
/// How warm the mills are where fresh water comes in, and where they are hottest, K: the one place that says so. Whatever goes wrong goes wrong
/// most often in the hottest mills, and a step that has to climb a hill takes longest in the coolest.
pub const MILLS_AT: [f64; 2] = [318.15, 348.15];
/// Hamaker constant of diamond across vacuum, J (typical literature value ≈ 3 × 10⁻¹⁹).
pub const HAMAKER_DIAMOND: f64 = 3.0e-19;

/// An external sorter. Each stage sends its rejects one stage back. Only the first purges gas.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Purifier {
    /// Impurity mole fraction of the commercial feedstock.
    pub inlet: f64,
    /// Product impurity odds divided by reject odds. Design assumption.
    /// Kumar et al. (2021), https://doi.org/10.1016/j.chempr.2021.07.007, report 27.7
    /// in a column with an equimolar mixture. Their test does not give the wheel ratio.
    pub leak: f64,
}

impl Default for Purifier {
    fn default() -> Self {
        SORTER
    }
}

/// Design trial with commercial feed and a fiftyfold separation per stage.
pub const SORTER: Purifier = Purifier { inlet: 0.01, leak: 1.0 / 50.0 };
/// Five stages leave margin below the impurity budget. Assume three quarters of the acetylene passes each.
pub const STAGES: usize = 5;

/// Assumed forward fraction of acetylene at one stage.
pub const PASS: f64 = 0.75;

impl Purifier {
    /// Raw acetylene, delivered impurity fraction and stage feeds per delivered molecule.
    /// Work upstream from one unit of each product. Across every cut, forward minus return is the product.
    pub const fn balance(&self, stages: usize) -> [f64; 3] {
        let recovery = PASS;
        let back = (1.0 - recovery) / recovery;
        let (mut gas, mut dirt, mut visits) = (1.0, 1.0, 0.0);
        let mut i = 0;
        while i < stages {
            visits += gas / recovery;
            gas = 1.0 + gas * back;
            dirt = 1.0 + dirt * back / self.leak;
            i += 1;
        }
        let odds = self.inlet / (1.0 - self.inlet) * gas / dirt;
        [gas, odds / (1.0 + odds), visits]
    }
}

/// Proposed binding for a single encounter, J. The opening path needs a separate test.
pub const POCKET: f64 = 1.05 * crate::units::EV;

/// Gas impingement on a 0.4 nm square mouth, unit sticking. Assume five confined modes
/// give an escape prefactor of 2e15/s. Start empty and allow one 100 ns exposure.
pub fn empty_pocket(pressure: f64, kelvin: f64) -> f64 {
    let kt = thermal_energy(kelvin);
    let mass = supply::MOLECULE;
    let fill = pressure * (0.4e-9_f64).powi(2) / (std::f64::consts::TAU * mass * kt).sqrt();
    let leave = 2e15 * (-POCKET / kt).exp();
    (leave + fill * (-(fill + leave) / ENCOUNTERS_PER_SECOND).exp()) / (fill + leave)
}

/// Seconds in a day: how long the mills take for all blocks of a car.
pub const DAY: f64 = 86_400.0;

/// Share of the places in a car's blocks that hold carbon, on average. All others stay empty: there, tools come without any,
/// and take just as long. A test in `apm-geom` works it out from the car.
pub const FILLED: f64 = 0.106;

/// How many mills there are behind a back wall of this height and width. Of every 27 places, one belongs to a pipe that brings gas,
/// and another one to a pipe that leads back what the mills turn away.
pub fn mills([height, width]: [f64; 2]) -> f64 {
    let working = 1.0 - 2.0 / supply::PLACES as f64;
    height * width / MILL_FRONT * working
}

/// How often each tool has to act, per second, for all mills behind a back wall of this height and width to make `mass`
/// kilograms of solid blocks in so many seconds. Every drum acts once on each tile that passes, so that it does not matter how
/// many steps a layer takes: more steps take more drums, not faster ones.
pub fn tool_rate(wall: [f64; 2], mass: f64, seconds: f64) -> f64 {
    let block = 2.0 * BLOCK_PAIRS * crate::material::Element::C.weight() * crate::units::DALTON;
    let blocks = mass / block / mills(wall) / seconds;
    // One more tile for the gap behind each block.
    blocks * (TILES[0] + 1.0) / TOOLS_AROUND
}

/// The same for the factory that the film shows, while its mills make a car a day.
pub fn unhurried() -> f64 {
    let [_, height, width] = crate::Factory::demo().chamber;
    tool_rate([height, width], crate::plan::CAR * crate::carbon::DIAMOND_C / FILLED, DAY)
}

/// Seconds from one block of a mill to the next, if its tools act so often per second.
pub fn seconds_per_block(tool_rate: f64) -> f64 {
    (TILES[0] + 1.0) / TOOLS_AROUND / tool_rate
}

/// Seconds for a molecular mill to put out its own mass (C35).
pub fn self_mass_time() -> f64 {
    MACHINE_ATOMS / (ENCOUNTERS_PER_SECOND * ATOMS_PER_MONOMER)
}

/// Depth of the build tree to `atoms`: `monomer_steps` additions, then pairwise joining (C38).
pub fn build_depth(atoms: f64, monomer_steps: f64) -> f64 {
    monomer_steps + (atoms / (monomer_steps * ATOMS_PER_MONOMER)).log2()
}

/// Van der Waals energy holding two flat square faces of `side` metres at `gap` metres, J:
/// Hamaker's half-space result A·S/(12πD²). An estimate; the MD trajectory computes it by atoms.
pub fn adhesion_energy(side: f64, gap: f64) -> f64 {
    HAMAKER_DIAMOND * side * side / (12.0 * PI * gap * gap)
}

/// The pull it takes to part the same faces straight, all at once, Pa: A/(6πD³).
pub fn adhesion_strength(gap: f64) -> f64 {
    HAMAKER_DIAMOND / (6.0 * PI * gap.powi(3))
}

/// Energy to take a solid of `density` kg/m³ apart into cubes `side` metres wide, J/kg. Each cube has six faces and
/// shares them all.
pub fn parting_energy(side: f64, gap: f64, density: f64) -> f64 {
    3.0 * adhesion_energy(side, gap) / (side.powi(3) * density)
}

/// Chance that a reaction with this much driving energy (J) is found undone at equilibrium (C43).
pub fn reversal_probability(drive: f64, temperature: f64) -> f64 {
    1.0 / (1.0 + (drive / thermal_energy(temperature)).exp())
}

/// Chance that heat carries a tool tip of `stiffness` N/m further than `reach` metres from its place, whichever way: the
/// two-dimensional Gaussian tail exp(−d²/2σ²).
pub fn misplacement_probability(stiffness: f64, reach: f64, temperature: f64) -> f64 {
    let sigma = thermal_rms(stiffness, temperature);
    (-reach * reach / (2.0 * sigma * sigma)).exp()
}

/// Sideways stiffness of the simulated tools at the tip, N/m: the one that takes hydrogen off, and the one that places
/// carbon. From their thermal motion; see `tip_stiffness` in the recordings.
pub const TIP_STIFFNESS: [f64; 2] = [7.3, 5.9];
/// Halfway from one place for a carbon atom to the next on the face where diamond grows, m.
pub const HALFWAY: f64 = 1.26e-10;

/// A tool that lays carbon, as heat shakes it sideways.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Tool {
    /// What it is called.
    pub name: &'static str,
    /// Where its stiffness comes from.
    pub basis: &'static str,
    /// Stiffness at the tip, N/m: along a row of atoms, across it, and what couples the two.
    pub stiffness: [f64; 3],
}

/// Tools whose stiffness we have worked out. For the second, see `tool_stiffness.py` in `apm-md`.
pub const TOOLS: [Tool; 2] = [
    Tool {
        name: "Thin tip",
        basis: "from how it trembles in our molecular dynamics",
        stiffness: [TIP_STIFFNESS[1], TIP_STIFFNESS[1], 0.0],
    },
    Tool {
        name: "Ridge",
        basis: "from bending a piece of 111 atoms in quantum chemistry",
        stiffness: [20.6, 15.9, 6.45],
    },
];

impl Tool {
    /// Two atoms of germanium and the pair that they hold, kg.
    pub const MASS: f64 = (2.0 * 72.63 + 2.0 * 12.011) * DALTON;

    /// Stiffness along the softest and the stiffest direction, N/m, and the angle from a row to the stiffest one.
    pub fn axes(&self) -> ([f64; 2], f64) {
        let [along, across, both] = self.stiffness;
        let (middle, half) = (0.5 * (along + across), 0.5 * (along - across));
        let spread = half.hypot(both);
        ([middle - spread, middle + spread], 0.5 * both.atan2(half))
    }

    /// How far it trembles along these directions at `t` kelvin, m.
    pub fn trembles(&self, t: f64) -> [f64; 2] {
        self.axes().0.map(|stiffness| rms(stiffness, Self::MASS, t))
    }

    /// Chance that it gets closer to one of the two neighbours in its row than to its own place, at `t` kelvin, if they are `apart`
    /// metres away. What counts is only how far it is off along the row.
    pub fn strays(&self, apart: f64, t: f64) -> f64 {
        let [along, across, both] = self.stiffness;
        let edge = 0.5 * apart / rms(along - both * both / across, Self::MASS, t);
        // Both tails of a bell of width one, in small steps.
        const STEPS: u32 = 2000;
        let (step, bell) = (8.0 / f64::from(STEPS), |x: f64| (-0.5 * x * x).exp());
        let tail = (0..STEPS).map(|n| bell(edge + (f64::from(n) + 0.5) * step)).sum::<f64>() * step;
        2.0 * tail / (2.0 * PI).sqrt()
    }

    /// Chance that it is off by more than `reach` metres, whichever way.
    pub fn misses(&self, reach: f64, t: f64) -> f64 {
        const TURNS: u32 = 360;
        let [x, y] = self.trembles(t);
        // What lies beyond a circle under a bell that is wider one way than the other, slice by slice.
        let slice = |turn: u32| {
            let (sin, cos) = (f64::from(turn) * 2.0 * PI / f64::from(TURNS)).sin_cos();
            let narrow = (cos / x).powi(2) + (sin / y).powi(2);
            (-0.5 * reach * reach * narrow).exp() / (narrow * x * y)
        };
        (0..TURNS).map(slice).sum::<f64>() / f64::from(TURNS)
    }
}

/// How a roller presses a molecule on to a tool.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Press {
    /// Share of the time between two steps of a tool in which it touches the roller: a tenth of the time until the next tool comes. For
    /// longer, a tool on a drum does not stay close enough to one place.
    pub touches: f64,
    /// Force, N. Our choice.
    pub force: f64,
    /// Travel from minimum to peak under load, m (apm-md/data/recharge, 1 nN).
    pub way: f64,
}

/// How long a tool touches the place where it has work to do, on a roller, a block or a crystal, s, at a car a day.
pub fn stays() -> f64 {
    ROLLER.touches / unhurried()
}

/// Share of a drum's turn from the roller that loads a tool to the first taker. So long, the tool has to hold its molecule.
pub const TO_TAKER: f64 = 1.0 / 6.0;

/// The rollers of the mill.
pub const ROLLER: Press = Press { touches: 0.1 / TOOLS_AROUND, force: 1.0e-9, way: 0.58e-10 };

impl Press {
    /// The highest barrier with pocket and force applied, J, over which all molecules get but one in `1 / missed`, if a tool takes a step
    /// every `period` seconds.
    pub fn overcomes(&self, period: f64, missed: f64, t: f64) -> f64 {
        overcome(self.touches * period, missed, t)
    }
}

/// The highest barrier, J, over which all molecules get within so many seconds but one in `1 / missed`: Eyring's law.
pub fn overcome(seconds: f64, missed: f64, t: f64) -> f64 {
    const PLANCK: f64 = 2.0 * PI * H_BAR;
    let tries = thermal_energy(t) / PLANCK * seconds;
    thermal_energy(t) * (tries / missed.recip().ln()).ln()
}

/// Chance that `steps` consecutive steps all succeed (C32).
pub fn yield_after(steps: f64, error: f64) -> f64 {
    (steps * (-error).ln_1p()).exp()
}

/// Per-step error rate that still gives `target` yield over `steps` steps.
pub fn error_budget(steps: f64, target: f64) -> f64 {
    -(target.ln() / steps).exp_m1()
}

/// Stiffness (N/m) a tool needs so that misplacement stays below `error` in the hottest mills, if a step still goes well
/// when the tool is off by `reach` metres.
pub fn stiffness_for(error: f64, reach: f64) -> f64 {
    2.0 * thermal_energy(MILLS_AT[1]) * (1.0 / error).ln() / (reach * reach)
}

/// Kinds of mistakes that have to share what is allowed: unwanted reactions, tools that heat shakes on to the wrong atom,
/// tools that do not react, empty pockets, impurities and stray molecules.
pub const KINDS_OF_MISTAKES: f64 = 6.0;

/// Steps for each pair of carbon atoms in which a mistake spoils the block. Seven belong to the tool and the groove: a molecule goes on to the
/// tool, two hydrogens come off it, two come out of the groove, the pair is laid, and the tool lets go of it. Six belong to the two takers that
/// cover the pair: each fetches a hydrogen from a crystal, a germanium atom loosens it, and the taker gives it to the block.
///
/// For an interior pair the recipe has 15 more, away from the block: four used takers give their hydrogens to crystals, with the help of germanium (8), all six are
/// pulled off the germanium (6), and two hydrogens leave as gas (1). Whoever fails to give its hydrogen away meets two more crystals.
pub const STEPS_PER_PAIR: f64 = 13.0;

/// How often each kind of mistake may happen for every pair of carbon atoms, so that half of the blocks with so many `pairs`
/// are good.
pub fn mistakes_allowed(pairs: f64) -> f64 {
    error_budget(pairs, 0.5) / KINDS_OF_MISTAKES
}

#[cfg(test)]
#[test]
fn four_bonds_per_carbon_including_both_turns() {
    // Count C-C bonds independently. Double row coordinates so both hands
    // have integer positions. Every row has two neighbours half a row away.
    let rows = (TILE * TILES[0]) as i32;
    let width = (TILE * TILES[1]) as usize;
    let first = |z: usize| ((z + 2) % 8).min(8 - (z + 2) % 8) as i32;
    let mut bonds = 0;
    let mut tips = 0;
    for z in 0..MAX_LAYERS as usize {
        for r in 0..rows {
            let x = first(z) + 2 * r;
            bonds += 2 * width - 1;
            if z > 0 {
                for y in [x - 1, x + 1] {
                    let present = (0..2 * rows).contains(&(y - first(z - 1)));
                    if present || (z >= 2 && (0..2 * rows).contains(&(x - first(z - 2)))) {
                        bonds += width;
                    }
                }
            }
        }
        if z >= 2 && first(z) == first(z - 2) {
            tips += 2 * width;
        }
        assert_eq!(Caps::piece(z + 1).tips as usize, tips);
        let atoms = rows as usize * 2 * width * (z + 1);
        assert_eq!(Caps::piece(z + 1).total() as usize + 2 * bonds, 4 * atoms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::{EV, T_ROOM};

    #[test]
    fn sorting_without_selectivity_changes_nothing() {
        let plain = Purifier { leak: 1.0, ..SORTER };
        assert!((plain.balance(STAGES)[1] - plain.inlet).abs() < 1e-12);
        let [raw, dirt, visits] = SORTER.balance(STAGES);
        let missed = empty_pocket((1.0 - crate::twin::LOSS) * supply::PRESSURE, MILLS_AT[1]);
        println!("missed {missed}, raw {raw}, dirt {dirt}, visits {visits}");
        assert!(missed < mistakes_allowed(MAX_PAIRS));
        assert_eq!(empty_pocket(0.0, MILLS_AT[1]), 1.0);
        assert!(raw > 1.0 && visits > STAGES as f64 && dirt < mistakes_allowed(MAX_PAIRS));
    }

    #[test]
    fn c35_a_mill_makes_its_own_mass_in_about_a_second() {
        assert!((0.1..=2.0).contains(&self_mass_time()));
    }

    #[test]
    fn a_car_a_day_leaves_the_tools_plenty_of_time() {
        let rate = unhurried();
        assert!((940.0..980.0).contains(&rate), "{rate} times a second");
        // The other way round: all pairs of the car, shared by all tools that lay them, which are empty most of the time.
        let pairs = crate::plan::CAR / (2.0 * 12.011 * crate::units::DALTON);
        let tools = 25.0 / 27.0 * 3.2 * 3.9 / MILL_FRONT * PAIRS_PER_TILE * LAYERS * TOOLS_AROUND * TILES[1];
        let each = pairs / tools / 86_400.0 / FILLED;
        assert!((each * (TILES[0] + 1.0) / TILES[0] / rate - 1.0).abs() < 0.01, "{each} {rate}");
        assert!((BLOCK_PAIRS / (0.5 * 176.2 * 29.96 * 13.62 * 11.10) - 1.0).abs() < 0.01);
    }

    /// The twin lets the mills get just as warm.
    #[test]
    fn the_twin_runs_the_mills_as_warm_as_all_limits_assume() {
        let water = crate::twin::Line::demo().water.map(|celsius| celsius + 273.15);
        assert!(water.iter().zip(MILLS_AT).all(|(ours, limits)| (ours - limits).abs() < 1e-9), "{water:?}");
    }

    /// What the list of gaps says about sorting. One pair in so many may meet a wrong molecule.
    #[test]
    fn rejected_odds_and_product_reconstruct_the_single_stage_feed() {
        let [raw, dirt, _] = SORTER.balance(1);
        let impurity = dirt / (1.0 - dirt) * (1.0 + (raw - 1.0) / SORTER.leak);
        assert!((impurity / (raw + impurity) - SORTER.inlet).abs() < 1e-12);
    }

    #[test]
    fn c37_a_few_nanometres_is_enough_for_adhesion_without_bonds() {
        let in_kt = |side| adhesion_energy(side, 0.3e-9) / thermal_energy(T_ROOM);
        assert!(in_kt(1.8e-9) > 40.0, "{}", in_kt(1.8e-9));
        assert!(in_kt(5.0e-9) > 400.0, "{}", in_kt(5.0e-9));
        assert!(in_kt(0.2e-9) < 1.0, "a single molecule is not held: {}", in_kt(0.2e-9));
    }

    #[test]
    fn joints_hold_like_steel_yet_parting_them_costs_next_to_nothing() {
        // Structural steel yields at 250 to 700 MPa.
        assert!((400e6..800e6).contains(&adhesion_strength(0.3e-9)), "{}", adhesion_strength(0.3e-9));
        // Down to microblocks, with a density between that of water and of diamond.
        let parting = parting_energy(0.5e-6, 0.3e-9, 2000.0);
        assert!((100.0..1000.0).contains(&parting), "{parting}");
        assert!(crate::energy::REACTION / parting > 1e4);
    }

    #[test]
    fn c38_about_fifty_steps_reach_a_microblock() {
        let depth = build_depth(1e10, 25.0);
        assert!((45.0..60.0).contains(&depth), "{depth}");
    }

    #[test]
    fn c39_half_micron_block_holds_ten_billion_atoms_in_ten_million_parts() {
        let solid = 176.2e27 * 0.5e-6_f64.powi(3);
        let fill = 1e10 / solid;
        assert!((0.3..0.7).contains(&fill), "10¹⁰ atoms means {fill} filled");
        assert!((1e10 / COMPONENT_ATOMS - 1e7).abs() < 1.0);
    }

    #[test]
    fn c43_one_electronvolt_of_drive_makes_a_step_irreversible() {
        assert!(reversal_probability(1.0 * EV, T_ROOM) < 1e-16);
    }

    #[test]
    fn c32_error_budget_inverts_yield() {
        let error = error_budget(1e10, 0.9);
        assert!((yield_after(1e10, error) - 0.9).abs() < 1e-6);
        assert!(error < 1.1e-11);
        // And a tool around 40 N/m keeps thermal misplacement below it (half a C–C spacing).
        let stiffness = stiffness_for(error, 0.77e-10);
        assert!((20.0..60.0).contains(&stiffness), "{stiffness}");
        assert!((misplacement_probability(stiffness, 0.77e-10, MILLS_AT[1]) / error - 1.0).abs() < 1e-6);
    }

    /// What the list of gaps says about scrap. For each good block, so many are made in all.
    #[test]
    fn few_mistakes_make_a_lot_of_scrap() {
        let made = |error: f64| yield_after(BLOCK_PAIRS, error).recip();
        assert!((made(1.0 / 575e3) - 2.0).abs() < 0.01, "half of them bad: everything costs twice as much");
        assert!(made(1.0 / 100e3) > 50.0, "one mistake in 100,000 pairs, and hardly any is good");
        assert!((made(1.0 / 40e6) - 1.01).abs() < 0.001, "one in 40 million, and one block in a hundred is bad");
    }

    /// What the list of gaps says about tools that heat shakes on to the wrong atom, in the hottest mills.
    #[test]
    fn the_ridge_hits_the_right_atom_and_thin_tools_do_not() {
        // Half of the blocks from the mill have to be good.
        let allowed = mistakes_allowed(MAX_PAIRS) / STEPS_PER_PAIR;
        let misses = |stiffness| Tool { stiffness, ..TOOLS[0] }.strays(2.0 * HALFWAY, MILLS_AT[1]);
        let taker = misses([TIP_STIFFNESS[0], TIP_STIFFNESS[0], 0.0]);
        assert!((0.8e6..1.2e6).contains(&taker.recip()), "one in {}", taker.recip());
        assert!(taker > allowed, "{}", taker / allowed);
        let ridge = misses(TOOLS[1].stiffness);
        assert!(ridge < 1e-5 * allowed, "one in {}", ridge.recip());
        // If a step fails as soon as the tool is off by 0.07 nm, whichever way.
        let stiff = stiffness_for(allowed, 0.7e-10);
        let soft = TOOLS[1].axes().0[0];
        assert!((32.0..36.0).contains(&stiff) && (2.8..3.2).contains(&(stiff / soft)), "{stiff} and {soft} N/m");
        assert!((108.0..121.0).contains(&(MILLS_AT[1] * soft / stiff)), "kelvin, for the ridge as it is");
    }

    /// What the list of gaps says about unwanted reactions.
    #[test]
    fn unwanted_reactions_have_to_stay_half_an_electronvolt_behind() {
        let behind = |pairs: f64, t: f64| thermal_energy(t) / EV * (STEPS_PER_PAIR / mistakes_allowed(pairs)).ln();
        let margin = behind(MAX_PAIRS, MILLS_AT[1]);
        let error = reversal_probability(margin * EV, MILLS_AT[1]);
        assert!(yield_after(MAX_PAIRS * STEPS_PER_PAIR * KINDS_OF_MISTAKES, error) >= 0.5);
        assert!(behind(MAX_PAIRS / 27.0, MILLS_AT[1]) < margin);
    }

    #[test]
    fn round_tools_miss_as_the_simple_law_says_and_others_by_their_softest_side() {
        let round = Tool { stiffness: [9.0, 9.0, 0.0], ..TOOLS[0] };
        let simple = misplacement_probability(9.0, HALFWAY, T_ROOM);
        // The simple law knows nothing of quantum mechanics, which makes it tremble a little more.
        assert!((1.0..1.2).contains(&(round.misses(HALFWAY, T_ROOM) / simple)));
        // One in 370 lies further out than three widths of a bell.
        let three = 6.0 * round.trembles(T_ROOM)[0];
        assert!((round.strays(three, T_ROOM) * 370.4 - 1.0).abs() < 1e-3);
        for tool in TOOLS {
            let ([soft, stiff], _) = tool.axes();
            let miss = tool.misses(HALFWAY, T_ROOM);
            assert!(miss < 1.2 * misplacement_probability(soft, HALFWAY, T_ROOM), "{}", tool.name);
            assert!(miss > misplacement_probability(stiff, HALFWAY, T_ROOM), "{}", tool.name);
            assert!((tool.misses(0.0, T_ROOM) - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn stiffness_is_that_of_the_recordings() {
        let recordings = [
            include_str!("../../../web/assets/md/abstract.json"),
            include_str!("../../../web/assets/md/place.json"),
        ];
        for (stiffness, recording) in TIP_STIFFNESS.into_iter().zip(recordings) {
            let data: serde_json::Value = serde_json::from_str(recording).unwrap();
            assert_eq!(data["tip_stiffness"]["thermal"]["sideways"]["value"].as_f64(), Some(stiffness));
        }
    }
}
