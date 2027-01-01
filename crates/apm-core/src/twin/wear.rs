//! Mills and presses that break for good. A shelf whose works have stopped gets no more blocks, so every car that is built after
//! it has run empty has the same holes.

use serde::{Deserialize, Serialize};

use super::works::{MILLS, ROWS, STAGES};
use crate::{
    Factory,
    heat::{DIAMOND_DENSITY, FILL, MILL_DENSITY},
    mill::{LONG_BELT, MILL_FRONT},
    units::EV,
};

/// What natural radiation leaves in a year in each kilogram, J, from the ground and from space.
const DOSE: f64 = 1e-3;

/// Flaws per 100 eV that disable 2% of blocks of this mass after fifteen years.
/// Independent hits with one disabling hit sufficient (Poisson model).
pub fn limit(mass: f64) -> f64 {
    -(0.98_f64).ln() * 100.0 * EV / (mass * DOSE * 15.0)
}
/// Mass of the motor block in the demo bill, kg.
pub fn motor_mass() -> f64 {
    let motor = crate::MaterialId::Motor.get();
    crate::BuildPlan::block_volume(&Factory::demo()) * motor.lattice(motor.fill).density()
}
/// Hydrogens that it knocks off faces for every 100 eV in one scenario. That energy sets eight electrons loose in diamond. We reckon as if each got to a
/// face while it is still fast: there, one with 5 eV takes a hydrogen along in one of 120 cases, by a chance measured for each place of
/// 5 ± 2.6 × 10⁻¹⁸ cm² (Goeden and Dollinger, Applied Physics Letters, 2002).
// Two sites on a square of the (100) face.
const KNOCKED_OFF: f64 = 8.0 * 5e-22 * 2.0 / (crate::mill::DIAMOND * crate::mill::DIAMOND);
/// Breaks in a year for every cubic metre of solid diamond in small parts, if every hydrogen that is lost breaks something in this scenario. Drexler's
/// own estimate, up to 0.03 for a cubic micron, is twice that. It counts all kinds of damage together, without any shield (Nanosystems,
/// 1992, section 6.7, as quoted in jetpress.org/volume13/Nanofactory.htm). Wear could be worse, and nobody has measured either.
pub const BREAKS: f64 = KNOCKED_OFF / (100.0 * EV) * DOSE * DIAMOND_DENSITY;
/// Atoms that radiation knocks out of place or turns into others, in a year for every cubic metre of solid diamond. Half of it is neutrons from
/// space, at sea level (flux: doi.org/10.1109/TNS.2004.839134), and nearly all of the rest is carbon-14 in carbon from the air. Gamma
/// rays hardly do that: fast electrons leave 1.5 empty places for each centimetre of their way.
pub const OUT_OF_PLACE: f64 = 5.8e13;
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
        let broken = 1.0 - (-BREAKS * MILL_FRONT * LONG_BELT * FILL * years).exp();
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
    height * width * LONG_BELT * MILL_DENSITY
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
        println!("mill mass {} kg", weight());
        let [bare, spared] = [0, 1].map(|spares| Care { spares, renewed: 7.0 });
        // Without spares, one shelf in a hundred is empty after six days. With one for every nine mills, it takes more than a year.
        println!("days to 1% {:?}, limit {}", [bare, spared].map(|c| c.lasts(0.01)), limit(motor_mass()));
        assert!(bare.lasts(0.01) < spared.lasts(0.01));
        assert!(spared.lasts(0.01) > 30.0);
        // If only atoms out of place break a mill, they last far longer, even without spares.
        let rarely = bare.lasts(0.01) * BREAKS / OUT_OF_PLACE / YEAR;
        assert!(rarely > 1.0, "{rarely} years");
        // Even if things break a hundred times as often as we think, renewing every day would do with a spare.
        assert!(spared.silent(100.0) < 0.002, "{}", spared.silent(100.0));
    }

    /// What the list of gaps says about radiation.
    #[test]
    fn radiation_is_hardly_ever_the_reason_that_a_block_fails() {
        let mass = motor_mass();
        assert!(((-limit(mass) * mass * DOSE * 15.0 / (100.0 * EV)).exp() - 0.98).abs() < 1e-12);
        assert!(limit(2.0 * mass) < limit(mass));
        let solid = crate::MaterialId::Frame.get().fill * crate::BuildPlan::block_volume(&Factory::demo()) * 15.0;
        println!(
            "frame H loss 1 in {}, displacement 1 in {}",
            (solid * BREAKS).recip(),
            (solid * OUT_OF_PLACE).recip()
        );
        assert!(solid * BREAKS < 0.02);
        // For every cubic micron: what the programme says.
        assert!((0.013..0.015).contains(&(BREAKS * 1e-18)), "{}", BREAKS * 1e-18);
        assert!((200.0..260.0).contains(&(BREAKS / OUT_OF_PLACE)), "{}", BREAKS / OUT_OF_PLACE);
        // Mills that lose a hydrogen each day, at most: what the control room says.
        let [_, height, width] = Factory::demo().chamber;
        let lose = crate::mill::mills([height, width]) * BREAKS * MILL_FRONT * LONG_BELT * FILL / YEAR;
        println!("H losses per day {lose}");
        assert!(lose < crate::mill::mills([height, width]));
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
