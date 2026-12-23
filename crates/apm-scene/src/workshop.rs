//! Free play: any product, at any magnification, forwards or backwards.

use apm_core::{Factory as Model, Method, factory::REFERENCE_SPEED};
use glam::Vec3;

use crate::{
    factory::{Factory, Moment, RATIO, Site},
    frame::Frame,
    library::Kits,
    shot::{Orbit, Shot, Viewport},
    story::Status,
};

/// Watching time for one product at the outermost stage, s. Small products are really much faster, so
/// the read-out says how much we slow them down.
const SECONDS_PER_PRODUCT: f64 = 26.0;
/// Size of the blocks that the last stage picks from the shelves, m.
pub const MICROBLOCK: f64 = 0.8e-6;

/// Phase at which a product being recycled is just outside the door, and at which the bench and the
/// hatches behind it are empty.
const DRIVING_IN: f64 = 0.999;
const NOTHING_LEFT: f64 = -0.16;
/// So many products that the pipeline of a line is full, and the dock behind it too.
const PLENTY: f64 = 4.0;

/// The choices of what to show: the book's factory, our own, or both.
pub const DESIGNS: [&[Method]; 3] = [&[Method::Arms], &[Method::Line], &[Method::Arms, Method::Line]];

/// How far below the first factory the second one stands, where both are shown.
const BELOW: f32 = 0.66;

/// A factory at work.
#[derive(Clone, Debug)]
struct Bench {
    method: Method,
    factory: Factory,
    /// Products begun, fraction included.
    cycles: f64,
}

impl Bench {
    /// One whose pipeline is nearly full, so that something happens at once.
    fn new(method: Method) -> Self {
        Self { method, factory: Factory::new(method), cycles: Self::start(method) }
    }

    fn start(method: Method) -> f64 {
        match method {
            Method::Arms => -0.12,
            Method::Line => -0.80,
        }
    }

    /// Moves time on by so many products (negative: recycling).
    fn turn(&mut self, products: f64) {
        if products < 0.0 {
            self.cycles = match self.method {
                // Only the product on the bench is taken apart. When it is gone, another one drives in.
                Method::Arms if self.cycles < NOTHING_LEFT => DRIVING_IN,
                Method::Arms => self.cycles.min(self.cycles.fract()),
                // One after another drives in. Every product is like the last, so nobody sees the count start over.
                Method::Line if self.cycles < PLENTY => self.cycles + PLENTY,
                Method::Line => self.cycles,
            };
        }
        self.cycles += products;
    }
}

/// The state of free play.
#[derive(Clone, Debug)]
pub struct Workshop {
    benches: [Bench; 2],
}

impl Default for Workshop {
    fn default() -> Self {
        Self { benches: [Method::Arms, Method::Line].map(Bench::new) }
    }
}

impl Workshop {
    /// Starts over with an empty bench.
    pub fn restart(&mut self) {
        *self = Self::default();
    }

    /// The factory that would make a product by `method`.
    pub fn model(kits: &Kits, product: usize, method: Method) -> Model {
        let length = f64::from(kits.products[product].length);
        Model::for_product(length, MICROBLOCK, RATIO as u32, REFERENCE_SPEED).with(method)
    }

    /// Moves time on by `seconds` of watching (negative: recycling), then draws the factories that work by
    /// `methods`, one below the other. `zoom` counts stages; two factories are only shown whole.
    #[allow(clippy::too_many_arguments)]
    pub fn compose(
        &mut self,
        kits: &Kits,
        product: usize,
        methods: &[Method],
        seconds: f64,
        zoom: f64,
        view: &Viewport,
        orbit: &Orbit,
        out: &mut Frame,
    ) -> Status {
        let models: Vec<Model> = methods.iter().map(|method| Self::model(kits, product, *method)).collect();
        let model = &models[0];
        let zoom = if methods.len() > 1 { 0.0 } else { zoom.clamp(0.0, f64::from(model.stages - 1)) };
        let slowdown = (RATIO as f64).powf(-zoom);
        // The same for every method, so that they can be compared.
        let usual = Self::model(kits, product, Method::Arms).stage(0).period;
        let pace = usual / SECONDS_PER_PRODUCT * slowdown;

        let whole =
            Shot::new(Vec3::new(0.10, -0.02, 0.0), Vec3::new(0.62, 0.25, 0.30), [26.0, 50.0], [12.0, 16.0]);
        let nested =
            Shot::new(Vec3::new(-0.34, 0.0, 0.10), Vec3::new(0.54, 0.26, 0.24), [26.0, 48.0], [9.0, 11.0]);
        let both = Shot::new(
            Vec3::new(0.12, -0.5 * BELOW, 0.0),
            Vec3::new(0.70, 0.5 * BELOW + 0.25, 0.30),
            [24.0, 44.0],
            [8.0, 12.0],
        );
        let shot = if methods.len() > 1 { both } else { whole.blend(&nested, (zoom as f32).min(1.0)) };
        let (eye, camera, seen) = shot.frame(view, orbit);
        out.clear();
        out.camera = camera;
        out.veil = 0.0;
        for (place, (method, model)) in methods.iter().zip(&models).enumerate() {
            let bench = self.benches.iter_mut().find(|bench| bench.method == *method).expect("one for each");
            bench.turn(seconds * pace / model.stage(0).period);
            let moment = Moment {
                cycles: bench.cycles,
                orders: if seconds < 0.0 && *method == Method::Arms { 1 } else { i64::MAX },
                stages: model.stages as i32,
                zoom,
                site: Site { origin: Vec3::NEG_Y * BELOW * place as f32, ..Site::default() },
                eye,
            };
            bench.factory.draw(kits, product, &moment, seen, out);
        }

        let stage = model.stage(zoom.round() as u32);
        let width = 2.0 * (0.5 * camera.fov_y).tan() * view.aspect * camera.focus;
        let place = match methods {
            [_] => format!("Stage {} of {}", stage.index + 1, model.stages),
            _ => "Arms above, line below".into(),
        };
        Status {
            view_width: f64::from(width) * model.chamber[0] * slowdown,
            place,
            hertz: (methods.len() == 1).then_some(stage.arm_hz),
            parallel: Some(stage.chambers),
            clock: seconds.signum() * pace,
            style: None,
            legend: Vec::new(),
        }
    }
}
