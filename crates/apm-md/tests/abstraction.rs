//! Hydrogen abstraction by ethynyl in the static potential.

mod common;

use apm_md::build::slab;
use apm_md::element::Element;
use apm_md::minimize::relax;
use apm_md::neighbor::Boundary;
use apm_md::potential::{Model, Potential};
use apm_md::structure::{Atom, Role, Structure};
use common::*;
use glam::{DVec3, dvec3};

/// `HC≡C• + HC(CH₃)₃ → HC≡CH + •C(CH₃)₃`. The published atomisation energies (Brenner 2002,
/// Table 12) give (17.5651 − 11.5722) − (56.3309 − 52.3778) = 2.040 eV.
#[test]
fn abstraction_from_isobutane_is_exoergic_by_the_published_amount() {
    let mut radical = isobutane();
    radical.remove(1);
    let energy = |molecule| relaxed_energy(molecule, Model::REBO2);
    let change = energy(&ethyne()) + energy(&radical) - energy(&ethynyl()) - energy(&isobutane());
    println!("isobutane: ΔE = {change:.3} eV");
    assert!((change + 2.040).abs() < 0.005);
}

/// Relaxed energy with the full potential; `held` atoms do not move.
fn relaxed(structure: &Structure, held: &[usize]) -> (f64, Structure) {
    let mut potential = Potential::new(structure.elements(), Boundary::Open, Model::full(8.5));
    let mut positions = structure.positions();
    let mut movable = structure.movable();
    held.iter().for_each(|&i| movable[i] = false);
    let result = relax(&mut potential, &mut positions, &movable, 2e-3, 20_000);
    assert!(result.max_force < 0.05, "not converged: {result:?}");
    let mut after = structure.clone();
    after.set_positions(&positions);
    (result.energy.total(), after)
}

fn molecule(atoms: Molecule) -> Structure {
    let atoms = atoms.into_iter().map(|(e, x)| Atom::at_rest(e, Role::Tool, x)).collect();
    Structure { atoms }
}

/// Lowers ethynyl onto one hydrogen of C(111):H in small quasi-static steps, tracking the energy
/// relative to infinite separation until the hydrogen jumps across.
#[test]
fn abstraction_from_diamond_111_is_exoergic_and_nearly_barrierless() {
    let (e_slab, slab) = relaxed(&slab(5.0, 3), &[]);
    let site = slab.nearest(Element::C, DVec3::ZERO);
    let hydrogen = slab.nearest(Element::H, dvec3(0.0, 0.0, 1.1));

    let mut radical_site = slab.clone();
    radical_site.atoms.remove(hydrogen);
    let (e_ethynyl, tool) = relaxed(&molecule(ethynyl()), &[]);
    let (e_ethyne, _) = relaxed(&molecule(ethyne()), &[]);
    let reactants = e_slab + e_ethynyl;
    let change = relaxed(&radical_site, &[]).0 + e_ethyne - reactants;
    println!("C(111):H: ΔE = {change:.3} eV");
    // Less than for isobutane, because the lattice keeps the radical site from flattening.
    assert!((-2.0..-1.0).contains(&change));

    let mut system = slab.clone();
    let mut tool = tool;
    tool.translate(slab.atoms[site].position + dvec3(0.0, 0.0, 5.0) - tool.atoms[0].position);
    let tip = system.append(&tool);
    let (mut barrier, mut transferred) = (f64::MIN, None);
    for step in 0..30 {
        for atom in &mut system.atoms[tip..] {
            atom.position.z -= if step == 0 { 0.0 } else { 0.1 };
        }
        let (energy, after) = relaxed(&system, &[tip, tip + 1]);
        system = after;
        let position = |i: usize| system.atoms[i].position;
        let height = position(tip).z - position(site).z;
        let to_tip = position(hydrogen).distance(position(tip));
        println!("  C···C {height:.2} Å: E {:+.3} eV, H–tip {to_tip:.2} Å", energy - reactants);
        if to_tip < 1.2 {
            transferred = Some(height);
            break;
        }
        barrier = barrier.max(energy - reactants);
    }
    println!("quasi-static barrier {barrier:.3} eV");
    assert!(transferred.is_some());
    assert!(barrier < 0.05);
}
