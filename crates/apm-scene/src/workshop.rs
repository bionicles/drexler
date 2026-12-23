//! Free play: any product, at any magnification, forwards or backwards.

use apm_core::{Factory as Model, factory::REFERENCE_SPEED};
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

/// The state of free play.
#[derive(Clone, Debug)]
pub struct Workshop {
    factory: Factory,
    cycles: f64,
}

impl Default for Workshop {
    fn default() -> Self {
        // Start with the pipeline nearly full, so something happens at once.
        Self { factory: Factory::default(), cycles: -0.12 }
    }
}

impl Workshop {
    /// Starts over with an empty bench.
    pub fn restart(&mut self) {
        self.cycles = Self::default().cycles;
    }

    /// The factory that would make a product.
    pub fn model(kits: &Kits, product: usize) -> Model {
        Model::for_product(f64::from(kits.products[product].length), MICROBLOCK, RATIO as u32, REFERENCE_SPEED)
    }

    /// Moves time on by `seconds` of watching (negative: recycling), then draws. `zoom` counts stages.
    #[allow(clippy::too_many_arguments)]
    pub fn compose(
        &mut self,
        kits: &Kits,
        product: usize,
        seconds: f64,
        zoom: f64,
        view: &Viewport,
        orbit: &Orbit,
        out: &mut Frame,
    ) -> Status {
        let model = Self::model(kits, product);
        let zoom = zoom.clamp(0.0, f64::from(model.stages - 1));
        let slowdown = (RATIO as f64).powf(-zoom);
        let recycling = seconds < 0.0;
        if recycling {
            // Only the product on the bench is taken apart. When it is gone, another one drives in.
            self.cycles =
                if self.cycles < NOTHING_LEFT { DRIVING_IN } else { self.cycles.min(self.cycles.fract()) };
        }
        self.cycles += seconds / SECONDS_PER_PRODUCT * slowdown;

        let whole =
            Shot::new(Vec3::new(0.10, -0.02, 0.0), Vec3::new(0.62, 0.25, 0.30), [26.0, 50.0], [12.0, 16.0]);
        let nested =
            Shot::new(Vec3::new(-0.34, 0.0, 0.10), Vec3::new(0.54, 0.26, 0.24), [26.0, 48.0], [9.0, 11.0]);
        let shot = whole.blend(&nested, (zoom as f32).min(1.0));
        let (eye, camera, seen) = shot.frame(view, orbit);
        out.clear();
        out.camera = camera;
        out.veil = 0.0;
        let moment = Moment {
            cycles: self.cycles,
            orders: if recycling { 1 } else { i64::MAX },
            stages: model.stages as i32,
            zoom,
            site: Site::default(),
            eye,
        };
        self.factory.draw(kits, product, &moment, seen, out);

        let stage = model.stage(zoom.round() as u32);
        let width = 2.0 * (0.5 * camera.fov_y).tan() * view.aspect * camera.focus;
        let rate = seconds.signum() * model.stage(0).period / SECONDS_PER_PRODUCT * slowdown;
        Status {
            view_width: f64::from(width) * model.chamber[0] * slowdown,
            place: format!("Stage {} of {}", stage.index + 1, model.stages),
            hertz: Some(stage.arm_hz),
            parallel: Some(stage.chambers),
            clock: rate,
            style: None,
            legend: Vec::new(),
        }
    }
}
