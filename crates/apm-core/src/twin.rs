//! A twin of the whole line: what it puts out, what holds it back, and what would change if one changed it.
//!
//! Every station follows from the physics in the other modules. [`Line::forecast`] says how it runs when all is well, or with a
//! [`Fault`]. [`run`] lets it run day and night while things break and get repaired. [`diagnose`] looks at readings and finds the
//! fault that explains them best, by trying every fault on the twin. [`Planner`] tries all changes on the twin that
//! we can think of, and finds the easiest way to as many cars as wanted.

mod changes;
pub mod day;
mod dice;
mod faults;
pub mod route;
pub mod shelves;
pub mod stack;
pub mod stock;
pub mod trip;
pub mod wear;
pub mod works;

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

pub use changes::{CHANGES, Change, Effort, Planner, Step};
use dice::Dice;
pub use faults::{Diagnosis, Fault, Record, Suspects, Trouble, run};

use crate::{
    Factory,
    heat::{FILM, Jacket},
    mill::{self, DAY, LONG_BELT, MAX_PAIRS},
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
    /// Seconds that the arms need for a car. Between cars, they even out the shelves: see [`shelves::evening_out`].
    pub arms: f64,
    /// Blocks on the shelves when they are full, in cars.
    pub shelves: f64,
    /// Gates behind every mill, each with a spare that hangs ready.
    pub gates: usize,
    /// Sets of pieces that can wait in front of every press.
    pub waiting: usize,
    /// Stray molecules that get into each mill in a second. Each one spoils a block.
    pub leak: f64,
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
pub const LOSS: f64 = 0.4;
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
    /// Stray molecules that get into a mill in a second.
    pub stray: f64,
}

impl Line {
    /// One wall with a waiting set in front of each press.
    pub fn demo() -> Self {
        Self {
            car: crate::plan::CAR,
            renewed: 1.0,
            solid: mill::FILLED,
            walls: 1.0,
            tools: 1.3 * mill::unhurried(),
            // Assumed thermal error per pair at room temperature. Feed errors enter separately.
            mistakes: 5.5e-9,
            heat: crate::energy::HEAT,
            // Warm water needs no chillers, only air to cool it again.
            water: [45.0, 75.0],
            film: FILM,
            gas: PRESSURE,
            pipes: 1.0,
            arms: Factory::stocked().stage(0).period,
            shelves: crate::store::CARS,
            gates: works::GATES,
            waiting: 1,
            // An assumption: nobody has built such a seal.
            leak: 0.05,
        }
    }

    /// Height and width of a back wall, m.
    fn wall() -> [f64; 2] {
        let [_, height, width] = Factory::demo().chamber;
        [height, width]
    }

    /// Leave one bay open for blocks coming back from an old car.
    fn spare(&self) -> f64 {
        (self.shelves - f64::from(self.renewed < 1.0)).max(0.0)
    }

    /// Shelf stock is in whole cars of blocks. The mill limit is in cars at the chosen renewal share.
    fn draw(&self, shelf: &mut f64, limits: &[(Station, f64); 4], wanted: f64, step: f64) -> [f64; 2] {
        let mills = limits[..3].iter().map(|limit| limit.1).fold(f64::INFINITY, f64::min);
        let scale = step * self.renewed;
        let built = wanted.min(limits[3].1).min(mills + *shelf / scale);
        let made = mills.min(built + (self.spare() - *shelf) / scale);
        *shelf = (*shelf + (made - built) * scale).clamp(0.0, self.spare());
        [built, made]
    }

    /// Kilograms of carbon that the mills have to lay for each car, if so much of it has to be thrown away.
    fn laid(&self, scrap: f64) -> f64 {
        self.car * self.renewed * crate::carbon::DIAMOND_C / (1.0 - scrap)
    }

    /// Share of the blocks that fail if the mills are at so many °C.
    fn scrap(&self, celsius: f64, rate: f64) -> f64 {
        let hotter = 1.0 / T_ROOM - 1.0 / (celsius + ZERO);
        let thermal = self.mistakes * (MARGIN / K_B * hotter).exp();
        let dirt = mill::SORTER.balance(mill::STAGES)[1];
        let empty = mill::empty_pocket(self.gas * (1.0 - LOSS), celsius + ZERO);
        let mistakes = 1.0 - (1.0 - thermal) * (1.0 - dirt) * (1.0 - empty);
        // A slow belt leaves a piece bare longer.
        let stray = self.leak * mill::seconds_per_block(rate);
        // As if every piece were either full or not there at all: those that are full fail most often, and hold the most.
        1.0 - mill::yield_after(MAX_PAIRS, mistakes.min(0.5)) * (-stray).exp()
    }

