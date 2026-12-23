//! Everything that is built once: machine parts, products cut into blocks, molecular parts.
//!
//! Building takes a while, so a native tool does it ([`Library::build`]) and the app loads the result
//! ([`Library::from_bytes`]).

use std::sync::Arc;

use apm_geom::{
    Aabb, Atom, BlockGrid, Detail, Mesh, Paint, Product, Shape, Solid,
    machines::{self, GRIPPER, STAND, TABLE},
    mill::{self, Molecule},
    shape::layered,
};
use apm_md::{element::Element, structure::Role, traj::Trajectory};
use glam::{UVec3, Vec3};
use serde::{Deserialize, Serialize};

use crate::cut::{Fill, Layers};
use crate::frame::{Assets, AtomsId, MeshAsset, MeshId, Structure};

/// Largest product footprint in chamber units.
const FIT: Vec3 = Vec3::new(3.9 / 6.4, 0.30, 0.34);
/// Grid spacing relative to product length, for whole blocks and for the blocks inside them.
const BLOCK_DETAIL: f32 = 1.0 / 190.0;
const SUB_DETAIL: f32 = 1.0 / 330.0;
/// Shaved off every cut face, relative to product length, so neighbours never share a plane.
const GAP: f32 = 0.0004;

/// Mesh handles for the pieces of an arm at one level of detail.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct ArmKit {
    pub foot: MeshId,
    pub turret: MeshId,
    pub upper: MeshId,
    pub fore: MeshId,
    pub hand: MeshId,
}

/// Mesh handles for what is simple enough to look the same from near and far.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Fixtures {
    /// Floor, ceiling and back wall of a chamber.
    /// Without rails for arms, and with them.
    pub shell: [MeshId; 2],
    /// Its posts and beams.
    pub frame: MeshId,
    /// Stand-in for a wall of chambers too small to draw: their frames, and what is dark between them.
    pub mosaic: [MeshId; 2],
    /// Closes a chamber off from what is behind it.
    pub shutter: MeshId,
    /// A press for a line: its rod, and one of its pads.
    pub press: [MeshId; 2],
    /// Where the product grows.
    pub table: MeshId,
    /// Where a finished part waits.
    pub ledge: MeshId,
    /// Exit door of the outermost chamber.
    pub door: MeshId,
    /// Receiving area.
    pub dock: MeshId,
    /// Clean-room sleeve segment.
    pub sleeve: [MeshId; 2],
    /// What moves finished products out of a chamber.
    pub pusher: MeshId,
}

/// Mesh handles for blocks that are made of blocks.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Cubes {
    /// One whose parts follow the recipe for its paint.
    pub mixed: MeshId,
    /// One whose parts all have its paint, and follow the recipe themselves.
    pub plain: MeshId,
    /// The same two, for blocks of which there are only [`Layers`].
    pub cut: [MeshId; 2],
}

/// A part the last stage places, in chamber units relative to the product's stand.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlockKit {
    /// The block's surface, relative to `center`.
    pub mesh: MeshId,
    /// Centre of its cell in the finished product.
    pub center: Vec3,
    /// Half-size of its cell.
    pub half: Vec3,
    /// Where a gripper touches it, relative to `center`.
    pub grip: Vec3,
    /// Most common paint in each of its 27 cells; `None` where there is nothing.
    pub cells: Vec<Option<Paint>>,
    /// What the cells hold that are not one paint from face to face. Only for parts of blocks.
    pub cuts: Vec<(u8, Layers)>,
    /// The first and the last slice of cells along each axis that hold anything.
    pub span: [[u8; 2]; 3],
    /// For a block of the outermost product: its own 27 parts, in units of the feeder chamber.
    pub parts: Vec<Option<BlockKit>>,
}

