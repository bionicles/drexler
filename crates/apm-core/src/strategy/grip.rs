//! How the hands of arms hold parts, and let go of them.
//!
//! A hand has to hold a part while it is moved as fast as arms move, and it must lose it to the joint where the part belongs. Pickup
//! must overcome the weaker contact with a shelf.

use std::f64::consts::PI;

use serde::Serialize;

use super::latch::{grown_face, section_bears, touching};
use crate::{
    Factory,
    factory::{GARAGE, GARAGE_PERIOD, PRODUCT_FILL},
    joint::Faces,
    material::{MATERIALS, MaterialId},
    mill::{adhesion_energy, adhesion_strength},
};

/// Lengths from joint to joint, in chamber lengths. Design dimensions in machines.rs.
pub const LINKS: [f64; 2] = [0.239, 0.182];
/// Radii at each end, starting at the shoulder.
pub const GIRTH: [[f64; 2]; 2] = [[0.0185, 0.015], [0.0145, 0.0085]];
/// Distance from wrist to pad face.
pub const DROP: f64 = 0.020;

/// Largest offset of the top fixture towards a side arm. At least half a
/// pad remains between its centre and the edge of even the narrowest cell.
pub const SIDE: f64 = 0.0304;

/// Hand dimensions in chamber lengths, shared with apm_geom::machines.
/// Size the round stem for twice the peel load in the smallest room.
/// At 0.007 chamber lengths it bears only 1.72 times that load.
pub const STEM: f64 = 0.0075;
/// Width along the arm rail.
pub const WIDTH: f64 = 0.018;
/// Width across it.
pub const DEPTH: f64 = 0.028;
/// Half the distance between pad centres.
pub const SPACING: f64 = 0.021;

/// Acceleration allowance in the 30 s film, m/s². The largest sampled values in
/// scripts/carry.py are 76.45 for the load and 207.24 for any link.
pub const PUSH: f64 = 80.0;
const EMPTY: f64 = 210.0;
pub(crate) const G: f64 = 9.81;
const SIZE: f64 = GARAGE[0];
const LENGTH: f64 = SIZE * PRODUCT_FILL / 3.0;
const HEIGHT: f64 = 0.63;
const WIDE: f64 = 0.58;
const MOTOR: crate::material::Material = MATERIALS[MaterialId::Motor as usize];
const FULL: f64 = LENGTH * HEIGHT * WIDE * MOTOR.density * MOTOR.fill;
const SURELY: f64 = 2.0;

// At most a tenth of the pad width may be unbonded. Discard a strip on
// every edge so the remaining contact is symmetric even for a single defect.
struct Pads {
    flaw: f64,
    area: f64,
    x: f64,
    z: f64,
}

impl Pads {
    const fn new(size: f64) -> Self {
        let flaw = FLAW.min(0.1 * WIDTH * size);
        let w = WIDTH * size - 2.0 * flaw;
        let d = DEPTH * size - 2.0 * flaw;
        let s = SPACING * size;
        Self { flaw, area: 2.0 * w * d, x: (s + w / 2.0) / (s * s + w * w / 12.0), z: 6.0 / d }
    }

    // Axial force plus the two moments times distance from the neutral axis
    // divided by second moment of area. The result is the equivalent straight pull.
    const fn pull(&self, force: f64, mx: f64, mz: f64) -> f64 {
        force + self.z * mx + self.x * mz
    }
}

/// Upper bounds for one stage, including the weight of a partly filled block.
#[derive(Clone, Copy, Debug)]
pub struct Load {
    /// Heaviest payload allowed, kg.
    pub mass: f64,
    /// Combined weight and inertial force, N.
    pub force: f64,
    /// Equivalent straight pull including tilt, N.
    pub pull: f64,
    /// Straight pull the four pairs of pads bear together, N.
    pub capacity: f64,
    /// Peak edge stress on the remaining pad area, Pa.
    pub edge: f64,
    /// Maximum of applied stress divided by allowance along both links and stem.
    pub arm_fraction: f64,
    /// Stress at the hand stem, Pa.
    pub stem: f64,
    /// Mean pressure on the sled needed to accelerate the links and payload, Pa.
    pub drive: f64,
}

