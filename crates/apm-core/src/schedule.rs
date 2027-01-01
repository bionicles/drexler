//! Who picks what, from where, and when: the choreography of one chamber.
//!
//! All times are in units of the chamber's own period, so one schedule serves every stage. A
//! chamber makes a product during phase `[0, 1)`: parts are placed, then the product leaves.

use serde::Serialize;

/// Phase at which the first and last parts snap into place.
const PLACING: [f32; 2] = [0.108, 0.845];
/// Phase interval during which the finished product slides out of the chamber.
pub const EXIT: [f32; 2] = [0.88, 1.0];
/// Where a finished product stops, just outside the exit: its centre, from the chamber's, in chamber lengths.
pub const EXIT_AT: f64 = 0.825;

/// Fraction of a chamber cycle reserved for one key stroke. The film lets
/// the joint settle for 0.0002 first (apm_scene::factory::latch::SLIDES).
pub const KEY: f32 = 0.002;

/// Which arm fetches each part, and from which hatch, in the order the parts are placed. Arms 0 and 1 stand on
/// the floor at the back and at the window; 2 and 3 hang above them. Hatches are numbered `k + 3j`, with `j` up
/// and `k` towards the window.
///
/// Each line below is one row of the product: a ceiling arm brings its middle from the top hatches, then the
/// floor arms bring its two sides from the lower ones. Every hatch delivers three parts, far enough apart for its
/// feeder to make the next one in time. Which arm goes to which hatch when was found by search, together with
/// the shapes of the paths, so that the arms never meet.
#[rustfmt::skip]
pub const CREW: [(usize, usize); 27] = [
    (3, 8), (0, 3), (1, 5),
    (2, 6), (0, 0), (1, 1),
    (2, 7), (0, 3), (1, 2),
    (3, 8), (0, 4), (1, 1),
    (2, 6), (0, 4), (1, 5),
    (2, 7), (0, 0), (1, 2),
    (3, 8), (0, 3), (1, 1),
    (2, 6), (0, 0), (1, 2),
    (3, 7), (0, 4), (1, 5),
];

/// Open and close cycles of the busiest hand per chamber cycle.
pub fn busiest_hand() -> usize {
    CREW.iter().map(|(arm, _)| CREW.iter().filter(|(who, _)| who == arm).count()).max().unwrap()
}

/// How long an arm takes over each part of a task, in *slots*: the time between two parts snapping home.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    /// From waiting in front of the hatch to lifting the part.
    pub reach: f32,
    /// From there to the part's place.
    pub carry: f32,
    /// From there to waiting in front of the next hatch.
    pub back: f32,
}

/// One arm carrying one part from one hatch to its place.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Task {
    /// Index of the part's cell in the product grid.
    pub cell: usize,
    /// Arm that does the work.
    pub arm: usize,
    /// Feeder chamber that made the part.
    pub hatch: usize,
    /// Hatch that the arm serves after this one, perhaps for the next product.
    pub next: usize,
    /// How many parts this hatch delivered earlier in the same cycle.
    pub delivery: usize,
    /// Phase at which the arm starts to reach for the part.
    pub start: f32,
    /// Phase at which the arm lifts the part from the hatch.
    pub pick: f32,
    /// Phase at which the part snaps home.
    pub place: f32,
    /// Phase at which the arm is waiting in front of the next hatch.
    pub end: f32,
}

/// The full choreography of a chamber.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Schedule {
    /// Tasks in placement order.
    pub tasks: Vec<Task>,
    /// Per hatch: parent phase at which its *zeroth* delivery is presented, possibly negative.
    pub offsets: Vec<f32>,
    ratio: usize,
}

impl Schedule {
    /// Same loaded paths as the film. Arrive one key stroke early to lock
    /// the pads. After placement lock the joint, then unlock the pads.
    /// Spend one stroke less in the empty return. The spare time between
    /// tasks covers the other two strokes.
    pub fn stocked() -> Self {
        let mut plan = Self::new(3, &CREW, |arm| {
            if arm < 2 {
                Pace { reach: 0.446, carry: 1.365, back: 1.030 }
            } else {
                Pace { reach: 0.443, carry: 1.408, back: 0.983 }
            }
        });
        for task in &mut plan.tasks {
            task.start -= KEY;
            task.end += KEY;
        }
        for phase in &mut plan.offsets {
            *phase -= KEY;
        }
        plan
    }

