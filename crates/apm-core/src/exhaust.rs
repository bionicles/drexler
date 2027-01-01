//! Cold sheets enter a lock. Close the mill door before heating, pump both edges and cool before return.
//! Stagger the locks so the header sees steady flow. No continuous sheet joins hot and cold.

use crate::{
    mill::{BLOCK_PAIRS, FILLED, LONG_BELT, MILLS_AT, overcome, seconds_per_block, stays, unhurried},
    units::{EV, H_BAR, K_B, T_ROOM, YEAR},
};

/// What it takes two hydrogens to leave a pair of germanium atoms together, J, and how often they try, 1/s. Measured at 500 to
/// 550 K by counting empty pairs with a scanning tunnelling microscope. Lee et al. (2003), 1.65 ± 0.10 eV, https://doi.org/10.1063/1.1531662.
pub const LEAVING: f64 = 1.65 * EV;
/// See [`LEAVING`].
pub const TRIES: f64 = 2.7e13;
/// By how much two hydrogens are better off on one pair of atoms than on two, J: measured, 0.217 ± 0.043 eV
/// D’Evelyn et al. (1993), https://doi.org/10.1063/1.464078.
pub const TOGETHER: f64 = 0.217 * EV;
/// Ge lattice edge, m. Eight atoms per cube, one dimer per surface square.
/// Ioffe Institute, Ge (300 K), https://www.ioffe.ru/SVA/NSM/Semicond/Ge/basic.html
const CUBE: f64 = 5.658e-10;
/// Hydrogens that have to leave the factory for each pair of carbon atoms laid: after capping.
const LEAVE: f64 = 2.0 * crate::mill::SURPLUS;
/// How wide a mill and its crystal are, m.
const WIDTH: f64 = crate::supply::PLACE[1];
/// How warm the hot room is, K.
pub const HOT: f64 = 823.15;
/// Crystals that a taker meets one after the other. If the place on the first is still full, it gives its hydrogen to the next.
pub const CHANCES: i32 = 3;
/// Design pressure outside the slit mouths, Pa. Pump down the return lock after cooling.
pub const PRESSURE: f64 = 1.0;
/// Charge compression up to the feed header pressure.
pub const LOG_RATIO: f64 = 5.0 * std::f64::consts::LN_10;
/// Endpoint estimate per molecule, J. Becker et al. (2019), doi.org/10.1063/1.5108774.
/// Test binding on the actual surface. Electronic barriers alone do not fix this enthalpy.
pub const GRIP: f64 = EV;
const MOLECULE: f64 = 2.0 * crate::material::Element::H.weight() * crate::units::DALTON;

/// How many places on the crystal may still be full, or stay empty, if all [`CHANCES`] together may miss only this share.
pub fn each(missed: f64) -> f64 {
    missed.powf(1.0 / f64::from(CHANCES))
}

/// The highest barrier, J, over which the hydrogens still get on to one of the crystals in time, but for this share. It is hardest where the
/// mill is coolest.
pub fn climbs(missed: f64) -> f64 {
    overcome(stays(), each(missed), MILLS_AT[0])
}

/// Pressure at equal odds of two and zero atoms on a dimer. Rigid rotor gas and six assumed surface modes.
fn scale(grip: f64, kelvin: f64) -> f64 {
    const TURNS: f64 = 87.6;
    /// How the two hydrogens of a pair shake, K: along their bonds, and sideways.
    const SHAKES: [f64; 6] = [2880.0, 2880.0, 790.0, 790.0, 790.0, 790.0];
    let wave = H_BAR * (2.0 * std::f64::consts::PI / (MOLECULE * K_B * kelvin)).sqrt();
    let shaking: f64 = SHAKES.iter().map(|quantum| 1.0 - (-quantum / kelvin).exp()).product();
    shaking * K_B * kelvin / wave.powi(3) * kelvin / (2.0 * TURNS) * (-grip / (K_B * kelvin)).exp()
}

/// The passage between the mills and the hot room. Sheets of germanium go in full and come back empty, side by side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    /// How thick a sheet is, and how far apart two of them are, m.
    pub sheet: [f64; 2],
    /// How fast they move, m/s.
    pub speed: f64,
    /// How long the passage is, m.
    pub long: f64,
}

