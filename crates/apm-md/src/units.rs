//! Unit system: ångström, femtosecond, electronvolt, atomic mass unit, kelvin.

/// Boltzmann constant, eV/K (CODATA 2018).
pub const BOLTZMANN: f64 = 8.617_333_262e-5;

/// Acceleration in Å/fs² of 1 amu under a force of 1 eV/Å.
pub const ACCEL: f64 = 9.648_533_212e-3;

/// Tool speed in Å/fs of 1 m/s.
pub const METRE_PER_SECOND: f64 = 1e-5;

/// One eV/Å expressed in nanonewtons.
pub const NANONEWTON: f64 = 1.602_176_634;
