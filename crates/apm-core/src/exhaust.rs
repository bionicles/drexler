//! The way out for the hydrogen that comes in with the acetylene. Used takers put it on a crystal of germanium, on whose face the
//! atoms stand in pairs. The crystal takes it to a small hot station, where two hydrogens of a pair leave as a molecule.
//! How it gets on to the crystal is told in "Getting tools ready again" in [`crate::gaps`].

use crate::{
    mill::{BELT, BLOCK_PAIRS, FILLED, overcome, seconds_per_block, stays, unhurried},
    units::{EV, K_B, N_A, YEAR},
};

/// What it takes two hydrogens to leave a pair of germanium atoms together, J, and how often they try, 1/s. Measured at 500 to
/// 550 K by counting empty pairs with a scanning tunnelling microscope: 1.65 ± 0.10 eV (doi.org/10.1063/1.1531662).
pub const LEAVING: f64 = 1.65 * EV;
/// See [`LEAVING`].
pub const TRIES: f64 = 2.7e13;
/// By how much two hydrogens are better off on one pair of atoms than on two, J: measured, 0.217 ± 0.043 eV
/// (doi.org/10.1063/1.464078).
const TOGETHER: f64 = 0.217 * EV;
/// Edge of a cube of the germanium lattice, m. It holds eight atoms, and its face one pair.
const CUBE: f64 = 5.658e-10;
/// Hydrogens that have to leave the factory for each pair of carbon atoms laid: those of the acetylene.
const LEAVE: f64 = 2.0;
/// How wide a mill and its crystal are, m.
const WIDTH: f64 = 30.2e-9;
/// Where the crystal takes up its hydrogen, K: as warm as the mill.
const MILL: f64 = 348.15;

/// The highest barrier, J, over which the hydrogens still get on to the crystal in time, but for this share.
pub fn climbs(missed: f64) -> f64 {
    overcome(stays(), missed, MILL)
}

/// Seconds at so many kelvin until only this share of the pairs still has its hydrogen.
pub fn wait(kelvin: f64, missed: f64) -> f64 {
    -missed.ln() / (TRIES * (-LEAVING / (K_B * kelvin)).exp())
}

/// Seconds at so many kelvin until a crystal with so many pairs of atoms has lost all its hydrogens, but for one crystal in
/// `1 / missed`. Hydrogens wander from pair to pair, much faster than they leave, and they leave only in twos.
pub fn clears(pairs: usize, kelvin: f64, missed: f64) -> f64 {
    let leaves = TRIES * (-LEAVING / (K_B * kelvin)).exp();
    let rates: Vec<f64> = (0..=pairs).map(|twos| leaves * doubled(pairs, 2 * twos, kelvin)).collect();
    // How likely it is that so many twos are left, followed in small steps.
    let step = 0.01 / rates.iter().copied().fold(0.0, f64::max);
    let mut left = vec![0.0; pairs + 1];
    left[pairs] = 1.0;
    let mut time = 0.0;
    while left[1..].iter().sum::<f64>() > missed {
        for twos in 0..=pairs {
            let comes = if twos < pairs { left[twos + 1] * rates[twos + 1] } else { 0.0 };
            left[twos] += step * (comes - left[twos] * rates[twos]);
        }
        time += step;
    }
    time
}

/// How many pairs of atoms hold two hydrogens, on average, if so many hydrogens have spread over so many pairs.
fn doubled(pairs: usize, hydrogens: usize, kelvin: f64) -> f64 {
    let ways = |n: usize| (1..=n).map(|k| (k as f64).ln()).sum::<f64>();
    let (mut all, mut twos) = (0.0, 0.0);
    for two in hydrogens.saturating_sub(pairs)..=hydrogens / 2 {
        let one = hydrogens - 2 * two;
        let none = pairs - two - one;
        // A single hydrogen may sit on either atom of its pair.
        let weight = ways(pairs) - ways(two) - ways(one) - ways(none) + one as f64 * 2f64.ln()
            - one as f64 * 0.5 * TOGETHER / (K_B * kelvin);
        all += weight.exp();
        twos += two as f64 * weight.exp();
    }
    twos / all
}

