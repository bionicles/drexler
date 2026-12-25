//! One whole layer of diamond on bare C(110), one pair of carbon atoms at a time.
//!
//! The surface repeats, see [`ridges`], and every pair is laid in all its images at once, as by a row of tools that work
//! together. This puts each pair where it belongs, relaxes everything, moves it for a moment at 300 K, and relaxes it
//! again. No tool is present: it shows whether the pairs stay, and what the surface looks like after each of them. Whether a
//! tool can lay them is asked by `scripts/lay_pair.py`, with quantum mechanics.

use std::collections::BTreeSet;

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::{
    build::ridges::{LAYER, PAIRS, ROWS, edges, ridges, site},
    element::Element,
    minimize::relax,
    neighbor::Boundary,
    potential::{Model, Potential},
    scenario::TEMPERATURE,
    simulation::{Config, Simulation},
    structure::{Atom, Role, Structure},
    traj::{Observables, Trajectory},
};

/// Layers of the crystal, the lowest two of which are held.
const DEPTH: usize = 6;
/// Range of the non-bonded forces, Å.
const CUTOFF: f64 = 7.0;
/// Time step, and time at 300 K after each pair, fs.
const TIME_STEP: f64 = 0.25;
const PAUSE: f64 = 500.0;
/// Height at which atoms are kept until they are laid, Å.
pub const PARKED: f64 = -40.0;

/// One pair, and what the surface is like with it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Laid {
    /// Row of the pair, and its place in the row.
    pub place: [usize; 2],
    /// Where its two atoms belong, Å.
    pub at: [DVec3; 2],
    /// Change of the energy, eV. The two atoms count as free ones before.
    pub energy: f64,
    /// Bonds of diamond that are missing, of those that could be there by now.
    pub missing: usize,
    /// Bonds that diamond does not have.
    pub wrong: usize,
}

/// A layer, and how it was made.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct About {
    /// Edges of the cell that repeats, along the rows and across them, Å.
    pub cell: [f64; 2],
    /// The random numbers.
    pub seed: u64,
    /// Every pair, in the order in which they are laid.
    pub pairs: Vec<Laid>,
}

/// The order of the pairs: row by row, and in each every second one first, and then those in the gaps. So none has a single
/// neighbour that it could lean on instead of lying down. It goes from the last to the first, so that the row before is on
/// the same side as in `scripts/lay_pair.py`.
pub fn order() -> impl Iterator<Item = [usize; 2]> {
    let row =
        |row: usize| (0..2).flat_map(move |first| (first..PAIRS).step_by(2).rev().map(move |along| [row, along]));
    (0..ROWS).rev().flat_map(row)
}

/// The two atoms of a pair, by their number in the layer.
pub fn atoms_of([row, along]: [usize; 2]) -> [usize; 2] {
    let first = 2 * (row * PAIRS + along);
    [first, first + 1]
}

fn boundary() -> Boundary {
    Boundary::Periodic(edges())
}

fn model() -> Model {
    Model { shared_hydrogen: Model::EASY_TRANSFER, ..Model::full(CUTOFF) }
}

/// Relaxes everything, and returns the energy, eV.
fn calm(structure: &mut Structure) -> f64 {
    let mut potential = Potential::new(structure.elements(), boundary(), model());
    let mut positions = structure.positions();
    let relaxed = relax(&mut potential, &mut positions, &structure.movable(), 5e-3, 4000);
    structure.set_positions(&positions);
    relaxed.energy.total()
}

/// Relaxes, shakes, and relaxes again.
fn settle(structure: &mut Structure, seed: u64) -> f64 {
    calm(structure);
    let config = Config {
        time_step: TIME_STEP,
        temperature: TEMPERATURE,
        friction: 0.005,
        model: model(),
        seed,
        ..Config::default()
    };
    let mut simulation = Simulation::within(structure, boundary(), config);
    simulation.randomize_velocities();
    simulation.step((PAUSE / TIME_STEP) as usize);
    structure.set_positions(simulation.positions());
    calm(structure)
}

