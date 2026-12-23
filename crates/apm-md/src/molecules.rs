//! Which atoms belong to which molecule.

use std::fmt;

use crate::element::Element;
use crate::traj::Trajectory;

/// Number of atoms of each element in a molecule.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Formula {
    /// Carbon atoms.
    pub carbons: usize,
    /// Hydrogen atoms.
    pub hydrogens: usize,
}

impl fmt::Display for Formula {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (symbol, count) in [("C", self.carbons), ("H", self.hydrogens)] {
            match count {
                0 => {}
                1 => write!(f, "{symbol}")?,
                _ => write!(f, "{symbol}{count}")?,
            }
        }
        Ok(())
    }
}

/// Atoms that are joined by bonds, directly or through others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Molecule {
    /// Their indices, ascending.
    pub atoms: Vec<u32>,
    /// What they are.
    pub formula: Formula,
}

/// Sorts all atoms into molecules, those with the most carbon first. An atom without bonds is a
/// molecule of its own.
pub fn molecules(elements: &[Element], bonds: &[(u32, u32)]) -> Vec<Molecule> {
    // Union-find: every atom points towards the lowest-numbered atom of its molecule.
    let mut parent: Vec<u32> = (0..elements.len() as u32).collect();
    fn root(parent: &mut [u32], mut i: u32) -> u32 {
        while parent[i as usize] != i {
            parent[i as usize] = parent[parent[i as usize] as usize];
            i = parent[i as usize];
        }
        i
    }
    for &(i, j) in bonds {
        let (a, b) = (root(&mut parent, i), root(&mut parent, j));
        parent[a.max(b) as usize] = a.min(b);
    }
    let mut found: Vec<Molecule> = Vec::new();
    let mut place = vec![usize::MAX; elements.len()];
    for (i, element) in elements.iter().enumerate() {
        let first = root(&mut parent, i as u32) as usize;
        if first == i {
            place[i] = found.len();
            found.push(Molecule { atoms: Vec::new(), formula: Formula::default() });
        }
        let molecule = &mut found[place[first]];
        molecule.atoms.push(i as u32);
        match element {
            Element::C => molecule.formula.carbons += 1,
            Element::H => molecule.formula.hydrogens += 1,
        }
    }
    found.sort_by_key(|m| (std::cmp::Reverse(m.formula), m.atoms[0]));
    found
}

/// Frames before and after the one of interest that have a say in [`lasting_bonds`].
const WITNESSES: usize = 4;

/// Bonds that exist in most of the frames around `frame`. In a hot gas, atoms that merely
/// collide look bonded for an instant, and bonds in full swing look broken.
pub fn lasting_bonds(run: &Trajectory, frame: usize) -> Vec<(u32, u32)> {
    let last = (frame + WITNESSES).min(run.frame_count() - 1);
    let frames = frame.saturating_sub(WITNESSES)..=last;
    let needed = frames.clone().count() / 2 + 1;
    let mut seen: Vec<(u32, u32)> = frames.flat_map(|f| run.bonds(f)).collect();
    seen.sort_unstable();
    seen.chunk_by(|a, b| a == b).filter(|same| same.len() >= needed).map(|same| same[0]).collect()
}

/// The molecules around `frame`, held together by [`lasting_bonds`].
pub fn molecules_at(run: &Trajectory, frame: usize) -> Vec<Molecule> {
    molecules(&run.elements, &lasting_bonds(run, frame))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Element::{C, H};

    #[test]
    fn atoms_are_sorted_into_molecules() {
        // Ethyne numbered from both ends, a hydrogen molecule and a lone atom.
        let elements = [H, C, H, H, C, H, H];
        let found = molecules(&elements, &[(0, 1), (1, 4), (4, 6), (2, 3)]);
        let names: Vec<String> = found.iter().map(|m| m.formula.to_string()).collect();
        assert_eq!(names, ["C2H2", "H2", "H"]);
        assert_eq!(found[0].atoms, [0, 1, 4, 6]);
    }

    #[test]
    fn a_collision_is_not_a_bond() {
        use crate::structure::{Atom, Role, Structure};
        use crate::traj::Observables;
        use glam::DVec3;

        let atom = |x: f64| Atom::at_rest(H, Role::Payload, DVec3::X * x);
        let structure = Structure { atoms: vec![atom(0.0), atom(0.75), atom(5.0)] };
        let mut run = Trajectory::new(&structure, 10.0);
        for frame in 0..9 {
            let mut positions = structure.positions();
            // The third atom comes within reach for a moment, and the bond swings wide once.
            positions[2].x = if frame == 4 { 1.8 } else { 5.0 };
            positions[1].x = if frame == 6 { 1.9 } else { 0.75 };
            run.push(&positions, Observables::default());
        }
        assert_ne!(run.bonds(4), [(0, 1)]);
        assert_eq!(lasting_bonds(&run, 4), [(0, 1)]);
        assert_eq!(molecules_at(&run, 4).len(), 2);
    }
}
