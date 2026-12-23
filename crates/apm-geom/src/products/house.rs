//! A one-room cabin: an insulated tube with a gable outline, glazed at one end, under a solar roof.

use glam::Vec3;

use super::{FAR, Product, ellipsoid, slab, v};
use crate::{
    Paint,
    shape::{Aabb, Shape, Solid},
};

/// Half-length and half-width of the walls, m.
const HALF_LENGTH: f32 = 2.5;
const HALF_WIDTH: f32 = 1.62;
/// Height of the walls where the roof begins, and of the ridge, m.
const EAVES: f32 = 2.25;
const RIDGE: f32 = 3.12;
/// Top of the floor, m.
const FLOOR: f32 = 0.32;
/// Thickness of the outer panels, of the inner lining, and of the whole wall between, m.
const PANEL: f32 = 0.055;
const LINING: f32 = 0.055;
const WALL: f32 = 0.25;
/// Paint for panes and door stops this far short of the holes behind them, so none lands on their sides, m.
const REVEAL: f32 = 0.004;
/// Where the glazed end stands; walls and roof go on past it to shelter a small porch.
const GLASS_END: f32 = 2.08;
/// Thickness of the roof, and how far it overhangs the walls and the ends, m.
const ROOF: f32 = 0.085;
const OVERHANG: f32 = 0.18;
const VERGE: f32 = 0.05;
/// Openings in the long walls as `[left, bottom, right, top]`, m.
const FRONT_WINDOW: [f32; 4] = [-1.80, 0.95, 0.30, 1.96];
const BACK_WINDOW: [f32; 4] = [-1.95, 1.25, -0.95, 1.96];
const DOOR: [f32; 4] = [0.90, FLOOR, 1.68, 2.05];

/// The cabin.
pub fn house() -> Product {
    Product::new("house", "Cabin", solids(), [&[-0.80, 0.72], &[1.10, 2.14], &[-0.55, 0.55]])
}

fn solids() -> Vec<Solid> {
    // Everything between the outer panels.
    let (x, z) = (HALF_LENGTH - PANEL, HALF_WIDTH - PANEL);
    let core = slab(Vec3::X, -x, x).and(slab(Vec3::Z, -z, z));
    let windows = Shape::union([opening(FRONT_WINDOW, 1.0), opening(BACK_WINDOW, -1.0), porthole()]);
    let door = opening(DOOR, 1.0);
    let holes = Shape::union([windows.clone(), door.clone()]).and(core.clone());
    let boards = Shape::union([ribs(), slab(Vec3::Y, -FAR, PANEL), hollow().inflated(LINING)]).and(core.clone());
    vec![
        gable(HALF_LENGTH)
            .minus(Shape::union([hollow(), holes]))
            .painted(Paint::Skin)
            .decal(core, Paint::Cushion)
            .decal(boards, Paint::Frame)
            .decal(rug(), Paint::Coral)
            .decal(windows.inflated(-REVEAL), Paint::Window)
            .decal(door.inflated(-REVEAL), Paint::Mustard)
            .decal(opening([1.12, 1.35, 1.46, 1.83], 1.0), Paint::Window),
        cable().painted(Paint::Conductor),
        roof().painted(Paint::Frame).decal(solar_panels(), Paint::Solar),
        glass_end().painted(Paint::Ivory).decal(panes(), Paint::Window),
        trim().painted(Paint::Ivory),
        battery().painted(Paint::Battery),
        heat_pump().painted(Paint::Motor),
        bed().painted(Paint::Cushion).decal(blanket(), Paint::Coral),
        desk().painted(Paint::Frame),
        screen().painted(Paint::Computer),
        stool().painted(Paint::Cushion),
        lamps().painted(Paint::Lamp),
        doorstep().painted(Paint::Frame),
    ]
}

