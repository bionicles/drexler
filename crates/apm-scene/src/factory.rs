//! The factory, drawn by recursion: a chamber draws its machines, its half-built product, and then
//! the nine smaller chambers that feed it.
//!
//! All stages share one [`Schedule`] and one set of meshes. A stage is a chamber's pose, scaled by ⅓,
//! and its clock, sped up by 3; nothing else changes. That is the book's scaling law, used here as a
//! data structure.

use std::ops::RangeInclusive;

use apm_core::{
    Method, Schedule, Task,
    factory::PRODUCT_FILL,
    line as flow,
    schedule::{CREW, EXIT, EXIT_AT},
    store,
};
use apm_geom::{
    Paint,
    machines::{self, ASIDE, DEPTH, END_WALL, FANS, FLAT, HEIGHT, PLATFORM, PORT, PORT_AT, PUSHER, STAND, TABLE},
    mill::TIPS_PER_BLOCK,
    recipe::cell_paint,
};
use glam::{Affine3A, Mat3A, Quat, Vec2, Vec3};

use crate::{
    arm::{ARMS, Carry, Load, Mount},
    cut::{Fill, Layers},
    ease::{linstep, ramp},
    frame::{ALL_CELLS, AtomsId, Camera, Form, Frame, Instance, MeshId},
    library::{BlockKit, Cubes, Kits, ProductKit, WheelKit, within_reach},
};

/// Shrink ratio between stages.
pub const RATIO: usize = 3;
/// Where the infinitely nested feeder chambers converge: x = −½ − (⅓ + ⅑ + …), at the window. The
/// path to it goes through the middle hatch next to the window at every stage.
pub const LIMIT: Vec3 = Vec3::new(-1.0, 0.0, 0.5 * DEPTH);
/// The hatch on the way to [`LIMIT`], which the tour takes.
pub const HERO: usize = 5;

/// How far a finished product is on its way out, 0–1: where it is, seen from its place on the dock; how far the platform that
/// it stands on has moved; and how much of it has faded. First the platform moves it to the back. Then it drives off, and the
/// platform comes back.
fn way_out(away: f32) -> (Vec3, f32, f32) {
    /// When it stands beside the machines, when it has gone, and how far it drives in view.
    const BESIDE: f32 = 0.42;
    const GONE: f32 = 0.82;
    const DRIVES: f32 = 1.45;
    let drives = linstep(BESIDE + 0.03, GONE, away);
    let back = ramp(GONE, 1.0, away);
    let aside = -ASIDE * ramp(0.0, BESIDE, away);
    (Vec3::new(DRIVES * drives * drives, 0.0, aside), aside * (1.0 - back), linstep(0.8, 1.0, drives))
}

/// How far a finished product slides: from its stand to just outside the exit, chamber units.
const SLIDE: f32 = EXIT_AT as f32 - STAND;
/// Where a product of the outermost chamber comes to rest on the dock: a little further out, for there is a gate between
/// the two.
pub const DOCKED: f32 = 0.865;
/// In chambers wider than this many pixels, one would miss the shadows of single things.
const CASTS: f32 = 400.0;
/// Chambers wider than this many pixels keep the light off others, even when they are out of the picture themselves. If they
/// only did so once they came into it, the light would jump.
const SHADES: f32 = 60.0;
/// The feeders of a chamber that stands behind another can only be seen through two hatches in a row. They count as so
/// much narrower than they are.
const SECLUDED: f32 = 0.1;
/// How long the light of new bonds lasts, in periods.
const GLOW: f32 = 0.016;
/// How long the smooth surface of a product takes to come out of flat blocks once they are in place, and they to go, in
/// periods. All at once, it would show.
const SMOOTHING: f32 = 0.02;

/// How far a product slides out of a chamber at `stage`.
const fn slide(stage: i32) -> f32 {
    if stage == 0 { DOCKED - STAND } else { SLIDE }
}

/// How wide a chamber has to be for us to see it, pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Least {
    /// Narrower ones are left out; the wall's relief stands in for them.
    pub hull: f32,
    /// At this width, a chamber's contents have fully emerged from the haze.
    pub clear: f32,
    /// Narrower ones show only the long links of their arms, and no waiting parts.
    pub joints: f32,
}

impl Least {
    const COARSE: Self = Self { hull: 32.0, clear: 90.0, joints: 72.0 };
    const FINE: Self = Self { hull: 11.0, clear: 30.0, joints: 40.0 };

    /// From as few chambers as a slow machine can draw, at 0, to one more stage of them, at 1. There are nine times as many
    /// with every stage.
    pub fn new(fineness: f32) -> Self {
        let mix = |coarse: f32, fine: f32| coarse * (fine / coarse).powf(fineness.clamp(0.0, 1.0));
        let (coarse, fine) = (Self::COARSE, Self::FINE);
        Self {
            hull: mix(coarse.hull, fine.hull),
            clear: mix(coarse.clear, fine.clear),
            joints: mix(coarse.joints, fine.joints),
        }
    }

    /// How far a chamber `width` pixels wide has dissolved into haze.
    fn dissolution(&self, width: f32) -> f32 {
        1.0 - ramp(self.hull, self.clear, width)
    }

    /// How far the small things that appear beyond [`Self::joints`] have grown to their full size.
    fn emergence(&self, width: f32) -> f32 {
        ramp(self.joints, 1.3 * self.joints, width)
    }

    /// How far a chamber this wide has grown out of the wall, once it is not left out any more.
    fn depth(&self, width: f32) -> f32 {
        ramp(self.hull, 1.6 * self.hull, width)
    }
}

/// How many bays deep the rows of ready-made microblocks are drawn. In truth they are hundreds of thousands of bays deep,
/// but from the middle, neither end can be seen, and all of it looks alike: every 26 bays, blocks and bays are in step.
pub const STOCK_BAYS: usize = 32;
/// From one microblock in a row to the next.
const QUEUE: f32 = store::PITCH as f32;
/// Behind the first bay there are two lanes this far from the middle: at the back the moving row, and next to the
/// window the reserves.
const LANE: f32 = 0.14;
/// Where the works that make microblocks stand, in units of a bay: right behind the last bay of the stockroom.
const WORKS_AT: f32 = STOCK_BAYS as f32;
/// Stages of the works. They go on shrinking by the same ratio, but have no arms: a computer to steer one would no
/// longer fit. What comes after the last is made by mills, atom by atom.
pub const WORKS_STAGES: i32 = 3;
/// How many blocks the works are ahead of the hatch: as many as stand in the row. Blocks leave the works at a steady
/// speed, and join the row at its end just as it moves up.
const QUEUED: f64 = 49.69;
/// When the row moves up. Until then, the arms have fetched the block that was handed on before.
const MOVES_UP: [f32; 2] = [1.0 - store::MOVING as f32, 1.0];
/// Blocks in reserve next to a row. They leave room at the end where the works put new blocks down.
const RESERVES: usize = 6;
/// How many bays to the left of the eye the stockroom begins to fade into haze, and how many away it is lost, for its end is not
/// where the picture shows it.
const STOCK_FADE: [f32; 2] = [15.0, 21.0];
/// Keeps the numbers of the works' chambers apart from those of the bays.
const WORKS_NUMBER: u32 = 1 << 20;
/// Keeps the numbers of what is at the exit apart from those of the chamber.
const EXIT_NUMBER: u32 = 1 << 21;
/// Kinds of microblock in reserve.
const STOCK: [Paint; 8] = [
    Paint::Frame,
    Paint::Motor,
    Paint::Battery,
    Paint::Skin,
    Paint::Computer,
    Paint::Conductor,
    Paint::Frame,
    Paint::Solar,
];

/// Hoops in the exit sleeve.
const HOOPS: usize = 7;
/// How long the sleeve is when it is folded up, and when it is not.
const FOLDED: f32 = 0.10;
const UNFOLDED: f32 = 0.655;
/// When a product leaves the dock, in periods.
const AWAY: [f32; 2] = [0.30, 0.68];
/// When the sleeve unfolds before a product leaves, and folds up after it has left; the same for shutting and opening
/// its lid; and for opening and shutting the door. The product slides out during [`EXIT`].
const SLEEVE: [[f32; 2]; 2] = [[0.69, 0.80], [0.105, 0.19]];
const LID: [[f32; 2]; 2] = [[0.68, 0.69], [0.06, 0.10]];
const DOOR: [[f32; 2]; 2] = [[0.82, 0.875], [0.02, 0.055]];
/// A machine builds a product, and once that has driven off, it runs backwards: an old one backs in, and is taken apart. Then
/// its shelves are as full as in the beginning, and in the same order. This is what its clock shows at both ends, in cycles:
/// before the first small chamber begins, and when the dock is free again.
const SWING: [f64; 2] = [-0.64, 1.70];

/// What the clock of such a machine shows after so many `turns`. After an even number, all of its blocks are on the shelves.
pub fn swinging(turns: f64) -> f64 {
    let built = 1.0 - (turns.rem_euclid(2.0) - 1.0).abs();
    SWING[0] + built * (SWING[1] - SWING[0])
}

/// After how many turns it shows so many `cycles` while something is taken apart.
pub fn taking_apart(cycles: f64) -> f64 {
    1.0 + turns(SWING[1] - cycles)
}

/// How many turns it makes in so many cycles.
pub fn turns(cycles: f64) -> f64 {
    cycles / (SWING[1] - SWING[0])
}
/// How long the shuttle takes to rise from the table, or to sink into it, in periods.
const LIFT: f32 = 0.02;

/// How the things at the exit are numbered: like those in a chamber, but only the outermost one has them.
mod gate {
    use super::HOOPS;
    pub const WALL: u32 = 0;
    pub const DOCK: u32 = 1;
    pub const PLATFORM: u32 = 60;
    /// What stands behind the factory, and then its fans.
    pub const OUTSIDE: u32 = 61;
    /// Two halves.
    pub const DOOR: u32 = 2;
    pub const LID: u32 = 4;
    pub const RINGS: u32 = 5;
    pub const CLOTH: u32 = RINGS + HOOPS as u32;
}

/// How the things in a chamber are numbered, for [`Instance::tag`].
mod slot {
    pub const FRAME: u32 = 0;
    pub const SHELL: u32 = 1;
    pub const TABLE: u32 = 2;
    pub const LEDGE: u32 = 3;
    /// Five pieces for each arm.
    pub const ARMS: u32 = 4;
    /// The two pieces of the stand-in for feeders.
    pub const FEEDERS: u32 = 34;
    pub const SHUTTER: u32 = 36;
    /// One for each cell.
    pub const PARTS: u32 = 37;
    /// One behind each product on its way through.
    pub const PUSHERS: u32 = 64;
    /// What is left out behind a chamber: the shade, a floor, and the warmth of the mills.
    pub const REST: u32 = 74;
    pub const FLOOR: u32 = 75;
    pub const WARM: u32 = 76;
    /// The stand-ins for a mill.
    pub const AFAR: u32 = 77;
    /// Posts behind a chamber.
    pub const POSTS: u32 = 78;
    /// What holds parts up, and their loose pieces together: the latter one for each cell.
    pub const STANDS: u32 = 79;
    pub const LOCKS: u32 = 80;
    pub const COUNT: u32 = 107;
}

/// Which way the bars of a framework run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bars {
    /// Upright, one beside the other.
    Posts,
    /// Lying, one above the other.
    Beams,
}

/// Bars in front of something large that would look empty, as far as they are in a box. All of it is relative to the eye.
struct Framework {
    bars: Bars,
    /// The middle between two of them, and how far it is from one to the next.
    middle: f32,
    pitch: f32,
    low: Vec3,
    high: Vec3,
    /// How much further apart than usual they have to be if one is to see them, and how much there is of them then, 0–1.
    sparse: f32,
    share: f32,
    tag: u32,
}

/// How far bars stand out in front of the chambers of a row, in lengths of one.
const STANDS_OUT: f32 = 0.004;

/// What is left of mills that have dissolved, when their new bonds are so hot: how deep they are in haze, and how red. Nothing
/// is left of it when the last heat is gone.
fn warm_haze(heat: f32) -> [f32; 2] {
    [1.0 - 0.2 * heat.min(1.0), 0.6 * heat]
}

/// The framework that everything hangs in, as it looks from afar: every third bar is stronger, and every third of those.
/// So there is something to see from near and far, and bars vanish before they stand so close that they would flicker.
mod framework {
    use crate::ease::ramp;

    /// So many times, every third one is stronger.
    pub const LEVELS: u32 = 12;

    /// Which of the bars of a level belong to the next one as well. There is one on both sides of the middle, so the
    /// pattern is the same three times as large.
    pub fn is_stronger(n: i64) -> bool {
        n.rem_euclid(3) == 1
    }

    /// How much of bars can be seen that are so many pixels apart, 0–1.
    pub fn seen(apart: f32) -> f32 {
        ramp(36.0, 90.0, apart)
    }

    /// How deep in haze such bars are.
    pub fn haze(seen: f32) -> f32 {
        1.0 - 0.55 * seen
    }

    /// How thick they are, pixels.
    pub fn thick(apart: f32) -> f32 {
        (0.024 * apart).min(5.0)
    }
}

/// What the eye can see, for skipping the rest.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    /// Unit vectors of the view: right, up, forward.
    pub axes: Mat3A,
    /// Tangents of half the horizontal and vertical fields of view.
    pub tan_half: Vec2,
    /// Image height, pixels.
    pub height: f32,
    /// From a thing to the far end of its shadow.
    pub shade: Vec3,
    /// How wide a chamber has to be to be seen.
    pub least: Least,
}

