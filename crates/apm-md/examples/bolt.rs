//! How hard a bolt pulls on its lips, and how much force its moving end feels.
//!
//!     cargo run --release -p apm-md --example bolt -- pull|slide|hold LIP TALL SEED SPEED [NAME.xyz]  (BOLT_LAYERS defaults to 41)
//!
//! `LIP` is how thick the lips are, and `TALL` how long the neck is, in layers of atoms. `SPEED` is in metres a second.
//!
//! Set BOLT_PERIODS to shorten a slide or hold. The first period is for starting.
//! The 41-layer specimen has the full head and neck, held where the rail would
//! join it. Continuous lips keep it engaged. No rail, exit or reverse stroke is
//! present. Even a whole period can include vibration and end effects.
//! A T-shaped bolt of diamond, with hydrogen on every surface, hangs behind two lips, as in a latch between two blocks.
//! `pull` lifts it until something breaks. `slide` pulls it along its slot, which is how the latch opens. There, the lips are longer
//! than the bolt, so that as much of it stays behind them all the way: the force includes vibration and the changing attraction between rows. `hold` lasts as long,
//! but nothing moves: what it shows is noise. Prints the force on the bolt's upper end against its travel.
//!
//! Once it is warm, only the outer ends of the lips are coupled to the heat bath. A bath on the bolt would hold it back as well, for it
//! slows down whatever moves.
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
/// A head and its exit share the pitch with three layers clear at either end.
/// See apm_geom::latch::bolt. Set BOLT_LAYERS=12 to test a slice.
const PITCH: i32 = 88;
const FULL: i32 = (PITCH - 6) / 2;
/// Layers without carbon between surfaces that touch.
const APART: i32 = 4;
/// How far the lips reach outwards, in cubes: to the middle of the wall between two slots. Their outer ends are held.
const OUT: f64 = 7.0;
/// How thick the layers of atoms are that are held or moved, Å, and how thick those beside the held ones are that keep the temperature.
const HELD: f64 = 3.0;
const BATH: f64 = 4.0;
/// From one place where the bolt fits to the next, Å, and how many of them it slides: the first is for getting started.
const PERIOD: f64 = 2.0 * LAYER;

const TIME_STEP: f64 = 0.25;
const WARM_UP: f64 = 1500.0;

