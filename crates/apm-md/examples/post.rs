//! Can a plate of diamond be torn off the block that it has grown on, if only a post holds it?
//!
//!     cargo run --release -p apm-md --example post -- WIDE TALL WAIST SEED SPEED [NAME.xyz]
//!
//! `WIDE` is how many rows of atoms the post has, and `TALL` how many layers. In the two layers at half its height, it has only
//! `WAIST` rows, so that it tears there. `SPEED` is in metres a second.
//!
//! Every layer of a mill needs a bare layer below it. So the last thing to grow on a block could be the plate that the next one
//! starts on. Here, a block and a plate have hydrogen on all their surfaces, and one post between them that belongs to the same
//! crystal. The plate is lifted straight up. Prints the force, and how high the stumps are that it leaves on both sides.

use std::{collections::BTreeMap, io::Write};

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

/// Half the width of block and plate, in cubes and in layers, and how many layers each of them has.
const HALF: (f64, i32) = (3.5, 10);
const THICK: i32 = 8;
/// How thick the layers of atoms are that are held or moved, Å.
const HELD: f64 = 2.0;
const TIME_STEP: f64 = 0.25;
const WARM_UP: f64 = 1000.0;
/// How far the plate is lifted, Å.
const TRAVEL: f64 = 9.0;

/// The block ends at height 0, and the plate begins `tall` layers above it. The post is as wide along its rows as across them.
fn grown(wide: i32, tall: i32, waist: i32) -> Structure {
    let is_within = |rows: i32, x: f64, y: i32| {
        let long = (f64::from(rows) * CUBE / LAYER / 2.0).round() as i32;
        x.abs() < 0.5 * f64::from(rows) && (-long / 2..long - long / 2).contains(&y)
    };
    let is_waist = |z: i32| (tall / 2 - 1..tall / 2 + 1).contains(&z);
    let is_plate = |x: f64, y: i32| x.abs() < HALF.0 && (-HALF.1..HALF.1).contains(&y);
    let atoms = carve(Role::Workpiece, HALF.0, |x, y, z| match z {
        _ if (-THICK..0).contains(&z) || (tall..tall + THICK).contains(&z) => is_plate(x, y),
        _ => (0..tall).contains(&z) && is_within(if is_waist(z) { waist } else { wide }, x, y),
    });
    let mut structure = Structure { atoms };
    let heights: Vec<f64> = structure.positions().iter().map(|p| p.z).collect();
    let [low, high] =
        [heights.iter().copied().fold(f64::MAX, f64::min), heights.iter().copied().fold(f64::MIN, f64::max)];
    for atom in &mut structure.atoms {
        if atom.position.z < low + HELD {
            (atom.role, atom.motion) = (Role::Anchor, Motion::Fixed);
        } else if atom.position.z > high - HELD {
            (atom.role, atom.motion) = (Role::Tool, Motion::Driven);
        }
    }
    structure
}

/// Which atoms hang together: for each, the lowest number of any atom that it is tied to.
fn pieces(count: usize, bonds: impl IntoIterator<Item = [usize; 2]>) -> Vec<usize> {
    let mut root: Vec<usize> = (0..count).collect();
    fn find(root: &mut [usize], mut n: usize) -> usize {
        while root[n] != n {
            root[n] = root[root[n]];
            n = root[n];
        }
        n
    }
    for [a, b] in bonds {
        let (a, b) = (find(&mut root, a), find(&mut root, b));
        root[a.max(b)] = a.min(b);
    }
    (0..count).map(|n| find(&mut root, n)).collect()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |usual: f64| args.next().map_or(usual, |word| word.parse().expect("a number"));
    let [wide, tall, waist] = [2.0, 4.0, 2.0].map(|usual| number(usual) as i32);
    let (seed, speed) = (number(1.0) as u64, number(100.0));
    let mut file = args.next().map(|name| std::fs::File::create(name).expect("a file to write to"));

    let mut grown = grown(wide, tall, waist);
    let mut potential = Potential::new(grown.elements(), Boundary::Open, Model::full(7.0));
    let mut positions = grown.positions();
    relax(&mut potential, &mut positions, &grown.movable(), 1e-2, 3000);
    grown.set_positions(&positions);
    let config = Config {
        time_step: TIME_STEP,
        friction: 0.002,
        seed,
        model: Model { shared_hydrogen: Model::EASY_TRANSFER, ..Model::full(7.0) },
        ..Config::default()
    };
    let mut simulation = Simulation::new(&grown, config);
    simulation.randomize_velocities();
    simulation.step((WARM_UP / TIME_STEP) as usize);
    println!(
        "{} atoms, a post of {wide} rows and {tall} layers, with {waist} rows at its waist",
        grown.atoms.len()
    );
    simulation.drive(HandleMotion::Velocity(DVec3::Z * speed * METRE_PER_SECOND));

    const STEP: f64 = 0.2;
    let steps = (STEP / (speed * METRE_PER_SECOND) / TIME_STEP) as usize;
    let (mut largest, mut work): (f64, f64) = (0.0, 0.0);
    for n in 1..=(TRAVEL / STEP) as usize {
        const SAMPLES: usize = 20;
        let mut force = 0.0;
        for _ in 0..SAMPLES {
            simulation.step(steps / SAMPLES);
            force -= simulation.handle_force().z * NANONEWTON / SAMPLES as f64;
        }
        largest = largest.max(force);
        work += force / NANONEWTON * STEP;
        println!("lifted {:4.1} Å: {force:7.1} nN", STEP * n as f64);
        if let Some(file) = &mut file {
            let positions = simulation.positions();
            writeln!(file, "{}\nlifted {:.1}", positions.len(), STEP * n as f64).expect("room on the disk");
            for (atom, p) in grown.atoms.iter().zip(positions) {
                writeln!(file, "{} {:.3} {:.3} {:.3}", atom.element.symbol(), p.x, p.y, p.z)
                    .expect("room on the disk");
            }
        }
    }

    // What belongs to which side now, by the layers in which the atoms were at first.
    let bonds = simulation.bonds();
    let piece = pieces(grown.atoms.len(), bonds.iter().map(|bond| [bond.0 as usize, bond.1 as usize]));
    let layer: Vec<i32> = positions.iter().map(|p| (p.z / LAYER).round() as i32).collect();
    let mut sides: BTreeMap<usize, (i32, i32, usize)> = BTreeMap::new();
    for n in (0..grown.atoms.len()).filter(|&n| grown.atoms[n].element == Element::C) {
        let side = sides.entry(piece[n]).or_insert((i32::MAX, i32::MIN, 0));
        *side = (side.0.min(layer[n]), side.1.max(layer[n]), side.2 + 1);
    }
    println!("largest force {largest:.1} nN, work {work:.0} eV");
    for (low, high, carbons) in sides.values() {
        let what = match (*low < 0, *high >= tall) {
            (true, true) => "still in one piece".into(),
            (true, false) => format!("block, with a stump of {} layers", (high + 1).max(0)),
            (false, true) => format!("plate, with a stump of {} layers", (tall - low).max(0)),
            (false, false) => "loose".into(),
        };
        println!("{what}: {carbons} carbon atoms");
    }
}
