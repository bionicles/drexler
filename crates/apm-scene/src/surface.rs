//! Lets what has been carved out of diamond settle: the outer atoms move until no force is left on them, by the same
//! force field that our molecular dynamics uses.

use apm_geom::{Atom, Crystal, Paint};
use apm_md::{
    element::Element,
    minimize::relax,
    neighbor::Boundary,
    potential::{Model, Potential},
};
use glam::{DVec3, Vec3};

/// Atoms this far below the surface stay where they are, and those even deeper are left out, nm.
const STILL: f32 = 0.45;
/// See above.
const LEFT_OUT: f32 = 1.05;
/// How far attraction reaches between atoms that are not bonded, Å.
const REACH: f64 = 6.0;
/// The largest force that may remain, eV/Å.
const TOLERANCE: f64 = 0.05;
/// Steps after which it gives up.
const PATIENCE: usize = 4000;

/// How close two hydrogens may be, nm. In a CH₂ group, they are 0.178 apart; in a hydrogen molecule, 0.074.
const ROOM: f32 = 0.16;

/// Relaxes the surface, and returns the atoms that can be seen.
///
/// # Panics
/// If the surface does not come to rest, if an atom loses a bond or finds a new one, or if two hydrogens are still squeezed
/// together: then the shape has to change.
pub fn relaxed(mut crystal: Crystal) -> Vec<Atom> {
    let near: Vec<usize> = (0..crystal.atoms.len()).filter(|&n| crystal.depth[n] < LEFT_OUT).collect();
    let element = |atom: &Atom| if atom.look[0] == Paint::Hydrogen as u8 { Element::H } else { Element::C };
    let elements: Vec<Element> = near.iter().map(|&n| element(&crystal.atoms[n])).collect();
    let mut positions: Vec<DVec3> =
        near.iter().map(|&n| Vec3::from(crystal.atoms[n].position).as_dvec3() * 10.0).collect();
    let movable: Vec<bool> = near.iter().map(|&n| crystal.depth[n] < STILL).collect();
    let mut potential = Potential::new(elements, Boundary::default(), Model::full(REACH));
    potential.eval(&positions);
    let before = potential.bonds().formed();
    let result = relax(&mut potential, &mut positions, &movable, TOLERANCE, PATIENCE);
    assert!(result.max_force < TOLERANCE, "still pulled by {} eV/Å", result.max_force);
    let after = potential.bonds().formed();
    assert!(after.iter().all(|bond| before.binary_search(bond).is_ok()), "atoms have found each other");
    let mut bonded = vec![0; positions.len()];
    after.iter().for_each(|&(a, b)| [a, b].iter().for_each(|&n| bonded[n as usize] += 1));
    let all = |n: usize| if potential.elements()[n] == Element::H { 1 } else { 4 };
    assert!((0..bonded.len()).all(|n| !movable[n] || bonded[n] == all(n)), "an atom has lost a bond");
    for (&n, at) in near.iter().zip(&positions) {
        crystal.atoms[n].position = (at.as_vec3() / 10.0).into();
    }
    let atoms = crystal.visible();
    let nearest = nearest_hydrogens(&atoms);
    assert!(nearest > ROOM, "two hydrogens are {nearest} nm apart");
    atoms
}

/// Distance between the two hydrogens that are closest to each other, nm.
fn nearest_hydrogens(atoms: &[Atom]) -> f32 {
    let mut hydrogens: Vec<Vec3> = atoms
        .iter()
        .filter(|atom| atom.look[0] == Paint::Hydrogen as u8)
        .map(|atom| atom.position.into())
        .collect();
    hydrogens.sort_by(|a, b| a.z.total_cmp(&b.z));
    let mut nearest = f32::MAX;
    for (n, at) in hydrogens.iter().enumerate() {
        for other in &hydrogens[n + 1..] {
            if other.z - at.z > nearest {
                break;
            }
            nearest = nearest.min(at.distance(*other));
        }
    }
    nearest
}

#[cfg(test)]
mod tests {
    use apm_geom::mill;
    use glam::Vec3Swizzles;

    use super::*;

    /// Only then does one find the place where an atom is wrong. And it must not touch the next.
    #[test]
    fn a_needle_ends_in_one_carbon_atom_and_has_room() {
        let atoms = relaxed(Crystal::carve(&mill::needle()));
        let carbons = || {
            atoms.iter().filter(|atom| atom.look[0] != Paint::Hydrogen as u8).map(|atom| Vec3::from(atom.position))
        };
        let tip = carbons().min_by(|a, b| a.y.total_cmp(&b.y)).expect("carbon");
        assert!(tip.length() < 0.03, "{tip}");
        assert_eq!(carbons().filter(|at| at.y < tip.y + 0.05).count(), 1);
        let wide = atoms.iter().map(|atom| Vec3::from(atom.position).xz().length()).fold(0.0, f32::max);
        let places: Vec<_> = mill::needles().collect();
        let nearest =
            |n: usize| places[..n].iter().map(|other| other.distance(places[n])).fold(f32::MAX, f32::min);
        let room = (1..places.len()).map(nearest).fold(f32::MAX, f32::min) - 2.0 * wide;
        assert!(room > 0.2, "{room} nm between their outermost hydrogens, which are {wide} nm from the axis");
    }

    #[test]
    fn a_shaft_settles() {
        // The other parts take a minute. They are checked in the same way whenever the library is baked.
        let atoms = relaxed(Crystal::carve(&apm_geom::mill::axle()));
        assert!(atoms.len() > 500 && nearest_hydrogens(&atoms) > ROOM);
        assert!(!relaxed(Crystal::carve(&apm_geom::mill::sprocket())).is_empty());
    }
}
