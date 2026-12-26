//! The browser face of the simulation: a canvas, a clock and a few questions the page may ask.
//!
//! The page owns time, touch and text. This side owns everything that is drawn or calculated.
#![cfg(target_arch = "wasm32")]

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use apm_core::{BuildPlan, Design, Factory, Method, gaps::GAPS, material::MATERIALS, programme};
use apm_render::{Quality, Renderer, STYLES, theme, wgpu};
use apm_scene::{
    Frame, Library,
    acts::key::{self, Key},
    shot::{Orbit, Viewport},
    story::{Director, Status},
    workshop::{self, Workshop},
};
use serde::Serialize;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

/// The running simulation.
#[wasm_bindgen]
pub struct App {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    director: Director,
    workshop: Workshop,
    frame: Frame,
    orbit: Orbit,
    covered: [f32; 2],
    effort: f32,
    fineness: f32,
    lost: Arc<AtomicBool>,
}

#[wasm_bindgen]
impl App {
    /// Starts drawing on `canvas`. `library` is the baked geometry file.
    pub async fn create(canvas: HtmlCanvasElement, library: &[u8], shadows: u32) -> Result<App, JsError> {
        let library = Library::from_bytes(library).map_err(|error| JsError::new(&error))?;
        let size = (canvas.width().max(1), canvas.height().max(1));
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor::default()).await?;
        let lost = Arc::new(AtomicBool::new(false));
        device.on_uncaptured_error(Arc::new(|error: wgpu::Error| {
            web_sys::console::error_1(&error.to_string().into())
        }));
        device.set_device_lost_callback({
            let lost = lost.clone();
            move |_, _| lost.store(true, Ordering::Relaxed)
        });
        let format = surface
            .get_capabilities(&adapter)
            .formats
            .into_iter()
            .find(|format| !format.has_srgb_suffix())
            .ok_or_else(|| JsError::new("no usable canvas format"))?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            ..surface
                .get_default_config(&adapter, size.0, size.1)
                .ok_or_else(|| JsError::new("the canvas cannot be drawn on"))?
        };
        surface.configure(&device, &config);
        let quality = Quality { scale: 1.0, shadows };
        let renderer = Renderer::new(device, queue, &library.assets, format, size, quality);
        Ok(Self {
            surface,
            config,
            renderer,
            director: Director::new(library.kits),
            workshop: Workshop::default(),
            frame: Frame::default(),
            orbit: Orbit::default(),
            covered: [0.0; 2],
            effort: 1.0,
            fineness: 1.0,
            lost,
        })
    }

    /// Tells the renderer the canvas size in device pixels, how many of them make a CSS pixel, what
    /// fractions of the height are under labels at the top and under controls at the bottom, and how finely
    /// to draw inside: more than 1 is smoother than the screen; less is quicker, and leaves out the smallest
    /// things too.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, above: f32, below: f32, scale: f32) {
        let size = (width.max(1), height.max(1));
        if size != (self.config.width, self.config.height) {
            (self.config.width, self.config.height) = size;
            self.surface.configure(self.renderer.gpu().0, &self.config);
        }
        self.renderer.density = density;
        self.covered = [above, below];
        self.effort = scale;
        self.renderer.resize(size, scale);
    }

    /// How finely to draw chambers in chambers, from 0 for slow machines to 1.
    pub fn set_fineness(&mut self, fineness: f32) {
        self.fineness = fineness;
    }

    /// 0 for light surroundings, 1 for dark; in between while the system setting changes.
    pub fn set_darkness(&mut self, darkness: f32) {
        self.renderer.darkness = darkness;
    }

    /// Chooses a drawing style by its position in the list from [`facts`].
    pub fn set_style(&mut self, index: usize) {
        self.renderer.set_style(index);
    }

    /// Sets the viewer's own turn, tilt (radians) and distance multiplier.
    pub fn set_orbit(&mut self, yaw: f32, pitch: f32, distance: f32) {
        self.orbit = Orbit { yaw, pitch, distance };
    }

    /// Whether the browser took the graphics device away. If so, create a new [`App`].
    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// Draws the moment `t` of the story and returns the read-outs as JSON. `now` is wall-clock time in
    /// seconds: atoms keep jiggling while the story is paused.
    pub fn draw_story(&mut self, t: f32, now: f64) -> Result<String, JsError> {
        let status = self.director.compose(t, &self.view(), &self.orbit, &mut self.frame);
        self.present(&status, now)
    }

    /// Free play: moves time on by `seconds` of watching (negative: run backwards, i.e. recycle) and
    /// draws `product` being made, magnified by `zoom` stages, in the factory (or both) that `design` stands for in
    /// [`workshop::DESIGNS`]. Returns the read-outs as JSON.
    pub fn draw_workshop(
        &mut self,
        product: usize,
        design: usize,
        seconds: f64,
        zoom: f64,
        now: f64,
    ) -> Result<String, JsError> {
        let methods = *workshop::DESIGNS.get(design).ok_or_else(|| JsError::new("no such design"))?;
        let (view, kits) = (self.view(), self.director.kits());
        let status =
            self.workshop.compose(kits, product, methods, seconds, zoom, &view, &self.orbit, &mut self.frame);
        self.present(&status, now)
    }

    /// Clears the bench, for when another product is chosen.
    pub fn restart_workshop(&mut self) {
        self.workshop.restart();
    }

    /// The products that can be made, as JSON: id, name, length in metres and number of stages.
    pub fn products(&self) -> Result<String, JsError> {
        #[derive(Serialize)]
        struct Item<'a> {
            id: &'a str,
            name: &'a str,
            length: f32,
            stages: u32,
        }
        let kits = self.director.kits();
        let items: Vec<Item<'_>> = kits
            .products
            .iter()
            .enumerate()
            .map(|(index, kit)| Item {
                id: &kit.id,
                name: &kit.name,
                length: kit.length,
                stages: Workshop::model(kits, index, Method::Arms).stages,
            })
            .collect();
        Ok(serde_json::to_string(&items)?)
    }

    /// A build plan as JSON, for a factory with arms or for a `line`. `fills` overrides the fill of each material by
    /// index. NaN anywhere means "the usual value".
    pub fn plan(
        &self,
        product: usize,
        line: bool,
        speed: f64,
        microblock: f64,
        fills: &[f64],
    ) -> Result<String, JsError> {
        let kit = self.director.kits().products.get(product).ok_or_else(|| JsError::new("no such product"))?;
        let design = Design {
            name: kit.name.clone(),
            length: f64::from(kit.length),
            volumes: MATERIALS
                .iter()
                .filter_map(|material| {
                    let (_, volume) = kit.volumes.iter().find(|(index, _)| *index == material.id as u8)?;
                    let fill = fills.get(material.id as usize).copied().filter(|fill| fill.is_finite());
                    Some((material.id, *volume, fill))
                })
                .collect(),
        };
        let method = if line { Method::Line } else { Method::Arms };
        let usual = Workshop::model(self.director.kits(), product, method);
        let or = |value: f64, usual: f64| if value.is_finite() { value } else { usual };
        let factory = Factory::for_product(
            design.length,
            or(microblock, workshop::MICROBLOCK),
            usual.ratio,
            or(speed, usual.speed),
        )
        .with(method);
        Ok(serde_json::to_string(&BuildPlan::new(&design, factory))?)
    }

    /// Instances drawn last frame, for the performance read-out.
    pub fn instances(&self) -> usize {
        self.frame.instance_count()
    }
}

