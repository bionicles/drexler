//! The frame graph: textures, pipelines and the order they run in.

use apm_geom::Vertex;
use apm_scene::{Assets, Form, Frame};
use wgpu::TextureFormat as Format;

use crate::{
    geometry::Geometry,
    globals::{Globals, Settings},
    style::{self, STYLES, Style},
};

const ALBEDO: Format = Format::Rgba8Unorm;
const DETAIL: Format = Format::Rgba16Float;
const DEPTH: Format = Format::Depth32Float;
const LIGHT: Format = Format::Rgba8Unorm;
const COLOR: Format = Format::Rgba16Float;

/// How much work to spend per frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    /// Internal pixels per output pixel, along each side.
    pub scale: f32,
    /// Shadow map side, texels. Changing it takes a new [`Renderer`].
    pub shadows: u32,
}

impl Default for Quality {
    fn default() -> Self {
        Self { scale: 1.0, shadows: 2048 }
    }
}

/// Draws [`Frame`]s.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    geometry: Geometry,
    globals: wgpu::Buffer,
    globals_group: wgpu::BindGroup,
    pipelines: Pipelines,
    shadow: wgpu::TextureView,
    linear: wgpu::Sampler,
    compare: wgpu::Sampler,
    targets: Targets,
    quality: Quality,
    output: (u32, u32),
    /// 0: light surroundings; 1: dark.
    pub darkness: f32,
    /// Output pixels per CSS pixel.
    pub density: f32,
    style: usize,
}

struct Pipelines {
    shadow: wgpu::RenderPipeline,
    meshes: wgpu::RenderPipeline,
    /// The same two for layers of blocks.
    cut_shadow: wgpu::RenderPipeline,
    /// Finds the nearest mesh for every pixel, before anything is worked out for it.
    nearest: wgpu::RenderPipeline,
    cut: wgpu::RenderPipeline,
    balls: wgpu::RenderPipeline,
    discs: wgpu::RenderPipeline,
    light: ImagePass,
    blur: ImagePass,
    finish: ImagePass,
    styles: Vec<Option<wgpu::RenderPipeline>>,
    /// Shared by every style, so targets need not be rebuilt when the style changes.
    style_layout: wgpu::BindGroupLayout,
    globals_layout: wgpu::BindGroupLayout,
}

/// A full-screen pass and the layout of the images it reads.
struct ImagePass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

/// What an image pass reads, in binding order.
#[derive(Clone, Copy)]
enum Input {
    Color,
    SmoothColor,
    Depth,
    Smooth,
    Compare,
}

const LIGHT_INPUTS: &[Input] = &[Input::Depth, Input::Color, Input::Depth, Input::Compare];
const BLUR_INPUTS: &[Input] = &[Input::Color, Input::Depth];
const STYLE_INPUTS: &[Input] = &[Input::Color, Input::Color, Input::Depth, Input::Color];
const FINISH_INPUTS: &[Input] = &[Input::SmoothColor, Input::Smooth];

/// Textures that depend on the output size, with the bind groups that read them.
struct Targets {
    size: (u32, u32),
    albedo: wgpu::TextureView,
    detail: wgpu::TextureView,
    depth: wgpu::TextureView,
    raw_light: wgpu::TextureView,
    soft_light: wgpu::TextureView,
    color: wgpu::TextureView,
    light_group: wgpu::BindGroup,
    blur_group: wgpu::BindGroup,
    shade_group: wgpu::BindGroup,
    finish_group: wgpu::BindGroup,
}