impl Eye {
    /// What `camera` sees in a picture `height` pixels high, if chambers are drawn with this [fineness](Least::new).
    pub fn new(camera: &Camera, aspect: f32, height: f32, fineness: f32) -> Self {
        let world_from_view = camera.rotation.inverse();
        let [right, up, forward] = [Vec3::X, Vec3::Y, Vec3::NEG_Z].map(|axis| (world_from_view * axis).into());
        let tan = (0.5 * camera.fov_y).tan();
        Self {
            axes: Mat3A::from_cols(right, up, forward),
            tan_half: Vec2::new(tan * aspect, tan),
            height,
            shade: camera.shade(),
            least: Least::new(fineness),
        }
    }
    /// Width in pixels of something `size` wide at `at` (relative to the eye).
    pub fn pixels(&self, at: Vec3, size: f32) -> f32 {
        let distance = (at.length() - 0.6 * size).max(0.25 * size);
        size / distance * 0.5 * self.height / self.tan_half.y
    }
    /// Whether a ball might be in view.
    pub fn sees(&self, center: Vec3, radius: f32) -> bool {
        let p = Vec3::from(self.axes.transpose() * glam::Vec3A::from(center));
        let inside = |across: f32, tan: f32| across.abs() - p.z * tan < radius * (1.0 + tan * tan).sqrt();
        p.z > -radius && inside(p.x, self.tan_half.x) && inside(p.y, self.tan_half.y)
    }
    /// Whether an upright box might be in view: whether it is not wholly beyond one edge of the picture.
    pub fn sees_box(&self, center: Vec3, half: Vec3) -> bool {
        self.sees_swept_box(center, half, Vec3::ZERO)
    }
    /// Whether an upright box, or a shadow that it casts, might be in view.
    pub fn sees_shade_of_box(&self, center: Vec3, half: Vec3) -> bool {
        self.sees_swept_box(center, half, self.shade)
    }
    fn sees_swept_box(&self, center: Vec3, half: Vec3, sweep: Vec3) -> bool {
        let Vec2 { x, y } = self.tan_half;
        [Vec3::new(1.0, 0.0, -x), Vec3::new(-1.0, 0.0, -x), Vec3::new(0.0, 1.0, -y), Vec3::new(0.0, -1.0, -y)]
            .map(|edge| self.axes * edge)
            .into_iter()
            .all(|outward| outward.dot(center) + outward.dot(sweep).min(0.0) < outward.abs().dot(half))
    }
    /// The same for a box that is very long along x. Only the part of it that is not off to the side is looked at: the
    /// whole of it would seem to be in view nearly always.
    fn sees_long_box(&self, center: Vec3, half: Vec3) -> bool {
        let [left, right] = self.reach([center.z + half.z, center.z - half.z]);
        let (from, to) = ((center.x - half.x).max(left), (center.x + half.x).min(right));
        from < to && self.sees_box(center.with_x(0.5 * (from + to)), half.with_x(0.5 * (to - from)))
    }
    /// From where to where the picture reaches, from left to right, between two depths, in whatever direction the eye looks:
    /// infinitely far where a side of it runs along with x. The eye itself always counts.
    fn reach(&self, depths: [f32; 2]) -> [f32; 2] {
        self.reach_along(0, depths)
    }
    /// The same along another axis: from the bottom to the top for 1.
    fn reach_along(&self, axis: usize, depths: [f32; 2]) -> [f32; 2] {
        let corners = self.corners();
        // Where the corners of the picture meet these depths, if they do so in front of the eye.
        let met = corners.iter().flat_map(|ray| {
            let ahead = depths.into_iter().map(|z| z / ray.z).filter(|t| t.is_finite() && *t > 0.0);
            ahead.map(|t| ray[axis] * t)
        });
        // A side of the picture whose corners look to different sides runs along with these depths somewhere between them.
        let sides = [[0, 1], [1, 3], [3, 2], [2, 0]].map(|ends| ends.map(|corner| corners[corner]));
        let endless = sides.into_iter().filter(|[a, b]| (a.z < 0.0) != (b.z < 0.0)).map(|[a, b]| {
            let level = a + (b - a) * (a.z / (a.z - b.z));
            level[axis].signum() * f32::INFINITY
        });
        met.chain(endless).fold([0.0, 0.0], |[low, high], at: f32| [low.min(at), high.max(at)])
    }
    /// Directions towards the corners of the picture.
    fn corners(&self) -> [Vec3; 4] {
        [[1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]].map(|corner| self.ray(corner.into()))
    }
    /// The direction towards a point of the picture, whose edges are at -1 and 1.
    pub fn ray(&self, point: Vec2) -> Vec3 {
        self.axes * (point * self.tan_half).extend(1.0)
    }
}

/// How far away a ray from the eye enters an upright box, in lengths of the ray, if it does.
fn strikes(ray: Vec3, center: Vec3, half: Vec3) -> Option<f32> {
    let [a, b] = [center - half, center + half].map(|corner| corner / ray);
    let (enters, leaves) = (a.min(b).max_element(), a.max(b).min_element());
    (enters > 0.0 && enters < leaves).then_some(enters)
}

/// Position and size of a chamber relative to the eye. Chambers never rotate, but the recycler's are
/// mirror images: their exits face left.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// Centre.
    pub at: Vec3,
    /// Length.
    pub scale: f32,
    /// Whether the flow runs towards −x.
    pub mirrored: bool,
    /// How long it is drawn, as a fraction of its real length: small ones grow out of the wall.
    stretch: f32,
    /// Which chamber of the factory this is.
    number: u32,
    /// Whether it stands behind another one, so that it can only be seen through a hatch.
    is_behind: bool,
    /// How many larger chambers have their floor where this one has its own.
    floor: u32,
}

/// Reflection that swaps the direction of flow.
const MIRROR: Vec3 = Vec3::new(-1.0, 1.0, 1.0);

impl Place {
    fn axes(&self) -> Vec3 {
        let axes = Vec3::new(self.stretch, 1.0, 1.0) * self.scale;
        if self.mirrored { MIRROR * axes } else { axes }
    }
    /// A pose inside the chamber, seen from the eye.
    fn put(&self, local: Affine3A) -> Affine3A {
        Affine3A {
            matrix3: Mat3A::from_diagonal(self.axes()) * local.matrix3,
            translation: glam::Vec3A::from(self.point(local.translation.into())),
        }
    }
    fn point(&self, local: Vec3) -> Vec3 {
        self.at + local * self.axes()
    }
    /// The thing numbered `slot` in the chamber, in a pose inside it.
    fn instance(&self, slot: u32, local: Affine3A) -> Instance {
        Instance::new(self.put(local)).tag(self.tag(slot))
    }
    /// The frame of the chamber, a hair too large: neighbours overlap instead of leaving cracks.
    fn frame(&self) -> Instance {
        self.instance(slot::FRAME, Affine3A::from_scale(Vec3::splat(1.0005)))
    }
    /// Whether the view ends within the chamber's window on every side but the left, where the whole factory
    /// ends.
    fn fills(&self, eye: &Eye) -> bool {
        let window = self.point(Vec3::Z * 0.5 * DEPTH);
        eye.corners().into_iter().all(|ray| {
            let hit = (ray * (window.z / ray.z) - window) / self.axes();
            ray.z < 0.0 && hit.x < 0.5 && hit.y.abs() < 0.5 * HEIGHT
        })
    }
    /// The centre of a box around the chamber, from `left` to where its products come to rest, and half its size.
    fn bounds(&self, left: f32) -> (Vec3, Vec3) {
        let right = STAND + SLIDE + 0.5;
        let half = Vec3::new(0.5 * (right - left), 0.5 * HEIGHT, 0.5 * DEPTH);
        (self.point(Vec3::X * 0.5 * (left + right)), half * self.axes().abs())
    }
    /// Flattened to `stretch` against the wall that its products come out of.
    fn flattened(self, stretch: f32) -> Self {
        let flat = Self { stretch: self.stretch * stretch, ..self };
        Self { at: self.point(Vec3::X * 0.5) - flat.axes() * Vec3::X * 0.5, ..flat }
    }
    /// The chamber around this one, which is centred on `center` in it.
    fn around(&self, center: Vec3) -> Self {
        let outer = Self { scale: self.scale * RATIO as f32, ..*self };
        Self { at: self.at - center * outer.axes(), ..outer }
    }
    /// The place `lengths` further from the exit.
    fn beyond(self, lengths: f32) -> Self {
        Self { at: self.point(Vec3::NEG_X * lengths), ..self }
    }
    /// The tag of one of its parts.
    fn tag(&self, slot: u32) -> u32 {
        self.number.wrapping_mul(slot::COUNT).wrapping_add(slot)
    }
    fn numbered(self, number: u32) -> Self {
        Self { number, ..self }
    }
    /// The feeder chamber behind `hatch`.
    pub fn feeder(&self, hatch: usize) -> Self {
        Self {
            at: self.point(feeder_center(hatch)),
            scale: self.scale / RATIO as f32,
            number: feeder_number(self.number, hatch),
            is_behind: self.is_behind || hatch % RATIO != RATIO - 1,
            floor: if hatch < RATIO { self.floor + 1 } else { 0 },
            ..*self
        }
    }
}

/// Where a factory stands: its outermost chamber's centre, and which way it faces.
#[derive(Clone, Copy, Debug, Default)]
pub struct Site {
    /// Centre of the outermost chamber.
    pub origin: Vec3,
    /// Whether the flow runs towards −x.
    pub mirrored: bool,
}

impl Site {
    /// The point its feeder chambers converge on.
    pub fn limit(&self) -> Vec3 {
        self.origin + if self.mirrored { LIMIT * MIRROR } else { LIMIT }
    }
}

/// The number of the chamber behind `hatch` of chamber `number`.
fn feeder_number(number: u32, hatch: usize) -> u32 {
    number.wrapping_mul((RATIO * RATIO) as u32).wrapping_add(hatch as u32 + 1)
}

/// The number of the chamber or mill that makes the part for a cell, if parts come straight from their hatches.
fn maker(place: &Place, cell: usize) -> u32 {
    let [_, row, column] = split(cell);
    feeder_number(place.number, column + RATIO * row)
}

/// Centre of the feeder chamber behind `hatch`, in units of the chamber it feeds.
pub(crate) fn feeder_center(hatch: usize) -> Vec3 {
    let (row, column) = ((hatch / RATIO) as f32 - 1.0, (hatch % RATIO) as f32 - 1.0);
    Vec3::new(-0.5 - 0.5 / RATIO as f32, row * HEIGHT / RATIO as f32, column * DEPTH / RATIO as f32)
}

/// Centre of the outermost chamber of the works behind `hatch`, in units of the last chamber with arms.
pub(crate) fn works_center(hatch: usize) -> Vec3 {
    feeder_center(hatch) + Vec3::NEG_X * WORKS_AT / RATIO as f32
}

/// The magnification from which places are measured from the works, for a factory with so many stages of arms.
pub fn works_zoom(stages: i32) -> f64 {
    f64::from(stages) - 1.0 + 1e-6
}

