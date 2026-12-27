//! Camera moves over any distance and any magnification, from the garage to a single molecule.
//!
//! Every place is measured from the middle of the works behind the hatch that we look into, in lengths of their first
//! chamber. The garage is then millions of units away, and a molecule a few ten-thousandths of a unit wide.

use apm_geom::{machines::DEPTH, mill::BAY};
use glam::{DVec3, Vec3};

use crate::{
    ease::linstep,
    factory::{
        HERO, LIMIT, Moment, RATIO, Route, STOCK_BAYS, Site, WORKS_STAGES, feeder_center, joint::Seam,
        works_center, works_zoom,
    },
    shot::Shot,
};

/// Length of the first chamber of the works, nm.
pub const WORKS: f64 = BAY as f64 * 27.0;

fn power(exponent: f64) -> f64 {
    (RATIO as f64).powf(exponent)
}

/// A view that fits a box into the screen, anywhere in the factory.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// Centre of the box.
    center: DVec3,
    /// Half its size.
    half: DVec3,
    /// Magnification, in stages. Time is slowed by it.
    pub zoom: f64,
    yaw: [f32; 2],
    pitch: [f32; 2],
}

/// Place of the bay that the mill we look into begins with.
fn bay() -> DVec3 {
    let step = feeder_center(HERO).as_dvec3();
    (0..WORKS_STAGES).fold(DVec3::ZERO, |at, stage| at + step * power(-f64::from(stage)))
}

impl Look {
    /// The `shot` of the chamber at stage `zoom`, given in lengths of that chamber as if it were the outermost, in a
    /// factory with so many `stages` of arms.
    pub fn at_stage(zoom: f64, shot: &Shot, stages: i32) -> Self {
        let limit = LIMIT.as_dvec3();
        let grow = power(works_zoom(stages).floor() - zoom);
        let last = (shot.center.as_dvec3() - limit) * grow + limit;
        let ratio = RATIO as f64;
        Self {
            center: (last - works_center(HERO).as_dvec3()) * ratio,
            half: shot.half.as_dvec3() * grow * ratio,
            zoom,
            yaw: shot.yaw,
            pitch: shot.pitch,
        }
    }

    /// The `shot` in lengths of the works' first chamber.
    pub fn in_works(shot: &Shot, stages: i32) -> Self {
        // As magnified as if it showed a chamber as wide as the picture.
        let zoom = f64::from(stages) - (f64::from(shot.half.x) / 0.5).ln() / (RATIO as f64).ln();
        let (center, half) = (shot.center.as_dvec3(), shot.half.as_dvec3());
        Self { center, half, zoom, yaw: shot.yaw, pitch: shot.pitch }
    }

    /// The `shot` in nanometres from the middle of the first bay of the mill that we look into.
    pub fn in_mill(shot: &Shot, stages: i32) -> Self {
        let small = Shot { center: Vec3::ZERO, half: (shot.half.as_dvec3() / WORKS).as_vec3(), ..*shot };
        Self { center: bay() + shot.center.as_dvec3() / WORKS, ..Self::in_works(&small, stages) }
    }

    /// The same with another place in the mill in the middle, in nanometres.
    pub fn centered_in_mill(self, at: Vec3) -> Self {
        Self { center: bay() + at.as_dvec3() / WORKS, ..self }
    }

    /// What is in the middle of it, in lengths of the first chamber of the works.
    pub fn center(&self) -> DVec3 {
        self.center
    }

    /// How far into the stockroom the middle of it is, in bays, if it is there: 0 at the hatch, [`STOCK_BAYS`] at the far
    /// end.
    pub fn bays_deep(&self) -> Option<f64> {
        // The works' first chamber is the bay after the last.
        let deep = STOCK_BAYS as f64 - self.center.x;
        (-0.5..STOCK_BAYS as f64 - 0.5).contains(&deep).then_some(deep)
    }

    /// Whether the middle of it is in the last chamber with arms, or in one that is larger.
    pub fn is_among_arms(&self) -> bool {
        self.center.x > STOCK_BAYS as f64 + 0.5
    }

    /// Whether the middle of it is further back than `far`, in lengths of the works' first chamber.
    pub fn is_behind(&self, far: f32) -> bool {
        self.center.x < f64::from(far)
    }

    /// The same with `center` in the middle, in lengths of the works' first chamber.
    pub fn centered(self, center: DVec3) -> Self {
        Self { center, ..self }
    }

    /// A joint between two blocks in the last chamber with arms, from where it opens and closes, so `wide`.
    pub fn at_joint(seam: &Seam, wide: f32, stages: i32) -> Self {
        let center = seam.hinge + Vec3::X * 0.62 * wide;
        let shot = Shot::new(center, Vec3::new(1.0, 0.56, 0.3) * wide, [14.0, 18.0], [5.0, 7.0]);
        Self::at_stage(f64::from(stages - 1), &shot, stages).as_magnified_as_it_looks(stages)
    }

