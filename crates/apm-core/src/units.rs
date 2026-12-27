//! Physical constants (CODATA, SI) and the few conversions we need.

/// Boltzmann constant, J/K.
pub const K_B: f64 = 1.380_649e-23;
/// Planck constant over 2π, J·s.
pub const H_BAR: f64 = 1.054_571_817e-34;
/// Avogadro constant, 1/mol.
pub const N_A: f64 = 6.022_140_76e23;
/// One electronvolt in joules.
pub const EV: f64 = 1.602_176_634e-19;
/// One dalton in kilograms.
pub const DALTON: f64 = 1.660_539_066_6e-27;
/// Room temperature used throughout, K.
pub const T_ROOM: f64 = 300.0;
/// Julian year, s.
pub const YEAR: f64 = 365.25 * 86_400.0;
/// One kilowatt-hour in joules.
pub const KWH: f64 = 3.6e6;
/// Shortest wavelength of visible light, m.
pub const VIOLET: f64 = 380e-9;

/// Thermal energy at temperature `t` kelvin, J.
pub const fn thermal_energy(t: f64) -> f64 {
    K_B * t
}

/// Root-mean-square thermal displacement along one axis of a part held by a spring of
/// `stiffness` N/m, from equipartition: ½k⟨x²⟩ = ½k_BT. Classical, so it underestimates light
/// atoms in stiff bonds, where zero-point motion dominates.
pub fn thermal_rms(stiffness: f64, t: f64) -> f64 {
    (thermal_energy(t) / stiffness).sqrt()
}

/// The same for a part of this `mass` (kg), with the trembling that is left when it is cold: a quantum oscillator.
pub fn rms(stiffness: f64, mass: f64, t: f64) -> f64 {
    let quantum = H_BAR * (stiffness / mass).sqrt();
    (quantum / (2.0 * stiffness) / (quantum / (2.0 * thermal_energy(t))).tanh()).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ten_newton_per_metre_tool_jiggles_by_a_fifth_of_an_angstrom() {
        let rms = thermal_rms(10.0, T_ROOM);
        assert!((rms - 2.03e-11).abs() < 1e-13, "{rms}");
    }

    #[test]
    fn trembling_is_thermal_when_it_is_warm_and_never_stops_when_it_is_cold() {
        let mass = 170.0 * DALTON;
        assert!((rms(10.0, mass, 300.0) / thermal_rms(10.0, 300.0) - 1.0).abs() < 0.01);
        let least = (H_BAR / (2.0 * (10.0 * mass).sqrt())).sqrt();
        assert!((rms(10.0, mass, 1.0) / least - 1.0).abs() < 1e-6);
    }
}
