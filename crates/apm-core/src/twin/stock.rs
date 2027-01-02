//! A day at the dock, car by car: old ones come in, new ones leave, shelves empty and fill, and carbon goes round.

use std::collections::VecDeque;

use serde::Serialize;

use super::Line;
use crate::{
    body::{CAR, PARTS, SHELL},
    carbon::{Balance, DIAMOND_C, Feed, HYDROGEN},
    mill::DAY,
    recycle::{OVEN, Recycler, burns},
    store::CARS,
};

/// Trial packing of crushed grains on porous trays. Leave half the oven free for flow.
const PACKING: f64 = 0.25;
/// Maximum grain diameter, m.
const THICK: f64 = 0.3e-6;

/// How long the oven takes for a grain, days: it burns from all sides.
pub fn in_oven() -> f64 {
    THICK / (2.0 * burns(OVEN)) / DAY
}

/// Tray volume for the grains in flight, m³.
pub fn oven_holds(cars: f64, bad: f64) -> f64 {
    let blocks = CAR / (PACKING * crate::heat::DIAMOND_DENSITY);
    cars * bad * blocks * in_oven()
}

/// Cars of blocks that fit on separate trays. Keep half the hot volume clear for oxygen.
pub fn capacity() -> f64 {
    let [_, h, w] = crate::Factory::demo().chamber;
    0.5 * h * w * crate::recycle::DEPTH * PACKING * crate::heat::DIAMOND_DENSITY / CAR
}

/// A dock for whole bodies and parts of the same model.
#[derive(Clone, Copy, Debug)]
pub struct Dock {
    /// Days from one car to the next, if every part is ready. In the last scene of the film it takes 140 seconds.
    pub turn: f64,
    /// Matching spares at the start, in complete sets. There has to be room for an old car besides: see [`CARS`].
    pub stock: f64,
    /// What passes inspection and how much carbon returns.
    pub recycler: Recycler,
}

/// Where all the carbon is, in cars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Carbon {
    /// On the shelves, in the oven, and as gas that came from there.
    pub shelves: f64,
    /// See above.
    pub oven: f64,
    /// Rejects on cold trays waiting for room.
    pub queued: f64,
    /// Burned and awaiting conversion.
    pub processing: f64,
    /// Sorted feed.
    pub gas: f64,
    /// That has come as old cars, and as gas from outside.
    pub old: f64,
    /// See above.
    pub bought: f64,
    /// That has left as new cars, and that is lost.
    pub new: f64,
    /// See above.
    pub lost: f64,
}

/// One cold rack with as much room as one order, besides the two working rows.
pub const COLD: f64 = CARS - 1.0;

/// Why the next order cannot start on time.
#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub enum Stop {
    /// No more room for rejects.
    Trays,
    /// The matching spare is still on its way.
    Part(usize, usize, crate::MaterialId),
}

/// What has happened after a while.
#[derive(Clone, Debug, Serialize)]
pub struct Shift {
    /// Days until the first car had to wait for blocks, if any had to.
    pub waited: Option<f64>,
    /// Cause of the first wait.
    pub stop: Option<Stop>,
    /// Largest cold queue in car equivalents.
    pub peak_queue: f64,
    /// Rack, slot, material and days to replace the missing wheel.
    pub repair: Option<(usize, usize, crate::MaterialId, f64)>,
    /// Where the carbon is at the end.
    pub carbon: Carbon,
    /// All gas flows through this side, kg, including work in progress.
    pub gases: Balance,
    /// Cars that left in each hour.
    pub hours: Vec<f64>,
}

/// The dock at some moment.
struct Moment {
    /// Days since the start.
    now: f64,
    carbon: Carbon,
    laid: f64,
    converted: f64,
    /// When something will be ready in the oven, and how much.
    oven: VecDeque<(f64, f64)>,
    /// Separate conversion vessel with the same batch capacity and cycle as
    /// the oven. This is a design target, not a measured synthesis time.
    converting: VecDeque<(f64, f64)>,
    peak: f64,
    recycler: Recycler,
}

