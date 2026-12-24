//! How much does the smallest bolt hold, and does it slide out when it should?
//!
//!     cargo run --release -p apm-md --example bolt -- pull|slide LIP TALL SEED [NAME.xyz]
//!
//! `LIP` is how thick the lips are, and `TALL` how long the neck is, in ångströms.
//!
//! A T-shaped bolt of diamond, with hydrogen on every surface, hangs behind two lips, as in a latch between two blocks.
//! `pull` lifts it until something breaks. `slide` pulls it out along its slot, which is how the latch opens. Prints the force
//! on the bolt's upper end against its travel.

use std::io::Write;

use apm_md::{
    build::Carve,
    element::Element,
    minimize::relax,
    neighbor::Boundary,
    potential::{Model, Potential},
    simulation::{Config, HandleMotion, Simulation},
    structure::{Motion, Role, Structure},
    units::{METRE_PER_SECOND, NANONEWTON},
};
use glam::DVec3;

/// Half the width of the neck and of the head, and the head's thickness, Å.
const NECK: f64 = 5.5;
const HEAD: f64 = 13.5;
const THICK: f64 = 9.0;
/// Half the length of all of it along the slot, Å.
const LONG: f64 = 7.0;
/// Between the outermost carbon atoms of two surfaces that touch, Å.
const APART: f64 = 4.4;
/// How far the lips reach outwards, Å. Their outer ends are held.
const OUT: f64 = 24.0;
/// How thick the layers of atoms are that are held or moved, Å.
const HELD: f64 = 3.0;
const TIME_STEP: f64 = 0.25;
const WARM_UP: f64 = 1500.0;

fn latch(lip: f64, tall: f64) -> Structure {
    let slot = |p: DVec3| p.y.abs() < LONG;
    let bolt = Carve::new(40.0f64.max(tall + 8.0), |p| {
        let is_neck = p.x.abs() < NECK && (0.0..tall).contains(&p.z);
        let is_head = p.x.abs() < HEAD && (-THICK..0.1).contains(&p.z);
        slot(p) && (is_neck || is_head)
    });
    let lips = Carve::new(40.0, |p| {
        slot(p) && (NECK + APART..OUT).contains(&p.x.abs()) && (APART..APART + lip).contains(&p.z)
    });
    let mut structure = bolt.passivated(Role::Tool);
    let top = structure.positions().iter().map(|p| p.z).fold(f64::NEG_INFINITY, f64::max);
    for atom in &mut structure.atoms {
        if atom.position.z > top - HELD {
            atom.motion = Motion::Driven;
        }
    }
    let mut lips = lips.passivated(Role::Workpiece);
    for atom in &mut lips.atoms {
        if atom.position.x.abs() > OUT - HELD {
            (atom.role, atom.motion) = (Role::Anchor, Motion::Fixed);
        }
    }
    structure.append(&lips);
    structure
}

fn main() {
    let mut args = std::env::args().skip(1);
    let way = args.next().unwrap_or_else(|| "pull".into());
    let (direction, speed, travel) = match way.as_str() {
        "pull" => (DVec3::Z, 50.0, 18.0),
        "slide" => (DVec3::Y, 50.0, 8.0),
        _ => panic!("pull or slide"),
    };
    let mut number = |usual: f64| args.next().map_or(usual, |word| word.parse().expect("a number"));
    let (lip, tall, seed) = (number(14.0), number(32.0), number(1.0) as u64);
    let mut file = args.next().map(|name| std::fs::File::create(name).expect("a file to write to"));

    let mut latch = latch(lip, tall);
    let mut potential = Potential::new(latch.elements(), Boundary::Open, Model::full(7.0));
    let mut positions = latch.positions();
    relax(&mut potential, &mut positions, &latch.movable(), 1e-2, 3000);
    latch.set_positions(&positions);
    // Cross-section of the neck, from its carbon atoms: each takes up 5.67 Å³.
    let is_neck = |p: &DVec3| p.x.abs() < NECK + 0.5 && (4.0..tall - 6.0).contains(&p.z);
    let atoms = latch.atoms.iter().filter(|a| a.element == Element::C && a.role == Role::Tool);
    let area = atoms.filter(|a| is_neck(&a.position)).count() as f64 * 5.67 / (tall - 10.0);
    println!("{way}: {} atoms, neck {:.2} nm²", latch.atoms.len(), area / 100.0);

    let config = Config {
        time_step: TIME_STEP,
        friction: 0.002,
        seed,
        model: Model { shared_hydrogen: Model::EASY_TRANSFER, ..Model::full(7.0) },
        ..Config::default()
    };
    let mut simulation = Simulation::new(&latch, config);
    simulation.randomize_velocities();
    simulation.step((WARM_UP / TIME_STEP) as usize);
    let bonds = simulation.bonds().len();
    simulation.drive(HandleMotion::Velocity(direction * speed * METRE_PER_SECOND));

    const STEP: f64 = 0.2;
    let steps = (STEP / (speed * METRE_PER_SECOND) / TIME_STEP) as usize;
    let (mut largest, mut work): (f64, f64) = (0.0, 0.0);
    println!("travel, Å   force, nN   stress in the neck, GPa   bonds broken");
    for n in 1..=(travel / STEP) as usize {
        // The mean over the way between two lines.
        const SAMPLES: usize = 40;
        let mut force = 0.0;
        for _ in 0..SAMPLES {
            simulation.step(steps / SAMPLES);
            force -= simulation.handle_force().dot(direction) * NANONEWTON / SAMPLES as f64;
        }
        largest = largest.max(force);
        work += force / NANONEWTON * STEP;
        let broken = bonds as i64 - simulation.bonds().len() as i64;
        println!("{:9.1}   {force:9.1}   {:23.1}   {broken:12}", STEP * n as f64, 100.0 * force / area);
        if force < 0.1 * largest && largest > 50.0 {
            break;
        }
        if let Some(file) = &mut file {
            let positions = simulation.positions();
            writeln!(file, "{}\n{way} {:.1}", positions.len(), STEP * n as f64).expect("room on the disk");
            for (atom, p) in latch.atoms.iter().zip(positions) {
                writeln!(file, "{} {:.3} {:.3} {:.3}", atom.element.symbol(), p.x, p.y, p.z)
                    .expect("room on the disk");
            }
        }
    }
    // Side by side, with room for the heads to slide out from under the lips.
    let cell = 2.0 * OUT * 2.0 * (2.0 * LONG + APART);
    println!("largest force {largest:.1} nN, {:.0} GPa in the neck", 100.0 * largest / area);
    println!("work {work:.0} eV, {:.1} J/m² of joint", work * 16.021_766 / cell);
}
