//! A quadcopter with ducted, rim-driven rotors: each motor is a ring inside its duct, so there is no
//! hub to hold up and nothing sharp to touch.

use glam::{Mat3, Vec3};

use super::{Product, ellipsoid, v};
use crate::{
    Paint,
    shape::{Aabb, Shape, Solid},
};

/// Where the rotors are: distance fore and aft, height, and distance sideways, m.
const ROTOR: Vec3 = v(0.206, 0.082, 0.106);
/// Radii of the duct's outside and of its bore, m.
const DUCT: f32 = 0.101;
const BORE: f32 = 0.079;
/// Lower and upper lip of the ducts, m.
const LIPS: [f32; 2] = [0.053, 0.111];
/// Thickness of the outer panels, m.
const PANEL: f32 = 0.005;
/// Middle and half-axes of the fuselage, m.
const BODY: Vec3 = v(0.0, 0.090, 0.0);
const BODY_HALF: Vec3 = v(0.170, 0.053, 0.090);
/// Camera ball under the nose, and its radius, m.
const CAMERA: Vec3 = v(0.062, 0.034, 0.0);
const CAMERA_RADIUS: f32 = 0.026;

/// The drone.
pub fn drone() -> Product {
    Product::new("drone", "Drone", solids(), [&[-0.100, 0.100], &[0.044, 0.097], &[-0.060, 0.060]])
}

fn solids() -> Vec<Solid> {
    let hull = hull();
    let core = hull.clone().inflated(-PANEL);
    vec![
        hull.painted(Paint::Skin)
            .decal(canopy(), Paint::Window)
            .decal(strips(ROTOR.x), Paint::Lamp)
            .decal(strips(-ROTOR.x), Paint::Coral)
            .decal(core, Paint::Frame),
        feet().painted(Paint::Tread),
        battery().painted(Paint::Battery),
        Shape::span(v(0.112, 0.082, -0.026), v(0.154, 0.108, 0.026), 0.003).painted(Paint::Computer),
        cables().painted(Paint::Conductor),
        each_rotor(motor()).painted(Paint::Motor),
        each_rotor(rotor()).painted(Paint::Ivory),
        camera().painted(Paint::Skin).decal(lens(), Paint::Window),
    ]
}

/// Fuselage, ducts and legs, melted into one form and bored through.
fn hull() -> Shape {
    let middle = 0.5 * (LIPS[0] + LIPS[1]);
    let duct = Shape::rod(Vec3::Y, DUCT, 0.5 * (LIPS[1] - LIPS[0]), 0.010);
    let bore = Shape::rod(Vec3::Y, BORE, 0.1, 0.0);
    let place = |shape: Shape| four(shape.at(v(ROTOR.x, middle, ROTOR.z)));
    let form = ellipsoid(BODY_HALF).at(BODY).melt(place(duct), 0.035).melt(legs(), 0.018);
    // Melting shapes loosens their box.
    let reach = v(ROTOR.x + DUCT, BODY.y + BODY_HALF.y, ROTOR.z + DUCT);
    form.minus(place(bore)).clipped(Aabb { min: -reach, max: reach })
}

/// An oval on top of the nose, behind which the forward cameras sit.
fn canopy() -> Shape {
    ellipsoid(v(0.066, 0.040, 0.044)).at(v(0.050, 0.140, 0.0))
}

/// Light strips on the outer corners of the pair of ducts at `x`: pale ahead, red behind.
fn strips(x: f32) -> Shape {
    let strip = Shape::span(v(0.0, 0.074, -0.045), v(0.2, 0.086, 0.045), 0.005);
    let yaw = if x > 0.0 { -0.6 } else { 0.6 - std::f32::consts::PI };
    strip.turned(Mat3::from_rotation_y(yaw)).at(v(x, 0.0, ROTOR.z)).mirrored(Vec3::Z)
}

fn legs() -> Shape {
    let top = v(ROTOR.x + 0.030, LIPS[0] + 0.006, ROTOR.z + 0.085);
    four(Shape::limb(top, v(ROTOR.x + 0.040, 0.012, ROTOR.z + 0.090), 0.011, 0.0065))
}

fn feet() -> Shape {
    four(Shape::rod(Vec3::Y, 0.0085, 0.007, 0.003).at(v(ROTOR.x + 0.040, 0.007, ROTOR.z + 0.090)))
}

/// Three cells side by side.
fn battery() -> Shape {
    Shape::union((-1..=1).map(|i| {
        let x = 0.050 * i as f32;
        Shape::span(v(x - 0.022, 0.064, -0.064), v(x + 0.022, 0.100, 0.064), 0.005)
    }))
}

/// From the battery to each motor.
fn cables() -> Shape {
    let inward = v(-ROTOR.x, 0.0, -ROTOR.z).normalize();
    let motor = ROTOR + inward * (BORE + 0.006) + Vec3::Y * 0.010;
    four(Shape::limb(v(0.066, 0.097, 0.034), motor, 0.006, 0.006))
}

/// The driven ring around the blades. Origin: middle of the rotor.
fn motor() -> Shape {
    Shape::rod(Vec3::Y, BORE + 0.009, 0.010, 0.002).minus(Shape::rod(Vec3::Y, BORE - 0.002, 0.1, 0.0))
}

/// Blades that hang from the ring and meet in a small spinner.
fn rotor() -> Shape {
    let blade = Shape::block(v(0.5 * BORE, 0.0032, 0.0125), 0.0028).turned(Mat3::from_rotation_x(0.42)).at(v(
        0.5 * BORE,
        0.0,
        0.0,
    ));
    blade.around(Vec3::Y, 5).melt(ellipsoid(v(0.016, 0.013, 0.016)), 0.006)
}

fn camera() -> Shape {
    let neck = Shape::rod(Vec3::Y, 0.012, 0.012, 0.002).at(CAMERA + Vec3::Y * 0.022);
    Shape::ball(CAMERA_RADIUS).at(CAMERA).melt(neck, 0.008)
}

fn lens() -> Shape {
    let sight = v(0.88, -0.47, 0.0).normalize();
    Shape::rod(sight, 0.015, 0.02, 0.0).at(CAMERA + sight * CAMERA_RADIUS)
}

/// The same part at all four corners; `part` is the one at the front, towards +z.
fn four(part: Shape) -> Shape {
    part.mirrored(Vec3::X).mirrored(Vec3::Z)
}

fn each_rotor(part: Shape) -> Shape {
    four(part.at(ROTOR))
}
