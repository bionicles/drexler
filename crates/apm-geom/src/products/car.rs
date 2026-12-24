//! The book's demo product: a light, streamlined electric two-seater.

use glam::{Mat3, Vec3};

use super::{Product, curve, v};
use crate::{
    Paint,
    shape::{Aabb, Shape, Solid, smooth_max},
};

/// Half-length, m.
const NOSE: f32 = 1.95;
/// Axle positions along the car, wheel radius, and lateral wheel position, m.
const AXLES: [f32; 2] = [-1.24, 1.22];
const WHEEL: f32 = 0.31;
const TRACK: f32 = 0.735;
/// Thickness of the outer panels, m.
const PANEL: f32 = 0.045;

/// Roof line, sill line, plan outline and glasshouse taper.
const ROOF: &[(f32, f32)] = &[
    (-1.95, 0.80),
    (-1.72, 0.96),
    (-1.1, 1.17),
    (-0.35, 1.30),
    (0.12, 1.25),
    (0.62, 1.03),
    (1.05, 0.83),
    (1.6, 0.69),
    (1.95, 0.50),
];
const SILL: &[(f32, f32)] =
    &[(-1.95, 0.44), (-1.65, 0.24), (-1.3, 0.17), (1.35, 0.17), (1.75, 0.22), (1.95, 0.34)];
const PLAN: &[(f32, f32)] =
    &[(-1.95, 0.62), (-1.6, 0.76), (-1.1, 0.85), (0.0, 0.84), (1.1, 0.84), (1.6, 0.76), (1.95, 0.52)];
const TAPER: &[(f32, f32)] = &[(0.0, 0.95), (0.30, 1.0), (0.66, 1.0), (0.80, 0.965), (1.32, 0.66)];

/// The car.
pub fn car() -> Product {
    Product::new("car", "Car", solids(), [&[-0.72, 0.56], &[0.635, 0.96], &[-0.29, 0.29]])
}

fn solids() -> Vec<Solid> {
    let body = body();
    let wells = both_axles(|x| Shape::rod(Vec3::Z, WHEEL + 0.06, 0.16, 0.03).at(v(x, WHEEL, TRACK + 0.04)));
    let cabin = cabin(&body);
    let hull = body.clone().minus(wells.clone());
    let shell = hull.clone().minus(body.clone().inflated(-PANEL));

    let core = hull.and(body.inflated(-PANEL)).minus(cabin);

    vec![
        core.painted(Paint::Frame),
        shell
            .painted(Paint::Skin)
            .decal(glazing(), Paint::Window)
            .decal(lamp_zone(), Paint::Lamp)
            .decal(cameras(), Paint::Computer),
        battery().painted(Paint::Battery),
        cables().painted(Paint::Conductor),
        both_axles(|x| Shape::rod(Vec3::Z, 0.15, 0.17, 0.03).at(v(x, WHEEL, 0.19))).painted(Paint::Motor),
        Shape::span(v(0.78, 0.50, -0.27), v(1.02, 0.64, 0.27), 0.03).painted(Paint::Computer),
        seats().painted(Paint::Cushion),
        dashboard().painted(Paint::Slate),
        both_axles(|x| rim().at(v(x, WHEEL, TRACK))).painted(Paint::Ivory).decal(hubs(), Paint::Computer),
        both_axles(|x| tyre().at(v(x, WHEEL, TRACK))).painted(Paint::Tread),
    ]
}

/// A solid model of the car, for when it is too small to have an inside.
pub(super) fn toy() -> Vec<Solid> {
    let wheels = |radius: f32| both_axles(|x| Shape::rod(Vec3::Z, radius, 0.11, 0.03).at(v(x, WHEEL, TRACK)));
    vec![
        body().painted(Paint::Skin).decal(glazing(), Paint::Window).decal(lamp_zone(), Paint::Lamp),
        wheels(WHEEL).painted(Paint::Tread).decal(wheels(0.63 * WHEEL).inflated(0.02), Paint::Ivory),
    ]
}

/// The closed outer form: three profiles intersected with soft edges.
fn body() -> Shape {
    let (roof, sill, plan, taper) = (curve(ROOF), curve(SILL), curve(PLAN), curve(TAPER));
    let bounds = Aabb { min: v(-NOSE, 0.17, -0.86), max: v(NOSE, 1.32, 0.86) };
    Shape::new(bounds, move |p| {
        let top = (p.y - roof(p.x)) * 0.88;
        let bottom = sill(p.x) - p.y;
        let side = (p.z.abs() - plan(p.x) * taper(p.y)) * 0.93;
        let ends = p.x.abs() - NOSE;
        let upper = smooth_max(top, side, 0.20);
        smooth_max(smooth_max(upper, bottom, 0.12), ends, 0.16)
    })
}

/// Room for people: the body's own form, pulled in, between the bulkheads and above the floor.
fn cabin(body: &Shape) -> Shape {
    let room = Shape::span(v(-1.02, 0.42, -0.80), v(0.80, 1.40, 0.80), 0.10);
    body.clone().inflated(-PANEL - 0.03).and(room)
}

