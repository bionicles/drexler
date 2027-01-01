//! Everything that is built once: machine parts, products cut into blocks, molecular parts.
//!
//! Building takes a while, so a native tool does it ([`Library::build`]) and the app loads the result
//! ([`Library::from_bytes`]).

use std::{collections::HashSet, sync::Arc};

use apm_geom::{
    Aabb, Atom, BlockGrid, Crystal, Detail, Mesh, Paint, Product, Shape, Solid, latch,
    machines::{self, GRIPPER, STAND, TABLE},
    mill::{self, Molecule},
    products::Wheel,
    shape::layered,
};
use apm_md::build::ridge_tool::{self, Kind, Part as ToolPart, ridge_tool};
use glam::{IVec3, UVec3, Vec3};
use serde::{Deserialize, Serialize};

use crate::cut::{Fill, Layers};
use crate::factory::latch::KEY;
use crate::frame::{Assets, AtomsId, MeshAsset, MeshId, Structure};
use crate::layer::{Hand, Layer};
use crate::recording::Recording;
use crate::surface::relaxed;
use crate::takers;
use crate::wearing::Wearing;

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
    /// The same with nothing in it.
    pub room: MeshId,
    /// Its posts and beams.
    pub frame: MeshId,
    /// Stand-in for a wall of chambers too small to draw: their frames, and what is dark between them.
    pub mosaic: [MeshId; 2],
    /// Closes a chamber off from what is behind it.
    pub shutter: MeshId,
    /// A travelling crossbeam and one of its shoes.
    pub press: [MeshId; 2],
    /// Where the product grows.
    pub table: MeshId,
    /// Where a finished part waits.
    pub ledge: MeshId,
    /// A frame in pieces, a portal and a beam, and the bare room in it, for passing them quickly.
    pub passed: [MeshId; 2],
    /// See [`passed`](Self::passed).
    pub bare: MeshId,
    /// The bare room and the table when they are less than [`machines::AFAR`] pixels wide.
    pub afar: [MeshId; 2],
    /// The front of a box, for what is seen from there only.
    pub front: MeshId,
    /// Wall at the exit of the outermost chamber.
    pub end_wall: MeshId,
    /// Half of the door in it.
    pub door: MeshId,
    /// Receiving area.
    pub dock: MeshId,
    /// What stands behind the factory, without its fans, and one of these.
    pub outside: [MeshId; 2],
    /// Clean-room sleeve: a hoop, the cloth up to the next, and the lid.
    pub sleeve: [MeshId; 3],
    /// What moves finished products out of a chamber.
    pub pusher: MeshId,
    /// Blocks with slots in their front, and their rails, in cubes of size 1: see [`latch::FITTED`].
    pub fitted: [(MeshId, Option<MeshId>); 6],
    /// The latch between two blocks, in nanometres: see [`apm_geom::latch::parts`].
    pub latch: [MeshId; 4],
}

/// Mesh handles for blocks that are made of blocks.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Cubes {
    /// A full one.
    pub full: MeshId,
    /// One of which there are only [`Layers`].
    pub cut: MeshId,
}

impl Cubes {
    /// For working out where blocks go without drawing them.
    pub const NONE: Self = Self { full: MeshId(0), cut: MeshId(0) };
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
    /// Centres of the cradle pads at first contact, relative to the cell centre.
    pub feet: Vec<Vec3>,
    /// Highest point under the travelling shoe.
    pub crown: Vec3,
    /// If it consists of loose pieces: from where to where bolts hold them together while it is on its way.
    pub locks: Vec<[Vec3; 2]>,
    /// What turns in it. That is not part of `mesh`.
    pub wheel: Option<WheelKit>,
}

/// A wheel in a block.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WheelKit {
    /// Its surface, relative to the centre of the block.
    pub mesh: MeshId,
    /// A point on its axis, relative to that too.
    pub axle: Vec3,
    /// How far that is above the ground.
    pub radius: f32,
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

/// A machine part made of atoms, and solids of the same shape for when they are too small to be told apart.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Part {
    /// Its atoms.
    pub atoms: AtomsId,
    /// The solid, a rough one for when it is small itself, and what is left of it when it is tiny.
    pub meshes: [MeshId; 3],
}

/// The states of the tools on the drums, each pointing down with the middle of its load at the origin.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Tools {
    /// For pairs of carbon atoms, for each [`Hand`]: with one, and without.
    pub pair: [[AtomsId; 2]; 2],
    /// Of the same tool, what goes on above the end that has been simulated.
    pub holder: [AtomsId; 2],
}

