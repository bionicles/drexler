//! Langevin heat bath.

use glam::DVec3;

use crate::rng::Rng;
use crate::units::{ACCEL, BOLTZMANN};

/// Couples selected atoms to a bath through friction and matching random kicks.
#[derive(Clone, Debug)]
pub struct Thermostat {
    /// Bath temperature, K.
    pub temperature: f64,
    /// Friction coefficient, fs⁻¹.
    pub friction: f64,
    /// Which atoms feel the bath.
    pub coupled: Vec<bool>,
}

/// Standard deviation of each velocity component at thermal equilibrium, Å/fs.
pub fn thermal_speed(temperature: f64, mass: f64) -> f64 {
    (BOLTZMANN * temperature * ACCEL / mass).sqrt()
}

/// Kinetic energy, eV.
pub fn kinetic_energy(mass: f64, velocity: DVec3) -> f64 {
    0.5 * mass * velocity.length_squared() / ACCEL
}

impl Thermostat {
    /// Exact Ornstein–Uhlenbeck update of the velocities over `dt` fs. Returns the heat the bath
    /// has *received*, eV.
    pub fn apply(&self, dt: f64, masses: &[f64], velocities: &mut [DVec3], rng: &mut Rng) -> f64 {
        if self.friction == 0.0 {
            return 0.0;
        }
        let keep = (-self.friction * dt).exp();
        let kick = (1.0 - keep * keep).sqrt();
        let mut heat = 0.0;
        for ((v, &mass), &coupled) in velocities.iter_mut().zip(masses).zip(&self.coupled) {
            if coupled {
                heat += kinetic_energy(mass, *v);
                *v = *v * keep + rng.normal3() * (kick * thermal_speed(self.temperature, mass));
                heat -= kinetic_energy(mass, *v);
            }
        }
        heat
    }
}
