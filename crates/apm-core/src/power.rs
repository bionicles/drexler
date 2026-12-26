//! Electricity for a machine that makes cars, and what could supply it.

use serde::Serialize;

use crate::{
    Factory,
    carbon::FromAir,
    energy::{BONDING_PER_KG, EnergyLedger},
    mill::Purifier,
    recycle::Recycler,
};

/// Where the blocks of a product come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Source {
    /// An old product. The few blocks that fail go through the oven, and are made anew.
    Used,
    /// The mills, with acetylene from a pipe.
    New,
    /// The mills, with acetylene from the air: see [`crate::carbon`].
    Air,
}

impl Source {
    /// Electricity for a product of `mass` kilograms, J.
    pub fn electricity(self, mass: f64) -> f64 {
        match self {
            Self::Used => {
                let factory = Factory::demo();
                let new = EnergyLedger::from_feedstock(&factory, &Purifier::default());
                mass * Recycler::default().close(&new, &EnergyLedger::from_blocks(&factory)).energy
            }
            Self::New => mass * BONDING_PER_KG,
            Self::Air => FromAir::of(mass).electricity,
        }
    }
}

/// What it takes to supply so many watts, day and night, on average.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Supply {
    /// Solar panels, W at their best.
    pub solar: f64,
    /// Wind turbines on land, as large as those built in the United States in 2023.
    pub turbines: f64,
    /// Large nuclear reactors.
    pub reactors: f64,
}

impl Supply {
    /// Share of its best that a plant gives over a year: sun, wind and uranium.
    const SHARES: [f64; 3] = [0.24, 0.40, 0.92];
    /// Of one wind turbine, and of one reactor, W.
    const LARGEST: [f64; 2] = [3.4e6, 1.1e9];

    /// For so many `watts`.
    pub fn of(watts: f64) -> Self {
        let [solar, wind, uranium] = Self::SHARES.map(|share| watts / share);
        let [turbine, reactor] = Self::LARGEST;
        Self { solar, turbines: wind / turbine, reactors: uranium / reactor }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heat;

    const CAR: f64 = 1300.0;
    const DAY: f64 = 86_400.0;

    /// What the list of gaps says about a machine that makes a car a day.
    #[test]
    fn a_car_a_day_needs_a_roof_or_two_wind_turbines() {
        let day = |source: Source| source.electricity(CAR) / DAY;
        assert!((23e3..26e3).contains(&day(Source::Used)), "{} W", day(Source::Used));
        assert!((0.09e6..0.11e6).contains(&Supply::of(day(Source::Used)).solar));
        assert!((449e3..453e3).contains(&day(Source::New)));
        assert!(Supply::of(day(Source::New)).turbines < 1.0);
        assert!((2.0e6..2.2e6).contains(&day(Source::Air)), "{} W", day(Source::Air));
        // The narrator says two.
        let turbines = Supply::of(day(Source::Air)).turbines;
        assert!((1.4..2.0).contains(&turbines), "{turbines}");
        assert!((8.0e6..9.5e6).contains(&Supply::of(day(Source::Air)).solar));
    }

    /// The same for a car every 30 seconds.
    #[test]
    fn only_thousands_of_machines_need_reactors() {
        let often = |source: Source| Supply::of(source.electricity(CAR) / 30.0).reactors;
        assert!(often(Source::Used) < 0.1);
        assert!((1.0..1.5).contains(&often(Source::New)), "{}", often(Source::New));
        assert!((5.5..6.5).contains(&often(Source::Air)), "{}", often(Source::Air));
    }

    /// One wall can cool the mills that replace what fails in 50 cars a day.
    #[test]
    fn with_used_blocks_dozens_of_machines_do_the_work_of_thousands() {
        let replaced = 1.0 - Recycler::default().reuse;
        assert!((DAY / heat::pace_with_used(replaced) - 50.0).abs() < 1e-6);
        assert!((57.0..58.0).contains(&(heat::walls_for(30.0) * replaced)));
    }
}