    /// Builds the schedule that every chamber of a factory follows.
    ///
    /// * `ratio`: the factory's shrink ratio: `ratio³` cells and `ratio²` hatches. Cells are numbered
    ///   `i + ratio·(j + ratio·k)` with `i` along the flow, `j` up and `k` towards the window.
    /// * `crew`: the arm and the hatch for every part, in placement order; see [`CREW`].
    /// * `pace(arm)`: how fast an arm works.
    pub fn new(ratio: usize, crew: &[(usize, usize)], pace: impl Fn(usize) -> Pace) -> Self {
        let slot = (PLACING[1] - PLACING[0]) / (crew.len() - 1) as f32;
        let tasks: Vec<Task> = placement_order(ratio)
            .into_iter()
            .zip(crew)
            .enumerate()
            .map(|(turn, (cell, &(arm, hatch)))| {
                let Pace { reach, carry, back } = pace(arm);
                let place = PLACING[0] + slot * turn as f32;
                let pick = place - slot * carry;
                let delivery = crew[..turn].iter().filter(|(_, earlier)| *earlier == hatch).count();
                let mut later = crew[turn + 1..].iter().chain(crew);
                let next = later.find(|(who, _)| *who == arm).expect("comes round again").1;
                Task {
                    cell,
                    arm,
                    hatch,
                    next,
                    delivery,
                    start: pick - slot * reach,
                    pick,
                    place,
                    end: place + slot * back,
                }
            })
            .collect();

        // A feeder runs at a strict rhythm of `1/ratio`; shift it so each part is ready in time.
        let rhythm = 1.0 / ratio as f32;
        let lead = |hatch: usize| {
            let mine = tasks.iter().filter(move |task| task.hatch == hatch);
            mine.map(|task| task.pick - task.delivery as f32 * rhythm).fold(f32::INFINITY, f32::min)
        };
        let offsets = (0..ratio * ratio).map(lead).collect();
        Self { tasks, offsets, ratio }
    }

    /// The latest task that `arm` has started at `phase`, and the phase as that task sees it: before its first
    /// task, an arm is still where the last one of the previous cycle left it.
    pub fn latest(&self, arm: usize, phase: f32) -> Option<(&Task, f32)> {
        let mine = || self.tasks.iter().rev().filter(move |task| task.arm == arm);
        let started = mine().find(|task| task.start <= phase).map(|task| (task, phase));
        started.or_else(|| mine().next().map(|task| (task, phase + 1.0)))
    }

    /// When the first arm moves for a product, in cycles of the outermost of so many nested chambers, all of which follow this
    /// schedule. Feeders whose parts are needed first have to begin first, and so have theirs.
    pub fn beginning(&self, stages: u32) -> f64 {
        let ratio = self.ratio as f64;
        let own = self.tasks.iter().map(|task| f64::from(task.start)).fold(f64::INFINITY, f64::min);
        let first = f64::from(self.offsets.iter().copied().fold(f32::INFINITY, f32::min));
        (1..stages).fold(own, |begins, _| own.min(first + (begins - 1.0) / ratio))
    }

    /// Phase of the feeder behind `hatch`, and the delivery it is working on, when the parent has
    /// done `parent` cycles (fraction included). Continuous in `parent` apart from the wrap.
    pub fn feeder(&self, hatch: usize, parent: f64) -> (f64, i64) {
        let ratio = self.ratio as f64;
        // A delivery is presented when the feeder's phase reaches 1.
        let cycles = (parent - f64::from(self.offsets[hatch])) * ratio + 1.0;
        (cycles, cycles.floor() as i64)
    }

    /// Parent phase at which a task's part is first presented at the hatch.
    pub fn presented(&self, task: &Task) -> f32 {
        self.offsets[task.hatch] + task.delivery as f32 / self.ratio as f32
    }
}

