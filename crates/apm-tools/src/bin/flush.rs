//! Plays the tour and looks for surfaces that lie in one plane, one on the other. Which of them is in front is then up to
//! rounding, and the picture flickers there: `flush [size=480x270] [from=0] [to=…] [step=0.5] [near=1e-6] [least=6]
//! [yaw= pitch= distance= x= y= z=]`. Needs no graphics.
//!
//! Looks through every pixel of a coarse picture. If the two nearest surfaces there face us and are closer to each other than
//! `near`, compared with how far away they are, the pixel counts. Lists every pair of things that have `least` of these in
//! some moment, the worst first. If both have the same colour and show no pattern, nobody will notice.
//!
//! Atoms are left out, as are blocks of which only one layer is drawn.

use std::collections::HashMap;

use apm_geom::Paint;
use apm_scene::{Frame, Instance, frame::Structure, library::Library, shot::Viewport, story::Director};
use apm_tools::{Args, load_library, names::names, shows};
use glam::{Affine3A, Mat3A, Vec2, Vec3, Vec3A};

/// A triangle of a mesh, and its paint.
type Face = ([Vec3A; 3], u8);

/// The triangles of a mesh. If it is a block, some of whose 27 parts may be missing, then also half its size.
type Faces = (Vec<Face>, Option<Vec3>);

/// A surface: the mesh, which of its instances, and the paint.
type Surface = (usize, usize, u8);

/// What a pixel shows: how far away it is, and whatever else is just as far.
#[derive(Clone, Copy)]
struct Seen {
    far: f32,
    first: Surface,
    other: Option<Surface>,
}

/// A thing that shares a plane with another: its tag, and one of the places where they meet, in its own coordinates.
type Touched = (u32, Vec3A);

/// The meshes of two surfaces, and their paints.
type Kind = [(usize, u8); 2];

/// How many pixels two surfaces share in a moment, the sum of where these are, and the things.
type Share = (usize, Vec2, [Touched; 2]);

/// The moment in which two surfaces share the most pixels.
struct Worst {
    pixels: usize,
    time: f32,
    at: Vec2,
    things: [Touched; 2],
    span: [f32; 2],
}

fn main() {
    let args = Args::read();
    let size = args.size("480x270");
    let library = load_library();
    let faces = faces(&library);
    let names = names(&library);
    let director = Director::new(library.kits.clone());
    let view = Viewport::new(size, 1.0, [0.0, 0.0], 1.0);
    let orbit = args.orbit();
    let (from, step) = (args.number("from", 0.0), args.number("step", 0.5));
    let to = args.number("to", director.timeline().duration);
    let (near, least) = (args.number("near", 1e-6), args.number("least", 6.0) as usize);

    let mut frame = Frame::default();
    let mut found: HashMap<Kind, Worst> = HashMap::new();
    for t in (0..=((to - from) / step) as usize).map(|n| from + n as f32 * step) {
        director.compose(t, &view, &orbit, &mut frame);
        if frame.veil > 0.5 {
            continue;
        }
        let mut shared: HashMap<Kind, Share> = HashMap::new();
        let window = Window::new(&frame, size);
        for (pixel, seen) in look(&frame, &faces, &window, near).into_iter().enumerate() {
            let Some(Seen { first, other: Some(other), far }) = seen else { continue };
            let mut pair = [first, other];
            pair.sort_unstable();
            let at = Vec2::new((pixel % size.0 as usize) as f32, (pixel / size.0 as usize) as f32);
            let kind = pair.map(|(mesh, _, paint)| (mesh, paint));
            let share = shared.entry(kind).or_insert_with(|| {
                let there = window.ray(at) * far;
                let touched = |(mesh, index, _): Surface| {
                    let thing = &frame.meshes[mesh][index];
                    (thing.paint >> 8, window.pose(thing).inverse().transform_point3a(there))
                };
                (0, Vec2::ZERO, pair.map(touched))
            });
            share.0 += 1;
            share.1 += at / window.screen;
        }
        for (kind, (pixels, sum, things)) in shared.into_iter().filter(|(_, share)| share.0 >= least) {
            let now = Worst { pixels, time: t, at: sum / pixels as f32, things, span: [t, t] };
            let worst = found.entry(kind).or_insert(Worst { pixels: 0, ..now });
            worst.span[1] = t;
            if pixels > worst.pixels {
                *worst = Worst { span: worst.span, ..now };
            }
        }
    }

    let mut found: Vec<_> = found.into_iter().collect();
    found.sort_by_key(|(_, worst)| std::cmp::Reverse(worst.pixels));
    for (kind, Worst { pixels, time, at, things, span: [begins, ends] }) in &found {
        let [one, other] = [0, 1].map(|n| {
            let paint = Paint::ALL.get(kind[n].1 as usize).map_or("own".into(), |paint| format!("{paint:?}"));
            let (tag, there) = things[n];
            format!("{} #{tag} in {paint} at {there:.3}", names[kind[n].0])
        });
        println!(
            "{one} on {other}: {pixels} pixels at {time:.2} s and {:.2}, {:.2}; from {begins:.1} to {ends:.1} s",
            at.x, at.y
        );
    }
    println!("{} pairs in one plane", found.len());
}

