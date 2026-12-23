//! The car factory: pressing the button, diving through its stages, the stockpile, and recycling.

use apm_core::Factory as Model;
use glam::Vec3;

use super::Act;
use crate::{
    ease::{linstep, ramp},
    factory::{Factory, Moment, RATIO, Site},
    frame::Frame,
    library::Kits,
    shot::{Orbit, Reel, Shot, Viewport},
    story::Status,
    timeline::Cues,
};

/// Spacing of the tabulated clock, s.
const TICK: f32 = 0.05;
/// How much faster than real time the car is taken apart.
const RECYCLE_SPEED: f64 = 1.5;
/// Cycle count at which the recycler has yet to open its door.
const DOOR_SHUT: f64 = 1.06;
/// Cycle count at which the finished car sits on the dock with everything put away.
const AT_REST: f64 = 1.22;
/// Where the outermost chamber is in its cycle when the camera returns from the depths: just before the
/// car leaves.
const RETURN: f64 = 0.80;

/// The recycler: the same factory in mirror image, sharing the dock.
const RECYCLER: Site = Site { origin: Vec3::new(1.65, 0.0, 0.0), mirrored: true };

/// Plays every chapter set in the factory.
pub struct FactoryTour {
    model: Model,
    factory: Factory,
    reel: Reel,
    /// When the camera moves between stages: (from, to, stage before, stage after).
    zooms: Vec<(f32, f32, f64, f64)>,
    /// `cycles[i]` is the outermost chamber's clock at `i * TICK`.
    cycles: Vec<f64>,
    electron: (f32, f32),
    single: f32,
    recycle: f32,
}

impl FactoryTour {
    /// Plans camera moves and clocks around the narration.
    pub fn new(cues: &Cues, duration: f32) -> Self {
        let model = Model::demo();
        let deepest = f64::from(model.stages - 1);
        let zooms = vec![
            (cues.start("follow") - 0.8, cues.start("third"), 0.0, 1.0),
            (cues.end("third") - 4.2, cues.end("length") + 0.5, 1.0, deepest),
            (cues.start("rise") - 0.5, cues.start("energy") - 0.5, deepest, 0.0),
        ];
        let mut tour = Self {
            factory: Factory::default(),
            reel: reel(cues),
            zooms,
            cycles: Vec::new(),
            electron: (cues.start("electron"), cues.start("kinds")),
            single: cues.start("growth"),
            recycle: cues.start("reverse") + 1.0,
            model,
        };
        tour.cycles = tour.tabulate(cues.end("press"), duration);
        tour
    }

    /// Integrates the outermost chamber's clock. While the view is magnified, time is slowed by the same
    /// factor, so that arms at every stage appear to move equally fast.
    fn tabulate(&self, press: f32, duration: f32) -> Vec<f64> {
        let period = self.model.stage(0).period;
        let mut cycles = -(self.model.fill_time() / period);
        let mut returned = false;
        (0..=(duration / TICK) as usize + 1)
            .map(|tick| {
                let t = tick as f32 * TICK;
                let now = cycles;
                if t >= press {
                    cycles += f64::from(TICK) / period * self.slowdown(t);
                }
                if t >= self.single && !returned {
                    (cycles, returned) = (RETURN, true);
                }
                if returned { now.min(AT_REST) } else { now }
            })
            .collect()
    }

    fn zoom(&self, t: f32) -> f64 {
        self.zooms
            .iter()
            .rfind(|(from, ..)| t >= *from)
            .map_or(0.0, |&(from, to, a, b)| a + (b - a) * f64::from(glide(linstep(from, to, t))))
    }

    fn slowdown(&self, t: f32) -> f64 {
        (RATIO as f64).powf(-self.zoom(t))
    }

    fn cycles_at(&self, t: f32) -> f64 {
        let at = f64::from((t / TICK).max(0.0));
        let index = (at as usize).min(self.cycles.len() - 2);
        let (a, b) = (self.cycles[index], self.cycles[index + 1]);
        a + (b - a) * (at - index as f64).min(1.0)
    }
}

/// Constant speed with soft ends: long zooms should feel like travel, not like a lurch.
fn glide(t: f32) -> f32 {
    const SOFT: f32 = 0.12;
    let area = 1.0 - SOFT;
    let distance = |t: f32| match t {
        t if t < SOFT => 0.5 * t * t / SOFT,
        t if t > 1.0 - SOFT => area - 0.5 * (1.0 - t) * (1.0 - t) / SOFT,
        t => t - 0.5 * SOFT,
    };
    distance(t) / area
}

