//! Partition the same surfaces the builder delivers. All dimensions here
//! are in chamber units, apart from the car layout, which is in metres.
use crate::{
    Frame, Instance, Library, MeshId,
    ease::ramp,
    library::{Kits, ProductKit},
    shot::{Orbit, Shot, Viewport},
    story::Status,
};
use apm_geom::{Mesh, Paint};
use glam::{Affine3A, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub(crate) enum Part {
    Body,
    Wheel,
    Door,
    Pane,
    Lid,
    Seat,
    Motor,
    Battery,
    Controls,
    Harness,
    Lamp,
    Panel,
    Roof,
    Engine,
    Rotor,
    Tile,
    Guard,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Unit {
    pub mesh: MeshId,
    pub part: Part,
    pub side: f32,
    pub end: f32,
    pub grip: Vec3,
    pub supports: Vec<Vec3>,
}
use Part::*;

fn boundary(product: &ProductKit, paint: Paint, at: Vec3) -> (Part, i32, i32) {
    let p = at * product.chamber;
    let side = p.z.signum() as i32;
    let end = p.x.signum() as i32;

    let z = p.z.abs();

    // Each rule describes a surface in product coordinates. All products
    // use the same part collector and the same axial withdrawals.
    match (product.id.as_str(), paint) {
        ("drone", Paint::Motor | Paint::Ivory) => (Rotor, end, side),
        ("drone", Paint::Battery) => (Battery, 0, 0),
        ("house", Paint::Solar) => (Roof, 0, 0),
        ("house", Paint::Frame) if p.y > 3.1 - 0.54 * z => (Roof, 0, 0),
        ("house", Paint::Window) if p.x > 1.9 && z < 1.45 => (Panel, 1, 0),
        ("house", Paint::Window) => (Panel, 0, side),
        ("rocket", Paint::Motor) => (Engine, -1, 0),
        ("rocket", Paint::Frame) if p.x < -2.54 && z.hypot(p.y - 1.74) < 0.48 => (Engine, -1, 0),
        ("chip", Paint::Computer | Paint::Mustard | Paint::Conductor) if p.y > 0.0074 => (Tile, end, side),
        ("humanoid", Paint::Motor) => (Motor, end, side),
        ("factory", Paint::Ivory | Paint::Slate | Paint::Motor | Paint::Conductor | Paint::Mustard) => {
            (Motor, end, side)
        }
        ("factory", Paint::Cushion) => (Panel, 0, side),
        _ => (Body, 0, 0),
    }
}

mod car;
type Groups = BTreeMap<(Part, i32, i32), Mesh>;

/// Cut whole triangles into bins. Split at access edges before calling this.
fn collect(groups: &mut Groups, source: &Mesh, key: impl Fn(Vec3, Paint) -> Option<((Part, i32, i32), Paint)>) {
    let mut indices = BTreeMap::new();
    for tri in source.indices.as_chunks::<3>().0 {
        let center = tri.iter().map(|&i| Vec3::from(source.vertices[i as usize].position)).sum::<Vec3>() / 3.;
        let paint = Paint::ALL[source.vertices[tri[0] as usize].paint[0] as usize];
        let Some((key, paint)) = key(center, paint) else { continue };
        let mesh = groups.entry(key).or_default();
        for &i in tri {
            let index = *indices.entry((key, i, paint as u8)).or_insert_with(|| {
                let mut v = source.vertices[i as usize];
                v.paint[0] = paint as u8;
                mesh.vertices.push(v);
                mesh.vertices.len() as u32 - 1
            });
            mesh.indices.push(index);
        }
    }
}

impl Unit {
    fn new((part, end, side): (Part, i32, i32), mesh: &Mesh) -> Self {
        let mut unit =
            Self { part, end: end as f32, side: side as f32, mesh: MeshId(0), grip: Vec3::ZERO, supports: vec![] };
        let bounds = mesh.bounds();
        let center = (bounds.min + bounds.max) * 0.5;
        let extent = bounds.size().max_element();
        // Clamp at a vertex, preferring the middle of the outer face.
        let contact = |axis: Vec3, goal: Vec3| {
            let score = |p: Vec3| p.dot(axis) * extent - 0.74 * (p - goal).length_squared();
            mesh.vertices
                .iter()
                .map(|v| Vec3::from(v.position))
                .max_by(|a, b| score(*a).total_cmp(&score(*b)))
                .unwrap()
        };
        // Cast through the group box to the outermost actual surface.
        // Offset glazing a little along its width so its guide clears
        // the door guide. A hollow centre falls back to a vertex.
        let axis = unit.axis();
        let target =
            center + if part == Pane && side != 0 { Vec3::X * 0.22 * bounds.size().x } else { Vec3::ZERO };
        unit.grip = mesh
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|tri| {
                let [a, b, c] = tri.map(|i| Vec3::from(mesh.vertices[i as usize].position) - target);
                let cross = |p: Vec3, q: Vec3| axis.dot(p.cross(q));
                let weight = Vec3::new(cross(b, c), cross(c, a), cross(a, b));
                let w = weight / weight.element_sum();
                (w.is_finite() && w.min_element() >= -1e-5).then(|| target + w.x * a + w.y * b + w.z * c)
            })
            .max_by(|a, b| axis.dot(*a).total_cmp(&axis.dot(*b)))
            .unwrap_or_else(|| contact(axis, target));
        if part == Body {
            for x in [-1., 1.] {
                for z in [-1., 1.] {
                    let target = center + Vec3::new(x, -1., z) * bounds.size() * 0.41;
                    unit.supports.push(contact(-Vec3::Y, target));
                }
            }
        }
        unit
    }
    fn axis(&self) -> Vec3 {
        match self.part {
            Battery | Harness => -Vec3::Y,
            Panel | Engine => Vec3::Z * self.side + Vec3::X * self.end,
            Pane if self.side == 0. => Vec3::Y,
            Guard | Door | Pane | Seat | Motor | Wheel | Controls => Vec3::Z * self.side,
            _ => Vec3::Y,
        }
    }
}

// A material group may contain several motors or rows of cells.
// Split its projection at empty bands and clamp each island independently.
fn clamps(mesh: &Mesh, dir: Vec3) -> Vec<Vec3> {
    let mut groups = vec![
        mesh.indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|tri| tri.map(|i| Vec3::from(mesh.vertices[i as usize].position)))
            .collect::<Vec<_>>(),
    ];
    for d in 0..3 {
        if dir[d] != 0. {
            continue;
        }
        let mut rows = Vec::new();
        for mut group in groups {
            let min = |t: &[Vec3; 3]| t[0][d].min(t[1][d]).min(t[2][d]);
            group.sort_unstable_by(|a, b| min(a).total_cmp(&min(b)));
            let mut row = vec![];
            let mut last = f32::NEG_INFINITY;
            for tri in group {
                if !row.is_empty() && min(&tri) > last + 0.0015 {
                    rows.push(std::mem::take(&mut row));
                }
                for p in tri {
                    last = last.max(p[d]);
                }
                row.push(tri);
            }
            rows.push(row);
        }
        groups = rows;
    }
    if groups.len() == 1 {
        return vec![];
    }
    groups
        .into_iter()
        .map(|points| {
            let points = points.as_flattened();
            let low = points.iter().copied().reduce(Vec3::min).unwrap();
            let high = points.iter().copied().reduce(Vec3::max).unwrap();
            let score = |p: Vec3| p.dot(dir) * (high - low).length() - (p - (low + high) * 0.5).length_squared();
            *points.iter().max_by(|a, b| score(**a).total_cmp(&score(**b))).unwrap()
        })
        .collect()
}