/// What a chamber is building.
#[derive(Clone, Copy)]
enum Work<'a> {
    Nothing,
    /// The final product.
    Product(&'a ProductKit),
    /// One of the final product's blocks, from its own cut pieces.
    Block(&'a BlockKit),
    /// A piece of such a block, shown by revealing its mesh cell by cell.
    Piece(&'a BlockKit),
    /// A generic block. `half` is the half-size of its *parts* in chamber units, the same at every stage.
    Cube {
        half: Vec3,
        paint: Paint,
        parts: Parts,
    },
    /// The same where the surface of the product runs through it.
    Cut {
        half: Vec3,
        layers: Layers,
        parts: Parts,
    },
}

/// What a generic block is made of.
#[derive(Clone, Copy, PartialEq)]
enum Parts {
    /// Smaller blocks of its own kind.
    Alike,
    /// Microblocks of its own kind: whole ones, even at the surface of a product.
    Micro,
    /// The pieces of a microblock, by its recipe.
    Mixed,
}

/// One of the 27 parts of a work, ready to place.
struct Part {
    mesh: MeshId,
    /// Mesh placement when finished, relative to the stand.
    home: Affine3A,
    cells: u32,
    paint: Option<Paint>,
    /// What there is of it, if not all.
    layers: Option<Layers>,
    /// Centre and half-height of the part, and where to grip it.
    center: Vec3,
    half: Vec3,
    grip: Vec3,
    /// How far from the middle its feeder made it, in units of this chamber. See [`Work::stance`].
    aside: Vec3,
    /// What turns in it, and how far that has rolled.
    wheel: Option<(WheelKit, f32)>,
}

impl Part {
    /// Draws it with the pose and the look of `instance`.
    fn draw(&self, out: &mut Frame, instance: Instance) {
        if let Some((wheel, rolled)) = self.wheel {
            let axle = Affine3A::from_translation(wheel.axle);
            let turned = axle * Affine3A::from_rotation_z(-rolled / wheel.radius) * axle.inverse();
            out.draw(wheel.mesh, instance.moved(turned));
        }
        let Some(layers) = self.layers else {
            let instance = self.paint.map_or(instance, |paint| instance.paint(paint));
            return out.draw(self.mesh, instance.cells(self.cells));
        };
        for (paint, extent) in layers.solid() {
            out.draw(self.mesh, instance.paint(paint).layer(layers.across, extent));
        }
    }
}

impl Part {
    /// The same after it has moved by so much on its wheels.
    fn rolled(mut self, shift: Vec3) -> Self {
        // In a mirrored chamber, it goes the other way.
        let forwards = self.home.matrix3.x_axis.x.signum() * shift.x;
        self.wheel = self.wheel.map(|(wheel, _)| (wheel, forwards));
        self
    }

    /// The same seen from the other end.
    fn reflected(mut self) -> Self {
        self.center *= MIRROR;
        self.grip *= MIRROR;
        self.aside *= MIRROR;
        self.home = Affine3A::from_scale(MIRROR) * self.home;
        self
    }
}

impl Parts {
    /// What the parts themselves are made of.
    fn inside(self) -> Self {
        if self == Self::Micro { Self::Mixed } else { Self::Alike }
    }
}

impl<'a> Work<'a> {
    /// A generic block with what is in `fill`.
    fn generic(fill: Fill, half: Vec3, parts: Parts) -> Self {
        match fill {
            Fill::Empty => Self::Nothing,
            Fill::Full(paint) => Self::Cube { half, paint, parts },
            Fill::Cut(layers) => Self::Cut { half, layers, parts },
        }
    }

    /// The same, made of microblocks.
    fn of_microblocks(self) -> Self {
        let parts = Parts::Micro;
        match self {
            Self::Cube { half, paint, .. } => Self::Cube { half, paint, parts },
            Self::Cut { half, layers, .. } => Self::Cut { half, layers, parts },
            other => other,
        }
    }

    /// The whole product as a single mesh, if it is a generic block: `half` as large, with its middle at `center`.
    fn block(self, half: Vec3, center: Vec3, grip: Vec3, cubes: Cubes) -> Option<Part> {
        let (mesh, paint, layers) = match self {
            Self::Cube { paint, .. } => (cubes.full, Some(paint), None),
            Self::Cut { layers, .. } => (cubes.cut, None, Some(layers)),
            _ => return None,
        };
        let home = Affine3A::from_scale_rotation_translation(2.0 * half, glam::Quat::IDENTITY, center);
        Some(Part {
            mesh,
            home,
            cells: ALL_CELLS,
            paint,
            layers,
            center,
            half,
            grip,
            aside: Vec3::ZERO,
            wheel: None,
        })
    }

    /// The whole product where it is made, if it is a full block.
    fn lump(self, cubes: Cubes) -> Option<Part> {
        let Self::Cube { half, .. } = self else { return None };
        let half = half * RATIO as f32;
        self.block(half, Vec3::Y * half.y, Vec3::Y * half.y, cubes)
    }

    /// By how many cells the work is moved from the middle of the chamber. If it does not fill all of its 27 cells, it
    /// still has to stand on the table; and there it stands next to the window, and to the exit, which is at the other
    /// end if the chamber is `mirrored`.
    fn stance(self, mirrored: bool, method: Method) -> Vec3 {
        // On the line each layer has its own beam. Leave empty cells in place so that
        // all three shoes on a beam move the same distance along the room.
        if method == Method::Line {
            return Vec3::ZERO;
        }
        let span = match self {
            Self::Nothing | Self::Product(_) | Self::Cube { .. } => return Vec3::ZERO,
            Self::Block(kit) | Self::Piece(kit) => kit.span,
            Self::Cut { layers, .. } => layers.span(),
        };
        let last = (RATIO - 1) as f32;
        let [[rear, front], [bottom, _], [_, window]] = span.map(|ends| ends.map(f32::from));
        Vec3::new(if mirrored { -rear } else { last - front }, -bottom, last - window)
    }

    /// Which of its cells is made at the place `cell` of a chamber.
    fn cell_at(self, cell: usize, mirrored: bool, method: Method) -> Option<usize> {
        let cell = if mirrored { opposite(cell) } else { cell };
        let at = Vec3::from(split(cell).map(|index| index as f32)) - self.stance(mirrored, method);
        let inside = at.min_element() >= 0.0 && at.max_element() < RATIO as f32;
        inside.then(|| at.x as usize + RATIO * (at.y as usize + RATIO * at.z as usize))
    }

    /// What the feeder that supplies the place `cell` has to make.
    fn feeder(self, cell: usize, mirrored: bool, method: Method) -> Self {
        self.cell_at(cell, mirrored, method).map_or(Self::Nothing, |cell| self.contents(cell))
    }

    /// What there is in one of its cells.
    fn contents(self, cell: usize) -> Self {
        match self {
            Self::Nothing => Self::Nothing,
            Self::Product(kit) => kit.blocks[cell].as_ref().map_or(Self::Nothing, Self::Block),
            Self::Block(kit) => kit.parts[cell].as_ref().map_or(Self::Nothing, Self::Piece),
            Self::Piece(kit) => Self::generic(kit.fill(cell), kit.half, Parts::Alike),
            Self::Cube { half, paint, parts } => {
                let paint = if parts == Parts::Mixed { cell_paint(paint, split(cell)) } else { paint };
                Self::Cube { half, paint, parts: parts.inside() }
            }
            Self::Cut { half, layers, parts } => {
                let fill = match layers.cell(split(cell)) {
                    Fill::Cut(inside) if parts == Parts::Micro => {
                        inside.at(Vec3::ZERO).map_or(Fill::Empty, Fill::Full)
                    }
                    fill => fill,
                };
                Self::generic(fill, half, parts.inside())
            }
        }
    }

    /// The part for the place `cell`, as it comes from its feeder. In a mirrored chamber the *product* must still be the
    /// right way round, so its pieces are reflected once more.
    fn part(self, cell: usize, cubes: Cubes, mirrored: bool) -> Option<Part> {
        self.piece(cell, cubes, mirrored, Method::Arms)
    }

    fn piece(self, cell: usize, cubes: Cubes, mirrored: bool, method: Method) -> Option<Part> {
        let place = Vec3::from(split(cell).map(|index| index as f32 - 1.0));
        // Everything from here on is the right way round; if need be, the result is reflected in the end.
        let place = if mirrored { place * MIRROR } else { place };
        let upright = |part: Part| if mirrored { part.reflected() } else { part };
        let cell = self.cell_at(cell, mirrored, method)?;
        let made = self.contents(cell);
        let from_kit = |kit: &BlockKit| {
            let moved = self.stance(mirrored, method) * 2.0 * kit.half;
            upright(Part {
                mesh: kit.mesh,
                home: Affine3A::from_translation(kit.center + moved),
                cells: ALL_CELLS,
                paint: None,
                layers: None,
                center: kit.center + moved,
                half: kit.half,
                grip: kit.grip,
                aside: made.stance(mirrored, method) * 2.0 * kit.half / RATIO as f32,
                wheel: kit.wheel.map(|wheel| (wheel, 0.0)),
            })
        };
        let half = match self {
            Self::Nothing => return None,
            Self::Product(kit) => return kit.blocks[cell].as_ref().map(from_kit),
            Self::Block(kit) => return kit.parts[cell].as_ref().map(from_kit),
            Self::Piece(kit) => kit.half,
            Self::Cube { half, .. } | Self::Cut { half, .. } => half,
        };
        let grip = match made {
            Self::Cut { layers, .. } => {
                within_reach(layers.grip(grip_of_block(cell, half).with_y(0.0) / half) * half, half)
            }
            _ => grip_of_block(cell, half),
        };
        let center = 2.0 * place * half + Vec3::Y * RATIO as f32 * half.y;
        let aside = made.stance(mirrored, method) * 2.0 * half / RATIO as f32;
        Some(upright(Part { aside, ..made.block(half, center, grip, cubes)? }))
    }

    /// The part for the place `cell` with all that is known about it, if it is one of a kind.
    fn kit(self, cell: usize, mirrored: bool, method: Method) -> Option<&'a BlockKit> {
        let cell = self.cell_at(cell, mirrored, method)?;
        match self {
            Self::Product(kit) => kit.blocks[cell].as_ref(),
            Self::Block(kit) => kit.parts[cell].as_ref(),
            _ => None,
        }
    }

    /// The part for the place `cell` as it looks in the finished product, if that is different: the smooth surface of a
    /// piece instead of the flat ones of its blocks.
    fn settled(self, cell: usize, mirrored: bool, method: Method) -> Option<Part> {
        let Self::Piece(kit) = self else { return None };
        // The mesh is in its parent's units; here it is the whole product, three times the size.
        let zoom = RATIO as f32;
        let center = Vec3::Y * zoom * kit.half.y + self.stance(mirrored, method) * 2.0 * kit.half;
        let home = Affine3A::from_scale_rotation_translation(Vec3::splat(zoom), glam::Quat::IDENTITY, center);
        let (half, cells) = (kit.half, 1 << self.cell_at(cell, mirrored, method)?);
        let still = Vec3::ZERO;
        let part = Part {
            mesh: kit.mesh,
            home,
            cells,
            paint: None,
            layers: None,
            center,
            half,
            grip: still,
            aside: still,
            wheel: None,
        };
        Some(if mirrored { part.reflected() } else { part })
    }
}

/// The cell in the place of `cell` when seen from the other end.
fn opposite(cell: usize) -> usize {
    let [i, j, k] = split(cell);
    (RATIO - 1 - i) + RATIO * (j + RATIO * k)
}

/// Where to hold the block for `cell`: on top, and nearer to the side that the arm reaches in from, so that its
/// forearm clears the edge.
fn grip_of_block(cell: usize, half: Vec3) -> Vec3 {
    let side = split(cell)[2] as f32 - 1.0;
    Vec3::new(0.0, half.y, 0.022 * side)
}

fn is_real(work: Work<'_>) -> bool {
    !matches!(work, Work::Nothing)
}

/// What the outermost chamber builds if so many products have been ordered.
fn ordered<'a>(product: &'a ProductKit, orders: i64) -> impl Fn(i64) -> Work<'a> + use<'a> {
    move |cycle| if (0..orders).contains(&cycle) { Work::Product(product) } else { Work::Nothing }
}

/// Whole cycles done, and the phase of the current one.
fn split_cycles(cycles: f64) -> (i64, f32) {
    let whole = cycles.floor();
    (whole as i64, (cycles - whole) as f32)
}

/// Cell number to grid position.
fn split(cell: usize) -> [usize; 3] {
    [cell % RATIO, cell / RATIO % RATIO, cell / (RATIO * RATIO)]
}

/// The factory's fixed choreography.
#[derive(Clone, Debug)]
pub struct Factory {
    /// How its chambers work. The next two fields are for arms only.
    method: Method,
    schedule: Schedule,
    mounts: [Mount; ARMS],
    /// `[hatch][delivery]` → cell.
    cell_of: Vec<[usize; RATIO]>,
    /// The works behind the stockroom, and after how many stages with arms they come.
    works: Option<(u32, Box<Factory>)>,
    /// The way inwards that everything named after a hero follows.
    way: Route,
}

impl Default for Factory {
    fn default() -> Self {
        Self::new(Method::default())
    }
}

impl Factory {
    /// A factory whose chambers work by `method`.
    pub fn new(method: Method) -> Self {
        let mounts = std::array::from_fn(Mount::of);
        let schedule = Schedule::new(RATIO, &CREW, |arm| mounts[arm].pace());
        let mut cell_of = vec![[0; RATIO]; RATIO * RATIO];
        for task in &schedule.tasks {
            cell_of[task.hatch][task.delivery] = task.cell;
        }
        if method == Method::Line {
            // Each hatch faces the bar that it makes, and pushes out the foremost part first.
            for (hatch, delivery) in (0..RATIO * RATIO).flat_map(|hatch| (0..RATIO).map(move |d| (hatch, d))) {
                cell_of[hatch][delivery] =
                    (RATIO - 1 - delivery) + RATIO * (hatch / RATIO + RATIO * (hatch % RATIO));
            }
        }
        Self { method, schedule, mounts, cell_of, works: None, way: Route::default() }
    }

    /// The same factory, with the works that make its microblocks behind so many `stages`.
    pub fn with_works(self, stages: u32) -> Self {
        Self { works: Some((stages, Box::new(Self::new(Method::Line)))), ..self }
    }

    /// The way inwards that the view takes.
    pub fn way(&self) -> Route {
        self.way
    }

    /// Takes another way from now on. In the works there is only one.
    pub fn take(&mut self, way: Route) {
        self.way = way;
    }

    /// How many products the feeder behind `hatch` has made when its parent has made `cycles`, fractions included.
    fn feeder(&self, hatch: usize, cycles: f64) -> f64 {
        match self.method {
            Method::Arms => self.schedule.feeder(hatch, cycles).0,
            Method::Line => flow::feeder(cycles),
        }
    }
}

/// A moment in the factory's life, seen from somewhere.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// Products started by the outermost chamber since the button was pressed, fraction included.
    /// Negative while the pipeline is still filling. Running it backwards is recycling.
    pub cycles: f64,
    /// How many products to make in total.
    pub orders: i64,
    /// Finished products before this one have been taken away from the dock.
    pub collected: i64,
    /// Whether the platform on the dock serves this machine, and not the one next door.
    pub has_platform: bool,
    /// Like `cycles`, but for what never runs backwards.
    pub time: f64,
    /// Number of arm-built stages. Behind the last one is the stockpile of microblocks.
    pub stages: i32,
    /// Magnification, in stages: 2.0 means the view is scaled to the second stage in.
    pub zoom: f64,
    /// Where the factory stands.
    pub site: Site,
    /// The eye, in units of the magnified chamber, as if that chamber were the outermost one.
    pub eye: Vec3,
    /// The point that stays where it is when the view is magnified, if it is not the one that this factory's chambers
    /// converge on.
    pub about: Option<Vec3>,
    /// How clearly the heat of new bonds shows, 0–1.
    pub heat: f32,
    /// How much what we pass in the stockroom blurs, 0–1: at full speed, single blocks run together, and posts hardly show.
    pub blur: f32,
    /// Which block in the recycler's rows fails the check while we look.
    pub worn: Option<i64>,
    /// The way that the view takes inwards: the same as the factory's.
    pub way: Route,
}

impl Moment {
    /// Where the stage-`stage` chamber on the [way](Route) is, or would be if the factory went on outwards. Behind
    /// the last stage with arms comes the stockroom, and then the works.
    fn place(&self, stage: i32) -> Place {
        let number = (1..=stage).fold(0, |number, inner| {
            let number = feeder_number(number, self.way.hatch(inner as u32 - 1));
            // Between the works and the hatch in front of them, there is a row of bays with numbers of their own.
            if inner == self.stages { number.wrapping_add(WORKS_NUMBER) } else { number }
        });
        // Magnifying about the limit point keeps every stage's view alike: that is the whole zoom.
        let limit = self.site.limit();
        let nested = |stage: i32, zoom: f64| {
            let scale = (RATIO as f64).powf(zoom - f64::from(stage)) as f32;
            let fixed = self.about.unwrap_or(limit);
            let shift = (limit - fixed) * (RATIO as f64).powf(zoom) as f32;
            let aside = self.way.aside(stage.max(0) as u32) - self.way.looks_aside(zoom);
            let aside = (aside * (RATIO as f64).powf(zoom)).as_vec3();
            let at = shift + aside + (self.site.origin - limit) * scale - (self.eye - fixed);
            Place { at, scale, mirrored: self.site.mirrored, stretch: 1.0, number, is_behind: false, floor: 0 }
        };
        let in_works = |stage: i32| stage >= self.stages;
        match (self.in_works(), in_works(stage)) {
            (false, false) | (true, true) => nested(stage, self.zoom),
            // Seen from the works, the chambers with arms are far down the row of blocks, each around the next.
            (true, false) => {
                let works = nested(self.stages, self.zoom);
                let last = works.around(works_center(HERO));
                (stage + 1..self.stages).fold(last, |place, _| place.around(feeder_center(HERO)))
            }
            (false, true) => {
                let last = nested(self.stages - 1, self.zoom);
                let first = Place { at: last.point(works_center(HERO)), scale: last.scale / RATIO as f32, ..last };
                (self.stages..stage).fold(first, |place, _| place.feeder(HERO))
            }
        }
        .numbered(number)
    }

    /// Centre, relative to the eye, and length of the stage-`stage` chamber on the [way](Route).
    pub fn place_of(&self, stage: i32) -> (Vec3, f32) {
        let place = self.place(stage);
        (place.at, place.scale)
    }

    /// Whether this shows the works and the mills behind the stockroom.
    fn has_works(&self, factory: &Factory) -> bool {
        factory.works.is_some() && self.about.is_none() && !self.site.mirrored
    }

    /// Whether the eye is given in units of the works: from half a stage before them.
    fn in_works(&self) -> bool {
        self.zoom >= works_zoom(self.stages)
    }

    /// The outermost stage worth drawing: one outside the current one, or two where a tall screen looks past
    /// the first.
    fn outermost(&self, eye: &Eye) -> i32 {
        if self.about.is_some() {
            return 0;
        }
        if self.in_works() && !self.place(self.stages).fills(eye) {
            return self.stages - 2;
        }
        let outside = self.zoom.floor() as i32 - 1;
        let deepest = self.stages + if self.in_works() { WORKS_STAGES } else { 0 } - 1;
        if self.place(outside).fills(eye) { outside } else { outside - 1 }.clamp(0, deepest)
    }

