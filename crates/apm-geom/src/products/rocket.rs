//! A small spaceship for one, lying on two of its fins and a cradle: an engine, two tanks that share
//! a dome, and a cabin behind the nose. Shapes are laid out around the long axis, then lifted.

use glam::{Mat3, Vec3};

use super::{FAR, Product, curve, placed, revolved, slab, v};
use crate::{
    Paint,
    shape::{Aabb, Shape, Solid, smooth_max},
};

/// Ends of the hull, m; the nose points towards +x.
const TAIL: f32 = -3.05;
const NOSE: f32 = 3.86;
/// Widest radius of the hull, m, and the radii of hull and engine along the axis.
const WIDEST: f32 = 1.17;
const OUTLINE: &[(f32, f32)] = &[
    (-3.05, 0.72),
    (-2.3, 0.95),
    (-1.2, 1.13),
    (-0.1, WIDEST),
    (1.05, 1.09),
    (2.1, 0.87),
    (3.05, 0.55),
    (3.6, 0.25),
    (3.86, 0.10),
];
const ENGINE: &[(f32, f32)] =
    &[(-4.0, 0.44), (-3.7, 0.41), (-3.4, 0.34), (-3.15, 0.23), (-3.02, 0.19), (-2.88, 0.22), (-2.7, 0.28)];
/// Leading and trailing edge of a fin: position along the axis for each distance from it.
const LEADING: &[(f32, f32)] = &[(0.6, -0.2), (1.1, -0.8), (1.5, -1.4), (1.9, -2.15), (2.25, -3.1)];
const TRAILING: &[(f32, f32)] = &[(0.6, -2.75), (1.1, -2.90), (1.6, -3.25), (2.25, -3.85)];
/// Distance of the feet from the axis, and their radius, m.
const SPAN: f32 = 2.25;
const FOOT: f32 = 0.15;
/// How far the X of fins reaches up, down and sideways, m.
const REACH: f32 = SPAN * std::f32::consts::FRAC_1_SQRT_2 + FOOT;
/// Hull layers from outside to inside: panel, insulation, tank wall, m.
const PANEL: f32 = 0.06;
const INSULATION: f32 = 0.10;
const TANK: f32 = 0.08;
const WALL: f32 = PANEL + INSULATION + TANK;
/// Ends of the tanks and the cabin on the axis, and radius of the tanks' domes, m.
const OXYGEN: [f32; 2] = [-2.15, -0.05];
const METHANE: f32 = 1.32;
const CABIN: [f32; 2] = [1.62, 2.52];
const DOME: f32 = 1.50;
/// Radius of the portholes, m.
const PORT: f32 = 0.20;

/// The rocket.
pub fn rocket() -> Product {
    // Two of the feet are on the ground.
    let solids = placed(solids(), |shape| shape.at(Vec3::Y * REACH));
    Product::new("rocket", "Rocket", solids, [&[-1.30, 1.05], &[REACH - 0.46, REACH + 0.46], &[-0.46, 0.46]])
}

fn solids() -> Vec<Solid> {
    let hull = section(0.0, [TAIL, NOSE]).melt(Shape::ball(0.10).at(Vec3::X * NOSE), 0.05);
    let core = section(PANEL, [TAIL - 1.0, NOSE - 0.1]);
    let cold = slab(Vec3::X, -2.25, 1.42);
    let insulation = core.clone().minus(section(PANEL + INSULATION, [TAIL, NOSE])).and(cold);
    let holes = portholes(PORT).and(core.clone());
    let rooms = Shape::union([oxygen().minus(baffles()), methane(), cabin(), engine_bay(), holes]);
    vec![
        cradle().minus(hull.clone()).painted(Paint::Mustard).decal(hull.clone().inflated(0.10), Paint::Cushion),
        fins().minus(hull.clone()).painted(Paint::Skin).decal(fins().inflated(-PANEL), Paint::Frame),
        feet().painted(Paint::Tread),
        hull.minus(rooms)
            .painted(Paint::Skin)
            .decal(Shape::union([bands(), portholes(1.35 * PORT)]), Paint::Ivory)
            .decal(slab(Vec3::X, 3.25, FAR), Paint::Coral)
            .decal(core, Paint::Frame)
            .decal(insulation, Paint::Cushion)
            .decal(portholes(0.98 * PORT), Paint::Window),
        engine().painted(Paint::Frame).decal(slab(Vec3::X, -3.02, FAR), Paint::Motor),
        feed_line().painted(Paint::Conductor),
        Shape::rod(Vec3::X, 0.62, 0.045, 0.02).at(Vec3::X * 1.47).painted(Paint::Battery),
        avionics().painted(Paint::Computer),
        couch().painted(Paint::Cushion),
    ]
}

/// The hull's form, pulled in by `depth`, between two positions along the axis.
fn section(depth: f32, ends: [f32; 2]) -> Shape {
    let outline = curve(OUTLINE);
    revolved(ends, WIDEST - depth, move |x| outline(x) - depth)
}

