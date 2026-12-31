//! An accelerator for artificial intelligence, of no particular make: compute tiles in the middle, stacks of memory on both sides, and
//! a body of diamond that spreads the heat. It is as large as such modules are, and as open on top.
//!
//! Its blocks are the same kinds as in the car. Their insides are not designed: see `Computer` in [`apm_core::material`].

use glam::Vec3;

use super::{Product, v};
use crate::{
    Paint,
    shape::{Shape, Solid},
};

/// Half of the body's length and width, m.
const BODY: [f32; 2] = [0.045, 0.029];
/// Heights, m: feet of the body, its upper side, that of the wiring on it, and those of tiles and stacks.
const FEET: f32 = 0.0010;
const TOP: f32 = 0.0060;
const WIRED: f32 = 0.0074;
const TILES: f32 = 0.0098;
const STACKS: f32 = 0.0118;
/// From one compute tile to the next, along and across, m, and how many there are.
const PITCH: [f32; 2] = [0.0068, 0.0110];
const COUNT: [usize; 2] = [6, 4];
/// Free space between neighbours, m.
const GAP: f32 = 0.0012;
/// Middle of the stacks of memory, along, and from one to the next, across, m.
const MEMORY: f32 = 0.0290;
const APART: f32 = 0.0118;
/// Layers of a stack, and how thick the wiring between two of them is, m.
const LAYERS: usize = 3;
const BETWEEN: f32 = 0.0006;

/// The chip.
pub fn chip() -> Product {
    Product::new("chip", "AI chip", solids(), [&[-0.0150, 0.0150], &[0.0025, 0.0045], &[-0.0097, 0.0097]])
}

fn solids() -> Vec<Solid> {
    vec![
        tiles().painted(Paint::Computer).decal(marks(), Paint::Mustard),
        memory().painted(Paint::Computer).decal(layers(), Paint::Conductor),
        links().painted(Paint::Lamp),
        cells().painted(Paint::Battery),
        wiring().painted(Paint::Conductor),
        body().painted(Paint::Frame).decal(rim(), Paint::Skin),
        contacts().painted(Paint::Conductor),
    ]
}

/// Places in rows around the middle: how far each is from it.
fn row(count: usize, pitch: f32) -> impl Iterator<Item = f32> + Clone {
    (0..count).map(move |i| (i as f32 - 0.5 * (count - 1) as f32) * pitch)
}

/// A box with its middle at `x` and `z`, from one height to another.
fn slab([x, z]: [f32; 2], [long, wide]: [f32; 2], [low, high]: [f32; 2], round: f32) -> Shape {
    Shape::span(v(x - 0.5 * long, low, z - 0.5 * wide), v(x + 0.5 * long, high, z + 0.5 * wide), round)
}

/// The same thing in the middle of every compute tile.
fn on_tiles(size: [f32; 2], heights: [f32; 2], round: f32) -> Shape {
    let places = row(COUNT[0], PITCH[0]).flat_map(|x| row(COUNT[1], PITCH[1]).map(move |z| [x, z]));
    Shape::union(places.map(|at| slab(at, size, heights, round)))
}

fn tiles() -> Shape {
    on_tiles(PITCH.map(|pitch| pitch - GAP), [WIRED, TILES], 0.0003)
}

/// The part of each tile that multiplies.
fn marks() -> Shape {
    on_tiles([0.0026, 0.0060], [TILES - 0.0004, TILES + 0.001], 0.0)
}

fn on_stacks(size: [f32; 2], heights: [f32; 2], round: f32) -> Shape {
    let places = [-MEMORY, MEMORY].into_iter().flat_map(|x| row(4, APART).map(move |z| [x, z]));
    Shape::union(places.map(|at| slab(at, size, heights, round)))
}

fn memory() -> Shape {
    on_stacks([0.0110, APART - GAP], [WIRED, STACKS], 0.0003)
}

fn layers() -> Shape {
    let thick = (STACKS - WIRED) / LAYERS as f32;
    Shape::union((1..LAYERS).map(|n| {
        let at = WIRED + n as f32 * thick;
        on_stacks([0.02, 0.02], [at - 0.5 * BETWEEN, at + 0.5 * BETWEEN], 0.0)
    }))
}

/// Light carries what this chip tells the others.
fn links() -> Shape {
    let strip = |x| slab([x, 0.0], [0.0016, 0.036], [TOP, TOP + 0.0012], 0.0003);
    Shape::union([-0.0418, 0.0418].map(strip))
}

/// Buffers for sudden loads, along both sides.
fn cells() -> Shape {
    let side = |z: f32| row(10, 0.0072).map(move |x| slab([x, z], [0.0046, 0.0017], [TOP, TOP + 0.0016], 0.0003));
    Shape::union([-0.0268, 0.0268].into_iter().flat_map(side))
}

/// The layer that joins tiles and memory.
fn wiring() -> Shape {
    slab([0.0, 0.0], [0.0720, 0.0490], [TOP, WIRED], 0.0002)
}

/// It is one diamond lattice, which takes the heat to the feet.
fn body() -> Shape {
    slab([0.0, 0.0], BODY.map(|half| 2.0 * half), [FEET, TOP], 0.0006)
}

fn rim() -> Shape {
    let around = Shape::block(Vec3::splat(1.0), 0.0);
    around.minus(slab([0.0, 0.0], [0.0876, 0.0556], [-1.0, 1.0], 0.0))
}

/// Feet that bring the current, and take the heat away.
fn contacts() -> Shape {
    let places = row(8, 0.0108).flat_map(|x| row(5, 0.0108).map(move |z| [x, z]));
    Shape::union(places.map(|at| slab(at, [0.0066, 0.0066], [0.0, FEET + 0.0004], 0.0003)))
}
