//! The service bay, then the oven for crushed rejects.
use apm_core::{
    Factory as Model,
    recycle::{OVEN, burns},
};
use glam::Vec3;

use super::clock::{Clock, untold};
use crate::{
    ease::{linstep, ramp},
    factory::{
        DOCKED, Moment, RATIO, Site,
        oven::{self, Batch},
    },
    journey::{Journey, Look},
    shot::Shot,
    timeline::Cues,
    wearing,
};

/// Where it stands.
pub const SITE: Site = Site { origin: Vec3::new(2.0 * DOCKED, 0.0, 0.0), mirrored: true };
/// How much faster than real time the car is taken apart.
pub const SPEED: f64 = 1.5;
/// The same in the end, when we see car after car.
const LAST_SPEED: f64 = 5.0;
/// The car on its way in.
pub const ARRIVING: Shot =
    Shot::new(Vec3::new(1.54, -0.02, 0.0), Vec3::new(1.13, 0.31, 0.34), [-20.0, -48.0], [11.0, 15.0]);
/// Both machines, from the front.
pub const BOTH: Shot =
    Shot::new(Vec3::new(1.08, -0.05, 0.0), Vec3::new(1.70, 0.34, 0.38), [12.0, 53.0], [15.0, 22.0]);

/// A shot of the recycler, given one as if it were not mirrored, or the other way round.
fn reflected(shot: Shot) -> Shot {
    let flip = Vec3::new(-1.0, 1.0, 1.0);
    Shot { center: SITE.origin + flip * shot.center, yaw: shot.yaw.map(|yaw| -yaw), ..shot }
}

/// Drives the recycler.
#[derive(Clone)]
pub struct Recycler {
    period: f64,
    /// When it pulls the car in.
    pub from: f32,
    /// Where the camera is while it is inside, and when that is.
    journey: Journey,
    inside: [f32; 2],

    /// When we see the corner of a block wear away, and when all of it does.
    wearing: [f32; 2],
    shrinking: [f32; 2],
    /// Half the size of the blocks.
    half: Vec3,
    /// When we are in the oven, and at the wheels that sort its gas.
    oven: [f32; 2],
    wheels: [f32; 2],
    /// How many cycles of the outermost chamber have been undone.
    undone: Clock,
}

impl Recycler {
    /// Plans camera and clock around the narration.
    pub fn new(cues: &Cues, duration: f32, model: &Model) -> Self {
        let stages = model.stages as i32;
        let inside = [cues.end("worn"), cues.start("honest")];
        let mut recycler = Self {
            period: model.stage(0).period,
            from: cues.start("reverse") + 1.0,
            journey: journey(cues, stages, inside),
            inside,

            wearing: at_the_corner(cues),
            shrinking: [at_the_corner(cues)[1], cues.end("etch") + 1.2],
            half: Vec3::splat(420. * apm_geom::crystal::DIAMOND / crate::journey::WORKS as f32),
            oven: [cues.start("oven") + 2.0, cues.start("pure") + 2.5],
            wheels: [cues.start("pure") + 2.5, cues.end("pure") + 0.5],
            undone: Clock::default(),
        };

        recycler.undone = recycler.run(duration, untold);
        recycler
    }

    /// The clock. It starts softly, and slows down as the view is magnified.
    fn run(&self, duration: f32, told: impl Fn(f32) -> Option<f64>) -> Clock {
        let rate = |t: f32| {
            let start = f64::from(ramp(self.from, self.from + 1.0, t));
            start * self.slowdown(t) / self.period
        };
        Clock::run(0.0, duration, rate, told)
    }

    /// Real seconds that pass for each second of watching.
    pub fn slowdown(&self, t: f32) -> f64 {
        let speed = SPEED + (LAST_SPEED - SPEED) * f64::from(ramp(self.inside[1] - 2.0, self.inside[1] + 1.0, t));
        speed * (RATIO as f64).powf(-self.look(t).map_or(0.0, |look| look.zoom))
    }

    /// Where the camera is while it is inside, as if the recycler were not mirrored.
    pub fn look(&self, t: f32) -> Option<Look> {
        (self.inside[0]..self.inside[1]).contains(&t).then(|| self.journey.view(t))
    }

    /// The shot at that moment.
    pub fn shot(&self, look: &Look, stages: i32) -> Shot {
        reflected(look.shot(stages))
    }

    /// How many cycles have been undone.
    pub fn undone(&self, t: f32) -> f64 {
        self.undone.at(t)
    }

    /// The two assembly lines share a time base in the final time lapse.
    pub fn turns(&self, t: f32) -> Option<f64> {
        (t >= self.inside[1]).then(|| 0.68 + f64::from(t - self.inside[1]) * LAST_SPEED / self.period)
    }

    /// What is in the oven at `t`.
    pub fn batch(&self, t: f32) -> Batch {
        let worn = linstep(self.wearing[0], self.wearing[1], t);
        // Mean thickness of the specimen on the hot tray.
        let life = oven::lifetime(self.half);
        let corner = f64::from(worn_off()) * 1e-9 / burns(OVEN);
        let [start, end] = self.shrinking;
        let elapsed =
            f64::from(worn) * corner + (life - corner) * f64::from(((t - start) / (end - start)).max(0.0));
        let left = if t < start { 1.0 } else { (1.0 - elapsed / life).max(0.0) as f32 };
        // Only on the way in: later, we see all of it from afar.
        let rushing = self.look(t).filter(|_| t < self.wearing[0]);
        let blur = rushing.map_or(0.0, |look| oven::blur(look.center().x - oven::PORT.x));
        Batch {
            phase: (0.72 + (t - self.oven[0]) * 0.18).rem_euclid(1.),
            half: self.half,
            worn,
            left,
            elapsed,
            blur,
        }
    }