/// Every camera position, in units of the magnified chamber.
fn reel(cues: &Cues) -> Reel {
    let v = Vec3::new;
    let whole = Shot::new(v(0.02, -0.01, 0.0), v(0.62, 0.27, 0.32), [24.0, 52.0], [11.0, 15.0]);
    let wall = Shot::new(v(-0.42, 0.0, 0.05), v(0.30, 0.22, 0.26), [40.0, 58.0], [7.0, 9.0]);
    let bench = Shot::new(v(0.02, -0.04, 0.0), v(0.44, 0.20, 0.26), [28.0, 50.0], [13.0, 17.0]);
    let close = Shot::new(v(0.10, -0.09, 0.0), v(0.33, 0.14, 0.18), [34.0, 46.0], [20.0, 24.0]);
    let side = Shot::new(v(0.10, -0.07, 0.0), v(0.36, 0.17, 0.20), [8.0, 32.0], [10.0, 16.0]);
    let dock = Shot::new(v(0.72, -0.07, 0.0), v(0.44, 0.18, 0.24), [34.0, 38.0], [12.0, 15.0]);
    // Keeps the limit point in view: the zoom converges on it.
    let nested = Shot::new(v(-0.38, 0.0, 0.12), v(0.52, 0.26, 0.24), [26.0, 48.0], [9.0, 11.0]);
    let grip = Shot::new(v(-0.22, 0.0, 0.05), v(0.26, 0.17, 0.20), [38.0, 52.0], [12.0, 14.0]);
    let shelves = Shot::new(v(-0.52, 0.0, 0.12), v(0.46, 0.22, 0.22), [30.0, 46.0], [10.0, 12.0]);
    let parked = Shot::new(v(0.82, -0.10, 0.0), v(0.38, 0.16, 0.22), [28.0, 34.0], [13.0, 16.0]);
    let recycler = Shot::new(v(1.40, -0.02, 0.0), v(0.80, 0.26, 0.30), [-20.0, -48.0], [11.0, 15.0]);
    let undone = Shot::new(v(1.72, -0.03, 0.0), v(0.58, 0.22, 0.26), [-34.0, -56.0], [14.0, 17.0]);
    let both = Shot::new(v(0.825, 0.0, 0.0), v(1.35, 0.30, 0.30), [18.0, 42.0], [16.0, 24.0]);

    Reel::default()
        .at(0.0, Shot { half: whole.half * 1.12, ..whole })
        .at(cues.start("wall") - 0.5, whole)
        .at(cues.start("wall") + 3.5, wall)
        .at(cues.end("wall") - 1.5, wall)
        .at(cues.end("press") + 0.6, whole)
        .at(cues.end("wait"), wall)
        .at(cues.start("arrive") + 3.0, bench)
        .at(cues.start("inside") + 0.5, bench)
        .at(cues.start("inside") + 4.0, close)
        .at(cues.end("thirty"), side)
        .at(cues.start("exit") + 2.5, dock)
        .at(cues.end("exit") + 0.5, dock)
        .at(cues.start("follow") + 2.5, nested)
        .at(cues.start("smallest"), nested)
        .at(cues.start("electron") + 1.0, grip)
        .at(cues.start("kinds") - 0.5, grip)
        .at(cues.start("kinds") + 3.0, shelves)
        .at(cues.start("rise") - 1.0, nested)
        .at(cues.start("energy") - 1.5, nested)
        .at(cues.start("energy") + 3.0, parked)
        .at(cues.start("reverse"), parked)
        .at(cues.start("reverse") + 4.0, recycler)
        .at(cues.start("loop") + 2.0, undone)
        .at(cues.end("loop"), undone)
        .at(cues.start("honest") + 5.0, both)
}

impl Act for FactoryTour {
    fn entrances(&self, cues: &Cues) -> Vec<f32> {
        vec![0.0, cues.start("rise") - 0.4, cues.start("once") - 0.4]
    }

    fn compose(&self, t: f32, kits: &Kits, view: &Viewport, orbit: &Orbit, out: &mut Frame) -> Status {
        let (eye, camera, seen) = self.reel.view(t).frame(view, orbit);
        out.camera = camera;

        let recycling = t > self.recycle;
        let factory = self.moment(t, eye);
        let zoom = factory.zoom;
        self.factory.draw(kits, 0, &factory, seen, out);
        if zoom == 0.0 && t >= self.single {
            // The door opens first. Then the car starts where the factory left it, just outside, and is unmade
            // in reverse order.
            let since = t - self.recycle;
            let undone = f64::from(since * if recycling { ramp(0.0, 1.0, since) } else { 1.0 });
            // From here on the car is the recycler's, however little of it has been undone.
            let latest = if recycling { 1f64.next_down() } else { DOOR_SHUT };
            let cycles = (1.0 - undone * RECYCLE_SPEED / self.model.stage(0).period).min(latest);
            let moment = Moment { cycles, orders: 1, site: RECYCLER, ..factory };
            self.factory.draw(kits, 0, &moment, seen, out);
        }
        self.status(t, zoom, view, &camera, recycling)
    }
}

