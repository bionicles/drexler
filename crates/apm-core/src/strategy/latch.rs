//! How blocks hold on to each other, and let go when they are asked to.

use std::f64::consts::PI;

use serde::Serialize;

use crate::{
    Factory,
    joint::{DIAMOND_MODULUS, Faces, arm_falls_short},
    ladder,
    material::MaterialId,
    units::{EV, T_ROOM, thermal_energy},
};

/// What a joint has to bear in a hard stop, Pa.
pub const NEEDED: f64 = 4e6;
/// The widest spot that may have failed to bond, m.
pub(super) const FLAW: f64 = 1e-3;
/// Pull at which diamond without flaws breaks within a hard stop, Pa: what the neck of a bolt bore in our molecular
/// dynamics (`bolt` in `apm-md`), before something else broke.
const BREAKS: f64 = 76e9;
/// Energy to tear a hollow block itself, J/m². Its struts are single crystals about 20 nm long. A joint can't be tougher
/// than what it is anchored in.
const HOLLOW: f64 = 7.0;

/// Thickness of a block as a share of its length: that of a block from a mill.
const THICK: f64 = 11.1 / 29.96;

/// One idea for a latch. All of it is for a square metre of joint between blocks that are `block` metres long.
pub trait Latch: Sync {
    /// What it is called.
    fn name(&self) -> &'static str;
    /// How it works.
    fn how(&self) -> &'static str;
    /// How strongly the joint holds while it is shut.
    fn shut(&self, block: f64) -> Faces;
    /// How strongly it still holds once it has been told to open. None if it can't be told.
    fn open(&self, block: f64) -> Option<Faces>;
    /// How deep it reaches into each block, m.
    fn depth(&self) -> f64 {
        0.0
    }
    /// Why it might not work, although the numbers say so.
    fn doubt(&self) -> &'static str;
}

/// How a latch does on blocks of one size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Trial {
    /// Length of the block, m.
    pub block: f64,
    /// Pull that the joint bears if one like it has not bonded at all, as a multiple of what it needs to.
    pub holds: f64,
    /// The same if a crack a millimetre wide comes from elsewhere.
    pub stops: f64,
    /// Strength of the arm that opens it, as a multiple of what it needs. Zero if nothing opens it.
    pub opens: f64,
    /// Share of the block's thickness that is taken up by the latches in its top and in its bottom.
    pub fills: f64,
}

impl Trial {
    /// Whether it holds and lets go, and leaves something of the block.
    pub fn is_passed(&self) -> bool {
        self.fills <= Self::ROOM && self.holds >= 1.0 && self.stops >= 1.0 && self.opens >= 1.0
    }

    /// The most that latches may take up. Our choice.
    const ROOM: f64 = 0.25;

    /// Tries `latch` on blocks of this size, opened by an arm in a chamber of `chamber` metres.
    pub fn new(latch: &dyn Latch, block: f64, chamber: f64) -> Self {
        let frame = MaterialId::Frame.get();
        let modulus = frame.lattice(frame.fill).modulus();
        let shut = latch.shut(block);
        let shut = Faces { energy: shut.energy.min(HOLLOW), ..shut };
        let bears = |flaw: f64| shut.strength_with_flaw(flaw, modulus) / NEEDED;
        // Arms have to last for years, so they may only bear a fifth of what a perfect crystal does.
        let effort = |faces: Faces| arm_falls_short(&faces, [0.20, 0.09], 0.15, 0.0185, chamber, 18e9).recip();
        Self {
            block,
            holds: bears(FLAW.min(block)),
            stops: bears(FLAW),
            opens: latch.open(block).map_or(0.0, effort),
            fills: 2.0 * latch.depth() / (THICK * block),
        }
    }
}

/// Tries `latch` on every size of block in the factory, largest first.
pub fn trials(latch: &dyn Latch, factory: &Factory) -> Vec<Trial> {
    let sizes = ladder::sizes(factory);
    let has_blocks = |size: &&ladder::Size| size.part > 1e-8;
    sizes.iter().filter(has_blocks).map(|size| Trial::new(latch, size.part, size.chamber)).collect()
}

