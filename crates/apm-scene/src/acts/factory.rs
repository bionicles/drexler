//! The whole tour, in one unbroken move: a car is built; we follow its parts back through ever smaller chambers, along a
//! row of blocks, through the works that make them, and down to the molecules they are made of; then all the way out
//! again; and at last the car is taken apart.

use std::iter::successors;

use apm_core::{
    Factory as Model,
    mill::{DAY, TOOLS_AROUND, unhurried},
};
use apm_geom::mill::{PITCH, STEPS};
use glam::Vec3;

use super::{
    Act, FOLLOWED,
    clock::{Beats, Clock, Hurry, told, untold},
    key::{self, Key},
    recycler::{self, Recycler},
    store,
};
use crate::{
    ease::{linstep, ramp},
    factory::{
        Factory, LIMIT, Moment, RATIO, STOCK_BAYS, Site, WORKS_STAGES, jacket,
        mills::sights::{self, Spot},
        press::Seam,
    },
    frame::Frame,
    journey::{Journey, Look, glide},
    layer::{self, Layer},
    library::{Kits, ProductKit},
    shot::{Orbit, Reel, Shot, Viewport},
    story::Status,
    timeline::Cues,
};

/// Cycle count at which the finished car sits on the dock with everything put away.
const AT_REST: f64 = 1.22;
/// The drums that we look at closely: they lay pairs into the open site and the gap of a row, as calculated.
fn laid() -> [Spot; 2] {
    let [first, _, gap] = layer::calculated();
    [first, gap].map(|step| Spot { section: 0, step })
}
/// The wheel that gives an atom at the tip of a block its second hydrogen.
fn tip() -> Spot {
    Spot { section: 0, step: layer::at_the_tip() }
}
/// One of the last wheels, which cover the newest row. Every third one stands between two posts, where nothing hides it.
const GIVING: usize = STEPS - 4;
/// Steps that a row takes. The last one begins with so many wheels that clear its groove.
const ROW_TAKES: usize = 32;
const CLEARS: usize = 12;
/// How long after the narrator begins to speak of tools the camera is close to one, s.
const CLOSE: f32 = 1.8;
/// The same for the sides of a block, after a long way.
const ARRIVED: f32 = 7.0;
/// The deepest chamber, and the mill behind it.
const DEEPEST: u32 = 16;

/// The factory next door is out of the picture when the recycler is magnified more than this.
const NEARBY: f64 = 2.0;

/// Plays the tour.
#[derive(Clone)]
pub struct FactoryTour {
    model: Model,
    factory: Factory,
    /// Where the camera is until it reaches the stockroom, in units of the magnified chamber.
    reel: Reel,
    /// When the camera moves between stages until then: (from, to, stage before, stage after).
    zooms: Vec<(f32, f32, f64, f64)>,
    /// Where it is from then until it is back at the car.
    journey: Journey,
    deep: [f32; 2],
    /// What the camera moves along with, and when: a place on a block, and a molecule.
    chases: [([f32; 2], Chased); CHASES],
    /// The outermost chamber's clock.
    clock: Clock,
    /// When cars are built faster than usual because nobody looks closely.
    hurries: Vec<Hurry>,
    electron: (f32, f32),
    /// When colours need to be explained.
    keys: Vec<Key>,
    /// When the heat of new bonds is shown.
    heat: [f32; 2],
    /// The last car of the tour.
    last: i64,
    recycler: Recycler,
    bay: super::bay::Bay,
    /// What the mills do.
    layer: Layer,
    /// The first of the blocks with a fault, in the mill that we look into.
    faulty: i64,
    /// The joint that is pressed before our eyes.
    seam: Option<Seam>,
    joining: [f32; 2],
    holds: super::holds::Corner,
}

/// Something in the mill that the camera moves along with.
#[derive(Clone, Copy, Debug)]
enum Chased {
    /// The place on a block that a tool meets at the first of two drums when the belt has moved so many pitches, and the next place on the same
    /// block on its way to the second drum.
    Site([Spot; 2], f64),
    Molecule(sights::Molecule),
}

/// How many things it follows, one after the other: places on a block where pairs are laid, the tip of a block, and a molecule.
const CHASES: usize = 3;

/// Pitches that the belt moves between two drums.
fn between([first, second]: [Spot; 2], layer: &Layer) -> f64 {
    f64::from((second.meeting(layer) - first.meeting(layer)).x / PITCH)
}

impl Chased {
    /// Where it is when the belt has moved so many pitches, nm.
    fn at(&self, layer: &Layer, pitches: f64) -> Vec3 {
        match self {
            // Look a little above it: the tool is what moves.
            Self::Site(spots, meeting) => {
                let gone = pitches - meeting;
                let [from, to] = spots.map(|spot| spot.meeting(layer));
                let u = (gone / between(*spots, layer).max(1.0)) as f32;
                // Follow site 0 to 2 and back one site to the gap.
                let on = 2. * ramp(0.08, 0.45, u) - ramp(0.55, 0.86, u);
                let up = if from == to {
                    0.30
                } else {
                    0.035 + 0.26 * ramp(0.32, 0.72, gone.abs().min((gone - between(*spots, layer)).abs()) as f32)
                };
                let site = from + Vec3::new(gone as f32 * PITCH, up, (to - from).z * on);
                let age = (gone - between(*spots, layer)) as f32;
                if from == to || age < 0.62 {
                    return site;
                }
                let tool = spots[1].returning(layer, age.min(8.));
                site.lerp(tool, ramp(0.62, 1.35, age)).lerp(to + Vec3::Y * 2.6, ramp(6.7, 8.1, age))
            }
            Self::Molecule(molecule) => molecule.at(layer, pitches),
        }
    }
}