/// What fetches the hydrogens of what a tool has been given: see [`takers`]. Everything points down.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Takers {
    /// What holds a taker, and the arm with the germanium atom.
    pub post: AtomsId,
    /// See above.
    pub arm: AtomsId,
    /// One carbon atom of a tool, a taker, or what they hold.
    pub carbon: [AtomsId; 2],
    /// Crystals of germanium, by how many of their places have been filled, and by how many of a full one have been emptied.
    pub crystal: [[AtomsId; takers::PLACES + 1]; 2],
}

/// Parts of the molecular mill. Lengths in nanometres.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct MillKit {
    pub rotor: Part,
    pub axle: Part,
    /// Without its tools, except for the rougher solids.
    pub drum: Part,
    /// A wheel for takers. Only its solids have them.
    pub hub: Part,
    /// Where the chain with the crystals turns.
    pub sprocket: Part,
    /// One of its tools, as a solid.
    pub tool: MeshId,
    /// With pockets for molecules that lie across it.
    pub roller: Part,
    pub tools: Tools,
    pub takers: Takers,
    pub bulkhead: MeshId,
    /// A cube one unit wide, for everything that is just a box.
    pub slab: MeshId,
    /// What holds the journal of a drum or a roller: see [`mill::bearing`].
    pub bearing: MeshId,
    pub acetylene: AtomsId,
    pub hydrogen: AtomsId,
    /// Feels whether all atoms are where they belong.
    pub needle: Part,
    /// Two carbon atoms where one should stand on the other's place. The lower is at the origin.
    pub upright: AtomsId,
    /// What there is in the oven, and what leaves a block there.
    pub oxygen: AtomsId,
    pub monoxide: AtomsId,
    /// Things that are not acetylene.
    pub impurities: [AtomsId; 3],
}

impl MillKit {
    fn build(assets: &mut Assets) -> Self {
        let near = [
            mill::rotor(),
            mill::axle(),
            mill::drum(),
            mill::roller(),
            mill::hub(),
            mill::sprocket(),
            mill::needle(),
        ];
        let groups = parallel((0..near.len()).collect(), |n| relaxed(Crystal::carve(&near[n])));
        /// Shapes say where the middles of atoms may be. From afar, it is their outsides that one sees.
        const ATOM: f32 = 0.10;
        let mesh_of = |parts: Vec<(Shape, Paint)>, detail: Detail| {
            let parts = parts.into_iter().map(|(shape, paint)| (shape.swell(ATOM), paint));
            Mesh::of(&layered(parts.map(|(shape, paint)| shape.painted(paint)).collect()), detail)
        };
        // Solids for when atoms are too small to be seen.
        let levels = [Detail { cell: 0.30, tolerance: 0.15 }, Detail { cell: 0.45, tolerance: 0.40 }];
        let mut meshes = near.map(|parts| {
            let [fine, rough] = levels.map(|detail| mesh_of(parts.clone(), detail));
            let tiny = rough.clone();
            [fine, rough, tiny]
        });
        const DRUM: usize = 2;
        const ROLLER: usize = 3;
        const HUB: usize = 4;
        meshes[DRUM][2] = mill::drum_afar();
        meshes[ROLLER][2] = mill::roller_afar();
        meshes[HUB] = [Some(5), Some(3), None].map(mill::hub_afar);
        // From afar, the sockets are hidden under the tools.
        meshes[DRUM][1] = mesh_of(mill::drum()[..1].to_vec(), levels[1]);
        mill::rows().for_each(|z| meshes[DRUM][1].append(&mill::tools(z, 4)));
        const NEEDLE: usize = 6;
        meshes[NEEDLE] = [0; 3].map(|_| mill::needle_afar());
        let tool = assets.plain(mill::tool());
        let meshes = meshes.map(|levels| levels.map(|mesh| assets.plain(mesh)));
        let bulkhead = assets.plain(mesh_of(mill::bulkhead(), Detail { cell: 0.4, tolerance: 0.14 }));
        let bearing = assets.plain(mesh_of(mill::bearing(), Detail { cell: 0.1, tolerance: 0.01 }));
        let half = Vec3::splat(0.5);
        let mesh = Mesh::cuboid(Aabb::centered(Vec3::ZERO, half), Paint::Ivory, &[]);
        let slab = assets.mesh(MeshAsset { mesh, half, structure: Structure::None });
        let mut groups = groups.into_iter();
        let [rotor, axle, drum, roller, hub, sprocket, needle] = meshes
            .map(|meshes| Part { atoms: assets.atoms(groups.next().expect("a group for each part")), meshes });
        let mut molecule = |kind: Molecule| assets.atoms(kind.atoms());
        let (acetylene, hydrogen) = (molecule(Molecule::Acetylene), molecule(Molecule::Hydrogen));
        let impurities = [Molecule::CarbonDioxide, Molecule::Nitrogen, Molecule::Water].map(&mut molecule);
        let [oxygen, monoxide] = [Molecule::Dioxygen, Molecule::CarbonMonoxide].map(&mut molecule);
        let mut of_pair_tool = |hand: Hand, wanted: &dyn Fn(ToolPart) -> bool| {
            let atoms = pair_tool().into_iter().filter(|atom| wanted(atom.part));
            assets.atoms(atoms.map(|atom| ToolAtom { at: hand.turn_around(atom.at), ..atom }.drawn()).collect())
        };
        let tools = Tools {
            pair: Hand::BOTH.map(|hand| {
                [
                    of_pair_tool(hand, &|part| part != ToolPart::Cut),
                    of_pair_tool(hand, &|part| !matches!(part, ToolPart::Cut | ToolPart::Pair)),
                ]
            }),
            holder: Hand::BOTH.map(|hand| of_pair_tool(hand, &|part| part == ToolPart::Rest)),
        };
        let takers = Takers {
            post: assets.atoms(takers::post()),
            arm: assets.atoms(takers::arm()),
            carbon: [Paint::Coral, Paint::Tool].map(|paint| assets.atoms(vec![Atom::new(Vec3::ZERO, paint)])),
            crystal: [false, true].map(|is_emptied| {
                std::array::from_fn(|done| {
                    assets.atoms(takers::crystal(if is_emptied { done..takers::PLACES } else { 0..done }))
                })
            }),
        };
        let pair = [0.0, 0.131].map(|up| Atom::new(Vec3::Y * up, Paint::Block));
        let upright = assets.atoms(pair.to_vec());
        Self {
            rotor,
            axle,
            drum,
            tool,
            hub,
            sprocket,
            roller,
            tools,
            takers,
            bulkhead,
            slab,
            bearing,
            acetylene,
            hydrogen,
            oxygen,
            monoxide,
            needle,
            upright,
            impurities,
        }
    }
}