impl Library {
    pub(crate) fn equip(&mut self) {
        self.kits.grain = Some([false, true].map(|corner| self.assets.plain(apm_geom::mesh::grain(corner))));
        self.kits.round =
            Some(self.assets.plain(Mesh::spike([-Vec3::Z * 0.5, Vec3::Z * 0.5], [0.5; 2], 24, Paint::Ivory)));
        for product in &mut self.kits.products {
            let mut groups = Groups::new();
            if product.id == "car" {
                groups = car::parts();
                for mesh in groups.values_mut() {
                    for v in &mut mesh.vertices {
                        v.position = (Vec3::from(v.position) / product.chamber).into();
                    }
                }
            } else {
                for block in product.blocks.iter().flatten() {
                    let mut source = self.assets.meshes[block.mesh.0 as usize].mesh.clone();
                    source.translate(block.center);
                    collect(&mut groups, &source, |p, paint| Some((boundary(product, paint, p), paint)));
                }
            }
            for (key, mesh) in groups {
                let mut unit = Unit::new(key, &mesh);
                if product.id != "car" && unit.part != Body {
                    unit.supports = clamps(&mesh, unit.axis());
                }
                unit.mesh = self.assets.mesh(crate::frame::MeshAsset {
                    mesh,
                    half: product.size,
                    structure: crate::Structure::Blocks { bevelled: false },
                });
                product.service.push(unit);
            }
        }
    }
}

