//! Small molecules shared by the integration tests.
#![allow(dead_code)]

use apm_md::element::Element::{self, C, H};
use apm_md::minimize::relax;
use apm_md::neighbor::Boundary;
use apm_md::potential::{Model, Potential};
use glam::{DVec3, dvec3};

pub type Molecule = Vec<(Element, DVec3)>;

/// `count` hydrogens on a cone around the z axis at `centre`, tilted `polar` degrees from +z.
fn cone(centre: DVec3, count: usize, polar: f64, phase: f64) -> impl Iterator<Item = (Element, DVec3)> {
    (0..count).map(move |k| {
        let (sin, cos) = polar.to_radians().sin_cos();
        let azimuth = phase + std::f64::consts::TAU * k as f64 / count as f64;
        let dir = dvec3(sin * azimuth.cos(), sin * azimuth.sin(), cos);
        (H, centre + 1.09 * dir)
    })
}

pub fn hydrogen() -> Molecule {
    vec![(H, DVec3::ZERO), (H, dvec3(0.0, 0.0, 0.75))]
}

pub fn methyl() -> Molecule {
    std::iter::once((C, DVec3::ZERO)).chain(cone(DVec3::ZERO, 3, 91.0, 0.0)).collect()
}

pub fn methane() -> Molecule {
    let mut m = methyl();
    m.truncate(1);
    m.push((H, dvec3(0.0, 0.0, 1.09)));
    m.extend(cone(DVec3::ZERO, 3, 109.47, 0.0));
    m
}

pub fn ethynyl() -> Molecule {
    vec![(C, DVec3::ZERO), (C, dvec3(0.0, 0.0, 1.21)), (H, dvec3(0.0, 0.0, 2.28))]
}

pub fn ethyne() -> Molecule {
    let mut m = ethynyl();
    m.push((H, dvec3(0.0, 0.0, -1.07)));
    m
}

pub fn ethene() -> Molecule {
    let top = dvec3(0.0, 0.0, 1.33);
    let mut m = vec![(C, DVec3::ZERO), (C, top)];
    m.extend(cone(DVec3::ZERO, 2, 121.0, 0.0));
    m.extend(cone(top, 2, 59.0, 0.0));
    m
}

pub fn ethane() -> Molecule {
    let top = dvec3(0.0, 0.0, 1.54);
    let mut m = vec![(C, DVec3::ZERO), (C, top)];
    m.extend(cone(DVec3::ZERO, 3, 111.0, 0.0));
    m.extend(cone(top, 3, 69.0, std::f64::consts::FRAC_PI_3));
    m
}

pub fn benzene() -> Molecule {
    (0..6)
        .flat_map(|k| {
            let azimuth = k as f64 * std::f64::consts::FRAC_PI_3;
            let dir = dvec3(azimuth.cos(), azimuth.sin(), 0.0);
            [(C, 1.4 * dir), (H, 2.49 * dir)]
        })
        .collect()
}

pub fn isobutane() -> Molecule {
    let mut m = vec![(C, DVec3::ZERO), (H, dvec3(0.0, 0.0, 1.09))];
    let methyls: Vec<DVec3> = cone(DVec3::ZERO, 3, 109.47, 0.0).map(|(_, x)| x * (1.54 / 1.09)).collect();
    for &centre in &methyls {
        m.push((C, centre));
        let rotation = glam::DQuat::from_rotation_arc(DVec3::Z, centre.normalize());
        m.extend(cone(DVec3::ZERO, 3, 70.53, 0.3).map(|(e, x)| (e, centre + rotation * x)));
    }
    m
}

/// Potential and starting positions for a molecule in vacuum.
pub fn prepare(molecule: &Molecule, model: Model) -> (Potential, Vec<DVec3>) {
    let (elements, positions) = molecule.iter().copied().unzip();
    (Potential::new(elements, Boundary::Open, model), positions)
}

/// Energy of the relaxed molecule, eV.
pub fn relaxed_energy(molecule: &Molecule, model: Model) -> f64 {
    let (mut potential, mut positions) = prepare(molecule, model);
    let movable = vec![true; positions.len()];
    let relaxed = relax(&mut potential, &mut positions, &movable, 1e-5, 20_000);
    assert!(relaxed.max_force < 1e-4, "not converged: {relaxed:?}");
    relaxed.energy.total()
}
