//! The molecular end: purification, binding, bonding, and why the numbers work out.

use std::f64::consts::PI;

use serde::Serialize;

use crate::units::{DALTON, H_BAR, T_ROOM, rms, thermal_energy, thermal_rms};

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
pub const PAIRS_PER_TILE: f64 = 36.0;
/// See [`TILES`].
pub const LAYERS: f64 = 88.0;
/// Tools around a drum, of which one after the other meets the block.
pub const TOOLS_AROUND: f64 = 9.0;
/// Pairs of carbon atoms in a block as it leaves a mill: 30.0 by 13.6 by 11.1 nm of diamond.
pub const BLOCK_PAIRS: f64 = TILES[0] * TILES[1] * PAIRS_PER_TILE * LAYERS;
/// How far the belt of a mill runs, m. A test in `apm-scene` compares it with the one that is drawn.
pub const BELT: f64 = 70e-6;
/// How much of the back wall belongs to one mill, m².
pub(crate) const MILL_FRONT: f64 = 24.78e-9 * 30.2e-9;
/// Hamaker constant of diamond across vacuum, J (typical literature value ≈ 3 × 10⁻¹⁹).
pub const HAMAKER_DIAMOND: f64 = 3.0e-19;

/// A cascade that cuts the impurity fraction by a constant factor per stage (C30).
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Purifier {
    /// Impurity mole fraction of the commercial feedstock.
    pub inlet: f64,
    /// Fraction of impurities that slip through each stage.
    pub leak: f64,
}

impl Default for Purifier {
    fn default() -> Self {
        Self { inlet: 1e-2, leak: 1e-3 }
    }
}

impl Purifier {
    /// Impurity fraction after `stages` stages.
    pub fn after(&self, stages: u32) -> f64 {
        self.inlet * self.leak.powi(stages as i32)
    }
    /// Stages needed to reach `target` impurity fraction.
    pub fn stages_for(&self, target: f64) -> u32 {
        ((target / self.inlet).ln() / self.leak.ln()).ceil().max(0.0) as u32
    }
}

/// Seconds in a day: how long the mills take for all blocks of a car.
pub const DAY: f64 = 86_400.0;

/// Share of the places in a car's blocks that hold carbon, on average. All others stay empty: there, tools come without any,
/// and take just as long. A test in `apm-geom` works it out from the car.
pub const FILLED: f64 = 0.106;

/// How many mills there are behind a back wall of this height and width.
pub fn mills([height, width]: [f64; 2]) -> f64 {
    height * width / MILL_FRONT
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
    tool_rate([height, width], crate::plan::CAR / FILLED, DAY)
}

/// Seconds from one block of a mill to the next, if its tools act so often per second.
pub fn seconds_per_block(tool_rate: f64) -> f64 {
    (TILES[0] + 1.0) / TOOLS_AROUND / tool_rate
}

/// Molecules per second that diffuse along a flat duct from a full end to an empty one. They hit its walls more often than
/// each other. `pressure` in Pa, lengths in m, `mass` of a molecule in Da.
pub fn duct_flow(pressure: f64, [height, width, length]: [f64; 3], mass: f64) -> f64 {
    let thermal = thermal_energy(T_ROOM);
    let speed = (8.0 * thermal / (PI * mass * crate::units::DALTON)).sqrt();
    let diffusion = speed * height / 3.0;
    diffusion * pressure / thermal * height * width / length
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

/// Chance that thermal motion carries a tool tip of `stiffness` N/m past `reach` metres, far enough
/// to meet the wrong site: the two-dimensional Gaussian tail exp(−d²/2σ²).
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

    /// Chance that it is off by more than `reach` metres.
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
    /// How far the molecule moves under it, from where it rests on the tool to the top of the barrier, m: what our sums for the
    /// tool of the film come to while it is pressed that hard. The harder, the closer it rests already.
    pub way: f64,
}

/// How long a tool touches the place where it has work to do, on a roller, a block or a crystal, s, at a car a day.
pub fn stays() -> f64 {
    ROLLER.touches / unhurried()
}

/// Share of a drum's turn from the roller that loads a tool to the first taker. So long, the tool has to hold its molecule.
pub const TO_TAKER: f64 = 1.0 / 6.0;

/// The rollers of the mill.
pub const ROLLER: Press = Press { touches: 0.1 / TOOLS_AROUND, force: 1.0e-9, way: 0.76e-10 };