pub(crate) mod rack;

/// Bench diagrams, with geometry in the local coordinates of the specimen.
pub(crate) struct Bench<'a> {
    pub out: &'a mut Frame,
    pub kits: &'a Kits,
    pub base: Affine3A,
}
impl Bench<'_> {
    pub fn mesh(&mut self, id: MeshId, at: Vec3, size: Vec3, turn: Quat, paint: Paint) {
        let pose = Affine3A::from_scale_rotation_translation(size, turn, at);
        self.out.draw(id, Instance::new(self.base * pose).paint(paint).tag(800_000 + paint as u32));
    }
    pub fn block(&mut self, at: Vec3, size: Vec3, paint: Paint) {
        self.mesh(self.kits.mill.slab, at, size, Quat::IDENTITY, paint);
    }
    pub fn bar(&mut self, a: Vec3, b: Vec3, d: f32, paint: Paint) {
        self.strut(self.kits.mill.slab, a, b, d, paint)
    }
    pub fn rod(&mut self, a: Vec3, b: Vec3, d: f32, paint: Paint) {
        self.strut(self.kits.round.unwrap_or(self.kits.mill.slab), a, b, d, paint)
    }
    fn strut(&mut self, id: MeshId, a: Vec3, b: Vec3, d: f32, paint: Paint) {
        let axis = b - a;
        if axis.length() > 1e-6 {
            self.mesh(
                id,
                (a + b) * 0.5,
                Vec3::new(d, d, axis.length()),
                Quat::from_rotation_arc(Vec3::Z, axis.normalize()),
                paint,
            );
        }
    }
}

impl ProductKit {
    // A rectangular gantry and travelling crossheads. Its proportions and
    // contact points come from the plan and the meshes, in chamber units.
    fn service_frame(&self, b: &mut Bench, t: f32, center: Vec3, half: Vec3) {
        use Paint::*;
        let v = Vec3::new;
        let low = center - half;
        let high = center + half;
        for x in [low.x, high.x] {
            for z in [low.z, high.z] {
                b.bar(v(x, low.y, z), v(x, high.y, z), 0.008, Slate);
            }
            for y in [low.y, high.y] {
                b.bar(v(x, y, low.z), v(x, y, high.z), 0.007, Slate);
            }
        }
        for z in [low.z, high.z] {
            for y in [low.y, high.y] {
                b.bar(v(low.x, y, z), v(high.x, y, z), 0.007, Slate);
            }
        }
        for unit in &self.service {
            let axis = unit.axis();
            let delay = if matches!(unit.part, Panel | Part::Battery) { 0.31 } else { 0.05 };
            let move_by = if unit.part == Body { Vec3::ZERO } else { axis * 0.121 * ramp(delay, delay + 0.64, t) };
            b.out.draw(unit.mesh, Instance::new(b.base * Affine3A::from_translation(move_by)).tag(unit.mesh.0));
            let mut support = |point: Vec3, dir: Vec3| {
                let foot = point + (center + half * dir - point) * dir.abs();
                let transverse = if dir.y != 0. { Vec3::X } else { Vec3::Y };
                let mid = foot + (center - foot) * transverse;
                let side = transverse * half;
                b.bar(mid - side, mid + side, 0.004, Slate);
                b.rod(point, foot, 0.006, Ivory);
                b.block(point + dir * 0.006, Vec3::splat(0.023) - dir.abs() * 0.010, Mustard);
                b.block(foot, Vec3::splat(0.015), Slate);
            };
            if unit.part == Body {
                for foot in &unit.supports {
                    support(*foot, -Vec3::Y);
                }
            } else if unit.supports.is_empty() {
                support(unit.grip + move_by, axis);
            } else {
                for at in &unit.supports {
                    support(*at + move_by, axis);
                }
            }
        }
    }

