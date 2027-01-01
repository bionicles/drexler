//! What a bad piece costs behind a hatch: 729 mills feed one shelf through three stages of presses. No press can close before
//! all of its pieces are there, so a mill that waits for a spare holds up all the others.
//!
//! Behind most shelves, a pipe for gas takes the place of 64 mills. No press waits for these: every block has an empty channel there,
//! from end to end. See [`piped`]. What is worked out here is the harder case, a shelf without a pipe.

use std::sync::OnceLock;

use super::dice::Dice;
use crate::supply::{PIPE, PLACES};

/// A press takes in so many rows, of so many pieces each.
pub(super) const ROWS: usize = 9;
const PIECES: usize = 3;
/// Stages of presses between the mills and the shelf.
pub(super) const STAGES: u32 = 3;
/// Mills that work for one shelf.
pub const MILLS: usize = ROWS.pow(STAGES);
/// While a mill makes so many pieces, a pair of clamps takes a bad one away, and another one fetches the next spare.
pub const FETCHING: f64 = 14.0;

/// Gates behind every mill, as the film shows them.
pub const GATES: usize = 3;

/// The film repeats two failures every FAULTY pieces. Our choice: nobody knows how many it would be. The twin works out its own
/// share, from mistakes that get more frequent the warmer the mills are, and from stray molecules.
pub const FAULTY: u32 = 108;
/// Offset of the second reject, in pieces.
pub const SECOND: u32 = 5;

/// Share of the lanes behind a shelf that a pipe takes up, if there is one behind it. There are no mills in them, so every block has
/// to be empty there.
pub fn piped() -> f64 {
    PIPE.serves / (PLACES as f64 - 2.0) / MILLS as f64
}

/// Share of the shelves that have a pipe behind them, one that brings gas or one that leads it back.
pub fn with_pipe() -> f64 {
    2.0 / PLACES as f64 / piped()
}

/// How the works are laid out, and how often a piece is bad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Works {
    /// Share of the pieces that fail.
    pub scrap: f64,
    /// Gates behind every mill, one after the other. Each has its own clamps, and one spare that hangs ready.
    pub gates: usize,
    /// Sets of pieces that can wait in front of every press, besides the one that comes in just in time.
    pub waiting: usize,
}

/// A press and all that works for it, or a mill.
struct Node {
    feeders: Vec<Node>,
    /// Thermal state at the last drive stop, in units of steady rise.
    rise: f64,
    stopped: f64,
    peak: [f64; 2],
    decay: f64,
    ready: f64,
    /// When a press has taken in each of its sets. Its feeders have room again from then on.
    began: Vec<f64>,
    /// When each gate of a mill has a spare again.
    spares: Vec<f64>,
    /// How long it stands still before it makes the next thing.
    pause: f64,
}

impl Node {
    fn new(stages: u32, gates: usize) -> Self {
        let feeders = if stages == 0 { vec![] } else { (0..ROWS).map(|_| Self::new(stages - 1, gates)).collect() };
        Self {
            feeders,
            rise: 0.0,
            stopped: 0.0,
            peak: [0.0; 2],
            decay: 1.0,
            ready: 0.0,
            began: vec![],
            spares: vec![0.0; if stages == 0 { gates } else { 0 }],
            pause: 0.0,
        }
    }

    /// When the next thing is ready, if there is room for it from `room` on. A mill takes 1 for a piece, and a press as long
    /// as it takes its feeders to make its next set.
    fn make(&mut self, room: f64, works: &Works, dice: &mut Dice, risk: &impl Fn(f64, f64) -> f64) -> f64 {
        let free = self.ready.max(room) + std::mem::take(&mut self.pause);

        if self.feeders.is_empty() {
            self.ready = free + 1.0;
            // Exact step of C dT/dt = drive - T/R during each stop and run.
            // The gate can hold the finished piece with the drive off.
            let elapsed = self.ready - self.stopped;
            if self.decay < 1.0 {
                if free > self.stopped {
                    self.rise *= self.decay.powf(free - self.stopped);
                }
                self.rise = 1.0 - (1.0 - self.rise) * self.decay;
                self.stopped = self.ready;
                if self.rise > self.peak[0] {
                    self.peak = [self.rise, self.ready];
                }
            }
            if dice.share() < risk(self.rise, elapsed) {
                let gate = self.spares.iter_mut().min_by(|a, b| a.total_cmp(b)).expect("a mill has a gate");
                self.ready = self.ready.max(*gate);
                *gate = self.ready + FETCHING;
            }
            return self.ready;
        }
        // There is room for a set as soon as the one before those that wait has been taken in.
        let room = self.began.len().checked_sub(1 + works.waiting).map_or(0.0, |set| self.began[set]);
        let mut full = free;
        for feeder in &mut self.feeders {
            for _ in 0..PIECES {
                full = full.max(feeder.make(room, works, dice, risk));
            }
        }
        self.began.push(full);
        self.ready = full + self.pace();
        self.ready
    }

