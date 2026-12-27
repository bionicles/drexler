//! GPU buffers for meshes, atoms and instances.

use std::ops::Range;

use apm_geom::{Atom, Vertex};
use apm_scene::{Assets, AtomsId, Form, Frame, Instance, Structure};
use bytemuck::{Pod, Zeroable};
use wgpu::{BufferUsages as Usage, util::DeviceExt};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MeshInfo {
    half: [f32; 3],
    /// 0: none; otherwise one more than the number of plain subdivisions.
    structure: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct AtomBatch {
    atom_base: u32,
    atom_count: u32,
    instance_base: u32,
    spare: u32,
}

/// One batch among others in a buffer. Uniform offsets must be multiples of 256 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Slot {
    batch: AtomBatch,
    padding: [[u32; 4]; 15],
}

/// A buffer that is replaced by a bigger one when it no longer fits.
struct Growing {
    buffer: wgpu::Buffer,
    usage: Usage,
}

impl Growing {
    fn new(device: &wgpu::Device, usage: Usage) -> Self {
        Self { buffer: allocate(device, 64 * 1024, usage), usage }
    }
    /// Uploads `data`; returns whether the buffer was replaced.
    fn write<T: Pod>(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[T]) -> bool {
        let bytes: &[u8] = bytemuck::cast_slice(data);
        let grow = bytes.len() as u64 > self.buffer.size();
        if grow {
            self.buffer = allocate(device, (bytes.len() as u64).next_power_of_two(), self.usage);
        }
        if !bytes.is_empty() {
            queue.write_buffer(&self.buffer, 0, bytes);
        }
        grow
    }
}

fn allocate(device: &wgpu::Device, size: u64, usage: Usage) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size,
        usage: usage | Usage::COPY_DST,
        mapped_at_creation: false,
    })
}

struct MeshRange {
    indices: Range<u32>,
    base_vertex: i32,
}

/// All geometry, plus the draw commands for the current frame.
pub(crate) struct Geometry {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    infos: wgpu::Buffer,
    atoms: wgpu::Buffer,
    mesh_ranges: Vec<MeshRange>,
    /// Whether each copy of a mesh is only a layer of it, which takes another pipeline.
    cut: Vec<bool>,
    atom_ranges: Vec<Range<u32>>,
    mesh_instances: Growing,
    atom_instances: Growing,
    batches: Growing,
    mesh_layout: wgpu::BindGroupLayout,
    atom_layout: wgpu::BindGroupLayout,
    mesh_group: wgpu::BindGroup,
    atom_group: wgpu::BindGroup,
    mesh_draws: Vec<(usize, Range<u32>)>,
    atom_draws: Vec<(Form, Range<u32>)>,
    scratch: Vec<Instance>,
    slots: Vec<Slot>,
}