/// Clean faces that touch, and nothing else.
struct Plain;
/// The faces are split into pads on thin stalks, like the foot of a gecko. When a crack comes, each stalk stretches and
/// snaps back, and the energy in it is lost to the crack.
struct Stalks;
/// Bolts with a head, on rails that slide.
pub(super) struct Bolts;
/// Both faces stripped of hydrogen, so that they grow together.
struct Weld;
/// The same, but only in a pattern of dots.
struct Dots;
/// Long molecules, each with a weak link that light can cut.
struct Chains;
/// Plates with opposite charges.
struct Charge;

/// All ideas so far.
pub const LATCHES: &[&dyn Latch] = &[&Plain, &Stalks, &Bolts, &Weld, &Dots, &Chains, &Charge];

/// Clean faces of which only a `share` touches.
pub(super) fn touching(share: f64) -> Faces {
    let clean = Faces::clean();
    Faces { energy: share * clean.energy, strength: share * clean.strength }
}

/// Energy in rods that take up a `share` of the face, are `length` metres long, and are stretched to this `stress`, J/m².
pub fn stretched(share: f64, stress: f64, length: f64) -> f64 {
    share * stress * stress / (2.0 * DIAMOND_MODULUS) * length
}

impl Latch for Plain {
    fn name(&self) -> &'static str {
        "Clean faces"
    }
    fn how(&self) -> &'static str {
        "Flat faces with hydrogen on them touch, and hold by the weak attraction between all atoms."
    }
    fn shut(&self, _: f64) -> Faces {
        Faces::clean()
    }
    fn open(&self, block: f64) -> Option<Faces> {
        Some(self.shut(block))
    }
    fn doubt(&self) -> &'static str {
        "One particle of dust keeps a whole joint open."
    }
}

impl Stalks {
    /// Share of the face that the pads take up.
    const SHARE: f64 = 0.5;
}

impl Latch for Stalks {
    fn name(&self) -> &'static str {
        "Pads on stalks"
    }
    fn how(&self) -> &'static str {
        "The face is split into pads on thin stalks, like the foot of a gecko. A crack has to stretch every stalk before its pad lets go."
    }
    fn shut(&self, block: f64) -> Faces {
        let pads = touching(Self::SHARE);
        // No longer than a tenth of the block.
        let lost = stretched(Self::SHARE, Faces::clean().strength, 0.1 * block);
        Faces { energy: pads.energy + lost, ..pads }
    }
    fn open(&self, block: f64) -> Option<Faces> {
        // Nothing tells a wanted crack from an unwanted one.
        Some(self.shut(block))
    }
    fn doubt(&self) -> &'static str {
        "Long stalks stick to each other, and buckle when the joint is pressed."
    }
}

/// One bolt, as simulated.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Bolt {
    /// Area of the joint that belongs to it, m².
    pub area: f64,
    /// The largest force that it bore, N.
    pub force: f64,
    /// Work to break it, J.
    pub work: f64,
    /// Force to slide it along its slot for every metre a second, N·s/m. It goes with the speed: see [`BOLT`].
    pub drag: f64,
    /// From one bolt to the next along a rail, m. It has to go half as far to let go.
    pub pitch: f64,
}

/// From molecular dynamics at 300 K, pulled at 50 m/s (`bolt` in `apm-md`, with lips of 32 layers and a neck of 72): the
/// weaker of two. What broke was the neck. A slice of 12 layers was simulated, and a mill makes bolts of 41, so everything is
/// that much larger here.
///
/// The slice slid with 3.8, 2.0 and 0.9 nN at 50, 25 and 12.5 m/s. So a slow one meets almost no force, as far as we can see:
/// anything below about 1 nN is lost in the noise.
pub const BOLT: Bolt = {
    const SLICES: f64 = 41.0 / 12.0;
    Bolt {
        area: 55.4e-18,
        force: SLICES * 138e-9,
        work: SLICES * 609.0 * EV,
        drag: SLICES * 0.076e-9,
        pitch: 11.1e-9,
    }
};

impl Bolt {
    /// How many of them a key can push on one rail at this `speed` (m/s) before the rail bends, if nothing else holds it straight.
    pub fn pushed(&self, speed: f64) -> f64 {
        // Of a rail between two bolts, m.
        const WIDE: f64 = 2.85e-9;
        const THIN: f64 = 1.01e-9;
        let bends = DIAMOND_MODULUS * WIDE * THIN * THIN * THIN / 12.0;
        // A column with hinges at both ends that is loaded all along gives way at 18.6 times this, over its length squared.
        (18.6 * bends * self.pitch / (self.drag * speed)).cbrt() / self.pitch
    }
}

