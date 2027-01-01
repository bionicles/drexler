//! What one could change about the line, and the shortest way to more cars a day.

use serde::Serialize;

use super::{Line, Station, stack::LIGHT};
use crate::supply::PRESSURE;

/// How hard it is to change something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Effort {
    /// More of what is there, or a drawing.
    Drawing,
    /// Something new that can be tested today.
    Test,
    /// Nobody knows yet whether it works.
    Research,
}

impl Effort {
    /// What it counts for when plans are compared. Our own estimate.
    fn points(self) -> u32 {
        match self {
            Self::Drawing => 1,
            Self::Test => 3,
            Self::Research => 10,
        }
    }
}

/// Something that one could change about a line.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Change {
    /// What to do, in a few words.
    pub what: &'static str,
    /// What has to be shown before anyone builds it.
    pub first: &'static str,
    /// How hard that is.
    pub effort: Effort,
    /// Whether it only helps if there are old cars to take apart.
    pub needs_old_cars: bool,
    #[serde(skip)]
    pub(super) apply: fn(&mut Line),
}

/// How much of their time mills lay carbon if they only make solid pieces, and presses leave the empty places out. An
/// assumption: nobody has worked out a timetable for that.
const SHARED: f64 = 0.5;

/// All that we know of. None is for free, and most have to be tried first.
pub const CHANGES: [Change; 10] = [
    Change {
        what: "Let a second set of pieces wait in front of every press",
        first: "A drawing: a press needs a bay for them, and something that brings them in.",
        effort: Effort::Drawing,
        needs_old_cars: false,
        apply: |line| line.waiting = line.waiting.max(2),
    },
    Change {
        what: "Let the water flow one and a half millimetres along the wall instead of three",
        first: "A cooled test plate with channels of this size.",
        effort: Effort::Test,
        needs_old_cars: false,
        apply: |line| line.film[0] = line.film[0].min(1.5e-3),
    },
    Change {
        what: "Pump the water twice as fast",
        first: "The same plate, at twice the pressure, which takes four times as much pumping.",
        effort: Effort::Test,
        needs_old_cars: false,
        apply: |line| line.film[1] = line.film[1].max(2.0 * crate::heat::FILM[1]),
    },
    Change {
        what: "Feed the gas at three bar instead of one",
        first: "A hazard assessment of the whole acetylene system, including ignition and isolation.",
        effort: Effort::Test,
        needs_old_cars: false,
        apply: |line| line.gas = line.gas.max(3.0 * PRESSURE),
    },
    Change {
        what: "Make hollow blocks out of solid pieces, and leave the empty places to the presses",
        first: "A timetable that shares the pieces of every mill among nine times as many presses. One layout is there: 984 solid pieces, in a grey block that has room for 19,683.",
        effort: Effort::Drawing,
        needs_old_cars: false,
        apply: |line| line.solid = line.solid.max(SHARED),
    },
    Change {
        what: "Let every tool act ten thousand times a second",
        first: "Error rates of tools at that pace, in simulations and then on a scanning probe, and how much heat the bearings give off.",
        effort: Effort::Research,
        needs_old_cars: false,
        apply: |line| line.tools = line.tools.max(1e4),
    },
    Change {
        what: "Build a lighter car, of 420 kilograms",
        first: "Hollow blocks from a mill, and a frame that passes simulated crashes.",
        effort: Effort::Research,
        needs_old_cars: false,
        // Its blocks take up as much room as before, so tools have as much to do, unless they leave out what is empty.
        apply: |line| {
            if line.car > LIGHT {
                if line.solid < SHARED {
                    line.solid *= LIGHT / line.car;
                }
                line.car = LIGHT;
            }
        },
    },
    Change {
        what: "Take old cars, and make only one block in fifty anew",
        first: "A block that is latched and released a thousand times, and checked every time.",
        effort: Effort::Research,
        needs_old_cars: true,
        apply: |line| line.renewed = line.renewed.min(0.02),
    },
    Change {
        what: "Run five separate mill walls side by side",
        first: "Each needs its own cooler, locks and pump face. Draw the routes from all five to the shelves.",
        effort: Effort::Drawing,
        needs_old_cars: false,
        // Even with zero scrap, 24 light cars a day need this many pump faces.
        apply: |line| {
            let [h, w] = Line::wall();
            line.walls *= (24.0 * LIGHT / crate::mill::DAY * crate::exhaust::mouths() / (h * w)).ceil();
        },
    },
    Change {
        what: "Let every tool that is pulled off pull the next one on, and win back half of the drive's work",
        first: "A wheel with two tools on opposite sides, whose pulls cancel, in a simulation with heat.",
        effort: Effort::Research,
        needs_old_cars: false,
        apply: |line| line.heat = line.heat.min(crate::energy::SPARING),
    },
];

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