/// Downward slope of the roof, and the factor that turns heights above it into distances.
fn pitch() -> (f32, f32) {
    let slope = (RIDGE - EAVES) / HALF_WIDTH;
    (slope, (1.0 + slope * slope).sqrt().recip())
}

/// Distance above the plane of the roof's underside, on whichever side of the ridge `p` is.
fn above_eaves(p: Vec3) -> f32 {
    let (slope, flatten) = pitch();
    (p.y - RIDGE + slope * p.z.abs()) * flatten
}

/// The outline of the cabin, `half_length` long each way.
fn gable(half_length: f32) -> Shape {
    let bounds = Aabb { min: v(-half_length, 0.0, -HALF_WIDTH), max: v(half_length, RIDGE, HALF_WIDTH) };
    Shape::new(bounds, move |p| above_eaves(p).max(bounds.distance(p)))
}

/// The room and the porch: everything inside the walls and above the floor, open at the glazed end.
fn hollow() -> Shape {
    let inside = slab(Vec3::X, WALL - HALF_LENGTH, FAR).and(slab(Vec3::Y, FLOOR, FAR));
    gable(2.0 * HALF_LENGTH).inflated(-WALL).and(inside)
}

/// Two slabs that meet over the ridge.
fn roof() -> Shape {
    let (slope, flatten) = pitch();
    let (length, width) = (HALF_LENGTH + VERGE, HALF_WIDTH + OVERHANG);
    let bounds =
        Aabb { min: v(-length, EAVES - slope * OVERHANG, -width), max: v(length, RIDGE + ROOF / flatten, width) };
    Shape::new(bounds, move |p| {
        let above = above_eaves(p);
        (above - ROOF).max(-above).max(p.z.abs() - width).max(p.x.abs() - length)
    })
}

/// Five by two panels on the sunny side.
fn solar_panels() -> Shape {
    const DEPTH: f32 = 0.032;
    let (pitch, gap) = (v(1.0, 0.0, 0.86), 0.035);
    let panels = Shape::union((-2..=2).flat_map(|i| {
        (0..2).map(move |j| {
            let middle = pitch * v(i as f32, 0.0, j as f32 + 0.5) + Vec3::Z * 0.045;
            let half = 0.5 * pitch - gap + Vec3::Y * FAR;
            Shape::block(half, 0.02).at(middle)
        })
    }));
    let layer = Shape::new(panels.bounds(), |p| ROOF - DEPTH - above_eaves(p));
    panels.and(layer)
}

/// Portal frames that carry the roof, seen as studs, rafters and joists in the cut walls.
fn ribs() -> Shape {
    Shape::union((0..9).map(|i| {
        let x = -2.24 + 0.56 * i as f32;
        slab(Vec3::X, x - 0.035, x + 0.035)
    }))
}

/// A hole through the long wall on the given side.
fn opening([left, bottom, right, top]: [f32; 4], side: f32) -> Shape {
    let (inside, outside) = (side * (HALF_WIDTH - WALL - 0.1), side * (HALF_WIDTH + 0.1));
    Shape::span(v(left, bottom, inside.min(outside)), v(right, top, inside.max(outside)), 0.02)
}

/// A round window over the bed.
fn porthole() -> Shape {
    Shape::rod(Vec3::X, 0.34, 0.3, 0.0).at(v(-HALF_LENGTH, 1.65, 0.0))
}

/// Frames around the openings, standing proud of the wall.
fn trim() -> Shape {
    const WIDTH: f32 = 0.075;
    const DEPTH: f32 = 0.055;
    let frame = |hole: [f32; 4], side: f32| {
        let [left, bottom, right, top] = hole;
        let rim =
            opening([left - WIDTH, bottom - WIDTH, right + WIDTH, top + WIDTH], side).minus(opening(hole, side));
        rim.and(slab(Vec3::Z, side * HALF_WIDTH - DEPTH, side * HALF_WIDTH + DEPTH))
    };
    let ring = Shape::ring(Vec3::X, 0.36, 0.045).at(v(-HALF_LENGTH, 1.65, 0.0));
    Shape::union([frame(FRONT_WINDOW, 1.0), frame(BACK_WINDOW, -1.0), frame(DOOR, 1.0), ring])
}