    /// The grown shell retained on the test rig and in storage.
    pub fn body_mesh(&self) -> MeshId {
        debug_assert_eq!(self.service[0].part, Body);
        self.service[0].mesh
    }

    /// Exploded view. The body keeps one transform for the whole operation.
    /// The car follows the bay's extraction order. Other plans give just
    /// the service boundary, so we show the direction of removal.
    pub fn show_service(&self, kits: &Kits, t: f32, view: &Viewport, orbit: &Orbit, out: &mut Frame) -> Status {
        let car = self.id == "car";
        let size = self.size;
        let scale = if car { self.chamber.recip() } else { 1. };
        let (center, half) = if car {
            (Vec3::Y * 1.02 * scale, Vec3::new(2.25, 1.87, 2.2) * scale)
        } else {
            let mut lo = Vec3::new(-0.041, -0.073, -0.041);
            let mut hi = Vec3::splat(0.043);
            for u in self.service.iter().filter(|u| u.part != Body) {
                lo = lo.min(0.16 * u.axis());
                hi = hi.max(0.16 * u.axis());
            }
            (Vec3::Y * size.y * 0.5 + (lo + hi) * 0.5, (size + hi - lo) * 0.5)
        };
        let shot = Shot::new(center, half * 1.056, [21., 39.], [16., 23.]);
        let (eye, camera, _) = shot.frame(view, orbit);
        out.clear();
        out.veil = 0.;
        out.camera = camera;
        out.nanometres = self.chamber * 1e9;
        let base = Affine3A::from_translation(-eye) * Affine3A::from_scale(Vec3::splat(scale));
        let mut b = Bench { out, kits, base };
        if car {
            let pose = rack::Pose::bench(0.31 + 0.69 * t);
            pose.show(&mut b, &self.service, self.chamber);
        } else {
            self.service_frame(&mut b, t, center, half);
        }
        let width = 2. * (0.5 * camera.fov_y).tan() * view.aspect * camera.focus;
        Status {
            view_width: f64::from(width * self.chamber),
            place: format!("{} · service view", self.name),
            hertz: None,
            parallel: None,
            clock: 1.,
            style: None,
            legend: Vec::new(),
            idle: false,
        }
    }
}

#[test]
fn the_service_boundary_keeps_one_body_per_plan() {
    let products = crate::library::tests::cut_products();
    for p in products {
        assert_eq!(p.service.iter().filter(|u| u.part == Body).count(), 1);
        assert!(p.service.len() > 1, "{}", p.name);
        if p.id == "car" {
            // The brake packs are on their own demonstration stand.
            let fittings: usize =
                apm_core::body::PARTS.iter().filter(|item| item.name != "Brake bank").map(|item| item.count).sum();
            assert_eq!(p.service.len(), 1 + fittings);
            for u in &p.service {
                assert_eq!(u.travel(0.), Vec3::ZERO);
                assert_eq!(u.travel(1.) == Vec3::ZERO, u.part == Body);
            }
        }
    }
}