impl FactoryTour {
    /// Plans camera moves and clocks around the narration.
    pub fn new(cues: &Cues, duration: f32, car: &ProductKit, layer: &Layer) -> Self {
        let model = Model::demo();
        let deepest = f64::from(model.stages - 1);
        let stages = model.stages as i32;
        let deep = [cues.start("kinds") - 0.5, outside(cues)];
        let factory = Factory::default().with_works(model.stages);
        let recycler = Recycler::new(cues, duration, &model);
        let mut tour = Self {
            factory,
            reel: reel(cues),
            zooms: vec![
                (cues.start("follow") - 0.8, cues.start("third"), 0.0, 1.0),
                (cues.end("third") - 4.2, cues.end("length") + 0.5, 1.0, deepest),
                (deep[1], deep[1] + 1.0, 0.0, 0.0),
            ],
            journey: journey(cues, stages, None, [[Vec3::ZERO; 2]; CHASES]),
            deep,
            chases: [
                ([cues.start("place") + CLOSE, cues.end("order") + 0.6], Chased::Site(laid(), 0.0)),
                ([cues.start("sides") + ARRIVED, cues.end("sides") + 0.6], Chased::Site([tip(); 2], 0.0)),
                // Which molecule that is depends on when we get there.
                ([cues.start("acetylene") + 2.0, cues.end("acetylene") - 1.0], Chased::Site(laid(), 0.0)),
            ],
            clock: Clock::default(),
            hurries: Vec::new(),
            electron: (cues.start("electron"), cues.start("kinds")),
            keys: key::keys(cues),
            heat: [cues.start("spent") + 1.0, outside(cues) - 6.0],
            last: i64::MAX,
            recycler,
            bay: super::bay::Bay::new(cues),
            layer: layer.clone(),
            faulty: 0,
            seam: None,
            joining: [cues.start("join"), cues.end("join")],
            holds: super::holds::Corner::new(cues),
            model,
        };
        tour.plan(cues, duration, car);
        tour
    }

