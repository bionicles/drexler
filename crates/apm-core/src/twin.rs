//! A twin of the whole line: what it puts out, what holds it back, and what would change if one changed it.
//!
//! Every station follows from the physics in the other modules. [`Line::forecast`] says how it runs when all is well, or with a
//! [`Fault`]. [`run`] lets it run day and night while things break and get repaired. [`diagnose`] looks at readings and finds the
//! fault that explains them best, by trying every fault on the twin. [`plan`] tries changes on the twin, one after the other,
//! until the line is as fast as wanted.

use serde::Serialize;

use crate::{
    Factory,
    heat::Jacket,
    mill::{self, BELT, BLOCK_PAIRS, DAY},
    supply::{self, PLACES, PRESSURE, Pipe, RIBS},
    units::{EV, K_B, T_ROOM},
};

/// Everything about a line that can be set or changed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Line {
    /// Weight of a car, kg.
    pub car: f64,
    /// Share of its blocks that are new. The others come from old cars.
    pub renewed: f64,
    /// Share of a block that is solid. Where it is hollow, tools come empty, and take just as long.
    pub solid: f64,
    /// Back walls with mills on them.
    pub walls: f64,
    /// How often a tool can act in a second.
    pub tools: f64,
    /// Mistakes for every pair of carbon atoms, at room temperature.
    pub mistakes: f64,
    /// Heat of bonding, J/kg.
    pub heat: f64,
    /// How warm the water is when it comes, and how hot the mills may get, °C.
    pub water: [f64; 2],
    /// How far the water flows along the wall before it is replaced, m, and how fast, m/s.
    pub film: [f64; 2],
    /// Pressure of the acetylene, Pa.
    pub gas: f64,
    /// How many of the 27 places in a bundle of mills are pipes for it.
    pub pipes: f64,
    /// Seconds between two cars, if the arms never wait.
    pub arms: f64,
    /// Blocks on the shelves when they are full, in cars.
    pub shelves: f64,
}

/// Where the line can get stuck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum Station {
    /// Acetylene on its way to the mills.
    Gas,
    /// Tools that lay carbon.
    Mills,
    /// Water that takes the heat away.
    Cooling,
    /// Arms that put cars together.
    Arms,
}

impl Station {
    /// All of them, in the order in which carbon passes them.
    pub const ALL: [Self; 4] = [Self::Gas, Self::Mills, Self::Cooling, Self::Arms];
}

/// The most of its pressure that the gas may lose on its way, so that the last mills still get enough. An assumption.
const LOSS: f64 = 0.4;
/// By how much more energy a wrong reaction takes than the right one, J. An assumption: nobody has measured it.
const MARGIN: f64 = 0.45 * EV;
/// 0 °C, K.
const ZERO: f64 = 273.15;

/// What gauges along the line show, or what the twin says that they should.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Reading {
    /// Cars that leave in a day.
    pub cars: f64,
    /// New blocks that pass the check in a day, in cars.
    pub blocks: f64,
    /// Share of the blocks that fail.
    pub scrap: f64,
    /// How often a tool acts in a second.
    pub tools: f64,
    /// How warm the water is that leaves, and the hottest place in the mills, °C.
    pub water: [f64; 2],
    /// Share of its pressure that the gas has lost at the far end.
    pub loss: f64,
    /// Seconds between two cars, while the arms are at work.
    pub arms: f64,
}

/// Something that goes wrong. Its size is 0 if all is well, and 1 at worst.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum Fault {
    /// Pipes for acetylene are partly blocked.
    Pipes,
    /// Some of the mills stand still.
    Mills,
    /// Worn or dirty tools make more mistakes: up to thirty times as many.
    Tools,
    /// Less water flows through the films.
    Water,
    /// Arms take longer, or some are out of use.
    Arms,
}

impl Fault {
    /// All of them.
    pub const ALL: [Self; 5] = [Self::Pipes, Self::Mills, Self::Tools, Self::Water, Self::Arms];