/// The triangles of all meshes but those of which only one layer is drawn.
fn faces(library: &Library) -> Vec<Faces> {
    let of = |asset: &apm_scene::frame::MeshAsset| {
        let corner = |index: &u32| asset.mesh.vertices[*index as usize];
        let threes = asset.mesh.indices.as_chunks::<3>().0.iter();
        let face = |three: &[u32; 3]| {
            (three.each_ref().map(|i| Vec3A::from(corner(i).position)), corner(&three[0]).paint[0])
        };
        let block = matches!(asset.structure, Structure::Blocks { .. }).then_some(asset.half);
        (if asset.structure == Structure::Cut { Vec::new() } else { threes.map(face).collect() }, block)
    };
    library.assets.meshes.iter().map(of).collect()
}

/// What we look through.
struct Window {
    eye: Affine3A,
    /// Half its size, at a distance of 1.
    half: Vec2,
    /// Its size, pixels.
    screen: Vec2,
}

impl Window {
    fn new(frame: &Frame, (width, height): (u32, u32)) -> Self {
        let tall = (0.5 * frame.camera.fov_y).tan();
        Self {
            eye: Affine3A::from_quat(frame.camera.rotation),
            half: Vec2::new(tall * width as f32 / height as f32, tall),
            screen: Vec2::new(width as f32, height as f32),
        }
    }
    /// Where a thing is, as the eye sees it.
    fn pose(&self, thing: &Instance) -> Affine3A {
        let column = |i: usize| Vec3A::new(thing.rows[0][i], thing.rows[1][i], thing.rows[2][i]);
        self.eye * Affine3A { matrix3: Mat3A::from_cols(column(0), column(1), column(2)), translation: column(3) }
    }
    /// From the eye through the middle of a pixel, 1 deep.
    fn ray(&self, pixel: Vec2) -> Vec3A {
        let at = ((pixel + 0.5) / self.screen * 2.0 - 1.0) * self.half;
        Vec3A::new(at.x, -at.y, -1.0)
    }
}

/// What every pixel shows.
fn look(frame: &Frame, faces: &[Faces], window: &Window, near: f32) -> Vec<Option<Seen>> {
    let &Window { half, screen, .. } = window;
    let mut picture = vec![None; (screen.x * screen.y) as usize];
    for (mesh, instances) in frame.meshes.iter().enumerate() {
        let (triangles, block) = &faces[mesh];
        for (index, thing) in instances.iter().enumerate().filter(|(_, thing)| thing.dissolved().abs() < 0.9) {
            let pose = window.pose(thing);
            let back = pose.inverse();
            // In a mirror, triangles run the other way round.
            let is_mirrored = pose.matrix3.determinant() < 0.0;
            let paint = thing.paint as u8;
            for (corners, own) in triangles {
                let [a, b, c] = corners.map(|p| pose.transform_point3a(p));
                let normal = (b - a).cross(c - a);
                let plane = normal.dot(a);
                // Seen from behind, or behind us.
                if (plane >= 0.0) != is_mirrored || a.z.min(b.z).min(c.z) >= 0.0 {
                    continue;
                }
                let is_near = a.z.max(b.z).max(c.z) > -1e-6 * a.length();
                let [low, high] = if is_near {
                    [Vec2::ZERO, screen]
                } else {
                    let at = [a, b, c].map(|p| (Vec2::new(p.x, -p.y) / (-p.z * half) * 0.5 + 0.5) * screen);
                    [at[0].min(at[1]).min(at[2]), at[0].max(at[1]).max(at[2])]
                };
                let [low, high] = [low, high].map(|at| (at - 0.5).ceil().clamp(Vec2::ZERO, screen).as_uvec2());
                let surface = (mesh, index, if paint == 0xff { *own } else { paint });
                for (x, y) in (low.y..high.y).flat_map(|y| (low.x..high.x).map(move |x| (x, y))) {
                    let ray = window.ray(Vec2::new(x as f32, y as f32));
                    let inside =
                        [(a, b), (b, c), (c, a)].iter().all(|(p, q)| p.cross(*q).dot(ray) * plane.signum() >= 0.0);
                    let far = plane / normal.dot(ray);
                    let is_shown = |half| shows(half, thing.cells, back.transform_point3a(ray * far).into());
                    if inside && far > 0.0 && block.is_none_or(is_shown) {
                        meet(&mut picture[(y * screen.x as u32 + x) as usize], far, surface, near);
                    }
                }
            }
        }
    }
    picture
}

/// Notes a surface that a pixel meets so `far` away.
fn meet(pixel: &mut Option<Seen>, far: f32, surface: Surface, near: f32) {
    match pixel {
        Some(seen) if (far - seen.far).abs() < near * seen.far => {
            if surface != seen.first {
                seen.other = Some(surface);
            }
        }
        Some(seen) if far > seen.far => {}
        _ => *pixel = Some(Seen { far, first: surface, other: None }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_nearest_surfaces_count() {
        let mut pixel = None;
        let [back, front, twin] = [(0, 0, 0), (1, 0, 0), (2, 0, 0)];
        for (far, surface) in [(2.0, back), (2.0, twin), (1.0, front)] {
            meet(&mut pixel, far, surface, 1e-5);
        }
        assert!(matches!(pixel, Some(Seen { first: (1, 0, 0), other: None, .. })), "what is behind is hidden");
        meet(&mut pixel, 1.000_001, twin, 1e-5);
        assert_eq!(pixel.unwrap().other, Some(twin));
    }
}