    /// Sets the clock: when the button is pressed, when we arrive at the works, and when tools meet the block.
    fn plan(&mut self, cues: &Cues, duration: f32, car: &ProductKit) {
        let press = cues.end("press");
        // At the works, there have to be blocks of the kind that we follow, and that for as long as we stay. On our way
        // there, every chamber has to have something to do when we come by.
        let arrival = cues.end("kinds");
        /// We are there for a much shorter time than this, in cycles of the outermost chamber.
        const SPELL: f64 = 1e-3;
        /// How much slower or faster the next car may be built between the first one and the dive.
        const PACE: [f64; 2] = [0.4, 4.0];
        let first_car = press + (self.model.fill_time() + self.model.stage(0).period) as f32;
        let span = [first_car.max(cues.end("exit") - 6.0), cues.start("third")];
        let hurried = |hurry: Hurry| {
            let tour = Self { hurries: vec![hurry], ..self.clone() };
            Self { clock: tour.run(press, duration, untold), ..tour }
        };
        let arriving = |factor: f64| hurried(Hurry { span, factor }).cycles_at(arrival);
        let [earliest, usual, latest] = [PACE[0], 1.0, PACE[1]].map(arriving);
        let next = |from: f64| {
            let depths = self.model.stages..=DEEPEST;
            self.factory
                .next_busy(car, (i64::MAX, false), from, depths, SPELL, Some(FOLLOWED))
                .filter(|cycles| *cycles < latest)
        };
        let mut moments: Vec<f64> = successors(next(earliest), |cycles| next(cycles + SPELL)).collect();
        moments.sort_by(|a, b| (a - usual).abs().total_cmp(&(b - usual).abs()));
        // A block is put down and pressed when the narrator speaks of it. That is in one of the cycles there, and does not
        // change what else there is to do.
        let last = self.model.stages - 1;
        let within = |line: &str, share: f32| cues.start(line) + share * (cues.end(line) - cues.start(line));
        let pressed = |wanted: f64| {
            let wanted = wanted + 0.5 * SPELL;
            let half =
                self.factory.hero_half(car, (i64::MAX, false), wanted, last).expect("the block is a full one");
            let seam = self.factory.seam(half);
            let cycle = self.factory.hero_cycles(wanted, last).floor();
            let placed = cycle + f64::from(self.factory.parted(&seam, 0.0));
            let when = |cycles: f64| self.factory.outermost_cycles(cycles, last);
            let lifted = |lift: f32| when(cycle + f64::from(self.factory.parted(&seam, lift)));
            let keys = vec![
                (arrival, when(placed - 0.27)),
                // It comes in from the side, and then straight down.
                (within("join", 0.09), lifted(0.009)),
                (within("join", 0.205), lifted(0.00034)),
                (within("join", 0.58), lifted(0.000335)),
                (within("join", 0.677), lifted(0.00006)),
                (within("join", 0.77), when(placed)),
                (cues.end("join"), when(placed + 0.004)),
                (cues.end("join") + 5.5, when(placed + 0.015)),
            ];
            (seam, Beats { keys })
        };
        let dive = |n: u16| cues.start("third") + (arrival - cues.start("third")) * f32::from(n) / 200.0;
        let (on_time, (seam, pressing)) = moments
            .into_iter()
            .map(|wanted| {
                let pressed = pressed(wanted);
                let late = |hurry| hurried(hurry).cycles_at(arrival) < pressed.1.keys[0].1;
                (hurried(Hurry::just_in_time(span, PACE, late)), pressed)
            })
            .find(|(tour, _)| (0..=200).all(|n| tour.is_busy(car, dive(n))))
            .expect("at some moment within reach, every chamber on the way in is at work");
        self.hurries = on_time.hurries;
        self.seam = Some(seam);
        let factory = self.factory.clone();
        // All clocks count the pitches of the belt.
        let keys = pressing.keys.into_iter().map(|(t, cycles)| (t, factory.belt(cycles))).collect();
        let mut keyed = vec![Beats { keys }];
        self.clock = self.run(press, duration, told(&keyed, |pitches| factory.belt_inverse(pitches)));

        // Tools meet the block when the narrator says so.
        let table = self.clock.clone();
        let meets = |meet: f64, line: &str, [down, up, gone]: [f32; 3]| {
            // The tool rests on the block while the pair lies down, and then goes up.
            [(within(line, down), meet - 0.05), (within(line, up), meet + 0.05), (within(line, gone), meet + 0.70)]
        };
        for (chase, start) in [self.chases[0].0[0] - 1.0, cues.start("sides") + 1.0].into_iter().enumerate() {
            let Chased::Site(spots, _) = self.chases[chase].1 else { unreachable!("these are places") };
            let clock = self.run(press, duration, told(&keyed, |pitches| factory.belt_inverse(pitches)));
            let begin = factory.belt(clock.at(start));
            let meet = begin + spots[0].until_work(&self.layer, begin, 1.0);
            self.chases[chase].1 = Chased::Site(spots, meet);
            let mut keys = vec![(start, begin)];

            // The same place on the block, when it has come to the next drum.
            let (last, end) = if chase == 0 {
                let again = meet + between(spots, &self.layer);
                // Heights of the sampled shapes, in beats either side
                // of contact. Hands roll at the speed of the moving tile.
                let second = 0.5 * (meet + again);
                for (at, line, keys_at) in [
                    (
                        meet,
                        "place",
                        &[
                            (0.14, -0.55),
                            (0.245, -0.36),
                            (0.415, -0.05),
                            (0.626, 0.05),
                            (0.757, 0.565),
                            (0.91, 1.31),
                        ][..],
                    ),
                    (second, "order", &[(0.002, -0.59), (0.021, -0.05), (0.028, 0.05), (0.047, 0.62)]),
                    // Frame 216, three contacts at 217, fourth on lift at 218.
                    (
                        again,
                        "order",
                        &[
                            (0.091, -0.55),
                            (0.145, -0.39),
                            (0.206, -0.191),
                            (0.242, -0.05),
                            (0.255, 0.05),
                            (0.282, 0.251),
                            (0.33, 0.62),
                            (0.389, 1.28),
                            (0.423, 3.0),
                            (0.467, 4.5),
                            (0.507, 6.55),
                            (0.589, 7.8),
                        ],
                    ),
                ] {
                    keys.extend(keys_at.iter().map(|&(share, age)| (within(line, share), at + age)));
                }
                (again, cues.end("order"))
            } else {
                keys.extend(meets(meet, "sides", [0.33, 0.45, 0.69]));
                (meet, cues.end("sides"))
            };
            keys.push((end + 2.0, last + if chase == 0 { 10. } else { 1.8 }));
            keyed.push(Beats { keys });
        }
        // A needle feels a fault, and at the end of the belt, another block is lifted out.
        let clock = self.run(press, duration, told(&keyed, |pitches| factory.belt_inverse(pitches)));
        let start = cues.start("flaw") + 1.0;
        let begin = factory.belt(clock.at(start));
        let sights::Fault { block, felt, lifted, next } = sights::Fault::next(begin + 3.0);
        self.faulty = block;
        keyed.push(Beats {
            keys: vec![
                (start, begin),
                (within("flaw", 0.166), felt - 0.25),
                (within("flaw", 0.186), felt + 0.25),
                (within("flaw", 0.226), felt + 3.2),
                (within("flaw", 0.289), lifted[0]),
                (within("flaw", 0.366), lifted[1]),
                (within("flaw", 0.42), lifted[2]),
                (within("flaw", 0.629), next[0]),
                (within("flaw", 0.711), next[1]),
                (cues.end("flaw") + 0.8, lifted[3] + 9.0),
            ],
        });
        let told = told(&keyed, |pitches| factory.belt_inverse(pitches));
        // Back at the car, the one that is on the bench is the last. It is finished in good time.
        self.last = table.at(self.deep[1] - 6.0).floor() as i64 + 1;
        self.factory.return_order = Some(self.last - 1);
        let done = self.last as f64 - 1.0 + AT_REST;
        let hurry = self.hurries[0];
        let last = Hurry::just_in_time([self.deep[1] - 1.0, self.recycler.from - 0.5], [0.2, 12.0], |last| {
            let tour = Self { hurries: vec![hurry, last], ..self.clone() };
            tour.run(press, duration, &told).at(self.recycler.from) < done
        });
        self.hurries.push(last);
        self.clock = self.run(press, duration, &told).up_to(done);

        // Now that everything has its time, the camera can be told where to pick up what it follows.
        let pitches = |tour: &Self, t: f32| tour.factory.belt(tour.cycles_at(t));
        self.chases[2].1 =
            Chased::Molecule(sights::Molecule::find(&self.layer, pitches(self, self.chases[2].0[0])));
        let ends = self.chases.map(|(span, what)| span.map(|t| what.at(&self.layer, pitches(self, t))));
        self.journey = journey(cues, self.model.stages as i32, self.seam.as_ref(), ends);
    }

    /// Whether the chambers that we look at, at `t`, are at work.
    fn is_busy(&self, car: &ProductKit, t: f32) -> bool {
        let (cycles, zoom) = (self.cycles_at(t), self.zoom(t));
        [zoom.floor() as u32, zoom.ceil() as u32]
            .map(|depth| depth.min(DEEPEST))
            .into_iter()
            .all(|depth| self.factory.hero_is_busy(car, i64::MAX, cycles, depth))
    }

    /// The outermost chamber's clock. While the view is magnified, time is slowed by the same factor, so that machines
    /// at every stage appear to move equally fast. While we look at the tools, it follows the narrator.
    fn run(&self, press: f32, duration: f32, told: impl Fn(f32) -> Option<f64>) -> Clock {
        let period = self.model.stage(0).period;
        let rate = |t: f32| if t >= press { self.slowdown(t) / period } else { 0.0 };
        Clock::run(-self.model.fill_time() / period, duration, rate, told)
    }