impl App {
    fn view(&self) -> Viewport {
        let size = (self.config.width, self.config.height);
        Viewport::new(size, self.renderer.density, self.covered, self.effort).with_fineness(self.fineness)
    }

    /// Shows the composed frame and hands its read-outs to the page.
    fn present(&mut self, status: &Status, now: f64) -> Result<String, JsError> {
        // Wrapped so that single precision stays fine enough however long the page is open.
        self.frame.jiggle_clock = (now % 1024.0) as f32;
        use wgpu::CurrentSurfaceTexture as Current;
        // If the canvas is hidden or being resized there is nothing to draw on; the next frame will do.
        if let Current::Success(texture) | Current::Suboptimal(texture) = self.surface.get_current_texture() {
            self.renderer.render(&self.frame, &texture.texture.create_view(&Default::default()));
            self.renderer.gpu().1.present(texture);
        }
        Ok(serde_json::to_string(status)?)
    }
}

/// What to find out next with `budget` dollars, as JSON, supposing some results: a list of pairs, each the name of an
/// experiment and "good", "bad" or "nothing".
#[wasm_bindgen]
pub fn programme(budget: f64, news: &str) -> Result<String, JsError> {
    let news: Vec<(String, programme::News)> = serde_json::from_str(news)?;
    let mut programme = programme::Programme::default();
    for (experiment, news) in &news {
        programme.suppose(experiment, *news);
    }
    Ok(serde_json::to_string(&programme.plan(budget))?)
}

/// Things the page shows that never change: styles, products, materials, what is open, the timeline.
#[wasm_bindgen]
pub fn facts() -> Result<String, JsError> {
    #[derive(Serialize)]
    struct Choice {
        id: &'static str,
        name: &'static str,
    }
    /// A paint's colours as CSS hex.
    #[derive(Serialize)]
    struct Swatch {
        name: String,
        light: String,
        dark: String,
    }
    #[derive(Serialize)]
    struct Facts {
        paints: Vec<Swatch>,
        styles: Vec<Choice>,
        materials: &'static [apm_core::Material],
        gaps: &'static [apm_core::gaps::Gap],
        questions: &'static [programme::Question],
        experiments: &'static [programme::Experiment],
        timeline: apm_scene::timeline::Timeline,
        keys: Vec<Key>,
    }
    let swatch = |(paint, light, dark)| Swatch {
        name: format!("{paint:?}"),
        light: format!("#{light:06X}"),
        dark: format!("#{dark:06X}"),
    };
    let timeline = apm_scene::timeline::Timeline::load();
    Ok(serde_json::to_string(&Facts {
        paints: theme::swatches().map(swatch).collect(),
        styles: STYLES.iter().map(|style| Choice { id: style.id, name: style.name }).collect(),
        materials: &MATERIALS,
        gaps: GAPS,
        questions: programme::QUESTIONS,
        experiments: programme::EXPERIMENTS,
        keys: key::keys(&timeline.cues()),
        timeline,
    })?)
}