    /// Which chambers lead to the one at the window that is in this direction from the eye, of those that are at least `least`
    /// pixels long: from the one around the chamber in view to two stages further in.
    pub fn way_to(&self, eye: &Eye, ray: Vec3, least: f32) -> Option<Vec<u8>> {
        let here = self.zoom.round() as i32;
        let outer = (here - 1).max(0);
        let mut rows: Vec<Vec<u8>> = vec![self.way.to(outer as usize).to_vec()];
        let mut places = vec![self.place(outer)];
        let mut nearest: Option<(f32, Vec<u8>)> = None;
        for stage in outer..=(here + 2).min(self.stages - 1) {
            let mut inside = (Vec::new(), Vec::new());
            for (place, rows) in places.iter().zip(&rows) {
                let (center, half) = place.bounds(-0.5);
                if let Some(at) = strikes(ray, center, half)
                    && eye.pixels(place.at, place.scale) >= least
                    && nearest.as_ref().is_none_or(|(before, _)| at < *before)
                {
                    nearest = Some((at, rows.clone()));
                }
                if stage + 1 < self.stages {
                    for (row, hatch) in Route::HATCHES.into_iter().enumerate() {
                        inside.0.push(place.feeder(hatch));
                        inside.1.push([rows.as_slice(), &[row as u8]].concat());
                    }
                }
            }
            (places, rows) = inside;
        }
        nearest.map(|(_, rows)| rows)
    }

    /// Whether some of the factory is in view but not drawn.
    #[cfg(test)]
    pub(crate) fn leaves_gaps(&self, eye: &Eye) -> bool {
        let top = self.outermost(eye);
        top > 0 && !self.place(top).fills(eye)
    }
}

/// The shuttle that takes products out of a chamber with arms: how far it has gone, from 0 at the stand to 1 outside,
/// and how far it is up. It rises behind the finished product, goes out with it, comes back in through the hatch, and
/// sinks into the table there. It returns below that, where it is in nobody's way.
fn shuttle(leaving: bool, left: bool, phase: f32) -> Option<(f32, f32)> {
    /// How far it has to come back until there is table under it.
    const INSIDE: f32 = 0.09 / SLIDE;
    let rising = ramp(EXIT[0] - LIFT, EXIT[0], phase);
    let sinking = 1.0 - ramp(LIFT, 2.0 * LIFT, phase);
    if leaving && rising > 0.0 {
        Some((ramp(EXIT[0], EXIT[1], phase), rising))
    } else {
        (left && sinking > 0.0).then_some((1.0 - INSIDE * ramp(0.0, LIFT, phase), sinking))
    }
}

/// A row of microblocks, from the works to a hatch of the last stage with arms.
struct Row {
    hatch: usize,
    /// The first bay, next to the hatch.
    bay: Place,
    /// How far the first bay has dissolved into haze.
    near: f32,
    /// How wide a bay next to the hatches is, more or less, pixels.
    feeders: f32,
}

impl Row {
    /// The place of a bay `depth` bays further from the hatch.
    fn bay(&self, depth: f32) -> Place {
        self.bay.beyond(depth)
    }
}

/// Where the pusher behind the first block of a row is, when the block's `rear` is there, and how far it is up. It sinks
/// into the table at the edge of that, before the next block gets there.
fn let_go(rear: f32) -> (f32, f32) {
    const EDGE: f32 = 0.5 - PUSHER.x - 0.001;
    (rear.min(EDGE), 1.0 - ramp(EDGE, EDGE + 0.012, rear))
}

/// Where the middle of the `turn`th block in a row is, in units of a bay from the middle of the first.
fn in_row(turn: f32, phase: f32) -> f32 {
    EXIT_AT as f32 - (turn + 1.0 - ramp(MOVES_UP[0], MOVES_UP[1], phase)) * QUEUE
}

/// How far from the middle a block in a row is. The works put it down in the middle, and it keeps to the back while it passes
/// the reserves. In the recycler, it stays at the back to the end, but if it has failed the check, it is pushed over to the
/// front.
fn lane(x: f32, is_recycler: bool, failed: f32) -> f32 {
    let half = 0.5 * PRODUCT_FILL as f32;
    let from_works = x + WORKS_AT - EXIT_AT as f32;
    let left = if is_recycler { 1.0 } else { ramp(0.0, 0.5, from_works) };
    LANE * (2.0 * failed - left * (1.0 - ramp(half - 0.5, 0.5 - half, x)))
}

/// How much longer blocks in a row seem when they rush past: they run together.
fn long(blur: f32) -> f32 {
    1.0 + (QUEUE / PRODUCT_FILL as f32 - 1.0) * blur
}

/// Where the middle of a `block` is on its way from the works to the hatch, in units of a bay from the middle of the
/// first, when `made` have been handed on. None once it is with the works.
fn from_works(made: f64, block: i64) -> Option<f32> {
    let (delivered, phase) = split_cycles(made);
    let phases = (made + QUEUED - block as f64) as f32;
    (phases > 1.0).then(|| in_row((block - delivered) as f32, phase).min(line::center(phases) - WORKS_AT))
}

/// What is happening to a part.
struct Handling {
    /// How far it is from its place in the finished product, on its stand.
    shift: Vec3,
    /// How far it has tipped towards the feeder wall, radians.
    tipped: f32,
    /// How far it has grown, where it cannot be seen coming.
    size: f32,
    /// How long ago its feeder presented it, in periods of a chamber with arms.
    waited: f32,
    /// How long ago it was put in its place, where it is shown as it will look in the finished block. Negative before.
    placed: f32,
    /// Light of new bonds.
    glow: f32,
    /// How far its joints have disappeared.
    bonded: f32,
    /// How far the bolts are out that hold its loose pieces together.
    locked: f32,
}

struct Painter<'a> {
    factory: &'a Factory,
    kits: &'a Kits,
    eye: Eye,
    out: &'a mut Frame,
    /// Outermost stage worth drawing.
    top: i32,
    /// Number of arm-built stages.
    stages: i32,
    /// Whether these are the works that make microblocks.
    is_works: bool,
    /// Copies of groups of atoms, gathered so that each group is drawn only once.
    atoms: Gathered,
    /// How clearly the heat of new bonds shows.
    heat: f32,
    /// How much what is in the stockroom blurs as we pass it.
    blur: f32,
    /// See [`Moment::worn`].
    worn: Option<i64>,
    /// The chamber of the last stage with arms that we look into.
    followed: u32,
    /// The mills that make latches, and where those go.
    latches: mills::Makers,
    /// How far to the right the wall is that everything ends at, seen from the eye, and the first drums of the mills. There
    /// is one behind the works.
    wall: Option<[f32; 2]>,
    /// The blocks on the belt of the mill that is being drawn.
    on_belt: Vec<mills::OnBelt>,
    /// Where on them recorded tools are at work.
    recorded: Vec<(Vec2, AtomsId)>,
    /// Half the size of a part, in units of the chamber that puts it in its place: the same at every stage.
    half: Vec3,
}

impl Factory {
    /// Draws everything visible at `moment`.
    pub fn draw(&self, kits: &Kits, product: usize, moment: &Moment, eye: Eye, out: &mut Frame) {
        debug_assert_eq!(self.way, moment.way);
        let top = moment.outermost(&eye);
        let place = moment.place(top);
        let product = &kits.products[product];
        let outermost = ordered(product, moment.orders);
        out.microblock = (PRODUCT_FILL * (RATIO as f64).powf(moment.zoom - f64::from(moment.stages))) as f32;
        let mut painter = Painter::new(self, kits, product, moment, eye, out);
        painter.descend(0, place, moment.cycles, &outermost);
        if moment.has_works(self) {
            painter.jacket(&moment.place(moment.stages), moment.cycles);
        }
        painter.finish();
        if !moment.site.mirrored {
            painter.outside(&moment.place(0), moment);
        }
        if top == 0 {
            painter.exit(&place, moment.cycles, &outermost);
            if !moment.site.mirrored {
                painter.dock(&place);
            }
            if moment.has_platform {
                painter.delivery(&place, moment, &outermost);
            }
        }
    }

    /// The factory that the stage-`depth` chamber belongs to, and by how much its clock is ahead: this one, or the
    /// works.
    fn at(&self, depth: u32) -> (&Self, f64) {
        match &self.works {
            Some((first, works)) if depth >= *first => (works, if depth == *first { QUEUED } else { 0.0 }),
            _ => (self, 0.0),
        }
    }

    /// The clock of the stage-`depth` chamber on the [way](Route).
    pub fn hero_cycles(&self, cycles: f64, depth: u32) -> f64 {
        (0..depth).fold(cycles, |cycles, n| self.at(n).0.feeder(self.way.hatch(n), cycles) + self.at(n + 1).1)
    }

    /// What the stage-`depth` chamber on the [way](Route) builds in one of its cycles.
    fn hero_work<'a>(
        &self,
        outermost: &dyn Fn(i64) -> Work<'a>,
        depth: u32,
        cycle: i64,
        mirrored: bool,
    ) -> Work<'a> {
        let Some(outer) = depth.checked_sub(1) else { return outermost(cycle) };
        let feeds_works = self.works.as_ref().is_some_and(|(first, _)| *first == depth);
        let feeds = |cycle| {
            let work = self.hero_work(outermost, outer, cycle, mirrored);
            if feeds_works { work.of_microblocks() } else { work }
        };
        self.at(outer).0.feeder_work(self.way.hatch(outer), &feeds, cycle, mirrored)
    }

    /// Whether the stage-`depth` chamber on the [way](Route) has something to build at `cycles`, if so many
    /// products have been ordered.
    pub fn hero_is_busy(&self, product: &ProductKit, orders: i64, cycles: f64, depth: u32) -> bool {
        let cycle = self.hero_cycles(cycles, depth).floor() as i64;
        is_real(self.hero_work(&ordered(product, orders), depth, cycle, false))
    }

    /// Half the size of the parts of the block that the stage-`depth` chamber on the [way](Route) works on.
    pub fn hero_half(
        &self,
        product: &ProductKit,
        (orders, mirrored): (i64, bool),
        cycles: f64,
        depth: u32,
    ) -> Option<Vec3> {
        let cycle = self.hero_cycles(cycles, depth).floor() as i64;
        match self.hero_work(&ordered(product, orders), depth, cycle, mirrored) {
            Work::Cube { half, .. } => Some(half),
            _ => None,
        }
    }

    /// The kinds of block that the stage-`depth` chamber on the [way](Route) builds in the cycles after `cycles`, if
    /// they are blocks of one kind.
    pub fn hero_paints(&self, product: &ProductKit, cycles: f64, depth: u32, count: i64) -> Vec<Option<Paint>> {
        let outermost = ordered(product, i64::MAX);
        let now = self.hero_cycles(cycles, depth).floor() as i64;
        let paint = |cycle| match self.hero_work(&outermost, depth, cycle, false) {
            Work::Cube { paint, .. } => Some(paint),
            _ => None,
        };
        (now..now + count).map(paint).collect()
    }

    /// A moment soon after `cycles` when the chambers on the [way](Route) at all these `depths` have something to
    /// build if so many products have been ordered, and go on having it for a `spell` of the outermost chamber's cycles.
    /// With a `paint`, it has to be blocks of that kind in the works and in the last of these chambers. In a `mirrored`
    /// factory, other parts of the product come from the chambers on that way.
    pub fn next_busy(
        &self,
        product: &ProductKit,
        (orders, mirrored): (i64, bool),
        cycles: f64,
        depths: RangeInclusive<u32>,
        spell: f64,
        paint: Option<Paint>,
    ) -> Option<f64> {
        /// How many of the outermost chamber's cycles to look ahead.
        const SEARCHED: f64 = 40.0;
        /// What a chamber makes a few cycles from now can be seen coming.
        const AHEAD: i64 = 4;
        /// How closely to look at a spell.
        const SAMPLES: u32 = 12;
        let outermost = ordered(product, orders);
        let busy = |cycles: f64| {
            depths.clone().all(|depth| {
                let now = self.hero_cycles(cycles, depth).floor() as i64;
                let picky =
                    depth == *depths.end() || self.works.as_ref().is_some_and(|(first, _)| depth >= *first);
                let paint = paint.filter(|_| picky);
                (now..=now + AHEAD).all(|cycle| {
                    match (self.hero_work(&outermost, depth, cycle, mirrored), paint) {
                        (work, None) => is_real(work),
                        (Work::Cube { paint, .. }, Some(wanted)) => paint == wanted,
                        _ => false,
                    }
                })
            })
        };
        let lasts =
            |start: &f64| (0..SAMPLES).all(|n| busy(start + spell * f64::from(n) / f64::from(SAMPLES - 1)));
        let step = 0.5 * spell;
        (0..(SEARCHED / step) as u32).map(|n| cycles + step * f64::from(n)).find(lasts)
    }

    /// The outermost chamber's clock when that of the stage-`depth` chamber on the [way](Route) shows `cycles`:
    /// the inverse of [`Self::hero_cycles`].
    pub fn outermost_cycles(&self, cycles: f64, depth: u32) -> f64 {
        (0..depth).rev().fold(cycles, |cycles, n| {
            (cycles - self.at(n + 1).1 - self.at(n).0.feeder(self.way.hatch(n), 0.0)) / RATIO as f64
        })
    }

    /// How many blocks the row behind [`HERO`] has handed on when so many cycles of the last chamber with arms are over.
    pub fn handed_on(&self, cycles: f64) -> f64 {
        self.feeder(HERO, cycles)
    }
    /// What the outermost chamber's clock shows then, for a factory with so many `stages`.
    pub fn handed_on_inverse(&self, blocks: f64, stages: u32) -> f64 {
        self.outermost_cycles(blocks + QUEUED, stages)
    }

    /// How many pitches the belt has moved in the mill behind the last chamber on the [way](Route), when the
    /// outermost chamber's clock shows `cycles`.
    pub fn belt(&self, cycles: f64) -> f64 {
        self.hero_cycles(cycles, self.deepest() + 1) * TIPS_PER_BLOCK as f64
    }
    /// What the outermost chamber's clock shows when that belt has moved so many pitches.
    pub fn belt_inverse(&self, pitches: f64) -> f64 {
        self.outermost_cycles(pitches / TIPS_PER_BLOCK as f64, self.deepest() + 1)
    }
    /// The last stage of the works.
    fn deepest(&self) -> u32 {
        self.works.as_ref().map_or(0, |(first, _)| first + WORKS_STAGES as u32 - 1)
    }

    /// The choreography all chambers share.
    pub fn schedule(&self) -> &Schedule {
        &self.schedule
    }

    fn feeder_work<'w>(
        &self,
        hatch: usize,
        parent: &dyn Fn(i64) -> Work<'w>,
        cycle: i64,
        mirrored: bool,
    ) -> Work<'w> {
        let ratio = RATIO as i64;
        parent(cycle.div_euclid(ratio)).feeder(
            self.cell_of[hatch][cycle.rem_euclid(ratio) as usize],
            mirrored,
            self.method,
        )
    }
}

/// How much of a room has to be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sight {
    /// All of it: it may be in the picture, or so large that one would miss the shadow of any single thing in it.
    Seen,
    /// Its walls, which throw a shadow into the picture.
    Shades,
    Nothing,
}

/// Copies of groups of atoms, those that are drawn as balls apart from the others.
#[derive(Default)]
struct Gathered(Vec<(AtomsId, [Vec<Instance>; 2])>);

