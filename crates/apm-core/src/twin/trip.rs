//! What happens when a film of water runs dry, and a stop that lets go of the drive by itself before the mills get too hot.
//!
//! Mills are thinner than a hair and hold little heat. Without water, they warm up far faster than any pump or computer elsewhere
//! could react. So the stop has to sit among them, and to need nothing but the heat: a [`Bubble`] that swells.

use serde::Serialize;

use super::{Line, ZERO};
use crate::{
    heat::{DIAMOND_DENSITY, DIAMOND_HEAT, FILL, Jacket, load},
    joint::DIAMOND_MODULUS,
    mill::{BELT, DAY, FILLED, LAYERS, MILL_FRONT, PAIRS_PER_TILE, TILES, TOOLS_AROUND},
    units::{EV, thermal_energy},
};

/// Heat that warms the mills on a square metre of wall by 1 K, J.
const HEAT: f64 = FILL * DIAMOND_DENSITY * DIAMOND_HEAT * BELT;
/// The most that one loaded tool can still give off, J: more than any of its steps does.
const LOADED: f64 = 5.0 * EV;

/// A place on the wall whose film of water is gone, while the mills go on.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Dry {
    /// How fast the mills there get warmer, K/s.
    pub warming: f64,
    /// Seconds until the hottest of them are as hot as we allow.
    pub patience: f64,
    /// Seconds that heat takes from one end of a mill to the other, if its joints conduct like glass.
    pub spreading: f64,
    /// By how much the mills still get warmer after the drive has let go, K, from what is on their tools.
    pub after: f64,
}

impl Line {
    /// A film runs dry where the water leaves the wall: there it is hottest. The mills make so many `cars` a day.
    pub fn dry(&self, cars: f64) -> Dry {
        const GLASS: f64 = 1.0;
        let kilograms = cars * self.car * self.renewed;
        let more = self.heat / crate::energy::BONDING_PER_KG;
        let [height, width] = Self::wall();
        let flux = more * load(kilograms, DAY) / (height * width * self.walls);
        let [length, speed] = self.film;
        let jacket = Jacket { flux, length, speed, ..Jacket::behind([height, width], kilograms, DAY) };
        let hottest = self.water[0] + jacket.warming() + jacket.film() + jacket.inside(BELT);
        let warming = flux / HEAT;
        let tools = PAIRS_PER_TILE * LAYERS * TOOLS_AROUND * TILES[1] / MILL_FRONT;
        Dry {
            warming,
            patience: (self.water[1] - hottest) / warming,
            spreading: 4.0 * HEAT * BELT / (GLASS * std::f64::consts::PI.powi(2)),
            // Half of the tools are on their way from the roller to the block.
            after: 0.5 * tools * FILLED * LOADED / HEAT,
        }
    }
}

/// A flat cell of diamond with a little liquid hexane in it, and no air. Its lid is so thin that it bulges when the vapour gets
/// warmer, and that lifts a tooth out of the drive of the mills around it. Metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Bubble {
    /// Half the width of the lid, which is round.
    pub radius: f64,
    /// How thick the lid is.
    pub lid: f64,
}

/// One for every hundred mills or so: it is a third of a micron wide.
pub const BUBBLE: Bubble = Bubble { radius: 150e-9, lid: 1.5e-9 };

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
    /// How far the middle of the lid rises between two temperatures, °C. For a clamped plate that bulges by less than its thickness.
    pub fn lifts(&self, [cool, warm]: [f64; 2]) -> f64 {
        (Self::vapour(warm) - Self::vapour(cool)) * self.radius.powi(4) / (64.0 * self.bending())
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
        let dry = Line::demo().dry(1.0);
        println!("{dry:?}");
        assert!((900.0..1000.0).contains(&dry.warming), "{dry:?}");
        assert!((0.015..0.025).contains(&dry.patience), "{dry:?}");
        // The heat gets from one end of a mill to a stop at the other in a tenth of that time.
        assert!(dry.spreading < 0.15 * dry.patience, "{dry:?}");
        assert!(dry.after < 1.0, "{dry:?}");
        // With as much heat as in the sum of our own steps, there is less time.
        let hotter = Line { heat: crate::energy::our_steps(0.0), ..Line::demo() }.dry(1.0);
        println!("{hotter:?}");
        assert!((0.004..0.012).contains(&hotter.patience), "{hotter:?}");
    }

    /// A tooth a nanometre high has to come out, but neither on a usual day nor by the shaking of heat.
    #[test]
    fn a_bubble_lets_go_of_the_drive_in_time() {
        assert!((Bubble::vapour(68.7) / 101_325.0 - 1.0).abs() < 0.01, "hexane boils at 68.7 °C");
        let [usual, hot] = [58.0, 70.0].map(|celsius| BUBBLE.lifts([45.0, celsius]));
        println!("{usual} {hot}");
        assert!(hot - usual > 0.6e-9 && hot < BUBBLE.lid * 1.1, "{usual} {hot} m");
        assert!(BUBBLE.trembles(70.0) < 0.15 * (hot - usual), "{} m", BUBBLE.trembles(70.0));
    }
}
