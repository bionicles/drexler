//! Cold sheets enter a lock. Close the mill door before heating, pump both edges and cool before return.
//! Stagger the locks so the header sees steady flow. No continuous sheet joins hot and cold.

use crate::{
    mill::{DIAMOND, LONG_BELT, MILLS_AT},
    supply::{self, CARBON, PITCH, ROW},
    units::{EV, H_BAR, K_B, T_ROOM, YEAR},
};

/// What it takes two hydrogens to leave a pair of germanium atoms together, J, and how often they try, 1/s. Measured at 500 to
/// 550 K by counting empty pairs with a scanning tunnelling microscope. Lee et al. (2003), 1.65 ± 0.10 eV, https://doi.org/10.1063/1.1531662.
pub const LEAVING: f64 = 1.65 * EV;
/// See [`LEAVING`].
pub const TRIES: f64 = 2.7e13;
/// Bake at 740 K to slow loss of the hydrogen protecting the cage.
pub const HOT: f64 = 740.0;
/// Design pressure outside the slit mouths, Pa. Pump down the return lock after cooling.
pub const PRESSURE: f64 = 1.0;
/// Charge compression up to the feed header pressure.
pub const LOG_RATIO: f64 = 5.0 * std::f64::consts::LN_10;
/// Endpoint estimate per molecule, J. Becker et al. (2019), doi.org/10.1063/1.5108774.
/// Test binding on the actual surface. Electronic barriers alone do not fix this enthalpy.
pub const GRIP: f64 = EV;
const MOLECULE: f64 = 2.0 * crate::material::Element::H.weight() * crate::units::DALTON;

/// Pressure at equal odds of two and zero atoms on a dimer. Rigid rotor gas and six assumed surface modes.
fn scale(grip: f64, kelvin: f64) -> f64 {
    const TURNS: f64 = 87.6;
    /// How the two hydrogens of a pair shake, K: along their bonds, and sideways.
    const SHAKES: [f64; 6] = [2880.0, 2880.0, 790.0, 790.0, 790.0, 790.0];
    let wave = H_BAR * (2.0 * std::f64::consts::PI / (MOLECULE * K_B * kelvin)).sqrt();
    let shaking: f64 = SHAKES.iter().map(|quantum| 1.0 - (-quantum / kelvin).exp()).product();
    shaking * K_B * kelvin / wave.powi(3) * kelvin / (2.0 * TURNS) * (-grip / (K_B * kelvin)).exp()
}

/// Guide length in metres and strip speed in m/s. Each strip carries one row of heads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    /// Speed of a full guide, m/s.
    pub speed: f64,
    /// Distance from lock to mill, m.
    pub long: f64,
}
/// Design point for a bank of mills.
pub const PASSAGE: Passage = Passage { speed: 0.03, long: 0.01 };

impl Passage {
    /// Wall share at full occupation, including the separate way back.
    pub fn share(&self, laid: f64) -> f64 {
        laid * PITCH / self.speed / supply::HEADS * supply::TRACK * supply::BANK
    }
}

/// Allowed share still holding hydrogen before loading. Test before opening the door.
pub const RESIDUE: f64 = 0.002;
/// Two independent pump-downs. Allow a plenum as large as the entire strip cell.
pub const CHANGES: f64 = 18.0;
const VOLUME: f64 = supply::HEIGHT * PITCH * supply::PLACE[1] / supply::HEADS;
/// Acetylene in a cell after the dose. Assume the pump returns it to the inlet.
pub const GAS: f64 = supply::DOSE * VOLUME / (K_B * T_ROOM);
/// Trial barrier from the tool energy with a transferred hybrid correction, printing.txt.
// ωB97M-V energies and r²SCAN shift in hartree, printing.txt.
// CODATA (2022), https://physics.nist.gov/cgi-bin/cuu/Value?haev
pub const BINDING: f64 =
    ((-4737.348974 - 77.324291) - (-4814.728984) + (-4813.559943 + 4813.557)) * 27.211386246 * EV;
/// Eyring (1935), https://doi.org/10.1063/1.1749604. No recapture after the door.
pub fn off(t: f64) -> f64 {
    K_B * t / (std::f64::consts::TAU * H_BAR) * (-BINDING / (K_B * t)).exp()
}

