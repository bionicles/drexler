//! Tells leaps from motion by looking at what there is to draw, without drawing it.
//!
//! Things that move, however fast, move less and less as two moments get closer. Something that appears,
//! vanishes, changes its looks or skips does so however close they are.

use std::{collections::HashMap, f32::consts::PI};

use apm_scene::{Assets, Frame, Instance, frame::Form};
use glam::{Mat3, Vec3};

/// Smallest movement that counts, as a fraction of the distance from the eye: a pixel or two.
const LEAP: f32 = 3e-3;
/// Smallest change of haze, glow or veil that counts.
const SHADE: f32 = 0.02;

/// What copies share: a mesh, or a group of atoms and how they are drawn.
type Kind = (u32, Option<Form>);

/// What there is to draw at one moment.
pub struct Moment {
    /// When, s.
    pub t: f32,
    /// Drawing style.
    pub style: &'static str,
    /// Everything to draw.
    pub frame: Frame,
    things: HashMap<Kind, Vec<Instance>>,
}

impl Moment {
    /// Sorts what is in `frame`.
    pub fn new(t: f32, style: &'static str, frame: Frame) -> Self {
        let mut things: HashMap<Kind, Vec<Instance>> = HashMap::new();
        for (mesh, instances) in (0..).zip(&frame.meshes).filter(|(_, instances)| !instances.is_empty()) {
            things.insert((mesh, None), instances.clone());
        }
        for draw in &frame.atom_draws {
            let range = draw.instances.start as usize..draw.instances.end as usize;
            things.entry((draw.atoms.0, Some(draw.form))).or_default().extend(&frame.atom_instances[range]);
        }
        Self { t, style, frame, things }
    }
}

/// What is not the same at two moments however close.
#[derive(Clone, Copy, Debug)]
pub struct Leap {
    /// How many things in view are no longer there, or not like that.
    pub gone: usize,
    /// How many there are instead.
    pub new: usize,
    /// Upper bound for the pixels they cover.
    pub area: f32,
}

impl Leap {
    /// Leaps of the same sort look alike: as many things of about the same size, such as one part handed over in
    /// any of a hundred chambers.
    pub fn sort(&self) -> (usize, usize, i32) {
        (self.gone, self.new, (2.0 * self.area.log2()) as i32)
    }
}

/// Knows how big everything is.
pub struct Judge {
    /// Distance from the origin to the farthest point of each mesh, and of each group of atoms.
    meshes: Vec<f32>,
    atoms: Vec<f32>,
    /// Picture size, pixels.
    size: [f32; 2],
    /// Pixels that have to change before anybody can notice.
    least: f32,
}

impl Judge {
    /// For pictures of `size`. A leap that touches fewer than `least` pixels is ignored.
    pub fn new(assets: &Assets, size: (u32, u32), least: f32) -> Self {
        let far = |points: &mut dyn Iterator<Item = [f32; 3]>| {
            points.map(|p| Vec3::from(p).length()).fold(0.0, f32::max)
        };
        Self {
            meshes: assets.meshes.iter().map(|m| far(&mut m.mesh.vertices.iter().map(|v| v.position))).collect(),
            // No atom is wider than half a nanometre.
            atoms: assets.atoms.iter().map(|group| far(&mut group.iter().map(|a| a.position)) + 0.25).collect(),
            size: [size.0 as f32, size.1 as f32],
            least,
        }
    }

    /// What appears, vanishes, changes its looks or leaps in view between two moments, if anything does.
    pub fn leap(&self, a: &Moment, b: &Moment) -> Option<Leap> {
        let whole = a.style != b.style
            || self.camera_leaps(&a.frame, &b.frame)
            || (a.frame.veil - b.frame.veil).abs() > SHADE
            || self.recordings_leap(&a.frame, &b.frame);
        let leap = if whole { Leap { gone: 0, new: 0, area: f32::INFINITY } } else { self.things_leap(a, b) };
        (leap.area >= self.least).then_some(leap)
    }