/// How many bonds of diamond are missing between the atoms that are there, and how many there are that it does not have.
/// `sites` says where each carbon belongs.
fn faults(structure: &Structure, sites: &[(usize, DVec3)]) -> [usize; 2] {
    // Single bonds in diamond are 1.54 Å long, and the next neighbours are 2.52 Å away.
    const BONDED: f64 = 1.9;
    let pairs = |at: Vec<DVec3>| -> BTreeSet<[usize; 2]> {
        let near = |i: usize, j: usize| boundary().displacement(at[i], at[j]).length() < BONDED;
        let all = (0..at.len()).flat_map(|i| (i + 1..at.len()).map(move |j| [i, j]));
        all.filter(|&[i, j]| near(i, j)).collect()
    };
    let wanted = pairs(sites.iter().map(|&(_, at)| at).collect());
    let found = pairs(sites.iter().map(|&(i, _)| structure.atoms[i].position).collect());
    [wanted.difference(&found).count(), found.difference(&wanted).count()]
}

/// Grows the layer. The recording has a frame for the bare surface, and one after each pair. Its atoms are those of the new
/// layer, by their number in it.
pub fn grow(seed: u64, mut report: impl FnMut(&Laid)) -> (Trajectory, About) {
    let mut structure = ridges(DEPTH);
    let mut sites: Vec<(usize, DVec3)> = (0..DEPTH as i32)
        .flat_map(|depth| (0..LAYER).map(move |n| (depth as usize * LAYER + n, site(-depth, n))))
        .collect();
    let mut energy = settle(&mut structure, seed);
    let below = structure.atoms.len();

    let layer = (0..LAYER).map(|n| Atom::at_rest(Element::C, Role::Payload, site(1, n))).collect();
    let mut recording = Trajectory::new(&Structure { atoms: layer }, 0.0);
    let mut now: Vec<DVec3> = (0..LAYER).map(|n| site(1, n).with_z(PARKED)).collect();
    recording.push(&now, Observables::default());

    let mut pairs = Vec::new();
    for (number, place) in order().enumerate() {
        let atoms = atoms_of(place);
        let at = atoms.map(|n| site(1, n));
        for position in at {
            sites.push((structure.atoms.len(), position));
            structure.atoms.push(Atom::at_rest(Element::C, Role::Payload, position));
        }
        let before = std::mem::replace(&mut energy, settle(&mut structure, 1000 * seed + number as u64));
        let [missing, wrong] = faults(&structure, &sites);
        let laid = Laid { place, at, energy: energy - before, missing, wrong };
        report(&laid);
        pairs.push(laid);
        let numbers = pairs.iter().flat_map(|laid: &Laid| atoms_of(laid.place));
        for (n, atom) in numbers.zip(&structure.atoms[below..]) {
            now[n] = atom.position;
        }
        let gained = pairs.iter().map(|laid| laid.energy).sum::<f64>() as f32;
        recording.push(&now, Observables { potential_energy: gained, ..Observables::default() });
    }
    (recording, About { cell: [edges().x, edges().y], seed, pairs })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pair_comes_once_and_none_next_to_a_single_other() {
        let mut laid = BTreeSet::new();
        for [row, along] in order() {
            let beside = [1, PAIRS - 1].map(|step| laid.contains(&[row, (along + step) % PAIRS]));
            assert_eq!(beside[0], beside[1], "{row}, {along}");
            assert!(laid.insert([row, along]));
        }
        let atoms: BTreeSet<usize> = laid.into_iter().flat_map(atoms_of).collect();
        assert!(atoms.into_iter().eq(0..LAYER));
    }

    #[test]
    fn a_perfect_crystal_has_no_faults_and_a_moved_atom_is_found() {
        let mut structure = ridges(4);
        let sites: Vec<_> = (0..4)
            .flat_map(|depth| (0..LAYER).map(move |n| (depth * LAYER + n, site(-(depth as i32), n))))
            .collect();
        assert_eq!(faults(&structure, &sites), [0, 0]);
        structure.atoms[5].position.z += 9.0;
        assert_eq!(faults(&structure, &sites), [3, 0]);
    }
}