/// A product ready to be built.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProductKit {
    /// Stable identifier.
    pub id: String,
    /// Name shown to people.
    pub name: String,
    /// Real length, m.
    pub length: f32,
    /// Chamber length, m: one chamber unit.
    pub chamber: f32,
    /// Outer size, chamber units.
    pub size: Vec3,
    /// Envelope volume by material, m³ (material index, volume).
    pub volumes: Vec<(u8, f64)>,
    /// The parts, by cell number `i + 3(j + 3k)`.
    pub blocks: Vec<Option<BlockKit>>,
}

/// Atom groups of the molecular mill. Lengths in nanometres.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct MillKit {
    pub rotor: AtomsId,
    pub axle: AtomsId,
    pub wall: AtomsId,
    pub cup: AtomsId,
    pub rail: AtomsId,
    pub pulley: AtomsId,
    pub wheel: AtomsId,
    pub panel: AtomsId,
    /// What is behind the panels, and what they look like from afar: a unit square facing +z.
    pub backing: MeshId,
    pub acetylene: AtomsId,
    pub dimer: AtomsId,
    pub hydrogens: AtomsId,
    /// Things that are not acetylene.
    pub impurities: [AtomsId; 3],
    /// A diamond cube, [`NANOBLOCK`] on a side.
    pub nanoblock: AtomsId,
}

/// Side of the smallest building block, nm: about a thousand atoms (C39).
pub const NANOBLOCK: f32 = 1.8;

impl MillKit {
    fn build(assets: &mut Assets) -> Self {
        let parts =
            [mill::rotor, mill::axle, mill::wall, mill::cup, mill::rail, mill::pulley, mill::wheel, mill::panel];
        let groups = parallel(parts.to_vec(), |part| carve_all(part()));
        let mut groups: [Vec<Atom>; 8] = groups.try_into().expect("one group per part");
        groups[7].retain(|atom| atom.position[2] > -0.15);
        let [rotor, axle, wall, cup, rail, pulley, wheel, panel] = groups.map(|atoms| assets.atoms(atoms));
        let square = Shape::block(Vec3::new(0.5, 0.5, 0.1), 0.0).painted(Paint::Slate);
        let backing = assets.plain(Mesh::of(&[square], Detail::light(0.05)));
        let mut molecule = |kind: Molecule| assets.atoms(kind.atoms());
        Self {
            acetylene: molecule(Molecule::Acetylene),
            dimer: molecule(Molecule::Dimer),
            hydrogens: molecule(Molecule::Hydrogens),
            impurities: [Molecule::CarbonDioxide, Molecule::Nitrogen, Molecule::Water].map(molecule),
            // Leave room for the hydrogen caps that will stick out.
            nanoblock: assets.atoms(carve_all(mill::nanoblock(Vec3::splat(0.5 * NANOBLOCK - 0.13)))),
            rotor,
            axle,
            wall,
            cup,
            rail,
            pulley,
            wheel,
            panel,
            backing,
        }
    }
}

/// A molecular dynamics run as the simulator leaves it.
#[derive(Clone, Debug)]
pub struct Footage {
    /// What it shows: `abstract`, `place` or `snap`.
    pub name: String,
    /// Every position at every moment.
    pub run: Trajectory,
    /// Named moments, by frame.
    pub events: Vec<(String, usize)>,
}

/// A recorded molecular dynamics run, played back by moving one group of atoms.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recording {
    /// What it shows: `abstract`, `place` or `snap`.
    pub name: String,
    /// The atoms, in the order of the recording.
    pub atoms: AtomsId,
    /// Named moments, as fractions of the whole.
    pub events: Vec<(String, f32)>,
    /// Every position at every moment. Stored apart from the other handles.
    #[serde(skip)]
    pub run: Arc<Trajectory>,
}

impl Recording {
    /// When something happens, as a fraction of the whole recording.
    pub fn event(&self, name: &str) -> f32 {
        let found = self.events.iter().find(|(event, _)| event == name);
        found.unwrap_or_else(|| panic!("{} has no event {name}", self.name)).1
    }

