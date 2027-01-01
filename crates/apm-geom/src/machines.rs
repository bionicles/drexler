//! The machinery of one chamber, in *chamber units*: the chamber is 1 long whatever its real size.
//!
//! Axes: x is the flow direction (feeder wall at −½, exit at +½), y is up, z points to the window.

use apm_core::strategy::grip;
use glam::{Mat3, Vec3};

use crate::{
    mesh::{Detail, Mesh, Vertex},
    palette::Paint,
    products::ENVELOPE,
    shape::{Aabb, Shape, Solid, layered},
};

/// Chamber height and depth relative to its length.
pub const HEIGHT: f32 = 0.5;
/// See [`HEIGHT`].
pub const DEPTH: f32 = 3.9 / 6.4;
/// Thickness of the shell; neighbouring chambers' shells touch.
pub const WALL: f32 = 0.016;
/// Height of the surface that parts are assembled on.
pub const TABLE: f32 = -0.205;
/// Centre of the assembled product along the flow.
pub const STAND: f32 = 0.155;
/// Shoulder height above an arm's mounting plate.
pub const SHOULDER: f32 = 0.062;
/// Lengths of upper arm and forearm.
pub const LINKS: [f32; 2] = [grip::LINKS[0] as f32, grip::LINKS[1] as f32];
/// Radii of the upper arm at the shoulder and at the elbow, and of the forearm at the elbow and at the wrist.
pub const GIRTH: [[f32; 2]; 2] =
    [[grip::GIRTH[0][0] as f32, grip::GIRTH[0][1] as f32], [grip::GIRTH[1][0] as f32, grip::GIRTH[1][1] as f32]];
/// Distance from the centre line of the rails that carry the arms: on the floor, and under the ceiling.
pub const RAILS: [f32; 2] = [0.235, 0.066];
/// Length of the receiving dock: just enough for one product and the gates at both ends.
pub const DOCK: f32 = 0.70;
/// How far the platform on the dock moves a car to the back, out of the way between the factory and the recycler.
pub const ASIDE: f32 = 0.50;
/// How long the road is, from the same place as the dock: it runs behind the recycler.
pub const ROAD: f32 = 2.4;
/// Half the size of that platform.
pub const PLATFORM: Vec3 = Vec3::new(0.29, 0.0012, 0.15);
/// Wrist axis to gripper face. Short, so that a tall part can be taken from a hatch right under the ceiling.
pub const HAND: f32 = grip::DROP as f32;

/// Half-size of the gripper, seen from above.
pub const GRIPPER: Vec3 = Vec3::new((grip::SPACING + grip::WIDTH / 2.0) as f32, 0.0, (grip::DEPTH / 2.0) as f32);

/// How thick, how high, and half how wide a pusher is.
pub const PUSHER: Vec3 = Vec3::new(0.012, 0.027, 0.115);
const HALF: Vec3 = Vec3::new(0.5, 0.5 * HEIGHT, 0.5 * DEPTH);

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Floor, ceiling and back wall, with what is fixed to them. The left, right and front are open; next to its
/// neighbours, one chamber's back wall is the other's front. All of it is boxes, which take few triangles; they
/// may run into each other where nobody can see it.
pub fn room() -> Vec<Solid> {
    walls(true)
}

/// How many stripes there are on the back wall, and from where to where each of them is.
const STRIPES: i32 = 7;
fn stripe(i: i32) -> [f32; 2] {
    [-0.005, 0.005].map(|half| -0.42 + 0.14 * i as f32 + half)
}

/// See [`room`].
fn walls(are_striped: bool) -> Vec<Solid> {
    let slab = |min: Vec3, max: Vec3| Shape::span(min, max, 0.0);
    // Set back a little behind the frame on every side, so that the two never share a plane.
    let out = HALF - 0.002;
    // Painted stripes give the back wall some scale. It is made of upright boards, so that wall and stripes are one
    // flat surface.
    let board = |from: f32, to: f32, paint: Paint| {
        slab(v(from, -HALF.y + WALL, -out.z), v(to, HALF.y - WALL, -HALF.z + WALL)).painted(paint)
    };
    let light = |x: f32| {
        slab(v(x - 0.13, HALF.y - WALL - 0.003, -0.055), v(x + 0.13, HALF.y - WALL + 0.004, 0.055))
            .painted(Paint::Glow)
    };
    let mut solids = vec![
        slab(-out, v(out.x, -HALF.y + WALL, out.z)).painted(Paint::Floor),
        slab(v(-out.x, HALF.y - WALL, -out.z), out).painted(Paint::Slate),
        // A sill between the posts.
        slab(v(-0.48, -HALF.y, HALF.z - 0.02), v(0.48, -HALF.y + 0.024, HALF.z)).painted(Paint::Ivory),
        light(-0.2),
        light(0.2),
    ];
    let mut end = -out.x;
    for [from, to] in (0..STRIPES).map(stripe).filter(|_| are_striped) {
        solids.extend([board(end, from, Paint::Wall), board(from, to, Paint::Frame)]);
        end = to;
    }
    solids.push(board(end, out.x, Paint::Wall));
    solids
}

