//! Plays the tour and looks for things that run into each other, which no real things do:
//! `clash [size=1280x720] [from=0] [to=…] [step=0.25] [least=60] [deep=3] [list=]`. Needs no graphics.
//!
//! Takes points all over the surface of whatever is at least `least` pixels across, and asks how deep each is inside
//! anything else. Lists every kind of pair that gets deeper into each other than `deep` pixels and a fiftieth of the smaller
//! one, the worst first. Many of these are meant to be: an axle in its bearing, a joint of an arm. So it also says how far
//! the two move against each other in the meantime, in lengths of the smaller one. Whatever moves is suspect.
//!
//! With `list=cube`, it prints every single clash of things with that in their name, and their tags.
//!
//! Atoms are left out, as are blocks of which only one layer is drawn.

use std::collections::HashMap;

use apm_scene::{
    Frame, Instance,
    frame::{ALL_CELLS, MeshAsset, Structure},
    library::Library,
    shot::{Orbit, Viewport},
    story::Director,
};
use apm_tools::{Args, load_library, names::names};
use glam::{Affine3A, Mat3A, Vec3, Vec3A};

/// Points on the surface of each mesh.
const POINTS: usize = 400;
/// How deep something may sit in another, compared to the size of the smaller one.
const SHALLOW: f32 = 0.02;

/// A mesh, ready for asking what is inside.
struct Solid {
    triangles: Vec<[Vec3; 3]>,
    points: Vec<Vec3>,
    center: Vec3,
    half: Vec3,
    /// Half the size of the block that it shows, if some of its 27 parts may be missing.
    block: Option<Vec3>,
}

impl Solid {
    fn new(asset: &MeshAsset) -> Self {
        let at = |index: &u32| Vec3::from(asset.mesh.vertices[*index as usize].position);
        let triangles: Vec<[Vec3; 3]> =
            asset.mesh.indices.as_chunks::<3>().0.iter().map(|three| three.each_ref().map(at)).collect();
        let (min, max) =
            triangles.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(low, high), p| (low.min(*p), high.max(*p)));
        let area = |[a, b, c]: &[Vec3; 3]| (b - a).cross(c - a).length();
        let all: f32 = triangles.iter().map(area).sum();
        let mut points = Vec::with_capacity(POINTS);
        let mut passed = 0.0;
        for triangle in &triangles {
            let [a, b, c] = *triangle;
            passed += area(triangle);
            while (points.len() as f32 + 0.5) * all < passed * POINTS as f32 {
                // Evenly spread, by multiples of two irrational numbers.
                let [u, v] = [0.754_877_7, 0.569_840_3].map(|step| (points.len() as f32 * step).fract());
                let [u, v] = if u + v > 1.0 { [1.0 - u, 1.0 - v] } else { [u, v] };
                points.push(a + (b - a) * u + (c - a) * v);
            }
        }
        let block = matches!(asset.structure, Structure::Blocks { .. }).then_some(asset.half);
        Self { triangles, points, center: 0.5 * (min + max), half: 0.5 * (max - min), block }
    }

    /// Whether that part of it is there.
    fn shows(&self, p: Vec3, cells: u32) -> bool {
        self.block.is_none_or(|half| {
            let [i, j, k] =
                ((p / half + 1.0) * 1.5).clamp(Vec3::ZERO, Vec3::splat(2.0)).to_array().map(|x| x as u32);
            cells >> (i + 3 * j + 9 * k) & 1 == 1
        })
    }

    /// How deep a point is inside, if it is, measured where the axes are as long as `scale`.
    fn depth(&self, p: Vec3, scale: Vec3) -> Option<f32> {
        if !((p - self.center).abs().cmplt(self.half).all()) {
            return None;
        }
        // From inside, the surface fills the whole sky.
        let sky: f32 = self
            .triangles
            .iter()
            .map(|triangle| {
                let [a, b, c] = triangle.map(|corner| corner - p);
                let (x, y, z) = (a.length(), b.length(), c.length());
                2.0 * a.dot(b.cross(c)).atan2(x * y * z + a.dot(b) * z + b.dot(c) * x + c.dot(a) * y)
            })
            .sum();
        (sky.abs() > std::f32::consts::TAU).then(|| {
            let from = |triangle: &[Vec3; 3]| to_triangle(triangle.map(|corner| (corner - p) * scale));
            self.triangles.iter().map(from).fold(f32::MAX, f32::min)
        })
    }
}

