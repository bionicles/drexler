//! One day with one fault: when the twin finds it, how long the shelves bridge it, and what it costs.

use serde::Serialize;

use super::{Fault, Line, Suspects};

/// Gauges are read so many times an hour.
pub const READINGS: usize = 4;
const HOURS: usize = 24;

/// What happened, reading by reading.
#[derive(Clone, Debug, Serialize)]
pub struct Day {
    /// Blocks on the shelves, in cars.
    pub shelves: Vec<f64>,
    /// Cars that left since midnight.
    pub cars: Vec<f64>,
    /// Hours after midnight at which the twin first named the fault that it was.
    pub found: Option<f64>,
    /// Hours after midnight at which a car first had to wait for blocks.
    pub waited: Option<f64>,
    /// Cars that are missing in the evening.
    pub missing: f64,
}

/// When something breaks, and when it is repaired, in hours after midnight.
#[derive(Clone, Copy, Debug)]
pub struct Incident {
    /// What breaks, and how badly.
    pub fault: (Fault, f64),
    /// From when to when.
    pub hours: [f64; 2],
}

/// Lets a line that is to make so many cars a day run from midnight to midnight, with full shelves at the start.
pub fn day(line: &Line, wanted: f64, incident: &Incident, seed: u64) -> Day {
    let (step, (fault, size)) = (1.0 / (24 * READINGS) as f64, incident.fault);
    let healthy = line.limits();
    let broken = fault.on(line, size);
    let limits = broken.limits();
    let (mut shelf, mut left) = (line.shelves, 0.0);
    let suspects = Suspects::new(line, wanted);
    let mut day = Day { shelves: vec![shelf], cars: vec![0.0], found: None, waited: None, missing: 0.0 };
    for n in 0..HOURS * READINGS {
        let hour = n as f64 / READINGS as f64;
        let is_broken = (incident.hours[0]..incident.hours[1]).contains(&hour);
        let limits = if is_broken { limits } else { healthy };
        let mills = limits[..3].iter().map(|limit| limit.1).fold(f64::INFINITY, f64::min);
        // Mills only make up for what is missing on the shelves.
        let made = mills.min(wanted + (line.shelves - shelf) / step);
        let built = wanted.min(limits[3].1).min(made + shelf / step);
        if built < wanted * (1.0 - 1e-9) {
            day.waited = day.waited.or(Some(hour));
        }
        shelf += (made - built) * step;
        left += built * step;
        day.shelves.push(shelf);
        day.cars.push(left);
        if is_broken && day.found.is_none() {
            let seen = line.with(fault, size, wanted).noisy(seed + n as u64);
            if suspects.diagnose(&seen).fault.is_some_and(|(found, _)| found == fault) {
                day.found = Some(hour + 1.0 / READINGS as f64);
            }
        }
    }
    day.missing = wanted.min(healthy.iter().map(|limit| limit.1).fold(f64::INFINITY, f64::min)) - left;
    day
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_shelves_bridge_a_day_for_a_line_that_makes_one_car() {
        let incident = Incident { fault: (Fault::Water, 0.8), hours: [8.0, 20.0] };
        let day = day(&Line::demo(), 1.0, &incident, 1);
        assert_eq!(day.waited, None);
        assert!(day.missing.abs() < 1e-6 && day.found.is_some_and(|hour| hour < 9.0), "{day:?}");
        assert_eq!(day.cars.len(), 24 * READINGS + 1);
    }

    /// The faster the line, the less its shelves help: they hold the same number of cars.
    #[test]
    fn a_fast_line_runs_dry_within_hours() {
        let line = Line { renewed: 0.02, ..Line::demo() };
        let incident = Incident { fault: (Fault::Mills, 0.9), hours: [8.0, 14.0] };
        let day = day(&line, 24.0, &incident, 1);
        assert!(day.waited.is_some_and(|hour| (8.0..11.0).contains(&hour)), "{day:?}");
        assert!(day.missing > 1.0 && day.missing < 6.0, "{}", day.missing);
        // Nothing is lost: what left has been made, or was on the shelves.
        assert!(day.shelves.iter().all(|shelf| *shelf >= -1e-9));
    }

    #[test]
    fn without_a_fault_nothing_happens() {
        let incident = Incident { fault: (Fault::Arms, 0.0), hours: [8.0, 9.0] };
        let day = day(&Line::demo(), 1.0, &incident, 3);
        assert!(day.found.is_none() && day.missing.abs() < 1e-6, "{day:?}");
    }
}