struct Payload {
    mass: f64,
    weight: f64,
    inertia: f64,
    mx: f64,
    mz: f64,
}

const fn payload(size: f64, period: f64) -> Payload {
    let scale = size / SIZE;
    // Garage figures from weigh_car.py and the fixtures in carry.py.
    // Each lever bounds the largest mass times offset divided by 153 kg.
    // In feeders density cannot exceed the motor's. Integrating over just one
    // half-box bounds the first moment about its centre by full mass × side/8.
    // The vertical lever measured down from the top has one sign everywhere.
    let (kg, x, y, z) = if scale > 0.5 {
        (153.0, 0.12, 0.35, 0.015)
    } else {
        (FULL, LENGTH / 8.0, HEIGHT / 2.0, WIDE / 8.0 + SIDE * SIZE)
    };
    let mass = kg * scale * scale * scale;
    let weight = mass * G;
    let speed = GARAGE_PERIOD / period;
    let inertia = mass * PUSH * speed * speed / scale;
    let mx = scale * ((weight + inertia) * z + inertia * y);
    let mz = scale * ((weight + inertia) * x + inertia * y);
    Payload { mass, weight, inertia, mx, mz }
}

/// Highest edge pressure across the car factory at this many seconds per car.
/// The pads lose proportionally more area inward, but gravity matters less.
pub const fn required(period: f64) -> f64 {
    let mut size = SIZE;
    let mut highest = 0.0_f64;
    let mut stage = 0;
    while stage < crate::factory::CAR_STAGES {
        let p = payload(size, period);
        let pads = Pads::new(size);
        highest = highest.max(pads.pull(p.weight + p.inertia, p.mx, p.mz) / pads.area);
        size /= 3.0;
        stage += 1;
    }
    highest
}

/// Design bound for the film clock, Pa.
pub const NEEDED: f64 = required(GARAGE_PERIOD);

pub(super) fn modulus() -> f64 {
    let frame = MaterialId::Frame.get();
    frame.lattice(frame.fill).modulus()
}

// Axial force and bending in a round section, F/A + M r/I.
// D. Roylance (2000), Stresses in Beams, MIT 3.11.
// https://ocw.mit.edu/courses/3-11-mechanics-of-materials-fall-1999/96d839b02e4a6c63cf8031800e89cccd_MIT3_11F99_bstress.pdf
// Bound every section by its smallest radius and the full moment at the
// proximal end. Assume each moving mass can accelerate in the worst direction.
// The thin-rod integration and actual poses are checked in scripts/carry.py.
fn sections(size: f64, period: f64, force: f64, moment: f64) -> (f64, f64, f64) {
    let density = MaterialId::Frame.get().density;
    let acceleration = EMPTY * (GARAGE_PERIOD / period).powi(2) * SIZE / size;
    let own = density * size.powi(3) * (acceleration + G);
    let mut total = force;
    let mut torque = moment;
    let mut worst = 0.0_f64;
    let mut stem = 0.0;
    let hand = 4.0 * PI * 0.010_f64.powi(3) / 3.0
        + PI * STEM * STEM * 0.012
        + 0.060 * 0.006 * 0.024
        + 2.0 * WIDTH * DEPTH * 0.005;
    // Each slice bounds the stresses everywhere between its two ends.
    let taper = |length: f64, thin: f64, thick: f64| {
        let step = (thick - thin) / 12.0;
        (0..12).map(move |n| {
            let a = thin + f64::from(n) * step;
            let b = a + step;
            (length / 12.0, a, PI * length * (a * a + a * b + b * b) / 36.0)
        })
    };
    let wrist = std::iter::once((DROP, STEM, hand));
    let fore = taper(LINKS[1], GIRTH[1][1], GIRTH[1][0]);
    let upper = taper(LINKS[0], GIRTH[0][1], GIRTH[0][0]);
    for (length, radius, volume) in wrist.chain(fore).chain(upper) {
        total += volume * own;
        torque += length * size * total;
        let r = radius * size;
        let stress = (total + 4.0 * torque / r) / (PI * r * r);
        if radius == STEM {
            stem = stress;
        }
        worst = worst.max(stress / section_bears(size, radius));
    }
    (worst, stem, (total - force) * acceleration / (acceleration + G))
}

