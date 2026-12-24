//! What becomes of the car: it is taken apart down to its smallest blocks, a joint opens before our eyes, and a damaged
//! block ends up as the molecules it was made from.
//!
//! The recycler is the same factory in mirror image, sharing the dock, and it runs backwards. Places in it are given as
//! if it were not mirrored; only the finished shot is reflected.

use apm_core::Factory as Model;
use apm_geom::Paint;
use glam::Vec3;

use super::clock::{Beats, Clock, Hurry, told, untold};
use crate::{
    ease::{linstep, ramp},
    factory::{
        Factory, Moment, RATIO, Site,
        joint::Seam,
        oven::{self, Batch},
    },
    journey::{Journey, Look},
    library::ProductKit,
    recording::Dissolving,
    shot::Shot,
    timeline::Cues,
};

/// Where it stands.
pub const SITE: Site = Site { origin: Vec3::new(1.65, 0.0, 0.0), mirrored: true };
/// How much faster than real time the car is taken apart.
pub const SPEED: f64 = 1.5;
/// Cycle count at which it has yet to open its door, and how long it takes to open, s.
const DOOR_SHUT: f64 = 1.06;
const OPENING: f32 = 1.2;
/// How long the chambers on our way have to be busy, in cycles of the outermost one. We are there for much less.
const SPELL: f64 = 1e-3;

/// The kind of block that we follow.
pub const BLOCK: Paint = Paint::Ivory;

/// The car on its way in.
pub const ARRIVING: Shot =
    Shot::new(Vec3::new(1.40, -0.02, 0.0), Vec3::new(0.80, 0.26, 0.30), [-20.0, -48.0], [11.0, 15.0]);
/// The recycler at work.
pub const UNDONE: Shot =
    Shot::new(Vec3::new(1.72, -0.03, 0.0), Vec3::new(0.58, 0.22, 0.26), [-34.0, -56.0], [14.0, 17.0]);
/// Both machines, from the front.
pub const BOTH: Shot =
    Shot::new(Vec3::new(0.825, 0.0, 0.0), Vec3::new(1.35, 0.30, 0.30), [18.0, 42.0], [16.0, 24.0]);

/// When the camera sets out into it.
pub fn enters(cues: &Cues) -> f32 {
    cues.start("reverse") + 7.5
}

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
    hurry: Option<Hurry>,
    /// When the recorded crumb dissolves.
    dissolving: [f32; 2],
    /// When we are in the oven, and at the wheels that sort its gas.
    oven: [f32; 2],
    wheels: [f32; 2],
    /// How many cycles of the outermost chamber have been undone.
    undone: Clock,
}

impl Recycler {
    /// Plans camera and clock around the narration. `car` is what is taken apart.
    pub fn new(cues: &Cues, duration: f32, model: &Model, factory: &Factory, car: &ProductKit) -> Self {
        let stages = model.stages as i32;
        let last = model.stages - 1;
        let inside = [enters(cues), cues.start("honest") + 5.0];
        // Where we look, there has to be a block of a seat: what wears out first.
        let car_only = (1, true);
        let wanted = 0.5 * SPELL
            + factory
                .next_busy(car, car_only, -0.5, last..=last, SPELL, Some(BLOCK))
                .expect("every car has seats");
        let seam = factory.seam(factory.hero_half(car, car_only, wanted, last).expect("the block is a full one"));
        let mut recycler = Self {
            period: model.stage(0).period,
            from: cues.start("reverse") + 1.0,
            journey: journey(cues, stages, &seam, inside),
            inside,
            hurry: None,
            dissolving: [cues.start("etch") + 1.0, cues.end("etch") + 1.0],
            oven: [cues.start("oven") + 2.0, cues.start("pure") + 2.5],
            wheels: [cues.start("pure") + 2.5, cues.end("pure") + 0.5],
            undone: Clock::default(),
        };

        // The part above the seam comes off while the narrator speaks of it.
        let arrival = cues.start("joints") + 2.0;
        let cycle = factory.hero_cycles(wanted, last).floor();
        let when = |lift: f32| cycle + f64::from(factory.parted(&seam, lift));
        let within = |share: f32| cues.start("joints") + share * (cues.end("joints") - cues.start("joints"));
        let beats = Beats {
            keys: vec![
                (arrival, when(0.0) + 0.02),
                (within(0.35).max(arrival + 0.5), when(0.0) + 0.001),
                (within(0.55), when(0.0008)),
                (within(0.95), when(0.0032)),
                (cues.end("joints") + 1.0, when(0.0036)),
            ],
        };
        let reading = |cycles: f64| 1.0 - factory.outermost_cycles(cycles, last);
        let due = reading(beats.keys[0].1);
        let hurry = Hurry::just_in_time([recycler.from + 0.5, arrival], [0.05, 20.0], |hurry| {
            Self { hurry: Some(hurry), ..recycler.clone() }.run(duration, untold).at(arrival) < due
        });
        recycler.hurry = Some(hurry);
        recycler.undone = recycler.run(duration, told(&beats, reading));
        recycler
    }

    /// The clock. It starts softly, and slows down as the view is magnified.
    fn run(&self, duration: f32, told: impl Fn(f32) -> Option<f64>) -> Clock {
        let rate = |t: f32| {
            let start = f64::from(ramp(self.from, self.from + 1.0, t));
            start * self.slowdown(t) * self.hurry.map_or(1.0, |hurry| hurry.at(t)) / self.period
        };
        Clock::run(0.0, duration, rate, told)
    }

