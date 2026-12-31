//! A humanoid robot, as tall as a person. The factory builds it lying on its back, with its arms raised: so it fits the long, low chamber,
//! and each of the 27 parts holds together.
//!
//! What moves it, feeds it and steers it has a place and a weight, as in the car, but no designed inside.

use glam::Vec3;

use super::{Product, ellipsoid, slab, v};
use crate::{
    Paint,
    shape::{Aabb, Shape, Solid},
};

/// From soles to crown, m.
const TALL: f32 = 1.75;
/// How far its middle is above the ground when it lies there, and how far its back is from that, m.
const MIDDLE: f32 = 0.105;
/// Thickness of the outer panels, m.
const PANEL: f32 = 0.012;

/// Joints and tips on its left side: height above the soles, distance from the middle, and distance towards the front, m.
const TOES: [f32; 3] = [0.036, 0.178, 0.110];
const HEEL: [f32; 3] = [0.044, 0.165, -0.045];
const ANKLE: [f32; 3] = [0.100, 0.165, -0.028];
const CALF: [f32; 3] = [0.350, 0.163, -0.026];
const KNEE: [f32; 3] = [0.500, 0.160, -0.020];
const HIP: [f32; 3] = [0.880, 0.115, 0.0];
const SHOULDER: [f32; 3] = [1.400, 0.205, 0.0];
const ELBOW: [f32; 3] = [1.335, 0.365, 0.005];
const WRIST: [f32; 3] = [1.580, 0.385, 0.005];

/// The humanoid.
pub fn humanoid() -> Product {
    let x = |height: f32| height - 0.5 * TALL;
    let cuts: [&[f32]; 3] = [&[x(0.585), x(1.165)], &[MIDDLE - 0.030, MIDDLE + 0.050], &[-0.085, 0.085]];
    Product::new("humanoid", "Humanoid", solids(), cuts)
}

/// Where a place on the standing robot is when it lies on its back.
fn lying([height, aside, front]: [f32; 3]) -> Vec3 {
    v(height - 0.5 * TALL, MIDDLE + front, aside)
}

fn limb(from: [f32; 3], to: [f32; 3], thick: [f32; 2]) -> Shape {
    Shape::limb(lying(from), lying(to), thick[0], thick[1])
}

/// The same part on both sides; `part` is the left one.
fn both(part: Shape) -> Shape {
    part.mirrored(Vec3::Z)
}

/// A rounded box around a place in the middle, by its half height, width and depth.
fn bulk(height: f32, half: [f32; 3], round: f32) -> Shape {
    Shape::block(v(half[0], half[2], half[1]), round).at(lying([height, 0.0, 0.0]))
}

/// Everything between two heights.
fn between(low: f32, high: f32) -> Shape {
    slab(Vec3::X, low - 0.5 * TALL, high - 0.5 * TALL)
}

fn solids() -> Vec<Solid> {
    let hull = hull();
    let core = hull.clone().inflated(-PANEL);
    vec![
        hull.painted(Paint::Skin)
            .decal(between(1.005, 1.105), Paint::Frame)
            .decal(both(palms_and_fingers()), Paint::Frame)
            .decal(visor(), Paint::Window)
            .decal(core, Paint::Frame)
            .decal(between(0.0, 0.016), Paint::Tread),
        heart().painted(Paint::Battery),
        brain().painted(Paint::Computer),
        nerves().painted(Paint::Conductor),
        both(joints()).painted(Paint::Motor),
        both(caps()).painted(Paint::Frame),
        lights().painted(Paint::Lamp),
    ]
}

/// Trunk, head, arms and legs, melted into one form.
fn hull() -> Shape {
    let trunk = bulk(1.285, [0.150, 0.170, 0.103], 0.070)
        .melt(bulk(1.060, [0.130, 0.122, 0.082], 0.065), 0.030)
        .melt(bulk(0.930, [0.090, 0.150, 0.092], 0.070), 0.030);
    let neck = limb([1.40, 0.0, 0.0], [1.56, 0.0, 0.004], [0.060, 0.055]);
    let head = ellipsoid(v(0.118, 0.098, 0.076)).at(lying([1.632, 0.0, 0.006]));
    let leg = limb(HEEL, TOES, [0.042, 0.033])
        .melt(limb(ANKLE, KNEE, [0.037, 0.050]), 0.025)
        .melt(limb(ANKLE, CALF, [0.037, 0.053]), 0.020)
        .melt(limb(KNEE, HIP, [0.051, 0.079]), 0.020);
    let arm =
        limb(SHOULDER, ELBOW, [0.056, 0.043]).melt(limb(ELBOW, WRIST, [0.044, 0.029]), 0.015).melt(hand(), 0.012);
    let form = trunk.melt(neck, 0.030).melt(head, 0.020).melt(both(leg), 0.030).melt(both(arm), 0.030);
    // It stands on flat soles, and lies on a flat back. Melting also loosens the box around it.
    let reach = v(0.5 * TALL, 2.0 * MIDDLE + 0.045, 0.440);
    form.clipped(Aabb { min: v(-reach.x, 0.0, -reach.z), max: reach })
}

