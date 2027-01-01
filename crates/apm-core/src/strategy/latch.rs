//! How blocks hold on to each other, and let go when they are asked to.

use serde::Serialize;

use crate::{
    Factory,
    joint::{DIAMOND_MODULUS, Faces, edge_energy},
    ladder,
    material::MaterialId,
    mill::{LAYER_HEIGHT, LAYERS},
    units::{EV, T_ROOM, thermal_energy},
};

// Beam loads per newton of peak brake force from scripts/weigh_car.py, 10 mm cells,
// at crash::OFFSET. Round-hole stresses are three times remote tension or once
// remote compression (G. Kirsch, 1898, Z. VDI 42, 797–807).
const PEAK: f64 =
    crate::crash::BRAKE.force() * crate::crash::HIGH * crate::crash::JOLT / crate::crash::BRAKE.friction;
/// Frame stress at a hole, Pa.
pub const NEEDED: f64 = PEAK * (3.0_f64 * 0.45365e6).max(1.48466e6) / 397990.0;
const SKIN: f64 = PEAK * (3.0_f64 * 1.12690e6).max(3.18078e6) / 397990.0;

fn loads() -> [(f64, f64); 2] {
    [(MaterialId::Frame, NEEDED), (MaterialId::Skin, SKIN)].map(|(kind, stress)| {
        let solid = kind.get();
        (solid.lattice(solid.fill).modulus(), stress)
    })
}

/// Minimum fracture energy for both frame and skin, J/m².
pub fn required_energy() -> f64 {
    loads().map(|(e, stress)| edge_energy(stress, FLAW, e)).into_iter().fold(0.0, f64::max)
}

/// The widest spot that may have failed to bond, m. We take it to lie at an edge, where it does the most harm.
pub(crate) const FLAW: f64 = 1e-3;
/// Stress proxy for a weld, from the net pull on the simulated neck, Pa.
/// One fast pull gives no lifetime or perfect-crystal strength.
const BREAKS: f64 = NET_FORCE / 2.13e-18;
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
        let shut = latch.shut(block);
        let shut = Faces { energy: shut.energy.min(HOLLOW), ..shut };
        let bears = |flaw| {
            loads()
                .into_iter()
                .map(|(e, stress)| shut.strength_with_edge_flaw(flaw, e) / stress)
                .fold(f64::INFINITY, f64::min)
        };
        Self {
            block,
            holds: bears(FLAW.min(block)),
            stops: bears(FLAW),
            opens: latch.open(block).map_or(0.0, |faces| super::grip::opening_margin(chamber, faces)),
            fills: 2.0 * latch.depth() / (THICK * block),
        }
    }
}

/// Radius of an arm at its shoulder, in lengths of the chamber.
const ARM: f64 = super::grip::GIRTH[0][0];

/// How hard an arm in a chamber of `chamber` metres may be stretched where it bends, Pa. Arms are of solid diamond, built from blocks with
/// bolts, and one spot at the edge has not bonded: a millimetre wide, or a tenth as wide as the arm if that is less. The solid phase sets a second limit.
pub fn arm_bears(chamber: f64) -> f64 {
    section_bears(chamber, ARM)
}

/// A smaller section also requires a smaller unbonded strip.
pub(super) fn section_bears(chamber: f64, radius: f64) -> f64 {
    let flaw = FLAW.min(0.2 * radius * chamber);
    Bolts.shut(chamber).strength_with_edge_flaw(flaw, DIAMOND_MODULUS).min(MaterialId::Frame.get().strength)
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
pub(crate) struct Bolts;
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

/// Extrapolation from a simulated slice to a whole bolt.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Bolt {
    /// Area of the joint that belongs to it, m².
    pub area: f64,
    /// Estimated peak after subtracting the load before contact, N.
    pub force: f64,
    /// Estimated work including losses, J.
    pub work: f64,
    /// From one bolt to the next along a rail, m. It has to go half as far to let go.
    pub pitch: f64,
}

// out/trials/bolt-pull-1.txt, the lower of two 32/72 pulls on a 12-layer slice.
// Approximate the bath load by the mean before contact (bins 3–16), held through
// 15.6 Å. The 609 eV is gross drive work. Subtracting a baseline still leaves heat.
const DRAG: f64 = 7.579e-9;
const NET_FORCE: f64 = 138e-9 - DRAG;

/// Estimate for a 41-layer head, assuming force and work scale with length.
/// The pitch includes three layers of clearance at both ends of the exit.
/// A slide on the 8/24 slice measures neither this force nor a rail's safe length.
pub const BOLT: Bolt = {
    const SLICES: f64 = (LAYERS - 6.0) / 2.0 / 12.0;
    const PITCH: f64 = LAYERS * LAYER_HEIGHT;
    const ROW: f64 = 2.0 * std::f64::consts::SQRT_2 * LAYER_HEIGHT;
    Bolt {
        area: 14.0 * ROW * PITCH,
        force: SLICES * NET_FORCE,
        work: SLICES * (609.0 * EV - DRAG * 15.6e-10),
        pitch: PITCH,
    }
};

