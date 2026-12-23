//! Removes triangles that add nothing, by quadric-error edge collapse (Garland & Heckbert 1997).
//!
//! Collapses only ever move a vertex onto a neighbour, so surviving vertices keep their exact
//! positions and normals. Creases and borders between paints are kept.

use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
};

use glam::{DVec3, Vec3};

use crate::mesh::{Mesh, Vertex};

/// How strongly borders between paints resist being moved, relative to surfaces.
const BORDER_WEIGHT: f64 = 4.0;
/// Triangles may not turn by more than this (cosine) in one collapse.
const MAX_TURN: f64 = 0.86;

/// Symmetric 4×4 matrix summing squared distances to planes, plus the total weight.
#[derive(Clone, Copy, Default)]
struct Quadric {
    a: [f64; 10],
    weight: f64,
}

impl Quadric {
    fn plane(n: DVec3, d: f64, weight: f64) -> Self {
        let [x, y, z] = n.to_array();
        let a = [x * x, x * y, x * z, x * d, y * y, y * z, y * d, z * z, z * d, d * d];
        Self { a: a.map(|value| value * weight), weight }
    }
    fn add(&mut self, other: &Self) {
        self.a.iter_mut().zip(other.a).for_each(|(sum, value)| *sum += value);
        self.weight += other.weight;
    }
    /// Mean squared distance from `p` to the planes.
    fn error(&self, p: DVec3) -> f64 {
        let ([x, y, z], a) = (p.to_array(), &self.a);
        let sum = a[0] * x * x
            + a[4] * y * y
            + a[7] * z * z
            + a[9]
            + 2.0 * (a[1] * x * y + a[2] * x * z + a[3] * x + a[5] * y * z + a[6] * y + a[8] * z);
        sum.max(0.0) / self.weight.max(1e-300)
    }
}

/// A candidate: move point `from` onto point `to`.
struct Collapse {
    cost: f64,
    from: u32,
    to: u32,
    /// Version numbers of both points when the cost was computed.
    stamp: (u32, u32),
}

impl PartialEq for Collapse {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Collapse {}
impl PartialOrd for Collapse {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Collapse {
    fn cmp(&self, other: &Self) -> Ordering {
        // Cheapest first out of a max-heap; indices break ties so results are reproducible.
        other.cost.total_cmp(&self.cost).then_with(|| (other.from, other.to).cmp(&(self.from, self.to)))
    }
}

struct Simplifier {
    vertices: Vec<Vertex>,
    /// Vertex → point. Vertices at the same position (different normal or paint) share a point.
    point_of: Vec<u32>,
    points: Vec<DVec3>,
    quadrics: Vec<Quadric>,
    stamps: Vec<u32>,
    triangles: Vec<[u32; 3]>,
    alive: Vec<bool>,
    /// Point → triangles touching it (may include dead ones).
    around: Vec<Vec<u32>>,
}

impl Mesh {
    /// A lighter mesh that stays within about `tolerance` of this one.
    pub fn simplified(&self, tolerance: f32) -> Self {
        let mut work = Simplifier::new(self);
        work.run(f64::from(tolerance).powi(2));
        work.finish()
    }
}

impl Simplifier {
    fn new(mesh: &Mesh) -> Self {
        let mut point_at: HashMap<[u32; 3], u32> = HashMap::with_capacity(mesh.vertices.len());
        let mut points = Vec::new();
        let point_of: Vec<u32> = mesh
            .vertices
            .iter()
            .map(|vertex| {
                *point_at.entry(vertex.position.map(f32::to_bits)).or_insert_with(|| {
                    points.push(Vec3::from(vertex.position).as_dvec3());
                    points.len() as u32 - 1
                })
            })
            .collect();
        let triangles: Vec<[u32; 3]> = mesh
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .copied()
            .filter(|t| {
                let [a, b, c] = t.map(|v| point_of[v as usize]);
                a != b && b != c && c != a
            })
            .collect();
        let mut around = vec![Vec::new(); points.len()];
        for (index, triangle) in triangles.iter().enumerate() {
            for vertex in triangle {
                around[point_of[*vertex as usize] as usize].push(index as u32);
            }
        }
        let mut this = Self {
            vertices: mesh.vertices.clone(),
            point_of,
            quadrics: vec![Quadric::default(); points.len()],
            stamps: vec![0; points.len()],
            points,
            alive: vec![true; triangles.len()],
            triangles,
            around,
        };
        this.measure();
        this
    }

