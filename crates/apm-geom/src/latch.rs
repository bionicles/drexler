//! The latch between two blocks: rails with bolts, as simulated by the example `bolt` in `apm-md`. In nanometres.
//!
//! Rails run along *z* through the underside of the upper block. From each of them hang bolts whose heads reach through a slot
//! into the block below. The slot has wide holes, half a pitch away from the heads. Once all rails are pushed that far,
//! every head stands in a hole, and the blocks come apart. The joint is the plane *y* = 0.

use glam::Vec3;

use crate::{mesh::Mesh, palette::Paint, shape::Aabb};

/// From one rail to the next, and from one bolt to the next.
pub const PITCH: [f32; 2] = [4.8, 3.7];
/// How far a rail moves to let go.
pub const TRAVEL: f32 = 0.5 * PITCH[1];
/// How deep the latch reaches into each block.
pub const DEEP: f32 = LIP + THICK + 2.0 * GAP;
/// Rails and bolts in one mesh.
pub const UNITS: usize = 8;

/// Half the width of a bolt's neck and of its head, and the thickness of the head.
const NECK: f32 = 0.75;
const HEAD: f32 = 1.55;
const THICK: f32 = 1.30;
/// Thickness of the lips that hold the head. The longer the neck between two heads, the more energy it takes to break it.
const LIP: f32 = 4.00;
/// Between surfaces that slide on each other.
const GAP: f32 = 0.04;
/// Length of a bolt. Its hole is as long as the rest of the pitch.
const LONG: f32 = 1.80;

/// How large a mesh is, along *x* and *z*.
pub fn size() -> [f32; 2] {
    PITCH.map(|pitch| pitch * UNITS as f32)
}

/// A box, from two of its corners.
type Bar = [Vec3; 2];

/// Middles of the rails. A mesh begins at the origin and extends along +*x* and −*z*.
fn rails() -> impl Iterator<Item = f32> {
    (0..UNITS).map(|n| (n as f32 + 0.5) * PITCH[0])
}

/// Front ends of the bolts, of a rail that has not been pushed.
fn bolts() -> impl Iterator<Item = f32> {
    (0..UNITS).map(|n| -(n as f32) * PITCH[1])
}

/// A box around the line above `x`, `half` as wide.
fn around(x: f32, half: f32, y: [f32; 2], z: [f32; 2]) -> Bar {
    [Vec3::new(x - half, y[0], z[0]), Vec3::new(x + half, y[1], z[1])]
}

/// Two boxes, one on each side of the line above `x`, `from` and `to` so far away from it.
fn beside(x: f32, [from, to]: [f32; 2], y: [f32; 2], z: [f32; 2]) -> [Bar; 2] {
    [[x - to, x - from], [x + from, x + to]]
        .map(|side| [Vec3::new(side[0], y[0], z[0]), Vec3::new(side[1], y[1], z[1])])
}

/// The walls between the rails, and the lips that reach out from them.
const WALLS: [f32; 2] = [HEAD + GAP, 0.5 * PITCH[0]];
const LIPS: [f32; 2] = [NECK + GAP, HEAD + GAP];

/// Top of the lower block: slots with holes.
fn slots() -> Vec<Bar> {
    let walls = rails().flat_map(|x| beside(x, WALLS, [-DEEP, 0.0], [-size()[1], 0.0]));
    let lips = rails().flat_map(|x| bolts().flat_map(move |z| beside(x, LIPS, [-LIP, 0.0], [z - LONG, z])));
    walls.chain(lips).collect()
}

/// Underside of the upper block: slots without holes, so that it never loses its rails.
fn guides() -> Vec<Bar> {
    let all = [-size()[1], 0.0];
    let around = |x| [beside(x, WALLS, [0.0, DEEP], all), beside(x, LIPS, [0.0, LIP], all)];
    rails().flat_map(around).flatten().collect()
}

/// The rails, with their bolts.
fn bolted_rails() -> Vec<Bar> {
    let [low, high] = [LIP + GAP, LIP + GAP + THICK];
    let rail = rails().map(|x| around(x, HEAD, [low, high], [-size()[1], 0.0]));
    let bolt = |x, z| [around(x, NECK, [-low, low], [z - LONG, z]), around(x, HEAD, [-high, -low], [z - LONG, z])];
    rail.chain(rails().flat_map(|x| bolts().flat_map(move |z| bolt(x, z)))).collect()
}

