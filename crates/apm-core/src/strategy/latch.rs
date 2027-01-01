//! How blocks hold on to each other, and let go when they are asked to.

use serde::Serialize;

use crate::{
    Factory,
    joint::{DIAMOND_MODULUS, Faces, edge_energy},
    ladder,
    material::MaterialId,
    mill::{DIAMOND, LAYER_HEIGHT, LAYERS, TILE, TILES},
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
            fills: 2.0 * latch.depth() / (ASPECT * block),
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

/// Mill pattern, counted in diamond rows across a rail and pairs into the face.
/// Dimensions of the 32/72 specimen (apm-md/examples/bolt.rs, 2026).
pub mod pattern {
    use super::*;

    /// Half widths of neck, head, lip opening and channel, in rows.
    pub const WIDTHS: [i32; 4] = [2, 4, 3, 5];
    /// Lip, pocket, head and rail thicknesses in pairs. Centre the head in its pocket.
    pub const LIP: i32 = 16;
    /// Depth behind the lip.
    pub const BEHIND: i32 = 8;
    /// Rail and head.
    pub const THICK: i32 = 4;
    /// Back of rail to far side of head.
    pub const TALL: i32 = 2 * LIP + BEHIND + THICK;
    /// Leave four rows of diamond between the channels.
    pub const APART: i32 = 2 * (WIDTHS[3] + WIDTHS[0]);
    /// One mill makes this many rails side by side.
    pub const RAILS: usize = (TILE * TILES[0]) as usize / APART as usize;
    /// Width of a mill piece, including the backing behind the slots, m.
    pub const BACK: f64 = TILE * TILES[1] * 2.0 * LAYER_HEIGHT;
    /// The last layer with a head must end on a wall. Leave at least three layers free at either end.
    pub const fn head(layers: usize) -> usize {
        ((layers - 6) / 2 - 1) | 1
    }

    /// The computer is in the middle band of products/car.rs, split into thirds thirteen more times.
    pub const COMPUTER: [f64; 3] = {
        let parts = 3_u32.pow(crate::factory::CAR_STAGES - 1) as f64;
        [1.30 / parts, (0.935 - 0.63) / parts, (0.86 - 0.29) / parts]
    };
    /// Three presses between mill and shelf, three pieces to an edge at each.
    pub const FILM: usize = (COMPUTER[1] / 27.0 / LAYER_HEIGHT).round() as usize;
    /// Four layers for the front stop and two for clearance at the far end.
    pub const STOP: f64 = 4.0 * LAYER_HEIGHT;
    /// Rail movement plus the two ends.
    pub const ENDS: f64 = STOP + 2.0 * LAYER_HEIGHT;
    /// Fraction of a cycle to seat the part before driving the key.
    pub const SEAT: f32 = 0.0002;
}
use pattern::*;

/// Nominal head in the pull estimate.
pub const BOLT: Bolt = Bolt::cut(LAYERS as usize);
/// Head in the computer block.
pub const FILMED: Bolt = Bolt::cut(FILM);

impl Bolt {
    /// Scale the net pull and work of the twelve-layer specimen by head length.
    pub const fn cut(layers: usize) -> Self {
        let slices = head(layers) as f64 / 12.0;
        let pitch = layers as f64 * LAYER_HEIGHT;
        Self {
            area: APART as f64 * DIAMOND * pitch,
            force: slices * NET_FORCE,
            work: slices * (609.0 * EV - DRAG * 15.6e-10),
            pitch,
        }
    }

    /// Mean speed of the key, m/s. The window is from apm_scene::factory::latch::SLIDES.
    pub fn key_speed(self, period: f64) -> f64 {
        self.pitch / (2.0 * period * (f64::from(crate::schedule::KEY - SEAT)))
    }

    /// Maximum drag per bolt, N, for a pushed rail with distributed friction.
    /// Model in physics/mechanics/bath.py (2026). Buckling load 18.6 EI/L²
    /// shared by all bolts. The boundary condition is an assumption.
    pub fn drag_limit(self, count: f64) -> f64 {
        let width = 2.0 * WIDTHS[1] as f64 * DIAMOND;
        let height = 2.0 * THICK as f64 * LAYER_HEIGHT;
        let bending = DIAMOND_MODULUS * width * height.powi(3) / 12.0;
        18.6 * bending / ((self.pitch * count).powi(2) * count)
    }
}

/// Complete mill pieces on a face. Rail ends face the key. The two side
/// strips belong to the crossing faces. All lengths here are metres.
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    /// Groups of rails across the joint.
    pub groups: usize,
    /// Heads along each rail.
    pub heads: usize,
    area: f64,
    bolt: Bolt,
}

