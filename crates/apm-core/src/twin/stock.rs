//! A day at the dock, car by car: old ones come in, new ones leave, shelves empty and fill, and carbon goes round.

use std::collections::VecDeque;

use serde::Serialize;

use super::Line;
use crate::{
    mill::{DAY, FILLED},
    plan::CAR,
    recycle::{OVEN, Recycler, burns},
    store::CARS,
};

/// How thick the blocks are that go into the oven, m.
const THICK: f64 = 0.3e-6;

/// How long the oven takes for a block, days: it burns from all sides.
pub fn in_oven() -> f64 {
    THICK / (2.0 * burns(OVEN)) / DAY
}

/// Room that the blocks in the oven take up, m³, if so many old cars a day are taken apart and so much of each is `bad`. Blocks are
/// mostly hollow, and keep their size until they burn.
pub fn oven_holds(cars: f64, bad: f64) -> f64 {
    let blocks = CAR / (FILLED * crate::heat::DIAMOND_DENSITY);
    cars * bad * blocks * in_oven()
}

/// Cars of blocks that fit on separate trays. Keep half the hot volume clear for oxygen.
pub fn capacity() -> f64 {
    let [_, h, w] = crate::Factory::demo().chamber;
    0.5 * h * w * crate::recycle::DEPTH * FILLED * crate::heat::DIAMOND_DENSITY / CAR
}

/// A machine that takes one car apart, and then builds another out of its blocks.
#[derive(Clone, Copy, Debug)]
pub struct Dock {
    /// Days from one car to the next, if no block is missing. In the last scene of the film it takes 140 seconds.
    pub turn: f64,
    /// Blocks to spare on the shelves at the start, in cars. There has to be room for an old car besides: see [`CARS`].
    pub stock: f64,
    /// What becomes of the blocks of old cars.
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
    /// See above.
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

/// What has happened after a while.
#[derive(Clone, Debug, Serialize)]
pub struct Shift {
    /// Days until the first car had to wait for blocks, if any had to.
    pub waited: Option<f64>,
    /// Where the carbon is at the end.
    pub carbon: Carbon,
    /// Cars that left in each hour.
    pub hours: Vec<f64>,
}

/// The dock at some moment.
struct Moment {
    /// Days since the start.
    now: f64,
    carbon: Carbon,
    /// When something will be ready in the oven, and how much.
    oven: VecDeque<(f64, f64)>,
    /// What the mills can make in a day, in cars, and the share of what they lay that fails and goes into the oven, too.
    making: f64,
    scrap: f64,
    recovered: f64,
}

impl Moment {
    /// Lets the oven and the mills work for so many `days`. Mills use gas from the oven first, and stop when so many cars' worth
    /// of blocks is on the shelves.
    fn pass(&mut self, days: f64, room: f64) {
        let end = self.now + days;
        let mut rejects = 0.0;
        while self.now < end {
            let until = self.oven.front().map_or(end, |(done, _)| end.min(*done));
            let made = (self.making * (until - self.now)).min((room - self.carbon.shelves).max(0.0));
            let laid = made / (1.0 - self.scrap);
            let own = laid.min(self.carbon.gas);
            self.carbon.gas -= own;
            self.carbon.bought += laid - own;
            self.carbon.shelves += made;
            // Collect mill scrap on one tray per dock interval.
            rejects += laid - made;
            self.now = until;
            while let Some((_, share)) = self.oven.pop_front_if(|(done, _)| *done <= until) {
                self.carbon.oven -= share;
                self.carbon.gas += share * self.recovered;
                self.carbon.lost += share * (1.0 - self.recovered);
            }
            self.burn(0.0);
        }
        self.burn(rejects);
    }

    /// Takes an old car apart: so much of it is `bad`.
    fn take_apart(&mut self, bad: f64) {
        self.carbon.old += 1.0;
        self.carbon.shelves += 1.0 - bad;
        debug_assert!(self.carbon.shelves <= CARS + 1e-9, "blocks without a place");
        self.burn(bad);
    }

    /// Puts something into the oven.
    fn burn(&mut self, bad: f64) {
        self.carbon.queued += bad;
        let admitted = self.carbon.queued.min(capacity() - self.carbon.oven);
        if admitted > 1e-14 {
            self.carbon.queued -= admitted;
            self.carbon.oven += admitted;
            self.oven.push_back((self.now + in_oven(), admitted));
        }
    }

    /// Days until the shelves hold a whole car.
    fn wait(&self) -> f64 {
        (1.0 - self.carbon.shelves).max(0.0) / self.making * (1.0 + 1e-9)
    }
}

impl Dock {
    /// The one at the end of the film. Its shelves are as full as they can be with room for the next old car.
    pub fn demo() -> Self {
        Self { turn: 140.4 / DAY, stock: CARS - 1.0, recycler: Recycler::default() }
    }