    /// Atoms at moment `t01` (0–1), nm, with +y up.
    pub fn atoms_at(&self, t01: f32) -> Vec<Atom> {
        let mut positions = Vec::with_capacity(self.run.atom_count());
        self.run.sample(t01, &mut positions);
        let looks = self.run.elements.iter().zip(&self.run.roles);
        let atom = |(&[x, y, z], (&element, &role)): (&[f32; 3], (&Element, &Role))| {
            // The recordings are in ångström, with z up.
            Atom::new(Vec3::new(x, z, -y) * 0.1, paint_of(element, role))
        };
        positions.iter().zip(looks).map(atom).collect()
    }
}

/// What is being moved stands out. Other carbon is told apart by whose it is.
fn paint_of(element: Element, role: Role) -> Paint {
    match (element, role) {
        (_, Role::Payload) => Paint::Coral,
        (Element::H, _) => Paint::Hydrogen,
        (_, Role::Tool) => Paint::Tool,
        (_, Role::Workpiece | Role::Anchor) => Paint::Carbon,
    }
}

/// Handles for everything in [`Assets`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Kits {
    /// Robot arms from finest to coarsest.
    pub arms: Vec<ArmKit>,
    /// Everything else in a chamber.
    pub fixtures: Fixtures,
    /// Upper arm and forearm for chambers too small for anything more.
    pub sticks: [MeshId; 2],
    /// Generic blocks: with rounded edges, and with sharp ones for where nobody can tell.
    pub cubes: [Cubes; 2],
    /// The molecular mill.
    pub mill: MillKit,
    /// Distance from the origin to the farthest point of each atom group, by [`AtomsId`].
    pub reach: Vec<f32>,
    /// Recorded molecular dynamics.
    pub lab: Vec<Recording>,
    /// Products, the car first.
    pub products: Vec<ProductKit>,
}

/// Narrowest chamber, in pixels, for each level of [`Kits::arms`].
const DETAIL_WIDTHS: [f32; 4] = [700.0, 260.0, 120.0, 0.0];
/// Narrowest chamber, in pixels, whose blocks have visibly rounded edges.
const ROUNDED: f32 = 100.0;

impl Kits {
    /// The arms for a chamber that appears `width` pixels wide.
    pub fn arm(&self, width: f32) -> &ArmKit {
        let level = DETAIL_WIDTHS.iter().position(|smallest| width >= *smallest);
        &self.arms[level.expect("the last level has no lower limit")]
    }

    /// The blocks for a chamber that appears `width` pixels wide.
    pub fn cubes(&self, width: f32) -> Cubes {
        self.cubes[usize::from(width < ROUNDED)]
    }

    /// The recording called `name`.
    pub fn recording(&self, name: &str) -> &Recording {
        self.lab
            .iter()
            .find(|recording| recording.name == name)
            .unwrap_or_else(|| panic!("no recording of {name}"))
    }
}

/// Assets and the handles to them.
#[derive(Clone, Debug)]
pub struct Library {
    /// What the renderer uploads.
    pub assets: Assets,
    /// How scenes refer to it.
    pub kits: Kits,
}

