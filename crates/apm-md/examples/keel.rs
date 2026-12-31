//! Where does a block tear off that has grown on a few bare rows of atoms?
//!
//!     cargo run --release -p apm-md --example keel -- ROWS APART LONG SEED SPEED [NAME.xyz]
//!
//! Every layer of a mill needs a bare layer below it. So the first one stands on ridges of a rail, each of which ends in one bare row of
//! atoms: `ROWS` of them, `APART` half rows from each other, and `LONG` layers long, two for each pair of atoms. On each, the block
//! begins with a single row that leans to one side, so that they share only one bond where all other layers have two. From there on, it
//! widens by half a row on both sides in every layer, as diamond's natural faces (111) do, until the ridges meet.
//!
//! At the end, the block is lifted straight up, at `SPEED` metres a second. Prints the force, and which layers stay on which side.
//! That every pair of atoms stands on something when it is laid is checked in `web/src/benches/ridges.test.ts`.

use std::{collections::BTreeMap, io::Write};

use apm_md::{
    carve::{LAYER, carve},
    element::Element,
    minimize::relax,
    neighbor::Boundary,
    potential::{Model, Potential},
    simulation::{Config, HandleMotion, Simulation},
    structure::{Motion, Role, Structure},
    units::{METRE_PER_SECOND, NANONEWTON},
};
use glam::DVec3;

/// How many layers rail and block have on each side of the waist.
const THICK: i32 = 10;
/// How thick the layers of atoms are that are held or moved, Å.
const HELD: f64 = 2.0;
const TIME_STEP: f64 = 0.25;
const WARM_UP: f64 = 1000.0;
/// How far the plate is lifted, Å.
const TRAVEL: f64 = 9.0;

/// Whether a row is there that lies so many half rows to the right of the first bare one, which is in layer 0. The rail is below, and
/// the block above.
fn is_there(row: i32, layer: i32, rows: i32, apart: i32) -> bool {
    let near = |middle: i32, reach: i32| (0..rows).any(|n| (row - n * apart - middle).abs() <= reach);
    let is_beside = row < -apart / 2 || row > (rows - 1) * apart + apart / 2 + 1;
    (row - layer).rem_euclid(2) == 0
        && !is_beside
        && match layer {
            ..=0 => near(0, -layer),
            _ => near(1, layer - 1),
        }
}

/// Rail and block, in one crystal, each `THICK` layers high.
fn grown(rows: i32, apart: i32, long: i32) -> Structure {
    let wide = 0.5 * f64::from(rows * apart);
    let atoms = carve(Role::Workpiece, 0.5 * wide + 2.0, |x, y, z| {
        // Rows are half a cube apart, and the one in the middle of the block should be in the middle.
        let row = (2.0 * (x + 0.25)).round() as i32 + (rows - 1) * apart / 4 * 2;
        z.abs() <= THICK && is_there(row, z, rows, apart) && (-long / 2..long - long / 2).contains(&y)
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
    let [rows, apart, long] = [3.0, 8.0, 24.0].map(|usual| number(usual) as i32);
    let (seed, speed) = (number(1.0) as u64, number(100.0));
    let mut file = args.next().map(|name| std::fs::File::create(name).expect("a file to write to"));

    let mut grown = grown(rows, apart, long);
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
    println!("{} atoms, {rows} rows of {long} layers", grown.atoms.len());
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

    // What hangs together now, by the layers in which the atoms were at first.
    let bonds = simulation.bonds();
    let piece = pieces(grown.atoms.len(), bonds.iter().map(|bond| [bond.0 as usize, bond.1 as usize]));
    let layer: Vec<i32> = positions.iter().map(|p| (p.z / LAYER).round() as i32).collect();
    let mut sides: BTreeMap<usize, BTreeMap<i32, usize>> = BTreeMap::new();
    for n in (0..grown.atoms.len()).filter(|&n| grown.atoms[n].element == Element::C) {
        *sides.entry(piece[n]).or_default().entry(layer[n]).or_default() += 1;
    }
    println!("largest force {largest:.1} nN, work {work:.0} eV");
    for layers in sides.values() {
        let (low, high) = (layers.keys().next().unwrap(), layers.keys().last().unwrap());
        let near: Vec<String> =
            layers.range(-1..=2).map(|(layer, count)| format!("{count} of layer {layer}")).collect();
        println!("layers {low} to {high}, {} carbon atoms: {}", layers.values().sum::<usize>(), near.join(", "));
    }
}
