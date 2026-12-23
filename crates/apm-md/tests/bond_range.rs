//! Making and breaking C–C bonds, with the published and with the screened bond range.

mod common;

use apm_md::covalent::{BondRange, SurrogateBond};
use apm_md::minimize::relax;
use apm_md::potential::Model;
use apm_md::scenario::placement::GERMANIUM_SURROGATE;
use apm_md::units::NANONEWTON;
use common::*;
use glam::DVec3;

const SCREENED: Model = Model { bond_range: BondRange::Screened, ..Model::REBO2 };

/// Stretches the C–C bond of ethane quasi-statically. Returns the energy to dissociate it, eV,
/// and the largest force met on the way, nN.
fn pull_ethane_apart(model: Model, strength: f64) -> (f64, f64) {
    const STEP: f64 = 0.01;
    let (mut potential, mut positions) = prepare(&ethane(), model);
    potential.set_surrogates(vec![SurrogateBond { atoms: [0, 1], strength }]);
    let mut movable = vec![true; positions.len()];
    let start = relax(&mut potential, &mut positions, &movable, 1e-4, 10_000).energy.total();
    movable[..2].fill(false);
    let (mut last, mut peak) = (start, 0.0_f64);
    while positions[0].distance(positions[1]) < 3.5 {
        // The upper half of the molecule is atom 1 and its three hydrogens.
        for i in [1, 5, 6, 7] {
            positions[i] += DVec3::Z * STEP;
        }
        let energy = relax(&mut potential, &mut positions, &movable, 1e-4, 10_000).energy.total();
        peak = peak.max((energy - last) / STEP);
        last = energy;
    }
    (last - start, peak * NANONEWTON)
}

#[test]
fn screening_tames_the_rupture_force() {
    let (energy, published) = pull_ethane_apart(Model::REBO2, 1.0);
    let (same_energy, screened) = pull_ethane_apart(SCREENED, 1.0);
    let (weak_energy, weak) = pull_ethane_apart(SCREENED, GERMANIUM_SURROGATE);
    println!("C–C, published range: {energy:.2} eV, {published:.1} nN");
    println!("C–C, screened range:  {same_energy:.2} eV, {screened:.1} nN");
    println!("Ge–C surrogate:       {weak_energy:.2} eV, {weak:.1} nN");
    assert!(published > 40.0);
    // Quantum chemistry puts single covalent bonds of this strength at 6 to 8 nN.
    assert!((6.0..8.0).contains(&screened) && weak < 0.9 * screened);
    assert!((energy - same_energy).abs() < 1e-3);
    assert!(weak_energy < 0.75 * energy);
}

/// Brings the radical ends of ethynyl and t-butyl together and returns the barrier, eV.
fn recombination_barrier(model: Model) -> f64 {
    let mut atoms = isobutane();
    atoms.remove(1);
    let tip = atoms.len();
    atoms.extend(ethynyl().into_iter().map(|(e, x)| (e, x + DVec3::Z * 3.4)));
    let (mut potential, mut positions) = prepare(&atoms, model);
    let mut movable = vec![true; positions.len()];
    movable[0] = false;
    movable[tip] = false;
    let mut energies = Vec::new();
    while positions[tip].z > 1.5 {
        energies.push(relax(&mut potential, &mut positions, &movable, 1e-3, 5000).energy.total());
        positions[tip..].iter_mut().for_each(|x| x.z -= 0.04);
    }
    energies.iter().copied().fold(f64::MIN, f64::max) - energies[0]
}

/// Two radicals must be able to form a bond without first climbing the non-bonded wall.
#[test]
fn radicals_recombine_without_a_significant_barrier() {
    let published = Model { bond_range: BondRange::Published, ..Model::full(8.0) };
    let [published, screened] = [published, Model::full(8.0)].map(recombination_barrier);
    println!("published range {published:.2} eV, screened range {screened:.2} eV");
    assert!(published < 0.05 && screened < 0.15);
}