impl Library {
    /// Builds everything from scratch, around the given `footage`. Native only: it uses
    /// threads.
    pub fn build(footage: Vec<Footage>) -> Self {
        let mut assets = Assets::default();
        let arms = [
            Detail::light(0.0030),
            Detail::light(0.0060),
            Detail { cell: 0.0085, tolerance: 0.0020 },
            Detail { cell: 0.0085, tolerance: 0.0040 },
        ]
        .map(|detail| ArmKit::build(&mut assets, detail))
        .to_vec();
        let fixtures = Fixtures::build(&mut assets);
        let sticks = machines::sticks().map(|stick| assets.plain(Mesh::of(&[stick], Detail::light(0.01))));
        let sharp = Mesh::cuboid(Aabb::centered(Vec3::ZERO, Vec3::splat(0.5)), Paint::Block, &[]);
        let cubes = [machines::block(), sharp].map(|mesh| Cubes::build(&mut assets, &mesh));
        let mill = MillKit::build(&mut assets);
        let mut record = |Footage { name, run, events }: Footage| {
            let whole = (run.frame_count() - 1) as f32;
            let events = events.into_iter().map(|(event, frame)| (event, frame as f32 / whole)).collect();
            // Room for the atoms; their positions are filled in as they move.
            let atoms = assets.atoms(vec![Atom::new(Vec3::ZERO, Paint::Carbon); run.atom_count()]);
            Recording { name, atoms, events, run: Arc::new(run) }
        };
        let lab = footage.into_iter().map(&mut record).collect();
        let products =
            Product::catalogue().into_iter().map(|make| ProductKit::build(&mut assets, &make())).collect();
        let reach = assets.atoms.iter().map(|group| reach(group)).collect();
        Self { assets, kits: Kits { arms, fixtures, sticks, cubes, mill, reach, lab, products } }
    }
}

/// Distance from the origin to the farthest point of a group of atoms, none of which is wider than half a nanometre.
fn reach(group: &[Atom]) -> f32 {
    group.iter().map(|atom| Vec3::from(atom.position).length()).fold(0.0, f32::max) + 0.25
}

impl ArmKit {
    fn build(assets: &mut Assets, detail: Detail) -> Self {
        let pieces: [fn() -> Vec<Solid>; 5] =
            [machines::foot, machines::turret, machines::upper_arm, machines::forearm, machines::hand];
        let [foot, turret, upper, fore, hand] = pieces.map(|piece| assets.plain(Mesh::of(&piece(), detail)));
        Self { foot, turret, upper, fore, hand }
    }
}

impl Fixtures {
    fn build(assets: &mut Assets) -> Self {
        let mut plain = |solids: Vec<Solid>, cell| assets.plain(Mesh::of(&solids, Detail::light(cell)));
        Self {
            shell: [false, true].map(|rails| plain(machines::shell(rails), 0.006)),
            frame: plain(machines::frame(), 0.006),
            mosaic: machines::mosaic().map(|solids| plain(solids, 0.006)),
            shutter: plain(machines::shutter(), 0.006),
            press: machines::press().map(|solids| plain(solids, 0.006)),
            table: plain(machines::table(), 0.006),
            ledge: plain(machines::ledge(), 0.006),
            door: plain(machines::door(), 0.006),
            dock: plain(machines::dock(), 0.006),
            sleeve: machines::sleeve().map(|solids| plain(solids, 0.003)),
            pusher: plain(machines::pusher(), 0.006),
        }
    }
}

impl Cubes {
    fn build(assets: &mut Assets, mesh: &Mesh) -> Self {
        let [mixed, plain] = [0, 1].map(|plain| {
            let structure = Structure::Blocks { plain, bevelled: true };
            assets.mesh(MeshAsset { mesh: mesh.clone(), half: Vec3::splat(0.5), structure })
        });
        let cut = [0, 1].map(|plain| {
            let structure = Structure::Cut { plain };
            assets.mesh(MeshAsset { mesh: mesh.clone(), half: Vec3::splat(0.5), structure })
        });
        Self { mixed, plain, cut }
    }
}