/// From the origin to a triangle.
fn to_triangle([a, b, c]: [Vec3; 3]) -> f32 {
    let to_edge = |a: Vec3, b: Vec3| {
        let along = b - a;
        (a + along * (-a.dot(along) / along.length_squared().max(1e-30)).clamp(0.0, 1.0)).length()
    };
    let normal = (b - a).cross(c - a);
    let is_above = [(a, b), (b, c), (c, a)].iter().all(|(from, to)| normal.dot((to - from).cross(-*from)) >= 0.0);
    if is_above && normal.length_squared() > 0.0 {
        return (a.dot(normal) / normal.length()).abs();
    }
    to_edge(a, b).min(to_edge(b, c)).min(to_edge(c, a))
}

/// Something in view.
struct Thing<'a> {
    solid: &'a Solid,
    /// Its mesh and its tag.
    name: (usize, u32),
    pose: Affine3A,
    back: Affine3A,
    /// How long its axes are.
    scale: Vec3,
    center: Vec3A,
    radius: f32,
    cells: u32,
}

/// What we look through.
struct Window {
    tan: f32,
    aspect: f32,
    lines: f32,
}

impl Window {
    /// Where something is in the picture, from -1 to 1, if it is in it.
    fn at(&self, seen: Vec3A) -> Option<[f32; 2]> {
        let at = [seen.x / self.aspect, seen.y].map(|x| x / (-seen.z * self.tan));
        (seen.z < 0.0 && at.iter().all(|x| x.abs() < 1.0)).then_some(at)
    }

    /// How large something looks there, pixels.
    fn pixels(&self, length: f32, seen: Vec3A) -> f32 {
        0.5 * length / -seen.z / self.tan * self.lines
    }
}

/// Two things that are in each other.
struct Touch {
    began: Affine3A,
    last: f32,
}

/// The worst of a kind.
#[derive(Default)]
struct Clash {
    pixels: f32,
    depth: f32,
    moved: f32,
    time: f32,
    at: [f32; 2],
    moments: usize,
    span: [f32; 2],
}

fn main() {
    let args = Args::read();
    let size = args.size("1280x720");
    let library = load_library();
    let solids = solids(&library);
    let names = names(&library);
    let director = Director::new(library.kits.clone());
    let view = Viewport::new(size, 1.0, [0.0, 0.0], 1.0);
    let (from, step) = (args.number("from", 0.0), args.number("step", 0.25));
    let to = args.number("to", director.timeline().duration);
    let (least, deep) = (args.number("least", 60.0), args.number("deep", 3.0));

    let mut frame = Frame::default();
    let mut touches: HashMap<[(usize, u32); 2], Touch> = HashMap::new();
    let mut found: HashMap<[&str; 2], Clash> = HashMap::new();
    for t in (0..=((to - from) / step) as usize).map(|n| from + n as f32 * step) {
        director.compose(t, &view, &Orbit::default(), &mut frame);
        if frame.veil > 0.5 {
            continue;
        }
        let window = Window {
            tan: (0.5 * frame.camera.fov_y).tan(),
            aspect: size.0 as f32 / size.1 as f32,
            lines: size.1 as f32,
        };
        let things = things(&frame, &solids, &window, least);
        for (n, a) in things.iter().enumerate() {
            for b in &things[..n] {
                if a.center.distance(b.center) > a.radius + b.radius {
                    continue;
                }
                let deepest = [(a, b), (b, a)]
                    .into_iter()
                    .filter_map(|(a, b)| deepest(a, b, &window))
                    .max_by(|x, y| x.0.total_cmp(&y.0));
                let Some((depth, pixels, at)) = deepest else { continue };
                let small = a.radius.min(b.radius);
                if pixels < deep || depth < SHALLOW * small {
                    continue;
                }
                let seen_from_b = b.back * a.pose;
                let touch = touches.entry([a.name, b.name]).or_insert(Touch { began: seen_from_b, last: t });
                if t - touch.last > 1.5 * step {
                    touch.began = seen_from_b;
                }
                touch.last = t;
                let center = Vec3A::from(a.solid.center);
                let way = touch.began.transform_point3a(center) - seen_from_b.transform_point3a(center);
                let moved = b.pose.transform_vector3a(way).length() / small;
                if args
                    .get("list")
                    .is_some_and(|what| names[a.name.0].contains(what) || names[b.name.0].contains(what))
                {
                    let [one, other] = [a, b].map(|thing| format!("{} #{}", names[thing.name.0], thing.name.1));
                    let [x, y] = [0.5 + 0.5 * at[0], 0.5 - 0.5 * at[1]];
                    let there = (b.back * a.pose).transform_point3(a.solid.center) / b.solid.half;
                    let sizes = (a.scale * a.solid.half) / (b.scale * b.solid.half);
                    println!(
                        "{t:7.2} {one} and {other}: {pixels:.0} pixels, {:.0} %, {moved:.2}, {x:.2}, {y:.2}; seen from the second, the first is at {there:.2}, and as large as {sizes:.2}",
                        100.0 * depth / small
                    );
                }
                let mut kind = [a, b].map(|thing| names[thing.name.0].as_str());
                kind.sort_unstable();
                let clash = found.entry(kind).or_insert(Clash { span: [t, t], ..Clash::default() });
                clash.moments += 1;
                clash.span[1] = t;
                clash.moved = clash.moved.max(moved);
                if pixels > clash.pixels {
                    *clash = Clash { pixels, depth: depth / small, time: t, at, ..*clash };
                }
            }
        }
    }

    let mut found: Vec<_> = found.into_iter().collect();
    found.sort_by(|a, b| (b.1.pixels * b.1.moved.min(1.0)).total_cmp(&(a.1.pixels * a.1.moved.min(1.0))));
    for ([a, b], Clash { pixels, depth, moved, time, at: [x, y], moments, span: [begins, ends] }) in &found {
        println!(
            "{a} and {b}: {pixels:.0} pixels deep, {:.0} %, moving by {moved:.2}, at {time:.2} s and {:.2}, {:.2}; {moments} times from {begins:.1} to {ends:.1} s",
            100.0 * depth,
            0.5 + 0.5 * x,
            0.5 - 0.5 * y,
        );
    }
    println!("{} kinds of clashes", found.len());
}