    /// Real seconds that pass for each second of watching.
    pub fn slowdown(&self, t: f32) -> f64 {
        SPEED * (RATIO as f64).powf(-self.look(t).map_or(0.0, |look| look.zoom))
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

    /// What is in the oven at `t`.
    pub fn batch(&self, t: f32) -> Batch {
        Batch { paint: BLOCK, dissolved: linstep(self.dissolving[0], self.dissolving[1], t) }
    }

    /// Where the camera is, in words, and how many real seconds pass for each second of watching.
    pub fn whereabouts(&self, t: f32, stages: u32, crumb: &Dissolving) -> (String, f64) {
        let clock = self.undone.rate(t) * self.period;
        let within = |[from, to]: [f32; 2]| (from..to).contains(&t);
        let Some(look) = self.look(t) else { return ("Recycler".into(), SPEED) };
        if within(self.dissolving) {
            let time = crumb.time(self.batch(t).dissolved);
            let long = f64::from(self.dissolving[1] - self.dissolving[0]);
            let place = match time.round() {
                1.0 => "Oven, after a trillionth of a second".into(),
                time => format!("Oven, after {time:.0} trillionths of a second"),
            };
            return (place, f64::from(crumb.shown()) * 1e-12 / long);
        }
        if within(self.oven) {
            return ("Oven".into(), clock);
        }
        if within(self.wheels) {
            return ("Sorting wheels".into(), clock);
        }
        let stage = (look.zoom.round() as u32 + 1).min(stages);
        (format!("Recycler, stage {stage} of {stages}"), clock)
    }

    /// Whether we see single atoms, and should be told which is which.
    pub fn shows_atoms(&self, t: f32) -> bool {
        (self.dissolving[0]..self.wheels[1]).contains(&t) && self.look(t).is_some_and(|look| look.zoom > 15.0)
    }

    /// What there is in it. Everything else is as in `moment`.
    pub fn moment(&self, t: f32, moment: Moment) -> Moment {
        // The door opens first. Then the car starts where the factory left it, just outside, and is unmade in reverse
        // order. From then on the car is the recycler's, however little of it has been undone.
        let opened = f64::from(ramp(self.from - OPENING, self.from, t));
        let cycles = if t > self.from {
            (1.0 - self.undone(t)).min(1f64.next_down())
        } else {
            DOOR_SHUT + (1.0 - DOOR_SHUT) * opened
        };
        Moment { cycles, orders: 1, site: SITE, about: None, heat: 0.0, ..moment }
    }
}

/// Into the recycler, down to a joint between two blocks, along the row to the oven, and out again.
fn journey(cues: &Cues, stages: i32, seam: &Seam, inside: [f32; 2]) -> Journey {
    let v = Vec3::new;
    let last = f64::from(stages - 1);
    let arms = |shot: &Shot| Look::at_stage(last, shot, stages);
    let bench = Shot::new(v(0.02, -0.04, 0.0), v(0.44, 0.20, 0.26), [28.0, 50.0], [13.0, 17.0]);
    let joint = |wide: f32| {
        let center = seam.hinge + v(0.62 * wide, 0.0, 0.0);
        arms(&Shot::new(center, v(1.0, 0.56, 0.3) * wide, [14.0, 18.0], [5.0, 7.0]))
            .as_magnified_as_it_looks(stages)
    };
    let row = Shot::new(v(-1.45, 0.0, 0.14), v(0.46, 0.22, 0.22), [24.0, 40.0], [9.0, 11.0]);
    let at = |x: f64, half: Vec3, yaw: [f32; 2], pitch: [f32; 2]| {
        Look::in_works(&Shot::new(Vec3::ZERO, half, yaw, pitch), stages).centered(oven::PORT + glam::DVec3::X * x)
    };
    let whole = at(320.0, v(760.0, 330.0, 160.0), [14.0, 22.0], [7.0, 9.0]);
    Journey::default()
        .at(inside[0], Look::at_stage(0.0, &reflected(UNDONE), stages))
        .at(cues.end("reverse") + 0.5, arms(&bench))
        .at(cues.start("joints") + 3.5, joint(0.0045))
        .at(cues.end("joints") + 0.3, joint(0.0058))
        .at(cues.start("loop") + 3.0, arms(&row))
        .at(cues.end("loop") - 0.3, at(oven::THICK + 7.4, v(2.4, 1.1, 0.9), [24.0, 34.0], [9.0, 11.0]))
        .at(cues.start("oven") + 3.5, whole)
        .at(cues.end("oven") - 2.5, whole)
        .at(cues.end("oven") + 0.3, at(-4.5, v(6.5, 3.2, 1.6), [18.0, 28.0], [7.0, 9.0]))
        .at(cues.start("etch") + 2.5, Look::in_works(&oven::CRUMB, stages).centered(oven::crumb()))
        .at(cues.end("etch"), Look::in_works(&oven::CRUMB, stages).centered(oven::crumb()))
        .at(cues.start("pure") + 1.8, whole)
        .at(cues.start("pure") + 4.6, Look::in_works(&oven::WHEELS, stages).centered(oven::wheels()))
        .at(cues.end("pure"), Look::in_works(&oven::WHEELS, stages).centered(oven::wheels()))
        .at(inside[1], Look::at_stage(0.0, &reflected(BOTH), stages))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reflection_undoes_itself() {
        for shot in [ARRIVING, UNDONE, BOTH] {
            let back = reflected(reflected(shot));
            assert!(back.center.distance(shot.center) < 1e-6 && back.yaw == shot.yaw, "{back:?}");
        }
    }
}