impl Moment {
    fn pass(&mut self, end: f64) {
        while let Some((done, share)) = self.oven.pop_front_if(|(done, _)| *done <= end) {
            self.convert(done);
            self.now = done;
            self.carbon.oven -= share;
            self.carbon.processing += share;
            debug_assert!(self.carbon.processing <= capacity() + 1e-10);
            self.converting.push_back((done + in_oven(), share));
            self.burn(0.0);
        }
        self.convert(end);
        self.now = end;
    }

    fn convert(&mut self, end: f64) {
        while let Some((_, share)) = self.converting.pop_front_if(|(done, _)| *done <= end) {
            self.carbon.processing -= share;
            self.converted += share;
            let b = Balance::diamond(share * CAR, Feed::Salvage(self.recycler.recovered));
            let recovered = b.recovered / (CAR * DIAMOND_C);
            self.carbon.gas += recovered;
            self.carbon.lost += share - recovered;
        }
    }

    fn burn(&mut self, bad: f64) {
        self.carbon.queued += bad;
        let admitted = self.carbon.queued.min(capacity() - self.carbon.oven);
        if admitted > 1e-14 {
            self.carbon.queued -= admitted;
            self.carbon.oven += admitted;
            self.oven.push_back((self.now + in_oven(), admitted));
        }
        self.peak = self.peak.max(self.carbon.queued);
    }

    // Draw feed at the start of the interval. Count finished work in the
    // shelf and its supply lane. A spare can only be picked after transit.
    fn make(&mut self, made: f64, scrap: f64, end: f64) {
        let laid = made / (1.0 - scrap);
        self.laid += laid;
        let own = laid.min(self.carbon.gas);
        self.carbon.gas -= own;
        let b = Balance::diamond(laid - own, Feed::Bought);
        let per_car = DIAMOND_C * (1.0 + HYDROGEN);
        self.carbon.bought += b.raw / per_car;
        self.carbon.lost += b.purge / per_car;
        self.pass(end);
        self.carbon.shelves += made;
        self.burn(laid - made);
    }
}

#[derive(Clone, Copy)]
struct Part {
    slot: usize,
    kind: crate::MaterialId,
    mass: f64,
}

/// One matching rack position for each part and one for an entire body.
/// The component shops share the wall in order of request.
fn order() -> Vec<Part> {
    let mut row = Vec::new();
    for p in PARTS {
        for _ in 0..p.count {
            row.push(Part { slot: row.len(), kind: p.kind, mass: (p.kg / p.count as f64 + p.hardware()) / CAR });
        }
    }
    row.push(Part { slot: row.len(), kind: crate::MaterialId::Frame, mass: SHELL / CAR });
    row
}

struct Rack {
    free: f64,
    spares: Vec<(crate::MaterialId, f64)>,
}

impl Rack {
    fn new(row: &[Part], stock: f64) -> Self {
        Self {
            free: 0.0,
            spares: row
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let stocked = (i as f64) < stock * row.len() as f64;
                    (p.kind, if stocked { 0.0 } else { f64::INFINITY })
                })
                .collect(),
        }
    }

    fn available(&self, i: usize, part: Part, now: f64) -> bool {
        let (kind, ready) = self.spares[i];
        kind == part.kind && ready <= now
    }

    fn take(&mut self, i: usize, part: Part, now: f64, rate: f64, travel: f64) -> f64 {
        debug_assert!(self.available(i, part, now));
        self.free = self.free.max(now) + part.mass / rate;
        self.spares[i].1 = self.free + travel;
        self.spares[i].1 - now
    }
}

impl Dock {
    /// Each side runs the scene clock from −0.64 to 1.70 and back.
    /// apm-scene/src/factory.rs, SWING. The other side is half a turn behind.
    pub fn at_period(seconds: f64) -> Self {
        Self { turn: 2.0 * (1.70 + 0.64) * seconds / DAY, stock: CARS - 1.0, recycler: Recycler::default() }
    }