impl Bolt {
    /// Mean speed of the key, m/s. The window is from apm_scene::factory::latch::SLIDES.
    pub fn key_speed(self, period: f64) -> f64 {
        self.pitch / (2.0 * period * (f64::from(crate::schedule::KEY) - 0.0002))
    }

    /// Maximum drag per bolt, N, for a pushed rail with distributed friction.
    /// Model in physics/mechanics/bath.py (2026). Buckling load 18.6 EI/L²
    /// shared by all bolts. The boundary condition is an assumption.
    pub fn drag_limit(self, count: f64) -> f64 {
        let width = 8.0 * 2.0 * std::f64::consts::SQRT_2 * LAYER_HEIGHT;
        let height = 8.0 * LAYER_HEIGHT;
        let bending = DIAMOND_MODULUS * width * height.powi(3) / 12.0;
        18.6 * bending / ((self.pitch * count).powi(2) * count)
    }
}

impl Bolts {
    /// Raised lands cover one percent so an open joint can peel at the stem.
    const PADS: f64 = 0.01;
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
        (16.0 + 8.0) * 2.0 * LAYER_HEIGHT // lip and head pocket in apm_geom::latch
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
        "The chains do too little work as they stretch. Every joint needs new glue each time. Light has to reach all of it, but daylight must not."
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
        use super::grip::VACUUM;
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

    /// What a crack a millimetre wide does in the middle of a joint and at its edge.
    #[test]
    fn a_crack_at_an_edge_is_worse() {
        let frame = MaterialId::Frame.get();
        let modulus = frame.lattice(frame.fill).modulus();
        let faces = Bolts.shut(1e-3);
        let [middle, edge] =
            [faces.strength_with_flaw(FLAW, modulus), faces.strength_with_edge_flaw(FLAW, modulus)]
                .map(|it| it / NEEDED);
        assert!(middle > edge && edge > 1.0);
        // The frame has no more diamond to give than latches on six faces of a small block take up.
        let per_face = 2.0 * Bolts.depth() * 0.595;
        let block = 0.815e-6;
        let share = per_face / block * (1.0 + 815.0 / 294.0 + 815.0 / 359.0);
        assert!((0.9..1.3).contains(&(share / frame.fill)), "{share} of a block");
    }

    #[test]
    fn a_full_joint_stops_a_crack_in_both_materials() {
        let [plain, drawn, full] = samples().joints.map(|joint| joint.faces.energy);
        let need = required_energy();
        println!("joint energy J/m² plain {plain}, drawn {drawn}, need {need}, full {full}");
        assert!(plain < drawn && drawn < need && need < full.min(HOLLOW));
        for (e, stress) in loads() {
            let limit = Faces { energy: need, strength: f64::MAX }.strength_with_edge_flaw(FLAW, e);
            assert!(limit >= stress * (1.0 - 1e-12));
        }
        assert!(Chains.shut(1.0).energy < need && Dots.shut(1.0).energy < need);
    }

    #[test]
    fn the_slide_does_not_qualify_a_long_rail() {
        let last = |f: Factory| BOLT.key_speed(f.stage(f.stages - 1).period);
        println!(
            "key m/s film {}, stock {}, N each at 300 {}",
            last(Factory::demo()),
            last(Factory::stocked()),
            BOLT.drag_limit(300.0)
        );
        assert!(25.0 > 100.0 * last(Factory::demo()));
        // A hypothetical 1 nN apiece fits three pitches but fails at four.
        assert!(BOLT.drag_limit(3.0) > 1e-9 && BOLT.drag_limit(4.0) < 1e-9);
        assert!(BOLT.drag_limit(300.0) < 1e-14);
        // Full head, 32/72, seed 1, 100.089 m/s. Mean of the second
        // period in mend/mechanics/full-two.txt, not a static friction limit.
        let transient = 6.058e-9;
        assert!(BOLT.drag_limit(1.0) > transient && BOLT.drag_limit(2.0) < transient);
    }

    #[test]
    fn the_neck_area_and_pitch_give_different_stresses() {
        const {
            assert!(BOLT.force / BOLT.area < BREAKS);
            assert!(BOLT.work < 609.0 * EV * (LAYERS - 6.0) / 24.0);
        }
        assert!(arm_bears(Factory::demo().chamber[0]) > crate::crash::BRAKE.collars()[1]);
    }
}