    /// What there is to draw at `a` once whatever leaps on the way to `b` has done so, while everything that only
    /// moves stays where it is. A picture of this differs from one of `a` by the leap and nothing else.
    pub fn leap_alone(&self, a: &Moment, b: &Moment) -> Frame {
        let mut frame = b.frame.clone();
        let hold = |things: &mut [Instance], kind: Kind| {
            let radius = self.radius(kind);
            let mut held: HashMap<u32, Vec<&Instance>> = HashMap::new();
            a.things.get(&kind).into_iter().flatten().for_each(|a| held.entry(a.paint).or_default().push(a));
            for thing in things {
                let still = held.get(&thing.paint).and_then(|a| a.iter().find(|a| !strayed(a, thing, radius)));
                *thing = **still.unwrap_or(&&*thing);
            }
        };
        (0..).zip(&mut frame.meshes).for_each(|(mesh, things)| hold(things, (mesh, None)));
        for draw in &frame.atom_draws {
            let range = draw.instances.start as usize..draw.instances.end as usize;
            hold(&mut frame.atom_instances[range], (draw.atoms.0, Some(draw.form)));
        }
        frame.jiggle_clock = a.frame.jiggle_clock;
        if !self.camera_leaps(&a.frame, &b.frame) {
            frame.camera = a.frame.camera;
        }
        if !self.recordings_leap(&a.frame, &b.frame) {
            frame.atom_updates.clone_from(&a.frame.atom_updates);
        }
        frame
    }

    fn camera_leaps(&self, a: &Frame, b: &Frame) -> bool {
        a.camera.rotation.angle_between(b.camera.rotation) > LEAP
            || (a.camera.fov_y / b.camera.fov_y - 1.0).abs() > LEAP
    }

    /// Distance from the origin of a kind of thing to its farthest point.
    fn radius(&self, (number, atoms): Kind) -> f32 {
        let radii = if atoms.is_some() { &self.atoms } else { &self.meshes };
        radii[number as usize]
    }

    /// Whether atoms whose positions are set anew for every frame leap.
    fn recordings_leap(&self, a: &Frame, b: &Frame) -> bool {
        let far = |a: [f32; 3], b: [f32; 3]| Vec3::from(a).distance(b.into());
        a.atom_updates.len() != b.atom_updates.len()
            || a.atom_updates.iter().zip(&b.atom_updates).any(|((g, x), (h, y))| {
                let reach = self.atoms[g.0 as usize].max(1.0);
                g != h || x.iter().zip(y).any(|(x, y)| far(x.position, y.position) > 2.0 * LEAP * reach)
            })
    }

    /// The things that are not the same at both moments.
    fn things_leap(&self, a: &Moment, b: &Moment) -> Leap {
        let none = Vec::new();
        let gone = b.things.keys().filter(|kind| !a.things.contains_key(kind));
        let mut leap = Leap { gone: 0, new: 0, area: 0.0 };
        for kind in a.things.keys().chain(gone) {
            let [x, y] = [a, b].map(|m| m.things.get(kind).unwrap_or(&none));
            let radius = self.radius(*kind);
            for (things, moment, count) in
                [(changed(x, y, radius), a, &mut leap.gone), (changed(y, x, radius), b, &mut leap.new)]
            {
                let areas = things.into_iter().map(|thing| self.area(&moment.frame, thing, radius));
                for area in areas.filter(|area| *area > 0.0) {
                    *count += 1;
                    leap.area += area;
                }
            }
        }
        leap
    }

    /// Upper bound for the pixels that a thing or its shadow covers.
    fn area(&self, frame: &Frame, thing: &Instance, radius: f32) -> f32 {
        let (matrix, center) = pose(thing);
        let radius = radius * matrix.x_axis.length().max(matrix.y_axis.length()).max(matrix.z_axis.length());
        let [width, height] = self.size;
        let up = (0.5 * frame.camera.fov_y).tan();
        let seen = frame.camera.rotation * center;
        let shaded = seen + frame.camera.rotation * frame.camera.shade();
        // Whether the ball is wholly beyond an edge of the picture, wherever it is on the way along its shadow.
        let beyond = |ways: &[Vec3]| {
            let [x, y] = [up * width / height, up];
            [
                Vec3::new(1.0, 0.0, x),
                Vec3::new(-1.0, 0.0, x),
                Vec3::new(0.0, 1.0, y),
                Vec3::new(0.0, -1.0, y),
                Vec3::Z,
            ]
            .into_iter()
            .any(|outward| ways.iter().all(|at| outward.dot(*at) > radius * outward.length()))
        };
        let distance = match () {
            () if !beyond(&[seen]) => -seen.z - radius,
            // Shadows fall on what the camera looks at, more or less.
            () if !beyond(&[seen, shaded]) => frame.camera.focus,
            () => return 0.0,
        };
        if distance <= 0.0 {
            return width * height;
        }
        let pixels = radius / distance * 0.5 * height / up;
        (PI * pixels * pixels).min(width * height)
    }
}