    /// One side on the film clock.
    pub fn demo() -> Self {
        Self::at_period(crate::factory::GARAGE_PERIOD)
    }

    /// Stop taking orders at the first delay. Finish work already ordered
    /// up to the requested horizon. The wall refills one matching spare at a time.
    pub fn run(&self, line: &Line, days: f64) -> Shift {
        assert!(self.turn > 0.0 && days.is_finite() && days >= 0.0);
        let running = line.forecast(f64::INFINITY);
        let rate = running.blocks * line.renewed;
        let rows = [order()];
        let mut racks = [Rack::new(&rows[0], self.stock)];
        // The three presses take 3, 9 and 27 mill periods. Allow a full
        // stocked arm period for the indexed belt to travel one row.
        let pressing = (1..=super::works::STAGES).map(|n| 3u32.pow(n)).sum::<u32>();
        let travel = (f64::from(pressing) * crate::mill::seconds_per_block(running.tools) + line.arms) / DAY;
        let initial: f64 = rows
            .iter()
            .zip(&racks)
            .flat_map(|(row, r)| row.iter().zip(&r.spares))
            .filter(|(_, (_, ready))| ready.is_finite())
            .map(|(p, _)| p.mass)
            .sum();
        let mut at = Moment {
            now: 0.0,
            laid: 0.0,
            converted: 0.0,
            carbon: Carbon { shelves: initial, ..Carbon::default() },
            oven: VecDeque::new(),
            converting: VecDeque::new(),
            peak: 0.0,
            recycler: self.recycler,
        };
        let mut hours = vec![0.0; (days * 24.0).ceil() as usize];
        let (mut waited, mut stop, mut repair) = (None, None, None);
        let mut turn = 0;
        let advance = |at: &mut Moment, racks: &[Rack], end: f64| {
            let work: f64 = racks.iter().map(|r| (end.min(r.free) - at.now).max(0.0) * rate).sum();
            at.make(work, running.scrap, end);
        };
        // Destructive first trial with one missing wheel. All subsequent
        // rejections are whole objects, staggered over a wear cycle.
        while (turn + 1) as f64 * self.turn <= days {
            advance(&mut at, &racks, (turn as f64 + 0.5) * self.turn);
            let mut holes = Vec::new();
            let mut bad = 0.0;
            for (h, row) in rows.iter().enumerate() {
                for (i, &part) in row.iter().enumerate().rev() {
                    let body = i + 1 == row.len();
                    let loss = 1. - if body { self.recycler.bodies } else { self.recycler.parts };
                    let phase = if body { turn } else { turn + part.slot } as f64;
                    let worn = ((phase + 1.0) * loss).floor() > (phase * loss).floor();
                    if worn || (turn == 0 && h == 0 && i == 0) {
                        holes.push((h, i, part));
                        bad += part.mass;
                    }
                }
            }
            // Reserve room for this load and the mill scrap for every job in flight.
            // No off-site dump when the trays fill.
            let committed: f64 = racks.iter().map(|r| (r.free - at.now).max(0.0) * rate).sum();
            let reserve = (bad + committed) * running.scrap / (1.0 - running.scrap);
            if at.carbon.queued + bad + reserve > COLD + capacity() - at.carbon.oven {
                stop = Some(Stop::Trays);
            } else {
                at.carbon.old += 1.0;
                at.carbon.shelves += 1.0 - bad;
                at.burn(bad);
                // Hold the return in its row until the whole order is ready.
                // Check the holes in delivery order before releasing any spares.
                if let Some(&(h, _, part)) =
                    holes.iter().rev().find(|&&(h, i, p)| !racks[h].available(i, p, at.now))
                {
                    stop = Some(Stop::Part(h, part.slot, part.kind));
                }
            }
            if stop.is_some() {
                waited = Some(at.now);
                break;
            }
            for (h, i, part) in holes.into_iter().rev() {
                let delay = racks[h].take(i, part, at.now, rate, travel);
                if h == 0 && i == 0 && turn == 0 {
                    repair = Some((h, part.slot, part.kind, delay));
                }
            }
            at.carbon.shelves -= 1.0;
            turn += 1;
            advance(&mut at, &racks, turn as f64 * self.turn);
            at.carbon.new += 1.0;
            let hour = ((at.now * 24.0) as usize).min(hours.len() - 1);
            hours[hour] += 1.0;
        }
        advance(&mut at, &racks, days);
        let carbon = at.carbon;
        let gases = Balance::dock(
            CAR * at.laid,
            CAR * (at.converted + carbon.processing),
            CAR * DIAMOND_C * carbon.bought,
            CAR * DIAMOND_C * at.converted * self.recycler.recovered,
        );
        Shift { waited, stop, repair, peak_queue: at.peak, carbon, gases, hours }
    }
}

