//! Prescribed rigid motion of the tool handle.

use glam::DVec3;

/// A fixed straight line about which something turns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hinge {
    /// A point on the line, Å.
    pub point: DVec3,
    /// Its direction, a unit vector. Turns are right-handed about it.
    pub axis: DVec3,
}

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
    /// Turn about a hinge at a cruise rate, with linear ramps of the rate at both ends.
    Turn {
        /// Where the hinge is.
        hinge: Hinge,
        /// Angle over the whole leg, rad.
        angle: f64,
        /// Cruise rate, rad/fs.
        rate: f64,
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

/// Time to cover `distance` at a cruise `speed`, ramps included.
fn ramped_duration(distance: f64, speed: f64) -> f64 {
    assert!(distance >= speed * RAMP, "leg too short to reach its cruise speed");
    distance / speed + RAMP
}

/// Part of `distance` covered `t` fs into the leg, clamped to its ends.
fn ramped(distance: f64, speed: f64, t: f64) -> f64 {
    let duration = ramped_duration(distance, speed);
    let t = t.clamp(0.0, duration);
    let from_rest = |t: f64| 0.5 * speed * t * t / RAMP;
    if t < RAMP {
        from_rest(t)
    } else if t > duration - RAMP {
        distance - from_rest(duration - t)
    } else {
        speed * (t - 0.5 * RAMP)
    }
}

impl Leg {
    fn duration(self) -> f64 {
        match self {
            Self::Move { by, speed } => ramped_duration(by.length(), speed),
            Self::Turn { angle, rate, .. } => ramped_duration(angle, rate),
            Self::Hold(time) => time,
        }
    }

    /// Displacement `t` fs into the leg, clamped to its ends.
    fn displacement(self, t: f64) -> DVec3 {
        match self {
            Self::Move { by, speed } => by.normalize() * ramped(by.length(), speed, t),
            Self::Turn { .. } | Self::Hold(_) => DVec3::ZERO,
        }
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

    /// Straight displacement from the start of the path after `t` fs.
    pub fn displacement(&self, t: f64) -> DVec3 {
        let mut start = 0.0;
        let mut total = DVec3::ZERO;
        for leg in &self.legs {
            total += leg.displacement(t - start);
            start += leg.duration();
        }
        total
    }

    /// The hinge in use between the times `from` and `to`, fs, and the angle turned about it, if
    /// there is any. The two times must be closer together than any two turns.
    pub fn turn(&self, from: f64, to: f64) -> Option<(Hinge, f64)> {
        let mut start = 0.0;
        for leg in &self.legs {
            if let Leg::Turn { hinge, angle, rate } = *leg {
                let turned = ramped(angle, rate, to - start) - ramped(angle, rate, from - start);
                if turned != 0.0 {
                    return Some((hinge, turned));
                }
            }
            start += leg.duration();
        }
        None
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

    #[test]
    fn turning_and_lifting_follow_each_other() {
        let hinge = Hinge { point: DVec3::X, axis: DVec3::Y };
        let lift = Leg::Move { by: DVec3::Z, speed: 0.001 };
        let path = Path::new(vec![Leg::Turn { hinge, angle: 0.5, rate: 0.001 }, lift]);
        assert!((path.duration() - 1900.0).abs() < 1e-9);
        let turned: f64 =
            (0..1900).filter_map(|t| path.turn(f64::from(t), f64::from(t + 1))).map(|(_, angle)| angle).sum();
        assert!((turned - 0.5).abs() < 1e-12);
        assert_eq!(path.displacement(700.0), DVec3::ZERO);
        assert_eq!(path.turn(700.0, 1900.0), None);
        assert!((path.displacement(1900.0).z - 1.0).abs() < 1e-12);
    }
}
