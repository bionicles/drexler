//! How much does the smallest bolt hold, and does it slide out when it should?
//!
//!     cargo run --release -p apm-md --example bolt -- pull|slide LIP TALL SEED SPEED [NAME.xyz]
//!
//! `LIP` is how thick the lips are, and `TALL` how long the neck is, in layers of atoms. `SPEED` is in metres a second.
//!
//! A T-shaped bolt of diamond, with hydrogen on every surface, hangs behind two lips, as in a latch between two blocks.
//! `pull` lifts it until something breaks. `slide` pulls it out along its slot, which is how the latch opens. Prints the force
//! on the bolt's upper end against its travel.
//!
//! Everything lies on the grid of a mill (`apm_geom::latch`): *x* is [001], and *y*, along the slot, and *z* are both ⟨110⟩.
//! Layers are added along *y*, and their rows run along *z*.

use std::io::Write;

use apm_md::{
    carve::{CUBE, LAYER, carve},
    element::Element,
    minimize::relax,
    neighbor::Boundary,
    potential::{Model, Potential},
    simulation::{Config, HandleMotion, Simulation},
    structure::{Motion, Role, Structure},
    units::{METRE_PER_SECOND, NANONEWTON},
};
use glam::DVec3;

/// Half the width of the neck, of the head, and of the opening between the lips, in cubes.
const NECK: f64 = 2.0;
const HEAD: f64 = 4.0;
const OPEN: f64 = 3.0;
/// How thick the head is, in layers.
const THICK: i32 = 8;
/// Half the length of all of it along the slot, in layers.
const LONG: i32 = 6;
/// Layers without carbon between surfaces that touch.
const APART: i32 = 4;
/// How far the lips reach outwards, in cubes: to the middle of the wall between two slots. Their outer ends are held.
const OUT: f64 = 7.0;
/// How thick the layers of atoms are that are held or moved, Å.
const HELD: f64 = 3.0;
const TIME_STEP: f64 = 0.25;
const WARM_UP: f64 = 1500.0;

/// The bolt, whose neck is `tall` layers long, behind lips that are `lip` layers thick. The head ends at height 0.
fn latch(lip: i32, tall: i32) -> Structure {
    let slot = |y: i32| (-LONG..LONG).contains(&y);
    let bolt = carve(Role::Tool, OUT, |x, y, z| {
        slot(y) && (-THICK..tall).contains(&z) && x.abs() < if z < 0 { HEAD } else { NECK }
    });
    let lips = carve(Role::Workpiece, OUT, |x, y, z| {
        slot(y) && (OPEN..OUT).contains(&x.abs()) && (APART..APART + lip).contains(&z)
    });
    let mut structure = Structure { atoms: bolt };
    let top = structure.positions().iter().map(|p| p.z).fold(f64::NEG_INFINITY, f64::max);
    for atom in structure.atoms.iter_mut().filter(|atom| atom.position.z > top - HELD) {
        atom.motion = Motion::Driven;
    }
    let mut lips = Structure { atoms: lips };
    for atom in lips.atoms.iter_mut().filter(|atom| atom.position.x.abs() > OUT * CUBE - HELD) {
        (atom.role, atom.motion) = (Role::Anchor, Motion::Fixed);
    }
    structure.append(&lips);
    structure
}

fn main() {
    let mut args = std::env::args().skip(1);
    let way = args.next().unwrap_or_else(|| "pull".into());
    let (direction, travel) = match way.as_str() {
        "pull" => (DVec3::Z, 18.0),
        "slide" => (DVec3::Y, 8.0),
        _ => panic!("pull or slide"),
    };
    let mut number = |usual: f64| args.next().map_or(usual, |word| word.parse().expect("a number"));
    let (lip, tall, seed) = (number(32.0) as i32, number(72.0) as i32, number(1.0) as u64);
    let speed = number(50.0);
    let mut file = args.next().map(|name| std::fs::File::create(name).expect("a file to write to"));

    let mut latch = latch(lip, tall);
    let mut potential = Potential::new(latch.elements(), Boundary::Open, Model::full(7.0));
    let mut positions = latch.positions();
    relax(&mut potential, &mut positions, &latch.movable(), 1e-2, 3000);
    latch.set_positions(&positions);
    // Cross-section of the neck, from its carbon atoms: each takes up 5.67 Å³.
    let (low, high) = (4.0 * LAYER, f64::from(tall - 6) * LAYER);
    let is_neck = |p: &DVec3| p.x.abs() < (NECK + 0.3) * CUBE && (low..high).contains(&p.z);
    let atoms = latch.atoms.iter().filter(|a| a.element == Element::C && a.role == Role::Tool);
    let area = atoms.filter(|a| is_neck(&a.position)).count() as f64 * 5.67 / (high - low);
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
    // In a joint, one bolt in every 88 layers is 41 long.
    let cell = 2.0 * OUT * CUBE * 88.0 * LAYER * f64::from(2 * LONG) / 41.0;
    println!("largest force {largest:.1} nN, {:.0} GPa in the neck", 100.0 * largest / area);
    println!("work {work:.0} eV, {:.1} J/m² of joint", work * 16.021_766 / cell);
}
