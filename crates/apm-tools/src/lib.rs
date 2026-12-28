//! Rendering without a window, for tests and for looking at things.

use std::{
    collections::{HashMap, VecDeque},
    fs::File,
    io::BufWriter,
    path::Path,
    time::{Duration, Instant},
};

use apm_render::{Quality, Renderer, wgpu};
use apm_scene::{Assets, Frame, shot::Orbit};
use glam::Vec3;

pub mod leaps;
pub mod names;
pub mod words;

/// Side of the tiles by which pictures are compared, pixels.
pub const TILE: u32 = 32;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// An RGB picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// Width, pixels.
    pub width: u32,
    /// Height, pixels.
    pub height: u32,
    /// Row-major RGB bytes.
    pub rgb: Vec<u8>,
}

impl Picture {
    /// Writes a PNG.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), self.width, self.height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.write_header()?.write_image_data(&self.rgb)?;
        Ok(())
    }

    /// Pictures of equal size laid out in rows of `columns`.
    pub fn sheet(pictures: &[Self], columns: usize) -> Self {
        let (w, h) = (pictures[0].width, pictures[0].height);
        let columns = columns.min(pictures.len());
        let rows = pictures.len().div_ceil(columns);
        let (width, height) = (w * columns as u32, h * rows as u32);
        let mut rgb = vec![0; (width * height * 3) as usize];
        for (index, picture) in pictures.iter().enumerate() {
            let (column, row) = (index % columns, index / columns);
            for y in 0..h as usize {
                let from = y * w as usize * 3;
                let to = ((row * h as usize + y) * width as usize + column * w as usize) * 3;
                rgb[to..to + w as usize * 3].copy_from_slice(&picture.rgb[from..from + w as usize * 3]);
            }
        }
        Self { width, height, rgb }
    }

    /// The most changed 32×32 tile between two pictures: its mean absolute difference (0–255) and position.
    pub fn largest_tile_change(&self, other: &Self) -> (f32, (u32, u32)) {
        let (columns, rows) = (self.width.div_ceil(TILE), self.height.div_ceil(TILE));
        let mut sums = vec![0u32; (columns * rows) as usize];
        for (index, (a, b)) in self.rgb.iter().zip(&other.rgb).enumerate() {
            let pixel = index as u32 / 3;
            let (x, y) = (pixel % self.width, pixel / self.width);
            sums[(x / TILE + columns * (y / TILE)) as usize] += u32::from(a.abs_diff(*b));
        }
        let (index, sum) = sums.iter().enumerate().max_by_key(|(_, sum)| **sum).expect("a picture has tiles");
        (*sum as f32 / (TILE * TILE * 3) as f32, (index as u32 % columns, index as u32 / columns))
    }

    /// The share of 32×32 tiles in which there is nothing to see: every pixel in them has nearly the same colour.
    pub fn bare_share(&self) -> f32 {
        /// By how much each primary may vary in such a tile, 0–255.
        const NEARLY: u8 = 10;
        let (columns, rows) = (self.width.div_ceil(TILE), self.height.div_ceil(TILE));
        let mut ranges = vec![[(u8::MAX, u8::MIN); 3]; (columns * rows) as usize];
        for (index, value) in self.rgb.iter().enumerate() {
            let pixel = index as u32 / 3;
            let (x, y) = (pixel % self.width, pixel / self.width);
            let (low, high) = &mut ranges[(x / TILE + columns * (y / TILE)) as usize][index % 3];
            (*low, *high) = ((*low).min(*value), (*high).max(*value));
        }
        let bare = ranges.iter().filter(|tile| tile.iter().all(|(low, high)| high - low <= NEARLY));
        bare.count() as f32 / ranges.len() as f32
    }

    /// Where two pictures differ, amplified for the eye.
    pub fn contrast(&self, other: &Self) -> Self {
        let rgb = self.rgb.iter().zip(&other.rgb).map(|(a, b)| a.abs_diff(*b).saturating_mul(3)).collect();
        Self { rgb, width: self.width, height: self.height }
    }
}

/// A renderer that draws into memory.
pub struct Studio {
    /// The renderer, for changing style, darkness and size.
    pub renderer: Renderer,
    output: wgpu::Texture,
    readback: wgpu::Buffer,
    size: (u32, u32),
    /// Name of the adapter in use.
    pub adapter: String,
}

impl Studio {
    /// Opens the best adapter. Set `APM_ADAPTER` to part of a name to choose another.
    pub fn new(assets: &Assets, size: (u32, u32), quality: Quality) -> Self {
        let (device, queue, adapter) = pollster::block_on(open());
        let output = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("output"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            texture_binding_view_dimension: None,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(stride(size.0) * size.1),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            renderer: Renderer::new(device, queue, assets, FORMAT, size, quality),
            output,
            readback,
            size,
            adapter,
        }
    }

