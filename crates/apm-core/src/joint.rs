//! How clean faces hold together, and how joints come apart.
//!
//! Small joints and large ones fail in different ways. Faces a few nanometres wide let go all at once. Large ones bend,
//! and open as a crack that starts at an edge or at a flaw, which takes far less.

use std::f64::consts::PI;

use serde::Serialize;

use crate::mill::{adhesion_energy, adhesion_strength};

/// Distance between two clean faces that touch, m.
pub const CONTACT: f64 = 0.3e-9;
/// Stiffness of solid diamond, Pa.
pub const DIAMOND_MODULUS: f64 = 1050e9;

/// Force to open a joint between two blocks that do not bend, by lifting them at one edge, as a share of what it takes to
/// pull them straight apart. From our molecular dynamics (`peel`), for faces a few nanometres wide.
pub const RIGID_FROM_AN_EDGE: f64 = 0.46;

/// How well two faces hold each other.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Faces {
    /// Energy to part them, J/m².
    pub energy: f64,
    /// Pull that parts them all at once, Pa.
    pub strength: f64,
}

impl Faces {
    /// Clean diamond faces that hold by dispersion forces alone.
    pub fn clean() -> Self {
        Self { energy: adhesion_energy(1.0, CONTACT), strength: adhesion_strength(CONTACT) }
    }

    /// Force to open a joint from one edge, as a share of the straight pull, if it is `length` metres long and the blocks
    /// have this `modulus`. The edge needs a lip of a few percent of the length to start from.
    ///
    /// The law blends two limits: a joint that is too small to bend, and a crack, whose force grows only with the square
    /// root of the length. It was fitted to a cohesive-zone calculation. For cracks, the handbook formula for a strip
    /// gives a quarter less.
    pub fn share_from_an_edge(&self, length: f64, modulus: f64) -> f64 {
        const SMALL: f64 = 0.36;
        const CRACK: f64 = 0.28;
        1.0 / (1.0 / SMALL + (length / self.crack_length(modulus)).sqrt() / CRACK)
    }

    /// Joints much longer than this open as a crack, m.
    pub fn crack_length(&self, modulus: f64) -> f64 {
        modulus * self.energy / (self.strength * self.strength)
    }

    /// Pull that a large joint bears if a spot this wide (m) has not bonded, Pa: Griffith's law.
    pub fn strength_with_flaw(&self, width: f64, modulus: f64) -> f64 {
        (modulus * self.energy / (PI * 0.5 * width)).sqrt().min(self.strength)
    }

    /// The same if the spot lies at an edge. A crack there opens more easily than one in the middle that is as wide: it is like
    /// half of one that is twice as wide, and has nothing to hold it on one side.
    pub fn strength_with_edge_flaw(&self, width: f64, modulus: f64) -> f64 {
        const EDGE: f64 = 1.12;
        (modulus * self.energy / (PI * width)).sqrt().min(EDGE * self.strength) / EDGE
    }

    /// Resistance to cracks, Pa·√m. Window glass has about 0.7 million, structural steel 50 million or more.
    pub fn toughness(&self, modulus: f64) -> f64 {
        (modulus * self.energy).sqrt()
    }
}

/// How many times too weak a solid diamond arm is to open the joint under a part from one edge. All but the first and the
/// last two are in units of the chamber, which is `size` metres long.
///
/// * `face`: length and width of the joint.
/// * `reach`: horizontal distance from the shoulder to the part.
/// * `radius`: of the arm at the shoulder, where it bends most.
/// * `strength`: of the arm, Pa.
pub fn arm_falls_short(faces: &Faces, face: [f64; 2], reach: f64, radius: f64, size: f64, strength: f64) -> f64 {
    let share = faces.share_from_an_edge(face[0] * size, DIAMOND_MODULUS);
    let needed = share * faces.strength * face[0] * face[1];
    let bearable = 0.25 * PI * radius.powi(3) * strength / reach;
    needed / bearable
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Factory;

    #[test]
    fn the_law_agrees_with_the_calculation_it_was_fitted_to() {
        let faces = Faces::clean();
        let unit = faces.crack_length(DIAMOND_MODULUS);
        for (size, share) in
            [(0.01, 0.36), (1.0, 0.16), (5.0, 0.088), (20.0, 0.056), (60.0, 0.032), (150.0, 0.023)]
        {
            let ours = faces.share_from_an_edge(size * unit, DIAMOND_MODULUS);
            assert!((ours / share - 1.0).abs() < 0.15, "{ours} instead of {share} at {size}");
        }
    }

    /// Tada, Paris and Irwin's formula for a strip with a crack at one edge, pushed open at its mouth.
    #[test]
    fn long_joints_open_about_as_the_handbook_says() {
        let resistance = |x: f64| {
            let shape = 0.46 + 3.06 * x + 0.84 * (1.0 - x).powi(5) + 0.66 * x * x * (1.0 - x).powi(2);
            2.0 / (PI * x).sqrt() * shape / (1.0 - x).powf(1.5)
        };
        // The crack grows from a lip of 5 %. The force peaks where it opens least easily.
        let handbook = (5..60).map(|percent| resistance(0.01 * f64::from(percent)).recip()).fold(0.0, f64::max);
        let faces = Faces::clean();
        let length = 1e6 * faces.crack_length(DIAMOND_MODULUS);
        let ours = faces.share_from_an_edge(length, DIAMOND_MODULUS) * 1e3;
        assert!((0.7..0.8).contains(&(handbook / ours)), "{handbook} against {ours}");
    }

    /// What the list of gaps says about taking the car apart.
    #[test]
    fn arms_can_open_all_but_the_smallest_joints() {
        let factory = Factory::demo();
        let short = |stage: u32| {
            let size = factory.stage(stage).chamber[0];
            arm_falls_short(&Faces::clean(), [0.20, 0.09], 0.15, 0.0185, size, 20e9)
        };
        assert!((0..12).all(|stage| short(stage) < 1.0), "{:?}", (0..14).map(short).collect::<Vec<_>>());
        assert!((12..14).all(|stage| (1.0..2.5).contains(&short(stage))), "{} {}", short(12), short(13));
        assert!(short(0) < 0.01, "the garage-sized arms have it easy: {}", short(0));
    }

    /// What the narrator says: a crack runs more easily than through glass.
    #[test]
    fn large_joints_are_weaker_than_glass() {
        const GLASS: f64 = 0.7e6;
        let faces = Faces::clean();
        assert!(faces.toughness(DIAMOND_MODULUS) < 0.5 * GLASS);
        // Frame blocks, 5 % full, with one spot of a millimetre that has not bonded: half a megapascal.
        let frame = DIAMOND_MODULUS * 0.05 / 9.0;
        assert!((0.4e6..0.7e6).contains(&faces.strength_with_flaw(1e-3, frame)));
    }
}