impl FactoryTour {
    fn moment(&self, t: f32, eye: Vec3) -> Moment {
        Moment {
            cycles: self.cycles_at(t),
            // One car for the finale; a steady stream of them during the dive.
            orders: match t {
                t if t > self.recycle => 0,
                t if t >= self.single => 1,
                _ => i64::MAX,
            },
            stages: self.model.stages as i32,
            zoom: self.zoom(t),
            site: Site::default(),
            eye,
        }
    }

    fn status(&self, t: f32, zoom: f64, view: &Viewport, camera: &crate::Camera, recycling: bool) -> Status {
        let stage = self.model.stage(zoom.round() as u32);
        let unit = self.model.chamber[0] * (RATIO as f64).powf(-zoom);
        let width = 2.0 * (0.5 * camera.fov_y).tan() * view.aspect * camera.focus;
        Status {
            view_width: f64::from(width) * unit,
            place: if recycling {
                "Recycler".into()
            } else {
                format!("Stage {} of {}", stage.index + 1, self.model.stages)
            },
            hertz: Some(stage.arm_hz),
            parallel: Some(stage.chambers),
            clock: if recycling { RECYCLE_SPEED } else { self.slowdown(t) },
            style: (self.electron.0..self.electron.1).contains(&t).then_some("electron"),
            legend: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeline::Timeline;

    fn tour() -> (FactoryTour, Cues) {
        let timeline = Timeline::load();
        let cues = timeline.cues();
        (FactoryTour::new(&cues, timeline.duration), cues)
    }

    #[test]
    fn the_first_car_is_built_in_real_time_while_the_narrator_describes_it() {
        let (tour, cues) = tour();
        let press = cues.end("press");
        assert!((tour.cycles_at(press + 15.0) - 0.0).abs() < 0.01, "parts arrive 15 s after the button");
        assert!((tour.cycles_at(press + 45.0) - 1.0).abs() < 0.01, "the car is done 45 s after the button");
        // The door opens (phase 0.83–1) while the exit line is spoken.
        let leaving = press + 15.0 + 0.88 * 30.0;
        assert!((cues.start("exit") - 3.0..cues.end("exit")).contains(&leaving), "{leaving}");
    }

    #[test]
    fn the_dive_ends_at_the_last_stage_and_returns() {
        let (tour, cues) = tour();
        assert_eq!(tour.zoom(cues.end("exit")), 0.0);
        assert!((tour.zoom(cues.start("smallest") + 1.0) - 13.0).abs() < 1e-6);
        assert!(tour.zoom(cues.start("energy")).abs() < 1e-6);
    }

    #[test]
    fn the_clock_never_jumps_except_during_the_molecular_chapters() {
        let (tour, cues) = tour();
        for tick in 1..tour.cycles.len() {
            let t = tick as f32 * TICK;
            if (cues.start("molecules")..cues.start("rise") - 1.0).contains(&t) {
                continue;
            }
            assert!((tour.cycles[tick] - tour.cycles[tick - 1]).abs() < 0.01, "jump at {t}");
        }
    }

    #[test]
    fn nothing_in_view_is_left_out_on_any_screen() {
        let (tour, cues) = tour();
        for size in [(360, 880), (390, 844), (820, 1180), (1440, 900), (1720, 720)] {
            let view = Viewport::new(size, 1.0, [0.0, 0.0], 1.0);
            for t in (0..2000).map(|tick| cues.start("follow") + 0.1 * tick as f32) {
                let (eye, _, seen) = tour.reel.view(t).frame(&view, &Orbit::default());
                assert!(!tour.moment(t, eye).leaves_gaps(&seen), "{size:?} looks past the factory at {t}");
            }
        }
    }

    /// What a chamber makes depends on when we get there. Where the car is hollow, it has nothing to do, and nor has
    /// anything behind it. If this fails, the dive has to begin a little sooner or later.
    #[test]
    fn every_stage_we_visit_on_the_dive_is_at_work() {
        let (tour, cues) = tour();
        let car = crate::library::tests::outline_of_car();
        for tick in 0..=200 {
            let t = cues.start("third") + (cues.start("molecules") - cues.start("third")) * tick as f32 / 200.0;
            let (cycles, zoom) = (tour.cycles_at(t), tour.zoom(t));
            for depth in [zoom.floor() as u32, zoom.ceil() as u32] {
                assert!(
                    tour.factory.hero_is_busy(&car, i64::MAX, cycles, depth),
                    "idle at {t}: stage {depth}, {cycles}"
                );
            }
        }
    }
}