impl Panel {
    /// Fit whole pieces only. At the far end the bar slides into an empty pocket.
    pub fn new([across, along]: [f64; 2], bolt: Bolt) -> Self {
        let width = RAILS as f64 * bolt.area / bolt.pitch;
        Self {
            groups: ((across - 2.0 * BACK) / width).floor() as usize,
            heads: ((along - ENDS) / bolt.pitch - 0.5).floor() as usize,
            area: across * along,
            bolt,
        }
    }

    /// Rails run up on the ends, towards the window underneath and along the length on the sides.
    /// Each edge belongs to exactly one of its neighbours.
    pub fn block([x, y, z]: [f64; 3], bolt: Bolt) -> [Self; 3] {
        [[z, y], [x, z], [y, x]].map(|sides| Self::new(sides, bolt))
    }

    /// Fingers on one comb.
    pub fn rails(self) -> usize {
        self.groups * RAILS
    }

    /// Heads under load. Use floating point for metre-wide faces on 32-bit machines.
    pub fn bolts(self) -> f64 {
        self.rails() as f64 * self.heads as f64
    }

    /// Give no credit for adhesion around the edges.
    pub fn shut(self) -> Faces {
        let density = self.bolts() / self.area;
        let pads = touching(Bolts::PADS);
        Faces {
            energy: pads.energy + density * self.bolt.work,
            strength: pads.strength + density * self.bolt.force,
        }
    }

    /// Force at the comb, N, assuming the same resistance at every head.
    pub fn key(self, drag: f64) -> f64 {
        self.bolts() * drag
    }

    /// Maximum drag per head, N. On closing a clean fingertip must pull a rail.
    /// On opening, the same rail must stand the push without buckling.
    pub fn limit(self) -> f64 {
        if self.bolts() == 0.0 {
            return 0.0;
        }
        let tip = 2.0 * WIDTHS[0] as f64 * DIAMOND * (THICK - 2) as f64 * 2.0 * LAYER_HEIGHT;
        let count = self.heads as f64;
        self.bolt.drag_limit(count).min(Faces::clean().strength * tip / count)
    }
}

/// Diamond in one pitch of one rail and the two blocks around it, m³.
/// Count rectangular strips as in apm-geom latch::Cut. Include all of the
/// backing. No allowance for hydrogen, end stops, or the frame between faces.
pub const fn volumes(layers: usize) -> [f64; 3] {
    let [neck, head_width, open, room] = WIDTHS;
    let lip = (APART - 2 * open) * LIP;
    let hole = (APART - 2 * room) * LIP;
    let guide = APART * ((TILES[1] * TILE) as i32 - LIP - BEHIND) + (APART - 2 * room) * BEHIND + lip;
    let bar = 2 * head_width * THICK;
    let bolt = bar + 2 * neck * (TALL - 2 * THICK);
    let n = layers as i32;
    let h = head(layers) as i32;
    let unit = DIAMOND * 2.0 * LAYER_HEIGHT * LAYER_HEIGHT;
    [
        (guide * n - (lip - hole) * (n - h)) as f64 * unit,
        (guide * n) as f64 * unit,
        (bar * n + bolt * h) as f64 * unit,
    ]
}

/// A block inside a regular stack owns one joint per axis, counting each shared face once.
/// Each group of six heads takes one slotted piece, one guide and one set of rails.
#[derive(Clone, Copy, Debug)]
pub struct Stock {
    /// Pieces required from each of the three mills.
    pub each: f64,
    /// Mass of the three cuts in kg.
    pub kg: [f64; 3],
    /// Minimum solid fraction occupied by these parts alone.
    pub fill: f64,
}