    /// Draws a frame and returns the pixels.
    pub fn draw(&mut self, frame: &Frame) -> Picture {
        self.renderer.render(frame, &self.output.create_view(&Default::default()));
        let (device, queue) = self.renderer.gpu();
        let (width, height) = self.size;
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.output.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride(width)),
                    rows_per_image: None,
                },
            },
            self.output.size(),
        );
        queue.submit([encoder.finish()]);
        let slice = self.readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |result| result.expect("readback"));
        device.poll(wgpu::PollType::wait_indefinitely()).expect("device");
        let rgb = {
            let data = slice.get_mapped_range().expect("mapped");
            data.chunks(stride(width) as usize)
                .flat_map(|row| row[..width as usize * 4].chunks(4).flat_map(|p| [p[0], p[1], p[2]]))
                .collect()
        };
        self.readback.unmap();
        Picture { width, height, rgb }
    }
}

fn stride(width: u32) -> u32 {
    (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
}

async fn open() -> (wgpu::Device, wgpu::Queue, String) {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    // Under WSL the real GPU is only reachable through a driver that is not certified conformant.
    descriptor.flags |= wgpu::InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER;
    let instance = wgpu::Instance::new(descriptor);
    let wanted = std::env::var("APM_ADAPTER").unwrap_or_default().to_lowercase();
    let mut adapters = instance.enumerate_adapters(wgpu::Backends::all()).await;
    adapters.sort_by_key(|adapter| match adapter.get_info().device_type {
        wgpu::DeviceType::DiscreteGpu => 0,
        wgpu::DeviceType::IntegratedGpu => 1,
        _ => 2,
    });
    let adapter = adapters
        .iter()
        .find(|adapter| adapter.get_info().name.to_lowercase().contains(&wanted))
        .expect("a graphics adapter");
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() })
        .await
        .expect("a graphics device");
    (device, queue, adapter.get_info().name)
}

/// Where the baked geometry lives, relative to the workspace root.
pub const LIBRARY: &str = "web/public/library.apm";

/// Loads the baked library, with a hint if it is missing.
pub fn load_library() -> apm_scene::Library {
    let bytes = std::fs::read(LIBRARY).unwrap_or_else(|_| panic!("{LIBRARY} is missing: run `just bake`"));
    apm_scene::Library::from_bytes(&bytes).unwrap_or_else(|error| panic!("{LIBRARY}: {error}; run `just bake`"))
}

/// What a tool was told on the command line, as `key=value`.
pub struct Args(HashMap<String, String>);

impl Args {
    /// Reads them.
    pub fn read() -> Self {
        let pair = |arg: String| arg.split_once('=').map(|(key, value)| (key.to_owned(), value.to_owned()));
        Self(std::env::args().skip(1).filter_map(pair).collect())
    }
    /// The value of `key`, if it was given.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }
    /// A number.
    pub fn number(&self, key: &str, default: f32) -> f32 {
        self.get(key)
            .map_or(default, |n| n.parse().unwrap_or_else(|_| panic!("{key} should be a number, not {n}")))
    }
    /// How the viewer has turned the picture, `yaw= pitch= distance=`, and slid it, `x= y= z=`.
    pub fn orbit(&self) -> Orbit {
        Orbit {
            yaw: self.number("yaw", 0.0),
            pitch: self.number("pitch", 0.0),
            distance: self.number("distance", 1.0),
            slide: ["x", "y", "z"].map(|axis| self.number(axis, 0.0)).into(),
        }
    }
    /// The picture size, `size=WxH`.
    pub fn size(&self, default: &str) -> (u32, u32) {
        let size = self.get("size").unwrap_or(default);
        let sides = size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
        sides.unwrap_or_else(|| panic!("size should be like 1280x720, not {size}"))
    }
}

/// Whether a block that reaches `half` from its middle shows the part of it that `p` is in, if it only draws these `cells`.
pub fn shows(half: Vec3, cells: u32, p: Vec3) -> bool {
    let [i, j, k] = ((p / half + 1.0) * 1.5).clamp(Vec3::ZERO, Vec3::splat(2.0)).to_array().map(|x| x as u32);
    cells >> (i + 3 * j + 9 * k) & 1 == 1
}

/// Leaves part of the graphics card's time to others, by resting after every picture.
pub struct Pace {
    /// Rest per time at work.
    rest: f32,
    costs: VecDeque<Duration>,
}

impl Pace {
    /// Takes only `share` of the time.
    pub fn new(share: f32) -> Self {
        Self { rest: 1.0 / share - 1.0, costs: VecDeque::new() }
    }
    /// Does some work, then rests.
    pub fn work<T>(&mut self, work: impl FnOnce() -> T) -> T {
        let clock = Instant::now();
        let result = work();
        // The quickest of the last few is what the work costs; the others had to wait for someone else's.
        self.costs.push_back(clock.elapsed());
        if self.costs.len() > 24 {
            self.costs.pop_front();
        }
        std::thread::sleep(self.costs.iter().min().expect("not empty").mul_f32(self.rest));
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_bare_where_nothing_is_drawn() {
        let mut picture =
            Picture { width: 4 * TILE, height: TILE, rgb: vec![140; (4 * TILE * TILE * 3) as usize] };
        assert_eq!(picture.bare_share(), 1.0);
        // One line through the first tile, and a second one that can hardly be made out through the next.
        for y in 0..TILE {
            let row = (y * picture.width * 3) as usize;
            picture.rgb[row + 30] = 200;
            picture.rgb[row + (3 * TILE) as usize] = 145;
        }
        assert_eq!(picture.bare_share(), 0.75);
    }
}
