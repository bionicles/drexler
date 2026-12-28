//! Reactive molecular dynamics of mechanosynthesis on diamond.
//!
//! Bonds between carbon and hydrogen atoms form and break here because of an interatomic
//! potential, not because of a script. The crate has three uses:
//!
//! * **Play back** an experiment baked by the `bake-md` binary: [`traj::Trajectory`], with its
//!   JSON sidecar [`metadata::Metadata`].
//! * **Run one live**, also in WebAssembly: [`simulation::Simulation`].
//! * **Bake new ones**: [`scenario`].
//!
//! ```
//! use apm_md::build::slab;
//! use apm_md::potential::Model;
//! use apm_md::simulation::{Config, Simulation};
//!
//! let slab = slab(4.0, 3);
//! let mut simulation = Simulation::new(&slab, Config { model: Model::full(6.0), ..Config::default() });
//! simulation.randomize_velocities();
//! simulation.step(100);
//! simulation.set_temperature(77.0);
//! assert_eq!(simulation.positions().len(), slab.atoms.len());
//! assert!(!simulation.bonds().is_empty());
//! ```
//!
//! # Model
//!
//! [`potential::Potential`] is the sum of
//!
//! * [`covalent`]: the REBO2 bond-order potential of Brenner et al. (2002), complete with its
//!   radical, conjugation and torsion corrections. It agrees with LAMMPS to 10⁻⁸ eV and
//!   reproduces the paper's molecular energies to every printed digit.
//! * [`nonbonded`]: AIREBO dispersion with a softer wall, and a simplified rule for letting
//!   radicals through it. This part is **not** a published potential as a whole; the module
//!   documents each departure.
//!
//! Dynamics are BAOAB Langevin or velocity Verlet with a full energy ledger. Units are ångström,
//! femtosecond, electronvolt, atomic mass unit and kelvin throughout ([`units`]).
//!
//! # Features
//!
//! `bake` (default) builds the native `bake-md` binary. The library itself has no
//! platform-specific code; depend on it with `default-features = false` for WebAssembly.

pub mod bond_table;
pub mod build;
pub mod carve;
pub mod covalent;
pub mod element;
pub mod gradient;
pub mod metadata;
pub mod minimize;
pub mod molecules;
pub mod neighbor;
pub mod nonbonded;
pub mod path;
pub mod potential;
pub mod rng;
pub mod scenario;
pub mod simulation;
pub mod structure;
pub mod switching;
pub mod thermostat;
pub mod traj;
pub mod units;
pub mod wear;