/// The palm looks ahead, with four fingers up, and the thumb towards the head.
fn hand() -> Shape {
    let [height, aside, front] = WRIST;
    let palm = Shape::block(v(0.040, 0.014, 0.035), 0.012).at(lying([height + 0.055, aside, front]));
    let finger = |n: usize| {
        let [out, long] = [[-0.027, 0.060], [-0.009, 0.070], [0.009, 0.066], [0.027, 0.052]][n];
        limb(
            [height + 0.088, aside + out, front],
            [height + 0.092 + long, aside + 1.15 * out, front + 0.006],
            [0.0092, 0.0078],
        )
    };
    let thumb = limb(
        [height + 0.035, aside - 0.026, front],
        [height + 0.080, aside - 0.062, front + 0.014],
        [0.0110, 0.0085],
    );
    Shape::union((0..4).map(finger)).melt(palm, 0.006).melt(thumb, 0.008)
}

fn palms_and_fingers() -> Shape {
    let [height, aside, _] = WRIST;
    Shape::span(v(height - 0.5 * TALL - 0.004, 0.0, aside - 0.09), v(0.5 * TALL, 1.0, aside + 0.09), 0.0)
}

/// A dark pane instead of a face.
fn visor() -> Shape {
    ellipsoid(v(0.052, 0.060, 0.066)).at(lying([1.640, 0.0, 0.090]))
}

/// Energy cells fill the chest.
fn heart() -> Shape {
    bulk(1.300, [0.085, 0.110, 0.058], 0.020)
}

fn brain() -> Shape {
    ellipsoid(v(0.060, 0.045, 0.046)).at(lying([1.640, 0.0, -0.014]))
}

/// Cables from the chest to the head, and through arms and legs.
fn nerves() -> Shape {
    let along =
        |places: &[[f32; 3]]| Shape::union(places.windows(2).map(|pair| limb(pair[0], pair[1], [0.010, 0.010])));
    let spine = along(&[[0.930, 0.0, -0.030], [1.250, 0.0, -0.030], [1.600, 0.0, -0.010]]);
    let side = along(&[[0.930, 0.0, -0.030], HIP, KNEE, ANKLE])
        .melt(along(&[[1.330, 0.0, -0.030], SHOULDER, ELBOW, WRIST]), 0.001);
    spine.melt(both(side), 0.001)
}

/// Motors where it bends: hips, knees, ankles, shoulders and elbows.
fn joints() -> Shape {
    let disc =
        |at: [f32; 3], axis: Vec3, radius: f32, half: f32| Shape::rod(axis, radius, half, 0.006).at(lying(at));
    Shape::union([
        disc([HIP[0] + 0.020, HIP[1] + 0.055, HIP[2]], Vec3::Z, 0.056, 0.030),
        disc(KNEE, Vec3::Z, 0.043, 0.056),
        disc(ANKLE, Vec3::Z, 0.030, 0.043),
        disc(SHOULDER, Vec3::Y, 0.052, 0.066),
        disc(ELBOW, Vec3::Y, 0.036, 0.050),
    ])
}

/// Lids on the motors that one sees from the front and from the side.
fn caps() -> Shape {
    let lid = |[height, aside, front]: [f32; 3], axis: Vec3, radius: f32, out: f32| {
        Shape::rod(axis, radius, 0.005, 0.002).at(lying([height, aside, front]) + axis * out)
    };
    Shape::union([
        lid([HIP[0] + 0.020, HIP[1] + 0.055, HIP[2]], Vec3::Z, 0.032, 0.029),
        lid(KNEE, Vec3::Z, 0.024, 0.055),
        lid(SHOULDER, Vec3::Y, 0.030, 0.065),
        lid(ELBOW, Vec3::Y, 0.020, 0.049),
    ])
}

/// Two eyes behind the pane, and a lamp on the chest that says that it is on.
fn lights() -> Shape {
    let eyes = both(Shape::ball(0.0100).at(lying([1.652, 0.028, 0.096])));
    let on = Shape::rod(Vec3::Y, 0.020, 0.006, 0.003).at(lying([1.330, 0.0, 0.102]));
    eyes.melt(on, 0.001)
}