    fn set_decay(&mut self, decay: f64) {
        self.decay = decay;
        for feeder in &mut self.feeders {
            feeder.set_decay(decay);
        }
    }

    /// How long it takes to make one thing if nothing goes wrong.
    fn pace(&self) -> f64 {
        self.feeders.first().map_or(1.0, |feeder| PIECES as f64 * feeder.pace())
    }
}

impl Works {
    /// How much they make, compared to the same works if no piece ever failed. Found by making `blocks` in a row.
    pub fn share(&self, blocks: usize, seed: u64) -> f64 {
        self.run(&mut Node::new(STAGES, self.gates), blocks, seed, |_, _| self.scrap)
    }

    fn run(&self, top: &mut Node, blocks: usize, seed: u64, risk: impl Fn(f64, f64) -> f64) -> f64 {
        let mut dice = Dice(seed);
        // The first ones fill the works.
        let start = (0..4).map(|_| top.make(0.0, self, &mut dice, &risk)).fold(0.0, f64::max);
        let end = (0..blocks).map(|_| top.make(0.0, self, &mut dice, &risk)).fold(0.0, f64::max);
        blocks as f64 * top.pace() / (end - start)
    }
}

/// Worst mill in a shelf at the outlet of the slowest water channel.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Peak {
    /// Index among the mills feeding this shelf.
    pub mill: usize,
    /// Seconds since starting cold.
    pub seconds: f64,
    /// Far tip temperature, °C.
    pub celsius: f64,
    /// Measured fraction of full pace after filling.
    pub duty: f64,
}

impl super::Line {
    /// Cars of blocks a day at the limiting drive speed. Use the duty from
    /// the event replay and the same conservative scrap allowance as the planner.
    pub fn replay_capacity(&self) -> f64 {
        let rated = self.forecast(f64::INFINITY);
        self.peak(rated.tools).duty * rated.tools / self.rate(self.laid(rated.scrap))
    }

    /// Follow the three press stages and all their belts at a specified drive rate.
    /// One thermal mass per column, with the steady resistance to inlet water.
    /// Give every column the worst outlet. Long runs approach the rating even
    /// when the mean power is low. See trip::HEAT and heat::Jacket.
    pub fn peak(&self, hz: f64) -> Peak {
        let [h, w] = Self::wall();
        let power = (self.heat - crate::energy::EXTERNAL) / (crate::mill::DAY * h * w * self.walls);
        let resistance = self.warmer(1.0)[1] / power;
        let period = crate::mill::seconds_per_block(hz);
        let mut top = Node::new(STAGES, self.gates);
        top.set_decay((-period / (super::trip::HEAT * resistance)).exp());
        let temperature = |rise: f64| self.water[0] + rise * resistance * power * hz / self.rate(1.0);
        let works = Works { scrap: self.scrap(temperature(1.0), hz), gates: self.gates, waiting: self.waiting };
        // Assume the next piece is exposed throughout the wait and rate
        // all its visits at the temperature reached at the end of its run.
        let duty = works.run(&mut top, SAMPLE, 1, |rise, elapsed| self.scrap(temperature(rise), hz / elapsed));
        let mills = top.feeders.iter().flat_map(|p| &p.feeders).flat_map(|p| &p.feeders);
        let (mill, hot) = mills.enumerate().max_by(|(_, a), (_, b)| a.peak[0].total_cmp(&b.peak[0])).unwrap();
        Peak { mill, seconds: hot.peak[1] * period, celsius: temperature(hot.peak[0]), duty }
    }
}

// Sample 30 completed orders after four fill cycles for each gate setting.
const SAMPLE: usize = 30;

/// Shares of scrap for which [`share`] has a table.
const SCRAP: [f64; 10] = [0.0, 0.005, 0.01, 0.02, 0.04, 0.08, 0.16, 0.32, 0.64, 1.0];
/// The most gates, and the most sets that wait, for which it has one.
const MOST: [usize; 2] = [4, 2];