impl Gathered {
    fn add(&mut self, eye: &Eye, atoms: AtomsId, copies: impl IntoIterator<Item = Instance>) {
        /// An atom of hydrogen has to be so many pixels wide for anybody to see how bonded atoms cut into each other.
        const BALLS_FROM: f32 = 5.0;
        let known = self.0.iter().position(|(group, _)| *group == atoms);
        let index = known.unwrap_or_else(|| {
            self.0.push((atoms, Default::default()));
            self.0.len() - 1
        });
        let [near, far] = &mut self.0[index].1;
        for copy in copies {
            let is_near = eye.pixels(copy.at(), 0.2 * copy.scale()) >= BALLS_FROM;
            if is_near { near.push(copy) } else { far.push(copy) }
        }
    }
}

impl<'w> Painter<'w> {
    fn new(
        factory: &'w Factory,
        kits: &'w Kits,
        product: &ProductKit,
        moment: &Moment,
        eye: Eye,
        out: &'w mut Frame,
    ) -> Self {
        // Where everything ends, and where the mills begin. The recycler has none, and ends with its stockroom.
        let ends = match (&factory.works, moment.site.mirrored) {
            (None, _) => None,
            (Some(_), false) => Some([jacket::WALL[0], mills::start_in_works()]),
            (Some(_), true) => Some([-0.5; 2]),
        };
        let works = moment.place(moment.stages);
        Self {
            factory,
            kits,
            eye,
            out,
            top: moment.outermost(&eye),
            stages: moment.stages,
            is_works: false,
            atoms: Gathered::default(),
            heat: moment.heat,
            blur: moment.blur,
            worn: moment.worn,
            followed: moment.place(moment.stages - 1).number,
            latches: mills::Makers::around([0, 1, 2].map(|stage| moment.place(moment.stages + stage).number)),
            wall: ends.map(|ends| ends.map(|x| works.point(Vec3::X * x).x)),
            on_belt: vec![],
            recorded: vec![],
            half: product.usual_part(),
        }
    }

    /// Draws the atoms that have been gathered.
    fn finish(&mut self) {
        for (atoms, [near, far]) in std::mem::take(&mut self.atoms).0 {
            self.out.draw_atoms(atoms, Form::Ball, near);
            self.out.draw_atoms(atoms, Form::Disc, far);
        }
    }

    /// Follows the hero path from `stage` down to the outermost stage worth drawing, at `place`.
    fn descend(&mut self, stage: i32, place: Place, cycles: f64, work: &dyn Fn(i64) -> Work<'w>) {
        if stage == self.top {
            return self.chamber(stage, place, 0.0, cycles, work);
        }
        let factory = self.factory;
        let hatch = factory.way.hatch(stage as u32);
        let inner = factory.feeder(hatch, cycles);
        let last = stage + 1 == self.stages;
        let whole = |cycle| if last { work(cycle).of_microblocks() } else { work(cycle) };
        let feeds = |cycle| factory.feeder_work(hatch, &whole, cycle, place.mirrored);
        if last && factory.works.is_some() {
            return self.in_works(|works, first| works.descend(first, place, inner + QUEUED, &feeds));
        }
        self.descend(stage + 1, place, inner, &feeds);
    }

    /// Adds copies of a group of atoms to the picture.
    fn gather(&mut self, atoms: AtomsId, copies: impl IntoIterator<Item = Instance>) {
        self.atoms.add(&self.eye, atoms, copies);
    }

    /// Draws something in the works, whose first stage comes after the last with arms.
    fn in_works(&mut self, draw: impl FnOnce(&mut Self, i32)) {
        let outer = (self.factory, self.stages);
        let Some((_, works)) = outer.0.works.as_ref() else { return };
        (self.factory, self.stages, self.is_works) = (works, outer.1 + WORKS_STAGES, true);
        draw(self, outer.1);
        (self.factory, self.stages) = outer;
        self.is_works = false;
    }

    /// Draws a chamber and all behind it. It has dissolved into `haze`, which it comes out of as it gets nearer.
    fn chamber(&mut self, stage: i32, place: Place, haze: f32, cycles: f64, work: &dyn Fn(i64) -> Work<'w>) {
        // The last stage with arms gets its blocks from the stockroom, and those are whole.
        let last = stage + 1 == self.stages;
        let whole = |cycle| if last { work(cycle).of_microblocks() } else { work(cycle) };
        let work: &dyn Fn(i64) -> Work<'w> = &whole;
        let width = self.width(stage, &place);
        let (center, half) = place.bounds(-0.5);
        if self.eye.sees_box(center, half) {
            self.contents(stage, place, cycles, work, width, haze);
        } else if self.eye.sees_shade_of_box(center, half) {
            // Its floor and ceiling keep the light off what is in view. In a large one, everything does.
            if width > CASTS {
                self.contents(stage, place, cycles, work, width, haze);
            } else {
                self.hull(place, haze);
            }
        }
        // How wide its feeders are, more or less. All nine appear together: later, if there is little to see of them.
        let feeders = width / RATIO as f32 * if place.is_behind { SECLUDED } else { 1.0 };
        if feeders < self.eye.least.hull {
            let [frames, dark] = self.kits.fixtures.mosaic;
            self.out.draw(frames, place.instance(slot::FEEDERS, Affine3A::IDENTITY));
            self.out.draw(dark, place.instance(slot::FEEDERS + 1, Affine3A::IDENTITY).haze(1.0));
            // Those that stand behind others are hidden by them.
            if self.is_works && !place.is_behind {
                return self.mills_afar(stage, place, cycles, work);
            }
            return self.rest(&place, 1.0);
        }
        let haze = self.eye.least.dissolution(feeders);
        let stretch = FLAT + (1.0 - FLAT) * self.eye.least.depth(feeders);
        if last && self.is_works {
            return match mills::afar::takes_over(feeders) {
                true => self.mills_afar(stage, place, cycles, work),
                false => self.mills(place, stretch, feeders, cycles, work),
            };
        }
        if last {
            return self.stock(place, stretch, feeders, cycles, work);
        }
        let factory = self.factory;
        for hatch in 0..RATIO * RATIO {
            let feeder = place.feeder(hatch).flattened(stretch);
            // However flat it is, what is behind it goes on to the same wall.
            let far_end = 0.5 - (0.5 - self.far_end(stage + 1)) / feeder.stretch;
            let (center, half) = feeder.bounds(far_end);
            let casts = || {
                let (center, half) = feeder.bounds(-0.5);
                feeders > SHADES && self.eye.sees_shade_of_box(center, half)
            };
            if self.eye.sees_long_box(center, half) || casts() {
                let inner = factory.feeder(hatch, cycles);
                self.chamber(stage + 1, feeder, haze, inner, &|cycle| {
                    factory.feeder_work(hatch, work, cycle, place.mirrored)
                });
            }
        }
    }

    /// What is behind a chamber, from `depth` of its lengths onwards, but too small or too far away to be told apart:
    /// shade behind bars that go on to the wall that everything ends at. The mills there are warm.
    fn rest(&mut self, chamber: &Place, depth: f32) {
        self.rest_of(chamber, depth, None);
    }

    /// The same where the mills still show in one colour, and how clearly, 0–1.
    fn rest_of(&mut self, chamber: &Place, depth: f32, tint: Option<(Paint, f32)>) {
        let Some((size, center)) = self.behind(chamber, depth) else { return };
        let Some([_, mills]) = self.wall else { return };
        let slab = self.kits.mill.slab;
        let mut fill = |slot: u32, size: Vec3, center: Vec3, [haze, heat]: [f32; 2]| {
            let pose = Affine3A::from_scale_rotation_translation(size, glam::Quat::IDENTITY, center);
            self.out.draw(slab, Instance::new(pose).tag(chamber.tag(slot)).haze(haze).heat(heat));
        };
        fill(slot::REST, size, center, [1.0, 0.0]);
        let [left, right] = [-0.5, 0.5].map(|side| center.x + side * size.x);
        let warm = if chamber.mirrored { 0.0 } else { mills.min(right) - left };
        if (self.heat > 0.0 || tint.is_some()) && warm > 0.0 {
            // A little larger, so that no two faces are in the same place.
            let size = size.with_x(warm) + Vec3::new(0.5, 0.0, 1.0) * 0.5 * STANDS_OUT * chamber.scale;
            let pose = Affine3A::from_scale_rotation_translation(
                size,
                glam::Quat::IDENTITY,
                center.with_x(left + 0.5 * size.x),
            );
            let [haze, heat] = warm_haze(self.heat);
            let look = Instance::new(pose).tag(chamber.tag(slot::WARM)).heat(heat);
            let (paint, clear) = tint.unwrap_or((Paint::Slate, 0.0));
            self.out.draw(slab, look.paint(paint).haze(haze.min(1.0 - clear)));
        }
        self.bars(chamber, depth, 1.0);
    }

    /// The box that goes on from there to the wall, if it is in view: its size and its centre.
    fn behind(&self, chamber: &Place, depth: f32) -> Option<(Vec3, Vec3)> {
        let [wall, _] = self.wall?;
        // The wall may be very far away. What is so far outside the picture that not even its shadow falls into it is left
        // out: there are hundreds of these, one behind another.
        let ends = [0.5, -0.5].map(|side| chamber.at.z + side * DEPTH * chamber.scale);
        let [left, right] = self.eye.reach(ends);
        let spare = self.eye.shade.length() + chamber.scale;
        let wall = wall.clamp(left - spare, right + spare);
        let from = chamber.point(Vec3::X * (0.5 - depth));
        let onwards = if chamber.mirrored { -1.0 } else { 1.0 };
        let size = Vec3::new((from.x - wall) * onwards, HEIGHT * chamber.scale, DEPTH * chamber.scale);
        let center = from.with_x(0.5 * (from.x + wall));
        (size.x > 0.0 && self.eye.sees_box(center, 0.5 * size)).then_some((size, center))
    }

    /// The floor and the posts in front of that box. Of what can be seen of them, there is only so much, 0–1.
    fn bars(&mut self, chamber: &Place, depth: f32, share: f32) {
        /// Rows that are lower than this have fewer posts, or there would be too many of them, pixels.
        const LOW: f32 = 24.0;
        let (Some((size, center)), Some([wall, _])) = (self.behind(chamber, depth), self.wall) else { return };
        let nearest = 0f32.clamp(center.x - 0.5 * size.x, center.x + 0.5 * size.x);
        let row = self.eye.pixels(center.with_x(nearest), HEIGHT * chamber.scale);
        let apart = row * 3f32.powi(chamber.floor.min(framework::LEVELS) as i32);
        let seen = share * framework::seen(apart);
        let size = size + Vec3::Z * STANDS_OUT * chamber.scale;
        if seen > 0.0 {
            let beam = size.with_y(framework::thick(apart) * HEIGHT * chamber.scale / row);
            let lower = center - Vec3::Y * 0.5 * size.y;
            let pose = Affine3A::from_scale_rotation_translation(beam, glam::Quat::IDENTITY, lower);
            let beam = Instance::new(pose).tag(chamber.tag(slot::FLOOR)).haze(framework::haze(seen));
            self.out.draw(self.kits.mill.slab, beam);
        }
        if chamber.is_behind {
            return;
        }
        let high = center + 0.5 * size;
        self.framework(Framework {
            bars: Bars::Posts,
            middle: wall,
            pitch: chamber.scale,
            // They stand in front of what has dissolved.
            low: (center - 0.5 * size).with_z(high.z - STANDS_OUT * chamber.scale),
            high,
            sparse: (LOW / row).max(1.0),
            share,
            tag: chamber.tag(slot::POSTS),
        });
    }

    /// Draws bars.
    fn framework(&mut self, Framework { bars, middle, pitch, low, high, sparse, share, tag }: Framework) {
        let (mut low, mut high) = (low, high);
        for axis in [0, 1] {
            let [from, to] = self.eye.reach_along(axis, [low.z, high.z]);
            (low[axis], high[axis]) = (low[axis].max(from - pitch), high[axis].min(to + pitch));
        }
        if low.cmpge(high).any() {
            return;
        }
        let pixels = self.eye.pixels(Vec3::ZERO.clamp(low, high).with_z(high.z), pitch);
        let axis = usize::from(bars == Bars::Beams);
        if bars == Bars::Posts {
            // Behind the beams, or their faces would flicker where they cross.
            high.z -= 0.15 * (high.z - low.z);
        }
        // Bars that can hardly be seen are further behind, or they would cut others where they cross.
        let front = |seen: f32| high.z - 0.25 * (1.0 - seen) * (high.z - low.z);
        let slab = self.kits.mill.slab;
        for level in 0..framework::LEVELS {
            let apart = 3f32.powi(level as i32);
            let seen = share * framework::seen(pixels * apart / sparse);
            if seen <= 0.0 {
                continue;
            }
            let place = |n: f32| middle + (n + 0.5) * apart * pitch;
            let number = |at: f32| (at - middle) / (apart * pitch) - 0.5;
            let half = 0.5 * framework::thick(pixels * apart) * pitch / pixels;
            let all = number(low[axis]).ceil() as i64..=number(high[axis]).floor() as i64;
            for n in all.filter(|n| level + 1 == framework::LEVELS || !framework::is_stronger(*n)) {
                let (mut low, mut high) = (low, high.with_z(front(seen)));
                (low[axis], high[axis]) = (place(n as f32) - half, place(n as f32) + half);
                let pose = Affine3A::from_scale_rotation_translation(
                    high - low,
                    glam::Quat::IDENTITY,
                    0.5 * (low + high),
                );
                self.out.draw(slab, Instance::new(pose).tag(tag).haze(framework::haze(seen)));
            }
        }
    }

    /// How far to the left everything behind a stage-`stage` chamber goes, in units of that chamber.
    fn far_end(&self, stage: i32) -> f32 {
        let first = match (&self.factory.works, self.is_works) {
            (Some((first, _)), _) => *first as i32,
            (None, true) => self.stages - WORKS_STAGES,
            (None, false) => return LIMIT.x,
        };
        // From the far end of a mill outwards. The works stand at the end of the stockroom.
        let shrink = 1.0 / RATIO as f32;
        (stage..first + WORKS_STAGES).rev().fold(mills::far_end(), |x, stage| {
            let x = if stage + 1 == first { x - WORKS_AT } else { x };
            (x - 0.5) * shrink - 0.5
        })
    }

    /// The blocks for a chamber that appears `width` pixels wide. Those that we see down to their atoms have sharp
    /// edges: what comes from the mills, and what the smallest arms of the recycler take apart.
    fn cubes(&self, stage: i32, width: f32, mirrored: bool) -> Cubes {
        let is_close = stage + 1 == self.stages && (self.is_works || mirrored);
        self.kits.cubes(if is_close { 0.0 } else { width })
    }

    /// How wide a stage-`stage` chamber appears, or would if it were where what is behind it comes nearest to the eye.
    fn width(&self, stage: i32, place: &Place) -> f32 {
        let ends = [place.at.x, place.point(Vec3::X * self.far_end(stage)).x];
        let nearest = 0f32.clamp(ends[0].min(ends[1]), ends[0].max(ends[1]));
        self.eye.pixels(place.at.with_x(nearest), place.scale)
    }