/// Both gases left in the lock per head. Pump each gas separately.
pub fn residue() -> f64 {
    (PRESSURE + supply::DOSE) * (-CHANGES).exp() * VOLUME / (K_B * T_ROOM)
}

/// Gas reaching the work per loaded head, including any extra cold passage.
pub fn escaped(extra: f64) -> f64 {
    let warm = MILLS_AT[1];
    let room = (PASSAGE.long + extra) / PASSAGE.speed;
    let hot = WARM;
    let early = (room + hot) * TRIES * (-LEAVING / (K_B * warm)).exp();
    crate::carbon::RELEASED * early + room * off(T_ROOM) + hot * off(warm) + residue()
}

/// Pump displacement per kilogram of carbon at room temperature, m³.
pub const fn pumped() -> f64 {
    (crate::carbon::RELEASED * K_B * T_ROOM / PRESSURE + 2.0 * RESERVE * CHANGES * VOLUME) / CARBON
}

/// Area of distributed pump mouths, m² per kg/s, on the far side of the locks.
/// One-way molecular flux n v/4. Assume three of four impinging molecules are caught.
/// Keep the pumps outside the cold passage. No narrow common suction pipe.
pub fn mouths() -> f64 {
    let mean = (8.0 * K_B * HOT / (std::f64::consts::PI * MOLECULE)).sqrt();
    pumped() * HOT / T_ROOM / (0.75 * mean / 4.0)
}

/// Two hydrogen atoms or none. Single atoms need a separate repair station.
pub fn occupied(p: f64, grip: f64, t: f64) -> f64 {
    p / (p + scale(grip, t))
}

/// Time from full coverage under a constant pressure, with readsorption.
pub fn sheet_time(t: f64, p: f64, target: f64) -> Option<f64> {
    let floor = occupied(p, GRIP, t);
    (target > floor).then(|| (1.0 - floor) * ((1.0 - floor) / (target - floor)).ln() / rate(t))
}

fn rate(t: f64) -> f64 {
    TRIES * (-LEAVING / (K_B * t)).exp()
}

/// Trial times in seconds. Cool and heat equal flows in neighbouring closed locks.
pub const RAMP: f64 = 0.1;
/// Time before hot pump-down, s.
// Allow the slow end of the fit in LEAVING as well as the central value.
pub const HOLD: f64 = 0.25;
const PUMP: f64 = 0.01;
/// Allow one beat for pickup, six on the drum and three for hydrogen return.
pub(crate) const INDEX: f64 = 0.012;
/// Keep the loaded head warm for up to three beats before taker one.
pub const WARM: f64 = LONG_BELT / PASSAGE.speed + INDEX * 0.3;
/// Extra capacity for strips that fail inspection. See supply::loading.
pub const RESERVE: f64 = 1.03;
/// Allow one dose time to pump and check the load before opening the door, s.
pub const LOCK: f64 = 2.0 * RAMP + HOLD + PUMP + 2.0 * supply::FILL;
/// Fastest return for a head travelling to the farthest drum, s.
pub const CIRCUIT: f64 = 2.0 * (PASSAGE.long + LONG_BELT) / PASSAGE.speed + INDEX + LOCK;
/// Heads on the way, in the mills and in the lock, including its reserve.
/// Each successful head lays one pair. Count extra seats only inside the lock.
pub fn inventory(pairs_per_second: f64) -> f64 {
    pairs_per_second * (CIRCUIT + (RESERVE - 1.) * LOCK)
}