impl Geometry {
    pub fn new(device: &wgpu::Device, assets: &Assets) -> Self {
        let (mut vertices, mut indices, mut infos, mut mesh_ranges) = (vec![], vec![], vec![], vec![]);
        let mut cut = vec![];
        for (number, asset) in assets.meshes.iter().enumerate() {
            let (first, base) = (indices.len() as u32, vertices.len() as i32);
            let [low, middle, high, _] = (number as u32).to_le_bytes();
            vertices.extend(
                asset
                    .mesh
                    .vertices
                    .iter()
                    .map(|vertex| Vertex { paint: [vertex.paint[0], low, middle, high], ..*vertex }),
            );
            indices.extend_from_slice(&asset.mesh.indices);
            mesh_ranges.push(MeshRange { indices: first..indices.len() as u32, base_vertex: base });
            let structure = match asset.structure {
                Structure::None => 0.0,
                Structure::Blocks { bevelled: false } => 1.0,
                Structure::Blocks { bevelled: true } | Structure::Cut => -1.0,
            };
            infos.push(MeshInfo { half: asset.half.into(), structure });
            cut.push(matches!(asset.structure, Structure::Cut));
        }
        let (mut atoms, mut atom_ranges) = (Vec::<Atom>::new(), vec![]);
        for group in &assets.atoms {
            let first = atoms.len() as u32;
            atoms.extend_from_slice(group);
            atom_ranges.push(first..atoms.len() as u32);
        }
        // Zero-sized buffers cannot be bound.
        vertices.push(Vertex::zeroed());
        indices.push(0);
        infos.push(MeshInfo::zeroed());
        atoms.push(Atom::zeroed());

        let upload = |bytes: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage })
        };
        let infos = upload(bytemuck::cast_slice(&infos), Usage::STORAGE);
        let atoms = upload(bytemuck::cast_slice(&atoms), Usage::STORAGE | Usage::COPY_DST);
        let mesh_instances = Growing::new(device, Usage::STORAGE);
        let atom_instances = Growing::new(device, Usage::STORAGE);
        let batches = Growing::new(device, Usage::UNIFORM);

        let visible = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let mesh_layout = layout(device, &[storage(0, visible), storage(1, visible)]);
        let atom_layout = layout(
            device,
            &[
                storage(0, wgpu::ShaderStages::VERTEX),
                storage(1, wgpu::ShaderStages::VERTEX),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: wgpu::BufferSize::new(size_of::<AtomBatch>() as u64),
                    },
                    count: None,
                },
            ],
        );
        Self {
            vertices: upload(bytemuck::cast_slice(&vertices), Usage::VERTEX),
            indices: upload(bytemuck::cast_slice(&indices), Usage::INDEX),
            mesh_group: mesh_group(device, &mesh_layout, &mesh_instances.buffer, &infos),
            atom_group: atom_group(device, &atom_layout, &atom_instances.buffer, &atoms, &batches.buffer),
            infos,
            atoms,
            mesh_ranges,
            cut,
            atom_ranges,
            mesh_instances,
            atom_instances,
            batches,
            mesh_layout,
            atom_layout,
            mesh_draws: vec![],
            atom_draws: vec![],
            scratch: vec![],
            slots: vec![],
        }
    }

    pub fn mesh_layout(&self) -> &wgpu::BindGroupLayout {
        &self.mesh_layout
    }
    pub fn atom_layout(&self) -> &wgpu::BindGroupLayout {
        &self.atom_layout
    }

    /// Uploads the frame's instances and prepares its draw commands.
    pub fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, frame: &Frame) {
        self.scratch.clear();
        self.mesh_draws.clear();
        for (mesh, instances) in frame.meshes.iter().enumerate().filter(|(_, list)| !list.is_empty()) {
            let start = self.scratch.len() as u32;
            self.scratch.extend_from_slice(instances);
            self.mesh_draws.push((mesh, start..self.scratch.len() as u32));
        }
        if self.mesh_instances.write(device, queue, &self.scratch) {
            self.mesh_group = mesh_group(device, &self.mesh_layout, &self.mesh_instances.buffer, &self.infos);
        }

        for (AtomsId(group), atoms) in &frame.atom_updates {
            let range = &self.atom_ranges[*group as usize];
            debug_assert_eq!(range.len(), atoms.len());
            let offset = u64::from(range.start) * size_of::<Atom>() as u64;
            queue.write_buffer(&self.atoms, offset, bytemuck::cast_slice(atoms));
        }
        self.atom_draws.clear();
        self.slots.clear();
        for draw in &frame.atom_draws {
            let range = &self.atom_ranges[draw.atoms.0 as usize];
            let batch = AtomBatch {
                atom_base: range.start,
                atom_count: range.len() as u32,
                instance_base: draw.instances.start,
                spare: 0,
            };
            self.slots.push(Slot { batch, padding: Zeroable::zeroed() });
            let first = draw.instances.start;
            let atoms = range.len() as u32 * draw.instances.len() as u32;
            self.atom_draws.push((draw.form, first..first + atoms));
        }
        let moved = [
            self.atom_instances.write(device, queue, &frame.atom_instances),
            self.batches.write(device, queue, &self.slots),
        ];
        if moved.contains(&true) {
            let (instances, batches) = (&self.atom_instances.buffer, &self.batches.buffer);
            self.atom_group = atom_group(device, &self.atom_layout, instances, &self.atoms, batches);
        }
    }

    /// Draws all meshes that are `cut`, or all that are not.
    pub fn draw_meshes(&self, pass: &mut wgpu::RenderPass<'_>, cut: bool) {
        if self.mesh_draws.is_empty() {
            return;
        }
        pass.set_bind_group(1, &self.mesh_group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        for (mesh, instances) in self.mesh_draws.iter().filter(|(mesh, _)| self.cut[*mesh] == cut) {
            let range = &self.mesh_ranges[*mesh];
            pass.draw_indexed(range.indices.clone(), range.base_vertex, instances.clone());
        }
    }

    pub fn draw_atoms(&self, pass: &mut wgpu::RenderPass<'_>, wanted: Form) {
        for (number, (_, instances)) in self.atom_draws.iter().enumerate().filter(|(_, (form, _))| *form == wanted)
        {
            pass.set_bind_group(1, &self.atom_group, &[(number * size_of::<Slot>()) as u32]);
            pass.draw(0..4, instances.clone());
        }
    }
}

fn storage(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn layout(device: &wgpu::Device, entries: &[wgpu::BindGroupLayoutEntry]) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries })
}

fn mesh_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    instances: &wgpu::Buffer,
    infos: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("meshes"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: instances.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: infos.as_entire_binding() },
        ],
    })
}

fn atom_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    instances: &wgpu::Buffer,
    atoms: &wgpu::Buffer,
    batches: &wgpu::Buffer,
) -> wgpu::BindGroup {
    let batch = wgpu::BufferBinding {
        buffer: batches,
        offset: 0,
        size: wgpu::BufferSize::new(size_of::<AtomBatch>() as u64),
    };
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("atoms"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: instances.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: atoms.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Buffer(batch) },
        ],
    })
}
