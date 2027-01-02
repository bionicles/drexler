//! Triangle meshes from shapes, by dual contouring: flat faces stay flat and edges stay sharp.

use std::{collections::HashMap, f32::consts::TAU};

use bytemuck::{Pod, Zeroable};
use glam::{Mat3, UVec3, Vec2, Vec3};

use crate::{
    palette::Paint,
    shape::{Aabb, Shape, Solid},
};

/// How much steeper than a true distance a field may be before pruning would miss surface.
const STEEPNESS: f32 = 1.6;
/// Cosine between a face and a crossing's normal above which they count as the same smooth surface.
const SAME_SIDE: f32 = 0.72;

/// One vertex, 20 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct Vertex {
    /// Position.
    pub position: [f32; 3],
    /// Unit normal, signed-normalised; `w` is unused.
    pub normal: [i8; 4],
    /// Paint index, then three spare bytes.
    pub paint: [u8; 4],
}

impl Vertex {
    pub(crate) fn new(position: Vec3, normal: Vec3, paint: Paint) -> Self {
        Self { position: position.into(), normal: quantize(normal), paint: [paint as u8, 0, 0, 0] }
    }
    fn lerp(&self, other: &Self, t: f32) -> Self {
        let position = Vec3::from(self.position).lerp(other.position.into(), t).into();
        let unpack = |n: [i8; 4]| Vec3::new(n[0].into(), n[1].into(), n[2].into());
        let normal = unpack(self.normal).lerp(unpack(other.normal), t).normalize_or(Vec3::Y);
        Self { position, normal: quantize(normal), paint: self.paint }
    }
}

/// How finely to mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detail {
    /// Grid spacing of the contouring step.
    pub cell: f32,
    /// How far simplification may move the surface; 0 keeps every triangle.
    pub tolerance: f32,
}

impl Detail {
    /// Every triangle the grid produces.
    pub const fn full(cell: f32) -> Self {
        Self { cell, tolerance: 0.0 }
    }
    /// Simplified to within a small fraction of the grid spacing.
    pub const fn light(cell: f32) -> Self {
        Self { cell, tolerance: 0.12 * cell }
    }
}

/// Indexed triangles.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    /// Vertices.
    pub vertices: Vec<Vertex>,
    /// Three per triangle, counter-clockwise seen from outside.
    pub indices: Vec<u32>,
}

impl Mesh {
    /// Meshes disjoint solids (see [`crate::shape::layered`]).
    pub fn of(solids: &[Solid], detail: Detail) -> Self {
        let is_box = |solid: &Solid| solid.shape.is_cuboid() && solid.decals.is_empty();
        let boxes: Vec<Aabb> = solids.iter().filter(|s| is_box(s)).map(|s| s.shape.bounds()).collect();
        let mut mesh = Self::default();
        for solid in solids {
            if is_box(solid) && detail.tolerance > 0.0 {
                mesh.append(&Self::cuboid(solid.shape.bounds(), solid.paint, &boxes));
                continue;
            }
            let mut part = contour(&solid.shape, detail.cell, solid.paint as u8);
            for (region, paint) in &solid.decals {
                part = part.repainted(region, *paint as u8);
            }
            // Solid by solid: where two solids touch, their coincident faces would block collapses.
            mesh.append(&if detail.tolerance > 0.0 { part.simplified(detail.tolerance) } else { part });
        }
        mesh
    }