/// Cells in the order they are filled: bottom layer first; within a layer, the row farthest from the feeder wall
/// first, so that no part ever has to pass through one that is already in place. Within a row the middle comes
/// first, because the outer parts can still come in from the side.
fn placement_order(ratio: usize) -> Vec<usize> {
    let mut columns: Vec<usize> = (0..ratio).collect();
    columns.sort_by_key(|k| k.abs_diff(ratio / 2));
    let rows = (0..ratio).flat_map(|j| (0..ratio).rev().map(move |i| i + ratio * j));
    rows.flat_map(|row| columns.iter().map(move |k| row + ratio * ratio * k)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> Schedule {
        Schedule::new(3, &CREW, |_| Pace { reach: 0.4, carry: 1.4, back: 1.1 })
    }
    fn position(cell: usize) -> [usize; 3] {
        [cell % 3, cell / 3 % 3, cell / 9]
    }

    #[test]
    fn every_part_is_placed_once_within_the_cycle() {
        let schedule = demo();
        let mut cells: Vec<_> = schedule.tasks.iter().map(|t| t.cell).collect();
        cells.sort_unstable();
        assert_eq!(cells, (0..27).collect::<Vec<_>>());
        assert!(schedule.tasks.iter().all(|t| t.start >= 0.0 && t.end <= EXIT[0] + 0.01), "{schedule:?}");
    }

    #[test]
    fn both_handoffs_fit_between_deliveries() {
        let plan = Schedule::stocked();
        for (n, task) in plan.tasks.iter().enumerate() {
            assert!(plan.presented(task) <= task.pick - KEY + 1e-6);
            assert!(task.start < task.pick - KEY && task.place + 2.0 * KEY < task.end);
            let next = plan.tasks[n + 1..].iter().find(|next| next.arm == task.arm);
            assert!(task.end < next.map_or(EXIT[0], |next| next.start));
        }
    }

    #[test]
    fn arms_keep_to_their_territories() {
        for task in &demo().tasks {
            let (column, [row, side]) = (position(task.cell)[2], [task.hatch / 3, task.hatch % 3]);
            let opposite = if task.arm % 2 == 1 { 0 } else { 2 };
            assert_ne!(side, opposite, "{task:?}");
            if task.arm >= 2 {
                assert_eq!((row, column), (2, 1), "{task:?}");
            } else {
                assert!(row < 2 && column == 2 - opposite, "{task:?}");
            }
        }
    }

    #[test]
    fn no_arm_is_double_booked() {
        let schedule = demo();
        for arm in 0..4 {
            let mine: Vec<_> = schedule.tasks.iter().filter(|t| t.arm == arm).collect();
            assert!(mine.windows(2).all(|pair| pair[0].end <= pair[1].start + 1e-5));
            assert!(mine.windows(2).all(|pair| pair[0].next == pair[1].hatch));
            assert_eq!(mine[mine.len() - 1].next, mine[0].hatch, "arms end where the next cycle starts");
        }
    }

    #[test]
    fn c5_c16_each_feeder_delivers_ratio_parts_and_each_is_ready_in_time() {
        let schedule = demo();
        for hatch in 0..9 {
            let mine: Vec<_> = schedule.tasks.iter().filter(|t| t.hatch == hatch).collect();
            assert_eq!(mine.len(), 3);
            for task in &mine {
                assert!(schedule.presented(task) <= task.pick + 1e-6);
            }
            // The previous part is gone before the next one slides out, and the last before the next cycle's.
            let sliding = (EXIT[1] - EXIT[0]) / 3.0;
            assert!(mine.windows(2).all(|pair| pair[0].pick <= schedule.presented(pair[1]) - sliding));
            assert!(mine[2].pick <= schedule.presented(mine[0]) + 1.0 - sliding);
        }
    }

    #[test]
    fn parts_never_pass_through_placed_ones() {
        let schedule = demo();
        for (turn, task) in schedule.tasks.iter().enumerate() {
            let [i, j, k] = position(task.cell);
            for earlier in &schedule.tasks[..turn] {
                let [pi, pj, pk] = position(earlier.cell);
                assert!(!(pi == i && pk == k && pj > j), "a part above was placed first");
            }
        }
    }

    #[test]
    fn feeder_phase_reaches_one_when_the_part_is_presented() {
        let schedule = demo();
        for task in &schedule.tasks {
            let (cycles, _) = schedule.feeder(task.hatch, f64::from(schedule.presented(task)));
            assert!((cycles - (task.delivery as f64 + 1.0)).abs() < 1e-5);
        }
    }
}