/// From the axes of the simulations, in ångström, to the scene's, in nanometres: *z* is up, and *x* and *y* run along
/// [1̄10] and [001], so that simulated layers lie just like the diamond of [`apm_geom::facet`]. Rows grow towards the front,
/// where they can be seen.
pub(crate) fn upright([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(y, z, x) * 0.1
}

/// The same as in a mirror. Diamond looks the same there, and forces do not know left from right. In the quantum trials, the
/// finished row is on the other side than in the mill.
pub(crate) fn mirrored([x, y, z]: [f32; 3]) -> Vec3 {
    upright([x, -y, z])
}

/// An atom of a tool as it hangs in the mill.
pub(crate) struct ToolAtom {
    pub at: Vec3,
    pub paint: Paint,
    pub part: ToolPart,
}

impl ToolAtom {
    fn drawn(&self) -> Atom {
        capped(self.at, self.paint, Paint::Tool)
    }
}

/// The tool that lays pairs, first the atoms that were simulated, in the order in which recordings have them.
pub(crate) fn pair_tool() -> Vec<ToolAtom> {
    let atom = |atom: ridge_tool::ToolAtom| ToolAtom {
        at: mirrored(atom.at.as_vec3().to_array()),
        paint: match (atom.part, atom.kind) {
            (ToolPart::Pair, _) => Paint::Coral,
            (_, Kind::Carbon) => Paint::Tool,
            (_, Kind::Hydrogen) => Paint::Hydrogen,
            (_, Kind::Germanium) => Paint::Germanium,
        },
        part: atom.part,
    };
    ridge_tool().into_iter().map(atom).collect()
}

/// The tool as it meets the block.
#[cfg(test)]
pub(crate) fn loaded_tool() -> Vec<Atom> {
    pair_tool().iter().filter(|atom| atom.part != ToolPart::Cut).map(ToolAtom::drawn).collect()
}

/// An atom; if it is a hydrogen, it takes on some of the paint of what it caps.
pub(crate) fn capped(position: Vec3, paint: Paint, owner: Paint) -> Atom {
    if paint == Paint::Hydrogen { Atom::cap(position, owner) } else { Atom::new(position, paint) }
}

/// How far hydrogens stand above the carbon they cap, nm, if they stand upright.
pub const CAP: f32 = 0.109;
/// How far the middles of the topmost carbon atoms are below the outside of a block, nm: by hydrogen that leans to one side,
/// and by its size.
pub const SUNK: f32 = 0.089 + 0.10;

/// The corner of a block that wears away.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Corner {
    /// Its atoms.
    pub atoms: AtomsId,
    /// What becomes of them. It is worked out when a library is loaded.
    #[serde(skip)]
    pub wearing: Arc<Wearing>,
}