    /// The line as it is with this fault.
    fn on(self, line: &Line, size: f64) -> Line {
        let (left, mut line) = (1.0 - 0.95 * size, *line);
        match self {
            Self::Pipes => line.pipes *= left,
            Self::Mills => line.walls *= left,
            Self::Tools => line.mistakes *= 1.0 + 29.0 * size,
            Self::Water => line.film[1] *= left,
            Self::Arms => line.arms /= left,
        }
        line
    }
}

impl Line {
    /// The one in the film: a car a day out of new blocks, with a little to spare.
    pub fn demo() -> Self {
        Self {
            car: crate::plan::CAR,
            renewed: 1.0,
            solid: 1.0,
            walls: 1.0,
            tools: 1.25 * mill::unhurried(),
            // An assumption, chosen so that two blocks in a hundred fail.
            mistakes: 2.4e-8,
            heat: crate::energy::BONDING_PER_KG,
            water: [30.0, 75.0],
            film: [0.01, 0.5],
            gas: PRESSURE,
            pipes: 1.0,
            arms: crate::factory::GARAGE_PERIOD,
            shelves: 1.5,
        }
    }

    /// Height and width of a back wall, m.
    fn wall() -> [f64; 2] {
        let [_, height, width] = Factory::demo().chamber;
        [height, width]
    }

    /// Kilograms that the mills have to lay for each car, if so much of it has to be thrown away.
    fn laid(&self, scrap: f64) -> f64 {
        self.car * self.renewed / (1.0 - scrap)
    }

    /// Share of the blocks that fail if the mills are at so many °C.
    fn scrap(&self, celsius: f64) -> f64 {
        let hotter = 1.0 / T_ROOM - 1.0 / (celsius + ZERO);
        let mistakes = self.mistakes * (MARGIN / K_B * hotter).exp();
        1.0 - mill::yield_after(BLOCK_PAIRS * self.solid, mistakes.min(0.5))
    }

    /// By how much the water and the hottest mills get warmer than the water that comes, K, at so many kilograms a day.
    fn warmer(&self, kilograms: f64) -> [f64; 2] {
        let [height, width] = Self::wall();
        let flux = self.heat * kilograms / DAY / (height * width * self.walls);
        let [length, speed] = self.film;
        let jacket = Jacket { flux, length, speed, ..Jacket::behind([height, width], 0.0, DAY) };
        [jacket.warming(), jacket.warming() + jacket.film() + jacket.inside(BELT)]
    }

    /// Share of its pressure that the gas loses, at so many kilograms a day.
    fn loss(&self, kilograms: f64) -> f64 {
        let (wall, higher) = (Self::wall(), self.gas / PRESSURE);
        let molecules = supply::molecules(kilograms, DAY) / self.walls;
        let ribs = RIBS.loss(molecules / (wall[0] * wall[1])) / (higher * higher);
        // For every pipe, another one leads back what is turned away.
        let pipe = Pipe { serves: PLACES as f64 / self.pipes - 2.0, ..supply::PIPE };
        ribs + pipe.loss(molecules / mill::mills(wall)) / higher
    }

    /// How often tools act in a second, at so many kilograms a day.
    fn rate(&self, kilograms: f64) -> f64 {
        mill::tool_rate(Self::wall(), kilograms / self.solid, DAY) / self.walls
    }

    /// The most cars a day that every station could do, if all others kept up. Hotter mills make more scrap, so that has to be
    /// found step by step.
    pub fn limits(&self) -> [(Station, f64); 4] {
        // The more it makes, the hotter it gets, the more of it is scrap, and the more it has to lay.
        let most = |fits: &dyn Fn(f64) -> bool| {
            let (mut low, mut high) = (0.0, 1e6);
            for _ in 0..45 {
                let cars = 0.5 * (low + high);
                if fits(self.laid(self.scrap(self.settled(cars))) * cars) { low = cars } else { high = cars }
            }
            low
        };
        let [cool, hot] = self.water;
        [
            (Station::Gas, most(&|kilograms| self.loss(kilograms) <= LOSS)),
            (Station::Mills, most(&|kilograms| self.rate(kilograms) <= self.tools)),
            (Station::Cooling, most(&|kilograms| self.warmer(kilograms)[1] <= hot - cool)),
            (Station::Arms, DAY / self.arms),
        ]
    }