impl Renderer {
    /// Uploads `assets` and builds pipelines for an output of the given format and size.
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        assets: &Assets,
        format: Format,
        output: (u32, u32),
        quality: Quality,
    ) -> Self {
        let geometry = Geometry::new(&device, assets);
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pipelines = Pipelines::new(&device, &geometry, format);
        let globals_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &pipelines.globals_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() }],
        });
        let shadow = texture(&device, DEPTH, (quality.shadows, quality.shadows));
        let linear = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let compare = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let targets = Targets::new(&device, &pipelines, &shadow, &linear, &compare, internal(output, quality));
        let mut renderer = Self {
            device,
            queue,
            geometry,
            globals,
            globals_group,
            pipelines,
            shadow,
            linear,
            compare,
            targets,
            quality,
            output,
            darkness: 0.0,
            density: 1.0,
            style: 0,
        };
        renderer.set_style(0);
        renderer
    }

    /// Changes the output size or internal scale.
    pub fn resize(&mut self, output: (u32, u32), scale: f32) {
        self.output = output;
        self.quality.scale = scale;
        let size = internal(output, self.quality);
        if size != self.targets.size {
            self.targets =
                Targets::new(&self.device, &self.pipelines, &self.shadow, &self.linear, &self.compare, size);
        }
    }

    /// Internal resolution, pixels.
    pub fn internal_size(&self) -> (u32, u32) {
        self.targets.size
    }

    /// Selects a style by index into [`STYLES`], compiling it on first use.
    pub fn set_style(&mut self, index: usize) {
        self.style = index.min(STYLES.len() - 1);
        let slot = &mut self.pipelines.styles[self.style];
        if slot.is_none() {
            let layouts = [&self.pipelines.globals_layout, &self.pipelines.style_layout];
            *slot = Some(Pipelines::style(&self.device, &layouts, &STYLES[self.style]));
        }
    }

    /// The GPU handles, for callers that manage their own output textures.
    pub fn gpu(&self) -> (&wgpu::Device, &wgpu::Queue) {
        (&self.device, &self.queue)
    }

    /// Draws one frame into `output`.
    pub fn render(&mut self, frame: &Frame, output: &wgpu::TextureView) {
        let settings = Settings {
            size: self.targets.size,
            darkness: self.darkness,
            density: self.density * self.targets.size.1 as f32 / self.output.1.max(1) as f32,
            shadow_size: self.quality.shadows,
        };
        self.queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&Globals::new(frame, &settings)));
        self.geometry.prepare(&self.device, &self.queue, frame);

        let mut encoder = self.device.create_command_encoder(&Default::default());
        let t = &self.targets;
        {
            let mut pass = begin(&mut encoder, "shadow", &[], Some((&self.shadow, Some(1.0))));
            pass.set_bind_group(0, &self.globals_group, &[]);
            for (pipeline, cut) in [(&self.pipelines.shadow, false), (&self.pipelines.cut_shadow, true)] {
                pass.set_pipeline(pipeline);
                self.geometry.draw_meshes(&mut pass, cut);
            }
        }
        // Atoms on surfaces take a while to look up, so that is only done for what will be seen.
        let far = if frame.nanometres > 0.0 {
            let mut pass = begin(&mut encoder, "nearest", &[], Some((&t.depth, Some(0.0))));
            pass.set_bind_group(0, &self.globals_group, &[]);
            pass.set_pipeline(&self.pipelines.nearest);
            self.geometry.draw_meshes(&mut pass, false);
            None
        } else {
            Some(0.0)
        };
        {
            let mut pass = begin(&mut encoder, "surface", &[&t.albedo, &t.detail], Some((&t.depth, far)));
            pass.set_bind_group(0, &self.globals_group, &[]);
            for (pipeline, cut) in [(&self.pipelines.meshes, false), (&self.pipelines.cut, true)] {
                pass.set_pipeline(pipeline);
                self.geometry.draw_meshes(&mut pass, cut);
            }
            for (form, pipeline) in [(Form::Ball, &self.pipelines.balls), (Form::Disc, &self.pipelines.discs)] {
                pass.set_pipeline(pipeline);
                self.geometry.draw_atoms(&mut pass, form);
            }
        }
        let style = self.pipelines.styles[self.style].as_ref().expect("set_style compiled it");
        for (label, pipeline, group, target) in [
            ("light", &self.pipelines.light.pipeline, &t.light_group, &t.raw_light),
            ("blur", &self.pipelines.blur.pipeline, &t.blur_group, &t.soft_light),
            ("shade", style, &t.shade_group, &t.color),
            ("finish", &self.pipelines.finish.pipeline, &t.finish_group, output),
        ] {
            let mut pass = begin(&mut encoder, label, &[target], None);
            pass.set_bind_group(0, &self.globals_group, &[]);
            pass.set_bind_group(1, group, &[]);
            pass.set_pipeline(pipeline);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
    }
}