    /// By how much the water and the hottest mills get warmer than the water that comes, K, at so many kilograms a day.
    fn warmer(&self, kilograms: f64) -> [f64; 2] {
        let [height, width] = Self::wall();
        let flux = (self.heat - crate::energy::EXTERNAL) * kilograms / DAY / (height * width * self.walls);
        let [length, speed] = self.film;
        let jacket = Jacket { flux, length, speed, ..Jacket::behind([height, width], 0.0, DAY) };
        let spread = crate::heat::Manifold::behind(jacket, width).uneven();
        [jacket.warming(), jacket.warming() / (1.0 - spread).max(0.01) + jacket.film() + jacket.inside(LONG_BELT)]
    }

    /// Share of its pressure that the gas loses, at so many kilograms a day.
    fn loss(&self, kilograms: f64) -> f64 {
        let (wall, higher) = (Self::wall(), self.gas / PRESSURE);
        let molecules = supply::molecules(kilograms, DAY) / self.walls;
        let ribs = RIBS.loss(molecules / (wall[0] * wall[1])) / (higher * higher);
        let pipe = Pipe::one_in(PLACES as f64 / self.pipes);
        ribs + pipe.loss(molecules / mill::mills(wall)) / higher
    }

    /// How often tools act in a second, at so many kilograms a day.
    fn rate(&self, kilograms: f64) -> f64 {
        mill::tool_rate(Self::wall(), kilograms / self.solid, DAY) / self.walls
    }

    /// How much of the time the mills can work, if so many of their pieces fail: they wait for spares, and for each other.
    fn pace(&self, scrap: f64) -> f64 {
        works::share(scrap, self.gates, self.waiting)
    }

    /// Rate each active belt for a run with no pauses. Gate events reduce
    /// deliveries, never the peak heat or flow we design for. Assume the
    /// replacement mills share the wall and pay for their rejects too.
    fn output(&self, kg: f64) -> (f64, f64) {
        let hot = (self.water[0] + self.warmer(kg)[1]).min(self.water[1].min(trip::RUN));
        let rate = self.rate(kg);
        let mut scrap = self.scrap(hot, rate);
        // Extend mean exposure by the gate waits. Use the hot error law
        // even on the first pieces after a pause.
        for _ in 0..32 {
            let next = self.scrap(hot, rate * self.pace(scrap));
            if (next - scrap).abs() < 1e-12 {
                break;
            }
            scrap = next;
        }
        (kg * self.pace(scrap) / self.laid(scrap), scrap)
    }

    /// Instantaneous limits in kg C/day. The heat equation has a positive
    /// response, so continuous drive bounds every possible series of restarts.
    fn capacities(&self) -> [f64; 3] {
        let [height, width] = Self::wall();
        let suction = height * width * self.walls * DAY / crate::exhaust::mouths();
        let gas = (LOSS / self.loss(1.0)).min(suction);
        let cooling = (self.water[1].min(trip::RUN) - self.water[0]) / self.warmer(1.0)[1];
        [gas, self.tools / self.rate(1.0), cooling.max(0.0)]
    }

    /// Kilograms of feed per day, including production rejects.
    pub fn feed(&self, r: Reading) -> crate::carbon::Balance {
        crate::carbon::Balance::diamond(
            r.blocks * self.car * self.renewed / (1.0 - r.scrap),
            crate::carbon::Feed::Bought,
        )
    }

    fn arm_period(&self) -> f64 {
        self.arms * (1.0 + self.renewed * shelves::evening_out())
    }

    /// Cars a day at each station, if the others keep up.
    pub fn limits(&self) -> [(Station, f64); 4] {
        let [gas, mills, cooling] = self.capacities().map(|kg| self.output(kg).0);
        [
            (Station::Gas, gas),
            (Station::Mills, mills),
            (Station::Cooling, cooling),
            (Station::Arms, DAY / self.arm_period()),
        ]
    }

    /// The station that holds the line back, and the cars a day that it lets through.
    pub fn bottleneck(&self) -> (Station, f64) {
        self.limits().into_iter().min_by(|a, b| a.1.total_cmp(&b.1)).expect("there are stations")
    }