impl Stock {
    /// Plate stock per block. Keep the structural core separate when quoting weight.
    pub fn for_block(size: [f64; 3], layers: usize) -> Self {
        let heads = Panel::block(size, Bolt::cut(layers)).into_iter().map(Panel::bolts).sum::<f64>();
        let volume = volumes(layers).map(|v| v * heads);
        Self {
            each: heads / RAILS as f64,
            kg: volume.map(|v| v * MaterialId::Frame.get().density),
            fill: volume.iter().sum::<f64>() / size.iter().product::<f64>(),
        }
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
        "Bolts with a head reach through slots into the next block. They hang on rails. A comb pulls the rails against a stop to lock them. To open the joint it pushes them half a pitch, until every head lines up with a hole."
    }
    fn shut(&self, _: f64) -> Faces {
        let pads = touching(Self::PADS);
        Faces { energy: pads.energy + BOLT.work / BOLT.area, strength: pads.strength + BOLT.force / BOLT.area }
    }
    fn open(&self, _: f64) -> Option<Faces> {
        Some(touching(Self::PADS))
    }
    fn depth(&self) -> f64 {
        (LIP + BEHIND) as f64 * 2.0 * LAYER_HEIGHT
    }
    fn doubt(&self) -> &'static str {
        "The crack estimate assumes that all the work of a fast pull resists tearing. Full plates weigh more than the smallest frame blocks. A long rail can buckle when the key pushes it. We need the force after years at rest."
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

/// Clean faces, the computer joint in the film, and the nominal infinite array.
pub fn samples() -> Samples {
    let film = Panel::block(COMPUTER, FILMED)[1];
    let frame = MaterialId::Frame.get();
    let lattice = frame.lattice(frame.fill);
    Samples {
        joints: [
            Sample { name: "No bolts", faces: Faces::clean() },
            Sample { name: "As drawn", faces: film.shut() },
            Sample { name: "All over", faces: Bolts.shut(1.0) },
        ],
        modulus: lattice.modulus(),
        block: lattice.strength(),
        needed: NEEDED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Full head under continuous lips at 100.089 m/s, second repeat of
    // mend/mechanics/full-two.txt (2026). Service drag is unknown.
    const FAST: f64 = 6.058e-9;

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
    }

    #[test]
    fn mass_and_drag_limit_the_joint_even_when_the_heads_hold() {
        let factory = Factory::demo();
        let size = crate::store::Gate::of(&factory).block;
        let frame = MaterialId::Frame.get();
        for (block, layers) in [(COMPUTER, FILM), (size, LAYERS as usize)] {
            let stock = Stock::for_block(block, layers);
            println!("block {block:?} stock {stock:?}");
            assert!(stock.fill > frame.fill);
            for face in Panel::block(block, Bolt::cut(layers)) {
                println!(
                    "{} rails x {} heads: {} J/m², key {} N at fast drag, limit {} N/head",
                    face.rails(),
                    face.heads,
                    face.shut().energy,
                    face.key(FAST),
                    face.limit()
                );
                assert!(face.shut().energy > required_energy());
                assert!(face.limit() < FAST);
                assert!(face.bolts() * face.bolt.area <= face.area);
            }
        }
        // Let permanent groups occupy the same envelope. Charge all
        // plate mass against the truss and give it no stiffness.
        let mut first = None;
        for n in [1, 3, 9, 27] {
            let block = size.map(|s| s * n as f64);
            let stock = Stock::for_block(block, LAYERS as usize);
            println!("group {n}: {stock:?}");
            if frame.fill <= stock.fill {
                continue;
            }
            let panels = Panel::block(block, BOLT);
            let mut margin = f64::INFINITY;
            for (kind, stress) in [(MaterialId::Frame, NEEDED), (MaterialId::Skin, SKIN)] {
                let solid = kind.get();
                let modulus = solid.lattice(solid.fill - stock.fill).modulus();
                for face in panels {
                    margin = margin.min(face.shut().strength_with_edge_flaw(FLAW, modulus) / stress);
                }
            }
            println!("group {n} weakest stress margin {margin}");
            if margin < 1.0 {
                continue;
            }
            first = Some(n);
            for face in panels {
                println!(
                    "{} rails × {} heads, fast key {} N, limit {} N/head",
                    face.rails(),
                    face.heads,
                    face.key(FAST),
                    face.limit()
                );
                assert!(face.limit() < FAST);
            }
            // In a filled interior, each pair of plate pieces replaces two
            // plain pieces. Each set of rails takes one extra mill cycle.
            let blocks = (27 * n as usize).pow(3) as f64;
            let extra = stock.each / blocks;
            let share = stock.each / (blocks + stock.each);
            let mass = stock.fill / crate::mill::FILLED * crate::plan::CAR;
            println!("plate stock {mass} kg/car at mean fill, extra cycles {extra}, mills per cut {share}");
            assert!(3.0 * share < 1.0);
            break;
        }
        assert_eq!(first, Some(9));
    }

    #[test]
    fn a_full_joint_stops_a_crack_in_both_materials() {
        let [plain, drawn, full] = samples().joints.map(|joint| joint.faces.energy);
        let need = required_energy();
        let sparse = crate::programme::Design::drawn().bolted;
        let ninth = sparse * full + (1.0 - sparse) * plain;
        println!("sparse {ninth} J/m²");
        assert!(ninth < need);
        println!("joint energy J/m² plain {plain}, drawn {drawn}, need {need}, full {full}");
        assert!(plain < need && need < drawn && drawn < full.min(HOLLOW));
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
        assert!(BOLT.drag_limit(1.0) > FAST && BOLT.drag_limit(2.0) < FAST);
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
