//! The machinery of one chamber, in *chamber units*: the chamber is 1 long whatever its real size.
//!
//! Axes: x is the flow direction (feeder wall at −½, exit at +½), y is up, z points to the window.

use glam::Vec3;

use crate::{
    mesh::{Mesh, Vertex},
    palette::Paint,
    shape::{Shape, Solid, layered},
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
pub const LINKS: [f32; 2] = [0.239, 0.182];
/// Radii of the upper arm at the shoulder and at the elbow, and of the forearm at the elbow and at the wrist.
pub const GIRTH: [[f32; 2]; 2] = [[0.0185, 0.0150], [0.0145, 0.0095]];
/// Distance from the centre line of the rails that carry the arms: on the floor, and under the ceiling.
pub const RAILS: [f32; 2] = [0.235, 0.066];
/// Length of the receiving dock: just enough for one product.
pub const DOCK: f32 = 0.62;
/// Wrist axis to gripper face. Short, so that a tall part can be taken from a hatch right under the ceiling.
pub const HAND: f32 = 0.020;

/// Half-size of the gripper, seen from above.
pub const GRIPPER: Vec3 = Vec3::new(0.030, 0.0, 0.014);

const HALF: Vec3 = Vec3::new(0.5, 0.5 * HEIGHT, 0.5 * DEPTH);

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Floor, ceiling and back wall. The left, right and front are open; next to its neighbours, one
/// chamber's back wall is the other's front. `striped` decorates the back wall.
pub fn shell(striped: bool) -> Vec<Solid> {
    let slab = |min: Vec3, max: Vec3| Shape::span(min, max, 0.0);
    let floor = slab(v(-0.5, -HALF.y, -HALF.z), v(0.5, -HALF.y + WALL, HALF.z));
    let ceiling = slab(v(-0.5, HALF.y - WALL, -HALF.z), v(0.5, HALF.y, HALF.z));
    let back = slab(v(-0.5, -HALF.y, -HALF.z), v(0.5, HALF.y, -HALF.z + WALL));
    // Painted stripes give the back wall some scale.
    let stripes = Shape::union((0..7).map(|i| {
        let x = -0.42 + 0.14 * i as f32;
        slab(v(x - 0.005, -HALF.y, -HALF.z), v(x + 0.005, HALF.y, -HALF.z + 0.1))
    }));
    let light = |x: f32| {
        Shape::span(v(x - 0.13, HALF.y - WALL - 0.003, -0.055), v(x + 0.13, HALF.y - WALL + 0.004, 0.055), 0.003)
    };
    let base = Shape::span(v(-0.5, -HALF.y, HALF.z - 0.02), v(0.5, -HALF.y + 0.024, HALF.z), 0.0);
    let back = back.painted(Paint::Wall);
    layered(vec![
        if striped { back.decal(stripes, Paint::Frame) } else { back },
        floor.painted(Paint::Floor),
        ceiling.painted(Paint::Slate),
        rails().painted(Paint::Slate),
        base.painted(Paint::Ivory),
        Shape::union([light(-0.2), light(0.2)]).painted(Paint::Glow),
    ])
}

/// The rails that the feet of the arms slide along. On the floor they start beyond the parts from the lowest
/// hatches.
fn rails() -> Shape {
    let beam = |from: f32, y: f32, z: f32| {
        Shape::span(v(from, y - 0.007, z - 0.012), v(0.475, y + 0.007, z + 0.012), 0.0)
    };
    let [floor, ceiling] = RAILS;
    let rails = Shape::union([beam(-0.26, WALL - HALF.y, floor), beam(-0.475, HALF.y - WALL, ceiling)]);
    rails.mirrored(Vec3::Z)
}

/// Portal frames at both ends, joined along the front.
pub fn frame() -> Vec<Solid> {
    let t = 0.020;
    let portal = |x: f32| {
        let post = Shape::span(v(x - 0.5 * t, -HALF.y, HALF.z - t), v(x + 0.5 * t, HALF.y, HALF.z), 0.0);
        let rear = Shape::span(v(x - 0.5 * t, -HALF.y, -HALF.z), v(x + 0.5 * t, HALF.y, -HALF.z + t), 0.0);
        let sill = Shape::span(v(x - 0.5 * t, -HALF.y, -HALF.z), v(x + 0.5 * t, -HALF.y + t, HALF.z), 0.0);
        let lintel = Shape::span(v(x - 0.5 * t, HALF.y - t, -HALF.z), v(x + 0.5 * t, HALF.y, HALF.z), 0.0);
        Shape::union([post, rear, sill, lintel])
    };
    let rail = Shape::span(v(-0.5, HALF.y - t, HALF.z - t), v(0.5, HALF.y, HALF.z), 0.0);
    vec![Shape::union([portal(-0.5 + 0.5 * t), portal(0.5 - 0.5 * t), rail]).painted(Paint::Ivory)]
}

/// Stand-in for a feeder wall whose chambers are too small to draw one by one.
pub fn mosaic() -> Vec<Solid> {
    let wall = Shape::span(v(-0.56, -HALF.y, -HALF.z), v(-0.5, HALF.y, HALF.z), 0.0);
    let pocket = |j: i32, k: i32| {
        Shape::block(v(0.05, HEIGHT / 6.0 - 0.009, DEPTH / 6.0 - 0.009), 0.0).at(v(
            -0.5,
            j as f32 * HEIGHT / 3.0,
            k as f32 * DEPTH / 3.0,
        ))
    };
    let pockets = Shape::union((-1..=1).flat_map(|j| (-1..=1).map(move |k| pocket(j, k))));
    vec![wall.minus(pockets).painted(Paint::Ivory)]
}

/// The table where the product grows, on its lift, with rails to the exit.
pub fn table() -> Vec<Solid> {
    let top = Shape::span(v(-0.17, TABLE - 0.016, -0.17), v(0.5, TABLE, 0.17), 0.004);
    let slots = Shape::union(
        [-0.10, 0.10]
            .map(|z| Shape::span(v(-0.15, TABLE - 0.006, z - 0.006), v(0.6, TABLE + 0.01, z + 0.006), 0.0)),
    );
    let lift =
        Shape::union([-0.02, 0.33].map(|x| Shape::rod(Vec3::Y, 0.034, 0.012, 0.002).at(v(x, TABLE - 0.022, 0.0))));
    let collar = Shape::union(
        [-0.02, 0.33].map(|x| Shape::rod(Vec3::Y, 0.050, 0.005, 0.002).at(v(x, -HALF.y + WALL + 0.004, 0.0))),
    );
    layered(vec![
        top.minus(slots).painted(Paint::Ivory),
        lift.painted(Paint::Slate),
        collar.painted(Paint::Mustard),
    ])
}

/// The ledge under a hatch, where a finished part waits. Shorter and narrower than the part, so that arms can
/// get at the hatches around it. Origin: middle of the chamber's right face, at table height, in the feeder's
/// own units.
pub fn ledge() -> Vec<Solid> {
    let tongue = |z: f32| Shape::span(v(-0.02, -0.010, z - 0.015), v(0.36, 0.0, z + 0.015), 0.003);
    let tip = |z: f32| Shape::span(v(0.36, -0.010, z - 0.015), v(0.38, 0.0, z + 0.015), 0.003);
    vec![
        Shape::union([tongue(-0.05), tongue(0.05)]).painted(Paint::Slate),
        Shape::union([tip(-0.05), tip(0.05)]).painted(Paint::Mustard),
    ]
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
    let stem = Shape::rod(Vec3::Y, 0.0065, 0.006, 0.001).at(v(0.0, -0.008, 0.0));
    let palm = Shape::span(v(-0.030, -HAND + 0.003, -0.012), v(0.030, -HAND + 0.009, 0.012), 0.002);
    let pads = Shape::union(
        [-0.021, 0.021]
            .map(|x| Shape::span(v(x - 0.009, -HAND, -0.014), v(x + 0.009, -HAND + 0.005, 0.014), 0.0015)),
    );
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

/// Sliding exit door: fills the right-hand opening.
pub fn door() -> Vec<Solid> {
    let panel = Shape::block(v(0.006, HALF.y - 0.018, HALF.z - 0.018), 0.003);
    let grooves = Shape::union((-2..=2).map(|i| {
        Shape::span(v(-0.01, i as f32 * 0.085 - 0.002, -HALF.z), v(-0.004, i as f32 * 0.085 + 0.002, HALF.z), 0.0)
    }));
    let grooves = grooves.mirrored(Vec3::X);
    vec![panel.minus(grooves).painted(Paint::Slate)]
}

/// Receiving area outside the exit: same table height, starting at the origin.
pub fn dock() -> Vec<Solid> {
    let deck = Shape::span(v(0.003, TABLE - 0.016, -0.20), v(DOCK - 0.003, TABLE, 0.20), 0.006);
    let legs = Shape::union(
        [0.15 * DOCK, 0.85 * DOCK].map(|x| Shape::rod(Vec3::Y, 0.03, 0.02, 0.002).at(v(x, TABLE - 0.025, 0.0))),
    );
    let apron = Shape::span(v(0.0, -HALF.y, -0.24), v(DOCK, -HALF.y + WALL, 0.24), 0.004);
    layered(vec![apron.painted(Paint::Floor), legs.painted(Paint::Slate), deck.painted(Paint::Ivory)])
}

/// One hoop of the clean-room sleeve that surrounds the product on its way out.
pub fn hoop() -> Vec<Solid> {
    let (h, d) = (0.125, 0.165);
    let outer = Shape::block(v(0.0045, h, d), 0.0);
    let round = |half_y: f32, half_z: f32, r: f32| {
        let bounds = outer.bounds().grow(0.01);
        Shape::new(bounds, move |p| {
            let q = glam::Vec2::new(p.y.abs() - half_y + r, p.z.abs() - half_z + r);
            q.max(glam::Vec2::ZERO).length() + q.max_element().min(0.0) - r
        })
    };
    let ring = round(h, d, 0.05).minus(round(h - 0.007, d - 0.007, 0.043));
    vec![ring.and(outer).painted(Paint::Hydrogen)]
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
    use crate::{Detail, Mesh};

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
            ("door", door()),
            ("dock", dock()),
            ("hoop", hoop()),
        ] {
            let mesh = Mesh::of(&solids, Detail::light(0.004));
            assert!(mesh.indices.len() > 60, "{name}: {}", mesh.indices.len());
        }
    }
}
