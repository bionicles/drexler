//! Permanent joints inside a part or body, and alternatives.

use serde::Serialize;

use crate::{
    Factory,
    joint::{DIAMOND_MODULUS, Faces, edge_energy},
    ladder,
    material::MaterialId,
    mill::{DIAMOND, LAYER_HEIGHT, LAYERS, TILE, TILES},
    units::{T_ROOM, thermal_energy},
};

/// Trial share of outward bonds that find a partner.
pub const MATCH: f64 = 2. / 3.;
/// Load factor in the seven beam cases.
pub const LOAD_FACTOR: f64 = 1.5;
/// Largest seam flaw allowed in a solid member, m. Design target.
pub const FLAW: f64 = 1e-6;
/// Local tension, Pa. body/body.py (10 mm car grid, window, 1 mm slit).
/// Take the worse of frame and strip net. Both include LOAD_FACTOR.
/// Allow another factor two at the node shoulder, pending a local test.
pub const NEEDED: f64 = 2.0 * 468.481e6_f64.max(676.130e6);

/// Work needed at a seam across solid diamond, J/m².
pub const fn required_energy() -> f64 {
    edge_energy(NEEDED, FLAW, DIAMOND_MODULUS)
}

/// Each atom shares four bonds. Divide atomisation heat
/// by two for a mean bond energy. Cox, Wagman & Medvedev (1984),
/// https://webbook.nist.gov/cgi/cbook.cgi?ID=C7440440&Mask=1
const BOND: f64 = (716.68e3 - crate::carbon::DIAMOND) / (2.0 * crate::units::N_A);

/// One outward bond per triangular (111) cell of side a/√2.
/// `matched` counts sites across the whole seam, including voids.
pub(super) fn weld(matched: f64) -> Faces {
    let sites = 4.0 / (3.0_f64.sqrt() * DIAMOND.powi(2));
    Faces { energy: matched * sites * BOND, strength: matched * MaterialId::Frame.get().strength }
}
/// Pull-in distance for flat parallel ends, m. At instability the
/// gradient of the Hamaker pressure equals the spring stiffness E/L.
/// Hamaker (1937), doi:10.1016/S0031-8914(37)80203-7.
pub fn capture() -> f64 {
    let k = DIAMOND_MODULUS / crate::material::MEMBER;
    let gap = (crate::mill::HAMAKER_DIAMOND / (2. * std::f64::consts::PI * k)).sqrt().sqrt();
    gap + crate::mill::adhesion_strength(gap) / k
}

/// Largest initial mismatch in metres if the stored stretch energy
/// can drive the same crack. Both faces together give one compliant span.
pub fn mismatch() -> f64 {
    let spare = (grown_face(1.).energy - required_energy()).max(0.);
    (2. * crate::material::MEMBER * spare / DIAMOND_MODULUS).sqrt()
}

/// H removals across the internal faces of a dense parent after n finer
/// presses. Two planes per axis, nine contacts each, both sides counted.
pub fn takers(n: i32) -> f64 {
    18. * MATCH * crate::mill::CAPS.total() * 9f64.powi(n)
}

/// Thickness of a block as a share of its length: that of a block from a mill.
const ASPECT: f64 = LAYERS * LAYER_HEIGHT / (TILES[0] * TILE * DIAMOND);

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
    /// Load margin for a flaw no larger than the block or the design flaw.
    pub holds: f64,
    /// The same for a one micrometre edge flaw.
    pub stops: f64,
    /// A permanent seam has no opening requirement.
    pub permanent: bool,
    /// Margin when opening is required.
    pub opens: f64,
    /// Share of the block's thickness that is taken up by the latches in its top and in its bottom.
    pub fills: f64,
}

impl Trial {
    /// Check thickness and pull, then peeling for removable joints.
    pub fn is_passed(&self) -> bool {
        self.fills <= Self::ROOM && self.holds >= 1.0 && self.stops >= 1.0 && (self.permanent || self.opens >= 1.0)
    }

    /// The most that latches may take up. Our choice.
    const ROOM: f64 = 0.25;

    /// Tries `latch` on blocks of this size, opened by an arm in a chamber of `chamber` metres.
    pub fn new(latch: &dyn Latch, block: f64, chamber: f64) -> Self {
        let shut = latch.shut(block);
        let bears = |flaw| shut.strength_with_edge_flaw(flaw, DIAMOND_MODULUS) / NEEDED;
        Self {
            block,
            holds: bears(FLAW.min(block)),
            stops: bears(FLAW),
            permanent: latch.open(block).is_none(),
            opens: latch.open(block).map_or(0.0, |faces| super::grip::opening_margin(chamber, faces)),
            fills: 2.0 * latch.depth() / (ASPECT * block),
        }
    }
}