/// The bolt, whose neck is `tall` layers long, behind lips that are `lip` layers thick and reach `further` layers beyond it at both ends. The
/// head ends at height 0.
fn latch(lip: i32, tall: i32, long: i32, further: i32) -> Structure {
    let slot = |y: i32| (-long / 2..long - long / 2).contains(&y);
    let along = |y: i32| (-long / 2 - further..long - long / 2 + further).contains(&y);
    let bolt = carve(Role::Tool, OUT, |x, y, z| {
        slot(y) && (-THICK..tall).contains(&z) && x.abs() < if z < 0 { HEAD } else { NECK }
    });
    let lips = carve(Role::Workpiece, OUT, |x, y, z| {
        along(y) && (OPEN..OUT).contains(&x.abs()) && (APART..APART + lip).contains(&z)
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

fn in_bath(a: &apm_md::structure::Atom) -> bool {
    a.motion == Motion::Free && a.role == Role::Workpiece && a.position.x.abs() > OUT * CUBE - HELD - BATH
}

fn main() {
    let mut args = std::env::args().skip(1);
    let way = args.next().unwrap_or_else(|| "pull".into());
    // Two layers more than it slides, so that its ends never leave the lips.
    let periods = std::env::var("BOLT_PERIODS").map_or(4, |n| n.parse::<i32>().expect("periods"));
    assert!((2..=60).contains(&periods));
    let further = periods + 2;
    let (direction, travel, further) = match way.as_str() {
        "pull" => (DVec3::Z, 18.0, 0),
        "slide" | "hold" => (DVec3::Y, f64::from(periods) * PERIOD, further),
        _ => panic!("pull, slide or hold"),
    };
    let mut number = |usual: f64| args.next().map_or(usual, |word| word.parse().expect("a number"));
    let (lip, tall, seed) = (number(32.0) as i32, number(72.0) as i32, number(1.0) as u64);
    let speed = number(50.0);
    let mut file = args.next().map(|name| std::fs::File::create(name).expect("a file to write to"));

    let long: i32 = std::env::var("BOLT_LAYERS").map_or(FULL, |n| n.parse().expect("layers"));
    assert!(long > 0 && (long + 1) / 2 + further <= 90 && tall <= 90 && lip + APART <= 90);
    assert!(speed > 0.0);
    let mut latch = latch(lip, tall, long, further);
    println!("{way} lip {lip} neck {tall} length {long} seed {seed} speed {speed} m/s");
    if further > 0 {
        // It starts in front of the middle, and ends as far behind it.
        let bolt = latch.atoms.iter_mut().filter(|atom| atom.role == Role::Tool);
        bolt.for_each(|atom| atom.position -= direction * 0.5 * travel);
    }
    let mut potential = Potential::new(latch.elements(), Boundary::Open, Model::full(7.0));
    let mut positions = latch.positions();
    relax(&mut potential, &mut positions, &latch.movable(), 1e-2, 3000);
    latch.set_positions(&positions);
    // Cross-section of the neck, from its carbon atoms: eight per cubic cell.
    let (low, high) = (4.0 * LAYER, f64::from(tall - 6) * LAYER);
    let is_neck = |p: &DVec3| p.x.abs() < (NECK + 0.3) * CUBE && (low..high).contains(&p.z);
    let atoms = latch.atoms.iter().filter(|a| a.element == Element::C && a.role == Role::Tool);
    let area = atoms.filter(|a| is_neck(&a.position)).count() as f64 * CUBE.powi(3) / 8.0 / (high - low);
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
    let start = std::time::Instant::now();
    let warm = (WARM_UP / TIME_STEP) as usize;
    simulation.step(200);
    let steps = warm as f64 + travel / (speed * METRE_PER_SECOND * TIME_STEP);
    println!("Projected seconds for {steps:.0} steps: {:.0}", start.elapsed().as_secs_f64() * steps / 200.0);
    simulation.step(warm - 200);
    let bonds = simulation.bonds().len();
    simulation.thermostat_mut().coupled = latch.atoms.iter().map(in_bath).collect();

    /// Fits a whole number of times into a period.
    const STEP: f64 = PERIOD / 12.0;
    // Choose the nearest speed that gives whole sampling intervals in each bin.
    let samples = (STEP / (speed * METRE_PER_SECOND * TIME_STEP * 4.0)).round().max(1.0) as usize;
    let velocity = if way == "hold" { 0.0 } else { STEP / (4.0 * samples as f64 * TIME_STEP) };
    println!("Drive {:.6} m/s", velocity / METRE_PER_SECOND);
    simulation.drive(HandleMotion::Velocity(direction * velocity));
    let (mut largest, mut work): (f64, f64) = (0.0, 0.0);
    let distance = velocity * TIME_STEP * 4.0 * samples as f64;
    let mut forces = vec![];
    println!("travel, Å   force, nN   stress in the neck, GPa   net bonds lost");
    for n in 1..=(travel / STEP).round() as usize {
        // Sample every fourth step.
        let mut force = 0.0;
        for _ in 0..samples {
            simulation.step(4);
            force -= simulation.handle_force().dot(direction) * NANONEWTON / samples as f64;
        }
        forces.push(force);
        largest = largest.max(force);
        work += force / NANONEWTON * distance;
        let broken = bonds as i64 - simulation.bonds().len() as i64;
        println!("{:9.1}   {force:9.4}   {:23.1}   {broken:12}", distance * n as f64, 100.0 * force / area);
        if way == "pull" && force < 0.1 * largest && largest > 50.0 {
            break;
        }
        if let Some(file) = &mut file {
            let positions = simulation.positions();
            writeln!(file, "{}\n{way} {:.1}", positions.len(), distance * n as f64).expect("room on the disk");
            for (atom, p) in latch.atoms.iter().zip(positions) {
                writeln!(file, "{} {:.3} {:.3} {:.3}", atom.element.symbol(), p.x, p.y, p.z)
                    .expect("room on the disk");
            }
        }
    }
    if way != "pull" {
        // A periodic force cancels only once startup and end effects have died out.
        let means: Vec<f64> = forces.chunks(12).map(|some| some.iter().sum::<f64>() / 12.0).collect();
        let kept = &means[1..];
        let mean = kept.iter().sum::<f64>() / kept.len() as f64;
        println!("mean force in each period, nN: {means:.3?}; after the first: {mean:.3}");
        println!("temperature in the end {:.0} K", simulation.temperature());
        return;
    }
    // In a joint, one bolt in every 88 layers is 41 long.
    let cell = 2.0 * OUT * CUBE * f64::from(PITCH) * LAYER * f64::from(long) / f64::from(FULL);
    println!("largest force {largest:.1} nN, {:.0} GPa in the neck", 100.0 * largest / area);
    println!("gross drive work {work:.0} eV, {:.1} J/m² of joint", work * NANONEWTON * 10.0 / cell);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_full_head_fits_the_exit_and_the_bath_stays_off_the_bolt() {
        let assembly = latch(32, 72, FULL, 0);
        let layers = assembly
            .atoms
            .iter()
            .filter(|a| a.role == Role::Tool && a.element == Element::C)
            .map(|a| (a.position.y / LAYER).round() as i32)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(PITCH - 2 * layers.len() as i32, 6);
        assert!(assembly.atoms.iter().any(in_bath));
        assert!(assembly.atoms.iter().filter(|a| a.role == Role::Tool).all(|a| !in_bath(a)));
        assert!(assembly.atoms.iter().any(|a| a.motion == Motion::Driven));
        assert!(assembly.atoms.iter().filter(|a| a.motion == Motion::Driven).all(|a| a.role == Role::Tool));
    }
}