/// Load during a carry. Pins take lateral force. The pads resist tipping.
pub fn load(size: f64, period: f64) -> Load {
    let p = payload(size, period);
    let pads = Pads::new(size);
    let force = p.weight + p.inertia;
    let pull = pads.pull(force, p.mx, p.mz);
    let capacity = pads.area * Carrier.holds().strength_with_edge_flaw(pads.flaw, modulus());
    let (arm_fraction, stem, own) = sections(size, period, force, p.mx.hypot(p.mz));
    // Sled, drum, four screws, neck, cheek and pin from machines::{foot,turret}.
    // Sum solid volumes before rounding and overlap. Foot peaks below 125 m/s²
    // in the 30 s paths. Parallel bearing and motor tracks each use a sled face.
    let sled = 0.092 * 0.060;
    let base = sled * 0.014
        + PI * (0.030_f64.powi(2) * 0.024
            + 4.0 * 0.005_f64.powi(2) * 0.008
            + 0.027_f64.powi(2) * (0.026 + 0.052)
            + 0.019_f64.powi(2) * 0.067);
    let foot =
        base * MaterialId::Frame.get().density * size.powi(2) * SIZE * 125.0 * (GARAGE_PERIOD / period).powi(2);
    let drive = (foot + own + p.inertia) / (sled * size * size);
    Load { mass: p.mass, force, pull, capacity, edge: pull / pads.area, arm_fraction, stem, drive }
}

/// Sliding shear in energy.rs, Pa. The roller design assumes one percent slip.
pub const SLIDING: f64 = 0.1e6;
/// Fraction of the travel spent sliding on rollers.
pub const SLIP: f64 = 0.01;
/// First stage using electric teeth instead of ordinary motors.
pub const SMALL: u32 = 3;

// Two opposed drives balance the normal pull. Give each four equal strips
// a quarter pitch apart and leave a fifth of each face for supports.
// With linear interpolation between samples in web/src/benches/sparking.ts,
// the weakest phase has one strip at the quarter-pitch value and three idle.
// Design point 7 V over 20 nm, local field 30 times the gap field. Compare
// Descoeudres et al. (2009) doi:10.1103/PhysRevSTAB.12.092001, larger gaps.
const GAP: f64 = 20e-9;
const FIELD: f64 = 7.0 / GAP;
const THRUST: f64 = 2.0 * 0.8 * 0.047090 / 4.0 * 0.5 * VACUUM * FIELD * FIELD;

/// A sufficient car period in seconds for this stage alone. Force is constant
/// weight plus a term in speed squared. Interpolate between rest and film speed.
/// A norm or maximum of such forces lies below that line.
pub fn car_period(stage: &crate::factory::Stage) -> f64 {
    let size = stage.chamber[0];
    let rest = load(size, f64::INFINITY);
    let film = load(size, GARAGE_PERIOD);
    let ratio = |a: f64, b: f64, limit: f64| {
        if a >= limit { f64::INFINITY } else { (b - a) / (limit - a) }
    };
    let pads = ratio(rest.pull, film.pull, rest.capacity);
    let arm = ratio(rest.arm_fraction, film.arm_fraction, 1.0);
    let drive = if stage.index >= SMALL { film.drive / (THRUST - SLIP * SLIDING) } else { 0.0 };
    GARAGE_PERIOD * 1.0_f64.max(pads).max(arm).max(drive).sqrt()
}