/// The key: one finger for every rail. Its tips touch the ends of the rails at *z* = 0. Higher `up`, where there is more
/// room, a bar holds them together.
fn key(up: f32) -> Vec<Bar> {
    const FINGER: f32 = 0.7;
    // In front of the block.
    let out = [TRAVEL + 0.5, TRAVEL + 2.0];
    let [low, high] = [LIP + 2.0 * GAP, LIP + THICK];
    let finger = |x| [around(x, FINGER, [low, high], [0.0, out[1]]), around(x, FINGER, [high, up], out)];
    let bar = [Vec3::new(0.0, up, out[0]), Vec3::new(size()[0], up + 6.0, out[1])];
    rails().flat_map(finger).chain([bar]).collect()
}

/// The parts of a latch, each in one mesh: slots, guides, rails, and a key whose bar is `up` so high.
pub fn parts(up: f32) -> [Mesh; 4] {
    let mesh = |bars: Vec<Bar>, paint| {
        let boxes: Vec<Aabb> = bars.into_iter().map(|[min, max]| Aabb { min, max }).collect();
        let mut mesh = Mesh::default();
        boxes.iter().for_each(|&part| mesh.append(&Mesh::cuboid(part, paint, &boxes)));
        mesh
    };
    [
        mesh(slots(), Paint::Frame),
        mesh(guides(), Paint::Frame),
        mesh(bolted_rails(), Paint::Mustard),
        mesh(key(up), Paint::Slate),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether any box of one list runs into one of the other, moved by `shift`.
    fn clash(a: &[Bar], b: &[Bar], shift: Vec3) -> bool {
        const HAIR: f32 = 1e-3;
        let meet = |a: &Bar, b: &Bar| (a[1].min(b[1] + shift) - a[0].max(b[0] + shift)).min_element() > HAIR;
        a.iter().any(|a| b.iter().any(|b| meet(a, b)))
    }

    #[test]
    fn rails_slide_without_touching_the_blocks() {
        for step in 0..=10 {
            let pushed = Vec3::NEG_Z * TRAVEL * step as f32 / 10.0;
            assert!(!clash(&slots(), &bolted_rails(), pushed), "at {pushed}");
            assert!(!clash(&guides(), &bolted_rails(), pushed), "at {pushed}");
        }
        assert!(!clash(&slots(), &guides(), Vec3::ZERO));
    }

    /// This is how a block could get its rails: they are made as bars of their own, and slid in from the front. That even
    /// works when the block already lies on the next one, because heads run freely below the lips.
    #[test]
    fn rails_can_be_slid_in_from_the_front() {
        let (steps, long) = (200, size()[1]);
        let out = |step: i32| Vec3::Z * long * step as f32 / steps as f32;
        for block in [guides(), slots()] {
            assert!((0..=steps).all(|step| !clash(&block, &bolted_rails(), out(step))));
        }
        let gone = bolted_rails().iter().all(|bar| bar[0].z + out(steps).z >= 0.0);
        assert!(gone, "that far out, nothing of them is left in the block");
    }

    #[test]
    fn it_only_opens_once_the_rails_are_pushed() {
        let lifted = |pushed: f32| {
            let path = (1..=20).map(|step| Vec3::new(0.0, 0.2 * step as f32, -pushed));
            path.into_iter().any(|shift| clash(&slots(), &bolted_rails(), shift))
        };
        assert!(lifted(0.0), "every head is caught under a lip");
        assert!(lifted(0.5 * TRAVEL), "half way is not enough");
        assert!(!lifted(TRAVEL), "every head goes through its hole");
        // The upper block never loses its rails.
        assert!(clash(&guides(), &bolted_rails(), Vec3::new(0.0, -1.0, -TRAVEL)));
    }

    #[test]
    fn the_key_reaches_the_rails_and_nothing_else() {
        let pushed = Vec3::NEG_Z * TRAVEL;
        assert!(!clash(&guides(), &key(12.0), pushed) && !clash(&slots(), &key(12.0), pushed));
        assert!(clash(&bolted_rails(), &key(12.0), 0.1 * pushed), "it pushes them");
    }

    /// Few enough triangles to cover a whole face with.
    #[test]
    fn meshes_are_light() {
        let triangles = parts(12.0).map(|mesh| mesh.indices.len() / 3);
        assert!(triangles.iter().all(|&count| count < 2500), "{triangles:?}");
    }
}