impl Bolts {
    /// Share of the face that touches once it is open.
    const PADS: f64 = 0.1;
}

impl Latch for Bolts {
    fn name(&self) -> &'static str {
        "Bolts on sliding rails"
    }
    fn how(&self) -> &'static str {
        "Bolts with a head reach through slots into the next block. They hang on rails. When a key pushes the rails by five and a half nanometres, every head stands under a wide hole, and all let go at once."
    }
    fn shut(&self, _: f64) -> Faces {
        let pads = touching(Self::PADS);
        Faces { energy: pads.energy + BOLT.work / BOLT.area, strength: pads.strength + BOLT.force / BOLT.area }
    }
    fn open(&self, _: f64) -> Option<Faces> {
        Some(touching(Self::PADS))
    }
    fn depth(&self) -> f64 {
        6.05e-9
    }
    fn doubt(&self) -> &'static str {
        "They reach 6 nanometres deep into each block, too deep for the smallest ones. Every face needs millions of them, all without a flaw. The rails have to move after years at rest. And a crack may run through the hollow block beside the joint."
    }
}

impl Latch for Weld {
    fn name(&self) -> &'static str {
        "Faces that grow together"
    }
    fn how(&self) -> &'static str {
        "The hydrogen is taken off both faces just before they meet. Then they bond like one crystal."
    }
    fn shut(&self, _: f64) -> Faces {
        // Two in three bonds find a partner. A bond between two carbon atoms takes 3.6 eV to break, and there are 18 of them
        // in a square nanometre.
        let energy = 0.67 * 18e18 * 3.6 * EV;
        Faces { energy, strength: BREAKS }
    }
    fn open(&self, _: f64) -> Option<Faces> {
        None
    }
    fn doubt(&self) -> &'static str {
        "It never opens again. The car would be one piece, and recycling would mean the oven."
    }
}

impl Dots {
    /// Share of the face that is bare. The rest keeps its hydrogen.
    const BARE: f64 = 0.25;
}

impl Latch for Dots {
    fn name(&self) -> &'static str {
        "Faces that grow together in dots"
    }
    fn how(&self) -> &'static str {
        "The hydrogen is taken off a quarter of both faces, in a pattern of dots. To open the joint, an arm tears the dots apart."
    }
    fn shut(&self, block: f64) -> Faces {
        let (weld, pads) = (Weld.shut(block), touching(1.0 - Self::BARE));
        Faces {
            energy: Self::BARE * weld.energy + pads.energy,
            strength: Self::BARE * weld.strength + pads.strength,
        }
    }
    fn open(&self, block: f64) -> Option<Faces> {
        // Nothing weakens them first.
        Some(self.shut(block))
    }
    fn doubt(&self) -> &'static str {
        "Torn dots leave open bonds, which grab whatever comes next. And the tear may leave the joint and run into the block."
    }
}

impl Chains {
    /// Chains on a square metre: one for each square nanometre.
    const COUNT: f64 = 1e18;
    /// Carbon atoms along each chain.
    const LONG: f64 = 100.0;
    /// Force at which the weak link breaks, N. An ordinary bond bears about twice as much.
    const FORCE: f64 = 2.5e-9;

    /// Work to stretch a chain until its weak link breaks, J for each of its atoms.
    fn stored() -> f64 {
        // Pull that would double the length of a straight chain: 250 GPa on 0.18 nm².
        const STIFF: f64 = 45e-9;
        const PER_ATOM: f64 = 0.127e-9;
        // And before that, to pull it straight against the heat that coils it up: ten atoms turn as one, and lose the
        // freedom to point anywhere.
        const JOINT: f64 = 10.0;
        let heat = thermal_energy(T_ROOM);
        let straighten = heat * ((Self::FORCE * JOINT * PER_ATOM / heat).ln() - 1.0) / JOINT;
        Self::FORCE * Self::FORCE * PER_ATOM / (2.0 * STIFF) + straighten
    }
}

impl Latch for Chains {
    fn name(&self) -> &'static str {
        "Glue of long molecules"
    }
    fn how(&self) -> &'static str {
        "Chains of a hundred carbon atoms bridge the joint, one on each square nanometre. A crack has to stretch a whole chain before it breaks. Each chain has a weak link that ultraviolet light cuts, and diamond lets that light through."
    }
    fn shut(&self, _: f64) -> Faces {
        Faces { energy: Self::COUNT * Self::LONG * Self::stored(), strength: Self::COUNT * Self::FORCE }
    }
    fn open(&self, _: f64) -> Option<Faces> {
        // The chains keep the faces apart, so that little is left to hold them.
        Some(touching(0.1))
    }
    fn doubt(&self) -> &'static str {
        "Chains would have to be four times longer, and the layer of glue ten nanometres thick. Every joint needs new glue each time. Light has to reach all of it, but daylight must not."
    }
}