/// All meshes but those of which only one layer is drawn.
fn solids(library: &Library) -> Vec<Option<Solid>> {
    let meshes = library.assets.meshes.iter();
    meshes.map(|asset| (asset.structure != Structure::Cut).then(|| Solid::new(asset))).collect()
}

/// How deep `a` is inside `b` at most, where that is in the picture: as a length, in pixels, and where.
fn deepest(a: &Thing, b: &Thing, window: &Window) -> Option<(f32, f32, [f32; 2])> {
    let from_a = b.back * a.pose;
    let points = a.solid.points.iter().filter(|p| a.solid.shows(**p, a.cells));
    let deep = points.filter_map(|p| {
        let there = from_a.transform_point3(*p);
        let depth = b.solid.depth(there, b.scale).filter(|_| b.solid.shows(there, b.cells))?;
        let seen = a.pose.transform_point3a(Vec3A::from(*p));
        Some((depth, window.pixels(depth, seen), window.at(seen)?))
    });
    deep.max_by(|x, y| x.1.total_cmp(&y.1))
}

/// Everything in view that is large enough, as the eye sees it.
fn things<'a>(frame: &Frame, solids: &'a [Option<Solid>], window: &Window, least: f32) -> Vec<Thing<'a>> {
    let eye = Affine3A::from_quat(frame.camera.rotation);
    let mut things = Vec::new();
    for (mesh, instances) in frame.meshes.iter().enumerate() {
        let Some(solid) = &solids[mesh] else { continue };
        for thing in instances {
            let Instance { rows, paint, cells, .. } = thing;
            let column = |i: usize| Vec3A::new(rows[0][i], rows[1][i], rows[2][i]);
            let axes = Mat3A::from_cols(column(0), column(1), column(2));
            let pose = eye * Affine3A { matrix3: axes, translation: column(3) };
            let scale = Vec3::new(column(0).length(), column(1).length(), column(2).length());
            let center = pose.transform_point3a(Vec3A::from(solid.center));
            let radius = (solid.half * scale).length();
            let depth = (-center.z).max(0.25 * radius);
            let beside = center.x.abs() - radius > depth * window.tan * window.aspect;
            let above = center.y.abs() - radius > depth * window.tan;
            let is_out = center.z > radius || beside || above;
            let is_flat = scale.min_element() <= 0.0;
            let pixels = 2.0 * window.pixels(radius, Vec3A::NEG_Z * depth);
            if is_out || is_flat || pixels < least || thing.dissolved().abs() > 0.9 {
                continue;
            }
            let cells = if solid.block.is_some() { *cells } else { ALL_CELLS };
            things.push(Thing {
                solid,
                name: (mesh, paint >> 8),
                pose,
                back: pose.inverse(),
                scale,
                center,
                radius,
                cells,
            });
        }
    }
    things
}