/// Every choice of [`CHANGES`], and the cars a day that each leads to. There are not that many.
pub struct Planner {
    line: Line,
    cars: Vec<f64>,
}

impl Planner {
    /// Tries all of them on a line.
    pub fn new(line: &Line) -> Self {
        let after = |bits| choice(bits).iter().fold(*line, with).bottleneck().1;
        Self { line: *line, cars: (0..1 << CHANGES.len()).map(after).collect() }
    }

    /// The way to so many cars a day that takes the least effort. If none leads there, the easiest of those that get closest.
    pub fn way(&self, wanted: f64, has_old_cars: bool) -> Vec<Step> {
        let forbidden = CHANGES.iter().position(|change| change.needs_old_cars).map_or(0, |n| 1 << n);
        let allowed = |bits: &usize| has_old_cars || bits & forbidden == 0;
        let cars = |bits: usize| self.cars[bits].min(wanted);
        let all = || (0..self.cars.len()).filter(allowed);
        let most = all().map(cars).fold(0.0, f64::max);
        let effort = |bits: &usize| choice(*bits).iter().map(|change| change.effort.points()).sum::<u32>();
        let bits = all().filter(|bits| cars(*bits) >= 0.999 * most).min_by_key(effort);
        in_order(&self.line, choice(bits.expect("to change nothing is a choice")))
    }
}

/// The changes that these bits stand for.
fn choice(bits: usize) -> Vec<Change> {
    CHANGES.iter().enumerate().filter(|(n, _)| bits >> n & 1 == 1).map(|(_, change)| *change).collect()
}

/// Makes the changes one after the other, always the one that helps most.
fn in_order(line: &Line, mut open: Vec<Change>) -> Vec<Step> {
    let (mut now, mut steps) = (*line, Vec::new());
    while !open.is_empty() {
        let (station, _) = now.bottleneck();
        let cars = |n: &usize| with(now, &open[*n]).bottleneck().1;
        // One that does nothing yet may still make way for the next.
        let makes_way = |n: &usize| {
            let first = with(now, &open[*n]);
            open.iter().map(|other| with(first, other).bottleneck().1).fold(0.0, f64::max)
        };
        let best = (0..open.len())
            .max_by(|a, b| cars(a).total_cmp(&cars(b)).then(makes_way(a).total_cmp(&makes_way(b))))
            .expect("one is left");
        let change = open.remove(best);
        now = with(now, &change);
        steps.push(Step { station, change, cars: now.bottleneck().1 });
    }
    steps
}

fn with(mut line: Line, change: &Change) -> Line {
    (change.apply)(&mut line);
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_lead_to_a_car_an_hour_with_old_cars_and_without() {
        let planner = Planner::new(&Line::demo());
        for has_old_cars in [true, false] {
            let steps = planner.way(24.0, has_old_cars);
            assert!(steps.last().expect("steps").cars >= 24.0 * 0.999, "{steps:#?}");
            assert!(has_old_cars || steps.iter().all(|step| !step.change.needs_old_cars), "{steps:#?}");
            // Nothing in it is there for nothing.
            for left_out in &steps {
                let rest = steps.iter().filter(|step| step.change.what != left_out.change.what);
                let line = rest.fold(Line::demo(), |line, step| with(line, &step.change));
                assert!(line.bottleneck().1 < 24.0, "{} is not needed", left_out.change.what);
            }
        }
        assert_eq!(CHANGES.iter().filter(|change| change.needs_old_cars).count(), 1);
    }

    #[test]
    fn what_can_be_done_with_easy_things_is_done_with_them() {
        let steps = Planner::new(&Line { gates: 1, ..Line::demo() }).way(1.0, true);
        assert!(!steps.is_empty() && steps.iter().all(|step| step.change.effort == Effort::Drawing), "{steps:#?}");
    }
}
