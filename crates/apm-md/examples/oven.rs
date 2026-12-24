//! Does a brick of diamond wear away in hot hydrogen, or does it melt first?
//!
//!     cargo run --release -p apm-md --example oven -- 4500
//!
//! Prints, every two picoseconds, how much carbon the largest piece has left, how much of that still has four bonds as in
//! diamond, and how much is in small molecules. With 614 carbon atoms, the lattice lasts at 3,500 K and is gone within
//! 120 ps at 4,200 K, before a quarter of the carbon is gas.

use apm_md::{
    build::brick,
    element::Element,
    minimize::relax,
    molecules::molecules,
    neighbor::Boundary,
    potential::{Model, Potential},
    rng::Rng,
    scenario::etch::{EtchExperiment, GAS_CARBONS},
    simulation::{Config, Container, Simulation},
    structure::Role,
};

/// Length and width of the brick, Å, and its height in double layers of carbon.
const BRICK: (f64, f64, usize) = (20.0, 14.0, 6);
/// Hydrogen atoms around it, and the radius of the container, Å.
const HYDROGENS: usize = 1300;
const RADIUS: f64 = 27.0;
/// How long, ps.
const DURATION: usize = 120;

fn main() {
    let temperature = std::env::args().nth(1).map_or(3500.0, |t| t.parse().expect("a temperature in kelvin"));
    let mut block = brick(BRICK.0, BRICK.1, BRICK.2);
    let mut potential = Potential::new(block.elements(), Boundary::Open, Model::full(6.0));
    let mut positions = block.positions();
    relax(&mut potential, &mut positions, &vec![true; block.atoms.len()], 1e-2, 5000);
    block.atoms.iter_mut().zip(positions).for_each(|(atom, position)| atom.position = position);

    let experiment = EtchExperiment {
        block,
        knocked_out: 0,
        temperature,
        hydrogens: HYDROGENS,
        radius: RADIUS,
        duration: 1000.0 * DURATION as f64,
    };
    let start = experiment.filled(&mut Rng::new(1));
    let elements = start.elements();
    let is_carbon = |atom: &usize| elements[*atom] == Element::C;
    let whole = (0..elements.len()).filter(is_carbon).count() as f64;
    let config = Config {
        time_step: 0.2,
        temperature,
        friction: 0.01,
        model: Model { shared_hydrogen: Model::EASY_TRANSFER, ..Model::full(6.0) },
        seed: 1,
        surrogate_bonds: vec![],
    };
    let mut simulation = Simulation::new(&start, config);
    simulation.thermostat_mut().coupled = start.atoms.iter().map(|atom| atom.role == Role::Payload).collect();
    simulation.enclose(Container { radius: RADIUS, stiffness: 5.0 });

    println!("  ps  carbon left  of that with four bonds  in small molecules");
    for time in (0..=DURATION).step_by(2) {
        if time > 0 {
            simulation.step(10_000);
        }
        let bonds = simulation.bonds();
        let mut held = vec![0; elements.len()];
        bonds.iter().flat_map(|(a, b)| [*a, *b]).for_each(|atom| held[atom as usize] += 1);
        let all = molecules(&elements, &bonds);
        let left: Vec<usize> = all[0].atoms.iter().map(|atom| *atom as usize).filter(is_carbon).collect();
        let diamond = left.iter().filter(|atom| held[**atom] == 4).count() as f64 / left.len() as f64;
        let carbons = all.iter().map(|molecule| molecule.formula.carbons);
        let gas = carbons.filter(|carbons| *carbons <= GAS_CARBONS).sum::<usize>() as f64;
        let percent = |share: f64| 100.0 * share;
        println!(
            "{time:4}  {:9.0} %  {:21.0} %  {:16.0} %",
            percent(left.len() as f64 / whole),
            percent(diamond),
            percent(gas / whole)
        );
    }
}
