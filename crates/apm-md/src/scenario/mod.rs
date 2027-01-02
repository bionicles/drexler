//! The baked experiments.
//!
//! * [`abstraction`]: an ethynyl tool takes one hydrogen off a C(111):H surface.
//! * [`placement`]: a second tool puts a C₂ group on the radical site that leaves.
//! * [`snap`]: two passivated nanoblocks pull themselves together by dispersion.
//! * [`peel`]: the same two blocks are taken apart again, from one edge or all at once.
//! * [`etch`]: a damaged nanoblock comes apart into small molecules in hot hydrogen.
//! * [`layer`]: one whole layer of diamond, one pair of atoms after the other.
//! * [`rounds`]: a tool that lays three pairs in a repeating groove, calculated elsewhere.
//!
//! In every one, the only things prescribed are the starting structure, the temperature and,
//! where there is a tool or a grip, the path of its handle. All bond making and breaking follows
//! from the potential. The exception is [`layer`], which has no tool: there, the atoms that the
//! tool would bring or take are put in or deleted.

pub mod abstraction;
pub mod etch;
pub mod layer;
pub mod peel;
pub mod placement;
pub mod rounds;
pub mod snap;
pub mod stiffness;

pub mod tool_run;

use crate::minimize::relax;
use crate::neighbor::Boundary;
use crate::potential::{Model, Potential};
use crate::structure::Structure;

/// Temperature of every scenario but [`etch`], K.
pub const TEMPERATURE: f64 = 300.0;

/// Largest residual force accepted for a relaxed structure, eV/Å.
const FORCE_TOLERANCE: f64 = 2e-3;

/// Caveats shared by all scenarios.
pub const COMMON_CAVEATS: [&str; 4] = [
    "Classical nuclei: no zero-point motion and no tunnelling, both of which matter for hydrogen.",
    "REBO2 cuts C-H bonds off between 1.3 and 1.8 Å, which exaggerates the force needed to pull \
     one apart. C-C bonds use an environment-dependent range tuned to rupture at about 6.6 nN.",
    "Intermolecular repulsion is switched off for atoms with an unpaired electron, detected \
     from coordination. This is a simplification of AIREBO's bond-order test.",
    "Frames are instantaneous snapshots, not averages, so C-H vibrations (11 fs period) are \
     undersampled.",
];

/// Relaxes the free atoms in place and returns the energy, eV.
pub(crate) fn relax_structure(structure: &mut Structure, potential: &mut Potential) -> f64 {
    let mut positions = structure.positions();
    let relaxed = relax(potential, &mut positions, &structure.movable(), FORCE_TOLERANCE, 20_000);
    structure.set_positions(&positions);
    relaxed.energy.total()
}

/// Full potential for `structure` in vacuum.
pub(crate) fn potential_for(structure: &Structure, cutoff: f64) -> Potential {
    potential_within(structure, Boundary::Open, cutoff)
}

/// The same with the given boundary.
pub(crate) fn potential_within(structure: &Structure, boundary: Boundary, cutoff: f64) -> Potential {
    let mut potential = Potential::new(structure.elements(), boundary, Model::full(cutoff));
    potential.set_rigid_groups(structure.atoms.iter().map(|a| a.motion as u8).collect());
    potential
}

/// First of `frames` from which `holds` stays true until the end, if there is one.
pub(crate) fn first_lasting(frames: usize, holds: impl Fn(usize) -> bool) -> Option<usize> {
    let lasting = (0..frames).rev().take_while(|&f| holds(f)).count();
    (lasting > 0).then(|| frames - lasting)
}

/// Arithmetic mean.
pub(crate) fn mean(values: impl ExactSizeIterator<Item = f64>) -> f64 {
    let count = values.len() as f64;
    values.sum::<f64>() / count
}