    /// An upright box with sharp edges, in twelve triangles or fewer: faces pressed against one of the `others`, or
    /// inside it, cannot be seen and are left out.
    pub fn cuboid(bounds: Aabb, paint: Paint, others: &[Aabb]) -> Self {
        let half = 0.5 * bounds.size();
        let mut mesh = Self::default();
        for (axis, side) in (0..3).flat_map(|axis| [-1.0, 1.0].map(|side| (axis, side))) {
            let [out, u, v] = [axis, (axis + 1) % 3, (axis + 2) % 3].map(|axis| Vec3::AXES[axis]);
            // Whether the face is still inside when it is moved out a little.
            let hair = 1e-3 * half.min_element();
            let face = Aabb::centered(bounds.center() + out * side * (half + hair), half * (Vec3::ONE - out));
            if others.iter().any(|other| other.grow(0.1 * hair).contains(&face)) {
                continue;
            }
            let first = mesh.vertices.len() as u32;
            for (i, j) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                mesh.vertices.push(Vertex::new((out * side + u * i + v * j) * half, out * side, paint));
            }
            mesh.facet(&[first, first + 1, first + 2, first + 3]);
        }
        mesh.translate(bounds.center());
        mesh
    }

    /// A round spike that sticks out of something, in `3 × sides − 2` triangles: from `foot`, which is left open, to
    /// `tip`, with a radius for each.
    pub fn spike([foot, tip]: [Vec3; 2], radii: [f32; 2], sides: u32, paint: Paint) -> Self {
        let long = foot.distance(tip);
        Self::turned([tip, (tip - foot) / long], &[[long, radii[0]], [0.0, radii[1]]], sides, paint)
    }

    /// Something round that sticks out as far as `tip`, in the direction `out`. Its `outline` says how far from the tip it has
    /// which radius, from its root on, which is left open.
    pub fn turned([tip, out]: [Vec3; 2], outline: &[[f32; 2]], sides: u32, paint: Paint) -> Self {
        let (u, v) = out.any_orthonormal_pair();
        let slopes: Vec<f32> =
            outline.windows(2).map(|ends| (ends[0][1] - ends[1][1]) / (ends[0][0] - ends[1][0])).collect();
        let rings = outline.len() as u32;
        let mut mesh = Self::default();
        for side in 0..sides {
            let way = Vec2::from_angle(TAU * side as f32 / sides as f32);
            let way = u * way.x + v * way.y;
            for (ring, [back, radius]) in outline.iter().enumerate() {
                // Between two stretches, it faces halfway.
                let faces = |stretch: usize| (way + out * slopes[stretch]).normalize();
                let normal = faces(ring.saturating_sub(1)) + faces(ring.min(slopes.len() - 1));
                mesh.push(Vertex::new(tip - out * *back + way * *radius, normal.normalize(), paint));
            }
        }
        for side in 0..sides {
            let [a, b] = [side, (side + 1) % sides].map(|side| rings * side);
            for ring in 0..rings - 1 {
                let [a, b] = [a + ring, b + ring];
                mesh.indices.extend([a, b, b + 1, a, b + 1, a + 1]);
            }
        }
        let last = |side: u32| rings * side + rings - 1;
        for side in 2..sides {
            mesh.indices.extend([last(0), last(side - 1), last(side)]);
        }
        mesh
    }

    /// Paints the part of the surface inside `region`, cutting triangles along its boundary so the
    /// edge between two paints is a clean curve.
    fn repainted(self, region: &Shape, paint: u8) -> Self {
        self.divided(|p| region.distance(p), Some(paint))
    }

    /// Cut long surface triangles before assigning them to removable panels.
    pub fn divided(self, distance: impl Fn(Vec3) -> f32, paint: Option<u8>) -> Self {
        let depth: Vec<f32> = self.vertices.iter().map(|v| distance(Vec3::from(v.position))).collect();
        let mut out = Self { vertices: self.vertices.clone(), indices: Vec::with_capacity(self.indices.len()) };
        let mut inner: HashMap<u32, u32> = HashMap::new();
        let mut seam: HashMap<(u32, u32), [u32; 2]> = HashMap::new();
        for triangle in self.indices.as_chunks::<3>().0 {
            // Start from the corner that is alone on its side of the boundary, if there is one.
            let inside = [0, 1, 2].map(|i| depth[triangle[i] as usize] < 0.0);
            let count = inside.iter().filter(|&&i| i).count();
            if count == 0 {
                out.indices.extend_from_slice(triangle);
                continue;
            }
            let mut into = |out: &mut Self, index: u32| {
                let Some(paint) = paint else { return index };
                *inner.entry(index).or_insert_with(|| {
                    out.push(Vertex { paint: [paint, 0, 0, 0], ..self.vertices[index as usize] })
                })
            };
            if count == 3 {
                let corners = [0, 1, 2].map(|i| into(&mut out, triangle[i]));
                out.indices.extend_from_slice(&corners);
                continue;
            }
            let lone = (0..3).find(|&i| inside[i] == (count == 1)).expect("one corner differs");
            let [a, b, c] = [0, 1, 2].map(|i| triangle[(lone + i) % 3]);
            // Each cut makes two coincident vertices: [outside paint, inside paint].
            let mut cut = |out: &mut Self, from: u32, to: u32| {
                *seam.entry((from.min(to), from.max(to))).or_insert_with(|| {
                    let (va, vb) = (self.vertices[from as usize], self.vertices[to as usize]);
                    let (da, db) = (depth[from as usize], depth[to as usize]);
                    let middle = va.lerp(&vb, da / (da - db));
                    let i = out.push(middle);
                    [i, paint.map_or(i, |paint| out.push(Vertex { paint: [paint, 0, 0, 0], ..middle }))]
                })
            };
            let (ab, ac) = (cut(&mut out, a, b), cut(&mut out, a, c));
            let (tip, rest) = if inside[lone] { (1, 0) } else { (0, 1) };
            let mut own =
                |out: &mut Self, index: u32, side: usize| if side == 1 { into(out, index) } else { index };
            let (a, b, c) = (own(&mut out, a, tip), own(&mut out, b, rest), own(&mut out, c, rest));
            out.indices.extend_from_slice(&[a, ab[tip], ac[tip], ab[rest], b, c, ab[rest], c, ac[rest]]);
        }
        out
    }

    fn push(&mut self, vertex: Vertex) -> u32 {
        self.vertices.push(vertex);
        self.vertices.len() as u32 - 1
    }

    /// Adds a facet of a convex body around the origin, facing outwards whichever way its corners go round.
    pub(crate) fn facet(&mut self, corners: &[u32]) {
        for i in 2..corners.len() {
            let [a, b, c] = [corners[0], corners[i - 1], corners[i]];
            let [p, q, r] = [a, b, c].map(|v| Vec3::from(self.vertices[v as usize].position));
            let outwards = (q - p).cross(r - p).dot(p) > 0.0;
            self.indices.extend(if outwards { [a, b, c] } else { [a, c, b] });
        }
    }
    /// Only what faces one of these ways: enough if nothing else of it can ever be seen.
    pub fn facing(&self, ways: &[Vec3]) -> Self {
        let mut kept = Self::default();
        for corners in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|i| self.vertices[corners[i] as usize]);
            let [p, q, r] = [a, b, c].map(|vertex| Vec3::from(vertex.position));
            let normal = (q - p).cross(r - p).normalize_or_zero();
            if ways.iter().any(|way| normal.dot(*way) > 0.99) {
                for vertex in [a, b, c] {
                    let known = kept.vertices.iter().position(|other| *other == vertex);
                    kept.indices.push(known.unwrap_or(kept.vertices.len()) as u32);
                    if known.is_none() {
                        kept.vertices.push(vertex);
                    }
                }
            }
        }
        kept
    }
    /// Adds another mesh.
    pub fn append(&mut self, other: &Self) {
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&other.vertices);
        self.indices.extend(other.indices.iter().map(|index| index + base));
    }

    /// Whether there is nothing to draw.
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Moves every vertex.
    pub fn translate(&mut self, offset: Vec3) {
        for vertex in &mut self.vertices {
            vertex.position = (Vec3::from(vertex.position) + offset).into();
        }
    }

    /// Box around the vertices.
    pub fn bounds(&self) -> Aabb {
        self.vertices
            .iter()
            .map(|vertex| Vec3::from(vertex.position))
            .fold(Aabb::EMPTY, |all, p| Aabb { min: all.min.min(p), max: all.max.max(p) })
    }
}