    /// The same, with time slowed as much as if it showed a chamber as wide as the picture.
    pub fn as_magnified_as_it_looks(self, stages: i32) -> Self {
        Self { zoom: f64::from(stages) - (self.half.x / 0.5).ln() / (RATIO as f64).ln(), ..self }
    }

    /// Where the eye is, if a [`Shot`] of this puts it `offset` away from its centre.
    pub fn eye(&self, offset: Vec3, stages: i32) -> Eyepoint {
        let scale = power(self.zoom - f64::from(stages));
        Eyepoint { at: self.center + offset.as_dvec3() / scale, scale }
    }

    /// Part `t` of the way from here to `other`: straight there if that is close by, and else in an arc.
    pub fn onwards(&self, other: &Self, t: f64) -> Self {
        /// How many pictures away is far.
        const FAR: f64 = 4.0;
        let away = (other.center - self.center).length();
        if away > FAR * 2.0 * self.half.x.max(other.half.x) { self.fly(other, t) } else { self.travel(other, t) }
    }

    /// The same for a place that is far away, compared to what the picture shows: back until one sees both, and in again.
    /// This is the way that seems shortest to the viewer, by van Wijk and Nuij, *Smooth and efficient zooming and panning*
    /// (2003). What passes by quickly is far away and small.
    fn fly(&self, other: &Self, t: f64) -> Self {
        /// How much rather to step back than to run past, squared.
        const RHO: f64 = 1.3;
        let (from, to) = (2.0 * self.half.x, 2.0 * other.half.x);
        let away = (other.center - self.center).length();
        let bend = |wide: f64, sign: f64| {
            let b = (to * to - from * from + sign * (RHO * away).powi(2)) / (2.0 * wide * RHO * away);
            -b.asinh()
        };
        let (begin, end) = (bend(from, 1.0), bend(to, -1.0));
        let along = begin + (end - begin) * t;
        let gone = from / RHO * (begin.cosh() * along.tanh() - begin.sinh());
        let wide = from * begin.cosh() / along.cosh();
        // How much wider the picture is than on the direct way. Time runs faster by as much.
        let straight = self.travel(other, t);
        let wider = wide / (2.0 * straight.half.x);
        Self {
            center: self.center + (other.center - self.center) * (gone / away),
            half: straight.half * wider,
            zoom: straight.zoom - wider.ln() / (RATIO as f64).ln(),
            ..straight
        }
    }

    /// Part `t` of the way from here to `other`. While the picture shrinks or grows, it closes in on its goal in
    /// proportion, so that what will be in the middle never leaves the picture on the way.
    pub fn travel(&self, other: &Self, t: f64) -> Self {
        let half = (self.half.map(f64::ln).lerp(other.half.map(f64::ln), t)).map(f64::exp);
        let ratio = other.half.x / self.half.x;
        // (ratio^t - 1) / (ratio - 1), also where both are close to nothing.
        let growth = ratio.ln();
        let done = if growth.abs() < 1e-9 { t } else { (growth * t).exp_m1() / growth.exp_m1() };
        let mix = |a: [f32; 2], b: [f32; 2]| [0, 1].map(|n| a[n] + (b[n] - a[n]) * t as f32);
        Self {
            center: self.center + (other.center - self.center) * done,
            half,
            zoom: self.zoom + (other.zoom - self.zoom) * t,
            yaw: mix(self.yaw, other.yaw),
            pitch: mix(self.pitch, other.pitch),
        }
    }

    /// Part `t` of the way from here to `other`, which may be a hundred thousand pictures away. If it is far, the camera gets
    /// faster and faster at first, and then slower and slower, each time by the same factor in the same time. So one sees
    /// things pass, before they blur. At any steady pace, they would all be gone within a single frame.
    fn run(&self, other: &Self, t: f64) -> Self {
        /// How many pictures away is far.
        const FAR: f64 = 100.0;
        let straight = self.travel(other, t);
        let way = other.center - self.center;
        let pictures = way.length() / (self.half.x + other.half.x);
        if pictures < FAR {
            return straight;
        }
        let bend = 0.5 * pictures.ln();
        let done = 0.5 * (1.0 + (bend * (2.0 * t - 1.0)).tanh() / bend.tanh());
        Self { center: self.center + way * done, ..straight }
    }

