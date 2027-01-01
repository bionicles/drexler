//! What becomes of the car: it is taken apart down to its smallest blocks, a joint opens before our eyes, and a damaged
//! block ends up as the molecules it was made from.
//!
//! The recycler is the same factory in mirror image, sharing the dock, and it runs backwards. Places in it are given as
//! if it were not mirrored; only the finished shot is reflected.

use apm_core::{
    Factory as Model,
    recycle::{OVEN, burns},
};
use glam::Vec3;

use super::{
    FOLLOWED,
    clock::{Beats, Clock, Hurry, told, untold},
};
use crate::{
    ease::{linstep, ramp},
    factory::{
        self, DOCKED, Factory, HERO, Moment, RATIO, STOCK_BAYS, Site, check, feeder_center,
        joint::Seam,
        oven::{self, Batch},
        swinging,
    },
    journey::{Journey, Look},
    library::ProductKit,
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
/// Cycle count at which its sleeve is still folded up, and how long it takes to unfold it over the car, seal it and open
/// the door, s.
const DOOR_SHUT: f64 = 1.19;
const OPENING: f32 = 4.0;
/// How long the chambers on our way have to be busy, in cycles of the outermost one. We are there for much less.
const SPELL: f64 = 1e-3;

/// The car on its way in.
pub const ARRIVING: Shot =
    Shot::new(Vec3::new(1.47, -0.02, 0.0), Vec3::new(0.80, 0.26, 0.30), [-20.0, -48.0], [11.0, 15.0]);
/// The recycler at work.
pub const UNDONE: Shot =
    Shot::new(Vec3::new(1.80, -0.03, 0.0), Vec3::new(0.58, 0.22, 0.26), [-34.0, -56.0], [14.0, 17.0]);
/// Both machines, from the front.
pub const BOTH: Shot =
    Shot::new(Vec3::new(DOCKED, 0.0, 0.0), Vec3::new(1.35, 0.30, 0.30), [18.0, 64.0], [16.0, 22.0]);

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
    /// The block that fails the check before our eyes.
    worn: i64,
    /// What its clock shows while we fly out again.
    nearly_done: f64,
}

impl Recycler {
    /// Plans camera and clock around the narration. `car` is what is taken apart.
    pub fn new(cues: &Cues, duration: f32, model: &Model, factory: &Factory, car: &ProductKit) -> Self {
        let stages = model.stages as i32;
        let last = model.stages - 1;
        let inside = [enters(cues), cues.start("honest") + 5.0];
        // Where we look, there have to be blocks of the kind that we saw being made.
        let car_only = (1, true);
        let wanted = 0.5 * SPELL
            + factory
                .next_busy(car, car_only, -0.5, last..=last, SPELL, Some(FOLLOWED))
                .expect("every car has a computer");
        let seam = factory.seam(factory.hero_half(car, car_only, wanted, last).expect("the block is a full one"));
        let mut recycler = Self {
            period: model.stage(0).period,
            from: cues.start("reverse") + 1.0,
            journey: journey(cues, stages, &seam, inside),
            inside,
            hurry: None,
            wearing: at_the_corner(cues),
            shrinking: [at_the_corner(cues)[1], cues.end("etch") + 1.2],
            half: seam.half * RATIO as f32,
            oven: [cues.start("oven") + 2.0, cues.start("pure") + 2.5],
            wheels: [cues.start("pure") + 2.5, cues.end("pure") + 0.5],
            undone: Clock::default(),
            worn: 0,
            // By then, the shelves are almost full, but all chambers on our way still have something to do.
            nearly_done: factory
                .next_busy(car, car_only, 0.1, 3..=last, SPELL, None)
                .expect("every car has a computer"),
        };

        // The part above the seam comes off while the narrator speaks of it. Then blocks pass the gate one by one, and the
        // last that we see is one that fails.
        let arrival = cues.start("joints") + 1.2;
        let cycle = factory.hero_cycles(wanted, last).floor();
        let when = |lift: f32| factory.handed_on(cycle + f64::from(factory.parted(&seam, lift)));
        let within = |line: &str, share: f32| cues.start(line) + share * (cues.end(line) - cues.start(line));
        let first = when(0.0036).floor() as i64 + check::BEHIND - 1;
        let worn = first - 3;
        let beats = Beats {
            keys: vec![
                (arrival, when(0.0) + 0.06),
                // The key comes, pushes the rails, and the block is lifted.
                (within("joints", 0.094).max(arrival + 0.5), when(0.0) + 0.0062),
                (within("joints", 0.139), when(0.0) + 0.0023),
                (within("joints", 0.165), when(0.0) + 0.0001),
                (within("joints", 0.20), when(0.0008)),
                (within("joints", 0.34), when(0.0032)),
                (cues.end("joints") + 1.0, when(0.0036)),
                // The arm swings through between us and the block, so we step back first.
                (cues.start("check") + 1.5, when(0.0045)),
                // Not earlier, or everything would rush to get the next block there in time.
                (within("check", 0.39), check::passing(first, 0.0)),
                // Its needle jumps when we say so.
                (within("check", 0.67), check::passing(first, 0.39)),
                (within("check", 0.93), check::passing(first, 0.95)),
                (within("shelf", 0.073), check::passing(first - 1, 0.0)),
                (within("shelf", 0.23), check::passing(first - 1, 1.0)),
                (within("shelf", 0.74), check::passing(first - 2, 0.0)),
                (within("shelf", 0.942), check::passing(first - 2, 1.0)),
                (within("worn", 0.02), check::passing(worn, 0.0)),
                (within("worn", 0.30), check::passing(worn, 0.95)),
                (within("worn", 0.62), check::pushing(worn, 0.0)),
                (within("worn", 0.76), check::pushing(worn, 1.0)),
            ],
        };
        let reading = |blocks: f64| 1.0 - factory.handed_on_inverse(blocks, model.stages);
        let due = reading(beats.keys[0].1);
        let hurry = Hurry::just_in_time([recycler.from + 0.5, arrival], [0.05, 20.0], |hurry| {
            Self { hurry: Some(hurry), ..recycler.clone() }.run(duration, untold).at(arrival) < due
        });
        recycler.hurry = Some(hurry);
        recycler.worn = worn;
        recycler.undone = recycler.run(duration, told(std::slice::from_ref(&beats), reading));
        recycler
    }

