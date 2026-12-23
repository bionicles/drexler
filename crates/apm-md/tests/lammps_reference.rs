//! Cross-check against an independent implementation of the same potential.
//!
//! `data/lammps_rebo.txt` holds energies and forces from LAMMPS `pair_style rebo` for distorted
//! molecules and random C/H clusters full of half-formed bonds. `data/lammps_airebo.txt` adds
//! dispersion (`pair_style airebo`) between molecules whose contacts all lie outside the
//! potential minimum, where this crate and AIREBO share one functional form. Both files were
//! written by `scripts/make_lammps_reference.py`.

use apm_md::element::Element;
use apm_md::neighbor::Boundary;
use apm_md::potential::{Model, Potential};
use glam::DVec3;

struct Case {
    name: String,
    energy: f64,
    elements: Vec<Element>,
    positions: Vec<DVec3>,
    forces: Vec<DVec3>,
}

fn parse(text: &str) -> Vec<Case> {
    let mut cases: Vec<Case> = Vec::new();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let number = |i: usize| words[i].parse::<f64>().unwrap();
        match words[0] {
            "#" => {}
            "case" => cases.push(Case {
                name: words[1].into(),
                energy: number(2),
                elements: vec![],
                positions: vec![],
                forces: vec![],
            }),
            symbol => {
                let case = cases.last_mut().unwrap();
                case.elements.push(if symbol == "C" { Element::C } else { Element::H });
                case.positions.push(DVec3::new(number(1), number(2), number(3)));
                case.forces.push(DVec3::new(number(4), number(5), number(6)));
            }
        }
    }
    cases
}

fn check(text: &str, make: impl Fn(Vec<Element>) -> Potential) {
    for case in parse(text) {
        let mut potential = make(case.elements);
        let energy_error = potential.eval(&case.positions).total() - case.energy;
        let force_error =
            potential.forces().iter().zip(&case.forces).map(|(a, b)| (*a - *b).length()).fold(0.0, f64::max);
        println!("{:10} dE {energy_error:+.1e} eV  dF {force_error:.1e} eV/Å", case.name);
        assert!(energy_error.abs() < 1e-8, "{}: energy", case.name);
        assert!(force_error < 1e-7, "{}: forces", case.name);
    }
}

#[test]
fn covalent_energies_and_forces_match_lammps() {
    check(include_str!("data/lammps_rebo.txt"), |elements| Potential::new(elements, Boundary::Open, Model::REBO2));
}

#[test]
fn dispersion_matches_lammps() {
    check(include_str!("data/lammps_airebo.txt"), |elements| {
        let model = Model { dispersion_cutoff: Some(40.0), ..Model::REBO2 };
        Potential::new(elements, Boundary::Open, model)
    });
}