    fn corners(&self, triangle: u32) -> [u32; 3] {
        self.triangles[triangle as usize].map(|vertex| self.point_of[vertex as usize])
    }
    fn paint(&self, triangle: u32) -> u8 {
        self.vertices[self.triangles[triangle as usize][0] as usize].paint[0]
    }
    fn normal(&self, [a, b, c]: [DVec3; 3]) -> DVec3 {
        (b - a).cross(c - a)
    }

    /// Accumulates surface planes, and planes standing on every border between paints.
    fn measure(&mut self) {
        let mut paint_across: HashMap<(u32, u32), u8> = HashMap::new();
        for index in 0..self.triangles.len() as u32 {
            let ids = self.corners(index);
            for i in 0..3 {
                paint_across.insert((ids[i], ids[(i + 1) % 3]), self.paint(index));
            }
        }
        for index in 0..self.triangles.len() as u32 {
            let ids = self.corners(index);
            let p = ids.map(|id| self.points[id as usize]);
            let scaled = self.normal(p);
            let area = scaled.length();
            let n = scaled.normalize_or_zero();
            let face = Quadric::plane(n, -n.dot(p[0]), area);
            for id in ids {
                self.quadrics[id as usize].add(&face);
            }
            for i in 0..3 {
                let (a, b) = (ids[i], ids[(i + 1) % 3]);
                if paint_across.get(&(b, a)).is_none_or(|&other| other != self.paint(index)) {
                    let edge = p[(i + 1) % 3] - p[i];
                    let side = edge.cross(n).normalize_or_zero();
                    let border = Quadric::plane(side, -side.dot(p[i]), BORDER_WEIGHT * edge.length_squared());
                    self.quadrics[a as usize].add(&border);
                    self.quadrics[b as usize].add(&border);
                }
            }
        }
    }

    fn run(&mut self, limit: f64) {
        let mut heap = BinaryHeap::new();
        for point in 0..self.points.len() as u32 {
            for other in self.neighbors(point) {
                self.offer(&mut heap, point, other, limit);
            }
        }
        while let Some(next) = heap.pop() {
            if next.stamp != (self.stamps[next.from as usize], self.stamps[next.to as usize]) {
                continue;
            }
            if self.collapse(next.from, next.to) {
                for other in self.neighbors(next.to) {
                    self.offer(&mut heap, next.to, other, limit);
                    self.offer(&mut heap, other, next.to, limit);
                }
            }
        }
    }

    fn offer(&self, heap: &mut BinaryHeap<Collapse>, from: u32, to: u32, limit: f64) {
        let cost = self.quadrics[from as usize].error(self.points[to as usize]);
        if cost < limit {
            // Among equally good collapses prefer short ones: they keep triangles well shaped.
            let length = self.points[from as usize].distance_squared(self.points[to as usize]);
            let stamp = (self.stamps[from as usize], self.stamps[to as usize]);
            heap.push(Collapse { cost: cost + 1e-6 * length, from, to, stamp });
        }
    }

    fn live(&self, point: u32) -> impl Iterator<Item = u32> + '_ {
        self.around[point as usize].iter().copied().filter(|&t| self.alive[t as usize])
    }