    /// The magnification at `t`, in stages.
    fn zoom(&self, t: f32) -> f64 {
        if (self.deep[0]..self.deep[1]).contains(&t) {
            return self.journey.view(t).zoom;
        }
        self.zooms
            .iter()
            .rfind(|(from, ..)| t >= *from)
            .map_or(0.0, |&(from, to, a, b)| a + (b - a) * f64::from(glide(linstep(from, to, t))))
    }

    /// Real seconds that pass for each second of watching.
    fn slowdown(&self, t: f32) -> f64 {
        (RATIO as f64).powf(-self.zoom(t)) * self.hurries.iter().map(|hurry| hurry.at(t)).product::<f64>()
    }

    /// The same for the mills, which take a day for the blocks of a car: how often a tool acts while we watch for a second,
    /// compared to how often it really has to.
    fn slowdown_of_mills(&self, t: f32) -> f64 {
        const MOMENT: f64 = 1e-6;
        let now = self.clock.at(t);
        let pitches = (self.factory.belt(now + MOMENT) - self.factory.belt(now)) / MOMENT * self.clock.rate(t);
        pitches / TOOLS_AROUND / unhurried()
    }

    /// What the outermost chamber's clock shows at `t`.
    fn cycles_at(&self, t: f32) -> f64 {
        self.clock.at(t)
    }

    /// Where the camera is while it is behind the last chamber with arms.
    fn look(&self, t: f32) -> Look {
        let look = self.journey.view(t);
        let chased = self.chases.iter().find(|([from, to], _)| (*from..=*to).contains(&t));
        chased.map_or(look, |(_, what)| {
            look.centered_in_mill(what.at(&self.layer, self.factory.belt(self.cycles_at(t))))
        })
    }
}

/// Every camera position but those of the journey, in units of the magnified chamber.
fn reel(cues: &Cues) -> Reel {
    let v = Vec3::new;
    let whole = Shot::new(v(0.09, -0.01, 0.0), v(0.60, 0.27, 0.32), [24.0, 52.0], [11.0, 15.0]);
    let wall = Shot::new(v(-0.42, 0.0, 0.05), v(0.30, 0.22, 0.26), [40.0, 58.0], [7.0, 9.0]);
    let bench = Shot::new(v(0.02, -0.04, 0.0), v(0.44, 0.20, 0.26), [28.0, 50.0], [13.0, 17.0]);
    let close = Shot::new(v(0.10, -0.09, 0.0), v(0.33, 0.14, 0.18), [34.0, 46.0], [20.0, 24.0]);
    let side = Shot::new(v(0.10, -0.07, 0.0), v(0.36, 0.17, 0.20), [8.0, 32.0], [10.0, 16.0]);
    let dock = Shot::new(v(0.72, -0.07, 0.0), v(0.44, 0.18, 0.24), [34.0, 38.0], [12.0, 15.0]);

    super::bay::camera(
        cues,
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
            .at(cues.start("follow") + 2.5, NESTED)
            .at(cues.start("smallest"), NESTED)
            .at(cues.start("electron") + 1.0, GRIP)
            .at(outside(cues), COOLED)
            .at(outside(cues) + 2.0, COOLED)
            .at(outside(cues) + 5.5, FILTERS)
            .at(cues.end("rise") + 0.5, FILTERS)
            // The last car is finished, and rolls out.
            .at(cues.start("once") + 2.5, dock)
            .at(cues.start("once") + 4.0, dock)
            .at(cues.start("once") + 6.5, PARKED)
            .at(cues.start("reverse"), PARKED),
    )
    // From here on, the camera is with the recycler.
    .at(cues.start("honest"), recycler::BOTH)
}

/// Keeps the limit point in view: the zoom converges on it.
const NESTED: Shot =
    Shot::new(Vec3::new(-0.38, 0.0, 0.12), Vec3::new(0.52, 0.26, 0.24), [26.0, 48.0], [9.0, 11.0]);
/// When the camera is back from the mills.
fn outside(cues: &Cues) -> f32 {
    cues.end("pace") - 2.0
}

/// The whole length of the factory, with the cooler behind it.
const COOLED: Shot =
    Shot::new(Vec3::new(-0.88, -0.02, 0.0), Vec3::new(0.86, 0.27, 0.26), [20.0, 52.0], [9.0, 12.0]);
/// What stands behind it: a cooler, filters for the air, and tanks.
const FILTERS: Shot =
    Shot::new(Vec3::new(-2.05, 0.18, 0.0), Vec3::new(1.32, 0.50, 0.30), [22.0, 56.0], [8.0, 12.0]);
const GRIP: Shot = Shot::new(Vec3::new(-0.22, 0.0, 0.05), Vec3::new(0.26, 0.17, 0.20), [38.0, 52.0], [12.0, 14.0]);
/// The same with more of the shelves behind it, where blocks of all kinds wait.
const KINDS: Shot =
    Shot::new(Vec3::new(-0.60, 0.0, 0.05), Vec3::new(0.26, 0.17, 0.20), [38.0, 50.0], [12.0, 14.0]);
const PARKED: Shot =
    Shot::new(Vec3::new(0.86, -0.10, 0.0), Vec3::new(0.38, 0.16, 0.22), [28.0, 34.0], [13.0, 16.0]);