impl Latch for Charge {
    fn name(&self) -> &'static str {
        "Charged plates"
    }
    fn how(&self) -> &'static str {
        "Thin plates in both faces carry opposite charges. Without the charge, they let go."
    }
    fn shut(&self, _: f64) -> Faces {
        const VACUUM: f64 = 8.854e-12;
        // Diamond breaks down at about 1 V/nm. The plates are 2 nm apart, for less would leak.
        const FIELD: f64 = 1e9;
        const GAP: f64 = 2e-9;
        let pressure = 0.5 * VACUUM * FIELD * FIELD;
        let pads = touching(Bolts::PADS);
        Faces { energy: pads.energy + pressure * GAP, strength: pads.strength + pressure }
    }
    fn open(&self, _: f64) -> Option<Faces> {
        Some(touching(Bolts::PADS))
    }
    fn doubt(&self) -> &'static str {
        "Charge leaks away, and then the car falls apart."
    }
}

/// A joint that the page lets one tear.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Sample {
    /// Where it has bolts.
    pub name: &'static str,
    /// How strongly it holds, if what holds it is spread evenly.
    pub faces: Faces,
}

/// Joints to tear, and what they are for.
#[derive(Clone, Debug, Serialize)]
pub struct Samples {
    /// The joints, weakest first.
    pub joints: [Sample; 3],
    /// Stiffness of the blocks, Pa.
    pub modulus: f64,
    /// What the blocks themselves bear before their struts give way, Pa.
    pub block: f64,
    /// What a joint has to bear, Pa.
    pub needed: f64,
}

/// Clean faces, bolts as the factory is drawn, and bolts all over.
pub fn samples() -> Samples {
    let bolted = |share: f64| {
        let (pads, bolts) = (touching(1.0 - share * (1.0 - Bolts::PADS)), Bolts.shut(1.0));
        let bare = touching(Bolts::PADS);
        Faces {
            energy: pads.energy + share * (bolts.energy - bare.energy),
            strength: pads.strength + share * (bolts.strength - bare.strength),
        }
    };
    let frame = MaterialId::Frame.get();
    let lattice = frame.lattice(frame.fill);
    Samples {
        joints: [
            Sample { name: "No bolts", faces: bolted(0.0) },
            Sample { name: "As drawn", faces: bolted(crate::programme::Design::drawn().bolted) },
            Sample { name: "All over", faces: bolted(1.0) },
        ],
        modulus: lattice.modulus(),
        block: lattice.strength(),
        needed: NEEDED,
    }
}

