//! The whole sequence, encounter after encounter.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde::{Deserialize, Serialize};

use super::{Encounter, Group, Snapshot, State, Surrounding};
use crate::build::COLUMNS;

/// Leans of the C₂ group in the first row: degrees from the vertical, and the direction, degrees
/// from *x* towards *y*.
const ALONG: [(f64, f64); 5] = [(25.0, 15.0), (30.0, 0.0), (20.0, 0.0), (30.0, 15.0), (30.0, 30.0)];

/// The same in all other rows.
const ACROSS: [(f64, f64); 5] = [(30.0, 30.0), (35.0, 30.0), (30.0, 20.0), (25.0, 30.0), (30.0, 40.0)];

/// Directions of the first pair, degrees from *x* towards *y*, in which it lets the second one
/// come near. It spins freely until then.
const TURNS: [f64; 3] = [90.0, 120.0, -30.0];

/// Number of groups in the first five rows. [`State::after`] these the second half can start before
/// the first one is done; [`join`] checks that the two fit.
pub const HALF: usize = 5 * COLUMNS;

/// How often a group is tried before giving up, in rounds.
const ROUNDS: usize = 6;

/// One encounter that has happened.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stage {
    /// Which.
    pub encounter: Encounter,
    /// What surrounded its pair.
    pub surrounding: Surrounding,
    /// Position of its group in the sequence.
    pub group: usize,
    /// Change of the energy, eV.
    pub energy: f64,
    /// Lean of the C₂ group of this pair.
    pub lean: (f64, f64),
    /// What was not as in diamond right after it.
    pub faults: Vec<String>,
    /// How many tries of its group ended right, and how many there were.
    pub tries: (usize, usize),
    /// The surface afterwards.
    pub after: Snapshot,
}

/// One try of a group.
struct Try {
    number: usize,
    state: State,
    stages: Vec<Stage>,
    right: bool,
}

fn attempt(state: &State, groups: &[Group], g: usize, number: usize) -> Try {
    let group = &groups[g];
    let first_row = group.place.row == 0;
    let lean = if first_row { ALONG } else { ACROSS }[number % 5];
    let mut state = state.clone();
    if group.surrounding == Surrounding::FirstRow && g == 1 {
        state.turn(groups[0].place, TURNS[number / 5 % 3].to_radians());
    }
    let mut stages = Vec::new();
    for (n, &encounter) in group.encounters.iter().enumerate() {
        let seed = (100_000 * number + 100 * g + n) as u64;
        let Ok(energy) = state.advance(&encounter, lean, seed) else { break };
        stages.push(Stage {
            encounter,
            surrounding: group.surrounding,
            group: g,
            energy,
            lean,
            faults: state.faults(),
            tries: (0, 0),
            after: state.snapshot(),
        });
    }
    let right = stages.len() == group.encounters.len() && stages.last().is_some_and(|s| s.faults.is_empty());
    Try { number, state, stages, right }
}

/// Goes through `groups` from number `start` on. Each group is tried `tries` times on `threads`
/// threads, and the first try that ends right is kept. `report` gets the stages of each group.
/// Stops with an error where no try ends right.
pub fn grow(
    mut state: State,
    groups: &[Group],
    start: usize,
    tries: usize,
    threads: usize,
    mut report: impl FnMut(&[Stage]),
) -> Result<State, String> {
    for g in start..groups.len() {
        let mut done = Vec::new();
        for round in 0..ROUNDS {
            let next = AtomicUsize::new(round * tries);
            let results = Mutex::new(Vec::new());
            std::thread::scope(|scope| {
                for _ in 0..threads {
                    scope.spawn(|| {
                        loop {
                            let number = next.fetch_add(1, Ordering::Relaxed);
                            if number >= (round + 1) * tries {
                                break;
                            }
                            let result = attempt(&state, groups, g, number);
                            results.lock().unwrap().push(result);
                        }
                    });
                }
            });
            done.extend(results.into_inner().unwrap());
            if done.iter().any(|t| t.right) {
                break;
            }
        }
        done.sort_by_key(|t| t.number);
        let count = (done.iter().filter(|t| t.right).count(), done.len());
        let Some(best) = done.iter().position(|t| t.right) else {
            let faults: Vec<String> =
                done.iter().map(|t| t.stages.last().map_or(String::new(), |s| s.faults.join("; "))).collect();
            return Err(format!("group {g}, {:?}: {}", groups[g].surrounding, faults.join("\n")));
        };
        let mut best = done.swap_remove(best);
        for stage in &mut best.stages {
            stage.tries = count;
        }
        report(&best.stages);
        state = best.state;
    }
    Ok(state)
}

/// Appends `second`, which began with `start`, to `first`, whose last state should be the same.
/// Returns by how much the two differ: the largest distance between an atom and its
/// counterpart, Å.
pub fn join(first: &mut Vec<Stage>, start: &Snapshot, second: Vec<Stage>) -> Result<f64, String> {
    let end = &first.last().ok_or("there is no first half")?.after;
    let cell = super::boundary();
    let mut names = BTreeMap::new();
    let mut worst: f64 = 0.0;
    for ((&number, &identity), &x) in start.numbers.iter().zip(&start.identities).zip(&start.positions) {
        let same = end.identities.iter().enumerate().filter(|&(_, &i)| i == identity);
        let (distance, twin) = same
            .map(|(i, _)| (cell.displacement(x, end.positions[i]).length(), end.numbers[i]))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .ok_or("an atom has no counterpart")?;
        worst = worst.max(distance);
        names.insert(number, twin);
    }
    let mut twins: Vec<usize> = names.values().copied().collect();
    twins.sort_unstable();
    twins.dedup();
    if twins.len() != end.numbers.len() {
        return Err(format!("{} atoms against {}", end.numbers.len(), twins.len()));
    }
    let highest = |stages: &[Stage]| stages.iter().flat_map(|s| s.after.numbers.iter().copied()).max();
    let mut next = highest(first).map_or(0, |n| n + 1);
    let groups = second.into_iter().map(|mut stage| {
        for number in &mut stage.after.numbers {
            *number = *names.entry(*number).or_insert_with(|| {
                next += 1;
                next - 1
            });
        }
        stage
    });
    let second: Vec<Stage> = groups.collect();
    first.extend(second);
    Ok(worst)
}