fn internal(output: (u32, u32), quality: Quality) -> (u32, u32) {
    let scale = |side: u32| ((side as f32 * quality.scale).round() as u32).clamp(16, 8192);
    (scale(output.0), scale(output.1))
}

/// Begins a pass that draws into `colors`, from nothing, and `depth`: from a value everywhere, or from what is there.
fn begin<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    label: &str,
    colors: &[&wgpu::TextureView],
    depth: Option<(&wgpu::TextureView, Option<f32>)>,
) -> wgpu::RenderPass<'a> {
    let colors: Vec<_> = colors
        .iter()
        .map(|view| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })
        })
        .collect();
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &colors,
        depth_stencil_attachment: depth.map(|(view, clear)| wgpu::RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(wgpu::Operations {
                load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    })
}

fn texture(device: &wgpu::Device, format: Format, (width, height): (u32, u32)) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            texture_binding_view_dimension: None,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

impl Targets {
    fn new(
        device: &wgpu::Device,
        pipelines: &Pipelines,
        shadow: &wgpu::TextureView,
        linear: &wgpu::Sampler,
        compare: &wgpu::Sampler,
        size: (u32, u32),
    ) -> Self {
        use wgpu::BindingResource::{Sampler, TextureView};
        let half = (size.0.div_ceil(2), size.1.div_ceil(2));
        let [albedo, detail, depth, color] = [ALBEDO, DETAIL, DEPTH, COLOR].map(|f| texture(device, f, size));
        let [raw_light, soft_light] = [LIGHT, LIGHT].map(|f| texture(device, f, half));
        let group = |layout: &wgpu::BindGroupLayout, resources: &[wgpu::BindingResource<'_>]| {
            let entries: Vec<_> = (0..)
                .zip(resources)
                .map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource: resource.clone() })
                .collect();
            device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
        };
        Self {
            light_group: group(
                &pipelines.light.layout,
                &[TextureView(&depth), TextureView(&detail), TextureView(shadow), Sampler(compare)],
            ),
            blur_group: group(&pipelines.blur.layout, &[TextureView(&raw_light), TextureView(&depth)]),
            shade_group: group(&pipelines.style_layout, &[&albedo, &detail, &depth, &soft_light].map(TextureView)),
            finish_group: group(&pipelines.finish.layout, &[TextureView(&color), Sampler(linear)]),
            size,
            albedo,
            detail,
            depth,
            raw_light,
            soft_light,
            color,
        }
    }
}

fn input_layout(device: &wgpu::Device, inputs: &[Input]) -> wgpu::BindGroupLayout {
    use wgpu::{BindingType::Sampler, SamplerBindingType, TextureSampleType as Sample};
    let image = |sample_type| wgpu::BindingType::Texture {
        sample_type,
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    };
    let entries: Vec<_> = (0..)
        .zip(inputs)
        .map(|(binding, input)| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: match input {
                Input::Color => image(Sample::Float { filterable: false }),
                Input::SmoothColor => image(Sample::Float { filterable: true }),
                Input::Depth => image(Sample::Depth),
                Input::Smooth => Sampler(SamplerBindingType::Filtering),
                Input::Compare => Sampler(SamplerBindingType::Comparison),
            },
            count: None,
        })
        .collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &entries })
}

