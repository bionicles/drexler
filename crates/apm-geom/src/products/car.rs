//! The book's demo product: a light, streamlined electric two-seater.

use glam::{Mat3, Vec3};

use super::{Product, Wheel, curve, v};
use crate::{
    Paint,
    shape::{Aabb, Shape, Solid, smooth_max},
};

/// Half-length, m.
const NOSE: f32 = 1.95;
/// Axle positions along the car, wheel radius, and lateral wheel position, m.
const AXLES: [f32; 2] = [-1.30, 1.30];
const WHEEL: f32 = 0.31;
const TRACK: f32 = 0.735;
/// Axles, and the holes that they turn in: radii, and from where to where they go across the car, m. They begin in the motors
/// and end in the rims.
const AXLE: f32 = 0.040;
const BEARING: f32 = 0.052;
const ACROSS: [f32; 2] = [0.34, 0.67];
/// Thickness of the outer panels, m.
const PANEL: f32 = 0.045;

/// Roof line, sill line, plan outline and glasshouse taper.
const ROOF: &[(f32, f32)] = &[
    (-1.95, 0.80),
    (-1.72, 0.96),
    (-1.1, 1.17),
    (-0.35, 1.30),
    (0.12, 1.25),
    (0.62, 1.06),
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
    Product::new("car", "Car", solids(), [&[-0.65, 0.65], &[0.63, 0.935], &[-0.29, 0.29]]).on(wheels())
}

fn wheels() -> Vec<Wheel> {
    let sides = [-TRACK, TRACK];
    let wheel = |x: f32, z: f32| Wheel {
        room: Shape::rod(Vec3::Z, WHEEL + 0.03, 0.115, 0.0).at(v(x, WHEEL, z)),
        axle: v(x, WHEEL, z),
        radius: WHEEL,
    };
    AXLES.into_iter().flat_map(|x| sides.map(|z| wheel(x, z))).collect()
}

/// Rods with this radius where the axles are.
fn axles(radius: f32, [from, to]: [f32; 2]) -> Shape {
    both_axles(|x| Shape::rod(Vec3::Z, radius, 0.5 * (to - from), 0.0).at(v(x, WHEEL, 0.5 * (from + to))))
}

/// Exterior and one wheel at axle origin. The service cutaway uses the
/// same profiles as the delivered car, with the inside of the bays open.
pub fn service_surfaces() -> [Vec<Solid>; 2] {
    [vec![body().painted(Paint::Skin)], vec![rim().painted(Paint::Ivory), tyre().painted(Paint::Tread)]]
}

