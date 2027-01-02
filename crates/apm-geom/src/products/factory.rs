//! The factory itself, small enough for a desk: the same machinery as the big one, in the middle of
//! making a toy car. Laid out in chamber units like [`crate::machines`], then scaled.

use glam::{Mat3, Vec3};

use super::{FAR, Product, car, placed, slab, v};
use crate::{
    Paint,
    machines::{self, DEPTH, HAND, HEIGHT, LINKS, SHOULDER, STAND, TABLE, WALL},
    shape::{Aabb, Shape, Solid},
};

/// Length of the main chamber, m.
const CHAMBER: f32 = 0.46;
/// Half-size of the main chamber.
const HALF: Vec3 = v(0.5, 0.5 * HEIGHT, 0.5 * DEPTH);
/// Each stage is a third of the size of the next.
const RATIO: f32 = apm_core::factory::RATIO as f32;
/// Middle and left end of the feeder chambers, and left end of the smaller stages and mills behind them.
const FEEDER: f32 = -0.5 - 0.5 / RATIO;
const FEEDER_END: f32 = -0.5 - 1.0 / RATIO;
const MILLS: f32 = -1.0;
/// Thickness of the case, and of the plinth that houses the batteries.
const CASE: f32 = 0.022;
const PLINTH: f32 = 0.045;
/// Height of the rubber feet.
const FEET: f32 = 0.008;
/// Toy car: size relative to the real one, and how far it has moved towards the exit.
const TOY: f32 = 0.115;
const TOY_AT: f32 = STAND + 0.115;
/// The part that the front arm is taking from a feeder: middle of its top face.
const DELIVERY: Vec3 = v(-0.430, -0.046, DEPTH / RATIO);
/// Where the hose of the rear arm meets the back wall.
const SOCKET: Vec3 = v(0.11, 0.070, WALL - HALF.z);

/// The factory.
pub fn factory() -> Product {
    let base = Vec3::Y * (HALF.y + PLINTH + FEET);
    let solids = placed(solids(), |shape| shape.at(base).scaled(CHAMBER));
    // Cut between feeders, through the feet of the arms, and beside the car.
    let [x, y, z] = [[-0.47, -0.0225], [base.y - HEIGHT / 6.0, base.y + 0.110], [-0.086, 0.086]]
        .map(|axis| axis.map(|cut| cut * CHAMBER));
    Product::new("factory", "Factory", solids, [&x, &y, &z])
}

fn solids() -> Vec<Solid> {
    // The front arm fetches a panel, the rear one steadies the car, and the ceiling pair is folded.
    let front = Arm::new(v(-0.10, -HALF.y + WALL, 0.235), 1.0, DELIVERY + Vec3::Y * HAND, 1.0);
    let rear = Arm::new(v(0.05, -HALF.y + WALL, -0.235), 1.0, v(0.320, -0.046, -0.050), 1.0);
    let folded = |z: f32| Arm::new(v(-0.02, HALF.y - WALL, z), -1.0, v(0.040, 0.142, z), -1.0);

    let mut solids = vec![case(), feeder_block()];
    solids.extend([mills(), logic(), batteries(), lift_motors(), feet()]);
    solids.extend(machines::shell(true));
    solids.extend(machines::frame());
    solids.extend(machines::table());
    solids.extend(feeder_contents());
    solids.extend(delivery());
    solids.extend(placed(car::toy(), |shape| shape.scaled(TOY).at(v(TOY_AT, TABLE, 0.0))));
    solids.push(hose(rear.elbow));
    for arm in [front, rear, folded(0.128), folded(-0.128)] {
        solids.extend(arm.solids());
    }
    solids.into_iter().map(realised).collect()
}

/// Swaps the paints of bulky machine parts for the materials they would be made of, and gives thin
/// ones a structural core. What the eye sees hardly changes.
fn realised(solid: Solid) -> Solid {
    let made_of = |material: Paint| Solid { paint: material, ..solid.clone() };
    match solid.paint {
        Paint::Wall => made_of(Paint::Cushion),
        Paint::Floor => made_of(Paint::Frame),
        Paint::Glow => made_of(Paint::Lamp),
        Paint::Ivory | Paint::Slate => {
            let core = solid.shape.clone().inflated(-0.006);
            solid.decal(core, Paint::Frame)
        }
        _ => solid,
    }
}

/// Power for the rear arm: from its elbow, sagging, to the back wall.
fn hose(elbow: Vec3) -> Solid {
    let sag = 0.5 * (elbow + SOCKET) - Vec3::Y * 0.035;
    let run = |a: Vec3, b: Vec3| Shape::limb(a, b, 0.010, 0.010);
    run(elbow, sag).melt(run(sag, SOCKET), 0.02).painted(Paint::Conductor)
}