/// Extracts the surface of one shape.
pub fn contour(shape: &Shape, cell: f32, paint: u8) -> Mesh {
    let bounds = shape.bounds();
    if bounds.is_empty() {
        return Mesh::default();
    }
    // Shift the grid by an irrational-ish fraction so flat faces never coincide with grid planes.
    let origin = bounds.min - cell * Vec3::new(1.37, 1.41, 1.43);
    let cells = ((bounds.max - origin) / cell + 1.5).ceil().as_uvec3();
    Contour { shape, cell, origin, cells, corners: cells + 1 }.run(paint)
}

struct Contour<'a> {
    shape: &'a Shape,
    cell: f32,
    origin: Vec3,
    cells: UVec3,
    corners: UVec3,
}

/// Where a grid edge meets the surface, and the surface's direction there.
#[derive(Clone, Copy)]
struct Crossing {
    point: Vec3,
    normal: Vec3,
}

/// A cell the surface passes through.
struct Active {
    at: UVec3,
    /// Its vertex: the point closest to all tangent planes of its crossings.
    point: Vec3,
    /// Its crossings, as indices.
    crossings: ([u32; 12], usize),
    /// Vertices already emitted here, one per distinct normal.
    emitted: Vec<([i8; 4], u32)>,
}

impl Contour<'_> {
    fn run(&self, paint: u8) -> Mesh {
        let mut values = vec![f32::NAN; self.corners.element_product() as usize];
        let mut found = Vec::new();
        const COARSE: u32 = 8;
        for z in (0..self.cells.z).step_by(COARSE as usize) {
            for y in (0..self.cells.y).step_by(COARSE as usize) {
                for x in (0..self.cells.x).step_by(COARSE as usize) {
                    self.descend(UVec3::new(x, y, z), COARSE, &mut values, &mut found);
                }
            }
        }

        let mut crossings = Vec::with_capacity(found.len() * 2);
        let mut on_edge: HashMap<(u32, u8), u32> = HashMap::with_capacity(found.len() * 2);
        let mut active: Vec<Active> = Vec::with_capacity(found.len());
        let mut active_at: HashMap<u32, u32> = HashMap::with_capacity(found.len());
        for at in found {
            let (mut own, mut count) = ([0; 12], 0);
            for (corner, axis) in EDGES {
                let a = at + offset(corner);
                let b = a + AXES[axis as usize];
                let (ia, ib) = (self.corner_index(a), self.corner_index(b));
                let (da, db) = (values[ia], values[ib]);
                if (da < 0.0) != (db < 0.0) {
                    own[count] = *on_edge.entry((ia as u32, axis)).or_insert_with(|| {
                        let point = self.crossing(self.position(a), self.position(b), da, db);
                        crossings.push(Crossing { point, normal: self.shape.normal(point, 0.02 * self.cell) });
                        crossings.len() as u32 - 1
                    });
                    count += 1;
                }
            }
            active_at.insert(self.cell_index(at) as u32, active.len() as u32);
            let point = self.settle(at, own[..count].iter().map(|&i| crossings[i as usize]));
            active.push(Active { at, point, crossings: (own, count), emitted: Vec::new() });
        }
        self.stitch(&mut active, &active_at, &crossings, &values, paint)
    }

    /// Octree descent that skips regions the surface cannot reach.
    fn descend(&self, at: UVec3, size: u32, values: &mut [f32], found: &mut Vec<UVec3>) {
        if at.cmpge(self.cells).any() {
            return;
        }
        if size == 1 {
            let mut inside = 0;
            for corner in 0..8 {
                let c = at + offset(corner);
                let slot = &mut values[self.corner_index(c)];
                if slot.is_nan() {
                    *slot = self.shape.distance(self.position(c));
                }
                inside += u32::from(*slot < 0.0);
            }
            if inside % 8 != 0 {
                found.push(at);
            }
            return;
        }
        let half = 0.5 * size as f32;
        let center = self.origin + (at.as_vec3() + half) * self.cell;
        if self.shape.distance(center).abs() > STEEPNESS * half * self.cell * 3f32.sqrt() {
            return;
        }
        for corner in 0..8 {
            self.descend(at + offset(corner) * (size / 2), size / 2, values, found);
        }
    }

    /// Minimises squared distance to the crossings' tangent planes.
    fn settle(&self, at: UVec3, planes: impl ExactSizeIterator<Item = Crossing> + Clone) -> Vec3 {
        const PULL: f32 = 0.02;
        let count = planes.len() as f32;
        let mean = planes.clone().map(|plane| plane.point).sum::<Vec3>() / count;
        let (mut ata, mut atb) = (Mat3::from_diagonal(Vec3::splat(PULL)), Vec3::ZERO);
        for Crossing { point, normal } in planes {
            ata += Mat3::from_cols(normal * normal.x, normal * normal.y, normal * normal.z);
            atb += normal * normal.dot(point - mean);
        }
        let low = self.position(at);
        (mean + ata.inverse() * atb).clamp(low, low + self.cell)
    }

    /// Zero crossing on a segment: false position, refined twice.
    fn crossing(&self, mut a: Vec3, mut b: Vec3, mut da: f32, mut db: f32) -> Vec3 {
        for _ in 0..2 {
            let point = a.lerp(b, da / (da - db));
            let d = self.shape.distance(point);
            if d.abs() < 1e-3 * self.cell {
                return point;
            }
            if (d < 0.0) == (da < 0.0) { (a, da) = (point, d) } else { (b, db) = (point, d) }
        }
        a.lerp(b, da / (da - db))
    }

    /// One quad per grid edge that crosses the surface, joining the four cells around it.
    fn stitch(
        &self,
        active: &mut [Active],
        active_at: &HashMap<u32, u32>,
        crossings: &[Crossing],
        values: &[f32],
        paint: u8,
    ) -> Mesh {
        let mut mesh = Mesh::default();
        for index in 0..active.len() {
            let at = active[index].at;
            for axis in 0..3 {
                let (u, v) = (AXES[(axis + 1) % 3], AXES[(axis + 2) % 3]);
                if at.dot(u) == 0 || at.dot(v) == 0 {
                    continue;
                }
                let near = values[self.corner_index(at)] < 0.0;
                let far = values[self.corner_index(at + AXES[axis])] < 0.0;
                if near == far {
                    continue;
                }
                let cells = [at - u - v, at - v, at, at - u].map(|cell| self.cell_index(cell) as u32);
                // Pruning can only miss a neighbour if a field is steeper than allowed.
                let Some(mut quad) = lookup(active_at, cells) else { continue };
                if !near {
                    quad.reverse();
                }
                self.emit(quad, active, crossings, paint, &mut mesh);
            }
        }
        mesh
    }

    fn emit(&self, quad: [usize; 4], active: &mut [Active], crossings: &[Crossing], paint: u8, mesh: &mut Mesh) {
        let p = quad.map(|index| active[index].point);
        // Split along the shorter diagonal: it follows creases better.
        let flip = p[0].distance_squared(p[2]) > p[1].distance_squared(p[3]);
        let triangles = if flip { [[1, 2, 3], [1, 3, 0]] } else { [[0, 1, 2], [0, 2, 3]] };
        for triangle in triangles {
            let [a, b, c] = triangle.map(|corner| p[corner]);
            let face = (b - a).cross(c - a);
            if face.length_squared() < 1e-12 * self.cell.powi(4) {
                continue;
            }
            let face = face.normalize();
            for corner in triangle {
                let cell = &mut active[quad[corner]];
                // Average the crossings on this face's side of any crease.
                let (own, count) = cell.crossings;
                let smooth: Vec3 = own[..count]
                    .iter()
                    .map(|&i| crossings[i as usize].normal)
                    .filter(|normal| normal.dot(face) > SAME_SIDE)
                    .sum();
                let normal = quantize(smooth.try_normalize().unwrap_or(face));
                let known = cell.emitted.iter().find(|(n, _)| similar(*n, normal)).map(|(_, index)| *index);
                let index = known.unwrap_or_else(|| {
                    let index = mesh.push(Vertex { position: cell.point.into(), normal, paint: [paint, 0, 0, 0] });
                    cell.emitted.push((normal, index));
                    index
                });
                mesh.indices.push(index);
            }
        }
    }

    fn position(&self, corner: UVec3) -> Vec3 {
        self.origin + corner.as_vec3() * self.cell
    }
    fn corner_index(&self, c: UVec3) -> usize {
        (c.x + self.corners.x * (c.y + self.corners.y * c.z)) as usize
    }
    fn cell_index(&self, c: UVec3) -> usize {
        (c.x + self.cells.x * (c.y + self.cells.y * c.z)) as usize
    }
}

