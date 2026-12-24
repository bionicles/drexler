//! Making and breaking C–C bonds, with the published and with the screened bond range.

mod common;

use apm_md::build::Tool;
use apm_md::covalent::{BondRange, SurrogateBond};
use apm_md::minimize::relax;
use apm_md::neighbor::Boundary;
use apm_md::potential::{Model, Potential};
use apm_md::scenario::placement::GERMANIUM;
use apm_md::units::NANONEWTON;
use common::*;
use glam::DVec3;

const SCREENED: Model = Model { bond_range: BondRange::Screened, ..Model::REBO2 };

/// Stretches the C–C bond of ethane quasi-statically. Returns the energy to dissociate it, eV,
/// and the largest force met on the way, nN.
fn pull_ethane_apart(model: Model) -> (f64, f64) {
    const STEP: f64 = 0.01;
    let (mut potential, mut positions) = prepare(&ethane(), model);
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
    let (energy, published) = pull_ethane_apart(Model::REBO2);
    let (same_energy, screened) = pull_ethane_apart(SCREENED);
    println!("C–C, published range: {energy:.2} eV, {published:.1} nN");
    println!("C–C, screened range:  {same_energy:.2} eV, {screened:.1} nN");
    assert!(published > 40.0);
    // Quantum chemistry puts single covalent bonds of this strength at 6 to 8 nN.
    assert!((6.0..8.0).contains(&screened));
    assert!((energy - same_energy).abs() < 1e-3);
}

/// What the bond between a tool's apex and its C₂ group does when the group is pulled off.
struct Hold {
    /// Length at rest, Å.
    length: f64,
    /// Energy to pull it apart, eV.
    energy: f64,
    /// Stiffness at rest, N/m.
    stiffness: f64,
    /// Largest force it bears, nN.
    force: f64,
}

/// Pulls the C₂ group off the tool while its handle is held.
fn pull_off_payload(bond: Option<SurrogateBond>) -> Hold {
    const STEP: f64 = 0.02;
    let Tool { mut structure, apex, inner, tip } = Tool::new();
    let mut potential = Potential::new(structure.elements(), Boundary::Open, Model::full(7.0));
    if let Some(bond) = bond {
        for carbon in [inner, tip] {
            structure.atoms[carbon].position.z -= bond.length - bond.reference;
        }
        potential.set_surrogates(vec![SurrogateBond { atoms: [apex as u32, inner as u32], ..bond }]);
    }
    let (mut positions, mut movable) = (structure.positions(), structure.movable());
    let start = relax(&mut potential, &mut positions, &movable, 1e-4, 40_000).energy.total();
    let length = positions[apex].distance(positions[inner]);
    movable[inner] = false;
    // Length in the middle of each step and force during it.
    let (mut course, mut last, mut before) = (Vec::new(), start, length);
    while positions[apex].distance(positions[inner]) < length + 2.6 {
        for carbon in [inner, tip] {
            positions[carbon].z -= STEP;
        }
        let energy = relax(&mut potential, &mut positions, &movable, 1e-4, 40_000).energy.total();
        let now = positions[apex].distance(positions[inner]);
        course.push((0.5 * (before + now), (energy - last) / STEP * NANONEWTON));
        (last, before) = (energy, now);
    }
    Hold {
        length,
        energy: last - start,
        // One nanonewton per ångström is 10 N/m.
        stiffness: 10.0 * (course[2].1 - course[0].1) / (course[2].0 - course[0].0),
        force: course.iter().map(|&(_, force)| force).fold(0.0, f64::max),
    }
}

/// The stand-in must have the energy of a Ge–C≡C bond relative to C–C≡C (0.95 in two published
/// calculations) as well as its lower stiffness and breaking force (0.57 and 0.72 to 0.74, see
/// `scripts/ge_c_bond.py`).
#[test]
fn germanium_stand_in_is_nearly_as_strong_but_softer() {
    let (carbon, germanium) = (pull_off_payload(None), pull_off_payload(Some(GERMANIUM)));
    for (name, hold) in [("C–C≡C: ", &carbon), ("Ge–C≡C:", &germanium)] {
        let Hold { length, energy, stiffness, force } = hold;
        println!("{name} {length:.3} Å, {energy:.2} eV, {stiffness:.0} N/m, {force:.1} nN");
    }
    assert!((carbon.length - GERMANIUM.reference).abs() < 0.002);
    assert!((germanium.length - GERMANIUM.length).abs() < 0.002);
    assert!((germanium.energy / carbon.energy - 0.95).abs() < 0.01);
    assert!((germanium.stiffness / carbon.stiffness - 0.57).abs() < 0.04);
    assert!((germanium.force / carbon.force - 0.74).abs() < 0.04);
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
