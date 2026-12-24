//! The barrier for a hydrogen to pass from one atom to a carbon with an open bond, against M06-2X
//! (`scripts/hydrogen_transfer.py`).

use apm_md::covalent::SurrogateBond;
use apm_md::element::Element;
use apm_md::minimize::relax;
use apm_md::neighbor::Boundary;
use apm_md::potential::{Model, Potential};
use glam::{DVec3, dvec3};

/// What holds the hydrogen at first: its bond as a share of C–H's strength, how much softer it is,
/// its length in Å, and the barrier from quantum chemistry in eV.
struct Donor {
    strength: f64,
    stretch: f64,
    length: f64,
    barrier: f64,
}

const CARBON: Donor = Donor { strength: 1.0, stretch: 1.0, length: 1.09, barrier: 0.575 };
const GERMANIUM: Donor = Donor { strength: 0.85, stretch: 1.24, length: 1.525, barrier: 0.172 };

/// (CH₃)₃C at `at`, its open bond along `up` z.
fn butyl(at: DVec3, up: f64, turn: f64) -> Vec<(Element, DVec3)> {
    let mut atoms = vec![(Element::C, at)];
    for arm in 0..3 {
        let (sin, cos) = (f64::from(arm) * 120.0 + turn).to_radians().sin_cos();
        let out = dvec3(cos * 0.943, sin * 0.943, -0.333 * up);
        let side = dvec3(-sin, cos, 0.0);
        let across = dvec3(-out.x * out.z / 0.943, -out.y * out.z / 0.943, 0.943);
        let methyl = at + 1.54 * out;
        atoms.push((Element::C, methyl));
        for (along, aside) in [(0.943, 0.0), (-0.4715, 0.8165), (-0.4715, -0.8165)] {
            let direction = (0.333 * out - across * up * along + side * aside).normalize();
            atoms.push((Element::H, methyl + 1.09 * direction));
        }
    }
    atoms
}

/// Energy with the two centres `apart` and the hydrogen held at height `at`, all else relaxed.
fn energy(donor: &Donor, shared_hydrogen: f64, apart: f64, at: f64) -> f64 {
    let mut atoms = butyl(DVec3::ZERO, 1.0, 0.0);
    let giver = atoms.len();
    atoms.extend(butyl(DVec3::Z * apart, -1.0, 60.0));
    let hydrogen = atoms.len();
    atoms.push((Element::H, DVec3::Z * at));
    let (elements, mut positions): (Vec<_>, Vec<_>) = atoms.into_iter().unzip();
    let free: Vec<bool> = (0..positions.len()).map(|i| ![0, giver, hydrogen].contains(&i)).collect();
    let mut potential = Potential::new(elements, Boundary::Open, Model { shared_hydrogen, ..Model::full(8.5) });
    potential.set_surrogates(vec![SurrogateBond {
        atoms: [giver as u32, hydrogen as u32],
        strength: donor.strength,
        stretch: donor.stretch,
        length: donor.length,
        reference: 1.09,
    }]);
    relax(&mut potential, &mut positions, &free, 2e-3, 20_000).energy.total()
}

/// The highest point on the way across, at the distance where that is lowest.
fn barrier(donor: &Donor, shared_hydrogen: f64) -> f64 {
    let start = energy(donor, shared_hydrogen, 8.0, 8.0 - donor.length);
    let shortest = 1.09 + donor.length;
    (3..10)
        .map(|step| shortest + 0.05 * f64::from(step))
        .map(|apart| {
            (0..=10)
                .map(|k| 1.09 + (apart - shortest) * f64::from(k) / 10.0)
                .map(|at| energy(donor, shared_hydrogen, apart, at))
                .fold(f64::MIN, f64::max)
        })
        .fold(f64::MAX, f64::min)
        - start
}

#[test]
fn hydrogen_passes_as_easily_as_in_quantum_chemistry() {
    for (name, donor) in [("carbon", CARBON), ("germanium", GERMANIUM)] {
        let (published, corrected) = (barrier(&donor, 1.0), barrier(&donor, Model::EASY_TRANSFER));
        println!(
            "{name}: published {published:.2} eV, corrected {corrected:.2} eV, M06-2X {:.2} eV",
            donor.barrier
        );
        assert!(published > donor.barrier + 0.7);
        assert!((corrected - donor.barrier).abs() < 0.15);
    }
}