impl ProductKit {
    fn build(assets: &mut Assets, product: &Product) -> Self {
        let size = product.bounds.size();
        let (solids, grid, scale) = fitted(product);
        let length = size.max_element() * scale;
        let cutter = Cutter { solids: &solids, gap: GAP * length };

        let whole = |at: UVec3| cutter.cut(&grid, at, Detail::light(BLOCK_DETAIL * length), false);
        let blocks: Vec<_> = parallel(grid.cells().collect(), |at| {
            let piece = whole(at)?;
            let inner = BlockGrid::even(piece.cell, 3);
            let parts: Vec<_> = inner
                .cells()
                .map(|sub| cutter.cut(&inner, sub, Detail::light(SUB_DETAIL * length), true))
                .collect();
            Some((piece, parts))
        });
        let blocks = blocks
            .into_iter()
            .map(|block| {
                let (piece, parts) = block?;
                let origin = Vec3::new(piece.cell.center().x, piece.cell.min.y, piece.cell.center().z);
                let parts =
                    parts.into_iter().map(|part| Some(part?.register(assets, origin, 3.0, 1, vec![]))).collect();
                Some(piece.register(assets, Vec3::ZERO, 1.0, 2, parts))
            })
            .collect();
        Self {
            id: product.id.into(),
            name: product.name.into(),
            length: size.max_element(),
            chamber: scale.recip(),
            size: size * scale,
            volumes: apm_geom::blocks::volumes(&product.solids, product.length() / 200.0)
                .into_iter()
                .map(|(material, volume)| (material as u8, volume))
                .collect(),
            blocks,
        }
    }

    /// Where the product stands when finished: centre of its underside, chamber units.
    pub const STAND: Vec3 = Vec3::new(STAND, TABLE, 0.0);
}

/// A product's solids and cuts in chamber units, standing on the origin, and how much it was shrunk.
fn fitted(product: &Product) -> (Vec<Solid>, BlockGrid, f32) {
    let scale = (FIT / product.bounds.size()).min_element();
    let foot = product.bounds.center().with_y(product.bounds.min.y);
    let place = |shape: &Shape| shape.clone().at(-foot).scaled(scale);
    let solid = |solid: &Solid| Solid {
        shape: place(&solid.shape),
        paint: solid.paint,
        decals: solid.decals.iter().map(|(region, paint)| (place(region), *paint)).collect(),
    };
    (product.solids.iter().map(solid).collect(), product.grid.moved(-foot, scale), scale)
}

/// Cuts pieces out of a product.
struct Cutter<'a> {
    solids: &'a [Solid],
    gap: f32,
}

/// One cut piece, not yet registered as an asset.
struct Piece {
    mesh: Mesh,
    cell: Aabb,
    grip: Vec3,
    cells: Vec<Option<Paint>>,
    cuts: Vec<(u8, Layers)>,
}

/// The first and the last slice of cells along each axis in which any of the 27 cells is `occupied`.
fn span(occupied: impl Fn(usize) -> bool) -> [[u8; 2]; 3] {
    [1, 3, 9].map(|stride| {
        let slices = || (0..27).filter(|&cell| occupied(cell)).map(|cell| (cell / stride % 3) as u8);
        [slices().min().unwrap_or(0), slices().max().unwrap_or(2)]
    })
}

impl BlockKit {
    /// Fills in its [`Self::span`].
    fn spanned(mut self) -> Self {
        self.span = match self.parts.is_empty() {
            true => span(|cell| self.fill(cell) != Fill::Empty),
            false => span(|cell| self.parts[cell].is_some()),
        };
        self
    }

    /// What there is in one of its 27 cells.
    pub fn fill(&self, cell: usize) -> Fill {
        let cut = self.cuts.iter().find(|(number, _)| usize::from(*number) == cell);
        cut.map_or(self.cells[cell].map_or(Fill::Empty, Fill::Full), |(_, layers)| Fill::Cut(*layers))
    }
}