    fn neighbors(&self, point: u32) -> Vec<u32> {
        let mut all: Vec<u32> = self.live(point).flat_map(|t| self.corners(t)).filter(|&p| p != point).collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// Moves `from` onto `to` if the surface stays sound. Returns whether it did.
    fn collapse(&mut self, from: u32, to: u32) -> bool {
        // An edge of a closed surface has exactly two triangles, whose far corners are the only
        // points both ends may share; otherwise the collapse would pinch the surface.
        let mine = self.neighbors(from);
        let theirs = self.neighbors(to);
        if mine.iter().filter(|p| theirs.binary_search(p).is_ok()).count() != 2 {
            return false;
        }
        let triangles: Vec<u32> = self.live(from).collect();
        let mut moves = Vec::with_capacity(triangles.len());
        for &t in &triangles {
            let ids = self.corners(t);
            if ids.contains(&to) {
                moves.push((t, None));
                continue;
            }
            let before = self.normal(ids.map(|id| self.points[id as usize]));
            let after = self.normal(ids.map(|id| self.points[if id == from { to } else { id } as usize]));
            if before.dot(after) <= MAX_TURN * before.length() * after.length() || after.length_squared() < 1e-30 {
                return false;
            }
            let slot = ids.iter().position(|&id| id == from).expect("triangle touches the point");
            let old = self.vertices[self.triangles[t as usize][slot] as usize];
            let Some(vertex) = self.matching(to, &old, after) else { return false };
            moves.push((t, Some((slot, vertex))));
        }
        for (t, change) in moves {
            match change {
                None => self.alive[t as usize] = false,
                Some((slot, vertex)) => {
                    self.triangles[t as usize][slot] = vertex;
                    self.around[to as usize].push(t);
                }
            }
        }
        let quadric = self.quadrics[from as usize];
        self.quadrics[to as usize].add(&quadric);
        self.stamps[from as usize] += 1;
        self.stamps[to as usize] += 1;
        self.around[from as usize].clear();
        let alive = &self.alive;
        self.around[to as usize].retain(|&t| alive[t as usize]);
        true
    }

    /// The vertex at point `at` with the same paint as `like` and the most similar normal, provided it
    /// lies on the same side of any crease.
    fn matching(&self, at: u32, like: &Vertex, face: DVec3) -> Option<u32> {
        let unpack =
            |v: &Vertex| DVec3::new(v.normal[0].into(), v.normal[1].into(), v.normal[2].into()).normalize();
        self.live(at)
            .flat_map(|t| self.triangles[t as usize])
            .filter(|&v| self.point_of[v as usize] == at && self.vertices[v as usize].paint == like.paint)
            .map(|v| (v, unpack(&self.vertices[v as usize]).dot(unpack(like))))
            .filter(|&(v, _)| unpack(&self.vertices[v as usize]).dot(face.normalize()) > 0.7)
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
            .map(|(v, _)| v)
    }

    fn finish(self) -> Mesh {
        let mut mesh = Mesh::default();
        let mut moved: HashMap<u32, u32> = HashMap::new();
        for (triangle, _) in self.triangles.iter().zip(&self.alive).filter(|(_, alive)| **alive) {
            for vertex in triangle {
                let index = *moved.entry(*vertex).or_insert_with(|| {
                    mesh.vertices.push(self.vertices[*vertex as usize]);
                    mesh.vertices.len() as u32 - 1
                });
                mesh.indices.push(index);
            }
        }
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Detail, Paint, Shape};

    #[test]
    fn a_box_becomes_a_handful_of_triangles() {
        let mesh =
            Mesh::of(&[Shape::block(Vec3::new(1.0, 0.5, 0.3), 0.0).painted(Paint::Wall)], Detail::full(0.05));
        let light = mesh.simplified(1e-3);
        assert!(light.indices.len() / 3 < 60, "{} → {}", mesh.indices.len() / 3, light.indices.len() / 3);
        let (a, b) = (mesh.bounds(), light.bounds());
        assert!(a.min.distance(b.min) < 2e-3 && a.max.distance(b.max) < 2e-3);
    }

    #[test]
    fn a_ball_stays_round() {
        let mesh = Mesh::of(&[Shape::ball(1.0).painted(Paint::Wall)], Detail::full(0.05));
        let light = mesh.simplified(2e-3);
        for vertex in &light.vertices {
            assert!((Vec3::from(vertex.position).length() - 1.0).abs() < 5e-3);
        }
        assert!(light.indices.len() < mesh.indices.len() / 3, "{} of {}", light.indices.len(), mesh.indices.len());
    }

    #[test]
    fn paint_borders_survive() {
        let split = Shape::span(Vec3::new(0.013, -2.0, -2.0), Vec3::splat(2.0), 0.0);
        let solid = Shape::block(Vec3::ONE, 0.0).painted(Paint::Wall).decal(split, Paint::Coral);
        let light = Mesh::of(&[solid], Detail::full(0.1)).simplified(1e-3);
        for vertex in light.vertices.iter().filter(|v| v.paint[0] == Paint::Coral as u8) {
            assert!(vertex.position[0] > 0.01, "{:?}", vertex.position);
        }
        assert!(light.indices.len() / 3 < 150, "{}", light.indices.len() / 3);
    }
}