/// One idea for a grip, for a square metre of the face that a hand holds.
pub trait Grip: Sync {
    /// What it is called.
    fn name(&self) -> &'static str;
    /// How it works.
    fn how(&self) -> &'static str;
    /// How strongly it holds.
    fn holds(&self) -> Faces;
    /// How strongly it still holds once it has been told to let go: just as strongly if it can't be told.
    fn lets_go(&self) -> Faces {
        self.holds()
    }
    /// How deep it reaches into the part, m.
    fn depth(&self) -> f64 {
        0.0
    }
    /// The narrowest part that it can hold, m.
    fn narrowest(&self) -> f64 {
        0.0
    }
    /// Why it might not work, although the numbers say so.
    fn doubt(&self) -> &'static str;
}

// Lift the nearer edge. Bound both lever arms by the half-sides, even for
// an off-centre grip. The arm also carries the weight of the part.
struct Opening {
    peel: f64,
    mx: f64,
    mz: f64,
}

impl Opening {
    fn new(size: f64, faces: Faces) -> Self {
        let [l, d] = joint_size(size);
        let peel = faces.peel(l, d, modulus());
        Self { peel, mx: peel * d / 2.0, mz: peel * l / 2.0 }
    }

    fn arm_fraction(&self, size: f64, factor: f64) -> f64 {
        let p = payload(size, f64::INFINITY);
        let moment = p.mx.hypot(p.mz) + factor * self.mx.hypot(self.mz);
        sections(size, f64::INFINITY, p.weight + factor * self.peel, moment).0
    }
}

fn joint_size(size: f64) -> [f64; 2] {
    [0.20 * size, 0.09 * size]
}

pub(super) fn opening_margin(size: f64, faces: Faces) -> f64 {
    Opening::new(size, faces).arm_fraction(size, 1.0).recip()
}

/// How a grip does on parts of one size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Trial {
    /// Length of the part, m.
    pub part: f64,
    /// Smaller of the pad and arm margins while carrying.
    pub holds: f64,
    /// Margin when the closed joint holds against peeling both pads.
    pub leaves: f64,
    /// Margin when the hand peels an open joint, testing twice the peel load.
    pub fetches: f64,
    /// Force to start opening the joint, N.
    pub peel: f64,
    /// Moment about the grip from the edge lift, N m.
    pub moment: f64,
    /// Force to peel both hand pads, N.
    pub release: f64,
    /// Whether the part has room for it.
    pub fits: bool,
}

impl Trial {
    /// Whether it will do to put parts together.
    pub fn builds(&self) -> bool {
        self.fits && self.holds >= 1.0 && self.leaves >= SURELY
    }

    /// Whether it will do to take them apart.
    pub fn takes_apart(&self) -> bool {
        self.fits && self.holds >= 1.0 && self.fetches >= SURELY
    }

    /// Trials use the proposed stock clock unless a factory supplies another.
    pub fn new(grip: &dyn Grip, part: f64) -> Self {
        Self::at(grip, part, Factory::stocked().stage(0).period)
    }

    fn at(grip: &dyn Grip, part: f64, period: f64) -> Self {
        Self::with_joint(grip, part, period, grown_face(MaterialId::Frame.get().fill), touching(1e-4))
    }