    /// Where the camera is, in words, and how many real seconds pass for each second of watching.
    pub(super) fn whereabouts(&self, t: f32, bay: &super::bay::Bay) -> (String, f64) {
        let clock = self.undone.rate(t) * self.period;
        let within = |[from, to]: [f32; 2]| (from..to).contains(&t);
        if self.look(t).is_none() {
            return if t < self.inside[0] {
                (bay.label(t).into(), SPEED)
            } else {
                ("Factory and recycler".into(), clock)
            };
        };
        // What we see of the corner takes seconds, and all of the block the better part of an hour.
        for ([from, to], deep) in [
            (self.wearing, worn_off()),
            (self.shrinking, self.half.min_element() * crate::journey::WORKS as f32 - worn_off()),
        ] {
            if within([from, to]) {
                return ("Oven".into(), f64::from(deep) * 1e-9 / burns(OVEN) / f64::from(to - from));
            }
        }
        if within(self.oven) {
            return ("Oven".into(), clock);
        }
        if within(self.wheels) {
            let name = if t < self.wheels[0] + 5.5 { "Sorting wheels" } else { "Molecular mill" };
            return (name.into(), clock);
        }

        ("Oven lock".into(), clock)
    }

    /// Whether we see single atoms, and should be told which is which.
    pub fn shows_atoms(&self, t: f32) -> bool {
        (self.wearing[0]..self.wheels[1]).contains(&t) && self.look(t).is_some_and(|look| look.zoom > 15.0)
    }

    /// What there is in it. Everything else is as in `moment`.
    pub fn moment(&self, t: f32, moment: Moment) -> Moment {
        Moment { cycles: self.undone(t), site: SITE, about: None, heat: 0., worn: None, ..moment }
    }
}

/// How deep its three faces are worn by then, nm, on average: the room that these atoms took up, shared among them.
fn worn_off() -> f32 {
    // Atoms in a cubic nanometre of diamond.
    let dense = 8.0 / apm_geom::crystal::DIAMOND.powi(3);
    let Vec3 { x, y, z } = wearing::SIZE;
    wearing::LEAVE as f32 / dense / (x * y + y * z + z * x)
}

/// When atoms leave the corner of the block that we follow: until it is too far away for anyone to see them.
fn at_the_corner(cues: &Cues) -> [f32; 2] {
    [cues.start("apart") + 1.6, cues.end("etch") - 5.0]
}

/// From the lock to the hot tray, then out past the gas plant.
fn journey(cues: &Cues, stages: i32, inside: [f32; 2]) -> Journey {
    let within = |line: &str, share: f32| cues.start(line) + share * (cues.end(line) - cues.start(line));
    let v = Vec3::new;
    let at = |x: f64, half: Vec3, yaw: [f32; 2], pitch: [f32; 2]| {
        Look::in_works(&Shot::new(Vec3::ZERO, half, yaw, pitch), stages).centered(oven::PORT + glam::DVec3::X * x)
    };
    let whole = at(0.43 * oven::THICK, v(0.84, 0.66, 0.21) * oven::THICK as f32, [14.0, 22.0], [7.0, 9.0]);
    let half = Vec3::splat(420. * apm_geom::crystal::DIAMOND / crate::journey::WORKS as f32);
    Journey::default()
        .at(inside[0], at(oven::THICK + 0.6, v(1.4, 0.56, 0.41), [28.0, 38.0], [10.0, 12.0]))
        .at(within("oven", 0.277), at(oven::THICK, v(1.12, 0.48, 0.40), [25., 32.], [10., 12.]))
        .at(within("oven", 0.368), whole)
        .at(within("oven", 0.60), whole)
        .along(within("oven", 0.695), at(0.9, v(0.60, 0.40, 0.45), [20.0, 28.0], [8.0, 10.0]))
        .along(cues.start("apart") - 0.8, Look::in_works(&oven::BLOCK, stages).centered(oven::middle(half)))
        .at(cues.start("apart") + 2.2, Look::in_works(&oven::ATOMS[0], stages).centered(oven::corner()))
        .at(cues.end("etch") - 7.4, Look::in_works(&oven::ATOMS[1], stages).centered(oven::corner()))
        .at(cues.end("etch") - 4.8, Look::in_works(&oven::BLOCK, stages).centered(oven::middle(half)))
        .at(cues.end("etch") + 0.6, Look::in_works(&oven::BLOCK, stages).centered(oven::middle(half)))
        .at(cues.start("pure") + 1.0, whole)
        .at(cues.start("pure") + 3.6, Look::in_works(&oven::WHEELS, stages).centered(oven::wheels()))
        .at(cues.start("pure") + 6.2, Look::in_works(&oven::WHEELS, stages).centered(oven::wheels()))
        .at(cues.start("pure") + 9.4, Look::in_works(&oven::WHEELS, stages).centered(oven::tools()))
        .at(cues.end("pure"), Look::in_works(&oven::WHEELS, stages).centered(oven::tools()))
        .at(inside[1], Look::in_works(&oven::WHEELS, stages).centered(oven::tools()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_at_the_corner_counts_the_atoms_that_leave() {
        assert_eq!(wearing::Wearing::simulated().leaving(1.0, 1.0).count(), wearing::LEAVE);
        assert_eq!(apm_md::wear::OVEN, OVEN, "the corner is as hot as the clock says");
        assert!((0.3..0.45).contains(&worn_off()), "{} nm", worn_off());
    }

    #[test]
    fn a_reflection_undoes_itself() {
        for shot in [ARRIVING, BOTH] {
            let back = reflected(reflected(shot));
            assert!(back.center.distance(shot.center) < 1e-6 && back.yaw == shot.yaw, "{back:?}");
        }
    }
}