impl Cutter<'_> {
    /// Cuts out one cell of `grid`. With `layers`, finds out how the surface runs through its own cells.
    fn cut(&self, grid: &BlockGrid, at: UVec3, detail: Detail, layers: bool) -> Option<Piece> {
        let block = grid.block(self.solids, at, detail, self.gap)?;
        let grip = self.grip(block.cell);
        let (cells, cuts) = self.contents(block.cell, layers);
        Some(Piece { mesh: block.mesh, cell: block.cell, grip, cells, cuts })
    }

    /// Finds a good place to hold the piece: high up, near the middle.
    fn grip(&self, cell: Aabb) -> Vec3 {
        const N: u32 = 9;
        let (center, half) = (cell.center(), 0.5 * cell.size());
        samples(cell, N)
            .filter(|&p| self.solids.iter().any(|solid| solid.shape.distance(p) < 0.0))
            .map(|p| p - center)
            .max_by(|a, b| {
                let score = |p: Vec3| p.y / half.y - 0.9 * (p / half * Vec3::new(1.0, 0.0, 1.0)).length();
                score(*a).total_cmp(&score(*b))
            })
            .map_or(Vec3::Y * half.y, |p| p + Vec3::Y * half.y / N as f32)
    }

    /// The main paint in each of a block's 27 cells. With `layers`, also what is in those that hold more than one.
    fn contents(&self, block: Aabb, layers: bool) -> (Vec<Option<Paint>>, Vec<(u8, Layers)>) {
        let grid = BlockGrid::even(block, 3);
        let mut cells: Vec<_> = grid.cells().map(|at| self.main_paint(grid.cell(at))).collect();
        let mut cuts = Vec::new();
        for (cell, at) in grid.cells().enumerate().filter(|_| layers) {
            let bounds = grid.cell(at);
            let paint = |p: Vec3| self.solids.iter().find(|s| s.shape.distance(p) < 0.0).map(|s| s.paint_at(p));
            // Stretched, so that the outer samples lie on the faces, less a hair.
            let mut points = samples(Aabb::centered(bounds.center(), 0.5 * bounds.size() * 1.24), 5);
            if points.all(|p| paint(p) == cells[cell]) {
                continue;
            }
            match Layers::fit(|p| paint(bounds.center() + 0.5 * bounds.size() * p)).0 {
                Fill::Empty => cells[cell] = None,
                Fill::Full(paint) => cells[cell] = Some(paint),
                Fill::Cut(layers) => cuts.push((cell as u8, layers)),
            }
        }
        (cells, cuts)
    }

    /// The paint that fills most of a cell, unless the cell is nearly empty.
    fn main_paint(&self, cell: Aabb) -> Option<Paint> {
        const N: u32 = 5;
        let mut counts = [0u32; Paint::COUNT];
        for p in samples(cell, N) {
            if let Some(solid) = self.solids.iter().find(|solid| solid.shape.distance(p) < 0.0) {
                counts[solid.paint_at(p) as usize] += 1;
            }
        }
        let (count, paint) =
            Paint::ALL.iter().map(|&paint| (counts[paint as usize], paint)).max_by_key(|c| c.0)?;
        (count > 3).then_some(paint)
    }
}

/// Centres of `n`³ equal sub-cells.
fn samples(cell: Aabb, n: u32) -> impl Iterator<Item = Vec3> {
    (0..n.pow(3)).map(move |i| {
        let at = UVec3::new(i % n, i / n % n, i / (n * n)).as_vec3() + 0.5;
        cell.min + at / n as f32 * cell.size()
    })
}

impl Piece {
    /// Adds the mesh to `assets`, measured from `origin` and magnified by `zoom`.
    fn register(
        self,
        assets: &mut Assets,
        origin: Vec3,
        zoom: f32,
        plain: u8,
        parts: Vec<Option<BlockKit>>,
    ) -> BlockKit {
        let half = 0.5 * self.cell.size() * zoom;
        let mut mesh = self.mesh;
        for vertex in &mut mesh.vertices {
            vertex.position = vertex.position.map(|x| x * zoom);
        }
        BlockKit {
            mesh: assets.mesh(MeshAsset { mesh, half, structure: Structure::Blocks { plain, bevelled: false } }),
            center: (self.cell.center() - origin) * zoom,
            half,
            grip: within_reach(self.grip * zoom, half),
            cells: self.cells,
            cuts: self.cuts,
            span: Default::default(),
            parts,
        }
        .spanned()
    }
}