impl Corner {
    fn new(assets: &mut Assets) -> Self {
        let mut corner = Self { atoms: assets.atoms(Wearing::room()), ..Self::default() };
        corner.prepare();
        corner
    }

    pub(crate) fn prepare(&mut self) {
        self.wearing = Arc::new(Wearing::simulated());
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
    /// What it does to a block, for one layer.
    pub layer: Layer,
    /// Distance from the origin to the farthest point of each atom group, by [`AtomsId`].
    pub reach: Vec<f32>,
    /// A tool that lays two pairs on the same piece of diamond, round by round, as calculated.
    pub rounds: Vec<Recording>,
    /// The corner of a block in the oven.
    pub corner: Corner,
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

    /// Every recorded run, in the order in which the library's file has them.
    pub(crate) fn runs(&mut self) -> impl Iterator<Item = &mut std::sync::Arc<apm_md::traj::Trajectory>> {
        self.rounds.iter_mut().map(|recording| &mut recording.run)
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
    /// Builds everything from scratch. Native only: it uses threads.
    pub fn build() -> Self {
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
        let layer = Layer::build(&mut assets);
        let corner = Corner::new(&mut assets);
        let rounds = Recording::both(&mut assets);
        let products =
            Product::catalogue().into_iter().map(|make| ProductKit::build(&mut assets, &make(), true)).collect();
        let reach = assets.atoms.iter().map(|group| reach(group)).collect();
        Self { assets, kits: Kits { arms, fixtures, sticks, cubes, mill, layer, reach, rounds, corner, products } }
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
        let latch = latch::parts(KEY[0]).map(|mesh| assets.plain(mesh));
        // They show the blocks that they are made of, like all others.
        let structure = Structure::Blocks { bevelled: false };
        let fitted = latch::FITTED.map(|kind| {
            let (block, rails) = kind.meshes();
            let block = MeshAsset { mesh: block, half: Vec3::splat(0.5), structure };
            (assets.mesh(block), rails.map(|rails| assets.plain(rails)))
        });
        let afar = [machines::bare_afar(), machines::table_afar()].map(|mesh| assets.plain(mesh));
        let whole = Mesh::cuboid(Aabb::centered(Vec3::ZERO, Vec3::splat(0.5)), Paint::Ivory, &[]);
        let front = assets.plain(whole.facing(&[Vec3::Z]));
        let mut plain = |solids: Vec<Solid>, cell| assets.plain(Mesh::of(&solids, Detail::light(cell)));
        let slot = machines::tray_slot();
        let slotted = |mut solids: Vec<Solid>| {
            for solid in &mut solids {
                if matches!(solid.paint, Paint::Floor | Paint::Ivory) {
                    solid.shape = solid.shape.clone().minus(Shape::span(slot.min, slot.max, 0.));
                }
            }
            solids
        };
        Self {
            shell: [false, true].map(|rails| plain(slotted(machines::shell(rails)), 0.006)),
            room: plain(machines::room(), 0.006),
            frame: plain(slotted(machines::frame()), 0.006),
            mosaic: machines::mosaic().map(|solids| plain(solids, 0.006)),
            shutter: plain(machines::shutter(), 0.006),
            press: machines::press().map(|solids| plain(solids, 0.05)),
            table: plain(machines::table(), 0.006),
            ledge: plain(machines::ledge(), 0.006),
            passed: machines::frame_in_pieces().map(|solids| plain(solids, 0.006)),
            bare: plain(machines::bare(), 0.006),
            afar,
            front,
            end_wall: plain(machines::end_wall(), 0.004),
            door: plain(machines::door(), 0.004),
            dock: plain(machines::dock(), 0.006),
            outside: [plain(machines::outside(), 0.004), plain(machines::fan(), 0.003)],
            sleeve: machines::sleeve().map(|solids| plain(solids, 0.003)),
            pusher: plain(machines::pusher(), 0.006),
            fitted,
            latch,
        }
    }
}

impl Cubes {
    fn build(assets: &mut Assets, mesh: &Mesh) -> Self {
        let [full, cut] = [Structure::Blocks { bevelled: true }, Structure::Cut]
            .map(|structure| assets.mesh(MeshAsset { mesh: mesh.clone(), half: Vec3::splat(0.5), structure }));
        Self { full, cut }
    }
}

/// Material accounting grid, in metres.
pub(crate) fn volume_step(product: &Product) -> f32 {
    product.length() / 200.
}

impl ProductKit {
    fn build(assets: &mut Assets, product: &Product, feeders: bool) -> Self {
        let size = product.bounds.size();
        let (solids, grid, scale) = fitted(product);
        let length = size.max_element() * scale;
        let foot = product.bounds.center().with_y(product.bounds.min.y);
        let wheels = product.wheels.iter().map(|wheel| Wheel {
            room: wheel.room.clone().at(-foot).scaled(scale),
            axle: (wheel.axle - foot) * scale,
            radius: wheel.radius * scale,
        });
        let cutter = Cutter { solids: &solids, gap: GAP * length, wheels: wheels.collect() };

        let whole = |at: UVec3| cutter.cut(&grid, at, Detail::light(BLOCK_DETAIL * length), false);
        let blocks: Vec<_> = parallel(grid.cells().collect(), |at| {
            let piece = whole(at)?;
            if !feeders {
                return Some((piece, Vec::new()));
            }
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
                    parts.into_iter().map(|part| Some(part?.register(assets, origin, 3.0, vec![]))).collect();
                Some(piece.register(assets, Vec3::ZERO, 1.0, parts))
            })
            .collect();
        Self {
            id: product.id.into(),
            name: product.name.into(),
            length: size.max_element(),
            chamber: scale.recip(),
            size: size * scale,
            volumes: apm_geom::blocks::volumes(&product.solids, volume_step(product))
                .into_iter()
                .map(|(material, volume)| (material as u8, volume))
                .collect(),
            blocks,
        }
    }

    /// Where the product stands when finished: centre of its underside, chamber units.
    pub const STAND: Vec3 = Vec3::new(STAND, TABLE, 0.0);

    /// Half the size of its smallest blocks' parts, in units of the chamber that joins them. It varies a little from
    /// place to place in the product; this is in the middle.
    pub fn usual_part(&self) -> Vec3 {
        let mut sizes: Vec<Vec3> = self.blocks.iter().flatten().map(|block| block.half).collect();
        sizes.sort_by(|a, b| a.x.total_cmp(&b.x));
        sizes[sizes.len() / 2]
    }
}

/// A product's solids and cuts in chamber units, standing on the origin, and how much it was shrunk.
fn fitted(product: &Product) -> (Vec<Solid>, BlockGrid, f32) {
    let scale = product.scale();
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
    wheels: Vec<Wheel>,
}

/// One cut piece, not yet registered as an asset.
struct Piece {
    mesh: Mesh,
    cell: Aabb,
    grip: Vec3,
    cells: Vec<Option<Paint>>,
    cuts: Vec<(u8, Layers)>,
    feet: Vec<Vec3>,
    crown: Vec3,
    locks: Vec<[Vec3; 2]>,
    wheel: Option<(Mesh, Wheel)>,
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
        // A narrow lip can miss the material samples. The seats and the
        // highest point must still fit on the tray when the part is shifted.
        for &p in self.feet.iter().chain([&self.crown]) {
            for (range, x) in self.span.iter_mut().zip((p / self.half).to_array()) {
                let cell = ((x + 1.) * 1.5).clamp(0., 2.) as u8;
                range[0] = range[0].min(cell);
                range[1] = range[1].max(cell);
            }
        }
        self
    }

    /// What there is in one of its 27 cells.
    pub fn fill(&self, cell: usize) -> Fill {
        let cut = self.cuts.iter().find(|(number, _)| usize::from(*number) == cell);
        cut.map_or(self.cells[cell].map_or(Fill::Empty, Fill::Full), |(_, layers)| Fill::Cut(*layers))
    }
}

/// The cradle can raise one pad in each square of its bed.
pub(crate) const BED: i32 = 6;

/// Clip a triangle to a pad in plan. The first point a rising pad meets is a corner of this polygon.
/// Include the tyres. A pad under an arch must stop at the tyre if it gets there first.
fn contacts<'a>(surfaces: impl Iterator<Item = &'a Mesh>, half: Vec3) -> (Vec<Vec3>, Vec3) {
    let mut bed = [f32::INFINITY; (BED * BED) as usize];
    let mut crown = Vec3::NEG_INFINITY;
    let step = 2.0 * half / BED as f32;
    for mesh in surfaces {
        for tri in mesh.indices.as_chunks::<3>().0 {
            let points = tri.map(|i| Vec3::from(mesh.vertices[i as usize].position));
            for p in points {
                if p.y > crown.y || (p.y == crown.y && p.length_squared() < crown.length_squared()) {
                    crown = p;
                }
            }
            let range = |axis: usize| {
                let cells = points.map(|p| (((p[axis] + half[axis]) / step[axis]) as i32).clamp(0, BED - 1));
                *cells.iter().min().unwrap()..=*cells.iter().max().unwrap()
            };
            for i in range(0) {
                for k in range(2) {
                    let lowest = &mut bed[(k * BED + i) as usize];
                    if points.iter().all(|p| p.y >= *lowest) {
                        continue;
                    }
                    let mut polygon = points.to_vec();
                    for (axis, cell) in [(0, i), (2, k)] {
                        for side in [-1.0, 1.0] {
                            let edge = (cell as f32 + 0.5 + 0.5 * side) * step[axis] - half[axis];
                            let Some(mut last) = polygon.last().copied() else { break };
                            for p in std::mem::take(&mut polygon) {
                                let inside = |q: Vec3| side * (q[axis] - edge) <= 0.0;
                                if inside(last) != inside(p) {
                                    polygon.push(last.lerp(p, (edge - last[axis]) / (p[axis] - last[axis])));
                                }
                                if inside(p) {
                                    polygon.push(p);
                                }
                                last = p;
                            }
                        }
                    }
                    for p in polygon {
                        *lowest = lowest.min(p.y);
                    }
                }
            }
        }
    }
    // Spread the supports over the underside, including the edges of narrow feet.
    let mut feet = Vec::new();
    for (n, y) in bed.into_iter().enumerate().filter(|(_, y)| y.is_finite()) {
        let (i, k) = (n as i32 % BED, n as i32 / BED);
        feet.push(Vec3::new((i as f32 + 0.5) * step.x - half.x, y, (k as f32 + 0.5) * step.z - half.z));
    }
    let mut seats = Vec::new();
    for (x, z) in [(-1., -1.), (1., 1.), (-1., 1.), (1., -1.)] {
        let score = |p: &Vec3| x * p.x / half.x + z * p.z / half.z;
        if let Some(p) = feet.iter().max_by(|a, b| score(a).total_cmp(&score(b)))
            && !seats.contains(p)
        {
            seats.push(*p);
        }
    }
    (seats, crown)
}

