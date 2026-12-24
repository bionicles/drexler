//! Analytic forces against central finite differences of the energy.

mod common;

use apm_md::covalent::SurrogateBond;
use apm_md::element::Element;
use apm_md::neighbor::Boundary;
use apm_md::potential::{Model, Potential};
use apm_md::rng::Rng;
use common::*;
use glam::DVec3;

/// Largest force error relative to the root-mean-square force.
fn relative_error(potential: &mut Potential, positions: &[DVec3]) -> f64 {
    // Small, because the curvature of REBO jumps wherever a cutoff or spline segment begins.
    const H: f64 = 1e-6;
    potential.eval(positions);
    let analytic = potential.forces().to_vec();
    let rms = (analytic.iter().map(|f| f.length_squared()).sum::<f64>() / (3 * positions.len()) as f64).sqrt();
    let mut worst = 0.0_f64;
    let mut x = positions.to_vec();
    for i in 0..x.len() {
        for axis in 0..3 {
            // Fourth-order stencil.
            let mut energy = |shift: f64| {
                x[i][axis] = positions[i][axis] + shift;
                let e = potential.eval(&x).total();
                x[i][axis] = positions[i][axis];
                e
            };
            let slope = (8.0 * (energy(H) - energy(-H)) - (energy(2.0 * H) - energy(-2.0 * H))) / (12.0 * H);
            worst = worst.max((analytic[i][axis] + slope).abs());
        }
    }
    worst / rms
}

/// Ethynyl, methyl and benzene pressed onto isobutane and shaken, so that bonds are half formed,
/// radicals sit inside the non-bonded wall, and double bonds are twisted.
fn distorted_cluster(rng: &mut Rng, noise: f64) -> (Vec<Element>, Vec<DVec3>) {
    let mut atoms = isobutane();
    let mut place = |molecule: Molecule, by: DVec3| {
        atoms.extend(molecule.into_iter().map(|(e, x)| (e, x + by)));
    };
    place(ethynyl(), DVec3::new(0.0, 0.0, 2.6));
    place(methyl(), DVec3::new(0.3, 0.2, -2.4));
    place(benzene(), DVec3::new(4.6, 0.0, 2.8));
    place(ethene(), DVec3::new(-4.0, 1.0, 1.0));
    atoms.into_iter().map(|(e, x)| (e, x + noise * rng.normal3())).unzip()
}

#[test]
fn forces_are_the_gradient_of_the_energy() {
    let mut rng = Rng::new(5);
    for trial in 0..12 {
        let noise = 0.03 + 0.01 * trial as f64;
        let (elements, positions) = distorted_cluster(&mut rng, noise);
        // Every other time with hydrogens that pass easily.
        let model = Model { shared_hydrogen: [1.0, 0.3][trial % 2], ..Model::full(6.0) };
        let mut potential = Potential::new(elements, Boundary::Open, model);
        // Isobutane's central carbon and the methyl radical, 2.4 Å apart.
        potential.set_surrogates(vec![SurrogateBond {
            stretch: 1.3,
            length: 2.4,
            reference: 1.9,
            ..SurrogateBond::scaled([0, 17], 0.7)
        }]);
        let error = relative_error(&mut potential, &positions);
        println!("noise {noise:.2} Å: relative error {error:.1e}");
        assert!(error < 1e-5);
    }
}
