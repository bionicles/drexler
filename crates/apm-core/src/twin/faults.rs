//! What goes wrong: how that shows on the gauges, how the twin finds out, and what a year of it costs.

use serde::{Deserialize, Serialize};

use super::{Line, Reading, dice::Dice};

/// Something that goes wrong. Its size is 0 if all is well, and 1 at worst.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
    /// Gas gets past the seals of the mills: up to four hundred times as much.
    Seals,
}

impl Fault {
    /// All of them.
    pub const ALL: [Self; 6] = [Self::Pipes, Self::Mills, Self::Tools, Self::Water, Self::Arms, Self::Seals];

    /// The line as it is with this fault.
    pub(super) fn on(self, line: &Line, size: f64) -> Line {
        let (left, mut line) = (1.0 - 0.95 * size, *line);
        match self {
            Self::Pipes => line.pipes *= left,
            Self::Mills => line.walls *= left,
            Self::Tools => line.mistakes *= 1.0 + 29.0 * size,
            Self::Water => line.film[1] *= left,
            Self::Arms => line.arms /= left,
            Self::Seals => line.leak *= 1.0 + 399.0 * size,
        }
        line
    }
}

/// What is most likely wrong.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Diagnosis {
    /// The fault that explains the readings best, and its size, unless they look healthy.
    pub fault: Option<(Fault, f64)>,
    /// By how much better it fits than the next one: above 10, that one can be ruled out.
    pub clearer: f64,
    /// How badly the readings fit even so. Far more than the number of gauges, 9, means a fault that the twin does not know.
    pub misfit: f64,
}

/// What the gauges of a line would show, healthy and with every fault in every size: worked out once, for many looks at them.
pub struct Suspects {
    healthy: Reading,
    guilty: [Vec<(f64, Reading)>; Fault::ALL.len()],
}

impl Suspects {
    /// For a line that is to make so many cars a day.
    pub fn new(line: &Line, wanted: f64) -> Self {
        const SIZES: u32 = 60;
        let sizes = |fault: Fault| {
            let sizes = (1..=SIZES).map(|n| f64::from(n) / f64::from(SIZES));
            sizes.map(|size| (size, line.with(fault, size, wanted))).collect()
        };
        Self { healthy: line.forecast(wanted), guilty: Fault::ALL.map(sizes) }
    }

    /// Finds what is wrong by the readings alone.
    pub fn diagnose(&self, seen: &Reading) -> Diagnosis {
        /// A fault has to explain this much more than chance before we believe in it.
        const DOUBT: f64 = 16.0;
        let mut n = 0;
        let mut tried = Fault::ALL.map(|fault| {
            let sizes = self.guilty[n].iter().map(|(size, shown)| (seen.misfit(shown), Some((fault, *size))));
            n += 1;
            sizes.min_by(|a, b| a.0.total_cmp(&b.0)).expect("sizes")
        });
        let healthy = seen.misfit(&self.healthy);
        tried.sort_by(|a, b| a.0.total_cmp(&b.0));
        let [(misfit, fault), (next, _), ..] = tried;
        if healthy < misfit + DOUBT {
            return Diagnosis { fault: None, clearer: misfit + DOUBT - healthy, misfit: healthy };
        }
        Diagnosis { fault, clearer: next.min(healthy) - misfit, misfit }
    }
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
            let built = wanted.min(limits[3].1).min(made + shelf / step);
            // Mills that are ahead stop when the shelves are full, also if it is the arms that are late.
            let made = made.min(built + (line.shelves - shelf) / step);
            shelf += (made - built) * step;
            left += built * step;
            least = least.min(shelf);
            debug_assert!(shelf <= line.shelves + 1e-9, "blocks without a place");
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

#[cfg(test)]
mod tests {
    use super::*;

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
        let suspects = Suspects::new(&line, 1.0);
        let (mut right, mut wrong) = (0, Vec::new());
        for (n, fault) in Fault::ALL.into_iter().enumerate() {
            for trial in 0..40 {
                let size = 0.2 + 0.7 * trial as f64 / 39.0;
                let seen = line.with(fault, size, 1.0).noisy(1000 * n as u64 + trial);
                let found = suspects.diagnose(&seen).fault;
                if found.is_some_and(|(it, about)| it == fault && (about - size).abs() < 0.15) {
                    right += 1;
                } else {
                    wrong.push((fault, size, found));
                }
            }
        }
        assert!(right >= 228, "{right} of 240: {wrong:?}");
    }

    #[test]
    fn it_does_not_cry_wolf() {
        let line = Line::demo();
        let suspects = Suspects::new(&line, 1.0);
        let alarms =
            (0..200).filter(|seed| suspects.diagnose(&line.forecast(1.0).noisy(*seed)).fault.is_some()).count();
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
}