/// Where the outer panels are transparent: side windows, and a canopy from windscreen to tail.
fn glazing() -> Shape {
    let (roof, taper) = (curve(ROOF), curve(TAPER));
    let sides = Shape::new(Aabb { min: v(-1.25, 0.80, -0.9), max: v(0.80, 1.3, 0.9) }, move |p| {
        let below_rail = p.y - (roof(p.x) - 0.095);
        let outline = smooth_max(0.80 + 0.02 * p.x - p.y, below_rail, 0.05);
        smooth_max(outline, (p.x + 0.20).abs() - 1.02, 0.08)
    });
    let pillar = Shape::span(v(-0.44, 0.7, -0.9), v(-0.36, 1.4, 0.9), 0.0);
    let canopy = Shape::new(Aabb { min: v(-1.55, 0.80, -0.7), max: v(0.98, 1.4, 0.7) }, move |p| {
        let inside_rails = p.z.abs() - (0.84 * taper(p.y) - 0.11);
        smooth_max(smooth_max(inside_rails, (p.x + 0.29).abs() - 1.24, 0.12), 0.86 - p.y, 0.04)
    });
    let hoop = Shape::span(v(-0.47, 0.7, -0.9), v(-0.37, 1.4, 0.9), 0.0);
    sides.minus(pillar).melt(canopy.minus(hoop), 0.001)
}

fn lamp_zone() -> Shape {
    let front = Shape::span(v(1.52, 0.555, 0.22), v(2.0, 0.615, 0.90), 0.025).mirrored(Vec3::Z);
    let rear = Shape::span(v(-2.0, 0.70, -0.70), v(-1.80, 0.745, 0.70), 0.02);
    Shape::union([front, rear])
}

/// A camera in the pillar between the side windows.
fn cameras() -> Shape {
    Shape::span(v(-0.44, 0.83, 0.5), v(-0.36, 0.93, 0.9), 0.0).mirrored(Vec3::Z)
}

/// What feels how fast the wheels turn.
fn hubs() -> Shape {
    both_axles(|x| Shape::rod(Vec3::Z, 0.06, 0.2, 0.0).at(v(x, WHEEL, TRACK)))
}

fn battery() -> Shape {
    Shape::union((0..6).map(|i| {
        let x = -0.86 + 0.30 * i as f32;
        Shape::span(v(x, 0.215, -0.62), v(x + 0.275, 0.365, 0.62), 0.02)
    }))
}

fn cables() -> Shape {
    let run = |a: Vec3, b: Vec3| Shape::limb(a, b, 0.024, 0.024);
    Shape::union([
        run(v(0.90, 0.33, 0.12), v(1.16, 0.36, 0.12)),
        run(v(-0.84, 0.33, 0.12), v(-1.16, 0.36, 0.12)),
        run(v(0.90, 0.40, -0.10), v(0.90, 0.52, -0.10)),
        run(v(0.90, 0.40, -0.10), v(0.60, 0.33, -0.10)),
    ])
    .mirrored(Vec3::Z)
}

/// Two seats on a cross-member, low enough to belong to the lower two layers of parts.
fn seats() -> Shape {
    let squab = Shape::span(v(-0.50, 0.42, -0.23), v(0.04, 0.55, 0.23), 0.05);
    let back =
        Shape::block(v(0.07, 0.25, 0.22), 0.055).turned(Mat3::from_rotation_z(0.34)).at(v(-0.55, 0.70, 0.0));
    let beam = Shape::span(v(-0.70, 0.64, -0.36), v(-0.60, 0.74, 0.50), 0.02);
    squab.melt(back, 0.06).melt(beam, 0.02).at(v(0.12, 0.0, 0.33)).mirrored(Vec3::Z)
}

/// Shelf and centre console. There is no steering wheel: the car drives itself.
fn dashboard() -> Shape {
    let shelf = Shape::span(v(0.52, 0.70, -0.70), v(0.86, 0.82, 0.70), 0.04);
    let console = Shape::span(v(-0.62, 0.40, -0.07), v(0.70, 0.73, 0.07), 0.03);
    shelf.melt(console, 0.08)
}

fn tyre() -> Shape {
    Shape::rod(Vec3::Z, WHEEL, 0.105, 0.045).minus(Shape::rod(Vec3::Z, WHEEL - 0.075, 0.2, 0.0))
}

fn rim() -> Shape {
    let disc = Shape::rod(Vec3::Z, WHEEL - 0.075, 0.075, 0.015);
    let slot = Shape::limb(v(0.0, 0.115, 0.0), v(0.0, 0.195, 0.0), 0.026, 0.045);
    let slot = Shape::new(Aabb { min: v(-0.05, 0.08, -0.2), max: v(0.05, 0.25, 0.2) }, move |p| {
        slot.distance(Vec3::new(p.x, p.y, 0.0))
    });
    let dish = Shape::rod(Vec3::Z, 0.215, 0.03, 0.01).at(v(0.0, 0.0, 0.085));
    let hub = Shape::rod(Vec3::Z, 0.05, 0.085, 0.01);
    disc.minus(Shape::union([slot.around(Vec3::Z, 7), dish])).melt(hub, 0.01)
}

/// One copy per wheel: `part(x)` is the version on the +z side at axle position `x`.
fn both_axles(part: impl Fn(f32) -> Shape) -> Shape {
    Shape::union(AXLES.map(part)).mirrored(Vec3::Z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_the_garage() {
        let bounds = car().bounds;
        assert!((bounds.size().x - 3.9).abs() < 0.05 && bounds.size().z < 1.8, "{bounds:?}");
    }
}