/// The wall between room and porch.
fn glass_end() -> Shape {
    hollow().inflated(0.02).and(slab(Vec3::X, GLASS_END - PANEL, GLASS_END))
}

fn panes() -> Shape {
    let bar = |axis: Vec3, at: f32| slab(axis, at - 0.035, at + 0.035);
    let bars = Shape::union([bar(Vec3::Z, -0.46), bar(Vec3::Z, 0.46), bar(Vec3::Y, 2.055)]);
    hollow().inflated(-0.06).minus(bars)
}

/// Four modules between the joists.
fn battery() -> Shape {
    Shape::union((0..4).map(|i| {
        let x = -1.05 + 0.56 * i as f32;
        Shape::span(v(x - 0.15, 0.09, -0.75), v(x + 0.15, 0.21, 0.75), 0.02)
    }))
}

/// Under the floor, next to the battery.
fn heat_pump() -> Shape {
    Shape::span(v(1.05, 0.09, -0.45), v(1.50, 0.23, 0.0), 0.02)
}

/// From the solar roof down the back wall to the battery.
fn cable() -> Shape {
    let wall = 0.5 * (PANEL + WALL - LINING) - HALF_WIDTH;
    let run = |a: Vec3, b: Vec3| Shape::limb(a, b, 0.032, 0.032);
    let x = 0.35;
    Shape::union([run(v(x, EAVES, wall), v(x, 0.15, wall)), run(v(x, 0.15, wall), v(x, 0.15, -0.7))])
}

/// A low bed across the closed end, with a pillow against the back wall.
fn bed() -> Shape {
    let mattress = Shape::span(v(-2.30, 0.30, -1.40), v(-1.25, 0.72, 0.68), 0.06);
    let pillow = Shape::block(v(0.36, 0.09, 0.22), 0.07).at(v(-1.76, 0.77, -1.08));
    mattress.melt(pillow, 0.03)
}

fn blanket() -> Shape {
    Shape::span(v(-3.0, 0.44, -0.72), v(-1.0, 1.0, 1.0), 0.0)
}

fn rug() -> Shape {
    Shape::rod(Vec3::Y, 0.72, 0.03, 0.0).at(v(-0.05, FLOOR, 0.30))
}

fn desk() -> Shape {
    let top = Shape::span(v(-0.15, 0.96, -1.40), v(1.05, 1.03, -0.78), 0.01);
    let ends = [-0.11, 1.01].map(|x| Shape::span(v(x - 0.035, 0.30, -1.40), v(x + 0.035, 1.0, -0.82), 0.0));
    top.melt(Shape::union(ends), 0.01)
}

/// On the wall over the desk.
fn screen() -> Shape {
    Shape::span(v(0.10, 1.16, -1.40), v(0.78, 1.55, -1.30), 0.01)
}

fn stool() -> Shape {
    Shape::rod(Vec3::Y, 0.21, 0.22, 0.05).at(v(0.44, 0.53, -0.42))
}

fn doorstep() -> Shape {
    Shape::span(v(0.82, 0.0, 1.6), v(1.76, 0.17, HALF_WIDTH + OVERHANG), 0.01)
}

/// A pendant under the ridge and a light by the door.
fn lamps() -> Shape {
    let cord = Shape::rod(Vec3::Y, 0.03, 0.22, 0.0).at(v(-0.05, 2.68, 0.0));
    let shade = ellipsoid(v(0.22, 0.12, 0.22)).at(v(-0.05, 2.42, 0.0));
    Shape::union([cord, shade, Shape::ball(0.075).at(v(0.60, 1.80, HALF_WIDTH + 0.04))])
}