    /// How hot the mills get when they make blocks for so many cars a day, °C. Not hotter than where water would boil: before
    /// that, they would have been stopped.
    fn settled(&self, cars: f64) -> f64 {
        let mut hot = self.water[0];
        for _ in 0..10 {
            hot = (self.water[0] + self.warmer(self.laid(self.scrap(hot)) * cars)[1]).min(100.0);
        }
        hot
    }

    /// The station that holds the line back, and the cars a day that it lets through.
    pub fn bottleneck(&self) -> (Station, f64) {
        self.limits().into_iter().min_by(|a, b| a.1.total_cmp(&b.1)).expect("there are stations")
    }

    /// What the gauges show when the line makes as many cars as it can, but no more than are `wanted` a day.
    pub fn forecast(&self, wanted: f64) -> Reading {
        let limits = self.limits();
        let blocks = limits[..3].iter().map(|limit| limit.1).fold(wanted, f64::min);
        let hot = self.settled(blocks);
        let scrap = self.scrap(hot);
        let kilograms = self.laid(scrap) * blocks;
        Reading {
            cars: blocks.min(limits[3].1),
            blocks,
            scrap,
            tools: self.rate(kilograms),
            water: [self.water[0] + self.warmer(kilograms)[0], hot],
            loss: self.loss(kilograms),
            arms: self.arms,
        }
    }

    /// The same with a fault.
    pub fn with(&self, fault: Fault, size: f64, wanted: f64) -> Reading {
        fault.on(self, size).forecast(wanted)
    }
}

impl Reading {
    /// How exact each gauge is: a share of what it shows, and what it is off by at least.
    const GAUGES: [(f64, f64); 8] = [
        (0.02, 0.01),
        (0.02, 0.01),
        (0.05, 0.002),
        (0.01, 0.5),
        (0.0, 0.3),
        (0.0, 0.5),
        (0.03, 0.005),
        (0.02, 0.1),
    ];

    fn all(&self) -> [f64; 8] {
        let [leaves, hottest] = self.water;
        [self.cars, self.blocks, self.scrap, self.tools, leaves, hottest, self.loss, self.arms]
    }

    /// As real gauges would show it: a little off, differently for every `seed`.
    pub fn noisy(&self, seed: u64) -> Self {
        let mut dice = Dice(seed);
        let off = |(value, (share, least)): (f64, (f64, f64)), error: f64| {
            value + error * (share * value.abs()).max(least)
        };
        let shown: Vec<f64> =
            self.all().into_iter().zip(Self::GAUGES).map(|gauge| off(gauge, dice.normal())).collect();
        let [cars, blocks, scrap, tools, leaves, hottest, loss, arms] = shown[..] else {
            unreachable!("eight gauges")
        };
        Self { cars, blocks, scrap, tools, water: [leaves, hottest], loss, arms }
    }

    /// How badly another reading fits this one: the sum of squares, each in units of what the gauge may be off by.
    fn misfit(&self, other: &Self) -> f64 {
        let gauges = self.all().into_iter().zip(other.all()).zip(Self::GAUGES);
        gauges.map(|((a, b), (share, least))| ((a - b) / (share * b.abs()).max(least)).powi(2)).sum()
    }
}

/// What is most likely wrong.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Diagnosis {
    /// The fault that explains the readings best, and its size, unless they look healthy.
    pub fault: Option<(Fault, f64)>,
    /// By how much better it fits than the next one: above 10, that one can be ruled out.
    pub clearer: f64,
    /// How badly the readings fit even so. Far more than the number of gauges, 8, means a fault that the twin does not know.
    pub misfit: f64,
}