    /// The frame and the walls.
    fn hull(&mut self, place: Place, haze: f32) {
        let fixtures = &self.kits.fixtures;
        self.out.draw(fixtures.frame, place.frame());
        self.out.draw(
            fixtures.shell[usize::from(self.factory.method == Method::Arms)],
            place.instance(slot::SHELL, Affine3A::IDENTITY).haze(haze),
        );
    }

    fn contents(
        &mut self,
        stage: i32,
        place: Place,
        cycles: f64,
        work: &dyn Fn(i64) -> Work<'w>,
        width: f32,
        haze: f32,
    ) {
        self.hull(place, haze);
        if haze >= 1.0 {
            return;
        }
        let fixtures = &self.kits.fixtures;
        self.out.draw(fixtures.table, place.instance(slot::TABLE, Affine3A::IDENTITY).haze(haze));
        if stage > 0 && self.factory.method == Method::Line {
            let deck = line::deck();
            let deck = mills::span(deck.min, deck.max);
            self.out.draw(self.kits.mill.slab, place.instance(slot::LEDGE, deck).paint(Paint::Slate).haze(haze));
        }

        if self.factory.method == Method::Line {
            return self.line(stage, &place, cycles, work, width, haze);
        }
        let (cycle, phase) = split_cycles(cycles);
        let now = work(cycle);
        self.parts(stage, &place, now, phase, width, haze);
        self.posts(stage, &place, now, phase, width, haze);
        // Parts for the next product can already be waiting at the hatches.
        if width > self.eye.least.joints {
            self.parts(stage, &place, work(cycle + 1), phase - 1.0, width, haze);
            self.posts(stage, &place, work(cycle + 1), phase - 1.0, width, haze);
            let last = work(cycle - 1);
            if let Some((gone, up)) = shuttle(is_real(now), is_real(last), phase) {
                // Until the next cycle begins, it is behind the product that it has taken out.
                let rear = self.rear(if phase > 0.5 { now } else { last }, &place, width);
                let at = Vec2::X * (rear + slide(stage) * gone);
                self.pusher(&place, 0, at, up, width, |part| part.haze(haze));
            }
        }
        self.arms(&place, now, phase, width, haze);
    }

    /// Where the rear end of a product is while it stands on the table.
    fn rear(&self, work: Work<'_>, place: &Place, width: f32) -> f32 {
        let parts = (0..RATIO.pow(3))
            .filter_map(|cell| work.piece(cell, self.kits.cubes(width), place.mirrored, self.factory.method));
        let rears = parts.map(|part| home(&part).x - part.half.x);
        rears.reduce(f32::min).unwrap_or(STAND - 0.5 * PRODUCT_FILL as f32)
    }

    /// What moves a product whose rear end is at `rear`, along the flow and across it. It is `up` on the table, or below it.
    #[allow(clippy::too_many_arguments)]
    fn pusher(
        &mut self,
        place: &Place,
        number: u32,
        rear: Vec2,
        up: f32,
        width: f32,
        veil: impl Fn(Instance) -> Instance,
    ) {
        let grown = self.eye.least.emergence(width);
        if up <= 0.0 || grown <= 0.0 {
            return;
        }
        // Deep enough for nobody to see it through a gap.
        const DEEP: f32 = 0.03;
        let sunk = Vec3::NEG_Y * (PUSHER.y + DEEP) * (1.0 - up);
        let pose = Affine3A::from_scale_rotation_translation(
            Vec3::splat(grown),
            glam::Quat::IDENTITY,
            Vec3::new(rear.x, TABLE, rear.y) + sunk,
        );
        self.out.draw(self.kits.fixtures.pusher, veil(place.instance(slot::PUSHERS + number, pose)));
    }

    /// Behind the last stage with arms there are rows of ready-made microblocks that move up as they are used, and at
    /// the far end the works that make them.
    fn stock(&mut self, place: Place, stretch: f32, feeders: f32, cycles: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let factory = self.factory;
        for hatch in 0..RATIO * RATIO {
            let bay = place.feeder(hatch).flattened(stretch);
            let row = Row { hatch, bay, near: self.eye.least.dissolution(feeders), feeders };
            self.shutter(&row);
            self.bays(&row);
            let made = factory.feeder(hatch, cycles);
            let blocks = |block| factory.feeder_work(hatch, work, block, place.mirrored);
            if row.near < 1.0 {
                self.blocks(&row, made, &blocks);
            }
            if place.mirrored {
                continue;
            }
            // What the works make now will be needed when the whole row has moved up.
            let haze = self.veiled(&row, WORKS_AT);
            if haze >= 1.0 {
                self.rest(&row.bay, WORKS_AT);
            } else {
                let place = Place { number: bay.number.wrapping_add(WORKS_NUMBER), ..row.bay(WORKS_AT) };
                self.in_works(|works, first| works.chamber(first, place, haze, made + QUEUED, &blocks));
            }
        }
    }

    /// How far things `depth` bays into the stockroom are lost in haze: those far to the left of the eye, and those too
    /// small to be seen well.
    fn veiled(&self, row: &Row, depth: f32) -> f32 {
        if depth <= 0.0 {
            return row.near;
        }
        let bay = row.bay(depth);
        let away = -bay.at.x / bay.axes().x;
        let small = self
            .eye
            .least
            .dissolution(self.eye.pixels(bay.at, bay.scale) / (1.0 + 0.25 * depth.min(away.max(0.0))));
        row.near.max(small.max(ramp(STOCK_FADE[0], STOCK_FADE[1], away)) * ramp(0.0, 1.0, depth))
    }

    /// What closes off the space behind the hatches while they are too small for anyone to see behind them. It rolls up
    /// as they come nearer.
    fn shutter(&mut self, row: &Row) {
        let shut = 1.0 - self.eye.least.depth(row.feeders);
        if shut > 0.0 {
            let rolled = Affine3A::from_scale_rotation_translation(
                Vec3::new(1.0, shut, 1.0),
                glam::Quat::IDENTITY,
                Vec3::Y * 0.5 * HEIGHT * (1.0 - shut),
            );
            self.out.draw(self.kits.fixtures.shutter, row.bay.instance(slot::SHUTTER, rolled).haze(1.0));
        }
    }

    /// From where to where a row can be seen, or throws shadows into the picture: how far behind the first bay, in bays.
    fn stretch_in_view(&self, row: &Row) -> [f32; 2] {
        let Place { at, .. } = row.bay;
        let long = row.bay.axes().x;
        let half = 0.5 * DEPTH * row.bay.scale;
        let [left, right] = self.eye.reach([at.z + half, at.z - half]);
        let shade = self.eye.shade.x.abs();
        let ends = [left - shade, right + shade].map(|x| (at.x - x) / long);
        [ends[0].min(ends[1]) - 0.5, ends[0].max(ends[1]) + 0.5]
    }

    /// How much of a bay `depth` bays into a row has to be drawn. A row is long, and little of it may be in the picture.
    fn sight(&self, row: &Row, depth: f32) -> Sight {
        // Two lanes of blocks stand on a table that is wider than the bay.
        const LANES: Vec3 = Vec3::new(1.6, 1.0, 1.7);
        let bay = row.bay(depth);
        let (center, half) = bay.bounds(-0.5);
        let half = half * LANES;
        if self.eye.sees_box(center, half) {
            return Sight::Seen;
        }
        let width = self.eye.pixels(bay.at, bay.scale);
        match self.eye.sees_shade_of_box(center, half) {
            true if width > CASTS => Sight::Seen,
            true if width > SHADES => Sight::Shades,
            _ => Sight::Nothing,
        }
    }

    /// The room that a row of blocks stands in.
    fn bays(&mut self, row: &Row) {
        let fixtures = &self.kits.fixtures;
        // At the end of the recycler's rows is a room in which blocks are sent on.
        let bays = STOCK_BAYS + usize::from(row.bay.mirrored);
        let seen = self.stretch_in_view(row);
        // Nobody can tell blurred rooms from plain shade a little before they are all haze.
        let lost = 1.0 - 0.25 * self.blur;
        for depth in 0..bays {
            let at = depth as f32;
            // Behind us, however far.
            if at < seen[0] {
                continue;
            }
            let haze = self.veiled(row, at);
            if haze >= lost && depth > 0 {
                self.rest(&row.bay, at);
                break;
            }
            if at > seen[1] {
                break;
            }
            let sight = self.sight(row, at);
            if sight == Sight::Nothing {
                continue;
            }
            let number = row.bay.number.wrapping_add(10 * depth as u32);
            let bay = Place { number, ..row.bay(at) };
            let veil = |part: Instance| part.haze(haze);
            // The rows run through from bay to bay, so the tables do too, and they are wide enough for two.
            let size = Vec3::new(1.0 / 0.67, 1.0, 1.62);
            let table = Affine3A::from_translation(Vec3::X * 0.5 * (1.0 - size.x)) * Affine3A::from_scale(size);
            if self.blur > 0.0 {
                // What stands upright blurs; what runs along with us does not.
                let [post, rail] = fixtures.passed;
                self.out.draw(rail, veil(bay.frame()));
                for (side, slot) in [(-1.0, slot::SHUTTER), (1.0, slot::LEDGE)] {
                    let thin = 1.0 - 0.9 * self.blur;
                    let at = Vec3::X * side * 0.5 * (1.0 - machines::BEAM * thin);
                    let pose = Affine3A::from_translation(at) * Affine3A::from_scale(Vec3::new(thin, 1.0, 1.0));
                    self.out.draw(post, veil(bay.instance(slot, pose)));
                }
            } else {
                self.out.draw(fixtures.frame, bay.frame().haze(if depth == 0 { 0.0 } else { haze }));
            }
            let room = veil(bay.instance(slot::SHELL, Affine3A::IDENTITY));
            let is_far = self.eye.pixels(bay.at, bay.scale) < machines::AFAR;
            let shell = if self.blur == 0.0 {
                fixtures.shell[1]
            } else {
                [fixtures.bare, fixtures.afar[0]][usize::from(is_far)]
            };
            self.out.draw(shell, room);
            if self.blur > 0.0 && self.blur < 0.9 {
                // The stripes on its wall get thinner until nothing is left of them.
                let thin = Vec3::new(1.0 - self.blur / 0.9, 1.0, 1.0);
                for [low, high] in machines::stripes() {
                    let size = (high - low) * thin + Vec3::Z * 0.001;
                    let pose =
                        Affine3A::from_scale_rotation_translation(size, glam::Quat::IDENTITY, 0.5 * (low + high));
                    let stripe = veil(bay.instance(slot::SHELL, pose)).paint(Paint::Frame);
                    self.out.draw(fixtures.front, stripe);
                }
            }
            if sight == Sight::Seen {
                let shape = if is_far { fixtures.afar[1] } else { fixtures.table };
                self.out.draw(shape, veil(bay.instance(slot::TABLE, table)));
            }
        }
        if row.near < 1.0 {
            let ledge = Affine3A::from_translation(Vec3::new(0.5, TABLE, 0.0));
            self.out.draw(fixtures.ledge, row.bay.instance(slot::LEDGE, ledge).haze(row.near));
        }
    }

    /// The blocks in a row, of which `made` have been handed on.
    fn blocks(&mut self, row: &Row, made: f64, blocks: &dyn Fn(i64) -> Work<'w>) {
        let bay = row.bay;
        let width = self.eye.pixels(bay.at, bay.scale);
        let cubes = self.cubes(self.stages - 1, width, bay.mirrored);
        // Where a block's middle is along the row, and how far it has dissolved.
        let look = |painter: &Self, x: f32| painter.veiled(row, (-x).max(0.0));
        // The moving row: blocks stand in the order in which they will be needed, and all of it moves up at once.
        let (delivered, phase) = split_cycles(made);
        let seen = self.stretch_in_view(row);
        let first = ((seen[0] - 1.0) / QUEUE).max(0.0) as i64;
        let long = long(self.blur);
        let kind = self.latches.fitted(bay.number.wrapping_add(WORKS_NUMBER)).filter(|_| !bay.mirrored);
        for turn in first.. {
            let x = if bay.mirrored {
                Some(in_row(turn as f32, phase)).filter(|x| *x >= -WORKS_AT - 0.5)
            } else {
                from_works(made, delivered + turn)
            };
            let Some(x) = x else { break }; // Still in the works, or on its way out of the recycler.
            if x < -seen[1] - 1.0 {
                break;
            }
            if self.sight(row, (-x).max(0.0)) != Sight::Seen {
                continue;
            }
            let haze = look(self, x);
            let number = delivered + turn;
            let block = blocks(number);
            let Some(whole) = block.lump(cubes) else { continue };
            if haze >= 1.0 {
                continue;
            }
            let from_works = x + WORKS_AT - EXIT_AT as f32;
            // Its pieces have just been pressed together there.
            let fresh = if bay.mirrored { 0.0 } else { 1.0 - ramp(0.0, 1.5, from_works) };
            let failed =
                if bay.mirrored { check::pushed(check::is_worn(self.worn, number), turn, phase) } else { 0.0 };
            if failed == 1.0 && !check::is_underway(turn) {
                continue; // It has joined the queue.
            }
            let lane = lane(x, bay.mirrored, failed);
            let count = number.rem_euclid(RATIO.pow(3) as i64) as u32;
            let bay = Place { number: bay.number.wrapping_add(10 * (1 + count / 4)), ..bay };
            let put = |painter: &mut Self, slot: u32, lane: f32| {
                let shift = Vec3::new(x - STAND, 0.0, lane);
                let pose = Affine3A::from_translation(ProductKit::STAND + shift)
                    * Affine3A::from_scale(Vec3::new(long, 1.0, 1.0))
                    * whole.home;
                let seams = (1.0 + (Instance::BOLD - 1.0) * fresh) * (1.0 - painter.blur);
                painter
                    .fitted(kind, &whole, |change| row.bay.instance(slot, pose * change).seams(seams).haze(haze));
            };
            put(self, slot::PARTS + count, lane);
            // Behind each goes a pusher. When its block is as good as handed on, it lets go, and is above the table still.
            let rear = home(&whole) - Vec3::X * whole.half.x + Vec3::new(x - STAND, 0.0, lane.min(0.0));
            let (at, up) = if turn == 0 { let_go(rear.x) } else { (rear.x, 1.0) };
            let up = up * (1.0 - self.blur) * (1.0 - failed);
            self.pusher(&bay, count % 4, Vec2::new(at, rear.z), up, width, |part| part.haze(haze));
        }
        if bay.mirrored {
            for (number, x) in check::waiting(self.worn, made, -seen[0]) {
                let haze = look(self, x);
                if x < (-WORKS_AT - 0.5).max(-seen[1] - 1.0) || haze >= 1.0 {
                    break;
                }
                let Some(whole) = blocks(number).lump(cubes) else { continue };
                let count = number.div_euclid(check::FAILS).rem_euclid(28) as u32;
                let pose = Affine3A::from_translation(ProductKit::STAND + Vec3::new(x - STAND, 0.0, LANE))
                    * Affine3A::from_scale(Vec3::new(long, 1.0, 1.0))
                    * whole.home;
                let seams = 1.0 - self.blur;
                whole.draw(self.out, row.bay.instance(slot::ARMS + count, pose).seams(seams).haze(haze));
            }
            // The gate is as wide as the block that passes it.
            let half =
                blocks(delivered + check::BEHIND).lump(cubes).map_or(self.half * RATIO as f32, |block| block.half);
            return self.check(row, delivered, phase, half);
        }
        // The reserves: some of every kind.
        let half = self.half;
        for turn in 0..RESERVES {
            let x = -0.5 - (turn as f32 + 0.5) * QUEUE;
            let haze = look(self, x);
            if haze >= 1.0 {
                break;
            }
            let paint = STOCK[(row.hatch * 5 + turn * 3) % STOCK.len()];
            let Some(whole) = (Work::Cube { half, paint, parts: Parts::Mixed }).lump(cubes) else { continue };
            let shift = Vec3::new(x - STAND, 0.0, LANE);
            let pose = Affine3A::from_translation(ProductKit::STAND + shift) * whole.home;
            whole.draw(self.out, bay.instance(slot::ARMS + turn as u32, pose).haze(haze));
        }
    }