/// From the stockroom to the molecules, and back to the car. `chases`: where the things that the camera moves along with
/// are when it joins them, and when it leaves them. `seam`: the joint that is pressed, once we know its size.
fn journey(cues: &Cues, stages: i32, seam: Option<&Seam>, [site, side, gas]: [[Vec3; 2]; 3]) -> Journey {
    let v = Vec3::new;
    let last = f64::from(stages - 1);
    let arms = |shot: &Shot| Look::at_stage(last, shot, stages);
    // The row of blocks behind the hatch, so many bays from it. The picture stays as wide as it is around the gripper, or
    // gets a little closer: never wider.
    let shelf = |bays: f32| {
        Shot::new(v(-0.5 - (bays + 0.5) / 3.0, 0.0, 0.10), v(0.25, 0.165, 0.19), [34.0, 46.0], [10.0, 12.0])
    };
    let joint = |wide: f32| seam.map_or_else(|| arms(&GRIP), |seam| Look::at_joint(seam, wide, stages));
    // A chamber of the works, `stage` stages in.
    let works = |stage: i32, shot: &Shot| {
        let shrink = (RATIO as f32).powi(-stage);
        let center = LIMIT + (shot.center - LIMIT) * shrink;
        Look::in_works(&Shot { center, half: shot.half * shrink, ..*shot }, stages)
    };
    let press = Shot::new(v(-0.02, -0.03, 0.10), v(0.34, 0.20, 0.20), [30.0, 44.0], [12.0, 14.0]);
    let grains = Shot::new(v(-0.20, -0.06, 0.24), v(0.13, 0.08, 0.06), [32.0, 40.0], [16.0, 18.0]);
    let mill = |center: Vec3, half: Vec3, yaw: [f32; 2], pitch: [f32; 2]| {
        Look::in_mill(&Shot { center, half, yaw, pitch }, stages)
    };
    let within = |line: &str, share: f32| cues.start(line) + share * (cues.end(line) - cues.start(line));
    let line = |section: usize, step: usize, wide: f32| {
        let center = v(sights::drum(section, step) + 0.32 * wide, 2.6 - 0.1 * wide, 2.0);
        mill(center, v(wide, 0.36 * wide, 0.25 * wide), [20.0, 30.0], [8.0, 10.0])
    };
    let tip = |wide: f32| line(0, tip().step, wide);
    // A groove of the last row that is being cleared.
    let clearing = |wide: f32| {
        let center = v(sights::drum(0, STEPS - ROW_TAKES + CLEARS / 2), 1.5, 2.0);
        mill(center, v(wide, 0.36 * wide, 0.25 * wide), [20.0, 26.0], [8.0, 10.0])
    };
    let tool = v(1.25, 0.78, 0.8);
    // What is below the tip of a block matters more there than the drum above it.
    let lower = v(0.0, -0.4, 0.0);
    let film = jacket::WALL[0];
    Journey::default()
        .at(cues.start("kinds") - 0.5, arms(&GRIP))
        .at(cues.start("kinds") + 3.0, arms(&KINDS))
        .at(cues.end("kinds") - 1.5, arms(&KINDS))
        .at(within("join", 0.105), joint(0.015))
        .at(within("join", 0.23), joint(0.00046))
        .at(within("join", 0.56), joint(0.000445))
        .at(within("join", 0.735), joint(0.000285))
        .at(cues.end("join"), joint(0.000305))
        .at(cues.start("holds") + 5., joint(0.008))
        .along(cues.start("store") + 1.8, arms(&shelf(0.9)))
        .along(cues.end("store") - 1.0, arms(&shelf(3.0)))
        .along(cues.end("source") + 1.2, arms(&shelf(STOCK_BAYS as f32 - 1.5)))
        .along(cues.start("motion") + 2.6, works(0, &NESTED))
        .at(cues.end("pieces") - 0.5, works(0, &NESTED))
        .at(cues.start("snap") + 1.5, works(1, &press))
        .at(cues.end("snap"), works(1, &press))
        .at(cues.start("grain") + 3.0, works(2, &NESTED))
        .at(cues.end("grain") - 1.5, works(2, &grains))
        // Back along the belt, and never further away than before.
        .along(cues.start("belt") + 1.8, line(0, STEPS - 2, 44.0))
        .along(cues.start("guard") + 2.0, line(0, GIVING, 20.0))
        .at(
            cues.end("guard") - 1.0,
            mill(v(sights::drum(0, GIVING), 3.4, 5.5), v(7.5, 4.4, 2.5), [14.0, 18.0], [9.0, 11.0]),
        )
        .along(cues.start("drums") + 2.6, line(0, STEPS - 1, 18.0))
        .along(cues.end("drums") - 1.0, line(0, STEPS - ROW_TAKES + CLEARS, 18.0))
        .along(cues.start("bare") + 2.0, clearing(14.0))
        .along(cues.end("bare") - 1.5, clearing(9.0))
        // It gets closer only when it is there: between two posts, and not through one.
        .along(cues.start("place") - 0.2, line(0, laid()[0].step, 14.0))
        .at(cues.start("place") + CLOSE, mill(site[0], tool, [20., 24.], [15., 15.]))
        .at(within("place", 0.34), mill(site[0], tool * 0.34, [61., 63.], [25., 25.]))
        .at(within("place", 0.70), mill(site[0], tool * 0.28, [72., 72.], [17., 17.]))
        .at(within("place", 0.94), mill(site[0], tool * 0.8, [36., 38.], [32., 28.]))
        .along(within("order", 0.024), mill(site[1], tool * 0.71, [36., 38.], [32., 28.]))
        .at(within("order", 0.092), mill(site[1], tool * 0.78, [37., 39.], [30., 26.]))
        .at(within("order", 0.196), mill(site[1], tool * 0.24, [62., 64.], [24., 24.]))
        .at(within("order", 0.297), mill(site[1], tool * 0.245, [73., 73.], [17., 17.]))
        .at(within("order", 0.391), mill(site[1], tool * 0.92, [20., 22.], [13., 12.]))
        .at(within("order", 0.427), mill(site[1], tool * 1.06, [6., 8.], [4., 5.]))
        .at(within("order", 0.502), mill(site[1], tool * 1.2, [4., 6.], [5., 5.]))
        .at(within("order", 0.597), mill(site[1], tool * 2.9, [19., 25.], [15., 14.]))
        .at(cues.end("order") + 0.6, mill(site[1], tool * 3.6, [16., 20.], [15., 12.]))
        // The ends of the blocks. First straight back, until no post can get between.
        .at(cues.start("sides") + 0.25 * ARRIVED, line(0, laid()[1].step, 14.0))
        .along(cues.start("sides") + 0.62 * ARRIVED, tip(14.0))
        .at(cues.start("sides") + ARRIVED, mill(side[0] + lower, tool * 1.25, [24.0, 28.0], [20.0, 14.0]))
        .at(within("sides", 0.86), mill(side[1] + lower, tool * 1.25, [32.0, 38.0], [22.0, 14.0]))
        // Without haste on to the needles, far behind that drum, and then to the end of the belt.
        .at(cues.start("flaw") + 3.0, mill(sights::needle(), v(1.9, 1.15, 1.0), [24.0, 28.0], [14.0, 12.0]))
        .at(within("flaw", 0.221), mill(sights::needle(), v(2.6, 1.55, 1.0), [28.0, 32.0], [15.0, 12.0]))
        // First out of the mill, and then along it.
        .at(within("flaw", 0.245), line(1, STEPS - 1, 20.0))
        .along(within("flaw", 0.28), mill(sights::lofts()[0], v(84.0, 21.0, 12.0), [14.0, 44.0], [6.0, 9.0]))
        .at(within("flaw", 0.509), mill(sights::lofts()[0], v(80.0, 20.0, 12.0), [16.0, 46.0], [6.0, 9.0]))
        // The next gate, for the second one.
        .along(within("flaw", 0.611), mill(sights::lofts()[1], v(84.0, 21.0, 12.0), [17.0, 46.0], [7.0, 10.0]))
        .at(cues.end("flaw") + 0.6, mill(sights::lofts()[1], v(80.0, 20.0, 12.0), [17.0, 46.0], [7.0, 10.0]))
        .along(cues.start("rate") + 3.0, line(0, STEPS - 2, 30.0))
        .at(cues.start("alone"), line(0, STEPS - 2, 32.0))
        .at(cues.end("alone") - 1.0, line(0, STEPS - 2, 100.0))
        // From the front: between the walls that keep the gas out, one sees from no other side what the takers do.
        .along(cues.start("pockets") + 2.5, mill(sights::roller(), v(7.0, 5.0, 3.0), [6.0, 8.0], [5.0, 3.0]))
        .at(
            within("pockets", 0.49),
            mill(sights::roller() + v(0.3, 0.9, 0.0), v(3.9, 2.9, 2.0), [2.0, 4.0], [5.0, 2.0]),
        )
        .at(
            within("pockets", 0.75),
            mill(sights::roller() + v(-1.5, 2.2, 0.6), v(1.7, 1.25, 1.0), [11.0, 14.0], [24.0, 8.0]),
        )
        .at(
            cues.end("pockets") - 0.6,
            mill(sights::roller() + v(-2.0, 1.9, 1.0), v(4.0, 3.0, 2.0), [8.0, 12.0], [4.0, 2.0]),
        )
        .at(cues.start("acetylene") + 2.0, mill(gas[0], v(0.9, 0.55, 0.5), [22.0, 28.0], [8.0, 10.0]))
        .at(cues.end("acetylene") - 1.0, mill(gas[1], v(1.1, 0.7, 0.6), [16.0, 24.0], [6.0, 8.0]))
        .at(
            cues.start("sort") + 4.0,
            mill(sights::rotors() + v(8.0, 0.0, 0.0), v(30.0, 12.5, 9.0), [18.0, 26.0], [7.0, 9.0]),
        )
        .at(cues.end("sort"), mill(sights::rotors(), v(28.0, 12.0, 9.0), [10.0, 20.0], [5.0, 8.0]))
        .at(cues.start("spent") + 3.0, line(0, STEPS / 2 + 1, 34.0))
        .at(cues.end("spent"), line(0, STEPS / 2, 40.0))
        .at(
            cues.start("water") + 3.0,
            Look::in_works(
                &Shot::new(v(film - 3.3, 0.0, 0.2), v(9.0, 5.0, 3.0), [16.0, 24.0], [8.0, 10.0]),
                stages,
            ),
        )
        .at(
            cues.start("pace"),
            Look::in_works(
                &Shot::new(v(film - 3.8, 0.0, 0.2), v(10.0, 5.5, 3.0), [14.0, 22.0], [8.0, 10.0]),
                stages,
            ),
        )
        .at(
            within("pace", 0.45),
            Look::in_works(
                &Shot::new(v(film - 3.3, 0.0, 0.2), v(20.0, 11.0, 5.0), [20.0, 30.0], [9.0, 11.0]),
                stages,
            ),
        )
        .at(outside(cues), Look::at_stage(0.0, &COOLED, stages))
}