    /// The clock. It starts softly, and slows down as the view is magnified.
    fn run(&self, duration: f32, told: impl Fn(f32) -> Option<f64>) -> Clock {
        let rate = |t: f32| {
            let start = f64::from(ramp(self.from, self.from + 1.0, t));
            start * self.slowdown(t) * self.hurry.map_or(1.0, |hurry| hurry.at(t)) * self.haste(t) / self.period
        };
        Clock::run(0.0, duration, rate, told)
    }

    /// How much faster time passes on the way to the oven. Few blocks get there, and there would be nothing to see.
    fn haste(&self, t: f32) -> f64 {
        /// Bays in front of the wall, between the end of the shelves and where it has sped up.
        const SPEEDING_UP: [f32; 2] = [7.0, 4.0];
        let in_front = |look: Look| (look.center().x - oven::PORT.x - oven::THICK) as f32;
        let there = self.look(t).map_or(0.0, |look| ramp(SPEEDING_UP[0], SPEEDING_UP[1], in_front(look)));
        let there = there * (1.0 - ramp(self.wearing[0] - 1.0, self.wearing[0], t));
        1.0 + (check::FAILS - 1) as f64 * f64::from(there)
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

    /// In the end, it also builds, and the factory also takes cars apart: how many turns the factory has made. The recycler is
    /// always one ahead. Until then, it only has the car that we have followed. We are deep inside when that changes.
    pub fn turns(&self, t: f32) -> Option<f64> {
        let since = self.undone(t) - self.undone(self.wheels[1]);
        (t > self.wheels[0] + 1.0).then(|| factory::taking_apart(self.nearly_done - since) - 1.0)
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
        Batch { paint: FOLLOWED, half: self.half, worn, left, elapsed, blur }
    }

    /// Where the camera is, in words, and how many real seconds pass for each second of watching.
    pub fn whereabouts(&self, t: f32, stages: u32) -> (String, f64) {
        let clock = self.undone.rate(t) * self.period;
        let within = |[from, to]: [f32; 2]| (from..to).contains(&t);
        let Some(look) = self.look(t) else {
            return if t < self.inside[0] {
                ("Recycler".into(), SPEED)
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
        let stage = (look.zoom.round() as u32 + 1).min(stages);
        (format!("Recycler, stage {stage} of {stages}"), clock)
    }

    /// Whether we see single atoms, and should be told which is which.
    pub fn shows_atoms(&self, t: f32) -> bool {
        (self.wearing[0]..self.wheels[1]).contains(&t) && self.look(t).is_some_and(|look| look.zoom > 15.0)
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
        let both = self.turns(t).map(|turns| swinging(turns + 1.0));
        // Until the car is in, it is the factory's.
        let has_platform = both.is_some() && !moment.has_platform;
        let cycles = both.unwrap_or(cycles);
        // We cross the shelves again on the way out of the oven. Carry
        // their motion blur through the rapid pullback to the large arms.
        let pullback = ramp(self.wheels[1], self.wheels[1] + 0.5, t) * ramp(0.0, 2.0, moment.zoom as f32);
        Moment {
            blur: moment.blur.max(pullback),
            cycles,
            orders: 1,
            has_platform,
            site: SITE,
            about: None,
            heat: 0.0,
            worn: Some(self.worn),
            ..moment
        }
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
    [cues.start("apart") + 1.6, cues.end("etch") - 2.2]
}

/// Into the recycler, down to a joint between two blocks, along the row to the oven, and out again.
fn journey(cues: &Cues, stages: i32, seam: &Seam, inside: [f32; 2]) -> Journey {
    let v = Vec3::new;
    let last = f64::from(stages - 1);
    let arms = |shot: &Shot| Look::at_stage(last, shot, stages);
    let bench = Shot::new(v(0.02, -0.04, 0.0), v(0.44, 0.20, 0.26), [28.0, 50.0], [13.0, 17.0]);
    let within = |line: &str, share: f32| cues.start(line) + share * (cues.end(line) - cues.start(line));
    let joint = |wide: f32| Look::at_joint(seam, wide, stages);
    // So many bays behind the hatch, and how wide.
    let shelf = |bays: f32, wide: f32| {
        let center = v(-0.5 - (bays + 0.5) / RATIO as f32, -0.01, 0.10);
        arms(&Shot::new(center, v(1.0, 0.66, 0.76) * wide, [16.0, 26.0], [15.0, 18.0]))
    };
    let gate = -check::place();
    // The front corner of the block that is in the gate, at its upper edge.
    let needles = |wide: f32| {
        let corner = check::corner(seam.half * RATIO as f32) + v(-0.03, -0.045, 0.0);
        let center = feeder_center(HERO) + corner / RATIO as f32;
        arms(&Shot::new(center, v(1.0, 0.56, 0.5) * wide, [25.0, 31.0], [10.0, 12.0]))
    };
    let at = |x: f64, half: Vec3, yaw: [f32; 2], pitch: [f32; 2]| {
        Look::in_works(&Shot::new(Vec3::ZERO, half, yaw, pitch), stages).centered(oven::PORT + glam::DVec3::X * x)
    };
    let whole = at(0.43 * oven::THICK, v(0.84, 0.66, 0.21) * oven::THICK as f32, [14.0, 22.0], [7.0, 9.0]);
    let half = seam.half * RATIO as f32;
    Journey::default()
        .at(inside[0], Look::at_stage(0.0, &reflected(UNDONE), stages))
        .at(cues.end("reverse") + 0.5, arms(&bench))
        .at(cues.start("joints") + 2.6, joint(0.0056))
        .at(cues.end("joints") + 0.3, joint(0.0068))
        .along(cues.start("check") + 0.9, joint(0.045))
        // Around the post in front of the hatch, and not through it.
        .along(within("check", 0.20), needles(0.12))
        .along(within("check", 0.36), needles(0.052))
        .at(cues.end("check") - 0.5, needles(0.057))
        .along(within("shelf", 0.23), shelf(gate + 0.55, 0.16))
        .along(cues.end("shelf"), shelf(gate + 0.50, 0.16))
        .along(within("worn", 0.12), shelf(gate + 0.22, 0.16))
        .along(within("worn", 0.55), shelf(gate + 0.26, 0.16))
        .along(within("worn", 0.80), shelf(gate + 0.45, 0.17))
        .along(cues.start("oven") + 1.0, shelf(STOCK_BAYS as f32 - 1.0, 0.18))
        .along(cues.start("oven") + 3.2, at(oven::THICK + 0.6, v(1.4, 0.56, 0.41), [28.0, 38.0], [10.0, 12.0]))
        .at(within("oven", 0.37), whole)
        .at(within("oven", 0.53), whole)
        .along(within("oven", 0.71), at(0.9, v(0.60, 0.40, 0.45), [20.0, 28.0], [8.0, 10.0]))
        .along(cues.start("apart") - 0.8, Look::in_works(&oven::BLOCK, stages).centered(oven::middle(half)))
        .at(cues.start("apart") + 2.2, Look::in_works(&oven::ATOMS[0], stages).centered(oven::corner()))
        .at(cues.end("etch") - 3.8, Look::in_works(&oven::ATOMS[1], stages).centered(oven::corner()))
        .at(cues.end("etch") - 1.4, Look::in_works(&oven::BLOCK, stages).centered(oven::middle(half)))
        .at(cues.end("etch") + 0.6, Look::in_works(&oven::BLOCK, stages).centered(oven::middle(half)))
        .at(cues.start("pure") + 1.8, whole)
        .at(cues.start("pure") + 4.6, Look::in_works(&oven::WHEELS, stages).centered(oven::wheels()))
        .at(cues.start("pure") + 6.2, Look::in_works(&oven::WHEELS, stages).centered(oven::wheels()))
        .at(cues.start("pure") + 9.4, Look::in_works(&oven::WHEELS, stages).centered(oven::tools()))
        .at(cues.end("pure"), Look::in_works(&oven::WHEELS, stages).centered(oven::tools()))
        .at(inside[1], Look::at_stage(0.0, &reflected(BOTH), stages))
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
        for shot in [ARRIVING, UNDONE, BOTH] {
            let back = reflected(reflected(shot));
            assert!(back.center.distance(shot.center) < 1e-6 && back.yaw == shot.yaw, "{back:?}");
        }
    }
}
