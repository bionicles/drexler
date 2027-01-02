//! The browser face of the simulation: a canvas, a clock and a few questions the page may ask.
//!
//! The page owns time, touch and text. This side owns everything that is drawn or calculated.
#![cfg(target_arch = "wasm32")]

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use apm_core::{
    BuildPlan, Design, Factory, Method, exhaust, gaps::GAPS, material::MATERIALS, mill, programme, twin, units::EV,
};
use apm_render::{Quality, Renderer, STYLES, theme, wgpu};
use apm_scene::{
    Frame, Library,
    acts::key::{self, Key},
    shot::{Orbit, Viewport},
    story::{Director, Status},
    workshop::{self, Workshop},
};
use glam::{Vec2, Vec3};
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
    missed: bool,
    lost: Arc<AtomicBool>,
}

#[wasm_bindgen]
impl App {
    /// Starts drawing on `canvas`. `library` is the baked geometry file.
    pub async fn create(canvas: HtmlCanvasElement, library: &[u8], shadows: u32) -> Result<App, JsError> {
        let library = Library::from_bytes(library).map_err(|error| JsError::new(&error))?;
        // The page says how large and how fine before the first picture. Until then, the least will do.
        let size = (1, 1);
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
            missed: false,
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

    /// Sets the viewer's own turn, tilt (radians), distance multiplier, and how far the look has slid: see [`Orbit`].
    pub fn set_orbit(&mut self, yaw: f32, pitch: f32, distance: f32, x: f32, y: f32, z: f32) {
        self.orbit = Orbit { yaw, pitch, distance, slide: Vec3::new(x, y, z) };
    }

    /// How that has to change for the scene to follow a finger by so many CSS pixels.
    pub fn followed(&self, dx: f32, dy: f32) -> Vec<f32> {
        let high = self.config.height as f32 / self.renderer.density;
        self.orbit.followed(&self.frame.camera, Vec2::new(dx, dy) / high).to_array().into()
    }

    /// Which chambers of the workshop lead to the one at a point of the picture, given as shares of its width and height.
    pub fn way_to(&self, x: f32, y: f32) -> Option<Vec<u8>> {
        self.workshop.way_to(Vec2::new(2.0 * x - 1.0, 1.0 - 2.0 * y))
    }

    /// Takes the way through these chambers: see [`Workshop::take`]. Returns how far the look has to slide with it.
    pub fn take_way(&mut self, rows: &[u8]) -> Vec<f32> {
        self.workshop.take(rows).to_array().into()
    }

    /// Which chambers lead to the one in view, so many stages in.
    pub fn way(&self, depth: usize) -> Vec<u8> {
        self.workshop.way(depth).to_vec()
    }

    /// Whether the browser took the graphics device away. If so, create a new [`App`].
    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// Whether the last picture did not get on to the canvas. If so, draw it again.
    pub fn has_missed(&self) -> bool {
        self.missed
    }

    /// Draws the moment `t` of the story, in the style that it asks for, and returns the read-outs as JSON. Atoms jiggle by
    /// the clock `now`, in seconds.
    pub fn draw_story(&mut self, t: f32, now: f64) -> Result<String, JsError> {
        let status = self.director.compose(t, &self.view(), &self.orbit, &mut self.frame);
        let style = STYLES.iter().position(|style| Some(style.id) == status.style).unwrap_or_default();
        self.present(&status, style, now)
    }

    /// Free play: moves time on by `seconds` of watching (negative for the service view) and
    /// draws `product` being made, magnified by `zoom` stages, in the factory (or both) that `design` stands for in
    /// [`workshop::DESIGNS`]. `style` is a position in the list from [`facts`]. Returns the read-outs as JSON.
    pub fn draw_workshop(
        &mut self,
        product: usize,
        design: usize,
        seconds: f64,
        zoom: f64,
        style: usize,
        now: f64,
    ) -> Result<String, JsError> {
        let methods = *workshop::DESIGNS.get(design).ok_or_else(|| JsError::new("no such design"))?;
        let (view, kits) = (self.view(), self.director.kits());
        let status =
            self.workshop.compose(kits, product, methods, seconds, zoom, &view, &self.orbit, &mut self.frame);
        self.present(&status, style, now)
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
    fn present(&mut self, status: &Status, style: usize, now: f64) -> Result<String, JsError> {
        // Wrapped so that single precision stays fine enough however long the page is open.
        self.frame.jiggle_clock = (now % 1024.0) as f32;
        self.renderer.set_style(style);
        let texture = self.texture();
        self.missed = texture.is_none();
        if let Some(texture) = texture {
            self.renderer.render(&self.frame, &texture.texture.create_view(&Default::default()));
            self.renderer.gpu().1.present(texture);
        }
        Ok(serde_json::to_string(status)?)
    }

    /// What to draw on. A canvas that has changed, or was taken away, is set up again. One that is hidden has nothing now.
    fn texture(&self) -> Option<wgpu::SurfaceTexture> {
        use wgpu::CurrentSurfaceTexture as Current;
        let mut now = self.surface.get_current_texture();
        if let Current::Outdated | Current::Lost = now {
            self.surface.configure(self.renderer.gpu().0, &self.config);
            now = self.surface.get_current_texture();
        }
        match now {
            Current::Success(texture) | Current::Suboptimal(texture) => Some(texture),
            _ => None,
        }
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

/// What the twin of the line says to a question, both as JSON: see [`twin::Asked`] and [`twin::Answer`].
#[wasm_bindgen]
pub fn ask_twin(asked: &str) -> Result<String, JsError> {
    Ok(serde_json::to_string(&twin::ask(&serde_json::from_str(asked)?))?)
}

/// How heat at `t` kelvin shakes one of the tools: how far along its softest and its stiffest direction (m), the angle from a
/// row of atoms to the stiffest one, and the chance that it is off by more than `reach` metres.
#[wasm_bindgen]
pub fn shaken(tool: usize, reach: f64, t: f64) -> Vec<f64> {
    let tool = &mill::TOOLS[tool.min(mill::TOOLS.len() - 1)];
    let [soft, stiff] = tool.trembles(t);
    vec![soft, stiff, tool.axes().1, tool.misses(reach, t)]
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
    /// A tool, and its stiffness along the softest and the stiffest direction, N/m.
    #[derive(Serialize)]
    struct Handle {
        #[serde(flatten)]
        tool: &'static mill::Tool,
        axes: [f64; 2],
    }
    /// What it takes to put a tool in the right place: how far it may be off (m), and how often it may be off by more.
    #[derive(Serialize)]
    struct Aim {
        tools: Vec<Handle>,
        reach: f64,
        allowed: f64,
        pairs: f64,
        steps: f64,
    }
    /// Tool turns per second before and after allowing for rejects. Times in seconds at the latter speed.
    #[derive(Serialize)]
    struct Drum {
        nominal: f64,
        daily: f64,
        dose: f64,
        binding: f64,
        waits: f64,
        pitch: f64,
        force: f64,
    }
    /// How hydrogen leaves the crystal that takes it out: what it takes, eV, how often it tries, 1/s, how rarely it may stay, and
    /// what it may have to climb to get on to the crystal, eV.
    #[derive(Serialize)]
    struct Exhaust {
        takes: f64,
        tries: f64,
        missed: f64,
        visits: i32,
    }
    #[derive(Serialize)]
    struct Lock {
        hits: f64,
        dose: f64,
        stick: f64,
        wrong: f64,
        blind: f64,
        heads: f64,
        poison: f64,
        cold: f64,
        warm: f64,
        gas: f64,
        changes: f64,
        allowance: f64,
        room: f64,
        hot: f64,
        capacity: f64,
        pitch: f64,
        row: f64,
        speed: f64,
    }
    use apm_core::supply;
    #[derive(Serialize)]
    struct Facts {
        paints: Vec<Swatch>,
        /// How long a tool stays where it has work to do, s.
        stays: f64,
        /// How hard a part pulls at the edge of the hand that moves it, Pa, if a car takes so long, s.
        hands: [[f64; 2]; 2],
        /// How warm the coolest and the hottest mills are, K.
        warm: [f64; 2],
        styles: Vec<Choice>,
        materials: &'static [apm_core::Material],
        gaps: &'static [apm_core::gaps::Gap],
        changes: &'static [twin::Change],
        /// What all mills weigh, kg.
        mills: f64,
        questions: &'static [programme::Question],
        experiments: &'static [programme::Experiment],
        timeline: apm_scene::timeline::Timeline,
        keys: Vec<Key>,
        samples: apm_core::strategy::latch::Samples,
        aim: Aim,
        drum: Drum,
        exhaust: Exhaust,
        pressure: f64,
        vacancy: f64,
        sheet: Vec<(f64, Option<f64>)>,

        motor_mass: f64,
        lock: Lock,
    }
    let swatch = |(paint, light, dark)| Swatch {
        name: format!("{paint:?}"),
        light: format!("#{light:06X}"),
        dark: format!("#{dark:06X}"),
    };
    let timeline = apm_scene::timeline::Timeline::load();
    let missed = mill::mistakes_allowed(mill::MAX_PAIRS) / mill::STEPS_PER_PAIR;
    let daily = twin::Line::demo().forecast(1.0).tools;
    let beat = (mill::TOOLS_AROUND * daily).recip();
    // Three drums per bay. Each beat advances the belt one tool spacing.
    let spacing = f64::from(apm_geom::mill::BAY) / 3.0 / f64::from(apm_geom::mill::PITCH);
    Ok(serde_json::to_string(&Facts {
        paints: theme::swatches().map(swatch).collect(),
        stays: mill::CONTACT / daily,
        hands: [Factory::stocked(), Factory::demo()]
            .map(|it| it.stage(0).period)
            .map(|period| [period, apm_core::strategy::grip::required(period)]),
        warm: mill::MILLS_AT,
        styles: STYLES.iter().map(|style| Choice { id: style.id, name: style.name }).collect(),
        materials: &MATERIALS,
        gaps: GAPS,
        changes: &twin::CHANGES,
        mills: twin::wear::weight(),
        questions: programme::QUESTIONS,
        experiments: programme::EXPERIMENTS,
        keys: key::keys(&timeline.cues()),
        samples: apm_core::strategy::latch::samples(),
        aim: Aim {
            tools: mill::TOOLS.iter().map(|tool| Handle { tool, axes: tool.axes().0 }).collect(),
            reach: mill::HALFWAY,
            allowed: missed,
            pairs: mill::MAX_PAIRS,
            steps: mill::STEPS_PER_PAIR,
        },
        drum: Drum {
            nominal: mill::unhurried(),
            daily,
            dose: supply::FILL,
            binding: exhaust::BINDING / EV,
            waits: mill::TO_TAKER / daily,
            pitch: spacing * beat,
            force: mill::HANDLE * 1e9,
        },
        pressure: exhaust::PRESSURE,
        vacancy: exhaust::RESIDUE,
        sheet: (300..=750)
            .step_by(10)
            .map(|c| {
                let t = f64::from(c) + 273.15;
                (
                    exhaust::occupied(exhaust::PRESSURE, exhaust::GRIP, t),
                    exhaust::sheet_time(t, exhaust::PRESSURE, exhaust::RESIDUE),
                )
            })
            .collect(),
        motor_mass: twin::wear::motor_mass(),
        lock: Lock {
            hits: supply::hits(supply::DOSE),
            dose: supply::DOSE,
            stick: supply::STICK,
            wrong: supply::WRONG,
            blind: supply::BLIND,
            heads: supply::HEADS,
            poison: supply::poison(supply::hits(supply::DOSE)),
            cold: exhaust::PASSAGE.long / exhaust::PASSAGE.speed,
            warm: exhaust::WARM,
            gas: exhaust::residue(),
            changes: exhaust::CHANGES,
            allowance: supply::STRAYS / supply::capacity(),
            room: apm_core::units::T_ROOM,
            hot: exhaust::HOT,
            capacity: supply::capacity(),
            pitch: supply::PITCH,
            row: supply::ROW,
            speed: exhaust::PASSAGE.speed,
        },
        exhaust: Exhaust { takes: exhaust::LEAVING / EV, tries: exhaust::TRIES, missed, visits: 1 },
        timeline,
    })?)
}