/// Slower than a snail, and a centimetre long.
pub const PASSAGE: Passage = Passage { sheet: [2e-9, 10e-9], speed: 5e-3, long: 1e-2 };

impl Passage {
    /// Share of the wall that the sheets need, both ways, if each square metre of it lays so many pairs of carbon atoms in a second.
    pub fn share(&self, laid: f64) -> f64 {
        // Both faces of a sheet hold hydrogen, two for each pair of atoms.
        let holds = 2.0 * 2.0 / (CUBE * CUBE);
        2.0 * laid * LEAVE / (holds * (1.0 - RESIDUE) * self.speed) * self.sheet[1]
    }
}

/// Reserve a little sheet area for returning hydrogen. The target is per site, including single atoms.
pub const RESIDUE: f64 = 0.002;
/// Allow a plenum as large as the gap. Sweep ten lock volumes after cooling.
/// For a well mixed gas the remaining fraction is exp(−10).
const CHANGES: f64 = 10.0;
const VOLUME: f64 = (PASSAGE.sheet[1] - PASSAGE.sheet[0]) * CUBE * CUBE / (1.0 - RESIDUE);
/// Stray gas per pair, assuming even the last gas in the lock reaches the mill.
pub fn escaped(extra: f64) -> f64 {
    let cold = MILLS_AT[1];
    let trip = (PASSAGE.long + extra) / PASSAGE.speed;
    let early = -(-trip * TRIES * (-LEAVING / (K_B * cold)).exp()).exp_m1();
    crate::mill::SURPLUS
        * (early * (1.0 + RESIDUE) / (1.0 - RESIDUE) + PRESSURE * (-CHANGES).exp() * VOLUME / (K_B * cold))
}

/// Cold pump displacement per kg of carbon, m³. The return lock has a separate vacuum port.
pub const fn pumped() -> f64 {
    crate::mill::SURPLUS * (K_B * T_ROOM / PRESSURE + CHANGES * VOLUME) / crate::supply::CARBON
}

/// Area of distributed pump mouths, m² per kg/s, on the far side of the locks.
/// One-way molecular flux n v/4. Assume three of four impinging molecules are caught.
/// Keep the pumps outside the cold passage. No narrow common suction pipe.
pub fn mouths() -> f64 {
    let mean = (8.0 * K_B * HOT / (std::f64::consts::PI * MOLECULE)).sqrt();
    pumped() * HOT / T_ROOM / (0.75 * mean / 4.0)
}

/// Equilibrium fraction of occupied sites. A singly occupied dimer has two orientations.
pub fn occupied(pressure: f64, grip: f64, t: f64) -> f64 {
    let x = (pressure / scale(grip, t)).sqrt();
    let single = x * (-TOGETHER / (2.0 * K_B * t)).exp();
    (x * x + single) / (1.0 + 2.0 * single + x * x)
}

/// Rapid hopping gives (y − d)² = b d (1 − 2y + d), d the fraction with two H.
fn doubles(y: f64, t: f64) -> f64 {
    let b = (-TOGETHER / (K_B * t)).exp();
    let w = 2.0 * y + b * (1.0 - 2.0 * y);
    2.0 * y * y / (w + (b * b + 4.0 * b * (1.0 - b) * y * (1.0 - y)).sqrt())
}

/// Design settings. Each 200 nm ribbon vents at both edges across the clear gap.
/// A constant heat input would warm bare Ge in 0.1 s. Switch to a thermostat at the set point.
const STRIP: f64 = 200e-9;
const RAMP: f64 = 0.1;
const HOLD: f64 = 0.05;
const COOL: f64 = 0.01;
/// Heat capacity per molecule of capacity, J/K. Eight Ge per cube and four H per square across both faces.
const CAPACITY: f64 = 4.0 * PASSAGE.sheet[0] / CUBE * 3.0 * K_B;
/// Upper design time for heating including release. The heater also supplies the hold.
const WARM: f64 = RAMP * (1.0 + GRIP / (CAPACITY * (HOT - MILLS_AT[1])));
/// Seconds between hot cycles of one strip. Give pump-down the same time as cooling.
pub const CIRCUIT: f64 = 2.0 * PASSAGE.long / PASSAGE.speed + WARM + HOLD + 2.0 * COOL;
/// Annual cycles and hours at the set point.
pub const CYCLES: f64 = YEAR / CIRCUIT;
/// Upper bound on hours at temperature, counting all heating after the bare ramp.
pub const HOT_HOURS: f64 = CYCLES * (WARM - RAMP + HOLD) / 3600.0;