/// One reference wall on each side. Stop at the first missed turn or
/// after two full wear cycles, whichever comes first.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Trial {
    /// Period of one side, seconds.
    pub seconds: f64,
    /// Cars completed before the first wait.
    pub cars: usize,
    /// Hours from the first return to the first delay.
    pub hours: Option<f64>,
    /// Largest cold queue, in car equivalents.
    pub cold: f64,
    /// Rack, slot, material and minutes until restocked.
    pub repair: (usize, usize, crate::MaterialId, f64),
}

/// Reference trials at the film and loaded arm speeds, then one turn a day.
pub static TRIALS: std::sync::LazyLock<[Trial; 3]> = std::sync::LazyLock::new(|| {
    let line = Line::demo();
    let stocked = Dock::at_period(line.arms);
    [Dock::demo(), stocked, Dock { turn: 1.0, ..stocked }].map(|dock| {
        let cycles = (2. / (1. - dock.recycler.parts.max(dock.recycler.bodies))).round();
        let shift = dock.run(&line, dock.turn * cycles);
        let (h, s, m, days) = shift.repair.expect("test return lacks a part");
        Trial {
            seconds: dock.turn * DAY,
            cars: shift.carbon.new as usize,
            hours: shift.waited.map(|t| t * 24.0),
            cold: shift.peak_queue,
            repair: (h, s, m, days * DAY / 60.0),
        }
    })
});

