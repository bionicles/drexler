//! The contract between scenes and the renderer: static [`Assets`] and a per-moment [`Frame`].

use std::ops::Range;

use apm_geom::{Atom, Mesh, Paint, crystal::DIAMOND};
use bytemuck::{Pod, Zeroable};
use glam::{Affine3A, Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Handle to an uploaded mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MeshId(pub u32);

/// Handle to an uploaded group of atoms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AtomsId(pub u32);

/// Whether a mesh shows that it is built from smaller blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Structure {
    /// Ordinary machinery.
    None,
    /// A block of blocks. They all have the mesh's own paint, but for the parts of microblocks, which follow
    /// [`apm_geom::recipe`].
    Blocks {
        /// Whether it is [`apm_geom::machines::block`], whose bevels grow as its seams fade from bold to normal: a
        /// block that has just been put together still has the finer bevels of its pieces.
        bevelled: bool,
    },
    /// The same bevelled block, a unit wide, of which each copy shows one of its [`Layers`](crate::cut::Layers).
    Cut,
}

/// A mesh plus what the shader needs to know about it.
#[derive(Clone, Debug)]
pub struct MeshAsset {
    /// The triangles.
    pub mesh: Mesh,
    /// Half-size of the block it represents; sub-block seams are drawn relative to this box.
    pub half: Vec3,
    /// Its visible subdivision.
    pub structure: Structure,
}

/// Everything uploaded once.
#[derive(Clone, Debug, Default)]
pub struct Assets {
    /// Meshes, indexed by [`MeshId`].
    pub meshes: Vec<MeshAsset>,
    /// Atom groups, indexed by [`AtomsId`].
    pub atoms: Vec<Vec<Atom>>,
}

impl Assets {
    /// Registers a mesh that has no internal block structure.
    pub fn plain(&mut self, mesh: Mesh) -> MeshId {
        assert!(!mesh.indices.is_empty(), "something is too thin for its grid and vanished");
        self.mesh(MeshAsset { mesh, half: Vec3::ONE, structure: Structure::None })
    }
    /// Registers a mesh.
    pub fn mesh(&mut self, asset: MeshAsset) -> MeshId {
        self.meshes.push(asset);
        MeshId(self.meshes.len() as u32 - 1)
    }
    /// Registers atoms.
    pub fn atoms(&mut self, atoms: Vec<Atom>) -> AtomsId {
        self.atoms.push(atoms);
        AtomsId(self.atoms.len() as u32 - 1)
    }
}

/// All 27 sub-cells of a block visible.
pub const ALL_CELLS: u32 = (1 << 27) - 1;
/// What 1 is in the light of an [`Instance`].
const SHARES: f32 = 32767.0;

fn share(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * SHARES).round() as i16
}

/// "Use the paint stored in the mesh."
const OWN_PAINT: u32 = 0xff;

/// One placed copy of a mesh or atom group, 64 bytes. Positions are relative to the camera.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Instance {
    /// First three rows of the model matrix.
    pub rows: [[f32; 4]; 3],
    /// How far it has dissolved into the shade, or if negative into the backdrop; and extra light, or if negative
    /// heat. Both in [`SHARES`].
    light: [i16; 2],
    /// For meshes of [`Structure::Cut`]: from where to where the layer to draw reaches. For blocks from a mill: see
    /// [`Instance::surface`]. For atoms: see [`Instance::only`].
    pub extent: [u16; 2],
    /// Bits 0–26: which of 3×3×3 sub-cells to draw (bit `i + 3j + 9k`), or for [`Structure::Cut`] the direction
    /// across the layers; bits 27–31: how visible the seams between blocks are, in 31sts of [`Instance::BOLD`].
    /// For atoms: thermal amplitude (f32 bits).
    pub cells: u32,
    /// Bits 0–7: paint override; 8–31: the object's tag, see [`Instance::tag`].
    pub paint: u32,
}