/// Moves a grip inwards until the whole hand is above the part, so that it cannot touch a neighbour.
pub(crate) fn within_reach(grip: Vec3, half: Vec3) -> Vec3 {
    let room = (half - GRIPPER).max(Vec3::ZERO);
    Vec3::new(grip.x.clamp(-room.x, room.x), grip.y, grip.z.clamp(-room.z, room.z))
}

/// Maps over `items` on all cores, keeping their order.
fn parallel<T: Send + Sync + Copy, R: Send>(items: Vec<T>, work: impl Fn(T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(items.len());
    let mut results: Vec<(usize, R)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        match items.get(index) {
                            Some(&item) => mine.push((index, work(item))),
                            None => return mine,
                        }
                    }
                })
            })
            .collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("worker finished")).collect()
    });
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// Carves painted solids into one group of atoms. Lengths in nanometres.
fn carve_all(solids: Vec<(Shape, Paint)>) -> Vec<Atom> {
    let solids = layered(solids.into_iter().map(|(shape, paint)| shape.painted(paint)).collect());
    let mut atoms: Vec<Atom> =
        solids.iter().flat_map(|solid| apm_geom::carve(&solid.shape, solid.paint)).collect();
    apm_geom::crystal::bake_openness(&mut atoms);
    atoms
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The car's kit with everything but the meshes, quick enough for tests.
    pub(crate) fn outline_of_car() -> ProductKit {
        let car = Product::catalogue()[0]();
        let (solids, grid, scale) = fitted(&car);
        let cutter = Cutter { solids: &solids, gap: 0.0 };
        let kit = |cell: Aabb, origin: Vec3, zoom: f32| {
            let half = 0.5 * cell.size() * zoom;
            let (cells, cuts) = cutter.contents(cell, zoom > 1.0);
            cells.iter().any(Option::is_some).then(|| {
                BlockKit {
                    mesh: MeshId(0),
                    center: (cell.center() - origin) * zoom,
                    half,
                    grip: within_reach(cutter.grip(cell) * zoom, half),
                    cells,
                    cuts,
                    span: Default::default(),
                    parts: vec![],
                }
                .spanned()
            })
        };
        let block = |at: UVec3| {
            let cell = grid.cell(at);
            let origin = cell.center().with_y(cell.min.y);
            let inner = BlockGrid::even(cell, 3);
            let parts = inner.cells().map(|at| kit(inner.cell(at), origin, 3.0)).collect();
            Some(BlockKit { parts, ..kit(cell, Vec3::ZERO, 1.0)? }.spanned())
        };
        ProductKit {
            id: car.id.into(),
            name: car.name.into(),
            length: car.length(),
            chamber: scale.recip(),
            size: car.bounds.size() * scale,
            volumes: vec![],
            blocks: parallel(grid.cells().collect(), block),
        }
    }

    #[test]
    fn files_round_trip() {
        let mut assets = Assets::default();
        let id = assets.mesh(MeshAsset {
            mesh: machines::block(),
            half: Vec3::ONE,
            structure: Structure::Blocks { plain: 1, bevelled: false },
        });
        let mill = MillKit::build(&mut assets);
        let kits = Kits {
            arms: vec![ArmKit { foot: id, turret: id, upper: id, fore: id, hand: id }],
            fixtures: Fixtures {
                shell: [id; 2],
                frame: id,
                mosaic: [id; 2],
                shutter: id,
                press: [id; 2],
                table: id,
                ledge: id,
                door: id,
                dock: id,
                sleeve: [id; 2],
                pusher: id,
            },
            sticks: [id; 2],
            cubes: [Cubes { mixed: id, plain: id, cut: [id; 2] }; 2],
            mill,
            reach: vec![],
            lab: vec![],
            products: vec![outline_of_car()],
        };
        let library = Library { assets, kits };
        let again = Library::from_bytes(&library.to_bytes()).unwrap();
        assert_eq!(again.assets.atoms, library.assets.atoms);
        assert!(Library::from_bytes(&library.to_bytes()[..100]).is_err());
    }
}