impl Carbon {
    /// What has come in, less what is still there or has left, if there was so much to begin with. It has to be 0.
    pub fn missing(&self, before: f64) -> f64 {
        before + self.old + self.bought
            - self.shelves
            - self.queued
            - self.processing
            - self.oven
            - self.gas
            - self.new
            - self.lost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spares_must_match_and_cannot_be_used_in_transit() {
        let row = &order();
        assert!((row.iter().map(|p| p.mass).sum::<f64>() - 1.).abs() < 1e-12);
        let mut rack = Rack::new(row, 1.0);
        let wrong = row.iter().find(|p| p.kind != row[0].kind).unwrap();
        assert!(!rack.available(0, *wrong, 0.0));
        let arrival = rack.take(0, row[0], 0.0, 1.0, 1.0);
        assert!(!rack.available(0, row[0], 1.0));
        assert!(rack.available(0, row[0], arrival));
    }

    #[test]
    fn losing_the_body_consumes_one_whole_matching_spare() {
        let mut dock = Dock::demo();
        dock.recycler.bodies = 0.;
        dock.recycler.parts = 1.;
        let first = dock.run(&Line::demo(), dock.turn);
        let wheel = order()[0].mass;
        let discarded = first.carbon.oven + first.carbon.queued;
        let made = first.carbon.shelves - dock.stock + wheel + SHELL / CAR;
        let scrap = Line::demo().forecast(f64::INFINITY).scrap;
        assert!((discarded - wheel - SHELL / CAR - made * scrap / (1. - scrap)).abs() < 1e-10);
        let next = dock.run(&Line::demo(), 2. * dock.turn);
        assert!(matches!(next.stop,Some(Stop::Part(_,slot,_)) if slot+1==order().len()));
    }

    #[test]
    fn ordered_returns_and_bounded_trays() {
        let line = Line::demo();
        let film = Dock::demo();
        let stocked = Dock::at_period(line.arms);
        for dock in [film, stocked, Dock { turn: 1.0, ..stocked }] {
            let shift = dock.run(&line, dock.turn * 100.0);
            println!(
                "period {} first wait {:?} stop {:?} repair {:?} max cold {} {:?}",
                dock.turn * DAY,
                shift.waited.map(|t| t * 24.0),
                shift.stop,
                shift.repair,
                shift.peak_queue,
                shift.carbon
            );
            assert!(shift.peak_queue <= COLD && shift.carbon.oven <= capacity() + 1e-10);
            assert!(shift.carbon.shelves <= CARS + 1e-10);
            assert!(shift.carbon.missing(dock.stock).abs() < 1e-9);
            // Weigh all external streams plus inventory. Processing gas is
            // already in the CO₂ output. The tank contains sorted acetylene.
            use crate::carbon::{DIOXIDE, OXYGEN};
            let c = shift.carbon;
            let b = shift.gases;
            let blocks = CAR * (dock.stock + c.old - c.new - c.shelves - c.oven - c.queued);
            let feed_c = CAR * DIAMOND_C * (c.bought - c.gas) - b.purge / (1.0 + HYDROGEN);
            let water = b.water[0] - b.water[1];
            let water_h = water * HYDROGEN / (HYDROGEN + OXYGEN / 4.0);
            let co2_c = (b.dioxide[0] - b.dioxide[1]) / DIOXIDE;
            let missing = [
                blocks * DIAMOND_C + feed_c + co2_c,
                blocks * (1.0 - DIAMOND_C) + feed_c * HYDROGEN + water_h - b.hydrogen,
                b.oxygen[0] - b.oxygen[1] + water - water_h + co2_c * OXYGEN,
            ];
            assert!(missing.iter().all(|kg| kg.abs() < 1e-6), "{missing:?}");
            assert!(
                (b.delivered - b.solid[0] * (1.0 + HYDROGEN) - CAR * DIAMOND_C * (1.0 + HYDROGEN) * c.gas).abs()
                    < 1e-6
            );
            assert_eq!(shift.waited.is_none(), dock.turn == 1.0);
        }
        // A faster exchange than the dock permits isolates shelf depletion.
        for seconds in [crate::factory::GARAGE_PERIOD, line.arms] {
            let dock = Dock { turn: seconds / DAY, ..film };
            let shift = dock.run(&line, dock.turn * 100.0);
            println!(
                "shelf only {seconds} s: {} turns {:?} h {:?}",
                shift.carbon.new,
                shift.waited.map(|t| t * 24.0),
                shift.stop
            );
            assert!(shift.waited.is_some() && shift.peak_queue <= COLD);
        }
        let overloaded = Dock { recycler: Recycler { bodies: 0., parts: 0., ..film.recycler }, ..film }
            .run(&line, 3.0 * film.turn);
        assert_eq!(overloaded.stop, Some(Stop::Trays));
        assert!(overloaded.peak_queue <= COLD);
        let early = film.run(&line, in_oven());
        assert!(early.carbon.oven > 0.0 && early.carbon.gas == 0.0);
        let converting = film.run(&line, in_oven() + film.turn);
        assert!(converting.carbon.processing > 0.0 && converting.carbon.gas == 0.0);
        let single = Dock { recycler: Recycler { bodies: 1., parts: 1., ..film.recycler }, ..film };
        let shift = single.run(&line, film.turn * 4.0);
        assert!(shift.waited.is_none() && shift.repair.is_some());
        let empty = Dock { stock: 0.0, ..single }.run(&line, film.turn);
        assert!(matches!(empty.stop,Some(Stop::Part(h,..)) if h==0));
        assert_eq!(empty.carbon.new, 0.0);
    }
}