/// The outside: back, top, bottom and left end. The front and the exit are open.
fn case() -> Solid {
    let (min, max) = (v(MILLS - CASE, -HALF.y - PLINTH, -HALF.z - CASE), v(0.5, HALF.y + CASE, HALF.z));
    let inside = Shape::span(v(MILLS, -HALF.y, -HALF.z), v(FAR, HALF.y, FAR), 0.0);
    let case = Shape::span(min, max + v(0.05, 0.0, 0.05), 0.03).clipped(Aabb { min, max }).minus(inside);
    let base = Aabb { min, max: v(max.x, -HALF.y + 0.02, max.z) };
    let core = Shape::span(base.min + 0.01, base.max - 0.01, 0.0);
    let button = Shape::rod(Vec3::Z, 0.014, 0.02, 0.0).at(v(0.42, -HALF.y - 0.5 * PLINTH, max.z));
    let light = Shape::span(v(0.20, -HALF.y - 0.030, 0.2), v(0.37, -HALF.y - 0.018, FAR), 0.005);
    let mut case =
        case.painted(Paint::Skin).decal(core, Paint::Frame).decal(light, Paint::Lamp).decal(button, Paint::Coral);
    // One inlet at the far end for each of the commonest elements it is fed.
    for (i, element) in [Paint::Carbon, Paint::Hydrogen, Paint::Nitrogen, Paint::Oxygen].into_iter().enumerate() {
        let inlet = Shape::rod(Vec3::X, 0.020, 0.008, 0.0).at(v(min.x, 0.15, -0.21 + 0.07 * i as f32));
        case = case.decal(inlet, element);
    }
    case
}

/// Heights of the three rows of feeder chambers.
fn rows() -> impl Iterator<Item = f32> {
    (-1..=1).map(|row| row as f32 * HEIGHT / RATIO)
}

/// Nine copies of a shape, one per hatch, at the given position along the flow.
fn each_hatch(shape: &Shape, x: f32) -> Shape {
    let columns = [-1.0, 0.0, 1.0].map(|column| column * DEPTH / RATIO);
    Shape::union(rows().flat_map(|y| columns.map(|z| shape.clone().at(v(x, y, z)))))
}

/// One copy per feeder chamber of a shape laid out in that chamber's own units.
fn each_feeder(shape: Shape) -> Shape {
    each_hatch(&shape.scaled(RATIO.recip()), FEEDER)
}

/// Nine chambers in one piece, with the openings of still smaller ones behind them.
fn feeder_block() -> Solid {
    /// Half the wall between two openings.
    const BAR: f32 = 0.026;
    let room = Shape::span(v(-0.5, BAR - HALF.y, BAR - HALF.z), v(0.6, HALF.y - BAR, HALF.z - BAR), 0.0);
    let hatch = Shape::block(v(0.075, HALF.y / RATIO - BAR, HALF.z / RATIO - BAR), 0.0);
    let chambers = each_feeder(Shape::union([room, each_hatch(&hatch, -0.5)]));
    // The column next to the window can be looked into from the front.
    let window = Shape::block(v(0.5 / RATIO - 0.012, (HALF.y - BAR) / RATIO, 0.05), 0.0);
    let windows = Shape::union(rows().map(|y| window.clone().at(v(FEEDER, y, HALF.z))));
    let faces = Shape::union([slab(Vec3::X, -0.512, FAR), slab(Vec3::Z, HALF.z - 0.012, FAR)]);
    Shape::span(v(MILLS, -HALF.y, -HALF.z), v(-0.5, HALF.y, HALF.z), 0.0)
        .minus(Shape::union([chambers, windows, nooks()]))
        .painted(Paint::Frame)
        .decal(faces, Paint::Ivory)
}

/// Heights of the nine chambers of the stage after the feeders, as far as they show at the front.
fn next_stage() -> impl Iterator<Item = Vec3> {
    let size = 1.0 / (RATIO * RATIO);
    (-4..=4).map(move |row| v(FEEDER_END - 0.5 * size, row as f32 * size * HEIGHT, HALF.z))
}

/// How far the smallest chambers that show are open to the front: all the way to their back walls.
const NOOK: f32 = DEPTH / (RATIO * RATIO) - 0.014;

fn nooks() -> Shape {
    Shape::union(next_stage().map(|middle| Shape::block(v(0.046, 0.021, NOOK), 0.0).at(middle)))
}

/// One copy per chamber of the stage after the feeders of a shape laid out in that chamber's own units.
fn each_nook(shape: Shape) -> Shape {
    let size = 1.0 / (RATIO * RATIO);
    let shape = shape.scaled(size);
    Shape::union(next_stage().map(|middle| shape.clone().at(middle - Vec3::Z * (0.5 * size * DEPTH))))
}

/// The block that every smaller chamber is building: two opposite corners.
const BLOCK: [Vec3; 2] = [v(0.02, TABLE, -0.12), v(0.29, TABLE + 0.16, 0.12)];

/// The arms of a smaller chamber, in its own units: one stands behind the window, and one hangs from the ceiling. Both reach
/// for the block.
fn crew() -> [Arm; 2] {
    let top = BLOCK[1].y + HAND;
    let standing = Arm::new(v(-0.17, 0.026 - HALF.y, 0.20), 1.0, v(0.07, top, 0.075), 1.0);
    let hanging = Arm::new(v(-0.06, HALF.y - 0.026, -0.05), -1.0, v(0.22, top, -0.04), 1.0);
    [standing, hanging]
}

