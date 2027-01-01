//! Electricity for a machine that makes cars, and what could supply it.

use serde::Serialize;

use crate::{Factory, carbon::FromAir, energy::EnergyLedger, recycle::Recycler};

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
        self.watts(mass / crate::mill::DAY) * crate::mill::DAY
    }

    /// Steady power at this many kg/s, including standby heating for an operating recycler.
    pub fn watts(self, mass: f64) -> f64 {
        match self {
            Self::Used => {
                let used = EnergyLedger::from_blocks(&Factory::demo());
                let recycler = Recycler::default();
                mass * recycler.close(&EnergyLedger::demo(), &used).energy
                    + crate::recycle::furnace(mass * (1.0 - recycler.reuse)).heater
            }
            Self::New => mass * EnergyLedger::demo().total(),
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
    use crate::{heat, plan::CAR};

    const DAY: f64 = 86_400.0;

    /// What the list of gaps says about a machine that makes a car a day.
    #[test]
    fn a_car_a_day_needs_a_roof_or_three_wind_turbines() {
        let day = |source: Source| source.electricity(CAR) / DAY;
        assert!((75e3..85e3).contains(&day(Source::Used)), "{} W", day(Source::Used));
        assert!((0.32e6..0.35e6).contains(&Supply::of(day(Source::Used)).solar));
        assert!((2.3e6..2.6e6).contains(&day(Source::New)), "{} W", day(Source::New));
        assert!((1.65..1.8).contains(&Supply::of(day(Source::New)).turbines));
        assert!((3.9e6..4.2e6).contains(&day(Source::Air)), "{} W", day(Source::Air));
        // The narrator says three.
        let turbines = Supply::of(day(Source::Air)).turbines;
        assert!((2.8..3.1).contains(&turbines), "{turbines}");
        assert!((16e6..17e6).contains(&Supply::of(day(Source::Air)).solar));
    }

    /// The same for a car every 30 seconds.
    #[test]
    fn only_thousands_of_machines_need_reactors() {
        let often = |source: Source| Supply::of(source.watts(CAR / 30.0)).reactors;
        assert!(often(Source::Used) < 0.25);
        assert!((6.4..7.3).contains(&often(Source::New)), "{}", often(Source::New));
        assert!((11.0..11.8).contains(&often(Source::Air)), "{}", often(Source::Air));
    }

    /// One wall can cool the mills that replace what fails in 50 cars a day.
    #[test]
    fn with_used_blocks_dozens_of_machines_do_the_work_of_thousands() {
        let replaced = 1.0 - Recycler::default().reuse;
        assert!((DAY / heat::pace_with_used(replaced) - 50.0).abs() < 1e-6);
        assert!((57.0..58.0).contains(&(heat::walls_for(30.0) * replaced)));
    }
}
