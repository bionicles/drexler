//! Whether small machine parts are stiff enough: how far heat shakes them, and when they stick to what is beside them.

use crate::units::{T_ROOM, thermal_rms};

/// How a rod or a plate is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// At one end, with the load at the other.
    AtOneEnd,
    /// At both ends, with the load in the middle.
    AtBothEnds,
}

/// A straight part that is thin compared to its length. SI units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beam {
    /// Between its supports, or from its support to its free end.
    pub length: f64,
    /// Second moment of its cross-section, m⁴.
    pub inertia: f64,
    /// Stiffness of what it is made of, Pa.
    pub modulus: f64,
    /// How it is held.
    pub held: Held,
}

/// Second moment of a round rod.
pub fn round(radius: f64) -> f64 {
    0.25 * std::f64::consts::PI * radius.powi(4)
}

/// Second moment of a flat bar that bends across its `height`.
pub fn flat(width: f64, height: f64) -> f64 {
    width * height.powi(3) / 12.0
}

impl Beam {
    /// How far it bends in the middle if so much `force` is spread evenly along it, and it is held firmly at both ends, m.
    pub fn sags(&self, force: f64) -> f64 {
        0.5 * force / self.stiffness()
    }

    /// Force that bends it by a metre, N/m.
    pub fn stiffness(&self) -> f64 {
        let factor = match self.held {
            Held::AtOneEnd => 3.0,
            Held::AtBothEnds => 192.0,
        };
        factor * self.modulus * self.inertia / self.length.powi(3)
    }

    /// How far heat moves it along one axis at room temperature, m: root of the mean square.
    pub fn wobble(&self) -> f64 {
        thermal_rms(self.stiffness(), T_ROOM)
    }
}

/// How long a plate `thickness` metres thick may stick out, or how far it may span, before it stays stuck to a face `gap`
/// metres away once it has touched it. `energy` is that of the contact, J/m².
///
/// Between its support and where it sticks, the plate bends like an S. The longer that stretch s, the less it pulls:
/// its energy is E·t³·g²/(2s³) for each metre of width. It comes loose if it gains more by that than the contact holds.
/// A plate held at both ends has two such stretches.
pub fn sticks_beyond(held: Held, thickness: f64, gap: f64, modulus: f64, energy: f64) -> f64 {
    let stretch = (1.5 * modulus * gap * gap * thickness.powi(3) / energy).powf(0.25);
    match held {
        Held::AtOneEnd => stretch,
        Held::AtBothEnds => 2.0 * stretch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::joint::{DIAMOND_MODULUS, Faces};

    /// The shaft that we first drew for the drums: too thin by far. The one drawn now is tested where it is drawn.
    #[test]
    fn a_thin_shaft_shakes_much_further_than_a_tool_may_miss() {
        let shaft =
            Beam { length: 13e-9, inertia: round(0.38e-9), modulus: DIAMOND_MODULUS, held: Held::AtOneEnd };
        assert!((0.02..0.03).contains(&shaft.stiffness()), "{} N/m", shaft.stiffness());
        assert!((0.38e-9..0.45e-9).contains(&shaft.wobble()), "{} m", shaft.wobble());
    }

    #[test]
    fn thin_tongues_stay_stuck() {
        let reach = |thickness: f64| {
            sticks_beyond(Held::AtOneEnd, thickness, 1e-9, DIAMOND_MODULUS, Faces::clean().energy)
        };
        assert!((6e-9..8e-9).contains(&reach(0.5e-9)), "{}", reach(0.5e-9));
        assert!(reach(4.0 * 0.5e-9) > 2.8 * reach(0.5e-9));
    }
}