/// [`Works::share`], read off a table that is worked out when it is first needed.
pub fn share(scrap: f64, gates: usize, waiting: usize) -> f64 {
    static TABLES: [[OnceLock<[f64; SCRAP.len()]>; MOST[1] + 1]; MOST[0]] =
        [const { [const { OnceLock::new() }; MOST[1] + 1] }; MOST[0]];
    let (gates, waiting) = (gates.clamp(1, MOST[0]), waiting.min(MOST[1]));
    let table = TABLES[gates - 1][waiting]
        .get_or_init(|| SCRAP.map(|scrap| Works { scrap, gates, waiting }.share(SAMPLE, 1).min(1.0)));
    let after = SCRAP.partition_point(|it| *it < scrap).clamp(1, SCRAP.len() - 1);
    let along = (scrap - SCRAP[after - 1]) / (SCRAP[after] - SCRAP[after - 1]);
    table[after - 1] + (table[after] - table[after - 1]) * along.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_stop_removes_the_heat_of_a_run() {
        let mut mill = Node::new(0, 1);
        let works = Works { scrap: 0.0, gates: 1, waiting: 0 };
        mill.set_decay((-1.0_f64).exp());
        for _ in 0..50 {
            mill.make(0.0, &works, &mut Dice(1), &|_, _| 0.0);
        }
        assert!((mill.rise - 1.0).abs() < 1e-12);
        mill.pause = 50.0;
        mill.make(0.0, &works, &mut Dice(1), &|_, _| 0.0);
        assert!((mill.rise + mill.decay - 1.0).abs() < 1e-12);
    }

    #[test]
    fn works_without_scrap_never_wait() {
        assert!((Works { scrap: 0.0, gates: 1, waiting: 0 }.share(20, 1) - 1.0).abs() < 1e-9);
    }

    /// One of the smallest machines stands still for a while. All that wait for it are late by what is not lying ready, as
    /// [`crate::twin::route`] says, and the others go on.
    #[test]
    fn a_machine_that_is_late_holds_up_those_that_wait_for_it() {
        let after = |stopped: f64, waiting: usize| {
            let (mut top, mut dice) = (Node::new(STAGES, 1), Dice(1));
            let works = Works { scrap: 0.0, gates: 1, waiting };
            // At first, the last press waits until everything has filled up: later, nobody ever gets ahead.
            top.pause = 1000.0;
            (0..3).for_each(|_| _ = top.make(0.0, &works, &mut dice, &|_, _| works.scrap));
            top.feeders[0].feeders[0].feeders[0].pause = stopped;
            let ready = top.make(0.0, &works, &mut dice, &|_, _| works.scrap);
            let [beside, above] = [1, 0].map(|n| top.feeders[n].ready);
            [ready, above, beside]
        };
        for stopped in [2.0, 20.0, 100.0] {
            for waiting in [0, 1] {
                let [top, above, beside] = [0, 1, 2].map(|n| after(stopped, waiting)[n] - after(0.0, waiting)[n]);
                // In front of the presses on the way up lie sets for 3, 9 and 27 pieces.
                let rule = |sets: f64| (stopped - waiting as f64 * sets).max(0.0);
                assert_eq!([top, above], [rule(39.0), rule(12.0)], "{stopped} with {waiting} waiting");
                assert!(beside <= top, "{beside} beside it");
            }
        }
    }

    /// A second bad piece in a row uses up a real spare, or stops the line until the next one has come.
    #[test]
    fn two_bad_pieces_in_a_row_need_two_spares() {
        let ready = |gates: usize| {
            let (mut mill, works) = (Node::new(0, gates), Works { scrap: 1.0, gates, waiting: 0 });
            [0, 1].map(|_| mill.make(0.0, &works, &mut Dice(1), &|_, _| works.scrap))
        };
        assert_eq!(ready(1), [1.0, 1.0 + FETCHING]);
        assert_eq!(ready(2), [1.0, 2.0]);
    }

    /// One gate is not enough. A second one and a set that waits are, or the three gates that the film shows.
    #[test]
    fn a_second_gate_and_a_set_that_waits_nearly_double_the_pace() {
        let [one, better] =
            [(1, 0), (2, 1)].map(|(gates, waiting)| Works { scrap: 0.02, gates, waiting }.share(60, 7));
        assert!((0.42..0.52).contains(&one), "{one}");
        assert!((0.95..0.99).contains(&better), "{better}");
        // Replay the film at one gate bank. The second reject needs a different spare.
        let film = Works { scrap: 0.0, gates: GATES, waiting: 0 };
        let mut mill = Node::new(0, GATES);
        for n in 0..2 * FAULTY {
            let scrap = f64::from(n % FAULTY == 0 || n % FAULTY == SECOND);
            let time = mill.make(0.0, &film, &mut Dice(7), &|_, _| scrap);
            assert_eq!(time, f64::from(n + 1));
            if n == SECOND {
                assert_eq!(mill.spares.iter().filter(|t| **t > time).count(), 2);
            }
        }
        assert!((share(0.02, 1, 0) / one - 1.0).abs() < 0.05, "the table says {}", share(0.02, 1, 0));
    }

    /// What the list of gaps says about pipes.
    #[test]
    fn every_kind_of_block_has_room_for_an_empty_channel() {
        assert!((0.085..0.09).contains(&piped()), "{}", piped());
        assert!((0.8..1.0).contains(&with_pipe()), "no shelf has two: {}", with_pipe());
        let fullest = crate::material::MATERIALS.iter().map(|kind| kind.fill).fold(0.0, f64::max);
        assert!(fullest <= 1.0 - piped(), "{fullest}");
    }

    /// The film, the works and the list of gaps have the same number.
    #[test]
    fn the_list_of_gaps_knows_how_many_blocks_fail_in_the_film() {
        let scrap = crate::gaps::GAPS.iter().find(|gap| gap.title == "Scrap").expect("it is there");
        assert!(scrap.missing.contains(&format!("two blocks in {FAULTY},")));
    }
}