/// Finds out from readings what is wrong with a line that should make so many cars a day: tries every fault in every size on
/// the twin, and takes the one that comes closest.
pub fn diagnose(line: &Line, wanted: f64, seen: &Reading) -> Diagnosis {
    const SIZES: u32 = 60;
    /// A fault has to explain this much more than chance before we believe in it.
    const DOUBT: f64 = 16.0;
    let best = |fault: Fault| {
        let sizes = (1..=SIZES).map(|n| f64::from(n) / f64::from(SIZES));
        let tried = sizes.map(|size| (seen.misfit(&line.with(fault, size, wanted)), Some((fault, size))));
        tried.min_by(|a, b| a.0.total_cmp(&b.0)).expect("sizes")
    };
    let healthy = seen.misfit(&line.forecast(wanted));
    let mut tried = Fault::ALL.map(best);
    tried.sort_by(|a, b| a.0.total_cmp(&b.0));
    let [(misfit, fault), (next, _), ..] = tried;
    if healthy < misfit + DOUBT {
        return Diagnosis { fault: None, clearer: misfit + DOUBT - healthy, misfit: healthy };
    }
    Diagnosis { fault, clearer: next.min(healthy) - misfit, misfit }
}

/// How often things break, and how long they stay broken. All of it is assumed: nobody has run such a line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Trouble {
    /// Days between two faults of each kind, on average.
    pub every: f64,
    /// Hours until one is repaired, on average.
    pub repair: f64,
    /// The largest that a fault can be.
    pub worst: f64,
}

impl Default for Trouble {
    fn default() -> Self {
        Self { every: 30.0, repair: 8.0, worst: 0.6 }
    }
}

/// How the line did over many days.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Record {
    /// Cars that left on each day.
    pub days: Vec<f64>,
    /// Cars a day: on average, and on the worst day in twenty.
    pub average: f64,
    /// See above.
    pub bad_day: f64,
    /// Share of the time in which each station was the slowest, and slower than wanted, in the order of [`Station::ALL`]. The
    /// shelves may have made up for it.
    pub held_back: [f64; 4],
    /// The least that there was on the shelves, in cars.
    pub least: f64,
}

/// Runs the line day and night, for so many days, while things break. The arms build whatever is `wanted` a day, as long as there
/// are blocks on the shelves, and the mills fill these up again.
pub fn run(line: &Line, wanted: f64, trouble: &Trouble, days: usize, seed: u64) -> Record {
    const HOURS: f64 = 0.25;
    let (step, mut dice) = (HOURS / 24.0, Dice(seed));
    let mut broken: Vec<(Fault, f64, f64)> = Vec::new();
    let (mut shelf, mut least, mut held_back) = (line.shelves, line.shelves, [0.0; 4]);
    let mut record = Vec::with_capacity(days);
    let mut limits = line.limits();
    for _ in 0..days {
        let mut left = 0.0;
        for _ in 0..(1.0 / step) as usize {
            let before = broken.len();
            broken.retain_mut(|(_, _, hours)| {
                *hours -= HOURS;
                *hours > 0.0
            });
            let mut has_changed = broken.len() != before;
            for fault in Fault::ALL {
                if dice.share() < step / trouble.every {
                    let hours = -trouble.repair * dice.share().max(1e-12).ln();
                    broken.push((fault, trouble.worst * dice.share(), hours));
                    has_changed = true;
                }
            }
            if has_changed {
                limits = broken.iter().fold(*line, |line, (fault, size, _)| fault.on(&line, *size)).limits();
            }
            let made = limits[..3].iter().map(|limit| limit.1).fold(f64::INFINITY, f64::min);
            // Mills that are ahead stop when the shelves are full.
            let made = made.min(wanted + (line.shelves - shelf) / step);
            let built = wanted.min(limits[3].1).min(made + shelf / step);
            shelf += (made - built) * step;
            left += built * step;
            least = least.min(shelf);
            let slowest = (0..4).min_by(|a, b| limits[*a].1.total_cmp(&limits[*b].1)).expect("stations");
            if limits[slowest].1 < wanted {
                held_back[slowest] += step / days as f64;
            }
        }
        record.push(left);
    }
    let mut sorted = record.clone();
    sorted.sort_by(f64::total_cmp);
    let average = record.iter().sum::<f64>() / days as f64;
    Record { average, bad_day: sorted[days / 20], days: record, held_back, least }
}

/// Something that one could change about a line.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Change {
    /// What to do, in a few words.
    pub what: &'static str,
    /// What has to be shown before anyone builds it.
    pub first: &'static str,
    #[serde(skip)]
    apply: fn(&mut Line),
}