    /// Runs for so many `days`, with the mills of `line` behind the shelves.
    pub fn run(&self, line: &Line, days: f64) -> Shift {
        let running = line.forecast(f64::INFINITY);
        let making = running.blocks * line.renewed;
        let mut at = Moment {
            now: 0.0,
            carbon: Carbon { shelves: self.stock, ..Carbon::default() },
            oven: VecDeque::new(),
            making,
            scrap: running.scrap,
            recovered: self.recycler.recovered,
        };
        let (mut waited, mut hours) = (None, vec![0.0; (days * 24.0).ceil() as usize]);
        while at.now + self.turn <= days {
            // Mills leave room for the old car that comes next.
            at.pass(0.5 * self.turn, CARS - 1.0);
            at.take_apart(1.0 - self.recycler.reuse);
            // A new one can only begin if all of its blocks are there.
            let wait = at.wait();
            if wait > 0.0 {
                waited = waited.or(Some(at.now));
            }
            if at.now + wait + 0.5 * self.turn > days {
                break;
            }
            at.pass(wait, CARS);
            at.carbon.shelves -= 1.0;
            at.pass(0.5 * self.turn, CARS - 1.0);
            at.carbon.new += 1.0;
            let hour = ((at.now * 24.0) as usize).min(hours.len() - 1);
            hours[hour] += 1.0;
        }
        at.pass(days - at.now, if at.carbon.old > at.carbon.new { CARS } else { CARS - 1.0 });
        Shift { waited, carbon: at.carbon, hours }
    }
}

impl Carbon {
    /// What has come in, less what is still there or has left, if there was so much to begin with. It has to be 0.
    pub fn missing(&self, before: f64) -> f64 {
        before + self.old + self.bought - self.shelves - self.queued - self.oven - self.gas - self.new - self.lost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The last scene of the film for a day: as the narrator says, it lives off its stock for two hours, and then off what the mills
    /// make.
    #[test]
    fn the_last_scene_cannot_go_on_for_a_day() {
        let (dock, line) = (Dock::demo(), Line::demo());
        let shift = dock.run(&line, 1.0);
        assert!(shift.carbon.missing(dock.stock).abs() < 1e-9, "{:?}", shift.carbon);
        let hours = shift.waited.expect("it runs out") * 24.0;
        assert!((1.8..2.4).contains(&hours), "{hours} hours");
        assert!(shift.hours[0] > 24.0, "{:?}", shift.hours);
        // After that, for every car the mills have to make what the oven took.
        let (cars, mills) = (shift.hours[12..].iter().sum::<f64>() * 2.0, line.bottleneck().1);
        println!("spare exhausted after {hours} h, midnight {:?}", shift.carbon);
        assert!((cars / (mills / 0.02) - 1.0).abs() < 0.15, "{cars} cars a day, with mills for {mills}");
    }

    /// The oven is ten centimetres deep behind the whole wall. It has to be nearly empty, so that oxygen gets to every block.
    #[test]
    fn the_oven_keeps_up_with_the_mills_but_not_with_the_last_scene() {
        let share = |cars: f64| cars * (1.0 - Recycler::default().reuse) * in_oven() / capacity();
        assert!(share(50.0) < 1.0 && share(1.0 / Dock::demo().turn) > 1.0);
        let dock = Dock::demo();
        let shift = dock.run(&Line::demo(), in_oven());
        println!("dock at one residence time {:?}, capacity {}", shift.carbon, capacity());
        assert!(shift.carbon.queued > 0.0 && shift.carbon.oven <= capacity());
        assert_eq!(shift.carbon.gas + shift.carbon.lost, 0.0);
        // Only outside gas feeds the mills before any batch can finish.
        let made = shift.carbon.shelves + shift.carbon.new - dock.stock - shift.carbon.old * dock.recycler.reuse;
        assert!((shift.carbon.bought * (1.0 - Line::demo().forecast(f64::INFINITY).scrap) - made).abs() < 1e-10);
        let after = dock.run(&Line::demo(), in_oven() + dock.turn);
        assert!(after.carbon.lost > 0.0);
        assert!(after.carbon.missing(dock.stock).abs() < 1e-9);
        assert!(shift.carbon.missing(dock.stock).abs() < 1e-9);
    }

    #[test]
    fn if_no_block_fails_nothing_is_ever_missing() {
        let dock = Dock { recycler: Recycler { reuse: 1.0, recovered: 0.9 }, ..Dock::demo() };
        let shift = dock.run(&Line::demo(), 1.0);
        assert_eq!(shift.waited, None);
        assert!((shift.carbon.new - 615.0).abs() < 2.0, "{:?}", shift.carbon);
    }
}