/// Radius of an arm at its shoulder, in lengths of the chamber.
const ARM: f64 = super::grip::GIRTH[0][0];

/// Maximum bending stress at a grown shoulder, Pa.
pub fn arm_bears(chamber: f64) -> f64 {
    section_bears(chamber, ARM)
}

/// A smaller section also requires a smaller unbonded strip.
pub(super) fn section_bears(chamber: f64, radius: f64) -> f64 {
    let flaw = FLAW.min(0.2 * radius * chamber);
    grown_face(1.0).strength_with_edge_flaw(flaw, DIAMOND_MODULUS).min(MaterialId::Frame.get().strength)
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

/// Both faces stripped of hydrogen, so that they grow together.
struct Weld;
/// The same, but only in a pattern of dots.
struct Dots;
/// Long molecules, each with a weak link that light can cut.
struct Chains;
/// Plates with opposite charges.
struct Charge;

/// The plant grows all joints inside a body or part.
pub const CHOICE: &dyn Latch = &Weld;

/// Alternatives still under comparison.
pub const LATCHES: &[&dyn Latch] = &[CHOICE, &Plain, &Stalks, &Dots, &Chains, &Charge];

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

/// A solid patch with two sites in three paired. The work available per
/// square metre of the joint scales with the area covered by patches.
pub fn grown_face(coverage: f64) -> Faces {
    weld(coverage * MATCH)
}

impl Latch for Weld {
    fn name(&self) -> &'static str {
        "Grown body, removable parts"
    }
    fn how(&self) -> &'static str {
        "Remove hydrogen at matching sites on two crystal faces. Press them together to make new bonds."
    }
    fn shut(&self, _: f64) -> Faces {
        grown_face(1.0)
    }
    fn open(&self, _: f64) -> Option<Faces> {
        None
    }
    fn doubt(&self) -> &'static str {
        "A tilted or dirty face may miss too many bonds. Only whole bodies and parts can be reused."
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
        let pads = touching(0.01);
        Faces { energy: pads.energy + pressure * GAP, strength: pads.strength + pressure }
    }
    fn open(&self, _: f64) -> Option<Faces> {
        Some(touching(0.01))
    }
    fn doubt(&self) -> &'static str {
        "Charge leaks away, and then the car falls apart."
    }
}

/// A joint that the page lets one tear.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Sample {
    /// Which contacts are present.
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
    /// Stiffness under a carrying pad, Pa.
    pub pad_modulus: f64,
    /// What the blocks themselves bear before their struts give way, Pa.
    pub block: f64,
    /// What a joint has to bear, Pa.
    pub needed: f64,
}

/// The same solid member with three different surfaces.
pub fn samples() -> Samples {
    Samples {
        joints: [
            Sample { name: "Capped", faces: Faces::clean() },
            Sample { name: "Half covered", faces: grown_face(0.5) },
            Sample { name: "Full seam", faces: grown_face(1.0) },
        ],
        modulus: DIAMOND_MODULUS,
        pad_modulus: super::grip::modulus(),
        block: MaterialId::Frame.get().strength,
        needed: NEEDED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_cuts_per_axis_leave_only_the_outer_six_faces_capped() {
        let caps = crate::mill::CAPS.total();
        let mut removed = 0.;
        for j in 0..17 {
            removed = 27. * removed + takers(j);
            let side = 3f64.powi(j + 1);
            let internal = caps * (side.powi(3) - side.powi(2));
            assert!((removed / internal - MATCH).abs() < 1e-12);
        }
    }

    #[test]
    fn pull_in_is_the_minimum_separation_of_the_unloaded_ends_at_equilibrium() {
        let distance = |gap| gap + crate::mill::adhesion_strength(gap) * crate::material::MEMBER / DIAMOND_MODULUS;
        let min = (1..10000).map(|i| distance(i as f64 * 1e-12)).fold(f64::INFINITY, f64::min);
        assert!((min / capture() - 1.).abs() < 1e-6);
        assert!(capture() < mismatch());
    }

    #[test]
    fn a_longer_edge_crack_defeats_the_seam() {
        let seam = grown_face(1.0);
        let limit = seam.energy / edge_energy(NEEDED, 1.0, DIAMOND_MODULUS);
        assert!(limit > FLAW && limit < 3. * FLAW);
        assert!(trials(CHOICE, &Factory::demo()).iter().all(Trial::is_passed));
        assert!(trials(&Plain, &Factory::demo()).iter().all(|t| !t.is_passed()));
    }
}