/// All that we know of. None is for free, and most have to be tried first.
pub const CHANGES: [Change; 9] = [
    Change {
        what: "Let the water flow one millimetre along the wall instead of ten",
        first: "A cooled test plate with channels of this size.",
        apply: |line| line.film[0] = line.film[0].min(1e-3),
    },
    Change {
        what: "Pump the water twice as fast",
        first: "The same plate, at four times the pressure loss.",
        apply: |line| line.film[1] = line.film[1].max(1.0),
    },
    Change {
        what: "Feed the gas at three bar instead of one",
        first: "A safety test: acetylene can explode at that pressure, unless it is thinned or kept in the narrowest of pipes.",
        apply: |line| line.gas = line.gas.max(3.0 * PRESSURE),
    },
    Change {
        what: "Use three places in 27 as gas pipes instead of one",
        first: "A drawing of the pipes. A sixth of the mills has to go, because gas also has to come back.",
        apply: |line| {
            if line.pipes < 3.0 {
                line.walls *= (PLACES as f64 - 6.0) / (PLACES as f64 - 2.0 * line.pipes);
                line.pipes = 3.0;
            }
        },
    },
    Change {
        what: "Let every tool act a thousand times a second",
        first: "Error rates of tools at that pace, in simulations and then on a scanning probe.",
        apply: |line| line.tools = line.tools.max(1e3),
    },
    Change {
        what: "Let every tool act ten thousand times a second",
        first: "The same again, and how much heat the bearings give off.",
        apply: |line| line.tools = line.tools.max(1e4),
    },
    Change {
        what: "Build a lighter car, of 420 kilograms",
        first: "Hollow blocks from a mill, and a frame that passes simulated crashes.",
        // Its blocks take up as much room as before, so tools have as much to do.
        apply: |line| {
            if line.car > 420.0 {
                line.solid *= 420.0 / line.car;
                line.car = 420.0;
            }
        },
    },
    Change {
        what: "Take old cars, and make only one block in fifty anew",
        first: "A block that is latched and released a thousand times, and checked every time.",
        apply: |line| line.renewed = line.renewed.min(0.02),
    },
    Change {
        what: "Put a second wall of mills behind the first",
        first: "Nothing new: it is the same again, at the same cost.",
        apply: |line| line.walls *= 2.0,
    },
];

/// Those that also help if every block is new.
pub fn without_old_cars() -> Vec<Change> {
    let renews = |change: &Change| {
        let mut line = Line::demo();
        (change.apply)(&mut line);
        line.renewed == 1.0
    };
    CHANGES.into_iter().filter(renews).collect()
}

/// A step of a plan.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Step {
    /// What held the line back before.
    pub station: Station,
    /// What to change.
    pub change: Change,
    /// Cars a day after that.
    pub cars: f64,
}

/// The shortest way that we find to so many cars a day: always the change that helps most now, or if none does alone, the pair that
/// does. Takes only `changes` that are allowed, each once, and ends early if none helps any more.
pub fn plan(line: &Line, wanted: f64, changes: &[Change]) -> Vec<Step> {
    let (mut line, mut steps) = (*line, Vec::new());
    let mut open: Vec<Change> = changes.to_vec();
    let with = |line: &Line, change: &Change| {
        let mut changed = *line;
        (change.apply)(&mut changed);
        changed
    };
    loop {
        let (station, cars) = line.bottleneck();
        if cars >= wanted || open.is_empty() {
            return steps;
        }
        let alone = |n: usize| with(&line, &open[n]).bottleneck().1;
        let in_pairs = |n: usize| {
            let first = with(&line, &open[n]);
            (0..open.len()).filter(|m| *m != n).map(|m| with(&first, &open[m]).bottleneck().1).fold(0.0, f64::max)
        };
        // What is good enough is good enough: then it is what lets the other stations breathe that counts.
        let worth = |n: usize| (alone(n).min(wanted), in_pairs(n).min(wanted));
        let best = (0..open.len())
            .max_by(|a, b| {
                let (a, b) = (worth(*a), worth(*b));
                a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
            })
            .expect("changes");
        if worth(best).0 <= cars * 1.001 && worth(best).1 <= cars * 1.001 {
            return steps;
        }
        let change = open.remove(best);
        line = with(&line, &change);
        steps.push(Step { station, change, cars: line.bottleneck().1 });
    }
}

