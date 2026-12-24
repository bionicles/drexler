//! Mechanosynthesis tool: a diamond cone whose apex carries an ethynyl radical, –C≡C•.

use glam::{DVec3, dvec3};

use super::lattice::{CC_BOND, CH_BOND, Carve};
use crate::element::Element;
use crate::structure::{Atom, Motion, Role, Structure};

/// A tool pointing down, with its apex carbon at the origin.
///
/// The bare radical is a hydrogen abstraction tool. With a weakened bond between
/// [`Tool::apex`] and [`Tool::inner`] the same tool delivers its C₂ group instead.
#[derive(Clone, Debug)]
pub struct Tool {
    /// All atoms. The uppermost ones are driven, the rest are free.
    pub structure: Structure,
    /// Index of the apex carbon, which holds the C₂ group.
    pub apex: usize,
    /// Index of the C₂ carbon bonded to the apex.
    pub inner: usize,
    /// Index of the outer C₂ carbon, which carries the unpaired electron.
    pub tip: usize,
}

/// Height of the cone above its apex, Å.
const HEIGHT: f64 = 8.6;
/// Radius of the cone at the apex, Å, and its increase per ångström of height.
const CONE: (f64, f64) = (1.6, 0.62);
/// Atoms higher than this above the apex are held by the handle, Å.
const HANDLE: f64 = 5.9;
/// Depth of the two C₂ carbons below the apex, Å.
const C2_DEPTH: [f64; 2] = [1.46, 2.67];

impl Default for Tool {
    fn default() -> Self {
        Self::new()
    }
}

impl Tool {
    /// Builds the unrelaxed tool.
    pub fn new() -> Self {
        // The lattice origin bonds straight up to the site that becomes the apex.
        let apex_site = dvec3(0.0, 0.0, CC_BOND);
        let mut structure = Carve::new(2.0 * HEIGHT, |p| {
            let q = p - apex_site;
            q.z > -0.1 && q.z < HEIGHT && q.truncate().length() < CONE.0 + CONE.1 * q.z
        })
        .passivated(Role::Tool);
        structure.translate(-apex_site);
        for atom in &mut structure.atoms {
            if atom.position.z > HANDLE {
                atom.motion = Motion::Driven;
            }
        }

        // The hydrogen below the apex makes room for the C₂ group.
        let below = structure.nearest(Element::H, dvec3(0.0, 0.0, -CH_BOND));
        structure.atoms.remove(below);
        let apex = structure.nearest(Element::C, DVec3::ZERO);
        let inner = structure.atoms.len();
        for depth in C2_DEPTH {
            let position = dvec3(0.0, 0.0, -depth);
            structure.atoms.push(Atom::at_rest(Element::C, Role::Tool, position));
        }
        Self { structure, apex, inner, tip: inner + 1 }
    }

    /// The same cone with a hydrogen at its apex instead of C₂.
    pub fn with_hydrogen() -> Self {
        let mut tool = Self::new();
        tool.structure.atoms.truncate(tool.inner);
        let below = dvec3(0.0, 0.0, -CH_BOND);
        tool.structure.atoms.push(Atom::at_rest(Element::H, Role::Tool, below));
        Self { tip: tool.inner, ..tool }
    }
}