/// A room in which arms can move, if it is `with_rails`; without, one in which a line can run.
pub fn shell(with_rails: bool) -> Vec<Solid> {
    let slate = |shape: Shape| shape.painted(Paint::Slate);
    let mut solids = room();
    if with_rails {
        solids.extend(rails().map(slate));
    } else {
        solids.extend(runway().map(slate));
    }
    solids
}

/// Where parts from the bottom hatches of a line begin to rise to the height of the table, and where they are there:
/// their centres along the flow.
pub const RISE: [f32; 2] = [-0.390, -0.285];

/// How far a surface has risen that starts `ahead` of the centre of a part and lifts it as [`RISE`] says.
fn risen(ahead: f32, x: f32) -> f32 {
    let t = ((x - ahead - RISE[0]) / (RISE[1] - RISE[0])).clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// The ramp that lifts parts from the bottom hatches of a line to the table by their front edges, and a plate on
/// either side of the table for the outer bars.
fn runway() -> [Shape; 3] {
    let front = 0.1;
    let (low, end) = (TABLE - 0.031, -0.172);
    let bounds = Aabb { min: v(RISE[0], low - 0.01, -0.25), max: v(end, TABLE, 0.25) };
    let ramp = Shape::new(bounds.grow(0.01), move |p| p.y - low - (TABLE - 0.0005 - low) * risen(front, p.x))
        .and(Shape::span(bounds.min, bounds.max, 0.0));
    let plate = |z: f32| Shape::span(v(end, TABLE - 0.012, z - 0.04), v(0.42, TABLE - 0.0005, z + 0.04), 0.0);
    [ramp, plate(-0.213), plate(0.213)]
}

/// The rails that the feet of the arms slide along. On the floor they start beyond the parts from the lowest
/// hatches.
fn rails() -> [Shape; 4] {
    let beam = |from: f32, y: f32, z: f32| {
        Shape::span(v(from, y - 0.007, z - 0.012), v(0.480, y + 0.007, z + 0.012), 0.0)
    };
    let [floor, ceiling] = RAILS;
    let pair = |from: f32, y: f32, z: f32| [beam(from, y, z), beam(from, y, -z)];
    let ([a, b], [c, d]) = (pair(-0.26, WALL - HALF.y, floor), pair(-0.475, HALF.y - WALL, ceiling));
    [a, b, c, d]
}

/// Thickness of a frame's beams.
pub const BEAM: f32 = 0.020;

/// A portal frame around x = 0.
fn portal() -> Shape {
    let t = BEAM;
    let span = |min: Vec3, max: Vec3| Shape::span(min.with_x(-0.5 * t), max.with_x(0.5 * t), 0.0);
    Shape::union([
        span(v(0.0, -HALF.y, HALF.z - t), HALF),
        span(-HALF, v(0.0, HALF.y, -HALF.z + t)),
        span(-HALF, v(0.0, -HALF.y + t, HALF.z)),
        span(v(0.0, HALF.y - t, -HALF.z), HALF),
    ])
}

/// The beam that joins two portals along the front.
fn rail() -> Shape {
    Shape::span(v(-0.5, HALF.y - BEAM, HALF.z - BEAM), v(0.5, HALF.y, HALF.z), 0.0)
}

/// Portal frames at both ends, joined along the front.
pub fn frame() -> Vec<Solid> {
    let ends = [-0.5 + 0.5 * BEAM, 0.5 - 0.5 * BEAM].map(|x| portal().at(Vec3::X * x));
    vec![Shape::union([ends[0].clone(), ends[1].clone(), rail()]).painted(Paint::Ivory)]
}

/// The same in pieces, for passing it quickly: half a portal on either side of where two frames meet, and the beam.
pub fn frame_in_pieces() -> [Vec<Solid>; 2] {
    [portal(), rail()].map(|shape| vec![shape.painted(Paint::Ivory)])
}

/// Floor, ceiling and back wall of a room for arms, without the stripes.
pub fn bare() -> Vec<Solid> {
    walls(false).into_iter().chain(rails().map(|rail| rail.painted(Paint::Slate))).collect()
}

/// The same from afar: without rails, and without what is hidden in the ceiling. Enough when a room is this many pixels wide.
pub fn bare_afar() -> Mesh {
    let (lights, walls): (Vec<_>, Vec<_>) = walls(false).into_iter().partition(|solid| solid.paint == Paint::Glow);
    let plain = |solids: &[Solid]| Mesh::of(solids, Detail::light(0.006));
    let mut mesh = plain(&walls);
    mesh.append(&plain(&lights).facing(&[-Vec3::Y]));
    mesh
}

/// See [`bare_afar`] and [`table_afar`]: then, the grooves of a table are a third of a pixel wide.
pub const AFAR: f32 = 30.0;

/// The stripes on the back wall: low and high corners.
pub fn stripes() -> impl Iterator<Item = [Vec3; 2]> {
    (0..STRIPES).map(|i| {
        let [from, to] = stripe(i);
        [v(from, -HALF.y + WALL, 0.002 - HALF.z), v(to, HALF.y - WALL, WALL - HALF.z)]
    })
}

/// How deep the stand-in for a wall of feeder chambers is, as a fraction of their real depth.
pub const FLAT: f32 = 0.18;

/// Recess for the bottom trays. Keep half the floor under them, leave
/// the uprights intact and stop where the arm rails begin.
pub fn tray_slot() -> Aabb {
    let edge = HALF.z - 2. * WALL;
    Aabb { min: v(-0.5 - BEAM, -HALF.y + 0.5 * WALL, -edge), max: v(-0.26, TABLE, edge) }
}

/// Floor with a rectangular recess for the tray. Keep all four pieces
/// flat. Thousands of these rooms are visible on the way out of the oven.
pub fn tray_room(rails: bool) -> Vec<Solid> {
    let mut room = shell(rails);
    let floor = room.iter().position(|s| s.paint == Paint::Floor).expect("room floor");
    let bounds = room.remove(floor).shape.bounds();
    let slot = bounds.intersect(tray_slot());
    let (a, b) = (bounds.min, bounds.max);
    let mut lay = |lo, hi| room.push(Shape::span(lo, hi, 0.0).painted(Paint::Floor));
    lay(a.with_x(slot.max.x), b);
    let end = b.with_x(slot.max.x);
    lay(a, end.with_y(slot.min.y));
    let lip = a.with_y(slot.min.y);
    lay(lip, end.with_z(slot.min.z));
    lay(lip.with_z(slot.max.z), end);
    room
}

/// Width of the beam between the two sliding ends, relative to them.
pub const WEB: f32 = 0.7;

/// The sliding crossbeam and one telescoping shoe, each in a unit box.
/// The wide ends run in the walls. The yellow face carries the grip.
pub fn press() -> [Vec<Solid>; 2] {
    let bar = |a, b, paint| Shape::span(a, b, 0.0).painted(paint);
    let end = |z| bar(v(-0.5, -0.5, z), v(0.5, 0.5, z + 0.04), Paint::Slate);
    let beam = bar(v(-0.5 * WEB, -0.5, -0.46), v(0.5 * WEB, 0.5, 0.46), Paint::Ivory);
    let stem = bar(v(-0.33, 0.05, -0.32), v(0.33, 0.5, 0.32), Paint::Slate);
    let rim = bar(v(-0.5, -0.5, -0.5), v(0.5, 0.05, 0.5), Paint::Mustard);
    [vec![end(-0.5), beam, end(0.46)], vec![stem, rim]]
}

/// The shuttle that pushes a finished product out of the chamber, or pulls it in when the factory runs backwards: a
/// plate that stands on the table, with feet in its grooves. Origin: where it touches the product, at table height.
pub fn pusher() -> Vec<Solid> {
    let plate =
        Shape::span(v(-PUSHER.x, 0.001, -PUSHER.z), v(0.0, PUSHER.y, PUSHER.z), 0.0).painted(Paint::Mustard);
    let foot = |z: f32| Shape::span(v(-0.018, -0.005, z - 0.005), v(-0.002, 0.004, z + 0.005), 0.0);
    vec![plate, foot(-0.10).painted(Paint::Slate), foot(0.10).painted(Paint::Slate)]
}

/// Closes a chamber off from what is behind it.
pub fn shutter() -> Vec<Solid> {
    let half = v(0.0005, HALF.y, HALF.z - 0.001);
    vec![Shape::span(v(-0.5, 0.0, 0.0) - half, v(-0.5, 0.0, 0.0) + half, 0.0).painted(Paint::Wall)]
}

/// Stand-in for a feeder wall whose chambers are too small to draw one by one: their frames, and what is dark
/// between them. It looks just like the chambers do when they are flattened to [`FLAT`] and lost in haze.
pub fn mosaic() -> [Vec<Solid>; 2] {
    let slab = |min: Vec3, max: Vec3, paint: Paint| Shape::span(min, max, 0.0).painted(paint);
    // Thickness of the beams, and of the floors and walls between them.
    let [beam, wall] = [0.020 / 3.0, WALL / 3.0];
    let (left, right) = (-0.5 - FLAT / 3.0, -0.5);
    // Where one chamber ends and the next begins, `thick` on either side.
    let seam = |size: f32, i: i32, thick: f32| {
        let at = (i as f32 / 3.0 - 0.5) * size;
        [(at - thick).max(-0.5 * size), (at + thick).min(0.5 * size)]
    };
    let mut frames = vec![slab(v(left, -HALF.y, HALF.z - beam), v(left + beam, HALF.y, HALF.z), Paint::Ivory)];
    let mut dark = vec![slab(v(left, -HALF.y, -HALF.z), v(left + 0.001, HALF.y, HALF.z - 0.001), Paint::Wall)];
    for i in 0..=3 {
        let ([y, top], [z, front]) = (seam(HEIGHT, i, beam), seam(DEPTH, i, beam));
        frames.push(slab(v(right - beam, y, -HALF.z), v(right, top, HALF.z), Paint::Ivory));
        frames.push(slab(v(right - beam, -HALF.y, z), v(right, HALF.y, front), Paint::Ivory));
        frames.push(slab(v(left, y, HALF.z - beam), v(right, top, HALF.z), Paint::Ivory));
        let [y, top] = seam(HEIGHT, i, wall);
        dark.push(slab(v(left, y, -HALF.z), v(right - 0.001, top, HALF.z - 0.001), Paint::Floor));
    }
    [frames, dark]
}

/// The table where the product grows, on its lift, with two grooves that lead to the exit.
pub fn table() -> Vec<Solid> {
    let [edge, groove, half_groove] = [0.17, 0.10, 0.006];
    let strip = |from: f32, to: f32, top: f32| Shape::span(v(-0.17, TABLE - 0.016, from), v(0.5, top, to), 0.0);
    let (left, right) = (groove - half_groove, groove + half_groove);
    let top = [
        strip(-edge, -right, TABLE),
        strip(-right, -left, TABLE - 0.006),
        strip(-left, left, TABLE),
        strip(left, right, TABLE - 0.006),
        strip(right, edge, TABLE),
    ];
    // Under each end, a pillar on a base.
    let square =
        |x: f32, half: f32, from: f32, to: f32| Shape::span(v(x - half, from, -half), v(x + half, to, half), 0.0);
    let pillar = |x: f32| square(x, 0.030, -HALF.y + WALL, TABLE - 0.010).painted(Paint::Slate);
    let base = |x: f32| square(x, 0.045, -HALF.y + WALL - 0.002, -HALF.y + WALL + 0.009).painted(Paint::Mustard);
    let mut solids = top.map(|strip| strip.painted(Paint::Ivory)).to_vec();
    solids.extend([-0.02, 0.33].into_iter().flat_map(|x| [pillar(x), base(x)]));
    solids
}

/// The same from afar: a plate on two pillars, without the ends of these, which are hidden.
pub fn table_afar() -> Mesh {
    let plain = |shape: Shape, paint: Paint| Mesh::of(&[shape.painted(paint)], Detail::light(0.006));
    let mut mesh = plain(Shape::span(v(-0.17, TABLE - 0.016, -0.17), v(0.5, TABLE, 0.17), 0.0), Paint::Ivory);
    for x in [-0.02, 0.33] {
        let pillar = Shape::span(v(x - 0.030, -HALF.y + WALL, -0.030), v(x + 0.030, TABLE - 0.010, 0.030), 0.0);
        mesh.append(&plain(pillar, Paint::Slate).facing(&[Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z]));
    }
    mesh
}

/// The ledge under a hatch, where a finished part waits. Shorter and narrower than the part, so that arms can
/// get at the hatches around it. Origin: middle of the chamber's right face, at table height, in the feeder's
/// own units.
pub fn ledge() -> Vec<Solid> {
    let bar = |z: f32, from: f32, to: f32| Shape::span(v(from, -0.010, z - 0.015), v(to, 0.0, z + 0.015), 0.0);
    let tongue = |z: f32| [bar(z, -0.02, 0.36).painted(Paint::Slate), bar(z, 0.36, 0.38).painted(Paint::Mustard)];
    [tongue(-0.05), tongue(0.05)].concat()
}

/// Upper arm and forearm as plain sticks: enough when a whole arm is a dozen pixels long.
pub fn sticks() -> [Solid; 2] {
    [0, 1].map(|i| {
        let half = 0.46 * (GIRTH[i][0] + GIRTH[i][1]);
        Shape::span(v(-half, 0.0, -half), v(half, LINKS[i], half), 0.0).painted(Paint::Ivory)
    })
}

/// Foot of an arm: a sled that slides along its rail in x. Origin: middle of its underside, y pointing away
/// from the mount.
pub fn foot() -> Vec<Solid> {
    let sled = Shape::block(v(0.046, 0.007, 0.030), 0.003).at(v(0.0, 0.007, 0.0));
    let bolt = Shape::rod(Vec3::Y, 0.005, 0.004, 0.001).at(v(0.037, 0.014, 0.021));
    let drum = Shape::rod(Vec3::Y, 0.030, 0.012, 0.003).at(v(0.0, 0.024, 0.0));
    layered(vec![
        Shape::union([sled, drum]).painted(Paint::Slate),
        bolt.mirrored(Vec3::X).mirrored(Vec3::Z).painted(Paint::Mustard),
    ])
}

/// Turning shoulder. Same origin as the foot; the joint axis is z.
pub fn turret() -> Vec<Solid> {
    let neck = Shape::rod(Vec3::Y, 0.027, 0.013, 0.004).at(v(0.0, 0.046, 0.0));
    let cheek = Shape::rod(Vec3::Z, 0.027, 0.026, 0.006).at(v(0.0, SHOULDER, 0.0));
    vec![
        neck.melt(cheek, 0.02).painted(Paint::Ivory),
        pin(0.019, 0.0335).at(v(0.0, SHOULDER, 0.0)).painted(Paint::Slate),
    ]
}

/// Upper arm: joint at the origin, elbow at `LINKS[0]` along y.
pub fn upper_arm() -> Vec<Solid> {
    link(LINKS[0], GIRTH[0], 0.014)
}

/// Forearm: elbow at the origin, wrist at `LINKS[1]` along y.
pub fn forearm() -> Vec<Solid> {
    link(LINKS[1], GIRTH[1], 0.0085)
}

/// Wrist and gripper: wrist axis at the origin, gripping face at −[`HAND`] along y.
pub fn hand() -> Vec<Solid> {
    let wrist = Shape::ball(0.0100);
    let stem = Shape::rod(Vec3::Y, grip::STEM as f32, 0.006, 0.001).at(v(0.0, -0.008, 0.0));
    let palm = Shape::span(v(-0.030, -HAND + 0.003, -0.012), v(0.030, -HAND + 0.009, 0.012), 0.002);
    let pads = Shape::union([-1.0, 1.0].map(|side| {
        let x = side * grip::SPACING as f32;
        let half = grip::WIDTH as f32 / 2.0;
        Shape::span(v(x - half, -HAND, -GRIPPER.z), v(x + half, -HAND + 0.005, GRIPPER.z), 0.0)
    }));
    layered(vec![
        Shape::union([wrist, stem]).painted(Paint::Slate),
        palm.painted(Paint::Mustard),
        pads.painted(Paint::Tread),
    ])
}

fn link(length: f32, radii: [f32; 2], hub: f32) -> Vec<Solid> {
    let tip = Vec3::Y * length;
    let sleeve = Shape::limb(Vec3::Y * 0.012, tip - Vec3::Y * 0.010, radii[0], radii[1]);
    let knuckle = Shape::rod(Vec3::Z, 1.15 * radii[1], 1.05 * radii[1], 0.003).at(tip);
    let band = Shape::rod(Vec3::Y, 1.0, 0.0065, 0.0).at(Vec3::Y * 0.70 * length);
    vec![
        sleeve.melt(knuckle, 0.012).painted(Paint::Ivory).decal(band, Paint::Coral),
        pin(hub, 1.05 * radii[1] + 0.004).at(tip).painted(Paint::Slate),
    ]
}

/// The pin of a joint, which shows at both ends. It overlaps the knuckle around it: cutting a hole for it would
/// leave a wall too thin to mesh well, where nobody can see it.
fn pin(radius: f32, half_width: f32) -> Shape {
    Shape::rod(Vec3::Z, radius, half_width, 0.002)
}

/// Room between the largest product there may be and the walls of the way out.
const ROOM: f32 = 0.011;
/// Half the height and half the width of the way out, and the radius of its upper corners. It stands on the table, and lets
/// every product pass. The sleeve is just as wide, so that nothing but the sleeve can be seen through the open door.
pub const PORT: [f32; 3] = [0.5 * (ENVELOPE.y + ROOM), 0.5 * ENVELOPE.z + ROOM, 0.05];
/// Height of its middle.
pub const PORT_AT: f32 = TABLE + PORT[0];
/// How far the end wall reaches out of the chamber: a sheet on the inside, the gap that the door slides in, and the plate
/// that the sleeve is sealed to.
pub const END_WALL: [f32; 3] = [0.504, 0.512, 0.519];

/// A bar along x, as wide as the way out or `less`, and round at its upper corners. If it is narrower, it goes on below, so
/// that what is cut out with it has no sill: a car could not roll over one.
fn passage(less: f32) -> Shape {
    let [half_y, half_z, r] = PORT.map(|size| size - less);
    let floor = -PORT[0] + if less > 0.0 { -0.01 } else { less };
    let bounds = Aabb::centered(Vec3::ZERO, v(1.1, PORT[0] + 0.02, half_z + 0.01));
    Shape::new(bounds, move |p| {
        let q = glam::Vec2::new(p.y.max(0.0) - half_y + r, p.z.abs() - half_z + r);
        let side = q.max(glam::Vec2::ZERO).length() + q.max_element().min(0.0) - r;
        side.max(floor - p.y)
    })
}

/// The wall at the right end of the outermost chamber. The only hole in it is the way out, and that is closed by a door
/// between two plates, like the gate of a vacuum chamber.
pub fn end_wall() -> Vec<Solid> {
    let [inside, gap, outside] = END_WALL;
    let hole = passage(0.0).at(Vec3::Y * PORT_AT);
    let sheet =
        Shape::span(v(0.4985, -HALF.y + 0.010, -HALF.z + 0.010), v(inside, HALF.y - 0.010, HALF.z - 0.010), 0.0);
    // Wide enough for both halves of the door when they are open.
    let [high, wide] = [PORT[0] + 0.016, 2.0 * PORT[1] + 0.012];
    let plate = Shape::span(v(gap, PORT_AT - high, -wide), v(outside, PORT_AT + high, wide), 0.002);
    let lids = [-1.0, 1.0].map(|side| {
        let at = PORT_AT + side * (high - 0.004);
        Shape::span(v(inside - 0.002, at - 0.004, -wide), v(gap + 0.002, at + 0.004, wide), 0.0)
    });
    let rim = passage(-0.007).at(Vec3::Y * PORT_AT).and(Shape::span(
        v(0.51, -1.0, -1.0),
        v(outside + 0.003, 1.0, 1.0),
        0.0,
    ));
    vec![
        sheet.minus(hole.clone()).painted(Paint::Slate),
        Shape::union(lids).painted(Paint::Slate),
        plate.minus(passage(-0.007).at(Vec3::Y * PORT_AT)).painted(Paint::Floor),
        rim.minus(hole).painted(Paint::Ivory),
    ]
}

/// The half of the sliding door towards the window, when it is shut.
pub fn door() -> Vec<Solid> {
    let [inside, gap, _] = END_WALL;
    let [low, high] = [-1.0, 1.0].map(|side| PORT_AT + side * (PORT[0] + 0.006));
    vec![
        Shape::span(v(inside + 0.001, low, 0.0), v(gap - 0.001, high, PORT[1] + 0.004), 0.0).painted(Paint::Slate),
    ]
}

/// Receiving area outside the exit: same table height, starting at the origin.
pub fn dock() -> Vec<Solid> {
    let back = -ASIDE - 0.20;
    let deck = Shape::span(v(0.003, TABLE - 0.016, back), v(DOCK - 0.003, TABLE, 0.20), 0.006);
    // The platform slides in these.
    let slots = [0.2, 0.8].map(|x| {
        Shape::span(v(x * DOCK - 0.004, TABLE - 0.004, back + 0.03), v(x * DOCK + 0.004, 1.0, 0.17), 0.0)
    });
    let road = Shape::span(v(DOCK, TABLE - 0.016, back), v(ROAD, TABLE, 0.18 - ASIDE), 0.006);
    let deck = Shape::union([deck.minus(Shape::union(slots)), road]);
    let feet = [0.0, -ASIDE].into_iter().flat_map(|z| [0.15 * DOCK, 0.85 * DOCK].map(|x| v(x, TABLE - 0.025, z)));
    let feet = feet.chain([1.2, 1.75, 2.3].map(|x| v(x, TABLE - 0.025, -ASIDE)));
    let legs = Shape::union(feet.map(|foot| Shape::rod(Vec3::Y, 0.03, 0.02, 0.002).at(foot)));
    let apron = Shape::span(v(0.0, -HALF.y, back - 0.04), v(DOCK, -HALF.y + WALL, 0.24), 0.004);
    let below = Shape::span(v(DOCK, -HALF.y, back - 0.04), v(ROAD, -HALF.y + WALL, 0.20 - ASIDE), 0.004);
    let apron = Shape::union([apron, below]);
    layered(vec![apron.painted(Paint::Floor), legs.painted(Paint::Slate), deck.painted(Paint::Ivory)])
}

/// Where the plate begins that brings water to the back of the factory, and how thick it is: three centimetres of channels
/// between two walls.
pub const BACKPLATE: [f32; 2] = [-1.004, 0.008];
/// Where fans turn outside, and their radius: two that cool the factory, and twenty that draw air through filters.
pub const FANS: [Vec3; 22] = {
    let mut fans = [v(-1.605, -0.082, 0.150); 22];
    fans[1].x = -1.395;
    let mut n = 0;
    while n < 20 {
        fans[2 + n] = v(-1.95 - 0.21 * (n / 4) as f32, -0.100 + 0.212 * (n % 4) as f32, 0.150);
        n += 1;
    }
    fans
};
/// See [`FANS`].
pub const FAN: f32 = 0.097;

/// A box on legs from `low` to `high`, with fans in its front, and rows of finned pipes or filters behind them.
fn blower([low, high]: [Vec3; 2], fans: &[Vec3], inside: Paint) -> Vec<Solid> {
    const THICK: f32 = 0.008;
    let floor = -HALF.y;
    let slab = |min: Vec3, max: Vec3| Shape::span(min, max, 0.002);
    let hole = |fan: &Vec3| Shape::rod(Vec3::Z, FAN + 0.003, 0.1, 0.0).at(*fan);
    let ring = |fan: &Vec3| Shape::rod(Vec3::Z, FAN + 0.009, 0.014, 0.003).at(*fan + Vec3::Z * 0.008);
    let front = Shape::union([slab(low.with_z(high.z - THICK), high)].into_iter().chain(fans.iter().map(ring)));
    let front = front.minus(Shape::union(fans.iter().map(hole)));
    let back = high.z - THICK;
    let case = [
        slab(low.with_y(high.y - THICK), high.with_z(back)),
        slab(low, v(high.x, low.y + THICK, back)),
        slab(low, v(low.x + THICK, high.y, back)),
        slab(low.with_x(high.x - THICK), high.with_z(back)),
    ];
    let bounds = Aabb { min: low + THICK, max: v(high.x - THICK, high.y - THICK, low.z + 0.05) };
    let fins = Shape::new(bounds, move |p| {
        let depth = (p.z - low.z - 0.030).abs() - 0.016 - 0.003 * (p.x * 520.0).sin();
        let off = (p - bounds.center()).abs() - bounds.size() * 0.5;
        depth.max(off.x).max(off.y)
    });
    let corners = [low.x + 0.02, high.x - 0.02];
    let corners = corners.into_iter().flat_map(|x| [low.z + 0.02, high.z - 0.02].map(|z| v(x, 0.0, z)));
    let legs = corners.map(|at| slab(at + v(-0.012, floor, -0.012), at + v(0.012, low.y + 0.002, 0.012)));
    let base = slab(v(low.x - 0.03, floor, low.z - 0.03), v(high.x + 0.03, floor + 0.008, high.z + 0.05));
    vec![
        base.painted(Paint::Floor),
        Shape::union(legs).painted(Paint::Slate),
        Shape::union(case).painted(Paint::Slate),
        fins.painted(inside),
        front.painted(Paint::Ivory),
    ]
}

/// What stands behind the factory. Hot water comes from the plate at its back, and goes first to filters, which catch carbon
/// dioxide from the air, and let go of it when they are warm. Then it goes to a cooler, and back to the plate. In two tanks, the
/// carbon dioxide turns into acetylene, which goes back to the factory along the floor.
pub fn outside() -> Vec<Solid> {
    let floor = -HALF.y + 0.030;
    let [near, thick] = BACKPLATE;
    let plate = Shape::span(v(near - thick, -HALF.y, -HALF.z), v(near, HALF.y, HALF.z), 0.001);
    let cooler = [v(-1.715, -0.198, -0.10), v(-1.285, 0.034, 0.16)];
    let filters = [v(-2.900, -0.216, -0.44), v(-1.835, 0.652, 0.16)];
    let pipe = |corners: &[Vec3], paint: Paint| {
        let pieces = corners.windows(2).map(|ends| Shape::limb(ends[0], ends[1], 0.0105, 0.0105));
        Shape::union(pieces).painted(paint)
    };
    // So far from the side of a box, pipes go up and down.
    const BESIDE: f32 = 0.045;
    let behind = near - thick;
    let (right, left, inlet) = (cooler[1].x, cooler[0].x, filters[1].x);
    let hot = [
        v(behind, floor, 0.235),
        v(inlet + BESIDE, floor, 0.235),
        v(inlet + BESIDE, 0.10, 0.235),
        v(inlet + BESIDE, 0.10, 0.08),
        v(inlet, 0.10, 0.08),
    ];
    let warm = [v(inlet, -0.02, 0.03), v(left, -0.02, 0.03)];
    let cold = [
        v(right, -0.15, 0.03),
        v(right + BESIDE, -0.15, 0.03),
        v(right + BESIDE, floor, 0.03),
        v(behind, floor, 0.03),
    ];
    let tanks = [-3.05, -3.23].map(|x| v(x, 0.0, 0.03));
    let tank = |at: Vec3| {
        let body = Shape::limb(at + Vec3::Y * -0.13, at + Vec3::Y * 0.16, 0.066, 0.066);
        let foot = Shape::rod(Vec3::Y, 0.048, 0.04, 0.002).at(at - Vec3::Y * 0.21);
        Shape::union([body, foot])
    };
    let caught = [v(filters[0].x, 0.12, 0.03), tanks[0].with_y(0.12)];
    let between = [tanks[0].with_y(-0.08), tanks[1].with_y(-0.08)];
    let acetylene =
        [tanks[1].with_y(0.05), v(tanks[1].x, 0.05, 0.275), v(tanks[1].x, floor, 0.275), v(behind, floor, 0.275)];
    let pad = Shape::span(v(-3.33, -HALF.y, -0.10), v(-2.96, -HALF.y + 0.008, 0.16), 0.002);
    let mut solids = blower(cooler, &FANS[..2], Paint::Wall);
    solids.extend(blower(filters, &FANS[2..], Paint::Skin));
    solids.extend([
        plate.painted(Paint::Slate),
        pad.painted(Paint::Floor),
        Shape::union(tanks.map(tank)).painted(Paint::Ivory),
        pipe(&hot, Paint::Coral),
        pipe(&warm, Paint::Mustard),
        pipe(&cold, Paint::Nitrogen),
        pipe(&caught, Paint::Slate),
        pipe(&between, Paint::Slate),
        pipe(&acetylene, Paint::Slate),
    ]);
    solids
}

/// One of its fans, which faces the viewer.
pub fn fan() -> Vec<Solid> {
    let hub = Shape::rod(Vec3::Z, 0.024, 0.011, 0.004);
    let blade =
        Shape::block(v(0.036, 0.019, 0.0018), 0.001).turned(Mat3::from_rotation_x(0.45)).at(Vec3::X * 0.057);
    vec![blade.around(Vec3::Z, 5).painted(Paint::Slate), hub.painted(Paint::Mustard)]
}

/// One hoop of the clean-room sleeve that surrounds the product on its way out, the cloth from one hoop to the next, a
/// unit long, and the lid at its end. Like the chamber, they are cut open at the front to show what is inside.
pub fn sleeve() -> [Vec<Solid>; 3] {
    let [h, d, _] = PORT;
    let hoop = passage(0.0).minus(passage(0.007)).and(Shape::block(v(0.0045, h, d), 0.0));
    let back = |half: f32| Shape::span(v(-half, -h, -d), v(half, h, 0.03), 0.0);
    let cloth = passage(0.002).minus(passage(0.005)).and(back(0.5));
    let lid = passage(0.002).and(back(0.0015));
    [hoop, cloth, lid].map(|shape| vec![shape.painted(Paint::Hydrogen)])
}

/// A generic block: the unit cube with softly rounded edges.
///
/// Written down instead of contoured. Thousands are in view at once, near and far, so it has as few triangles as
/// it can, the same ones at every distance, and faces that are lit evenly from rim to rim.
pub fn block() -> Mesh {
    const ROUNDING: f32 = 0.035;
    // Corners are numbered by bits: which end of x, y and z they are at. Each of the three faces that meet at
    // one has a vertex of its own there.
    let vertex = |corner: usize, face: usize| (3 * corner + face) as u32;
    let mut mesh = Mesh::default();
    for (corner, face) in (0..8).flat_map(|corner| [0, 1, 2].map(|face| (corner, face))) {
        let end = |axis: usize| if corner >> axis & 1 == 1 { 1.0 } else { -1.0 };
        let position = [0, 1, 2].map(|axis| end(axis) * if axis == face { 0.5 } else { 0.5 - ROUNDING });
        mesh.vertices.push(Vertex::new(position.into(), Vec3::AXES[face] * end(face), Paint::Block));
    }
    for corner in 0..8 {
        mesh.facet(&[0, 1, 2].map(|face| vertex(corner, face)));
    }
    for [axis, a, b] in [[0, 1, 2], [1, 2, 0], [2, 0, 1]] {
        let [far, u, v] = [1 << axis, 1 << a, 1 << b];
        // The four edges that run along `axis`, and the two faces across it.
        for near in [0, u, v, u | v] {
            mesh.facet(&[vertex(near, a), vertex(near | far, a), vertex(near | far, b), vertex(near, b)]);
        }
        for side in [0, far] {
            mesh.facet(&[side, side | u, side | u | v, side | v].map(|corner| vertex(corner, axis)));
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Detail, Mesh, Product};

    #[test]
    fn the_recess_only_removes_the_tray_volume() {
        let volume = |b: Aabb| b.size().element_product();
        let slot = tray_slot();
        let floor = shell(true).into_iter().find(|s| s.paint == Paint::Floor).unwrap().shape.bounds();
        let room = tray_room(true);
        let mut kept = 0.0;
        for slab in room.iter().filter(|s| s.paint == Paint::Floor) {
            let b = slab.shape.bounds();
            assert!(slab.shape.is_cuboid() && b.intersect(slot.grow(-1e-6)).is_empty());
            kept += volume(b);
        }
        assert!((kept + volume(floor.intersect(slot)) - volume(floor)).abs() < 1e-7);
        // A box costs at most twelve triangles.
        assert!(Mesh::of(&room, Detail::light(0.006)).indices.len() <= 36 * room.len());
    }

    #[test]
    fn rooms_are_as_large_from_afar_but_plainer() {
        let near = |solids: Vec<Solid>| Mesh::of(&solids, Detail::light(0.006));
        for (near, afar, most) in [(near(bare()), bare_afar(), 48), (near(table()), table_afar(), 28)] {
            let ([a, b], triangles) = ([near.bounds(), afar.bounds()], afar.indices.len() / 3);
            // The foot of a pillar stands two thousandths wider and deeper.
            let apart = (a.min - b.min).abs().max((a.max - b.max).abs()).max_element();
            assert!(apart < 0.003, "{a:?} {b:?}");
            assert!(triangles <= most && 2 * triangles <= near.indices.len() / 3 + 8, "{triangles}");
        }
    }

    #[test]
    fn a_block_is_a_closed_unit_cube_with_flat_faces() {
        let block = block();
        assert_eq!((block.vertices.len(), block.indices.len() / 3), (24, 44));
        let at = |v: u32| Vec3::from(block.vertices[v as usize].position);
        let mut edges = std::collections::HashSet::new();
        let mut volume = 0.0;
        for &[a, b, c] in block.indices.as_chunks::<3>().0 {
            assert!(edges.insert((a, b)) && edges.insert((b, c)) && edges.insert((c, a)), "an edge used twice");
            volume += at(a).dot(at(b).cross(at(c))) / 6.0;
        }
        assert!(edges.iter().all(|&(a, b)| edges.contains(&(b, a))), "a hole, or a facet facing inwards");
        assert!((0.98..1.0).contains(&volume), "{volume}");
        assert_eq!(block.bounds().size(), Vec3::ONE);
    }

    #[test]
    fn every_product_gets_through_the_way_out() {
        let way_out = passage(0.0);
        for product in Product::catalogue().into_iter().map(|make| make()) {
            let scale = product.scale();
            let foot = product.bounds.center().with_y(product.bounds.min.y);
            let detail = Detail::light(product.length() / 100.0);
            let points = Mesh::of(&product.solids, detail).vertices.into_iter().map(|v| Vec3::from(v.position));
            let nearest = points
                .map(|p| (p - foot) * scale - Vec3::Y * PORT[0])
                // What stands on the table does touch the floor.
                .filter(|p| p.y > 0.01 - PORT[0])
                .map(|p| -way_out.distance(p.with_x(0.0)))
                .fold(f32::INFINITY, f32::min);
            assert!(nearest > 0.004, "{} comes within {nearest} of the wall", product.id);
        }
    }

    #[test]
    fn every_machine_part_meshes() {
        for (name, solids) in [
            ("shell", shell(true)),
            ("frame", frame()),
            ("table", table()),
            ("ledge", ledge()),
            ("foot", foot()),
            ("turret", turret()),
            ("upper arm", upper_arm()),
            ("forearm", forearm()),
            ("hand", hand()),
            ("end wall", end_wall()),
            ("door", door()),
            ("dock", dock()),
            ("sleeve", sleeve()[0].clone()),
            ("lid", sleeve()[2].clone()),
        ] {
            let mesh = Mesh::of(&solids, Detail::light(0.004));
            assert!(mesh.indices.len() >= 36, "{name}: {}", mesh.indices.len());
        }
    }
}

#[cfg(test)]
mod hand_tests {
    use super::*;

    #[test]
    fn stem_fits_the_wrist_and_gripper_clearance_volumes() {
        // The scene checks a sphere around the wrist and a box up to the palm.
        let rise = HAND - 0.009;
        let radius = grip::STEM as f32;
        assert!(radius.hypot(rise) < 0.0145);
        assert!(radius < GRIPPER.x.min(GRIPPER.z));
    }
}