    /// Test the hand against the faces it must leave behind and later peel.
    /// For an unswitched joint, supply the same faces twice.
    pub fn with_joint(grip: &dyn Grip, part: f64, period: f64, shut: Faces, open: Faces) -> Self {
        let size = part * SIZE / LENGTH;
        let pads = Pads::new(size);
        let e = modulus();
        let p = payload(size, f64::INFINITY);
        let capacity = pads.area * grip.holds().strength_with_edge_flaw(pads.flaw, e);
        let carried = load(size, period);
        let [length, depth] = joint_size(size);
        // Lock the receiving joint, then lift one long side of each pad.
        // Include both moments at the corner of the full face.
        let release = 2.0 * grip.lets_go().peel(DEPTH * size, WIDTH * size, e);
        let flaw = FLAW.min(depth * 0.1);
        let (l, d) = (length - 2.0 * flaw, depth - 2.0 * flaw);
        let joint = shut.strength_with_edge_flaw(flaw, e) * l * d;
        let corner = 1.0 + 3.0 * (length / l + depth / d);
        // In reverse pick the nearer end. Transmit the same force and couple at
        // the pads, including gravity and the side offset of the hand.
        let opening = Opening::new(size, open);
        let Opening { peel, mx, mz } = opening;
        let moment = mx.hypot(mz);
        let bearing = pads.pull(p.weight, p.mx, p.mz);
        let lever = pads.pull(peel, mx, mz);
        let fetch = opening.arm_fraction(size, SURELY);
        let leave = sections(size, f64::INFINITY, SURELY * release, SURELY * release * DEPTH * size / 2.0).0;
        Self {
            part,
            peel,
            moment,
            release,
            holds: (capacity / carried.pull).min(carried.arm_fraction.recip()),
            leaves: (joint / (corner * release)).min(SURELY / leave),
            fetches: ((capacity - bearing).max(0.0) / lever).min(SURELY / fetch),
            fits: grip.depth() <= 0.125 * 0.37 * part && grip.narrowest() <= WIDTH * size,
        }
    }
}

/// Only arm stages use these hands.
pub fn trials(grip: &dyn Grip, factory: &Factory) -> Vec<Trial> {
    let period = factory.stage(0).period;
    factory.all_stages().map(|stage| Trial::at(grip, stage.product / f64::from(factory.ratio), period)).collect()
}

/// A hand as flat as the part.
struct Flat;
/// Hands of coated nanotubes, as in the laboratory.
struct Carpet;
/// Narrow rims, so that less of a hand touches than of a joint.
pub struct Rims;
/// Strips of alternating charge just below the rims.
pub struct Strips;
/// Four independent pairs of pads on a supported carrier.
pub struct Carrier;
const FLAW: f64 = 1e-3; // edge of a carrying pad, distinct from the seam

/// All ideas so far.
pub const GRIPS: &[&dyn Grip] = &[&Rims, &Strips, &Carrier, &Carpet, &Flat];

impl Grip for Flat {
    fn name(&self) -> &'static str {
        "A flat hand"
    }
    fn how(&self) -> &'static str {
        "Clean faces hold each other by the weak attraction between all atoms."
    }
    fn holds(&self) -> Faces {
        Faces::clean()
    }
    fn doubt(&self) -> &'static str {
        "Peeling the hand off may pull the part out of place."
    }
}

impl Grip for Carpet {
    fn name(&self) -> &'static str {
        "A carpet of nanotubes"
    }
    fn how(&self) -> &'static str {
        "Coated nanotubes under tension from a voltage. It holds and lets go in the laboratory, on parts of a few millimetres."
    }
    fn holds(&self) -> Faces {
        // We assume that it gives way by a micrometre before it lets go.
        Faces { energy: 2e4 * 1e-6, strength: 2e4 }
    }
    fn lets_go(&self) -> Faces {
        Faces { energy: 2e2 * 1e-6, strength: 2e2 }
    }
    fn doubt(&self) -> &'static str {
        "It is too weak to hold up the heaviest parts, and too thick for small hands."
    }
    fn depth(&self) -> f64 {
        0.0
    }
}

impl Rims {
    /// Share of the part that touches a hand.
    pub const SHARE: f64 = 0.02;
}

impl Grip for Rims {
    fn name(&self) -> &'static str {
        "Narrow rims"
    }
    fn how(&self) -> &'static str {
        "Only two percent of each pad touches the part. Pins in its slots keep it from sliding sideways."
    }
    fn holds(&self) -> Faces {
        touching(Self::SHARE)
    }
    fn doubt(&self) -> &'static str {
        "The rims have no switch. A speck of dirt can change which surface holds on."
    }
}

