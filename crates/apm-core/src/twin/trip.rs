//! What happens when a film of water runs dry, and a stop that lets go of the drive by itself before the mills get too hot.
//!
//! Mills are thinner than a hair and hold little heat. Without water, they warm up far faster than any pump or computer elsewhere
//! could react. So the stop has to sit among them, where they are hottest, and to need
//! nothing but the heat: a [`Bubble`] that swells.

use serde::Serialize;

use super::{Line, ZERO};
use crate::{
    heat::{DIAMOND_DENSITY, DIAMOND_HEAT, FILL, conducts},
    joint::DIAMOND_MODULUS,
    mill::{DAY, LONG_BELT, MAX_LAYERS, MILL_FRONT, PAIRS_PER_TILE, TILES, TOOLS_AROUND},
    units::{EV, thermal_energy},
};

/// Heat that warms the mills on a square metre of wall by 1 K, J.
pub(super) const HEAT: f64 = FILL * DIAMOND_DENSITY * DIAMOND_HEAT * LONG_BELT;
/// The most that one loaded tool can still give off, J: more than any of its steps does.
const LOADED: f64 = 5.0 * EV;

/// A place on the wall whose film of water is gone, while the mills go on.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Dry {
    /// How fast the mills there get warmer, K/s.
    pub warming: f64,
    /// Seconds until the hottest of them are as hot as we allow.
    pub patience: f64,
    /// By how much the mills still get warmer after the drive has let go, K, from what is on their tools.
    pub after: f64,
}

impl Line {
    /// A film runs dry where the water leaves the wall: there it is hottest. The mills make so many `cars` a day.
    pub fn dry(&self, cars: f64) -> Dry {
        let reading = self.forecast(cars);
        // Losing water during a long run is worse than losing it during a pause.
        let kilograms = reading.tools / self.rate(1.0);
        let [height, width] = Self::wall();
        let flux = (self.heat - crate::energy::EXTERNAL) * kilograms / (DAY * height * width * self.walls);
        let warming = flux / HEAT;
        if warming <= 0.0 {
            return Dry { warming: 0.0, patience: f64::INFINITY, after: 0.0 };
        }
        let tools = PAIRS_PER_TILE * MAX_LAYERS * TOOLS_AROUND * TILES[1] / MILL_FRONT;
        // Insulated ends after water loss. Expand the initial parabolic profile in cosines
        // (Carslaw & Jaeger, 1959, Conduction of Heat in Solids, ch. 3).
        let tau = HEAT * LONG_BELT / conducts();
        let hottest = |time: f64| {
            let remaining: f64 = (1..=64)
                .map(|n| {
                    let a = (f64::from(n) * std::f64::consts::PI).powi(2);
                    2.0 * (-1f64).powi(n + 1) * (-a * time / tau).exp() / a
                })
                .sum();
            reading.water[1] + warming * (time + tau * (remaining - 1.0 / 6.0))
        };
        let (mut lo, mut hi) = (0.0, tau + (self.water[1] - reading.water[1]) / warming);
        for _ in 0..50 {
            let mid = (lo + hi) / 2.0;
            if hottest(mid) < self.water[1] {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Dry { warming, patience: hi, after: 0.5 * tools * self.solid * LOADED / HEAT }
    }
}

/// A flat cell of diamond with a little liquid hexane in it, and no air. Above its lid is a sealed gas that presses as hard as the vapour does on a usual
/// day. When it gets warmer, the vapour wins, the thin lid bulges, and that lifts a tooth out of the drive of the mills around it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Bubble {
    /// Half the width of the lid, which is round, m.
    pub radius: f64,
    /// How thick the lid is, m.
    pub lid: f64,
    /// At how many °C both sides press equally hard.
    pub flat: f64,
}

/// Operating ceiling leaves travel for thermal noise.
pub const RUN: f64 = 72.0;
/// Stroke that releases the drive, m.
pub const TOOTH: f64 = 1e-9;
/// One for every two hundred mills or so: it is not quite half a micron wide.
pub const BUBBLE: Bubble = Bubble { radius: 220e-9, lid: 1.5e-9, flat: 70.5 };

impl Bubble {
    /// Pressure of the vapour over liquid hexane at so many °C, Pa: Antoine's equation, from measured values.
    pub fn vapour(celsius: f64) -> f64 {
        const TORR: f64 = 133.322;
        TORR * 10f64.powf(6.87601 - 1171.17 / (224.41 + celsius))
    }
    /// Stiffness of the lid against bending, J.
    fn bending(&self) -> f64 {
        const POISSON: f64 = 0.1;
        DIAMOND_MODULUS * self.lid.powi(3) / (12.0 * (1.0 - POISSON * POISSON))
    }
    /// How high the middle of the lid is at so many °C, m. A clamped plate bends at first, and once it bulges by about its own thickness, it also has to
    /// stretch (Timoshenko).
    pub fn lifts(&self, celsius: f64) -> f64 {
        self.loaded(celsius, 0.0)
    }

