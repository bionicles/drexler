//! Mills and presses that break for good. A shelf whose works have stopped gets no more blocks, so every car that is built after
//! it has run empty has the same holes.

use serde::{Deserialize, Serialize};

use super::works::{MILLS, ROWS, STAGES};
use crate::{
    Factory,
    heat::{FILL, MILL_DENSITY},
    mill::{BELT, MILL_FRONT},
};

/// Breaks in a year for every cubic metre of machinery. From an old estimate for natural radiation. Wear could be worse, and
/// nobody has measured either.
const BREAKS: f64 = 0.03e18;
/// Share of the room of a press that is solid.
const PRESS_FILL: f64 = 0.1;
const YEAR: f64 = 365.25;

/// How the mills are looked after.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Care {
    /// Mills that wait beside every nine, and take over if one breaks.
    pub spares: usize,
    /// Days until all mills and presses are replaced by new ones.
    pub renewed: f64,
}

impl Care {
    /// Share of the shelves that get no more blocks so many `days` after everything was new.
    pub fn silent(&self, days: f64) -> f64 {
        let years = days / YEAR;
        let broken = 1.0 - (-BREAKS * MILL_FRONT * BELT * FILL * years).exp();
        // A press stops if more of its mills are broken than there are spares.
        let all = ROWS + self.spares;
        let enough: f64 = (0..=self.spares).map(|n| choose(all, n) * chance(broken, n, all)).sum();
        // Neither do presses have spares.
        let presses: f64 = (1..=STAGES).map(|stage| press(stage) * ROWS.pow(stage - 1) as f64).sum();
        1.0 - enough.powi((MILLS / ROWS) as i32) * (-BREAKS * PRESS_FILL * presses * years).exp()
    }

    /// The share just before they are replaced.
    pub fn worst(&self) -> f64 {
        self.silent(self.renewed)
    }

    /// Days until so large a share of the shelves gets nothing.
    pub fn lasts(&self, share: f64) -> f64 {
        let (mut low, mut high) = (0.0, 100.0 * YEAR);
        for _ in 0..50 {
            let days = 0.5 * (low + high);
            if self.silent(days) < share { low = days } else { high = days }
        }
        low
    }
}

/// What all mills of a factory weigh, kg.
pub fn weight() -> f64 {
    let [_, height, width] = Factory::demo().chamber;
    height * width * BELT * MILL_DENSITY
}

/// Room of a press, m³. The first stage is behind the shelf.
fn press(stage: u32) -> f64 {
    let factory = Factory::demo();
    let shrunk = f64::from(factory.ratio).powi((factory.stages - 1 + stage) as i32);
    factory.chamber.iter().map(|side| side / shrunk).product()
}

fn chance(broken: f64, n: usize, all: usize) -> f64 {
    broken.powi(n as i32) * (1.0 - broken).powi((all - n) as i32)
}

fn choose(all: usize, n: usize) -> f64 {
    (0..n).map(|k| (all - k) as f64 / (k + 1) as f64).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the list of gaps says.
    #[test]
    fn mills_are_so_light_that_one_can_renew_them_all_the_time() {
        assert!((0.8..1.1).contains(&weight()), "{} kg", weight());
        let [bare, spared] = [0, 1].map(|spares| Care { spares, renewed: 7.0 });
        // Without spares, one shelf in a hundred is empty after ten days. With them, it takes years.
        assert!((9.0..13.0).contains(&bare.lasts(0.01)), "{} days", bare.lasts(0.01));
        assert!(bare.worst() < 0.01 && spared.lasts(0.01) > 1.5 * YEAR, "{} days", spared.lasts(0.01));
        // Even if things break a hundred times as often as we think, renewing every day would do with a spare.
        assert!(spared.silent(100.0) < 0.002, "{}", spared.silent(100.0));
    }

    #[test]
    fn nothing_is_broken_at_first_and_everything_in_the_end() {
        let care = Care { spares: 1, renewed: 30.0 };
        assert_eq!(care.silent(0.0), 0.0);
        assert!(care.silent(1e6) > 0.999);
        let shares = [1.0, 10.0, 100.0, 1000.0].map(|days| care.silent(days));
        assert!(shares.windows(2).all(|pair| pair[0] < pair[1]), "{shares:?}");
    }
}
