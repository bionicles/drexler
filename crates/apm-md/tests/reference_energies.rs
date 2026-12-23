//! Molecules and bulk diamond against the values published with the potential.

mod common;

use apm_md::build::periodic_diamond;
use apm_md::covalent::BondRange;
use apm_md::element::Element;
use apm_md::neighbor::Boundary;
use apm_md::potential::{Model, Potential};
use common::*;

/// Atomisation energies in eV: Brenner 2002, Table 12. The table omits H₂, for which the
/// spectroscopic well depth (109.5 kcal/mol) stands in.
#[test]
fn atomisation_energies_match_the_paper() {
    let table = [
        ("H2", hydrogen(), 4.748),
        ("CH3", methyl(), 13.3750),
        ("CH4", methane(), 18.1851),
        ("C2H", ethynyl(), 11.5722),
        ("C2H2", ethyne(), 17.5651),
        ("C2H4", ethene(), 24.4077),
        ("C2H6", ethane(), 30.8457),
        ("C6H6", benzene(), 59.3096),
        ("i-C4H10", isobutane(), 56.3309),
    ];
    for (name, molecule, published) in table {
        // Screening must not change equilibrium structures.
        let screened = Model { bond_range: BondRange::Screened, ..Model::REBO2 };
        let [computed, with_screening] = [Model::REBO2, screened].map(|model| -relaxed_energy(&molecule, model));
        let error = computed / published - 1.0;
        println!("{name:8} {computed:9.4} {published:9.4} {:+.3} %", 100.0 * error);
        assert!(error.abs() < 0.005, "{name}: {computed} vs {published}");
        assert!((computed - with_screening).abs() < 1e-6, "{name}: {with_screening}");
    }
}

/// Energy per atom of bulk diamond at a given lattice constant.
fn diamond_energy(lattice_constant: f64, model: Model) -> f64 {
    let (positions, edges) = periodic_diamond(6, lattice_constant);
    let elements = vec![Element::C; positions.len()];
    let mut potential = Potential::new(elements, Boundary::Periodic(edges), model);
    potential.eval(&positions).total() / positions.len() as f64
}

/// Lattice constant and energy at the minimum, by golden-section search.
fn diamond_minimum(model: Model) -> (f64, f64) {
    let (mut lo, mut hi) = (3.45_f64, 3.70_f64);
    let ratio = (5f64.sqrt() - 1.0) / 2.0;
    while hi - lo > 1e-5 {
        let (a, b) = (hi - ratio * (hi - lo), lo + ratio * (hi - lo));
        if diamond_energy(a, model) < diamond_energy(b, model) {
            hi = b;
        } else {
            lo = a;
        }
    }
    let a = 0.5 * (lo + hi);
    (a, diamond_energy(a, model))
}

#[test]
fn diamond_lattice_constant_and_cohesive_energy() {
    let (a, e) = diamond_minimum(Model::REBO2);
    println!("REBO2:      a = {a:.4} Å, E = {e:.4} eV/atom");
    assert!((a - 3.566).abs() < 0.005 && (e + 7.37).abs() < 0.01);

    let (a, e) = diamond_minimum(Model::full(10.0));
    println!("full model: a = {a:.4} Å, E = {e:.4} eV/atom");
    assert!((a - 3.567).abs() < 0.02 && (e + 7.37).abs() < 0.15);
}