/// How much of the crystal's face has to be hot at a time, m², for so many pairs of carbon atoms laid per second, if every pair of
/// germanium atoms comes with both its hydrogens.
pub fn hot_face(laid: f64, kelvin: f64, missed: f64) -> f64 {
    laid * LEAVE / 2.0 * wait(kelvin, missed) * CUBE * CUBE
}

/// How often every pair on the crystal is filled and emptied in a year, at the pace of the film, if the crystal is as long as the
/// belt of its mill and as wide.
pub fn rounds_a_year() -> f64 {
    let laid = BLOCK_PAIRS * FILLED / seconds_per_block(unhurried());
    laid * LEAVE / 2.0 / (BELT * WIDTH / (CUBE * CUBE)) * YEAR
}

/// What it takes to heat a crystal of this thickness, m, along with its hydrogen, for each kilogram of diamond, J: every atom takes
/// up 3 k for each kelvin. A share of it is handed on from the part that cools down to the part that heats up.
pub fn heating(thickness: f64, [cold, hot]: [f64; 2], handed_on: f64) -> f64 {
    let atoms = 8.0 / CUBE * thickness / 2.0;
    LEAVE * atoms * 3.0 * K_B * (hot - cold) * (1.0 - handed_on) * N_A / (2.0 * 12.011e-3)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 75 and 550 °C.
    const STATIONS: [f64; 2] = [MILL, 823.15];
    /// One in 30 million.
    const MISSED: f64 = 3.5e-8;

    #[test]
    fn the_hydrogen_leaves_within_milliseconds() {
        let wait = wait(STATIONS[1], MISSED);
        assert!((7e-3..9e-3).contains(&wait), "{wait} s");
        // Where the mill works, it would stay for years: nothing leaves on the way.
        assert!(super::wait(STATIONS[0], 0.5) > 1e9);
    }

    #[test]
    fn both_hydrogens_get_on_to_the_crystal_in_time() {
        /// The highest place on the way, eV, by quantum chemistry: crates/apm-md/data/onto_germanium.txt.
        const HIGHEST: [f64; 2] = [0.17, 0.20];
        let most = climbs(MISSED) / EV;
        assert!((0.45..0.47).contains(&most), "{most} eV");
        assert!(HIGHEST.iter().all(|highest| 2.0 * highest < most));
    }

    #[test]
    fn the_hot_part_fits_beside_the_mill() {
        // As if every place in a block held carbon, at the pace of the film.
        let laid = BLOCK_PAIRS / seconds_per_block(unhurried());
        let share = hot_face(laid, STATIONS[1], MISSED) / (BELT * WIDTH);
        assert!((0.2..0.35).contains(&share), "{share} of one side of a mill");
    }

    #[test]
    fn a_small_crystal_is_clear_after_nine_milliseconds() {
        let one = clears(1, STATIONS[1], MISSED);
        assert!((one / wait(STATIONS[1], MISSED) - 1.0).abs() < 0.02, "a single pair: {one} s");
        // As in the film. Two independent sums say 9.1 ms.
        let two = clears(2, STATIONS[1], MISSED);
        assert!((8.9e-3..9.3e-3).contains(&two), "{two} s");
        assert!(
            clears(8, STATIONS[1], MISSED) > 1.4 * two,
            "on a large crystal, the last ones have to find each other"
        );
    }

    #[test]
    fn germanium_stays_where_it_is() {
        // What it takes an atom to leave the open face, eV, and how often it tries, 1/s: as for a large crystal.
        let stays = |kelvin: f64| (3.85 * EV / (K_B * kelvin)).exp() / 1e13 / YEAR;
        assert!(stays(STATIONS[1]) > 1000.0);
        assert!(stays(923.15) < 5.0, "at 650 °C, every place would lose its atom within years");
    }

    #[test]
    fn the_crystal_should_be_thin_or_hand_its_heat_on() {
        let nanometre = heating(1e-9, STATIONS, 0.0) / 1e6;
        assert!((6.5..8.0).contains(&nanometre), "{nanometre} MJ/kg");
        let handed_on = heating(3e-9, STATIONS, 0.9) / 1e6;
        assert!(handed_on < 3.0, "{handed_on} MJ/kg");
    }
}