/// The things in `a` that are not the same in `b`.
fn changed<'a>(a: &'a [Instance], b: &[Instance], radius: f32) -> Vec<&'a Instance> {
    // Usually nothing comes or goes, and everything is in its old place in the list.
    if a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.paint == b.paint) {
        return a.iter().zip(b).filter(|(a, b)| strayed(a, b, radius)).map(|(a, _)| a).collect();
    }
    let mut others: HashMap<u32, Vec<&Instance>> = HashMap::new();
    b.iter().for_each(|b| others.entry(b.paint).or_default().push(b));
    let same = |a: &&Instance| others.get(&a.paint).is_some_and(|b| b.iter().any(|b| !strayed(a, b, radius)));
    a.iter().filter(|a| !same(a)).collect()
}

fn pose(thing: &Instance) -> (Mat3, Vec3) {
    let [x, y, z] = thing.rows;
    let turn = Mat3::from_cols_array_2d(&[[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]);
    (turn, Vec3::new(x[3], y[3], z[3]))
}

/// Whether a thing looks different, or any point of it is somewhere else.
fn strayed(a: &Instance, b: &Instance, radius: f32) -> bool {
    let ((turn_a, at_a), (turn_b, at_b)) = (pose(a), pose(b));
    let turned = (turn_a - turn_b).to_cols_array().iter().map(|x| x * x).sum::<f32>().sqrt();
    (a.cells, a.extent) != (b.cells, b.extent)
        || (a.dissolved() - b.dissolved()).abs() > SHADE
        || (a.glowing() - b.glowing()).abs() > SHADE
        || at_a.distance(at_b) + turned * radius > LEAP * at_a.length()
}

#[cfg(test)]
mod tests {
    use super::*;
    use apm_geom::machines;
    use apm_scene::MeshId;
    use glam::Affine3A;

    /// Cubes half a unit wide, `(x, tag)`, ten units in front of the eye.
    fn moment(cubes: &[(f32, u32)], look: impl Fn(Instance) -> Instance) -> Moment {
        let mut frame = Frame::default();
        for &(x, tag) in cubes {
            let pose = Affine3A::from_scale_rotation_translation(
                Vec3::splat(0.5),
                Default::default(),
                Vec3::new(x, 0.0, -10.0),
            );
            frame.draw(MeshId(0), look(Instance::new(pose)).tag(tag));
        }
        Moment::new(0.0, "gouache", frame)
    }

    #[test]
    fn leaps_are_told_from_motion() {
        let mut assets = Assets::default();
        assets.plain(machines::block());
        let judge = Judge::new(&assets, (640, 360), 24.0);
        let same = |x: Instance| x;
        let before = moment(&[(0.0, 1), (1.0, 2)], same);
        let leaps = |after: Moment| judge.leap(&before, &after).is_some();
        assert!(!leaps(moment(&[(0.01, 1), (1.0, 2)], same)), "moves a little");
        assert!(leaps(moment(&[(0.5, 1), (1.0, 2)], same)), "skips");
        assert!(leaps(moment(&[(1.0, 2)], same)), "vanishes");
        assert!(leaps(moment(&[(0.0, 1), (1.0, 2), (2.0, 3)], same)), "appears");
        assert!(!leaps(moment(&[(9.0, 3), (0.0, 1), (1.0, 2)], same)), "appears out of view");
        assert!(leaps(moment(&[(0.0, 1), (1.0, 2)], |x| x.glow(0.5))), "lights up");
    }

    #[test]
    fn a_leap_alone_leaves_out_the_motion() {
        let mut assets = Assets::default();
        assets.plain(machines::block());
        let judge = Judge::new(&assets, (640, 360), 24.0);
        let before = moment(&[(0.0, 1), (1.0, 2)], |x| x);
        let after = moment(&[(0.01, 1), (2.0, 3)], |x| x);
        let alone = judge.leap_alone(&before, &after);
        let across: Vec<f32> = alone.meshes[0].iter().map(|thing| thing.rows[0][3]).collect();
        assert_eq!(across, [0.0, 2.0], "the first stays put, and the second is replaced by the third");
    }
}