impl Cutter<'_> {
    /// Cuts out one cell of `grid`. With `layers`, finds out how the surface runs through its own cells.
    fn cut(&self, grid: &BlockGrid, at: UVec3, detail: Detail, layers: bool) -> Option<Piece> {
        let cell = grid.cell(at);
        // Only whole blocks of the product have wheels that turn. Smaller parts are put together before that.
        let wheel = self.wheels.iter().find(|wheel| !layers && cell.distance(wheel.axle) <= 0.0);
        // Contouring can round a sharp lip past the cut. Keep the mating planes
        // flat so the shoe and the adjacent part see the same boundary.
        let mesh = |solids: &[Solid]| {
            let mut mesh = grid.block(solids, at, detail, self.gap)?.mesh;
            let limit = 0.5 * cell.size() - self.gap;
            for vertex in &mut mesh.vertices {
                vertex.position = Vec3::from(vertex.position).clamp(-limit, limit).into();
            }
            Some(mesh)
        };
        let (mesh, wheel) = match wheel {
            None => (mesh(self.solids)?, None),
            Some(wheel) => {
                let only = |cut: &dyn Fn(Shape) -> Shape| -> Vec<Solid> {
                    let cut = |solid: &Solid| Solid { shape: cut(solid.shape.clone()), ..solid.clone() };
                    self.solids.iter().map(cut).collect()
                };
                let turns = mesh(&only(&|shape| shape.and(wheel.room.clone())))?;
                (mesh(&only(&|shape| shape.minus(wheel.room.clone())))?, Some((turns, wheel.clone())))
            }
        };
        let (cells, cuts) = self.contents(cell, layers);
        let (grip, mut locks) = (self.grip(cell), self.locks(cell));
        let surfaces = std::iter::once(&mesh).chain(wheel.iter().map(|(mesh, _)| mesh));
        let (feet, crown) = contacts(surfaces, 0.5 * cell.size());
        // Made of blocks, it has nothing where a cell is almost empty: no bolt is needed there.
        locks.retain(|ends| ends.iter().all(|end| has(&cells, &cuts, *end / cell.size())));
        Some(Piece { mesh, cell, grip, cells, cuts, feet, crown, locks, wheel })
    }

    /// Bolts between the loose pieces of what is in a cell, each across the narrowest gap: two for every piece, if it is not tiny.
    fn locks(&self, cell: Aabb) -> Vec<[Vec3; 2]> {
        const N: i32 = 18;
        let step = cell.size() / N as f32;
        let place = |i: IVec3| cell.min + (i.as_vec3() + 0.5) * step;
        // What nearly touches does touch.
        let near = 0.3 * step.max_element();
        let here: Vec<&Solid> =
            self.solids.iter().filter(|solid| !solid.shape.bounds().intersect(cell).is_empty()).collect();
        let is_solid = |p: Vec3| {
            here.iter().any(|solid| solid.shape.bounds().distance(p) < near && solid.shape.distance(p) < near)
        };
        let all = (0..N.pow(3)).map(|i| IVec3::new(i % N, i / N % N, i / (N * N)));
        let solid: HashSet<IVec3> = all.filter(|&i| is_solid(place(i))).collect();
        let around =
            |i: IVec3| [IVec3::X, IVec3::Y, IVec3::Z].into_iter().flat_map(move |step| [i + step, i - step]);
        let mut open = solid.clone();
        let mut pieces: Vec<Vec<IVec3>> = Vec::new();
        while let Some(&seed) = open.iter().min_by_key(|i| i.to_array()) {
            open.remove(&seed);
            let (mut stack, mut piece) = (vec![seed], Vec::new());
            while let Some(i) = stack.pop() {
                // What is inside is of no interest.
                if around(i).any(|n| !solid.contains(&n)) {
                    piece.push(i);
                }
                stack.extend(around(i).filter(|n| open.remove(n)));
            }
            pieces.push(piece);
        }
        pieces.sort_by_key(|piece| std::cmp::Reverse(piece.len()));
        let mut pieces = pieces.into_iter();
        let mut held = pieces.next().unwrap_or_default();
        let mut rest: Vec<_> = pieces.collect();
        let mut locks = Vec::new();
        let apart = |a: IVec3, b: IVec3| place(a).distance(place(b));
        while !rest.is_empty() {
            // The piece that is nearest to those that hold together already.
            let gap = |piece: &[IVec3], far_from: Option<Vec3>| {
                let pairs = piece.iter().flat_map(|a| held.iter().map(move |b| (*a, *b)));
                let far =
                    |a: IVec3| far_from.is_none_or(|p| p.distance(place(a)) > 0.3 * cell.size().min_element());
                pairs.filter(|(a, _)| far(*a)).min_by(|a, b| apart(a.0, a.1).total_cmp(&apart(b.0, b.1)))
            };
            let next = (0..rest.len()).filter_map(|n| Some((n, gap(&rest[n], None)?)));
            let Some((n, first)) = next.min_by(|a, b| apart(a.1.0, a.1.1).total_cmp(&apart(b.1.0, b.1.1))) else {
                break;
            };
            let second = gap(&rest[n], Some(place(first.0)));
            for (a, b) in std::iter::once(first).chain(second) {
                let [a, b] = [place(b), place(a)];
                // It reaches a little way into both.
                let into = (b - a).normalize_or_zero() * 1.2 * step.max_element();
                locks.push([a - into - cell.center(), b + into - cell.center()]);
            }
            held.extend(rest.swap_remove(n));
        }
        locks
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

/// Whether anything is in that one of 27 cells in which this point lies. It is measured from the middle, in sizes of them all.
fn has(cells: &[Option<Paint>], cuts: &[(u8, Layers)], at: Vec3) -> bool {
    let at = ((at + 0.5) * 3.0).clamp(Vec3::ZERO, Vec3::splat(2.9)).as_uvec3();
    let cell = (at.x + 3 * (at.y + 3 * at.z)) as usize;
    cells[cell].is_some() || cuts.iter().any(|(number, _)| usize::from(*number) == cell)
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
    fn register(self, assets: &mut Assets, origin: Vec3, zoom: f32, parts: Vec<Option<BlockKit>>) -> BlockKit {
        let half = 0.5 * self.cell.size() * zoom;
        let mut mesh = self.mesh;
        for vertex in &mut mesh.vertices {
            vertex.position = vertex.position.map(|x| x * zoom);
        }
        let structure = Structure::Blocks { bevelled: false };
        let middle = self.cell.center();
        let wheel = self.wheel.map(|(mesh, wheel)| WheelKit {
            mesh: assets.mesh(MeshAsset { mesh, half, structure }),
            axle: wheel.axle - middle,
            radius: wheel.radius,
        });
        BlockKit {
            feet: self.feet.into_iter().map(|p| p * zoom).collect(),
            crown: self.crown * zoom,
            locks: self.locks.iter().map(|lock| lock.map(|end| end * zoom)).collect(),
            wheel,
            mesh: assets.mesh(MeshAsset { mesh, half, structure }),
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The car's kit with everything but the meshes, quick enough for tests, which all share it.
    pub(crate) fn outline_of_car() -> ProductKit {
        static CAR: std::sync::LazyLock<ProductKit> =
            std::sync::LazyLock::new(|| outline_of(&Product::catalogue()[0]()));
        CAR.clone()
    }

    /// Actual cut faces, including wheels, for the carrier clearance tests.
    pub(crate) fn cut_products() -> &'static [ProductKit] {
        static PRODUCTS: std::sync::LazyLock<Vec<ProductKit>> = std::sync::LazyLock::new(|| {
            Product::catalogue()
                .into_iter()
                .map(|make| ProductKit::build(&mut Assets::default(), &make(), false))
                .collect()
        });
        &PRODUCTS
    }

    /// The same for any product.
    pub(crate) fn outline_of(product: &Product) -> ProductKit {
        let (solids, grid, scale) = fitted(product);
        let cutter = Cutter { solids: &solids, gap: 0.0, wheels: vec![] };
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
                    feet: vec![Vec3::NEG_Y * half.y],
                    crown: Vec3::Y * half.y,
                    locks: cutter.locks(cell).iter().map(|lock| lock.map(|end| end * zoom)).collect(),
                    wheel: None,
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
            id: product.id.into(),
            name: product.name.into(),
            length: product.length(),
            chamber: scale.recip(),
            size: product.bounds.size() * scale,
            volumes: vec![],
            blocks: parallel(grid.cells().collect(), block),
        }
    }

    /// A library in which every mesh is a plain block, quick enough for tests.
    pub(crate) fn outline() -> Library {
        static SMALL: std::sync::LazyLock<Library> = std::sync::LazyLock::new(make_outline);
        SMALL.clone()
    }

    fn make_outline() -> Library {
        let mut assets = Assets::default();
        let id = assets.mesh(MeshAsset {
            mesh: machines::block(),
            half: Vec3::ONE,
            structure: Structure::Blocks { bevelled: false },
        });
        let mill = MillKit::build(&mut assets);
        let kits = Kits {
            arms: vec![ArmKit { foot: id, turret: id, upper: id, fore: id, hand: id }; 4],
            fixtures: Fixtures {
                shell: [id; 2],
                room: id,
                frame: id,
                mosaic: [id; 2],
                shutter: id,
                press: [id; 2],
                table: id,
                ledge: id,
                passed: [id; 2],
                bare: id,
                afar: [id; 2],
                front: id,
                end_wall: id,
                door: id,
                dock: id,
                outside: [id; 2],
                sleeve: [id; 3],
                pusher: id,
                fitted: [(id, None); 6],
                latch: [id; 4],
            },
            sticks: [id; 2],
            cubes: [Cubes { full: id, cut: id }; 2],
            mill,
            layer: Layer::default(),
            reach: vec![],
            rounds: vec![],
            corner: Corner::default(),
            products: vec![outline_of_car()],
        };
        Library { assets, kits }
    }

    #[test]
    fn files_round_trip() {
        let library = outline();
        let again = Library::from_bytes(&library.to_bytes()).unwrap();
        assert_eq!(again.assets.atoms, library.assets.atoms);
        assert!(Library::from_bytes(&library.to_bytes()[..100]).is_err());
    }
}