    /// The way out of the outermost chamber. Dust must not get in, so the sleeve is sealed to the wall and shut before the
    /// door opens, and only opens again behind a door that is shut.
    fn exit(&mut self, place: &Place, cycles: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let (cycle, phase) = split_cycles(cycles);
        let (leaving, left) = (is_real(work(cycle)), is_real(work(cycle - 1)));
        // On a line there is always something passing.
        let on_line = self.factory.method == Method::Line;
        // How far something is that begins before a product leaves, and is undone after it has left.
        let around = |before: [f32; 2], after: [f32; 2]| {
            let begun = if leaving { ramp(before[0], before[1], phase) } else { 0.0 };
            let undone = if left { 1.0 - ramp(after[0], after[1], phase) } else { 0.0 };
            if on_line { 1.0 } else { begun.max(undone) }
        };
        let open = around(DOOR[0], DOOR[1]);
        let [long, shut] = [around(SLEEVE[0], SLEEVE[1]), around(LID[0], LID[1])];

        let place = Place { number: place.number.wrapping_add(EXIT_NUMBER), ..*place };
        let fixtures = &self.kits.fixtures;
        self.out.draw(fixtures.end_wall, place.instance(gate::WALL, Affine3A::IDENTITY));
        for (n, side) in [(0, 1.0), (1, -1.0)] {
            // The other half is the same, turned about the middle of the way out.
            let turned = Affine3A::from_translation(Vec3::new(0.5 * (END_WALL[0] + END_WALL[1]), PORT_AT, 0.0))
                * Affine3A::from_rotation_x(if side < 0.0 { std::f32::consts::PI } else { 0.0 })
                * Affine3A::from_translation(Vec3::new(-0.5 * (END_WALL[0] + END_WALL[1]), -PORT_AT, 0.0));
            let aside = Affine3A::from_translation(Vec3::Z * side * (PORT[1] + 0.002) * open);
            self.out.draw(fixtures.door, place.instance(gate::DOOR + n, aside * turned));
        }

        let at = |x: f32| Vec3::new(x, PORT_AT, 0.0);
        let spacing = (FOLDED + (UNFOLDED - FOLDED) * long) / (HOOPS - 1) as f32;
        let hoop = |number: usize| END_WALL[2] + 0.006 + number as f32 * spacing;
        let [ring, cloth, lid] = fixtures.sleeve;
        for number in 0..HOOPS {
            let ring_at = Affine3A::from_translation(at(hoop(number)));
            self.out.draw(ring, place.instance(gate::RINGS + number as u32, ring_at));
            if number > 0 {
                let middle = Affine3A::from_translation(at(hoop(number) - 0.5 * spacing));
                let pose = middle * Affine3A::from_scale(Vec3::new(spacing, 1.0, 1.0));
                self.out.draw(cloth, place.instance(gate::CLOTH + number as u32, pose));
            }
        }
        // It rolls up to its upper edge.
        if shut > 0.0 && !on_line {
            let rolled = Vec3::new(hoop(HOOPS - 1), PORT_AT + PORT[0] * (1.0 - shut), 0.0);
            let pose = Affine3A::from_translation(rolled) * Affine3A::from_scale(Vec3::new(1.0, shut, 1.0));
            self.out.draw(lid, place.instance(gate::LID, pose));
        }
    }

    /// What stands behind the factory: a cooler, and filters that catch carbon from the air.
    fn outside(&mut self, place: &Place, moment: &Moment) {
        /// It is behind the wall that we fly into. At this magnification, it is out of the picture, but for the plate.
        const GONE: [f64; 2] = [3.6, 4.6];
        /// Turns a second, in real time.
        const TURNS: f64 = 1.5;
        let fade = ramp(GONE[0] as f32, GONE[1] as f32, moment.zoom as f32);
        if fade >= 1.0 {
            return;
        }
        let outside = Place { number: place.number.wrapping_add(EXIT_NUMBER), ..*place };
        let [all, fan] = self.kits.fixtures.outside;
        self.out.draw(all, outside.instance(gate::OUTSIDE, Affine3A::IDENTITY).fade(fade));
        let seconds = moment.time * apm_core::Factory::demo().stage(0).period;
        let turned = std::f64::consts::TAU * (seconds * TURNS).rem_euclid(1.0);
        for (n, at) in (1..).zip(FANS) {
            // Neighbours turn opposite ways.
            let way = if n % 2 == 1 { 1.0 } else { -1.0 };
            let pose = Affine3A::from_rotation_translation(Quat::from_rotation_z(way * turned as f32), at);
            self.out.draw(fan, outside.instance(gate::OUTSIDE + n, pose).fade(fade));
        }
    }

    /// The receiving area, between two machines or in front of one.
    fn dock(&mut self, place: &Place) {
        let at = Affine3A::from_translation(Vec3::X * (DOCKED - 0.5 * machines::DOCK));
        let outside = Place { number: place.number.wrapping_add(EXIT_NUMBER), ..*place };
        self.out.draw(self.kits.fixtures.dock, outside.instance(gate::DOCK, at));
    }

    /// The platform on the dock, and the product on it.
    fn delivery(&mut self, place: &Place, moment: &Moment, work: &dyn Fn(i64) -> Work<'w>) {
        let cycles = moment.cycles;
        let (cycle, phase) = split_cycles(cycles);
        let left = is_real(work(cycle - 1));
        let outside = Place { number: place.number.wrapping_add(EXIT_NUMBER), ..*place };
        if self.factory.method == Method::Line {
            return self.leaving(place, cycles, work);
        }
        // Once the sleeve is out of the way, the last product leaves, unless nobody has come for it.
        let stands = left && cycle > moment.collected;
        let away = if stands { linstep(AWAY[0], AWAY[1], phase) } else { 0.0 };
        let (car, platform, fade) = way_out(away);
        // Whichever machine built it, it drives off the same way: forwards.
        let car = if place.mirrored { car * MIRROR } else { car };
        let deck = Vec3::new(DOCKED, TABLE, platform);
        let slab = Affine3A::from_scale_rotation_translation(2.0 * PLATFORM, Quat::IDENTITY, deck);
        self.out.draw(self.kits.mill.slab, outside.instance(gate::PLATFORM, slab).paint(Paint::Slate));
        if stands && fade < 1.0 {
            for cell in 0..RATIO.pow(3) {
                let Some(part) = work(cycle - 1).part(cell, self.kits.cubes[0], place.mirrored) else { continue };
                let gone = Vec3::X * slide(0) + car;
                let pose = Affine3A::from_translation(ProductKit::STAND + gone) * part.home;
                part.rolled(gone)
                    .draw(self.out, place.instance(slot::PARTS + cell as u32, pose).seams(0.0).fade(fade));
            }
        }
    }

    /// The product so far, plus the parts on their way to it.
    fn parts(&mut self, stage: i32, place: &Place, work: Work<'_>, phase: f32, width: f32, haze: f32) {
        if !is_real(work) {
            return;
        }
        let (factory, cubes) = (self.factory, self.cubes(stage, width, place.mirrored));
        let gone = Vec3::X * slide(stage) * ramp(EXIT[0], EXIT[1], phase);
        // Once everything is bonded, the outermost product's joints are no longer visible.
        let bonded = if stage == 0 { ramp(EXIT[0] - 0.02, EXIT[1] - 0.02, phase) } else { 0.0 };
        for task in &factory.schedule.tasks {
            let waited = phase - factory.schedule.presented(task);
            if waited < 0.0 {
                continue;
            }
            let placed = phase - task.place;
            let Some(part) = work.part(task.cell, cubes, place.mirrored) else { continue };
            let part = if placed >= 0.0 { part.rolled(gone) } else { part };
            let (shift, tipped, size) = if placed >= 0.0 {
                (gone, 0.0, 1.0)
            } else if let Some(carried) = factory.work(task, Some(&part), phase).part {
                (
                    carried,
                    joint::tipped(carried, part.half.x),
                    self.eye.least.emergence(width).max(ramp(
                        task.pick,
                        0.7 * task.pick + 0.3 * task.place,
                        phase,
                    )),
                )
            } else if width > self.eye.least.joints {
                (waiting(task.hatch, &part) - home(&part), 0.0, self.eye.least.emergence(width))
            } else {
                continue;
            };
            // Bonds light up as the surfaces meet, but not when they part.
            let bonding = if place.mirrored { 0.0 } else { 1.0 };
            let glow = bonding * linstep(-0.004, 0.0, placed) * (1.0 - linstep(0.0, GLOW, placed));
            let handling = Handling { shift, tipped, size, waited, placed, glow, bonded, locked: locked(phase) };
            self.part(stage, place, work, (task.cell, part), handling, width, haze);
        }
    }

    /// Draws a part that a chamber is working on.
    #[allow(clippy::too_many_arguments)]
    fn part(
        &mut self,
        stage: i32,
        place: &Place,
        work: Work<'_>,
        (cell, part): (usize, Part),
        Handling { shift, tipped, size, waited, placed, glow, bonded, locked }: Handling,
        width: f32,
        haze: f32,
    ) {
        // A part fresh from its feeder still looks the way it did there.
        let fresh = 1.0 - ramp(0.0, 0.03, waited);
        let feeders = width / RATIO as f32;
        let joints = if stage + 1 == self.stages { 1.0 } else { Instance::BOLD };
        let size = if feeders < self.eye.least.hull { size * (1.0 - fresh) } else { size };
        // In chambers too small for that to be seen, things grow and shrink where they are held.
        let hold = part.center + part.grip;
        let foot = Affine3A::from_translation(part.center.with_y(part.center.y - part.half.y));
        let carried = Affine3A::from_translation(ProductKit::STAND + shift)
            * foot
            * Affine3A::from_rotation_z(tipped)
            * foot.inverse()
            * Affine3A::from_translation(hold)
            * Affine3A::from_scale(Vec3::splat(size.max(1e-3)))
            * Affine3A::from_translation(-hold);
        let trimmed = self.latch(stage, place, (cell, &part), carried, placed, haze);
        let haze = haze.max(fresh * self.eye.least.dissolution(feeders));
        let kind = self.latches.fitted(maker(place, cell)).filter(|_| self.is_works);
        let method = self.factory.method;
        let mut show = |part: &Part, share: f32| {
            let within = Affine3A::from_translation(hold)
                * Affine3A::from_scale(Vec3::splat(share))
                * Affine3A::from_translation(-hold);
            self.fitted(kind, part, |change| {
                place
                    .instance(slot::PARTS + cell as u32, carried * trimmed * within * part.home * change)
                    .haze(haze)
                    .glow(0.55 * glow * glow)
                    .seams((1.0 - bonded) * (1.0 + (joints - 1.0) * fresh))
            });
        };
        // First the smooth surface grows inside the blocks, until it is all around them, and then they shrink.
        let smooth = work.settled(cell, place.mirrored, method).filter(|_| placed > 0.0);
        let flat = if smooth.is_some() { 1.0 - ramp(SMOOTHING, 2.0 * SMOOTHING, placed) } else { 1.0 };
        if let Some(smooth) = smooth {
            show(&smooth, ramp(0.0, SMOOTHING, placed).max(1e-3));
        }
        if flat > 0.0 {
            show(&part, flat.max(1e-3));
        }
        if let Some(kit) = work.kit(cell, place.mirrored, self.factory.method).filter(|_| locked > 0.0) {
            self.locks(place, cell, kit, carried * trimmed * part.home, locked, haze);
        }
    }

    fn arms(&mut self, place: &Place, work: Work<'_>, phase: f32, width: f32, haze: f32) {
        let (factory, cubes) = (self.factory, self.kits.cubes(width));
        // In the tiniest chambers only the long links are visible at all.
        let tiny = width < self.eye.least.joints;
        let kit = self.kits.arm(width);
        let [upper, fore] = if tiny { self.kits.sticks } else { [kit.upper, kit.fore] };
        let small = Affine3A::from_scale(Vec3::splat(self.eye.least.emergence(width).max(1e-3)));
        // Between products, arms wait where the next one will need them.
        let phase = if is_real(work) { phase } else { 0.0 };
        for (arm, mount) in factory.mounts.iter().enumerate() {
            let part = |cell: usize| work.part(cell, cubes, place.mirrored);
            let pose = mount.solve(factory.wrist(arm, part, phase));
            let pieces = [
                (upper, pose.upper),
                (fore, pose.fore),
                (kit.turret, pose.turret * small),
                (kit.hand, pose.hand * small),
                (kit.foot, pose.foot * small),
            ];
            for (number, (mesh, pose)) in pieces.into_iter().take(if tiny { 2 } else { 5 }).enumerate() {
                let slot = slot::ARMS + (pieces.len() * arm + number) as u32;
                self.out.draw(mesh, place.instance(slot, pose).haze(haze));
            }
        }
    }
}

impl Factory {
    /// Where the wrist of `arm` is, given the parts there are to place.
    fn wrist(&self, arm: usize, part: impl Fn(usize) -> Option<Part>, phase: f32) -> Vec3 {
        let (task, phase) = self.schedule.latest(arm, phase).expect("every arm has something to do");
        self.work(task, part(task.cell).as_ref(), phase).wrist
    }