/// The widest flaw at which faces that hold with this `energy` (J/m²) still bear what they need to, m.
pub fn widest_flaw(energy: f64, modulus: f64) -> f64 {
    2.0 * modulus * energy / (PI * NEEDED * NEEDED)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passed(latch: &dyn Latch) -> Vec<bool> {
        trials(latch, &Factory::demo()).iter().map(Trial::is_passed).collect()
    }

    /// What the page's test bench shows (`scripts/tear_joints.py`) against theory, for joints of any size.
    #[test]
    fn joints_tear_as_theory_says() {
        let data: serde_json::Value =
            serde_json::from_str(include_str!("../../../../web/assets/bench/joints.json")).unwrap();
        let number = |value: &serde_json::Value| value.as_f64().unwrap();
        let ratios: Vec<f64> = data["ratios"].as_array().unwrap().iter().map(number).collect();
        let peaks = |load: &str| -> Vec<f64> {
            data["loads"][load]["peaks"].as_array().unwrap().iter().map(number).collect()
        };
        // Lifted at one edge: the law that the factory's arms go by.
        let unit = Faces { energy: 1.0, strength: 1.0 };
        for (&ratio, share) in ratios.iter().zip(peaks("lift")) {
            let law = unit.share_from_an_edge(ratio, 1.0);
            assert!((0.7..1.2).contains(&(share / law)), "{share} against {law} at {ratio}");
        }
        // Pulled straight with a spot that has not bonded: all of the rest at once if it is small, and Griffith's law if not.
        let pull = peaks("pull");
        assert!((pull[0] / 0.9 - 1.0).abs() < 0.01, "{}", pull[0]);
        let griffith = Faces { energy: 1.0, strength: f64::MAX }.strength_with_flaw(0.1, 1.0);
        let long = number(&data["loads"]["pull"]["crack"]);
        assert!((0.9..1.0).contains(&(long / griffith)), "{long} against {griffith}");
        // Where the mesh ends and the theory of cracks takes over, they agree.
        for load in ["lift", "pull"] {
            let crack = number(&data["loads"][load]["crack"]) / ratios.last().unwrap().sqrt();
            assert!((peaks(load).last().unwrap() / crack - 1.0).abs() < 0.03, "{load}");
        }
    }

    #[test]
    fn every_idea_is_tried_on_every_size() {
        for latch in LATCHES {
            println!("{}", latch.name());
            for trial in trials(*latch, &Factory::demo()) {
                let Trial { block, holds, stops, opens, fills } = trial;
                println!(
                    "  {block:9.2e} m  holds {holds:8.2}  stops {stops:8.2}  opens {opens:9.3}  fills {fills:5.2}"
                );
            }
        }
        let count = |latch: &dyn Latch| passed(latch).iter().filter(|&&is_passed| is_passed).count();
        assert_eq!(count(&Bolts), 15, "bolts do at every size but the two smallest");
        let least = trials(&Bolts, &Factory::demo())
            .iter()
            .filter(|trial| trial.is_passed())
            .map(|trial| trial.block)
            .fold(1.0, f64::min);
        assert!((0.2e-6..0.5e-6).contains(&least), "the list of gaps says {least}");
        for latch in [&Plain as &dyn Latch, &Stalks, &Weld, &Dots, &Chains, &Charge] {
            assert!(count(latch) < 15, "{}", latch.name());
        }
    }

    /// What the list of gaps says about a crack a millimetre wide, in the middle of a joint and at its edge.
    #[test]
    fn a_crack_at_an_edge_is_worse() {
        let frame = MaterialId::Frame.get();
        let modulus = frame.lattice(frame.fill).modulus();
        let faces = Bolts.shut(1e-3);
        let [middle, edge] =
            [faces.strength_with_flaw(FLAW, modulus), faces.strength_with_edge_flaw(FLAW, modulus)]
                .map(|it| it / NEEDED);
        assert!((1.15..1.25).contains(&middle) && (0.72..0.82).contains(&edge), "{middle} {edge}");
        // The frame has no more diamond to give than latches on six faces of a small block take up.
        let per_face = 2.0 * Bolts.depth() * 0.595;
        let block = 0.815e-6;
        let share = per_face / block * (1.0 + 815.0 / 294.0 + 815.0 / 359.0);
        assert!((0.9..1.3).contains(&(share / frame.fill)), "{share} of a block");
    }

    /// What it takes to make the ideas work that come close.
    #[test]
    fn what_would_be_enough() {
        let needed = 4.3;
        // Chains so long, and a layer so thick: each atom of a chain takes up 0.027 nm³.
        let long = needed / (Chains::COUNT * Chains::stored());
        assert!((3.0..5.0).contains(&(long / Chains::LONG)), "{long} atoms");
        assert!((8.0..13.0).contains(&(0.027 * long)), "{} nm", 0.027 * long);
        // The share of bare dots.
        let share = needed / Weld.shut(1.0).energy;
        assert!((0.55..0.68).contains(&share), "{share}");
    }

    /// What the list of gaps says.
    #[test]
    fn a_slow_key_pushes_a_long_row_of_bolts() {
        // Time to open a joint: a tenth of a cycle of the smallest chambers with latches, about 2 ms at a car a day.
        let slow = BOLT.pushed(0.5 * BOLT.pitch / 2e-3);
        assert!((300.0..450.0).contains(&slow), "{slow}");
        let fast = BOLT.pushed(1.0);
        assert!((4.0..7.0).contains(&fast), "{fast}");
    }

    /// What the list of gaps says.
    #[test]
    fn bolts_have_a_fifth_to_spare() {
        let least = trials(&Bolts, &Factory::demo()).iter().map(|trial| trial.stops).fold(f64::INFINITY, f64::min);
        assert!((1.18..1.28).contains(&least), "{least}");
    }
}