/// Annual trips there at full duty.
pub const CYCLES: f64 = YEAR / CIRCUIT;
/// Hours at the set point in a year.
pub const HOT_HOURS: f64 = CYCLES * (HOLD + PUMP) / 3600.0;
/// C56 H48 Ge2 from turned_tool.txt, plus a solid backing 1.5 cells by one
/// cell deep. Allow one H per exposed surface site on its four long faces.
pub const BACK: f64 = 8.0 * 1.5 * ROW / DIAMOND;
/// Estimated protecting hydrogens per head including its backing.
pub const CAPS: f64 = 48.0 + 2.0 * 2.5 * ROW * 2.0 / DIAMOND;
/// Heated atoms per head.
pub const ATOMS: f64 = 56.0 + 2.0 + BACK + CAPS;
/// Classical high temperature limit, three k per atom. Count every strip heated.
pub const CAPACITY: f64 = 3.0 * K_B * ATOMS;
/// Equal heat capacities in counterflow. Kays & London (1984), Compact Heat Exchangers,
/// https://bib-pubdb1.desy.de/record/607211/. Nine transfer units are a design target.
pub const NTU: f64 = 9.0;
/// Net strip heating per kg of carbon, J.
pub const SENSIBLE: f64 = RESERVE * CAPACITY * (HOT - T_ROOM) / CARBON / (1.0 + NTU);

/// H remaining after the lock, peak pressure and gross heat in J per occupied head.
/// Vent across half a strip to each edge. Molecular flow, Jousten (2016),
/// https://doi.org/10.1002/9783527688265. Include readsorption during cooling.
pub fn cycle(steps: usize) -> [f64; 3] {
    with_rate(steps, rate)
}

fn with_rate(steps: usize, leaving: impl Fn(f64) -> f64) -> [f64; 3] {
    let width = supply::HEADS * ROW;
    let gap = supply::HEIGHT - 2e-9; // envelope including the handle
    let (mut y, mut peak) = (1.0, 0.0_f64);
    for (from, to, duration, p) in [
        (T_ROOM, HOT, RAMP, PRESSURE),
        (HOT, HOT, HOLD, PRESSURE),
        (HOT, HOT, PUMP, PRESSURE),
        (HOT, T_ROOM, RAMP, PRESSURE * (-CHANGES).exp()),
    ] {
        let dt = duration / steps as f64;
        for i in 0..steps {
            let t = from + (to - from) * (i as f64 + 0.5) / steps as f64;
            let edge = if duration == PUMP { p * (-CHANGES * i as f64 / steps as f64).exp() } else { p };
            let fast = (8.0 * K_B * t / (std::f64::consts::PI * MOLECULE)).sqrt();
            let diffusion = 2.0 * gap * fast / 3.0;
            let resistance =
                K_B * t / (PITCH * ROW * gap) * ((width / 2.0).powi(2) / (2.0 * diffusion) + 2.0 * width / fast);
            let back = leaving(t) * (1.0 - y) / scale(GRIP, t);
            let net = (leaving(t) * y - back * edge) / (1.0 + back * resistance);
            peak = peak.max(edge + net * resistance);
            y -= dt * net;
        }
    }
    [y, peak, CAPACITY * (HOT - T_ROOM) + (1.0 - y) * GRIP]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_return_reaches_the_door_clean() {
        let [y, peak, heat] = cycle(8192);
        assert!(peak > PRESSURE && y < RESIDUE && (y - cycle(4096)[0]).abs() < 1e-3 * y);
        assert!((heat - (1.0 - y) * GRIP - SENSIBLE * CARBON * (1.0 + NTU) / RESERVE).abs() < 1e-10 * EV);
        // Lee et al. also give ±0.5 × 10¹³ /s for the prefactor.
        let slow = |t: f64| (TRIES - 0.5e13) * (-(LEAVING + 0.1 * EV) / (K_B * t)).exp();
        assert!(with_rate(8192, slow)[0] < RESIDUE);
        assert!(sheet_time(HOT, 0., RESIDUE).unwrap() < sheet_time(HOT, PRESSURE, RESIDUE).unwrap());
        assert!(sheet_time(HOT, scale(GRIP, HOT), RESIDUE).is_none());
    }
    #[test]
    fn all_heads_can_pass_even_on_a_full_beat() {
        let line = crate::twin::Line::demo();
        let peak = line.tools
            * crate::mill::TOOLS_AROUND
            * crate::mill::MAX_LAYERS
            * crate::mill::PAIRS_PER_TILE
            * supply::HEADS;
        assert!(peak * escaped(0.) < line.leak);
        assert!(PASSAGE.share(peak) < supply::TRACK);
        const { assert!(supply::HEADS * ROW < supply::PLACE[1] / 2.) }
    }
}