impl Instance {
    /// A plain instance at `pose`.
    pub fn new(pose: Affine3A) -> Self {
        let m = pose.matrix3.transpose();
        let row = |r: glam::Vec3A, t: f32| [r.x, r.y, r.z, t];
        let t = pose.translation;
        Self {
            rows: [row(m.x_axis, t.x), row(m.y_axis, t.y), row(m.z_axis, t.z)],
            light: [0; 2],
            extent: [0; 2],
            cells: ALL_CELLS,
            paint: OWN_PAINT,
        }
        .seams(1.0)
    }
    /// Atoms at `pose`, trembling by `rms` (root-mean-square displacement per axis, in the group's own
    /// length unit). Copies with different numbers do not tremble in step.
    pub fn of_atoms(pose: Affine3A, rms: f32, number: u32) -> Self {
        Self { cells: rms.to_bits(), ..Self::new(pose) }.tag(number)
    }
    /// The same after `change`, which is measured in its own units.
    pub fn moved(mut self, change: Affine3A) -> Self {
        let [x, y, z] = self.rows.map(glam::Vec4::from);
        let own = Affine3A::from_mat4(glam::Mat4::from_cols(x, y, z, glam::Vec4::W).transpose());
        self.rows = Self::new(own * change).rows;
        self
    }
    /// Where its own origin is.
    pub fn at(&self) -> Vec3 {
        Vec3::from(self.rows.map(|row| row[3]))
    }
    /// How long one of its own units is, if it is the same along every axis.
    pub fn scale(&self) -> f32 {
        Vec3::from(self.rows.map(|row| row[0])).length()
    }
    /// Tagged with a number that must stay with the object from one frame to the next. Outlines are drawn where
    /// tags differ, so things that touch need different ones, best less than 34 apart: the golden ratio then
    /// spreads them well.
    pub fn tag(mut self, number: u32) -> Self {
        const GOLDEN: u32 = 2_654_435_769; // 2³² ÷ 1.618…
        self.paint = (number.wrapping_mul(GOLDEN) & !0xff) | (self.paint & 0xff);
        self
    }
    /// Dissolved by `haze` into the shade of deep recesses: for things inside others.
    pub fn haze(mut self, haze: f32) -> Self {
        self.light[0] = share(haze);
        self
    }
    /// Dissolved by `fade` into the backdrop: for things with nothing behind them.
    pub fn fade(mut self, fade: f32) -> Self {
        self.light[0] = share(-fade);
        self
    }
    /// Lit up by `glow`.
    pub fn glow(mut self, glow: f32) -> Self {
        self.light[1] = share(glow);
        self
    }
    /// Of the atoms on a tile of a block from a mill, only those of some pairs: see [`Mask`](crate::layer::Mask).
    pub fn only(mut self, mask: u32) -> Self {
        self.extent = [mask as u16, (mask >> 16) as u16];
        self
    }

    /// Red with `heat`, from 0 to 1.
    pub fn heat(self, heat: f32) -> Self {
        self.glow(-heat)
    }
    /// How far it has dissolved into the shade, or if negative into the backdrop.
    pub fn dissolved(&self) -> f32 {
        f32::from(self.light[0]) / SHARES
    }
    /// How brightly it glows, or if negative how hot it is.
    pub fn glowing(&self) -> f32 {
        f32::from(self.light[1]) / SHARES
    }
    /// Of a mesh of [`Structure::Cut`], only the layer that reaches `from` so far `to` so far along the direction
    /// `across`, in which the block reaches from −1 to 1 along its own axes.
    pub fn layer(mut self, across: Vec3, [from, to]: [f32; 2]) -> Self {
        // The octahedron unfolded into a square, as the shader folds it.
        let flat = across / across.abs().element_sum();
        let (x, y) = if flat.z >= 0.0 {
            (flat.x, flat.y)
        } else {
            ((1.0 - flat.y.abs()).copysign(flat.x), (1.0 - flat.x.abs()).copysign(flat.y))
        };
        let pack = |x: f32| ((x * 0.5 + 0.5) * 8191.0).round() as u32;
        let place = |x: f32| ((x.clamp(-2.0, 2.0) + 2.0) / 4.0 * f32::from(u16::MAX)).round() as u16;
        self.extent = [place(from), place(to)];
        self.cells(pack(x) | pack(y) << 13)
    }
    /// A block from a mill with so many finished layers, and so many still `missing`. While it grows, its top is `bare`: there is
    /// no hydrogen on it. See [`crate::layer`].
    pub fn surface(mut self, layers: usize, missing: usize, bare: bool) -> Self {
        self.extent = [layers as u16, (((layers + missing) % 2) as u16) << 14 | u16::from(bare) << 15];
        self
    }
    /// Only a piece of such a block: it lies on so many layers (`below`), the block has so many in all (`of`), and the piece ends so far
    /// from a place where a tile does (`along`, nm). So its atoms are those of the whole block.
    pub fn piece(mut self, below: usize, of: usize, along: f32) -> Self {
        self.extent[0] = (of | below << 8) as u16;
        self.extent[1] |= ((along / DIAMOND).rem_euclid(1.0) * f32::from(1u16 << 14)) as u16;
        self
    }
    /// Showing only some sub-cells.
    pub fn cells(mut self, cells: u32) -> Self {
        self.cells = (self.cells & !ALL_CELLS) | cells;
        self
    }
    /// Seam strength that matches the gap between two separate blocks.
    pub const BOLD: f32 = 2.0;

    /// With seams between blocks drawn at a `strength` from 0 (none) through 1 (normal) to [`Self::BOLD`].
    pub fn seams(mut self, strength: f32) -> Self {
        self.cells = (self.cells & ALL_CELLS) | ((strength / Self::BOLD * 31.0).round() as u32) << 27;
        self
    }
    /// In a single paint.
    pub fn paint(mut self, paint: Paint) -> Self {
        self.paint = (self.paint & !0xff) | paint as u32;
        self
    }
}