impl Strips {
    /// From the face of the hand to the part, m.
    const GAP: f64 = 10e-9;
    /// From the middle of one strip to the next, m, and the voltage between them, V. Half of the face is covered.
    const PITCH: f64 = 100e-9;
    const VOLTS: f64 = 15.0;
    /// The pull on diamond at this gap, and the energy to take it away, for ε₀·V²/pitch² and ε₀·V²/pitch: from the field
    /// between strips, by `scripts/strips.py`.
    const PULL: f64 = 2.77;
    const WORK: f64 = 0.28;
    /// Pressure that the posts bear which keep the gap open, Pa: a hundredth of what diamond does.
    const POSTS: f64 = 1e9;

    /// The field between two strips, V/m.
    pub fn field() -> f64 {
        Self::VOLTS / (0.5 * Self::PITCH)
    }

    /// Pull of the charges alone, Pa.
    pub fn pull() -> f64 {
        Self::PULL * VACUUM * (Self::VOLTS / Self::PITCH).powi(2)
    }
}

/// Permittivity of the vacuum, F/m. NIST CODATA 2022, https://physics.nist.gov/cgi-bin/cuu/Value?ep0
pub(super) const VACUUM: f64 = 8.8541878e-12;

impl Grip for Strips {
    fn name(&self) -> &'static str {
        "Strips with charges"
    }
    fn how(&self) -> &'static str {
        "Strips in the hand, 50 nanometres wide, are charged in turn to plus and minus 7.5 volts. Their field pulls at the part across a gap of 10 nanometres, which tiny posts keep open. Without the voltage, little of that is left."
    }
    fn holds(&self) -> Faces {
        let Faces { energy, strength } = self.lets_go();
        Faces {
            energy: energy + Self::WORK * VACUUM * Self::VOLTS.powi(2) / Self::PITCH,
            strength: strength + Self::pull(),
        }
    }
    fn lets_go(&self) -> Faces {
        // The posts touch, and all atoms attract each other a little across the gap.
        let posts = touching(Self::pull() / Self::POSTS);
        Faces {
            energy: posts.energy + adhesion_energy(1.0, Self::GAP),
            strength: posts.strength + adhesion_strength(Self::GAP),
        }
    }
    fn narrowest(&self) -> f64 {
        // Two strips, and the gap between them.
        1.5 * Self::PITCH
    }
    fn doubt(&self) -> &'static str {
        "Charges that stay behind in the part would go on pulling. It needs wires in every hand, and the smallest blocks are too narrow for two strips."
    }
}

