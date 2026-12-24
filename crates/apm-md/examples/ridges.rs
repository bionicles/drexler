//! Does a whole layer of diamond grow on a bare, ridged surface, pair by pair?
//!
//!     cargo run --release -p apm-md --example ridges -- [SEED] [NAME.xyz]
//!
//! Puts every pair of carbon atoms where it belongs, lets it settle, moves everything for a moment at 300 K, and counts the
//! bonds that are not those of diamond. No tool is present: this shows whether the pairs stay, not whether a tool can lay
//! them.

use std::{collections::BTreeSet, io::Write};

use apm_md::{
    build::ridges::{LAYER, PAIRS, ROWS, edges, ridges, site},
    element::Element,
    minimize::relax,
    neighbor::Boundary,
    potential::{Model, Potential},
    simulation::{Config, Simulation},
    structure::{Atom, Role, Structure},
    traj::bonds_with,
};

const LAYERS: usize = 6;
const TIME_STEP: f64 = 0.25;
const PAUSE: f64 = 500.0;

/// Atoms by layer and number, as in the crystal.
type Name = (i32, usize);

fn settle(structure: &mut Structure, seed: u64) -> f64 {
    let model = Model { shared_hydrogen: Model::EASY_TRANSFER, ..Model::full(7.0) };
    let calm = |structure: &mut Structure| {
        let mut potential = Potential::new(structure.elements(), Boundary::Periodic(edges()), model);
        let mut positions = structure.positions();
        let relaxed = relax(&mut potential, &mut positions, &structure.movable(), 5e-3, 4000);
        structure.set_positions(&positions);
        relaxed.energy.total()
    };
    calm(structure);
    let config = Config { time_step: TIME_STEP, friction: 0.005, model, seed, ..Config::default() };
    let mut simulation = Simulation::within(structure, Boundary::Periodic(edges()), config);
    simulation.randomize_velocities();
    simulation.step((PAUSE / TIME_STEP) as usize);
    structure.set_positions(simulation.positions());
    calm(structure)
}

/// Bonds that should be there and are not, and the other way round.
fn faults(structure: &Structure, names: &[Name]) -> [usize; 2] {
    let cell = Boundary::Periodic(edges());
    let is_carbon = |i: usize| structure.atoms[i].element == Element::C;
    let found: BTreeSet<(usize, usize)> = bonds_with(&structure.elements(), &structure.positions(), &[], cell)
        .into_iter()
        .map(|(i, j)| (i.min(j) as usize, i.max(j) as usize))
        .filter(|&(i, j)| is_carbon(i) && is_carbon(j))
        .collect();
    let at: Vec<_> = names.iter().map(|&(layer, n)| site(layer, n)).collect();
    let wanted: BTreeSet<(usize, usize)> = (0..at.len())
        .flat_map(|i| (i + 1..at.len()).map(move |j| (i, j)))
        .filter(|&(i, j)| cell.displacement(at[i], at[j]).length() < 1.6)
        .collect();
    let index: Vec<usize> = (0..structure.atoms.len()).filter(|&i| is_carbon(i)).collect();
    let wanted: BTreeSet<_> = wanted.into_iter().map(|(i, j)| (index[i], index[j])).collect();
    [wanted.difference(&found).count(), found.difference(&wanted).count()]
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().map_or(1, |word| word.parse().expect("a number"));
    let mut file = args.next().map(|name| std::fs::File::create(name).expect("a file to write to"));
    let mut structure = ridges(LAYERS);
    let mut names: Vec<Name> = (0..LAYERS as i32).flat_map(|depth| (0..LAYER).map(move |n| (-depth, n))).collect();
    let mut energy = settle(&mut structure, seed);
    println!(
        "{} atoms; bare surface: missing and wrong bonds {:?}",
        structure.atoms.len(),
        faults(&structure, &names)
    );
    for pair in 0..PAIRS * ROWS {
        for n in [2 * pair, 2 * pair + 1] {
            structure.atoms.push(Atom::at_rest(Element::C, Role::Payload, site(1, n)));
            names.push((1, n));
        }
        let before = energy;
        energy = settle(&mut structure, 1000 * seed + pair as u64);
        let [missing, wrong] = faults(&structure, &names);
        println!(
            "row {} pair {}: {:7.2} eV, missing {missing}, wrong {wrong}",
            pair / PAIRS,
            pair % PAIRS,
            energy - before
        );
        if let Some(file) = &mut file {
            writeln!(file, "{}\npair {pair}", structure.atoms.len()).expect("room on the disk");
            for atom in &structure.atoms {
                let p = atom.position;
                writeln!(file, "{} {:.3} {:.3} {:.3}", atom.element.symbol(), p.x, p.y, p.z)
                    .expect("room on the disk");
            }
        }
    }
}