    /// Lift under a central resisting force, N. The pressure does work on one third
    /// of the disc area per metre of centre travel, for a clamped plate.
    pub fn loaded(&self, celsius: f64, force: f64) -> f64 {
        const STRETCHES: f64 = 0.488;
        let load = 3.0 * force / (std::f64::consts::PI * self.radius.powi(2));
        let gas = Self::vapour(self.flat) * (celsius + ZERO) / (self.flat + ZERO);
        // A clamped circular lid sweeps one third of its peak lift times its area.
        // Design a 30 nm sealed backing space. Tooth load still needs measuring.
        let depth = 30e-9;
        let factor = self.radius.powi(4) / (64.0 * self.bending() * self.lid);
        let mut high: f64 = 0.0;
        for _ in 0..12 {
            let volume = 1.0 - high * self.lid / (3.0 * depth);
            let off = high + STRETCHES * high.powi(3) - (Self::vapour(celsius) - gas / volume - load) * factor;
            let slope =
                1.0 + 3.0 * STRETCHES * high * high + factor * gas * self.lid / (3.0 * depth * volume * volume);
            high -= off / slope;
        }
        high * self.lid
    }
    /// How far heat shakes the middle of the lid, m.
    pub fn trembles(&self, celsius: f64) -> f64 {
        let stiffness = 16.0 * std::f64::consts::PI * self.bending() / (self.radius * self.radius);
        (thermal_energy(celsius + ZERO) / stiffness).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the list of gaps says about a film that runs dry.
    #[test]
    fn mills_without_water_are_too_hot_within_a_blink() {
        assert!(Line::demo().dry(0.0).patience.is_infinite());
        let dry = Line::demo().dry(1.0);
        println!("{dry:?}");
        let headroom = Line::demo().water[1] - Line::demo().forecast(1.0).water[1];
        assert!(dry.patience > headroom / dry.warming);
        assert!(dry.after < 1.0, "{dry:?}");
    }

    /// A tooth a nanometre high has to come out at the limit, but neither on a usual day nor by the shaking of heat.
    #[test]
    fn a_bubble_lets_go_of_the_drive_in_time() {
        assert!((Bubble::vapour(68.7) / 101_325.0 - 1.0).abs() < 0.01, "hexane boils at 68.7 °C");
        let line = Line::demo();
        let after = line.dry(1.0).after;
        // Allocate ten piconewtons to the trigger. The tooth must be unloaded by the drive.
        let hot = BUBBLE.loaded(line.water[1] - after, 10e-12);
        println!("loaded lift {hot}, at run {} +/- {}", BUBBLE.lifts(RUN), BUBBLE.trembles(RUN));
        assert!(hot > TOOTH && BUBBLE.lifts(RUN) + 3.0 * BUBBLE.trembles(RUN) < TOOTH);
        assert!(BUBBLE.lifts(line.water[0]) < 0.0);
        assert!(BUBBLE.trembles(75.0) < 0.15 * hot, "{} m", BUBBLE.trembles(75.0));
    }
}
