//! Free play: any product, at any magnification, forwards or backwards.

use apm_core::{Factory as Model, Method, factory::REFERENCE_SPEED};
use glam::{Vec2, Vec3};

use crate::{
    factory::{Eye, Factory, Moment, RATIO, Route, Site},
    frame::Frame,
    library::{Kits, ProductKit},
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

/// How long the picture takes to fade out or in, s.
const FADE: f64 = 0.3;
/// If less time than this passes from one picture to the next, the machines stand still, or are about to, s. No screen shows
/// pictures as quickly as that.
const STILL: f64 = 2e-3;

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

    /// How many products have been ordered.
    fn orders(&self, backwards: bool) -> i64 {
        if backwards && self.method == Method::Arms { 1 } else { i64::MAX }
    }

    /// Whether the stage-`depth` chamber that we look into has anything to do.
    fn is_busy(&self, product: &ProductKit, backwards: bool, depth: u32) -> bool {
        self.factory.hero_is_busy(product, self.orders(backwards), self.cycles, depth)
    }

    /// Goes on, or back, to when all `stages` on the way in have something to do, or at least those down to the one at `depth`, which
    /// we look into. Returns whether there is such a time.
    fn skip(&mut self, product: &ProductKit, backwards: bool, stages: u32, depth: u32) -> bool {
        self.skip_to(product, backwards, stages) || self.skip_to(product, backwards, depth + 1)
    }

    fn skip_to(&mut self, product: &ProductKit, backwards: bool, stages: u32) -> bool {
        const TRIES: usize = 2000;
        let before = self.cycles;
        for _ in 0..TRIES {
            let Some(idle) = (0..stages).find(|&depth| !self.is_busy(product, backwards, depth)) else {
                return true;
            };
            // To the beginning of its next product, or to the end of the last.
            let now = self.factory.hero_cycles(self.cycles, idle).floor();
            let next = if backwards { now - 1e-3 } else { now + 1.0 + 1e-3 };
            self.cycles = self.factory.outermost_cycles(next, idle);
            if backwards && self.cycles < NOTHING_LEFT {
                self.cycles += if self.method == Method::Arms { DRIVING_IN - NOTHING_LEFT } else { PLENTY };
            }
        }
        self.cycles = before;
        false
    }
}

/// What a picture of one factory showed.
#[derive(Clone, Copy, Debug)]
struct Seen {
    moment: Moment,
    eye: Eye,
    /// The usual distance of the eye.
    usual: f32,
}

/// The state of free play.
#[derive(Clone, Debug)]
pub struct Workshop {
    benches: [Bench; 2],
    /// How far the picture has faded, to skip a time in which the chamber in view has nothing to do.
    veil: f64,
    /// The way inwards that the view takes.
    way: Route,
    /// Where on which way there never is anything to do, so that nothing can be skipped.
    barren: Option<(Route, u32)>,
    /// The last picture, unless it showed two factories.
    seen: Option<Seen>,
}

impl Default for Workshop {
    fn default() -> Self {
        Self {
            benches: [Method::Arms, Method::Line].map(Bench::new),
            veil: 0.0,
            way: Route::default(),
            barren: None,
            seen: None,
        }
    }
}

impl Workshop {
    /// Starts over with an empty bench.
    pub fn restart(&mut self) {
        *self = Self::default();
    }

    /// Which chambers lead to the one that is seen at a point of the picture, whose edges are at -1 and 1.
    pub fn way_to(&self, point: Vec2) -> Option<Vec<u8>> {
        /// Smaller ones than this many pixels are hard to hit.
        const LEAST: f32 = 24.0;
        let Seen { moment, eye, .. } = self.seen?;
        moment.way_to(&eye, eye.ray(point), LEAST)
    }