    /// What the gauges show when the line makes as many cars as it can, but no more than are `wanted` a day.
    pub fn forecast(&self, wanted: f64) -> Reading {
        let mut kilograms = self.capacities().into_iter().fold(f64::INFINITY, f64::min);
        let mut low = 0.0;
        if wanted <= 0.0 {
            kilograms = 0.0;
        } else if self.output(kilograms).0 > wanted {
            for _ in 0..44 {
                let kg = (low + kilograms) / 2.0;
                if self.output(kg).0 < wanted {
                    low = kg;
                } else {
                    kilograms = kg;
                }
            }
        }
        let (blocks, scrap) = if kilograms == 0.0 { (0.0, 0.0) } else { self.output(kilograms) };
        let hot = self.water[0] + self.warmer(kilograms)[1];
        Reading {
            cars: blocks.min(DAY / self.arm_period()),
            blocks,
            scrap,
            tools: self.rate(kilograms),
            water: [self.water[0] + self.warmer(kilograms)[0] * self.pace(scrap), hot],
            loss: self.loss(kilograms),
            arms: self.arm_period(),
            stray: self.leak,
        }
    }

    /// The same with a fault.
    pub fn with(&self, fault: Fault, size: f64, wanted: f64) -> Reading {
        let broken = fault.on(self, size);
        let [built, made] =
            self.draw(&mut self.spare(), &broken.limits(), wanted, 1.0 / (24 * day::READINGS) as f64);
        let mut actual = broken.forecast(made);
        actual.cars = built;
        actual
    }
}

impl Reading {
    /// How exact each gauge is: a share of what it shows, and what it is off by at least.
    const GAUGES: [(f64, f64); 9] = [
        (0.02, 0.01),
        (0.02, 0.01),
        (0.05, 0.002),
        (0.01, 0.5),
        (0.0, 0.3),
        (0.0, 0.5),
        (0.03, 0.005),
        (0.02, 0.1),
        (0.1, 0.01),
    ];

    fn all(&self) -> [f64; 9] {
        let [leaves, hottest] = self.water;
        [self.cars, self.blocks, self.scrap, self.tools, leaves, hottest, self.loss, self.arms, self.stray]
    }

    /// As real gauges would show it: a little off, differently for every `seed`.
    pub fn noisy(&self, seed: u64) -> Self {
        let mut dice = Dice(seed);
        let off = |(value, (share, least)): (f64, (f64, f64)), error: f64| {
            value + error * (share * value.abs()).max(least)
        };
        let shown: Vec<f64> =
            self.all().into_iter().zip(Self::GAUGES).map(|gauge| off(gauge, dice.normal())).collect();
        let [cars, blocks, scrap, tools, leaves, hottest, loss, arms, stray] = shown[..] else {
            unreachable!("nine gauges")
        };
        Self { cars, blocks, scrap, tools, water: [leaves, hottest], loss, arms, stray }
    }

    /// How badly another reading fits this one: the sum of squares, each in units of what the gauge may be off by.
    fn misfit(&self, other: &Self) -> f64 {
        let gauges = self.all().into_iter().zip(other.all()).zip(Self::GAUGES);
        gauges.map(|((a, b), (share, least))| ((a - b) / (share * b.abs()).max(least)).powi(2)).sum()
    }
}

/// What someone in the control room wants to know.
#[derive(Clone, Debug, Deserialize)]
pub struct Asked {
    /// Which of [`CHANGES`] have been made.
    pub changes: Vec<usize>,
    /// Cars a day that are wanted.
    pub wanted: f64,
    /// What is broken, and how badly.
    pub broken: Option<(Fault, f64)>,
    /// Gauges are off in another way for every one of these.
    pub seed: u64,
    /// Whether blocks of old cars may be used.
    pub old_cars: bool,
    /// How the mills are looked after.
    pub care: wear::Care,
    /// Hours until what broke at eight in the morning is repaired.
    pub repair: f64,
}

/// A car every thirty seconds, day and night: the pace of the arms.
const FULL_PACE: f64 = DAY / crate::factory::GARAGE_PERIOD;