/// Returning coverage, highest slit pressure (Pa), and heater input per dimer (J).
/// For uniform release the centre pressure rise is source × half-width² / (2 D gap).
/// D = hydraulic diameter × mean speed / 3. Use that longest path throughout.
/// Molecular flow and pump-down, Jousten (ed., 2016), https://doi.org/10.1002/9783527688265.
/// Substitute p = edge + resistance × net rate into forward minus reverse flux before advancing.
pub fn cycle(steps: usize) -> [f64; 3] {
    let cold = MILLS_AT[1];
    let gap = PASSAGE.sheet[1] - PASSAGE.sheet[0];
    let mut t = cold;
    let (mut y, mut peak, mut heat) = (1.0, 0.0_f64, 0.0);
    for (duration, edge, slope) in
        [(WARM + HOLD, PRESSURE, (HOT - cold) / RAMP), (COOL, PRESSURE, (cold - HOT) / COOL)]
    {
        let dt = duration / steps as f64;
        for _ in 0..steps {
            let fast = (8.0 * K_B * t / (std::f64::consts::PI * MOLECULE)).sqrt();
            let diffusion = 2.0 * gap * fast / 3.0;
            // Two faces supply each gap. Add escape through its two end openings
            // (molecular flux n v/4) to the longitudinal diffusion resistance.
            let resistance =
                K_B * t / (CUBE * CUBE * gap) * ((STRIP / 2.0).powi(2) / diffusion + 4.0 * STRIP / fast);
            let d = doubles(y, t);
            let k = TRIES * (-LEAVING / (K_B * t)).exp();
            let back = k * (1.0 - 2.0 * y + d) / scale(GRIP, t);
            let rate = (k * d - back * edge) / (1.0 + back * resistance);
            peak = peak.max(edge + resistance * rate);
            let next = (t + dt * (slope - rate * GRIP / CAPACITY)).clamp(cold, HOT);
            heat += (CAPACITY * (next - t) + dt * rate * GRIP).max(0.0);
            t = next;
            y -= dt * rate;
        }
    }
    [y, peak, heat]
}