    /// Takes the way through these chambers from now on: which of the three at the window comes next at every stage, the lowest
    /// being 0. If the view slides by what this returns, as in [`Orbit::slide`], the picture stays where it is.
    pub fn take(&mut self, rows: &[u8]) -> Vec3 {
        let before = std::mem::replace(&mut self.way, Route::through(rows));
        for bench in &mut self.benches {
            bench.factory.take(self.way);
        }
        self.seen.take().map_or(Vec3::ZERO, |Seen { moment, usual, .. }| {
            let aside = before.looks_aside(moment.zoom) - self.way.looks_aside(moment.zoom);
            (aside * (RATIO as f64).powf(moment.zoom)).as_vec3() / usual
        })
    }

    /// Which chambers lead to the one in view, `depth` stages in.
    pub fn way(&self, depth: usize) -> &[u8] {
        self.way.to(depth)
    }

    fn bench(&mut self, method: Method) -> &mut Bench {
        self.benches.iter_mut().find(|bench| bench.method == method).expect("one for each")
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
        // Where the product is hollow, chambers have nothing to do, some for a long time. Nobody wants to watch that.
        let (depth, backwards) = (zoom.round() as u32, seconds < 0.0);
        // While they stand still, there is nothing to wait for either.
        let here = (self.way, depth);
        let stands = seconds.abs() < STILL;
        let idle = methods.len() == 1 && !stands && self.barren != Some(here) && {
            let bench = self.bench(methods[0]);
            let idle = !bench.is_busy(&kits.products[product], backwards, depth);
            if idle && self.veil >= 1.0 {
                let is_over = self.bench(methods[0]).skip(&kits.products[product], backwards, model.stages, depth);
                self.barren = (!is_over).then_some(here);
            }
            idle && self.veil < 1.0
        };
        let faded = self.veil + seconds.abs() / if idle { FADE } else { -FADE };
        self.veil = if stands { 0.0 } else { faded.clamp(0.0, 1.0) };
        out.veil = self.veil as f32;
        self.seen = None;
        for (place, (method, model)) in methods.iter().zip(&models).enumerate() {
            let bench = self.bench(*method);
            bench.turn(seconds * pace / model.stage(0).period);
            let moment = Moment {
                cycles: bench.cycles,
                orders: bench.orders(backwards),
                collected: i64::MIN,
                has_platform: true,
                time: bench.cycles,
                stages: model.stages as i32,
                zoom,
                site: Site { origin: Vec3::NEG_Y * BELOW * place as f32, ..Site::default() },
                eye,
                about: None,
                heat: 0.0,
                blur: 0.0,
                worn: None,
                way: bench.factory.way(),
            };
            bench.factory.draw(kits, product, &moment, seen, out);
            if methods.len() == 1 {
                self.seen = Some(Seen { moment, eye: seen, usual: camera.focus / orbit.distance });
            }
        }

        let stage = model.stage(zoom.round() as u32);
        let width = 2.0 * (0.5 * camera.fov_y).tan() * view.aspect * camera.focus;
        let is_barren = methods.len() == 1 && self.barren == Some(here);
        let place = match methods {
            [_] if self.veil > 0.0 => "Skipping an idle spell".into(),
            [_] => format!("Stage {} of {}", stage.index + 1, model.stages),
            _ => "Arms above, line below".into(),
        };
        Status {
            view_width: f64::from(width) * model.chamber[0] * slowdown,
            place,
            hertz: (methods.len() == 1 && !is_barren).then_some(stage.arm_hz),
            parallel: Some(stage.chambers),
            clock: seconds.signum() * pace,
            style: None,
            legend: Vec::new(),
            idle: is_barren,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::tests::{outline, outline_of, outline_of_car};

    #[test]
    fn there_is_always_a_time_when_all_stages_are_busy() {
        let car = outline_of_car();
        for (method, backwards) in [(Method::Arms, false), (Method::Arms, true), (Method::Line, false)] {
            for start in 0..20 {
                let mut bench = Bench::new(method);
                bench.cycles = if backwards { 0.05 * f64::from(start) } else { 1.0 + 0.13 * f64::from(start) };
                let before = bench.cycles;
                bench.skip(&car, backwards, 14, 0);
                let busy = (1..14).all(|depth| bench.is_busy(&car, backwards, depth));
                assert!(busy, "{method:?} {backwards} from {before}: {}", bench.cycles);
                assert!(
                    backwards || (0.0..1.5).contains(&(bench.cycles - before)),
                    "{before} to {}",
                    bench.cycles
                );
            }
        }
    }

    /// Thin products are hollow on the way in, and may never keep all stages busy at once.
    #[test]
    fn the_outermost_chamber_always_finds_something_to_do() {
        let product = outline_of(&apm_geom::Product::catalogue()[1]());
        assert_eq!(product.id, "humanoid");
        for method in [Method::Arms, Method::Line] {
            let mut bench = Bench::new(method);
            bench.cycles = -0.5;
            assert!(bench.skip(&product, false, 13, 0), "{method:?}");
            assert!(bench.is_busy(&product, false, 0), "{method:?}");
        }
    }

    #[test]
    fn a_picture_that_stands_still_is_never_faded() {
        let kits = outline().kits;
        let view = Viewport { aspect: 1.6, height: 300.0, covered: [0.0; 2], fineness: 0.0 };
        let mut workshop = Workshop::default();
        let mut veils = Vec::new();
        for _ in 0..400 {
            for seconds in [0.02, 1e-8] {
                let mut frame = Frame::default();
                workshop.compose(&kits, 0, DESIGNS[0], seconds, 3.0, &view, &Orbit::default(), &mut frame);
                veils.push((seconds, frame.veil));
            }
            workshop.compose(&kits, 0, DESIGNS[0], 0.05, 3.0, &view, &Orbit::default(), &mut Frame::default());
        }
        assert!(veils.iter().any(|(seconds, veil)| *seconds > STILL && *veil > 0.0), "nothing was skipped");
        assert!(veils.iter().all(|(seconds, veil)| *seconds > STILL || *veil == 0.0));
    }

    /// Any chamber at the window can be tapped, and going there moves the picture without a jump.
    #[test]
    fn one_can_leap_into_every_box_at_the_window() {
        let kits = outline().kits;
        let view = Viewport { aspect: 1.6, height: 900.0, covered: [0.0, 0.1], fineness: 1.0 };
        let mut workshop = Workshop::default();
        let show = |workshop: &mut Workshop, zoom: f64, slide: Vec3| {
            let orbit = Orbit { slide, ..Orbit::default() };
            workshop.compose(&kits, 0, DESIGNS[0], 1e-6, zoom, &view, &orbit, &mut Frame::default());
            workshop.seen.expect("one factory")
        };
        let mut way: Vec<u8> = Vec::new();
        // Into a box, or over to the one beside.
        for (goes_in, row) in [(true, 2), (false, 0), (true, 0), (true, 1), (false, 2), (true, 2), (false, 1)] {
            let next = [&way[..way.len() - usize::from(!goes_in)], &[row]].concat();
            let zoom = way.len() as f64;
            let before = show(&mut workshop, zoom, Vec3::ZERO);
            // Where that box is in the picture, as it is now.
            let route = Route::through(&next);
            let (on_route, _) = Moment { way: route, ..before.moment }.place_of(next.len() as i32);
            let aside = route.looks_aside(zoom) - workshop.way.looks_aside(zoom);
            let there = on_route + (aside * 3f64.powf(zoom)).as_vec3();
            let seen = Vec3::from(before.eye.axes.transpose() * glam::Vec3A::from(there));
            let point = seen.truncate() / seen.z / before.eye.tan_half;
            if point.abs().max_element() < 0.98 {
                assert_eq!(workshop.way_to(point), Some(next.clone()), "from {way:?}");
            }
            let slide = workshop.take(&next);
            let after = show(&mut workshop, zoom, slide);
            let (place, _) = after.moment.place_of(next.len() as i32);
            assert!((place - there).length() < 2e-3, "it jumps from {there} to {place}");
            way = next;
        }
    }
}