    /// What the arm in charge of `task` is doing.
    fn work(&self, task: &Task, part: Option<&Part>, phase: f32) -> Carry {
        let load = |part: &Part| Load {
            from: waiting(task.hatch, part),
            to: home(part),
            grip: part.grip,
            height: 2.0 * part.half.y,
        };
        let mut carry = self.mounts[task.arm].work(task, part.map(load), phase);
        // Two loads half a hatch wide can meet as the wrist turns.
        // Halve the sideways travel until the back edge clears the trays.
        if let (Some(part), Some(shift)) = (part, &mut carry.part) {
            let at = home(part) + *shift;
            let limit = DEPTH / (4. * RATIO as f32);
            let wide = ramp(0.9 * limit, limit, part.half.z);
            let out = ramp(-0.21, -0.05, at.x);
            let aside = (waiting(task.hatch, part).z - at.z) * wide * (1. - out) * 0.5;
            shift.z += aside;
            carry.wrist.z += aside;
        }
        carry
    }
}

/// Centre of a part in the finished product.
fn home(part: &Part) -> Vec3 {
    ProductKit::STAND + part.center
}

/// Centre of a part waiting on the ledge outside its hatch: exactly where its feeder left it.
fn waiting(hatch: usize, part: &Part) -> Vec3 {
    let shrink = 1.0 / RATIO as f32;
    let standing = Vec3::new((STAND + SLIDE) * shrink, TABLE * shrink + part.half.y, 0.0);
    feeder_center(hatch) + standing + part.aside
}

pub mod check;
#[cfg(test)]
mod clearance;
mod fitted;
pub(crate) mod jacket;
pub mod joint;
pub mod latch;
mod line;
pub mod mills;
pub mod oven;
mod route;
mod stands;

pub use route::Route;
use stands::locked;

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    const OUTERMOST: Place =
        Place { at: Vec3::ZERO, scale: 1.0, mirrored: false, stretch: 1.0, number: 0, is_behind: false, floor: 0 };

    /// One can walk around the factory, and nothing in view may be left out from any side.
    #[test]
    fn what_can_be_seen_is_not_left_out_wherever_one_stands() {
        // Numbers that fill the space evenly, always the same.
        let even = |n: usize, of: u32| (0.5 + n as f64 * f64::from(of).sqrt()).fract() as f32;
        for n in 0..400 {
            let (yaw, pitch) = (TAU * even(n, 2), 2.6 * even(n, 3) - 1.3);
            let forward = Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
            let eye = Eye::new(&Camera::looking(forward, 0.7, 1.0), 1.6, 1080.0, 1.0);
            let (center, half) =
                (Vec3::new(even(n, 5), 0.0, 2.0 * even(n, 7)) * 6.0 - 3.0, Vec3::new(9.0, 0.6, 0.5));
            let depths = [center.z + half.z, center.z - half.z];
            let [left, right] = eye.reach(depths);
            for k in 0..300 {
                let share = Vec3::new(even(k, 11), even(k, 13), even(k, 17));
                let point = center + half * (2.0 * share - 1.0);
                let seen = Vec3::from(eye.axes.transpose() * glam::Vec3A::from(point));
                let limits = eye.tan_half * seen.z;
                if seen.z > 0.0 && seen.x.abs() < limits.x && seen.y.abs() < limits.y {
                    let spare = 1e-3 * (1.0 + point.x.abs());
                    assert!(
                        (left - spare..=right + spare).contains(&point.x),
                        "{point} from {forward}: {left} to {right}"
                    );
                    assert!(eye.sees_long_box(center, half), "the box around {point} from {forward}");
                }
            }
        }
    }

    /// Outlines are drawn between things whose tags differ by more than the picture's detail buffer rounds away.
    #[test]
    fn things_that_touch_have_tags_that_differ_visibly() {
        let identity = |place: &Place, slot: u32| {
            (place.instance(slot, Affine3A::IDENTITY).paint >> 8) as f32 / (1 << 24) as f32
        };
        let distinct = |a: f32, b: f32| (a - b).abs() > 0.018;
        let parts: Vec<f32> = (0..27).map(|cell| identity(&OUTERMOST, slot::PARTS + cell)).collect();
        for (i, a) in parts.iter().enumerate() {
            assert!(parts[i + 1..].iter().all(|b| distinct(*a, *b)), "part {i}");
        }
        let feeders = |places: &[Place]| -> Vec<Place> {
            places.iter().flat_map(|place| (0..9).map(|hatch| place.feeder(hatch))).collect()
        };
        let chambers = feeders(&feeders(&[OUTERMOST]));
        for (i, a) in chambers.iter().enumerate() {
            for b in &chambers[i + 1..] {
                let apart = (a.at - b.at).abs() / a.scale / Vec3::new(1.0, HEIGHT, DEPTH);
                if apart.element_sum() < 1.01 {
                    assert!(distinct(identity(a, slot::FRAME), identity(b, slot::FRAME)), "{a:?} and {b:?}");
                }
            }
        }
    }

    #[test]
    fn the_hero_path_converges_on_the_limit() {
        let mut place = OUTERMOST;
        for _ in 0..12 {
            place = place.feeder(HERO);
        }
        assert!(place.at.distance(LIMIT) < 1e-4, "{:?}", place.at);
    }

    #[test]
    fn boxes_beyond_an_edge_of_the_picture_are_skipped() {
        let eye = Eye {
            axes: Mat3A::from_cols(glam::Vec3A::X, glam::Vec3A::Y, glam::Vec3A::NEG_Z),
            tan_half: Vec2::new(1.0, 0.5),
            height: 100.0,
            shade: Vec3::NEG_Y,
            least: Least::new(1.0),
        };
        let half = Vec3::splat(0.5);
        assert!(eye.sees_box(Vec3::new(0.0, 0.0, -5.0), half));
        assert!(eye.sees_box(Vec3::new(5.9, 0.0, -5.0), half), "one corner is in view");
        assert!(!eye.sees_box(Vec3::new(6.1, 0.0, -5.0), half));
        assert!(!eye.sees_box(Vec3::new(0.0, 3.3, -5.0), half));
        assert!(!eye.sees_box(Vec3::new(0.0, 0.0, 5.0), half), "behind the eye");
        assert!(eye.sees_shade_of_box(Vec3::new(0.0, 3.3, -5.0), half), "above, so its shadow is in view");
        assert!(!eye.sees_shade_of_box(Vec3::new(0.0, -3.3, -5.0), half), "below");
    }

    #[test]
    fn every_hatch_and_seat_is_within_reach() {
        let factory = Factory::default();
        let half = Vec3::new(0.10, 0.05, 0.045);
        for task in &factory.schedule.tasks {
            let part = cube_part(half, task.cell);
            let mount = &factory.mounts[task.arm];
            for step in 0..=20 {
                let phase = task.start + (task.end - task.start) * step as f32 / 20.001;
                let wrist = factory.work(task, Some(&part), phase).wrist;
                let solved = Vec3::from(mount.solve(wrist).hand.translation);
                assert!(solved.distance(wrist) < 2e-3, "arm {} falls short at {phase}: {wrist}", task.arm);
            }
        }
    }

    /// A part of `work`, without real meshes.
    pub(super) fn part_of(work: Work<'_>, cell: usize, mirrored: bool) -> Option<Part> {
        work.part(cell, Cubes::NONE, mirrored)
    }

    fn cube_part(half: Vec3, cell: usize) -> Part {
        part_of(Work::Cube { half, paint: Paint::Frame, parts: Parts::Alike }, cell, false).unwrap()
    }

    #[test]
    fn blocks_go_from_the_works_to_the_hatch_without_a_jump() {
        const STEPS: i32 = 110_000;
        let at = |step: i32| QUEUED * f64::from(step) / f64::from(STEPS);
        // Block 9 leaves the works, and is handed on when ten have been made.
        let start = 10.0 - QUEUED;
        let way: Vec<f32> = (1..STEPS).filter_map(|step| from_works(start + at(step), 9)).collect();
        assert_eq!(way.len() as i32, STEPS - 1);
        assert!((way[0] - (line::center(1.0) - WORKS_AT)).abs() < 2e-3, "leaves the works at {}", way[0]);
        assert!((way[way.len() - 1] - EXIT_AT as f32).abs() < 2e-3, "is handed on at {}", way[way.len() - 1]);
        assert!(
            way.windows(2).all(|x| (-1e-5..3e-3).contains(&(x[1] - x[0]))),
            "it only ever moves up, and steadily"
        );
    }

    #[test]
    fn pushers_sink_into_the_table_and_not_beside_it() {
        // The table ends at the hatch.
        let inside = |rear: f32| rear < 0.5 - PUSHER.x;
        let half = 0.5 * PRODUCT_FILL as f32;
        for phase in (0..=1000).map(|step| step as f32 / 1000.0) {
            if let Some((gone, up)) = shuttle(true, true, phase) {
                assert!(up == 1.0 || inside(STAND - half + SLIDE * gone), "the shuttle sinks outside at {phase}");
            }
            // The blocks of a car are as long as blocks get.
            let rear = in_row(0.0, phase) - half;
            let (at, up) = let_go(rear);
            assert!(at <= rear && (up == 1.0 || inside(at)), "a pusher sinks outside at {phase}");
            let next = in_row(1.0, phase) + half;
            assert!(up == 0.0 || next < at - PUSHER.x, "a pusher is in the way of the next block at {phase}");
        }
    }

    /// Those that come from the works must not run into the end of the row, nor the row into the first, which waits until an
    /// arm fetches it.
    #[test]
    fn blocks_in_a_row_never_run_into_each_other() {
        let long = PRODUCT_FILL as f32;
        for step in 0..5000 {
            let made = 100.0 + f64::from(step) * 0.000_2 * 3.0;
            let (delivered, _) = split_cycles(made);
            let at = |block: i64| {
                let phases = (made + QUEUED - block as f64) as f32;
                from_works(made, block).unwrap_or(line::center(phases) - WORKS_AT)
            };
            for block in delivered..delivered + 52 {
                let apart = at(block) - at(block + 1);
                assert!(apart > long, "{block} and the next are {apart} apart at {made}");
            }
        }
        let schedule = Factory::new(Method::Arms).schedule;
        for task in &schedule.tasks {
            let waits = (task.pick - schedule.presented(task)) * RATIO as f32;
            assert!(waits < MOVES_UP[0], "the block for cell {} waits for {waits}", task.cell);
        }
    }

    /// Two machines that take turns share the dock without getting into each other's way, over and over again.
    #[test]
    fn two_machines_take_turns_at_the_dock() {
        // From where the sleeve begins to unfold until the dock is free again.
        let needs_dock = |cycles: f64| cycles > f64::from(SLEEVE[0][0]);
        let has_product_outside = |cycles: f64| cycles > f64::from(EXIT[0]);
        for turn in (0..4000).map(|step| f64::from(step) * 1e-3) {
            let [one, other] = [swinging(turn), swinging(turn + 1.0)];
            assert!(!(needs_dock(one) && has_product_outside(other)), "{one} and {other}");
            assert!(!(needs_dock(one) && needs_dock(other)), "{one} and {other}");
        }
    }

    /// Where a machine turns around, nothing is under way: neither in its smallest chambers, nor on the dock.
    #[test]
    fn machines_turn_around_while_nothing_moves() {
        let begins = Factory::default().schedule().beginning(apm_core::Factory::demo().stages);
        assert!((-0.02..0.0).contains(&(SWING[0] - begins)), "blocks are on their way from {begins} on");
        let model = apm_core::Factory::demo();
        let told = -model.fill_time() / model.stage(0).period;
        assert!((begins - told).abs() < 1e-3, "they begin at {begins}, not at {told}");
        assert!(SWING[1] > 1.0 + f64::from(AWAY[1]), "a product is on its way");
        for (turn, end) in [(0.0, SWING[0]), (1.0, SWING[1]), (2.0, SWING[0])] {
            assert!((swinging(turn) - end).abs() < 1e-9, "{turn}");
        }
        assert!((swinging(0.3 + turns(0.1)) - swinging(0.3) - 0.1).abs() < 1e-9, "forwards, as fast as its clock");
        assert!((swinging(taking_apart(0.4)) - 0.4).abs() < 1e-9 && taking_apart(0.4) > 1.0, "and backwards");
    }

    /// A car that leaves touches neither the factory nor the recycler, which stands on the other side of the dock.
    #[test]
    fn a_new_car_gets_past_the_recycler() {
        let half = Vec3::new(0.5 * PRODUCT_FILL as f32, 0.0, PORT[1]);
        let walls = [END_WALL[2], 2.0 * DOCKED - END_WALL[2]];
        for step in 0..=200 {
            let (car, platform, fade) = way_out(step as f32 / 200.0);
            let [rear, front] = [DOCKED + car.x - half.x, DOCKED + car.x + half.x];
            let is_between = rear > walls[0] + 0.02 && front < walls[1] - 0.02;
            let is_behind = -car.z - half.z > 0.5 * DEPTH + 0.01;
            assert!(is_between || is_behind || fade == 1.0, "{car} at step {step}");
            // It is on the platform until that stands still.
            assert!(car.x == 0.0 && car.z == platform || platform == -ASIDE || fade == 1.0);
        }
        let (car, platform, fade) = way_out(1.0);
        assert!(car.x > 0.5 && platform.abs() < 1e-6 && fade == 1.0, "{car}, {platform}");
    }

    /// The room outside must never meet the inside of the chamber: the door is only open while the sleeve is sealed, and
    /// the sleeve is long enough for the product.
    #[test]
    fn no_dust_gets_in() {
        let [[sealed, opens], [shut, unsealed]] = [[LID[0][1], DOOR[0][0]], [DOOR[1][1], LID[1][0]]];
        assert!(SLEEVE[0][1] <= opens && sealed <= opens && DOOR[0][1] <= EXIT[0], "the door opens too early");
        assert!(shut <= unsealed && unsealed <= SLEEVE[1][0], "the sleeve opens too early");
        assert!(AWAY[1] <= SLEEVE[0][0] && LID[1][1] <= SLEEVE[1][0], "the sleeve meets a product");
        let half = 0.5 * PRODUCT_FILL as f32;
        let (front, rear) = (DOCKED + half, DOCKED - half);
        let end = END_WALL[2] + 0.006 + UNFOLDED;
        assert!(
            front < end && end < 2.0 * DOCKED - END_WALL[2],
            "the sleeve ends at {end}, the product at {front}"
        );
        assert!(rear > END_WALL[2] + 0.003, "a product at rest is in the way of the door: {rear}");
        // The shuttle is back inside before the door shuts.
        let (gone, _) = shuttle(false, true, DOOR[1][0]).unwrap_or((0.0, 0.0));
        assert!(STAND - half + slide(0) * gone < 0.49, "the door shuts on the shuttle");
    }

    #[test]
    fn a_part_leaves_its_feeder_exactly_where_its_parent_picks_it_up() {
        let outer = OUTERMOST;
        let half = Vec3::new(0.10, 0.05, 0.045);
        for hatch in 0..9 {
            let feeder = outer.feeder(hatch);
            let product_center = ProductKit::STAND + Vec3::new(SLIDE, half.y * 3.0, 0.0);
            let part = cube_part(half, 0);
            assert!(feeder.point(product_center).distance(waiting(hatch, &part)) < 1e-6);
        }
    }
}