/// Time for a large sheet to reach a target at fixed pressure, or no solution if it refills too fast.
/// Integrate dt = −dy / net rate on a logarithmic grid so the last atoms get equal attention.
pub fn sheet_time(t: f64, p: f64, target: f64) -> Option<f64> {
    if occupied(p, GRIP, t) >= target {
        return None;
    }
    let step = -target.ln() / 1024.0;
    let odds = p / scale(GRIP, t);
    let seconds = (0..1024)
        .map(|i| {
            let y = (-(f64::from(i) + 0.5) * step).exp();
            let d = doubles(y, t);
            y * step / (d - odds * (1.0 - 2.0 * y + d))
        })
        .sum::<f64>();
    Some(seconds / (TRIES * (-LEAVING / (K_B * t)).exp()))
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

/// How often every pair on the crystal is filled and emptied in a year, at the pace of the film, if the crystal is as long as the
/// belt of its mill and as wide.
pub fn rounds_a_year() -> f64 {
    let laid = BLOCK_PAIRS * FILLED / seconds_per_block(unhurried());
    laid * LEAVE / 2.0 / (LONG_BELT * WIDTH / (CUBE * CUBE)) * YEAR
}

/// Heat per kg C if all H leaves, with no credit for heat recovery. Allow a full swing even on partly occupied sheets.
pub const SENSIBLE: f64 = CAPACITY * (HOT - MILLS_AT[0]) / crate::supply::CARBON / (1.0 - RESIDUE);

#[cfg(test)]
mod tests {
    use super::*;

    /// 75 and 550 °C.
    const STATIONS: [f64; 2] = [MILLS_AT[1], HOT];
    fn missed() -> f64 {
        crate::mill::mistakes_allowed(crate::mill::MAX_PAIRS) / crate::mill::STEPS_PER_PAIR
    }

    #[test]
    fn the_hydrogen_leaves_within_milliseconds() {
        let wait = wait(STATIONS[1], each(missed()));
        assert!((2.5e-3..3e-3).contains(&wait), "{wait} s");
        // Where the mill works, it would stay for years: nothing leaves on the way.
        assert!(super::wait(STATIONS[0], 0.5) > 1e9);
    }

    #[test]
    fn both_hydrogens_get_on_to_the_crystal_in_time() {
        /// The highest place on the way, eV, by quantum chemistry: crates/apm-md/data/onto_germanium.txt.
        const HIGHEST: [f64; 2] = [0.17, 0.20];
        let most = climbs(missed()) / EV;
        assert!((0.44..0.46).contains(&most), "{most} eV");
        assert!(HIGHEST.iter().all(|highest| 2.0 * highest < most));
    }

    #[test]
    fn equilibrium_obeys_detailed_balance() {
        let y = each(missed());
        let time = sheet_time(HOT, PRESSURE, y).unwrap();
        println!("target {y}, seconds {time}, cold rounds {}", rounds_a_year());
        assert!(time > sheet_time(HOT, 0.0, y).unwrap() && time < HOLD);
        assert!(sheet_time(HOT, 200.0, y).is_none());
        assert!(occupied(PRESSURE, 1.2 * EV, HOT) > y);
        assert!((LOG_RATIO.exp() * PRESSURE / crate::supply::PRESSURE - 1.0).abs() < 1e-12);
        for pressure in [PRESSURE, 200.0] {
            let y = occupied(pressure, GRIP, HOT);
            let d = doubles(y, HOT);
            assert!((d * scale(GRIP, HOT) / (1.0 - 2.0 * y + d) - pressure).abs() < 1e-9);
        }
    }

    #[test]
    fn cold_transfer_and_pumped_heating_leave_room_for_the_next_load() {
        let laid = BLOCK_PAIRS * FILLED / seconds_per_block(unhurried());
        assert!(laid * escaped(0.0) < crate::twin::Line::demo().leak);
        println!("cold leakage {} per mill per s", laid * escaped(0.0));
        let [y, peak, heat] = cycle(8192);
        let mouths = mouths() * crate::plan::CAR * crate::carbon::DIAMOND_C / crate::mill::DAY;
        println!("pump mouths {mouths} m²");
        let [_, h, w] = crate::Factory::demo().chamber;
        assert!(mouths < h * w);
        println!(
            "coverage {y}, peak {peak} Pa, heater {} MJ/kg, pump {} m³/s, {CYCLES} cycles, {HOT_HOURS} h",
            heat / crate::supply::CARBON / 1e6,
            pumped() * crate::plan::CAR * crate::carbon::DIAMOND_C / crate::mill::DAY
        );
        assert!((cycle(4096)[0] - y).abs() < y * 0.001);
        assert!(
            y < RESIDUE
                && RESIDUE.powi(CHANCES)
                    < crate::mill::mistakes_allowed(crate::mill::MAX_PAIRS) / crate::mill::STEPS_PER_PAIR
        );
        assert!(heat <= SENSIBLE * crate::supply::CARBON + GRIP);
        assert!(heat >= CAPACITY * (HOT - MILLS_AT[1]));
    }

    #[test]
    fn two_pairs_take_longer_to_clear_than_one() {
        let one = clears(1, STATIONS[1], missed());
        assert!((one / wait(STATIONS[1], missed()) - 1.0).abs() < 0.02, "a single pair: {one} s");
        // Two pairs can spend time separated on different sites.
        let two = clears(2, STATIONS[1], missed());
        assert!(two > one, "{two} s");
        assert!(
            clears(8, STATIONS[1], missed()) > 1.4 * two,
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
}
