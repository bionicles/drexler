//! Integrator, thermostat and energy bookkeeping.

use apm_md::build::{block, slab};
use apm_md::element::Element;
use apm_md::path::{Hinge, Leg, Path};
use apm_md::potential::Model;
use apm_md::rng::Rng;
use apm_md::simulation::{Config, Container, Simulation};
use apm_md::structure::{Atom, Motion, Role, Structure};
use apm_md::thermostat::kinetic_energy;
use apm_md::units::BOLTZMANN;
use glam::DVec3;

/// A small free diamond block, equilibrated at 300 K.
fn warm_block(friction: f64, seed: u64) -> (Structure, Simulation) {
    let block = block(4.0, 3);
    let mut simulation = Simulation::new(&block, Config { friction, seed, ..Config::default() });
    simulation.randomize_velocities();
    simulation.step(4000);
    (block, simulation)
}

#[test]
fn constant_energy_dynamics_does_not_drift() {
    let (block, mut simulation) = warm_block(0.01, 1);
    simulation.thermostat_mut().friction = 0.0;
    let atoms = block.atoms.len() as f64;
    let start = simulation.conserved_energy();
    let (mut worst, mut last) = (0.0_f64, 0.0);
    for _ in 0..200 {
        simulation.step(200);
        last = simulation.conserved_energy() - start;
        worst = worst.max(last.abs());
    }
    println!(
        "10 ps at {:.0} K, {atoms} atoms: drift {:.1e}, worst {:.1e} eV/atom",
        simulation.temperature(),
        last / atoms,
        worst / atoms,
    );
    // Compare with the thermal energy, 3 k_B T ≈ 0.078 eV per atom.
    assert!(last.abs() / atoms < 2e-5 && worst / atoms < 1e-4);
}

#[test]
fn langevin_bath_gives_equipartition() {
    let (block, mut simulation) = warm_block(0.01, 2);
    let elements = block.elements();
    let samples = 4000;
    let mut kinetic = [0.0; 2];
    for _ in 0..samples {
        simulation.step(20);
        for (e, &v) in elements.iter().zip(simulation.velocities()) {
            kinetic[e.index()] += kinetic_energy(e.mass(), v);
        }
    }
    for element in [Element::C, Element::H] {
        let count = elements.iter().filter(|&&e| e == element).count();
        let mean = kinetic[element.index()] / (samples * count) as f64;
        let temperature = 2.0 * mean / (3.0 * BOLTZMANN);
        println!("{}: {temperature:.1} K", element.symbol());
        assert!((temperature / 300.0 - 1.0).abs() < 0.03);
    }
}

/// Drags the top of a slab sideways and back while a bath soaks up the heat. The potential,
/// kinetic, work and heat entries must balance.
#[test]
fn work_and_heat_balance_for_a_driven_system() {
    let mut slab = slab(5.0, 4);
    for atom in &mut slab.atoms {
        if atom.position.z > -0.7 {
            atom.motion = Motion::Driven;
        }
    }
    let mut simulation = Simulation::new(&slab, Config { friction: 0.01, ..Config::default() });
    simulation.randomize_velocities();
    let start = simulation.conserved_energy();
    let speed = 0.002;
    let out = Leg::Move { by: DVec3::new(0.8, 0.0, 0.4), speed };
    let back = Leg::Move { by: DVec3::new(-0.5, 0.0, -0.4), speed };
    let path = Path::new(vec![out, Leg::Hold(500.0), back]);
    let steps = (path.duration() / 0.25) as usize;
    simulation.follow(path);
    simulation.step(steps);
    let (ledger, error) = (simulation.ledger(), simulation.conserved_energy() - start);
    println!("work {:.3} eV, heat out {:.3} eV, imbalance {error:.1e} eV", ledger.handle_work, ledger.heat_out);
    assert!(ledger.handle_work > 1.0);
    assert!(error.abs() < 0.01 * ledger.handle_work);
}

/// The same with a handle that turns.
#[test]
fn work_balances_for_a_turning_handle() {
    let mut slab = slab(5.0, 4);
    for atom in &mut slab.atoms {
        if atom.position.z > -0.7 {
            atom.motion = Motion::Driven;
        }
    }
    let mut simulation = Simulation::new(&slab, Config { friction: 0.01, ..Config::default() });
    simulation.randomize_velocities();
    let start = simulation.conserved_energy();
    let hinge = Hinge { point: DVec3::new(-5.0, 0.0, 0.0), axis: DVec3::NEG_Y };
    let path = Path::new(vec![Leg::Turn { hinge, angle: 0.08, rate: 1e-4 }]);
    let steps = (path.duration() / 0.25) as usize;
    simulation.follow(path);
    simulation.step(steps);
    let (ledger, error) = (simulation.ledger(), simulation.conserved_energy() - start);
    println!("work {:.3} eV, heat out {:.3} eV, imbalance {error:.1e} eV", ledger.handle_work, ledger.heat_out);
    assert!(ledger.handle_work > 1.0);
    assert!(error.abs() < 0.01 * ledger.handle_work);
    let near = slab.nearest(Element::H, DVec3::new(5.0, 0.0, 1.1));
    let raised = simulation.positions()[near].z - slab.atoms[near].position.z;
    assert!((raised - 10.0 * 0.08).abs() < 0.2, "{raised}");
}

/// A thin hydrogen gas presses on the wall of its container as an ideal gas would.
#[test]
fn a_container_holds_a_gas_at_its_pressure() {
    const MOLECULES: usize = 60;
    let container = Container { radius: 25.0, stiffness: 5.0 };
    let mut rng = Rng::new(4);
    let mut gas = Structure::default();
    while gas.atoms.len() < 2 * MOLECULES {
        let centre = rng.normal3() * 8.0;
        let apart = gas.atoms.iter().all(|a| a.position.distance(centre) > 4.0);
        if centre.length() < 22.0 && apart {
            let ends = [DVec3::X * 0.375, DVec3::X * -0.375];
            gas.atoms.extend(ends.map(|x| Atom::at_rest(Element::H, Role::Payload, centre + x)));
        }
    }
    let config = Config {
        time_step: 0.25,
        temperature: 1000.0,
        friction: 0.005,
        model: Model::full(6.0),
        ..Config::default()
    };
    let mut simulation = Simulation::new(&gas, config);
    simulation.enclose(container);
    simulation.randomize_velocities();
    simulation.step(8000);
    let start = simulation.conserved_energy();
    let samples = 8000;
    let mut pressure = 0.0;
    for _ in 0..samples {
        simulation.step(10);
        pressure += simulation.wall_pressure() / f64::from(samples);
    }
    let volume = 4.0 / 3.0 * std::f64::consts::PI * container.radius.powi(3);
    let ideal = MOLECULES as f64 * BOLTZMANN * 1000.0 / volume;
    let drift = simulation.conserved_energy() - start;
    println!("pressure {:.3} of the ideal gas, drift {drift:.1e} eV", pressure / ideal);
    assert!((pressure / ideal - 1.0).abs() < 0.12);
    assert!(drift.abs() < 0.2);
}

#[test]
fn same_seed_same_trajectory() {
    let positions = |seed| warm_block(0.01, seed).1.positions().to_vec();
    assert_eq!(positions(3), positions(3));
    assert_ne!(positions(3), positions(4));
}