fn solids() -> Vec<Solid> {
    let body = body();
    let wells = wells();
    let cabin = cabin(&body);
    let hull = body.clone().minus(wells.clone());
    let shell = hull.clone().minus(body.clone().inflated(-PANEL));

    let core = hull.and(body.inflated(-PANEL)).minus(cabin).minus(axles(BEARING, [0.36, 0.7]));

    vec![
        core.painted(Paint::Frame),
        shell
            .painted(Paint::Skin)
            .decal(glazing(), Paint::Window)
            .decal(lamp_zone(), Paint::Lamp)
            .decal(cameras(), Paint::Computer),
        handles().painted(Paint::Computer),
        battery().minus(wells).painted(Paint::Battery),
        Shape::union(cables()).painted(Paint::Conductor),
        both_axles(motor).painted(Paint::Motor),
        axles(AXLE, ACROSS).painted(Paint::Slate),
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

/// Handles of the doors, with a computer in each that knows who may open them. They are as wide as the car, and fill whole cells of
/// its blocks: on its way through the recycler, the film follows one of these.
fn handles() -> Shape {
    Shape::span(v(-0.08, 0.756, 0.74), v(0.08, 0.80, 0.86), 0.0).mirrored(Vec3::Z)
}

/// What feels how fast the wheels turn.
fn hubs() -> Shape {
    both_axles(|x| Shape::rod(Vec3::Z, 0.06, 0.2, 0.0).at(v(x, WHEEL, TRACK)))
}

/// Room for the wheels. Those in front need more, because they steer: turned about its middle, a wheel sweeps out a ball.
fn wells() -> Shape {
    /// As far in as a wheel gets, and just outside the next block: that one has to stay whole, or arms could not hold it.
    const INSIDE: f32 = TRACK - 0.24;
    let straight = both_axles(|x| Shape::rod(Vec3::Z, WHEEL + 0.06, 0.16, 0.03).at(v(x, WHEEL, TRACK + 0.04)));
    let front = v(AXLES[1], WHEEL, TRACK);
    let far = Vec3::splat(1.0);
    let turning =
        Shape::ball(0.34).at(front).clipped(Aabb { min: (front - far).with_z(INSIDE), max: front + far });
    Shape::union([straight, turning.mirrored(Vec3::Z)])
}

fn battery() -> Shape {
    Shape::union((0..CELLS).map(|n| {
        let [from, to] = cell(n);
        Shape::span(from, to, 0.02)
    }))
}

/// Energy cells under the floor, from back to front.
const CELLS: usize = 6;

/// Two opposite corners of one.
fn cell(n: usize) -> [Vec3; 2] {
    let x = -0.86 + 0.30 * n as f32;
    [v(x, 0.215, -0.62), v(x + 0.275, 0.365, 0.62)]
}

/// Two separate lines, one there and one back. Both run along all energy cells, to both motors of each axle, and up to the
/// computer.
fn cables() -> [Shape; 2] {
    const HIGH: f32 = 0.36;
    let run = |a: Vec3, b: Vec3| Shape::limb(a, b, 0.014, 0.014);
    // One line crosses over to the other side at the far ends of the motors, and one at the near ends, above the first.
    let line = |side: f32, ends: [f32; 2], over: f32| {
        let z = 0.12 * side;
        let along = run(v(ends[0], HIGH, z), v(ends[1], HIGH, z));
        let up = run(v(0.90, HIGH, z), v(0.90, 0.52, z));
        let rise = ends.map(|x| run(v(x, HIGH, z), v(x, over, z)));
        let across = ends.map(|x| run(v(x, over, z), v(x, over, -1.6 * z)));
        Shape::union([along, up].into_iter().chain(rise).chain(across))
    };
    let [back, front] = AXLES;
    [line(1.0, [back - 0.08, front + 0.08], HIGH), line(-1.0, [back + 0.07, front - 0.07], HIGH + 0.07)]
}

/// Two seats on a cross-member, low enough to belong to the lower two layers of parts.
fn seats() -> Shape {
    let squab = Shape::span(v(-0.50, 0.42, -0.23), v(0.04, 0.55, 0.23), 0.05);
    let back =
        Shape::block(v(0.07, 0.215, 0.22), 0.055).turned(Mat3::from_rotation_z(0.34)).at(v(-0.55, 0.665, 0.0));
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

/// The one that drives the wheel on the +z side.
fn motor(x: f32) -> Shape {
    Shape::rod(Vec3::Z, 0.15, 0.17, 0.03).at(v(x, WHEEL, 0.19))
}

/// One copy per wheel: `part(x)` is the version on the +z side at axle position `x`.
fn both_axles(part: impl Fn(f32) -> Shape) -> Shape {
    Shape::union(AXLES.map(part)).mirrored(Vec3::Z)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Between a wheel and the car there is only an axle, and that turns in a hole.
    #[test]
    fn wheels_are_held_by_axles_and_by_nothing_else() {
        let car = car();
        let is_solid = |p: Vec3| car.solids.iter().any(|solid| solid.shape.distance(p) < 0.0);
        for wheel in &car.wheels {
            let side = wheel.axle.z.signum();
            // From the motor to the hub.
            let along = (0..=60).map(|n| wheel.axle.with_z(side * (0.30 + 0.0075 * n as f32)));
            assert!(along.into_iter().all(is_solid), "a gap in the axle at {}", wheel.axle);
            // All around the room of the wheel, nothing touches it but that.
            for (turn, out) in (0..90).flat_map(|turn| (0..12).map(move |out| (turn as f32 * 0.0698, out as f32)))
            {
                let (sin, cos) = turn.sin_cos();
                let around = |radius: f32, z: f32| wheel.axle + v(radius * cos, radius * sin, z);
                assert!(!is_solid(around(WHEEL + 0.03, 0.115 * (out / 6.0 - 1.0))), "the wheel rubs at {turn}");
                let radius = BEARING + (WHEEL + 0.03 - BEARING) * out / 12.0;
                assert!(!is_solid(around(radius, -side * 0.115)), "the wheel rubs inside at {turn}, {radius}");
            }
        }
    }

    /// Points of a box, a centimetre apart, that lie in a shape.
    fn inside(shape: &Shape) -> Vec<Vec3> {
        let Aabb { min, max } = shape.bounds();
        let steps = |from: f32, to: f32| (0..=((to - from) * 100.0) as i32).map(move |n| from + 0.01 * n as f32);
        steps(min.x, max.x)
            .flat_map(|x| steps(min.y, max.y).flat_map(move |y| steps(min.z, max.z).map(move |z| v(x, y, z))))
            .filter(|p| shape.distance(*p) < 0.0)
            .collect()
    }

    #[test]
    fn power_goes_there_and_back_to_every_cell_and_motor() {
        let lines = cables();
        let points = lines.each_ref().map(inside);
        assert!(points[0].iter().all(|p| lines[1].distance(*p) > 0.02), "a short circuit");
        for line in &points {
            for [from, to] in (0..CELLS).map(cell) {
                let touches = line.iter().any(|p| p.cmpgt(from).all() && p.cmplt(to).all());
                assert!(touches, "no cable to the cell at {from}");
            }
            for (x, side) in AXLES.into_iter().flat_map(|x| [(x, 1.0), (x, -1.0)]) {
                let motor = motor(x);
                let touches = line.iter().any(|p| motor.distance(p.with_z(p.z * side)) < 0.0);
                assert!(touches, "no cable to the motor at {x}, side {side}");
            }
        }
    }

    /// As far as it takes to turn within a circle of eleven metres.
    #[test]
    fn front_wheels_can_steer() {
        let (body, wells, [.., front]) = (body(), wells(), AXLES);
        let others = [motor(front), Shape::union(cables())];
        for degrees in (-28..=28).step_by(4) {
            let (sin, cos) = (degrees as f32).to_radians().sin_cos();
            for (turn, out) in (0..72).flat_map(|turn| (-5..=5).map(move |out| (turn, out as f32 / 5.0))) {
                let (up, along) = (turn as f32 * 5f32.to_radians()).sin_cos();
                let (along, out) = (WHEEL * along, 0.105 * out);
                let p = v(front + along * cos + out * sin, WHEEL * (1.0 + up), TRACK - along * sin + out * cos);
                assert!(body.distance(p) > 0.0 || wells.distance(p) < 0.0, "it rubs at {degrees} degrees, {p}");
                assert!(others.iter().all(|other| other.distance(p) > 0.02), "{degrees} degrees, {p}");
            }
        }
    }

    #[test]
    fn fits_the_garage() {
        let bounds = car().bounds;
        assert!((bounds.size().x - 3.9).abs() < 0.05 && bounds.size().z < 1.8, "{bounds:?}");
    }
}
