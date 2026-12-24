//! Stiffness of a tool's tip against density functional theory.

mod common;

use apm_md::element::Element;
use apm_md::minimize::relax;
use apm_md::neighbor::Boundary;
use apm_md::potential::{Model, Potential};
use apm_md::scenario::stiffness::at_rest;
use apm_md::structure::{Atom, Motion, Role, Structure};
use common::isobutane;
use glam::DVec3;

/// Sideways stiffness of (CH₃)₃C–C≡CH at the outer carbon of C≡C with the methyl groups held,
/// N/m, from `scripts/tip_stiffness.py`.
const DENSITY_FUNCTIONAL: f64 = 9.9;

/// The tip is as soft as the recordings show because such a chain is soft, and not because the
/// potential makes it so.
#[test]
fn the_potential_does_not_make_the_tip_too_soft() {
    let mut molecule = isobutane();
    let upper = [(Element::C, 1.47), (Element::C, 2.68), (Element::H, 3.75)];
    molecule.splice(1..2, upper.map(|(element, height)| (element, DVec3::Z * height)));
    let atoms = molecule.into_iter().map(|(element, x)| Atom::at_rest(element, Role::Tool, x)).collect();
    let mut structure = Structure { atoms };
    let mut potential = Potential::new(structure.elements(), Boundary::Open, Model::full(7.0));
    let mut positions = structure.positions();
    relax(&mut potential, &mut positions, &structure.movable(), 1e-6, 40_000);
    structure.set_positions(&positions);
    // Free are the central carbon, C≡C and the hydrogen at its end.
    for atom in &mut structure.atoms[4..] {
        atom.motion = Motion::Fixed;
    }
    let [sideways, _] = at_rest(&structure, &mut potential, 2);
    println!("sideways {sideways:.1} N/m, density functional theory {DENSITY_FUNCTIONAL} N/m");
    assert!((sideways / DENSITY_FUNCTIONAL - 1.0).abs() < 0.2);
}