impl Act for FactoryTour {
    fn entrances(&self, _: &Cues) -> Vec<f32> {
        vec![0.0]
    }

    fn compose(&self, t: f32, kits: &Kits, view: &Viewport, orbit: &Orbit, out: &mut Frame) -> Status {
        let stages = self.model.stages as i32;
        if let Some(status) = self.holds.draw(t, kits, view, orbit, out) {
            return status;
        }
        let is_deep = (self.deep[0]..self.deep[1]).contains(&t);
        let inside = self.recycler.look(t);
        let shot = match inside {
            Some(look) => self.recycler.shot(&look, stages),
            None if is_deep => self.look(t).shot(stages),
            None => self.reel.view(t),
        };
        let (eye, mut camera, mut seen) = shot.frame(view, orbit);
        // Use a long lens on the tip. A wide lens makes all three edges
        // converge inside the picture, exposing the simulation boundary.
        let lens = if let Some(look) = inside {
            let nm = shot.half.x * (self.model.chamber[0] * 1e9 * (RATIO as f64).powf(-look.zoom)) as f32;
            1. + 3. * ramp(32., 2., nm)
        } else {
            1.
        };
        if lens > 1. {
            camera.fov_y = 2. * ((0.5 * camera.fov_y).tan() / lens).atan();
            camera.focus *= lens;
            seen = crate::factory::Eye::new(&camera, view.aspect, view.height, view.fineness);
        }
        out.camera = camera;
        let recycling = t > self.recycler.from;
        let zoom = inside.map_or_else(|| self.zoom(t), |look| look.zoom);
        out.nanometres = (self.model.chamber[0] * 1e9 * (RATIO as f64).powf(-zoom)) as f32;

        let heat = ramp(self.heat[0], self.heat[0] + 1.5, t) * (1.0 - ramp(self.heat[1] - 1.0, self.heat[1], t));
        // Steady production on the dive and during the final time lapse.
        let both = self.recycler.turns(t);
        let orders = if both.is_some() {
            i64::MAX
        } else if recycling {
            0
        } else if t >= self.deep[1] - 4.0 {
            self.last
        } else {
            i64::MAX
        };
        // While the recycler is magnified, everything grows away from what we look at.
        let about = (inside.is_some()).then(|| recycler::SITE.limit());
        let site = Site::default();
        // The service shuttle collects the last delivery.
        let collected = match both {
            Some(_) => i64::MIN,
            None if t >= self.deep[1] - 4.0 => self.last,
            None => i64::MIN,
        };
        let blur =
            inside.or(is_deep.then(|| self.look(t))).and_then(|look| look.bays_deep()).map_or(0.0, store::blur);
        let cycles = both.unwrap_or_else(|| self.cycles_at(t));
        let moment = Moment {
            cycles,
            orders,
            collected,
            has_platform: true,
            time: self.cycles_at(t) + self.recycler.undone(t),
            stages,
            zoom,
            site,
            eye,
            about,
            heat,
            blur,
            worn: Some(self.faulty),
            way: self.factory.way(),
        };
        if inside.is_none() || zoom < NEARBY {
            self.factory.draw(kits, 0, &moment, seen, out);
        }
        if inside.is_some() || (zoom == 0.0 && t >= self.deep[1]) {
            let moment = self.recycler.moment(t, moment);
            if inside.is_none() {
                self.bay.draw(t, both, self.factory.return_order_distance(cycles), eye, kits, out);
            }
            if let Some(look) = inside {
                let flip = Vec3::new(-1.0, 1.0, 1.0);
                // Not the eye less the centre: at this magnification, both are too large for that.
                let (offset, ..) = Shot { center: Vec3::ZERO, ..shot }.frame(view, orbit);
                let from = look.eye(
                    flip * (offset + camera.rotation.conjugate() * Vec3::Z * camera.focus * (1. - 1. / lens)),
                    stages,
                );
                let batch = self.recycler.batch(t);
                self.factory.draw_oven(kits, &kits.products[0], batch, &moment, (from, seen), out);
            }
        }
        let [a, b] = self.joining;
        let progress = (t - a) / (b - a);
        let mut status = self.status(t, zoom, view, &camera);
        if (0.191..1.11).contains(&progress) {
            let (offset, ..) = Shot { center: Vec3::ZERO, ..shot }.frame(view, orbit);
            self.seam.as_ref().unwrap().draw(progress, stages, self.look(t).eye(offset, stages), kits, out);
            status.legend =
                vec![("Block", "carbon"), ("Hydrogen", "hydrogen"), ("Tool", "taker"), ("Coral", "open bond")];
        }
        status
    }
}