const AXES: [UVec3; 3] = [UVec3::X, UVec3::Y, UVec3::Z];
/// The twelve edges of a cell: starting corner and axis.
const EDGES: [(u32, u8); 12] =
    [(0, 0), (2, 0), (4, 0), (6, 0), (0, 1), (1, 1), (4, 1), (5, 1), (0, 2), (1, 2), (2, 2), (3, 2)];

fn lookup(active_at: &HashMap<u32, u32>, cells: [u32; 4]) -> Option<[usize; 4]> {
    let mut quad = [0; 4];
    for (slot, cell) in quad.iter_mut().zip(cells) {
        *slot = *active_at.get(&cell)? as usize;
    }
    Some(quad)
}

fn offset(corner: u32) -> UVec3 {
    UVec3::new(corner & 1, corner >> 1 & 1, corner >> 2 & 1)
}

fn quantize(normal: Vec3) -> [i8; 4] {
    let q = (normal * 127.0).round();
    [q.x as i8, q.y as i8, q.z as i8, 0]
}

fn similar(a: [i8; 4], b: [i8; 4]) -> bool {
    a.iter().zip(b).map(|(&x, y)| i32::from(x) * i32::from(y)).sum::<i32>() > 15_700 // within ~13°
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Signed volume by the divergence theorem; also proves consistent outward winding.
    fn volume(mesh: &Mesh) -> f32 {
        let point = |i: u32| Vec3::from(mesh.vertices[i as usize].position);
        mesh.indices.chunks(3).map(|t| point(t[0]).dot(point(t[1]).cross(point(t[2]))) / 6.0).sum()
    }

    fn is_closed(mesh: &Mesh) -> bool {
        let key = |i: u32| mesh.vertices[i as usize].position.map(f32::to_bits);
        let mut balance: HashMap<_, i32> = HashMap::new();
        for t in mesh.indices.chunks(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *balance.entry((key(a), key(b))).or_default() += 1;
                *balance.entry((key(b), key(a))).or_default() -= 1;
            }
        }
        balance.values().all(|&count| count == 0)
    }

    #[test]
    fn a_spike_faces_outwards() {
        for (foot, tip) in [(Vec3::ZERO, Vec3::X), (Vec3::Y, Vec3::Y - Vec3::Z), (Vec3::X, Vec3::ONE)] {
            let mesh = Mesh::spike([foot, tip], [0.3, 0.1], 7, Paint::Tool);
            assert_eq!(mesh.indices.len(), 3 * (3 * 7 - 2));
            for t in mesh.indices.chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(mesh.vertices[i as usize].position));
                let middle = (a + b + c) / 3.0;
                let axis = foot + (tip - foot) * 0.5;
                assert!((b - a).cross(c - a).dot(middle - axis) > 0.0, "inside out at {middle}");
            }
        }
    }

    #[test]
    fn faces_pressed_together_are_left_out() {
        let beside = |x: f32, high: f32| {
            Shape::span(Vec3::new(x, 0.0, 0.0), Vec3::new(x + 1.0, high, 1.0), 0.0).painted(Paint::Wall)
        };
        let triangles = |solids: &[Solid]| Mesh::of(solids, Detail::light(0.1)).indices.len() / 3;
        assert_eq!(triangles(&[beside(0.0, 1.0)]), 12);
        assert_eq!(triangles(&[beside(0.0, 1.0), beside(1.0, 1.0)]), 20, "both hide a face");
        assert_eq!(triangles(&[beside(0.0, 1.0), beside(1.0, 0.5)]), 22, "only the smaller one does");
        assert_eq!(triangles(&[beside(0.0, 1.0), beside(2.0, 1.0)]), 24, "apart");
    }

    #[test]
    fn a_sphere_is_closed_with_the_right_volume() {
        let mesh = contour(&Shape::ball(1.0), 0.1, 0);
        let exact = 4.0 / 3.0 * std::f32::consts::PI;
        assert!((volume(&mesh) / exact - 1.0).abs() < 0.01, "{}", volume(&mesh));
        assert!(is_closed(&mesh));
    }

    #[test]
    fn only_what_faces_us_is_kept() {
        let whole = Mesh::cuboid(Aabb::centered(Vec3::ZERO, Vec3::splat(0.5)), Paint::Ivory, &[]);
        let front = whole.facing(&[Vec3::Z]);
        assert_eq!((front.vertices.len(), front.indices.len()), (4, 6));
        assert!(front.vertices.iter().all(|vertex| vertex.position[2] == 0.5));
        assert_eq!(whole.facing(&[Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z]).indices.len(), 36);
    }

    #[test]
    fn a_box_keeps_its_sharp_corners() {
        let half = Vec3::new(0.5, 0.31, 0.77);
        let mesh = contour(&Shape::block(half, 0.0), 0.1, 0);
        assert!((volume(&mesh) / (8.0 * half.element_product()) - 1.0).abs() < 0.002, "{}", volume(&mesh));
        for corner in Aabb::centered(Vec3::ZERO, half).corners() {
            let nearest =
                mesh.vertices.iter().map(|v| Vec3::from(v.position).distance(corner)).fold(9.0, f32::min);
            assert!(nearest < 0.01, "corner {corner} missed by {nearest}");
        }
        // Every normal is axis-aligned: no smeared shading at the edges.
        assert!(mesh.vertices.iter().all(|v| v.normal.iter().any(|n| n.abs() > 125)));
    }
}