    /// The same as a shot in lengths of a chamber at stage [`Self::zoom`], which is how [`Moment`] wants it.
    pub fn shot(&self, stages: i32) -> Shot {
        let limit = LIMIT.as_dvec3();
        let ratio = RATIO as f64;
        let (at, grow) = if self.zoom >= works_zoom(stages) {
            (self.center, power(self.zoom - f64::from(stages)))
        } else {
            (
                self.center / ratio + works_center(HERO).as_dvec3(),
                power(self.zoom - f64::from(stages) + 1.0) / ratio,
            )
        };
        let away = if self.zoom >= works_zoom(stages) { grow } else { grow * ratio };
        Shot {
            center: (limit + (at - limit) * away).as_vec3(),
            half: (self.half * grow).as_vec3(),
            yaw: self.yaw,
            pitch: self.pitch,
        }
    }

    /// What is in the factory at that moment, seen from `eye`.
    pub fn moment(&self, cycles: f64, orders: i64, stages: i32, eye: Vec3) -> Moment {
        let (site, collected) = (Site::default(), i64::MIN);
        Moment {
            cycles,
            orders,
            collected,
            has_platform: true,
            time: cycles,
            stages,
            zoom: self.zoom,
            site,
            eye,
            about: None,
            heat: 0.0,
            blur: 0.0,
            worn: None,
            way: Route::default(),
        }
    }
}

/// Where the eye is, precisely enough for looking at molecules a millimetre away from the factory.
#[derive(Clone, Copy, Debug)]
pub struct Eyepoint {
    /// In lengths of the works' first chamber.
    at: DVec3,
    /// How long that is in the picture's units.
    scale: f64,
}

impl Eyepoint {
    /// Where `point` is, seen from here.
    pub fn sees(&self, point: DVec3) -> Vec3 {
        ((point - self.at) * self.scale).as_vec3()
    }
    /// How long something is in the picture's units.
    pub fn size(&self, length: f64) -> f32 {
        (length * self.scale) as f32
    }
}

/// The plane of the windows that we look in through, in lengths of the first chamber of the works.
pub fn window() -> f64 {
    0.5 * f64::from(DEPTH)
}

/// How to get to a look.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// Straight if it is close by, or else in an arc: [`Look::onwards`].
    Shortest,
    /// Without stepping back, however far it is: [`Look::run`].
    Alongside,
}

/// Looks at points in time, with even moves between them.
#[derive(Clone, Debug, Default)]
pub struct Journey(Vec<(f32, Look, Way)>);

impl Journey {
    /// Adds a look that is reached at time `t`.
    pub fn at(self, t: f32, look: Look) -> Self {
        self.with(t, look, Way::Shortest)
    }

    /// The same, but the camera stays as close as it is, and runs along what is between here and there.
    pub fn along(self, t: f32, look: Look) -> Self {
        self.with(t, look, Way::Alongside)
    }

    fn with(mut self, t: f32, look: Look, way: Way) -> Self {
        assert!(self.0.last().is_none_or(|(last, ..)| *last <= t), "looks must be in order: {t}");
        self.0.push((t, look, way));
        self
    }

    /// The view at time `t`.
    pub fn view(&self, t: f32) -> Look {
        let next = self.0.partition_point(|(at, ..)| *at <= t);
        match (next.checked_sub(1).map(|n| &self.0[n]), self.0.get(next)) {
            (Some((from, a, _)), Some((to, b, way))) => {
                let gone = f64::from(glide(linstep(*from, *to, t)));
                if *way == Way::Shortest { a.onwards(b, gone) } else { a.run(b, gone) }
            }
            (Some((_, look, _)), None) | (None, Some((_, look, _))) => *look,
            (None, None) => unreachable!("a journey has at least one look"),
        }
    }
}

