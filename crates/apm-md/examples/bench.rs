//! Steps per second of the live engine on a C(111):H slab, by non-bonded cutoff.
use apm_md::potential::Model;
use std::time::Instant;

use apm_md::build::slab;
use apm_md::simulation::{Config, Simulation};

fn main() {
    let slab = slab(12.0, 4);
    for cutoff in [6.0, 7.0, 8.5, 10.0] {
        let mut simulation = Simulation::new(&slab, Config { model: Model::full(cutoff), ..Config::default() });
        simulation.randomize_velocities();
        simulation.step(200);
        let start = Instant::now();
        simulation.step(1000);
        let rate = 1000.0 / start.elapsed().as_secs_f64();
        println!("{} atoms, cutoff {cutoff:4} Å: {rate:.0} steps/s", slab.atoms.len());
    }
}