/// What stands in the smaller chambers: a table, a block being built on it, and arms. Thin parts are thicker than they ought
/// to be, or else they could not be cut out of blocks of this size.
fn feeder_contents() -> Vec<Solid> {
    let table = Shape::span(v(-0.5, -HALF.y, -0.17), v(0.5, TABLE, 0.17), 0.0);
    let block = Shape::span(BLOCK[0], BLOCK[1], 0.0);
    let everywhere = |shape: Shape| Shape::union([each_feeder(shape.clone()), each_nook(shape)]);
    let mut solids = vec![everywhere(table).painted(Paint::Ivory)];
    for arm in crew() {
        solids.extend(placed(arm.solids(), |shape| each_feeder(shape.inflated(0.004))));
    }
    let [standing, _] = crew();
    solids.extend(placed(standing.solids(), |shape| each_nook(shape.inflated(0.026))));
    solids.push(everywhere(block).painted(Paint::Skin));
    solids
}

/// The mills that make the smallest blocks: motors behind every row of chambers.
fn mills() -> Solid {
    let bank = |y: f32| Shape::span(v(-0.940, y - 0.072, -0.285), v(-0.880, y + 0.072, 0.235), 0.006);
    Shape::union(rows().map(bank)).painted(Paint::Motor)
}

/// The computer that runs everything, at the far end.
fn logic() -> Solid {
    Shape::span(v(-0.988, -0.22, -0.285), v(-0.956, 0.22, 0.285), 0.006).painted(Paint::Computer)
}

/// In the plinth, under the chambers.
fn batteries() -> Solid {
    let module = |i: i32| {
        let x = -0.72 + 0.29 * i as f32;
        Shape::span(v(x - 0.13, -HALF.y - 0.035, -0.25), v(x + 0.13, -HALF.y - 0.008, 0.25), 0.006)
    };
    Shape::union((0..4).map(module)).painted(Paint::Battery)
}

/// Linear motors under both edges of the table: they lift it and slide the product out.
fn lift_motors() -> Solid {
    let rail = Shape::span(v(-0.15, WALL - HALF.y, 0.115), v(0.48, TABLE - 0.012, 0.145), 0.0);
    rail.mirrored(Vec3::Z).painted(Paint::Motor)
}

fn feet() -> Solid {
    let foot = |x: f32| Shape::rod(Vec3::Y, 0.034, FEET, 0.002).at(v(x, -HALF.y - PLINTH, 0.23));
    Shape::union([-0.93, 0.41].map(foot)).mirrored(Vec3::Z).painted(Paint::Tread)
}

/// A finished panel on the tongue in front of its hatch.
fn delivery() -> Vec<Solid> {
    let panel = Shape::span(DELIVERY - v(0.04, 0.022, 0.048), DELIVERY + v(0.05, 0.0, 0.048), 0.004);
    let tongue = Shape::span(DELIVERY - v(0.075, 0.034, 0.030), DELIVERY + v(0.055, -0.022, 0.030), 0.0);
    vec![tongue.painted(Paint::Slate), panel.painted(Paint::Skin)]
}

/// A posed arm: like the big factory's, but standing still.
struct Arm {
    base: Vec3,
    /// +1 standing on the floor, −1 hanging from the ceiling.
    up: f32,
    elbow: Vec3,
    wrist: Vec3,
}

impl Arm {
    /// Reaches for `wrist` with the elbow bent away from the mount (`bend` = 1) or towards it (−1).
    fn new(base: Vec3, up: f32, wrist: Vec3, bend: f32) -> Self {
        let shoulder = base + Vec3::Y * (up * SHOULDER);
        let [a, b] = LINKS;
        let to = wrist - shoulder;
        let distance = to.length();
        let along = to / distance;
        let across = (Vec3::Y * up).reject_from_normalized(along).normalize() * bend;
        // Law of cosines.
        let cos = (a * a + distance * distance - b * b) / (2.0 * a * distance);
        let elbow = shoulder + (along * cos + across * (1.0 - cos * cos).sqrt()) * a;
        Self { base, up, elbow, wrist }
    }

    fn solids(&self) -> Vec<Solid> {
        let up = Vec3::Y * self.up;
        let shoulder = self.base + up * SHOULDER;
        let flat = (self.elbow - self.base).reject_from_normalized(up).normalize();
        let hinge = flat.cross(up);
        let mount = Mat3::from_cols(flat, up, hinge);
        let bone = |from: Vec3, to: Vec3| {
            let y = (to - from).normalize();
            (Mat3::from_cols(y.cross(hinge), y, hinge), from)
        };
        let (upper, fore) = (bone(shoulder, self.elbow), bone(self.elbow, self.wrist));
        [
            (machines::foot(), (mount, self.base)),
            (machines::turret(), (mount, self.base)),
            (machines::upper_arm(), upper),
            (machines::forearm(), fore),
            (machines::hand(), (Mat3::from_rotation_y(std::f32::consts::FRAC_PI_2), self.wrist)),
        ]
        .into_iter()
        .flat_map(|(solids, (turn, at))| placed(solids, |shape| shape.turned(turn).at(at)))
        .collect()
    }
}