/// What the twin has to say to that.
#[derive(Clone, Debug, Serialize)]
pub struct Answer {
    /// Cars a day that every station could do, if nothing were broken.
    pub limits: [(Station, f64); 4],
    /// Mill feed at the requested rate, kg/day.
    pub feed: crate::carbon::Balance,
    /// Thermal mistakes assumed per pair at room temperature.
    pub mistakes: f64,
    /// Reference dock with ordered stock on both sides.
    pub dock: [stock::Trial; 3],
    /// The slowest of them.
    pub slowest: Station,
    /// What the gauges ought to show, and what they do.
    pub should: Reading,
    /// See above.
    pub seen: Reading,
    /// What is wrong, by the readings alone.
    pub diagnosis: Diagnosis,
    /// A year in which things break: cars a day on average and on a bad day, and the fewest cars' worth of blocks on the shelves.
    pub year: [f64; 3],
    /// Share of the shelves that get no more blocks just before the mills are renewed, and days until it is one in a hundred.
    pub silent: [f64; 2],
    /// One car out of one car's worth of blocks, if all shelves are equally deep.
    pub order: shelves::Order,
    /// The way from the line in the film to what is wanted: which of [`CHANGES`], and the cars a day after each.
    pub way: Vec<(usize, f64)>,
    /// The day on which it broke, if anything is broken.
    pub day: Option<day::Day>,
    /// The mills that a car every thirty seconds would take, if there is any way to fit them in: for the car as it is, and for
    /// a light one.
    pub full: [Option<stack::Stack>; 2],
    /// All-new rear carrier bounds per day, seconds per stocked car and ceilings with pumps and three metres of plates.
    pub rear: [f64; 5],
}