/// Extent of the lattice simulation measured back from the tip, nm.
pub const SAMPLE: Vec3 = Vec3::new(9., 5., 6.5);

/// Half-space intersection of {100}, {110} and {111} diamond planes.
/// Keep one three-face corner for the recorded recession experiment.
/// Coordinates in cubic cells, normalised by the half-width.
pub fn grain(corner: bool) -> Mesh {
    use glam::Mat3;
    let v = Vec3::new;
    let planes = [
        (Vec3::X, 420.),
        (-Vec3::X, 420.),
        (Vec3::Y, 420.),
        (-Vec3::Y, 420.),
        (Vec3::Z, 420.),
        (-Vec3::Z, 420.),
        (v(-1., 1., 1.), 460.),
        (v(-1., -1., 1.), 592.),
        (v(1., -1., 1.), 497.),
        (v(1., 1., -1.), 542.),
        (v(-1., 1., -1.), 538.),
        (v(1., -1., -1.), 649.),
        (v(-1., -1., -1.), 683.),
        (v(-1., 1., 0.), 621.),
        (v(0., -1., 1.), 594.),
        (v(1., 0., -1.), 655.),
        (v(-1., 0., 1.), 577.),
    ];
    let mut mesh = Mesh::default();
    for (normal, h) in planes {
        let mut vertices = Vec::new();
        for (i, (a, d)) in planes.iter().copied().enumerate() {
            for &(b, e) in &planes[..i] {
                let rows = Mat3::from_cols(normal, a, b).transpose();
                if rows.determinant().abs() < 0.5 {
                    continue;
                }
                let p = rows.inverse() * v(h, d, e);
                if planes.iter().all(|(n, f)| n.dot(p) <= f + 0.01) && !vertices.contains(&p) {
                    vertices.push(p);
                }
            }
        }
        if vertices.len() < 3 {
            continue;
        }
        let center = vertices.iter().sum::<Vec3>() / vertices.len() as f32;
        let n = normal.normalize();
        let (a, b) = n.any_orthonormal_pair();
        let angle = |p: Vec3| (p - center).dot(b).atan2((p - center).dot(a));
        vertices.sort_by(|p, q| angle(*p).total_cmp(&angle(*q)));
        let face: Vec<_> =
            vertices.into_iter().map(|p| mesh.push(Vertex::new(p / 420., n, Paint::Block))).collect();
        mesh.facet(&face);
    }
    if corner {
        let edge = Vec3::ONE - SAMPLE / (420. * crate::crystal::DIAMOND);
        for axis in 0..3 {
            mesh = mesh.divided(|p| p[axis] - edge[axis], None);
        }
        mesh.indices = mesh
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|tri| {
                tri.iter()
                    .any(|i| (Vec3::from(mesh.vertices[*i as usize].position) - edge).min_element() < -0.00001)
            })
            .flatten()
            .copied()
            .collect();
    }
    mesh
}

#[test]
fn the_sample_corner_fits_the_facets() {
    let full = grain(false);
    assert!(full.vertices.len() > 30);
    for mesh in [full, grain(true)] {
        assert_eq!(mesh.bounds().size(), Vec3::splat(2.));
        assert!(mesh.vertices.iter().all(|v| Vec3::from(v.position).is_finite()));
    }
}