impl Pipelines {
    fn new(device: &wgpu::Device, geometry: &Geometry, output: Format) -> Self {
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let vertex = wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Uint8x4],
        };
        let mesh_code = module(device, "mesh", &[style::GRAIN, style::MESH]);
        let atom_code = module(device, "atoms", &[style::ATOMS]);
        let surface = [ALBEDO, DETAIL];

        let shadow = |vertex_entry, fragment| {
            Builder {
                depth: Some((wgpu::CompareFunction::LessEqual, 2)),
                ..Builder::new(device, "shadow", &mesh_code)
            }
            .layouts(&[&globals_layout, geometry.mesh_layout()])
            .vertex(vertex_entry, &[Some(vertex.clone())])
            .build(fragment, &[])
        };
        let depth = Some((wgpu::CompareFunction::GreaterEqual, 0));
        let meshes = |fragment, targets| {
            Builder { depth, ..Builder::new(device, "meshes", &mesh_code) }
                .layouts(&[&globals_layout, geometry.mesh_layout()])
                .vertex("vertex", &[Some(vertex.clone())])
                .build(Some(fragment), targets)
        };
        let [balls, discs] = ["ball", "disc"].map(|form| {
            Builder { depth, strip: true, ..Builder::new(device, form, &atom_code) }
                .layouts(&[&globals_layout, geometry.atom_layout()])
                .vertex("vertex", &[])
                .build(Some(form), &surface)
        });

        let image = |label: &str, code: &str, inputs: &[Input], format: Format| {
            let code = module(device, label, &[style::SCREEN, code]);
            let layout = input_layout(device, inputs);
            let pipeline = Builder::new(device, label, &code)
                .layouts(&[&globals_layout, &layout])
                .vertex("screen", &[])
                .build(Some(label), &[format]);
            ImagePass { pipeline, layout }
        };
        Self {
            shadow: shadow("shadow_vertex", None),
            cut_shadow: shadow("cut_shadow_vertex", Some("cut_shadow")),
            meshes: meshes("fragment", &surface),
            nearest: meshes("nearest", &[]),
            cut: meshes("cut", &surface),
            balls,
            discs,
            light: image("light", style::LIGHT, LIGHT_INPUTS, LIGHT),
            blur: image("blur", style::BLUR, BLUR_INPUTS, LIGHT),
            finish: image("finish", style::FINISH, FINISH_INPUTS, output),
            styles: STYLES.iter().map(|_| None).collect(),
            style_layout: input_layout(device, STYLE_INPUTS),
            globals_layout,
        }
    }

    fn style(device: &wgpu::Device, layouts: &[&wgpu::BindGroupLayout], style: &Style) -> wgpu::RenderPipeline {
        let code = module(device, style.id, &[style::SCREEN, style::SHADE, style.wgsl]);
        Builder::new(device, style.id, &code).layouts(layouts).vertex("screen", &[]).build(Some("shade"), &[COLOR])
    }
}

fn module(device: &wgpu::Device, label: &str, parts: &[&str]) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(style::source(parts).into()),
    })
}

/// The few things that differ between our pipelines.
struct Builder<'a> {
    device: &'a wgpu::Device,
    label: &'a str,
    code: &'a wgpu::ShaderModule,
    layout: Option<wgpu::PipelineLayout>,
    vertex: (&'a str, Vec<Option<wgpu::VertexBufferLayout<'a>>>),
    /// Comparison and constant bias, if there is a depth buffer.
    depth: Option<(wgpu::CompareFunction, i32)>,
    strip: bool,
}

impl<'a> Builder<'a> {
    fn new(device: &'a wgpu::Device, label: &'a str, code: &'a wgpu::ShaderModule) -> Self {
        Self { device, label, code, layout: None, vertex: ("", vec![]), depth: None, strip: false }
    }
    fn layouts(mut self, groups: &[&wgpu::BindGroupLayout]) -> Self {
        let groups: Vec<_> = groups.iter().map(|group| Some(*group)).collect();
        self.layout = Some(self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(self.label),
            bind_group_layouts: &groups,
            ..Default::default()
        }));
        self
    }
    fn vertex(mut self, entry: &'a str, buffers: &[Option<wgpu::VertexBufferLayout<'a>>]) -> Self {
        self.vertex = (entry, buffers.to_vec());
        self
    }
    fn build(self, fragment: Option<&str>, formats: &[Format]) -> wgpu::RenderPipeline {
        let targets: Vec<_> = formats.iter().map(|&format| Some(format.into())).collect();
        self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(self.label),
            layout: self.layout.as_ref(),
            vertex: wgpu::VertexState {
                module: self.code,
                entry_point: Some(self.vertex.0),
                compilation_options: Default::default(),
                buffers: &self.vertex.1,
            },
            primitive: wgpu::PrimitiveState {
                topology: match self.strip {
                    true => wgpu::PrimitiveTopology::TriangleStrip,
                    false => wgpu::PrimitiveTopology::TriangleList,
                },
                ..Default::default()
            },
            depth_stencil: self.depth.map(|(compare, bias)| wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(compare),
                stencil: Default::default(),
                bias: wgpu::DepthBiasState { constant: bias, slope_scale: bias as f32, clamp: 0.0 },
            }),
            multisample: Default::default(),
            fragment: fragment.map(|entry| wgpu::FragmentState {
                module: self.code,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }
}