/// Where the eye is. The eye itself sits at the origin; instances are placed relative to it.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// Rotation taking world directions to view directions (x right, y up, looking down −z).
    pub rotation: Quat,
    /// Vertical field of view, radians.
    pub fov_y: f32,
    /// Distance to what the viewer is looking at; sets how far shadows reach.
    pub focus: f32,
    /// Whatever is closer than this is cut away.
    pub near: f32,
}

/// Towards the light, world space.
pub const SUN: Vec3 = Vec3::new(0.35, 0.85, 0.55);
/// How long shadows are at most, in multiples of the focus distance.
pub const SHADOW_REACH: f32 = 3.0;

impl Camera {
    /// From a thing to the far end of its shadow.
    pub fn shade(&self) -> Vec3 {
        -SUN.normalize() * SHADOW_REACH * self.focus
    }
    /// A camera looking along `forward`. Only what is about to touch the eye is cut away.
    pub fn looking(forward: Vec3, fov_y: f32, focus: f32) -> Self {
        let view = Mat4::look_to_rh(Vec3::ZERO, forward, Vec3::Y);
        Self { rotation: Quat::from_mat4(&view), fov_y, focus, near: 0.01 * focus }
    }
}

/// How exactly to draw atoms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// As spheres, which cut into each other where atoms are bonded.
    Ball,
    /// As shaded discs, front to back, as Goodsell paints them. Much quicker where there are many, because
    /// whatever is behind one is skipped at once. But of two bonded atoms, one is wholly in front of the other, and they
    /// change places at once when they turn.
    Disc,
}

/// A batch of atoms: every atom of one range drawn once per instance.
#[derive(Clone, Debug)]
pub struct AtomDraw {
    /// Which atoms.
    pub atoms: AtomsId,
    /// Which instances of [`Frame::atom_instances`].
    pub instances: Range<u32>,
    /// How exactly.
    pub form: Form,
}

/// Everything to draw at one moment. Reused between frames to avoid allocation.
#[derive(Clone, Debug)]
pub struct Frame {
    /// The eye.
    pub camera: Camera,
    /// Seconds, for thermal motion only.
    pub jiggle_clock: f32,
    /// 0: clear; 1: nothing but background. For cuts between scenes.
    pub veil: f32,
    /// How many nanometres a unit of length stands for, so that surfaces can show their atoms; 0 if they should not.
    pub nanometres: f32,
    /// Length of a microblock, whose parts differ in paint; 0 if there are none.
    pub microblock: f32,
    /// Hexagons in the tops of blocks where recorded atoms take the place of drawn ones: where, and half how wide, nm.
    /// No more than [`Frame::MOST_HOLES`].
    pub holes: Vec<(Vec3, f32)>,
    /// Instances grouped by mesh.
    pub meshes: Vec<Vec<Instance>>,
    /// Atom batches.
    pub atom_draws: Vec<AtomDraw>,
    /// Instances for atom batches.
    pub atom_instances: Vec<Instance>,
    /// Atom groups whose positions changed since the last frame.
    pub atom_updates: Vec<(AtomsId, Vec<Atom>)>,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            camera: Camera::looking(Vec3::NEG_Z, 0.7, 1.0),
            jiggle_clock: 0.0,
            veil: 0.0,
            nanometres: 0.0,
            microblock: 0.0,
            holes: Vec::new(),
            meshes: Vec::new(),
            atom_draws: Vec::new(),
            atom_instances: Vec::new(),
            atom_updates: Vec::new(),
        }
    }
}

impl Frame {
    /// The most [`Frame::holes`] that there can be.
    pub const MOST_HOLES: usize = 16;

    /// Empties the lists but keeps their memory.
    pub fn clear(&mut self) {
        self.meshes.iter_mut().for_each(Vec::clear);
        self.holes.clear();
        self.atom_draws.clear();
        self.atom_instances.clear();
        self.atom_updates.clear();
    }
    /// Draws a mesh.
    pub fn draw(&mut self, mesh: MeshId, instance: Instance) {
        let slot = mesh.0 as usize;
        if self.meshes.len() <= slot {
            self.meshes.resize_with(slot + 1, Vec::new);
        }
        self.meshes[slot].push(instance);
    }
    /// Draws copies of an atom group.
    pub fn draw_atoms(&mut self, atoms: AtomsId, form: Form, instances: impl IntoIterator<Item = Instance>) {
        let start = self.atom_instances.len() as u32;
        self.atom_instances.extend(instances);
        let end = self.atom_instances.len() as u32;
        if end > start {
            self.atom_draws.push(AtomDraw { atoms, instances: start..end, form });
        }
    }
    /// Total mesh instances.
    pub fn instance_count(&self) -> usize {
        self.meshes.iter().map(Vec::len).sum()
    }
}