/// Random numbers that are the same every time (SplitMix64).
struct Dice(u64);

impl Dice {
    /// Between 0 and 1.
    fn share(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    /// With a mean of 0 and a spread of 1.
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.share().max(1e-300), self.share());
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_in_the_film_makes_a_car_a_day() {
        let line = Line::demo();
        let (station, cars) = line.bottleneck();
        assert!((1.0..1.6).contains(&cars), "{cars} cars a day, because of {station:?}: {:?}", line.limits());
        let reading = line.forecast(1.0);
        assert!((reading.cars - 1.0).abs() < 1e-9);
        // The same as the narrator says.
        assert!((reading.water[0] - line.water[0] - crate::heat::warming_a_day()[0]).abs() < 1.0, "{reading:?}");
        assert!((reading.tools / mill::unhurried() - 1.0).abs() < 0.1, "{reading:?}");
        assert!((0.01..0.04).contains(&reading.scrap), "{reading:?}");
    }

    #[test]
    fn stations_only_get_worse_when_something_breaks() {
        let line = Line::demo();
        for fault in Fault::ALL {
            let cars = [0.0, 0.3, 0.6, 1.0].map(|size| fault.on(&line, size).bottleneck().1);
            assert!(cars.windows(2).all(|pair| pair[1] <= pair[0] * 1.0001), "{fault:?}: {cars:?}");
        }
    }

    /// With gauges that are a little off, and a fault of any size that matters.
    #[test]
    fn the_twin_finds_out_what_is_wrong() {
        let line = Line::demo();
        let (mut right, mut wrong) = (0, Vec::new());
        for (n, fault) in Fault::ALL.into_iter().enumerate() {
            for trial in 0..40 {
                let size = 0.2 + 0.7 * trial as f64 / 39.0;
                let seen = line.with(fault, size, 1.0).noisy(1000 * n as u64 + trial);
                let found = diagnose(&line, 1.0, &seen).fault;
                if found.is_some_and(|(it, about)| it == fault && (about - size).abs() < 0.15) {
                    right += 1;
                } else {
                    wrong.push((fault, size, found));
                }
            }
        }
        assert!(right >= 190, "{right} of 200: {wrong:?}");
    }

    #[test]
    fn it_does_not_cry_wolf() {
        let line = Line::demo();
        let alarms =
            (0..200).filter(|seed| diagnose(&line, 1.0, &line.forecast(1.0).noisy(*seed)).fault.is_some()).count();
        assert!(alarms <= 4, "{alarms} of 200");
    }

    #[test]
    fn nothing_is_lost_while_it_runs() {
        let calm = Trouble { every: 1e12, ..Trouble::default() };
        let record = run(&Line::demo(), 1.0, &calm, 30, 1);
        assert!((record.average - 1.0).abs() < 1e-6 && record.least > 1.4, "{record:?}");
        let rough = run(&Line::demo(), 1.0, &Trouble::default(), 365, 1);
        assert!((0.9..1.0).contains(&rough.average), "{}", rough.average);
        assert!(rough.bad_day <= rough.average);
        assert!((0.005..0.2).contains(&rough.held_back.iter().sum::<f64>()), "{:?}", rough.held_back);
    }

    #[test]
    fn plans_lead_to_a_car_an_hour_with_old_cars_and_without() {
        for changes in [CHANGES.to_vec(), without_old_cars()] {
            let steps = plan(&Line::demo(), 24.0, &changes);
            let last = steps.last().expect("steps");
            assert!(last.cars >= 24.0, "{steps:#?}");
            assert!(steps.windows(2).all(|pair| pair[1].cars >= pair[0].cars * 0.999), "{steps:#?}");
        }
        assert_eq!(without_old_cars().len(), CHANGES.len() - 1);
    }
}