/// Constant speed with soft ends: long zooms should feel like travel, not like a lurch.
pub fn glide(t: f32) -> f32 {
    const SOFT: f32 = 0.22;
    let area = 1.0 - SOFT;
    let distance = |t: f32| match t {
        t if t < SOFT => 0.5 * t * t / SOFT,
        t if t > 1.0 - SOFT => area - 0.5 * (1.0 - t) * (1.0 - t) / SOFT,
        t => t - 0.5 * SOFT,
    };
    distance(t) / area
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        factory::Eye,
        shot::{Orbit, Viewport},
    };

    const STAGES: i32 = 14;
    const SHOT: Shot = Shot::new(Vec3::new(-0.4, 0.1, 0.1), Vec3::new(0.5, 0.25, 0.24), [26.0; 2], [9.0; 2]);

    #[test]
    fn a_shot_survives_the_change_of_units() {
        for zoom in [0.0, 3.3, 12.0, 13.0] {
            let same = Look::at_stage(zoom, &SHOT, STAGES).shot(STAGES);
            assert!(same.center.distance(SHOT.center) < 1e-4, "{zoom}: {same:?}");
            assert!(same.half.distance(SHOT.half) < 1e-4, "{zoom}: {same:?}");
        }
    }

    /// Where the works' first chamber appears must not depend on which of the two descriptions is used.
    #[test]
    fn nothing_moves_where_the_units_change() {
        let look = Look::at_stage(13.0, &SHOT, STAGES);
        let view = Viewport::new((1280, 720), 1.0, [0.0, 0.0], 1.0);
        let seen = |zoom: f64| {
            let look = Look { zoom, ..look };
            let (eye, _, _): (Vec3, _, Eye) = look.shot(STAGES).frame(&view, &Orbit::default());
            let (at, scale) = look.moment(0.0, 1, STAGES, eye).place_of(STAGES);
            at / scale
        };
        let (before, after) = (seen(13.0), seen(13.0 + 2e-6));
        assert!(before.distance(after) < 1e-3, "{before} {after}");
    }

    #[test]
    fn the_goal_stays_in_the_picture_all_the_way() {
        let far = Look::at_stage(0.0, &SHOT, STAGES);
        let near = Look::in_mill(&Shot { center: Vec3::ZERO, half: Vec3::splat(2.0), ..SHOT }, STAGES);
        let goal = near.center;
        let start = ((goal - far.center) / far.half.x).length();
        for step in 0..=100 {
            let look = far.travel(&near, f64::from(step) / 100.0);
            let off = ((goal - look.center) / look.half.x).length();
            assert!(off <= start + 1e-6, "{off} at step {step}");
        }
    }

    /// Past forty thousand blocks: at sixty pictures a second, those near both ends are seen to pass.
    #[test]
    fn a_long_run_gets_faster_step_by_step() {
        let from = Look::in_works(&SHOT, STAGES);
        let to = Look { center: from.center - DVec3::X * 38_000.0, ..from };
        let gone = |frame: u32| from.center.distance(from.run(&to, f64::from(glide(frame as f32 / 258.0))).center);
        assert!(gone(0) < 1e-6 && (gone(258) - 38_000.0).abs() < 1e-6);
        let seen = (0..258).filter(|frame| (0.1..5.0).contains(&gone(*frame))).count();
        assert!(seen > 12, "only {seen} pictures show the beginning");
        for frame in 0..258 {
            let steps = [gone(frame + 1) - gone(frame), gone(258 - frame) - gone(257 - frame)];
            assert!(
                steps[0] >= 0.0 && (steps[0] - steps[1]).abs() < 1e-3 * steps[0].max(1.0),
                "{steps:?} at {frame}"
            );
        }
    }

    #[test]
    fn a_flight_steps_back_and_never_races_past_what_is_close() {
        let from = Look::in_mill(&Shot { half: Vec3::new(56.0, 20.0, 14.0), ..SHOT }, STAGES);
        let to = Look { center: from.center - DVec3::X * 5300.0 / WORKS, half: 0.5 * from.half, ..from };
        let places: Vec<Look> = (0..=1000).map(|n| from.onwards(&to, f64::from(n) / 1000.0)).collect();
        let (first, last) = (places[0], places[1000]);
        assert!(first.center.distance(from.center) < 1e-6 && last.center.distance(to.center) < 1e-6);
        assert!((first.half.x / from.half.x - 1.0).abs() < 1e-6 && (last.half.x / to.half.x - 1.0).abs() < 1e-6);
        let widest = places.iter().map(|look| 2.0 * look.half.x * WORKS).fold(0.0, f64::max);
        assert!((2000.0..5000.0).contains(&widest), "{widest} nm");
        for pair in places.windows(2) {
            // In a flight of five seconds, a thousandth takes a seventh of a frame of film.
            let gone = pair[0].center.distance(pair[1].center) * WORKS * 6.7;
            let bay = f64::from(BAY) / (2.0 * pair[0].half.x * WORKS) * 1280.0;
            assert!(gone < 0.4 * f64::from(BAY) || bay < 60.0, "{gone} nm a frame, where a bay has {bay} pixels");
        }
    }

    #[test]
    fn a_zoom_starts_without_a_jerk() {
        let from = Look::in_mill(&SHOT, STAGES);
        let to = Look { center: from.center + DVec3::X, half: 0.1 * from.half, ..from };
        let gone = |t: f64| from.travel(&to, t).center.x - from.center.x;
        // Twice as long takes it twice as far, however short a time that is.
        for t in (3..18).map(|n| 0.5f64.powi(n + 4)) {
            let ratio = gone(2.0 * t) / gone(t);
            assert!((ratio - 2.0).abs() < 0.05, "from {t} to twice that, it goes {ratio} times as far");
        }
    }
}