impl FactoryTour {
    fn status(&self, t: f32, zoom: f64, view: &Viewport, camera: &crate::Camera) -> Status {
        let arms = self.model.stages;
        let unit = self.model.chamber[0] * (RATIO as f64).powf(-zoom);
        let width = f64::from(2.0 * (0.5 * camera.fov_y).tan() * view.aspect * camera.focus) * unit;
        let recycling = t > self.recycler.from;
        let is_deep = (self.deep[0]..self.deep[1]).contains(&t);
        // Close to a joint, the picture is as magnified as in the mill, but it is among the arms.
        let among_arms = !recycling && is_deep && self.look(t).is_among_arms();
        let depth = (zoom.round() as u32).min(if among_arms { arms - 1 } else { u32::MAX });
        let stage = self.model.stage(depth.min(DEEPEST));
        let bays = is_deep.then(|| self.look(t).bays_deep()).flatten();
        let stock = bays.map(|bays| store::whereabouts(bays, self.model.stage(arms).chamber[0]));
        let at_water = !recycling && is_deep && self.look(t).is_behind(jacket::WALL[0] + 1.5);
        let in_mill = !recycling && !among_arms && !at_water && zoom > f64::from(DEEPEST) + 0.6;
        let (place, clock) = match depth {
            _ if recycling => self.recycler.whereabouts(t, &self.bay),
            _ if at_water => ("Cooling water".into(), self.clock.rate(t) * self.model.stage(0).period),
            _ if in_mill => ("Molecular mill".into(), self.slowdown_of_mills(t)),
            _ if stock.is_some() => (stock.unwrap_or_default(), self.slowdown(t)),
            depth if depth < arms => (format!("Stage {} of {arms}", depth + 1), self.slowdown(t)),
            depth => {
                let stage = (depth + 1 - arms).min(WORKS_STAGES as u32);
                // The works take as long as the mills behind them, and not as long as the arms.
                let unhurried = DAY / self.model.stage(0).period;
                (format!("Works, stage {stage} of {WORKS_STAGES}"), self.slowdown(t) * unhurried)
            }
        };
        let legend = match key::of_blocks(&self.keys, t) {
            _ if in_mill && width < 60e-9 => key::MILL,
            Some(blocks) => blocks,
            None if self.recycler.shows_atoms(t) => key::ATOMS,
            None => &[],
        };
        let has_arms = !recycling && !in_mill && !at_water && depth < arms && bays.is_none();
        Status {
            view_width: width,
            place,
            hertz: if in_mill { Some(unhurried()) } else { has_arms.then_some(stage.arm_hz) },
            parallel: has_arms.then_some(stage.chambers),
            clock,
            style: (self.electron.0..self.electron.1).contains(&t).then_some("electron"),
            legend: legend.to_vec(),
            idle: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::clock::TICK, *};
    use crate::{factory::Route, library::tests::outline_of_car, timeline::Timeline};

    /// Nothing in particular.
    fn tour() -> (FactoryTour, Cues, f32) {
        let timeline = Timeline::load();
        let cues = timeline.cues();
        (FactoryTour::new(&cues, timeline.duration, &outline_of_car(), &Layer::planned()), cues, timeline.duration)
    }

    #[test]
    fn the_first_car_is_built_in_real_time_while_the_narrator_describes_it() {
        let (tour, cues, _) = tour();
        let press = cues.end("press");
        assert!((tour.cycles_at(press + 19.0) - 0.0).abs() < 0.01, "the garage begins 19 s after the button");
        // The narrator says when the first part is lifted, and greets it.
        let first = tour.model.stage(0).period as f32
            * Factory::default().schedule().tasks.iter().map(|task| task.pick).fold(f32::INFINITY, f32::min);
        assert!((first + 19.0 - 21.0).abs() < 0.5, "the first part is lifted {} s after the button", first + 19.0);
        let pickup = press + 19.0 + first;
        assert!((cues.start("arrive")..cues.start("arrive") + 2.).contains(&pickup), "first pickup at {pickup}");
        assert!((tour.cycles_at(press + 49.0) - 1.0).abs() < 0.01, "the car is done 49 s after the button");
        // The door opens (phase 0.83–1) while the exit line is spoken.
        let leaving = press + 49.0;
        assert!((cues.start("exit") - 3.0..=cues.start("exit") + 3.0).contains(&leaving), "{leaving}");
    }

    #[test]
    fn the_clock_never_stops_or_jumps() {
        let (tour, cues, _) = tour();
        for (tick, shows) in tour.clock.ticks().windows(2).enumerate() {
            let t = (tick + 1) as f32 * TICK;
            let step = shows[1] - shows[0];
            let running = (cues.end("press") + 1.0..tour.recycler.from - 3.0).contains(&t);
            assert!((0.0..0.02).contains(&step) && (step > 0.0 || !running), "a step of {step} at {t}");
        }
    }

    #[test]
    fn service_car_stays_together_until_gripped() {
        let (tour, cues, _) = tour();
        let mut library = crate::library::tests::outline();
        library.equip();
        let kits = &library.kits;
        let car = &kits.products[0];
        let mut frame = Frame::default();
        let view = Viewport::new((960, 540), 1., [0.; 2], 1.);
        // Follow the actual draw list, including the handover at the
        // platform. The rejected shell at the crusher is a second copy.
        for tick in (10. * cues.start("once")) as i32..(10. * cues.end("worn")) as i32 {
            let t = tick as f32 * 0.1;
            frame.clear();
            tour.compose(t, kits, &view, &Orbit::default(), &mut frame);
            for unit in &car.service {
                let drawings = &frame.meshes[unit.mesh.0 as usize];
                let mut live = drawings.iter().filter(|d| d.extent[1] != 0xa702);
                let d = live.next().unwrap_or_else(|| panic!("missing {:?} at {t}", unit.part));
                assert!(live.next().is_none());
                assert_eq!(d.dissolved(), 0.);
                if t <= cues.start("reverse") {
                    // A rolling wheel has the axle as its fixed point.
                    let p = if unit.part == crate::service::Part::Wheel {
                        Vec3::new(unit.end * 1.3, 0.31, 0.) / car.chamber
                    } else {
                        Vec3::ZERO
                    };
                    let spot = glam::Affine3A::from_translation(p);
                    let body = frame.meshes[car.body_mesh().0 as usize][0];
                    assert!(d.moved(spot).at().distance(body.moved(spot).at()) < 0.001, "{:?} at {t}", unit.part);
                }
            }
        }
    }

    #[test]
    fn the_tour_ends_with_a_finished_car_and_never_hurries_much() {
        let (tour, _, _) = tour();
        assert!((tour.cycles_at(tour.recycler.from) - (tour.last as f64 - 1.0 + AT_REST)).abs() < 0.02);
        assert!(tour.hurries.iter().all(|hurry| (0.3..4.0).contains(&hurry.factor)), "{:?}", tour.hurries);
    }

    #[test]
    fn the_service_line_runs_alongside_the_builder_at_five_times_speed() {
        let (tour, cues, end) = tour();
        let start = cues.start("honest");
        let turns = |t| tour.recycler.turns(t).unwrap();
        assert!(tour.recycler.look(start).is_none());
        assert!((turns(end) - turns(start) - (end - start) as f64 / 6.).abs() < 1e-3);
    }

    /// What a chamber makes depends on when we get there. Where the car is hollow, it has nothing to do, and nor has
    /// anything behind it.
    #[test]
    fn every_stage_we_visit_on_the_way_in_is_at_work() {
        let (tour, cues, _) = tour();
        let car = outline_of_car();
        for tick in 0..=400 {
            let t = cues.start("third") + (cues.end("sort") - cues.start("third")) * tick as f32 / 400.0;
            assert!(tour.is_busy(&car, t), "idle at {t}: {}, {:?}", tour.cycles_at(t), tour.hurries);
        }
    }

    #[test]
    fn nothing_in_view_is_left_out_on_any_screen() {
        let (tour, cues, _) = tour();
        for size in [(360, 880), (390, 844), (820, 1180), (1440, 900), (1720, 720)] {
            let view = Viewport::new(size, 1.0, [0.0, 0.0], 1.0);
            for t in (0..500).map(|tick| cues.start("follow") + 0.1 * tick as f32).filter(|t| *t < tour.deep[0]) {
                let (eye, _, seen) = tour.reel.view(t).frame(&view, &Orbit::default());
                let moment = Moment {
                    cycles: 0.0,
                    orders: 1,
                    collected: i64::MIN,
                    has_platform: true,
                    time: 0.0,
                    stages: 14,
                    zoom: tour.zoom(t),
                    site: Site::default(),
                    eye,
                    about: None,
                    heat: 0.0,
                    blur: 0.0,
                    worn: None,
                    way: Route::default(),
                };
                assert!(!moment.leaves_gaps(&seen), "{size:?} looks past the factory at {t}");
            }
        }
    }
}