/// The round end of a tank whose apex is at `apex` and which lies towards `side` of it.
fn dome(apex: f32, side: f32) -> Shape {
    Shape::ball(DOME).at(Vec3::X * (apex + side * DOME))
}

fn oxygen() -> Shape {
    section(WALL, OXYGEN).and(dome(OXYGEN[0], 1.0)).and(dome(OXYGEN[1], -1.0))
}

/// Ahead of the oxygen, wrapped around its dome.
fn methane() -> Shape {
    section(WALL, [-0.5, METHANE]).and(dome(METHANE, -1.0)).minus(dome(OXYGEN[1], -1.0).inflated(TANK))
}

/// Rings that stiffen the oxygen tank and keep the liquid from sloshing.
fn baffles() -> Shape {
    let ring = Shape::rod(Vec3::X, 1.2, 0.042, 0.0).minus(Shape::rod(Vec3::X, 0.76, 0.2, 0.0));
    Shape::union([-1.72, -1.10, -0.50].map(|x| ring.clone().at(Vec3::X * x)))
}

/// Room for one, with a flat floor.
fn cabin() -> Shape {
    section(WALL, CABIN).and(slab(Vec3::Y, -0.35, FAR))
}

/// Space around the engine, closed by a base plate.
fn engine_bay() -> Shape {
    section(PANEL + TANK, [TAIL + 0.10, -1.8]).minus(dome(OXYGEN[0], 1.0).inflated(TANK))
}

/// One on each side and one on top.
fn portholes(radius: f32) -> Shape {
    let side = Shape::rod(Vec3::Z, radius, 1.2, 0.0);
    let top = Shape::rod(Vec3::Y, radius, 0.5, 0.0).at(Vec3::Y * 0.8);
    Shape::union([side, top]).at(Vec3::X * 2.18)
}

fn bands() -> Shape {
    Shape::union([slab(Vec3::X, -0.78, -0.46), slab(Vec3::X, 1.28, 1.48)])
}

/// Chamber and bell in one piece, hollow all the way.
fn engine() -> Shape {
    let outline = curve(ENGINE);
    let widest = ENGINE[0].1;
    let outer = revolved([-4.0, -2.45], widest, outline);
    outer.minus(revolved([-4.2, -2.55], widest, move |x| outline(x) - 0.085))
}

/// Brings methane through the oxygen tank to the engine.
fn feed_line() -> Shape {
    Shape::rod(Vec3::X, 0.085, 1.30, 0.0).at(Vec3::X * -1.25)
}

/// The bulkhead in front of the couch.
fn avionics() -> Shape {
    section(WALL - 0.02, [CABIN[1], CABIN[1] + 0.08])
}

/// A chair while the ship lies down, a couch to be pressed into when it climbs.
fn couch() -> Shape {
    let back = Shape::span(v(1.55, -0.36, -0.25), v(1.76, 0.46, 0.25), 0.07);
    let seat = Shape::span(v(1.60, -0.40, -0.25), v(2.26, -0.20, 0.25), 0.07);
    back.melt(seat, 0.10)
}

/// Four fins that sweep back into legs.
fn fins() -> Shape {
    let (leading, trailing) = (curve(LEADING), curve(TRAILING));
    let bounds = Aabb { min: v(-3.95, 0.5, -0.15), max: v(-0.3, SPAN, 0.15) };
    let fin = Shape::new(bounds, move |p| {
        let edges = smooth_max(p.x - leading(p.y), trailing(p.y) - p.x, 0.1) * 0.5;
        let side = p.z.abs() - 0.16 + 0.035 * p.y;
        smooth_max(smooth_max(edges, side, 0.10), p.y - SPAN, 0.10).max(0.6 - p.y)
    });
    let leg = Shape::limb(v(-3.82, SPAN, 0.0), v(-2.70, SPAN - 0.20, 0.0), FOOT - 0.02, 0.05);
    in_an_x(fin.melt(leg, 0.10))
}

fn feet() -> Shape {
    in_an_x(Shape::rod(Vec3::X, FOOT, 0.06, 0.02).at(v(-3.94, SPAN, 0.0)))
}

/// Four copies of a part made in the upright plane through the axis, each half way between up and sideways.
fn in_an_x(part: Shape) -> Shape {
    let four = part.turned(Mat3::from_rotation_x(std::f32::consts::FRAC_PI_4)).around(Vec3::X, 4);
    // Turning a shape turns its box, which is looser than need be.
    let reach = v(FAR, REACH, REACH);
    four.clipped(Aabb { min: -reach, max: reach })
}

/// Holds up the front: a saddle on a broad foot, with an arch cut out.
fn cradle() -> Shape {
    let saddle = Shape::span(v(1.60, 0.1 - REACH, -0.37), v(2.02, -0.60, 0.37), 0.02);
    let foot = Shape::span(v(1.40, -REACH, -0.43), v(2.22, 0.16 - REACH, 0.43), 0.02);
    Shape::union([saddle, foot]).minus(Shape::rod(Vec3::X, 0.24, 1.0, 0.0).at(v(1.8, 0.08 - REACH, 0.0)))
}