impl Press {
    /// The highest barrier without pressing, J, over which all molecules get but one in `1 / missed`, if a tool takes a step
    /// every `period` seconds.
    pub fn overcomes(&self, period: f64, missed: f64, t: f64) -> f64 {
        overcome(self.touches * period, missed, t) + self.force * self.way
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

/// Stiffness (N/m) a tool needs so that misplacement stays below `error` at room temperature, if a step still goes well
/// when the tool is off by `reach` metres.
pub fn stiffness_for(error: f64, reach: f64) -> f64 {
    2.0 * thermal_energy(T_ROOM) * (1.0 / error).ln() / (reach * reach)
}

/// Kinds of mistakes that have to share what is allowed: unwanted reactions, tools that heat shakes on to the wrong atom,
/// tools that do not react, empty pockets, and stray molecules.
pub const KINDS_OF_MISTAKES: f64 = 5.0;

/// Reactions that it takes to lay a pair, with those that get the tool ready again. As many as the design allows for.
pub const STEPS_PER_PAIR: f64 = 10.0;

/// How often each kind of mistake may happen for every pair of carbon atoms, so that half of the blocks with so many `pairs`
/// are good.
pub fn mistakes_allowed(pairs: f64) -> f64 {
    error_budget(pairs, 0.5) / KINDS_OF_MISTAKES
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::EV;

    #[test]
    fn c30_nine_nines_take_only_a_few_stages() {
        let purifier = Purifier::default();
        assert_eq!(purifier.stages_for(1e-15), 5);
        assert!((purifier.after(5) / 1e-17 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn c35_a_mill_makes_its_own_mass_in_about_a_second() {
        assert!((0.1..=2.0).contains(&self_mass_time()));
    }

    #[test]
    fn a_car_a_day_leaves_the_tools_plenty_of_time() {
        let rate = unhurried();
        assert!((870.0..910.0).contains(&rate), "{rate} times a second");
        // The other way round: all pairs of the car, shared by all tools that lay them, which are empty most of the time.
        let pairs = crate::plan::CAR / (2.0 * 12.011 * crate::units::DALTON);
        let tools = 3.2 * 3.9 / MILL_FRONT * PAIRS_PER_TILE * LAYERS * TOOLS_AROUND * TILES[1];
        let each = pairs / tools / 86_400.0 / FILLED;
        assert!((each * (TILES[0] + 1.0) / TILES[0] / rate - 1.0).abs() < 0.01, "{each} {rate}");
        assert!((BLOCK_PAIRS / (0.5 * 176.2 * 29.96 * 13.62 * 11.10) - 1.0).abs() < 0.01);
    }

    #[test]
    fn a_duct_carries_what_a_layer_takes() {
        // Every section has gas of its own, for all the tools around each of its drums, in every row.
        let taken = |rate: f64| PAIRS_PER_TILE * TILES[1] * TOOLS_AROUND * rate;
        let carried = duct_flow(1.5e5, [3.5e-9, 28e-9, 0.99e-6], 26.0);
        let enough = carried / taken(unhurried());
        assert!((760.0..840.0).contains(&enough), "{enough} times");
        assert!((0.06..0.08).contains(&(carried / taken(1e7))), "at the book's rate, it would not do");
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
        assert!(crate::energy::BONDING_PER_KG / parting > 3e4);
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
        // And a tool around 60 N/m keeps thermal misplacement below it (half a C–C spacing).
        let stiffness = stiffness_for(error, 0.77e-10);
        assert!((20.0..60.0).contains(&stiffness), "{stiffness}");
        assert!((misplacement_probability(stiffness, 0.77e-10, T_ROOM) / error - 1.0).abs() < 1e-6);
    }

    /// What the list of gaps says about scrap. For each good block, so many are made in all.
    #[test]
    fn few_mistakes_make_a_lot_of_scrap() {
        let made = |error: f64| yield_after(BLOCK_PAIRS, error).recip();
        assert!((made(1.0 / 575e3) - 2.0).abs() < 0.01, "half of them bad: everything costs twice as much");
        assert!(made(1.0 / 100e3) > 50.0, "one mistake in 100,000 pairs, and hardly any is good");
        assert!((made(1.0 / 40e6) - 1.01).abs() < 0.001, "one in 40 million, and one block in a hundred is bad");
    }

    #[test]
    fn simulated_tools_miss_too_often() {
        // Half of the blocks from the mill have to be good.
        let allowed = error_budget(BLOCK_PAIRS, 0.5);
        let [abstracting, placing] = TIP_STIFFNESS.map(|k| misplacement_probability(k, HALFWAY, T_ROOM));
        assert!((70e3..100e3).contains(&placing.recip()), "one in {}", placing.recip());
        assert!((50.0..100.0).contains(&(placing / (allowed / 10.0))), "{}", placing / (allowed / 10.0));
        assert!((2.0..10.0).contains(&(abstracting / (allowed / 10.0))), "{}", abstracting / (allowed / 10.0));
    }

    #[test]
    fn round_tools_miss_as_the_simple_law_says_and_others_by_their_softest_side() {
        let round = Tool { stiffness: [9.0, 9.0, 0.0], ..TOOLS[0] };
        let simple = misplacement_probability(9.0, HALFWAY, T_ROOM);
        // The simple law knows nothing of quantum mechanics, which makes it tremble a little more.
        assert!((1.0..1.2).contains(&(round.misses(HALFWAY, T_ROOM) / simple)));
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
