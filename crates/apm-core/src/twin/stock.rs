//! A day at the dock, car by car: old ones come in, new ones leave, shelves empty and fill, and carbon goes round.

use std::collections::VecDeque;

use serde::Serialize;

use super::{Line, Station};
use crate::recycle::Recycler;

/// How long the oven takes for a block, days. It is 0.3 micrometres thick, and loses ten nanometres an hour on each side. That
/// was measured on diamond in hydrogen plasma, as anything between 3 and 100.
pub const IN_OVEN: f64 = 0.3e-6 / (2.0 * 10e-9) / 24.0;

/// A machine that takes one car apart, and then builds another out of its blocks.
#[derive(Clone, Copy, Debug)]
pub struct Dock {
    /// Days from one car to the next, if no block is missing. In the last scene of the film it takes 140 seconds.
    pub turn: f64,
    /// Blocks on the shelves at the start, in cars.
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
    /// What the mills can make in a day, in cars.
    making: f64,
    /// The most that fits on the shelves.
    room: f64,
    recovered: f64,
}

impl Moment {
    /// Lets the oven and the mills work for so many `days`. Mills use gas from the oven first, and stop when the shelves are full.
    fn pass(&mut self, days: f64) {
        self.now += days;
        while let Some((_, share)) = self.oven.pop_front_if(|(done, _)| *done <= self.now) {
            self.carbon.oven -= share;
            self.carbon.gas += share * self.recovered;
            self.carbon.lost += share * (1.0 - self.recovered);
        }
        let made = (self.making * days).min((self.room - self.carbon.shelves).max(0.0));
        let own = made.min(self.carbon.gas);
        self.carbon.gas -= own;
        self.carbon.bought += made - own;
        self.carbon.shelves += made;
    }

    /// Takes an old car apart: so much of it is `bad`.
    fn take_apart(&mut self, bad: f64) {
        self.carbon.old += 1.0;
        self.carbon.shelves += 1.0 - bad;
        self.carbon.oven += bad;
        self.oven.push_back((self.now + IN_OVEN, bad));
    }

    /// Days until the shelves hold a whole car.
    fn wait(&self) -> f64 {
        (1.0 - self.carbon.shelves).max(0.0) / self.making * (1.0 + 1e-9)
    }
}

impl Dock {
    /// The one at the end of the film, with a car's worth of blocks to spare.
    pub fn demo() -> Self {
        Self { turn: 140.4 / 86400.0, stock: 1.0, recycler: Recycler::default() }
    }

    /// Runs for so many `days`, with the mills of `line` behind the shelves.
    pub fn run(&self, line: &Line, days: f64) -> Shift {
        let behind = line.limits().into_iter().filter(|(station, _)| *station != Station::Arms);
        let mut at = Moment {
            now: 0.0,
            carbon: Carbon { shelves: self.stock, ..Carbon::default() },
            oven: VecDeque::new(),
            making: behind.map(|(_, cars)| cars * line.renewed).fold(f64::INFINITY, f64::min),
            room: self.stock + 1.0,
            recovered: self.recycler.recovered,
        };
        let (mut waited, mut hours) = (None, vec![0.0; (days * 24.0).ceil() as usize]);
        while at.now + self.turn <= days {
            at.pass(0.5 * self.turn);
            at.take_apart(1.0 - self.recycler.reuse);
            // A new one can only begin if all of its blocks are there.
            let wait = at.wait();
            if wait > 0.0 {
                waited = waited.or(Some(at.now));
            }
            if at.now + wait + 0.5 * self.turn > days {
                break;
            }
            at.pass(wait);
            at.carbon.shelves -= 1.0;
            at.pass(0.5 * self.turn);
            at.carbon.new += 1.0;
            let hour = ((at.now * 24.0) as usize).min(hours.len() - 1);
            hours[hour] += 1.0;
        }
        Shift { waited, carbon: at.carbon, hours }
    }
}

impl Carbon {
    /// What has come in, less what is still there or has left, if there was so much to begin with. It has to be 0.
    pub fn missing(&self, before: f64) -> f64 {
        before + self.old + self.bought - self.shelves - self.oven - self.gas - self.new - self.lost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The last scene of the film for a day: it lives off its stock for an hour or two, and then off what the mills make.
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
        assert!((cars / (mills / 0.02) - 1.0).abs() < 0.15, "{cars} cars a day, with mills for {mills}");
    }

    #[test]
    fn if_no_block_fails_nothing_is_ever_missing() {
        let dock = Dock { recycler: Recycler { reuse: 1.0, recovered: 0.9 }, ..Dock::demo() };
        let shift = dock.run(&Line::demo(), 1.0);
        assert_eq!(shift.waited, None);
        assert!((shift.carbon.new - 615.0).abs() < 2.0, "{:?}", shift.carbon);
    }
}
