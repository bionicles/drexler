//! Prescribed rigid motion of the tool handle.

use glam::DVec3;

/// One stage of a [`Path`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leg {
    /// Straight move at a cruise speed in Å/fs, with linear speed ramps at both ends.
    Move {
        /// Displacement over the whole leg, Å.
        by: DVec3,
        /// Cruise speed, Å/fs.
        speed: f64,
    },
    /// Stand still for a time in fs.
    Hold(f64),
}

/// A sequence of legs, giving the handle's displacement as a function of time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    legs: Vec<Leg>,
}

/// Time over which the handle speeds up and slows down, fs.
const RAMP: f64 = 200.0;

impl Leg {
    fn duration(self) -> f64 {
        match self {
            Self::Move { by, speed } => {
                assert!(by.length() >= speed * RAMP, "leg too short to reach its cruise speed");
                by.length() / speed + RAMP
            }
            Self::Hold(time) => time,
        }
    }

    /// Displacement `t` fs into the leg, clamped to its ends.
    fn displacement(self, t: f64) -> DVec3 {
        let Self::Move { by, speed } = self else {
            return DVec3::ZERO;
        };
        let duration = self.duration();
        let t = t.clamp(0.0, duration);
        let ramped = |t: f64| 0.5 * speed * t * t / RAMP;
        let travelled = if t < RAMP {
            ramped(t)
        } else if t > duration - RAMP {
            by.length() - ramped(duration - t)
        } else {
            speed * (t - 0.5 * RAMP)
        };
        by.normalize() * travelled
    }
}

impl Path {
    /// Runs the legs one after the other.
    pub fn new(legs: Vec<Leg>) -> Self {
        Self { legs }
    }

    /// Total time, fs.
    pub fn duration(&self) -> f64 {
        self.legs.iter().map(|leg| leg.duration()).sum()
    }

    /// Displacement from the start of the path after `t` fs.
    pub fn displacement(&self, t: f64) -> DVec3 {
        let mut start = 0.0;
        let mut total = DVec3::ZERO;
        for leg in &self.legs {
            total += leg.displacement(t - start);
            start += leg.duration();
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_is_continuous_and_respects_its_speed() {
        let speed = 0.001;
        let down = Leg::Move { by: DVec3::new(0.0, 0.0, -3.0), speed };
        let up = Leg::Move { by: DVec3::new(0.0, 0.0, 5.0), speed };
        let path = Path::new(vec![down, Leg::Hold(500.0), up]);
        assert!((path.duration() - 8900.0).abs() < 1e-9);
        let mut last = path.displacement(0.0);
        assert_eq!(last, DVec3::ZERO);
        for step in 1..=9000 {
            let now = path.displacement(f64::from(step));
            assert!(now.distance(last) <= speed * (1.0 + 1e-9));
            last = now;
        }
        assert!((last.z - 2.0).abs() < 1e-12);
    }
}