/// Asks the twin.
pub fn ask(asked: &Asked) -> Answer {
    let mut line = Line::demo();
    asked.changes.iter().filter_map(|n| CHANGES.get(*n)).for_each(|change| (change.apply)(&mut line));
    let wanted = asked.wanted.clamp(1e-3, 1e5);
    let should = line.forecast(wanted);
    let now = asked.broken.map_or(should, |(fault, size)| line.with(fault, size.clamp(0.0, 1.0), wanted));
    let seen = now.noisy(asked.seed);
    let year = run(&line, wanted, &Trouble::default(), 365, 1);
    static PLANNER: LazyLock<Planner> = LazyLock::new(|| Planner::new(&Line::demo()));
    let suspects = Suspects::new(&line, wanted);
    let day = asked.broken.map(|(fault, size)| {
        let hours = [8.0, 8.0 + asked.repair.clamp(0.0, 16.0)];
        let incident = day::Incident { fault: (fault, size.clamp(0.0, 1.0)), hours };
        // It cannot be asked for more than it can do.
        day::day(&line, wanted.min(line.bottleneck().1), &incident, asked.seed)
    });
    let number = |step: &Step| {
        CHANGES.iter().position(|change| change.what == step.change.what).expect("it is one of them")
    };
    Answer {
        limits: line.limits(),
        dock: *stock::TRIALS,
        feed: line.feed(should),
        mistakes: line.mistakes,
        slowest: line.bottleneck().0,
        should,
        seen,
        diagnosis: suspects.diagnose(&seen),
        year: [year.average, year.bad_day, year.least],
        silent: [asked.care.worst(), asked.care.lasts(0.01)],
        order: shelves::order(crate::store::DEPTH),
        way: PLANNER.way(wanted, asked.old_cars).iter().map(|step| (number(step), step.cars)).collect(),
        day,
        rear: [
            Line { renewed: 1.0, ..line }.rear_limit(),
            Line { renewed: 1.0, ..line.lighter() }.rear_limit(),
            Line { renewed: 1.0, ..line }.arm_period(),
            Line { renewed: 1.0, ..line }.depth_limit(crate::store::DEEP),
            Line { renewed: 1.0, ..line.lighter() }.depth_limit(crate::store::DEEP),
        ],
        full: [line, line.lighter()].map(|line| Line { renewed: 1.0, ..line }.stack(FULL_PACE)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_in_the_film_makes_a_car_a_day_because_it_has_three_gates() {
        let line = Line::demo();
        let (station, cars) = line.bottleneck();
        assert!((1.0..1.3).contains(&cars), "{cars} cars a day, because of {station:?}: {:?}", line.limits());
        let (station, cars) = Line { gates: 1, ..line }.bottleneck();
        assert!(cars < 1.0, "{cars} with one gate, because of {station:?}");
        let reading = line.forecast(1.0);
        assert!((reading.cars - 1.0).abs() < 1e-9);
        // The same as the narrator says.
        println!("reading {reading:?} limits {:?}", line.limits());
        assert!(trip::BUBBLE.lifts(reading.water[1]) < trip::TOOTH);
        assert!((reading.tools / mill::unhurried() - 1.0).abs() < 0.1, "{reading:?}");
        assert!((0.01..0.04).contains(&reading.scrap), "{reading:?}");
    }

    #[test]
    fn waits_reduce_output_but_a_long_run_can_still_trip() {
        let line = Line::demo();
        let bare = Line { waiting: 0, ..line };
        let daily = line.forecast(1.0);
        let mean = line.rate(line.feed(daily).solid[0]);
        let unsafe_run = bare.peak(mean / bare.pace(daily.scrap));
        let safe = line.peak(daily.tools);
        println!("unbuffered {unsafe_run:?}, buffered {safe:?}, feed {:?}", line.feed(daily));
        assert!(unsafe_run.celsius > trip::RUN && bare.bottleneck().1 < 1.0);
        assert!(
            safe.celsius <= daily.water[1] + 1e-9
                && safe.celsius > line.water[0] + line.warmer(mean / line.rate(1.0))[1]
        );
        assert!(safe.duty > unsafe_run.duty && safe.duty < 1.0);
        let rated = line.forecast(f64::INFINITY);
        let peak = line.peak(rated.tools);
        let delivered = line.replay_capacity();
        assert!((delivered - rated.blocks).abs() < 0.01);
        println!("rated {peak:?} output {delivered} without buffer {}", bare.bottleneck().1);
        assert!(peak.celsius <= trip::RUN + 1e-9 && delivered >= 1.0);
        assert!(line.peak(rated.tools * 1.01).celsius > trip::RUN);
        assert!((line.peak(mean).celsius - line.water[0] - line.warmer(mean / line.rate(1.0))[1]).abs() < 1e-6);
    }

    /// The water has a little to spare, but not enough for half as much heat again.
    #[test]
    fn more_heat_means_hotter_water_or_fewer_cars() {
        let usual = Line::demo();
        let more = Line { heat: 1.5 * usual.heat, ..usual };
        let [cool, hot] = [usual, more].map(|line| line.forecast(0.8).water[0]);
        assert!(hot > cool && hot < 75.0, "{cool} and {hot} °C");
        let (station, cars) = more.bottleneck();
        assert!(station == Station::Cooling && cars < usual.bottleneck().1, "{cars} because of {station:?}");
        let faster = Line { film: [usual.film[0], 1.2 * usual.film[1]], ..more };
        assert!(faster.bottleneck().1 > cars);
    }

    /// What the list of gaps says about the vacuum: five molecules a second spoil one block in a hundred.
    #[test]
    fn a_small_leak_spoils_the_blocks() {
        let line = Line { mistakes: 0.0, tools: mill::unhurried(), ..Line::demo() };
        let [tight, some, open] =
            [0.0, 5.3, 1000.0].map(|leak| Line { leak, ..line }.scrap(50.0, mill::unhurried()));
        let alone = (some - tight) / (1.0 - tight);
        assert!((alone / 0.01 - 1.0).abs() < 0.1 && open > 0.8, "{some}, {open}");
        // Faster tools leave them bare for a shorter time.
        assert!(Line { leak: 100.0, tools: 1e4, ..line }.scrap(50.0, 1e4) < 0.03);
    }

    #[test]
    fn slow_belts_and_full_output_both_balance() {
        let line = Line::demo();
        for request in [0.001, 0.25, 1.0, FULL_PACE] {
            let r = line.forecast(request);
            assert!((r.blocks - request.min(line.bottleneck().1)).abs() < 1e-9);
            assert!(r.water[1] <= trip::RUN + 1e-9 && trip::BUBBLE.lifts(r.water[1]) < trip::TOOTH);
            let gross = r.tools / line.rate(1.0) * line.pace(r.scrap);
            assert!((gross * (1.0 - r.scrap) - r.blocks * line.car * crate::carbon::DIAMOND_C).abs() < 1e-7);
        }
    }

    /// Making the changes that the twin has proposed leads to what it has promised.
    #[test]
    fn the_control_room_keeps_its_promises() {
        let care = wear::Care { spares: 0, renewed: 7.0 };
        let asked =
            Asked { changes: vec![], wanted: 24.0, broken: None, seed: 1, old_cars: false, care, repair: 6.0 };
        let way = ask(&asked).way;
        let changes = way.iter().map(|(n, _)| *n).collect();
        let answer = ask(&Asked { changes, broken: Some((Fault::Water, 0.5)), ..asked });
        let day = answer.day.as_ref().expect("something broke");
        assert!(day.found.is_some_and(|hour| (8.0..9.0).contains(&hour)), "{day:?}");

        let slowest = answer.limits.iter().map(|limit| limit.1).fold(f64::INFINITY, f64::min);
        assert!((slowest / way.last().expect("steps").1 - 1.0).abs() < 1e-6, "{slowest}: {way:?}");
        assert!((answer.should.cars - 24.0).abs() < 1e-6, "{answer:?}");
        assert_eq!(answer.diagnosis.fault.map(|(fault, _)| fault), Some(Fault::Water), "{answer:?}");
    }
}