impl Grip for Carrier {
    fn name(&self) -> &'static str {
        "Four pairs of pads"
    }
    fn how(&self) -> &'static str {
        "Share the load between four pairs on a tray. Peel one pair at a time after the press closes."
    }
    fn holds(&self) -> Faces {
        // Equivalent capacity per reference pair. Forces add in parallel,
        // including the crack limit which varies as the square root of work.
        let one = Faces::clean();
        Faces { strength: 4. * one.strength, energy: 16. * one.energy }
    }
    fn lets_go(&self) -> Faces {
        Faces::clean()
    }
    fn doubt(&self) -> &'static str {
        "All four pairs must fit and share the load. The shelf touches one part in ten thousand."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn making_the_part_easier_to_peel_cannot_help_the_hand_carry_it() {
        let factory = Factory::stocked();
        let (stage, carried) = factory.arm_loads().nth(1).unwrap();
        let part = stage.product / f64::from(factory.ratio);
        let period = factory.stage(0).period;
        let test = |faces| Trial::with_joint(&Flat, part, period, faces, faces);
        let clean = test(Faces::clean());
        let pads = test(touching(Rims::SHARE));
        assert!(pads.peel < clean.peel && pads.holds == clean.holds);
        let capacity = Flat.holds().strength_with_edge_flaw(Pads::new(stage.chamber[0]).flaw, modulus());
        assert!(capacity < carried.edge && !pads.builds());
        assert!((pads.holds - capacity / carried.edge).abs() < 1e-12);
    }

    #[test]
    fn stocked_arms_can_hold_and_peel_at_every_stage() {
        let factory = Factory::stocked();
        for ((stage, load), hand) in factory.arm_loads().zip(trials(&Carrier, &factory)) {
            println!(
                "stage {} {:.9} s, car minimum {} s {load:?} {hand:?}",
                stage.index,
                stage.period,
                car_period(&stage)
            );
            if stage.index >= SMALL {
                assert!(load.drive + SLIP * SLIDING < THRUST);
                assert!(stage.chamber[0] * 0.092 > 2.0 * 8.0 * GAP);
            }
            assert!(hand.builds() && hand.takes_apart(), "{hand:?}");
            assert!(load.force <= load.pull && load.pull < load.capacity && load.arm_fraction < 1.0);
            let quiet = super::load(stage.chamber[0], f64::INFINITY);
            assert!((quiet.force - load.mass * G).abs() < 1e-10);
            assert!(quiet.pull < load.pull);
        }
        let faster = factory.stage(0).period - 60.0;
        assert!(
            factory
                .all_stages()
                .any(|s| s.index >= SMALL && load(s.chamber[0], faster).drive + SLIP * SLIDING > THRUST)
        );
        let (_, motor) = Factory::demo().arm_loads().nth(3).unwrap();
        assert!(motor.pull > motor.capacity, "{motor:?}");
    }

    #[test]
    fn slowing_only_changes_the_carry() {
        let stock = Factory::stocked();
        for &grip in GRIPS {
            let results = trials(grip, &stock);
            for (film, slower) in trials(grip, &Factory::demo()).iter().zip(&results) {
                assert!(film.holds <= slower.holds);
                assert_eq!((film.leaves, film.fetches), (slower.leaves, slower.fetches));
            }
            let least = |f: fn(&Trial) -> f64| results.iter().map(f).fold(f64::INFINITY, f64::min);
            let count = |f: fn(&Trial) -> bool| results.iter().filter(|t| f(t)).count();
            println!(
                "hand {} {:.2} {:.2} {:.2} {} {}",
                grip.name(),
                least(|t| t.holds),
                least(|t| t.leaves),
                least(|t| t.fetches),
                count(Trial::builds),
                count(Trial::takes_apart)
            );
        }
    }

    #[test]
    fn a_centred_pull_and_an_edge_pull_load_the_pads_differently() {
        let pads = Pads::new(SIZE);
        let depth = DEPTH * SIZE - 2.0 * pads.flaw;
        let force = FULL * G;
        // A linear stress falling to zero at the far edge has its resultant
        // a third of the way in. Its peak is twice its average.
        assert!((pads.pull(force, force * depth / 6.0, 0.0) / force - 2.0).abs() < 1e-12);
        let worst = Factory::stocked().arm_loads().map(|(_, load)| load.edge).fold(0.0, f64::max);
        assert!((worst / required(Factory::stocked().stage(0).period) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn the_open_strip_never_consumes_the_pad() {
        for stage in Factory::demo().all_stages() {
            let s = stage.chamber[0];
            let pads = Pads::new(s);
            let whole = 2.0 * WIDTH * DEPTH * s * s;
            assert!(pads.area > 0.5 * whole && pads.area < whole);
        }
    }

    /// The field is far below what tears electrons out of clean faces, some 10 billion volts per metre.
    #[test]
    fn a_little_voltage_will_do() {
        assert!((2.9e8..3.1e8).contains(&Strips::field()));
        assert!((5.0e5..6.0e5).contains(&Strips::pull()), "{}", Strips::pull());
    }
}
