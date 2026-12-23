//! The JSON sidecar that accompanies every baked trajectory.

use serde::{Deserialize, Serialize};

use crate::covalent::SurrogateBond;

/// Everything a viewer needs to label a trajectory honestly.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Metadata {
    /// Short title.
    pub title: String,
    /// What is shown, in a few sentences.
    pub description: String,
    /// Name of the interatomic potential.
    pub potential: String,
    /// Literature reference for the potential.
    pub citation: String,
    /// Temperature, K.
    pub temperature_k: f64,
    /// How temperature was controlled.
    pub thermostat: String,
    /// Integration time step, fs.
    pub time_step_fs: f64,
    /// Distance at which non-bonded interactions end in the dynamics, Å.
    pub dispersion_cutoff_angstrom: f64,
    /// Time between recorded frames, fs.
    pub frame_dt_fs: f64,
    /// Number of recorded frames.
    pub frame_count: usize,
    /// Number of atoms.
    pub atom_count: usize,
    /// Cruise speed of the tool handle, m/s.
    pub tool_speed_m_per_s: Option<f64>,
    /// Seed that reproduces this trajectory.
    pub seed: u64,
    /// How often the same experiment works with other seeds.
    pub reliability: Option<Reliability>,
    /// Frames at which something happened, in order of time.
    pub events: Vec<Event>,
    /// Energy change between the relaxed end states, eV; negative is exoergic.
    pub reaction_energy_ev: f64,
    /// Meaning of `reaction_energy_ev`.
    pub reaction: String,
    /// The same energy divided by `k_B T`.
    pub reaction_energy_kt: f64,
    /// Deliberately altered bonds. A live continuation must alter them in the same way.
    pub surrogate_bonds: Vec<SurrogateBond>,
    /// Places where something stands in for something else.
    pub surrogates: Vec<String>,
    /// Known limitations.
    pub caveats: Vec<String>,
}

/// Outcome statistics over independent seeds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reliability {
    /// What counts as success.
    pub criterion: String,
    /// Number of independent runs.
    pub runs: usize,
    /// Number of runs that met the criterion.
    pub successes: usize,
    /// `successes / runs`.
    pub success_fraction: f64,
    /// Every run that did not, with what went wrong.
    pub failures: Vec<Failure>,
}

/// One unsuccessful run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Failure {
    /// Its seed.
    pub seed: u64,
    /// How its final bonds differ from the intended ones.
    pub reason: String,
}

/// A named moment in the trajectory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    /// Identifier, such as `h_transfer`.
    pub name: String,
    /// Index of the first frame that shows it.
    pub frame: usize,
}
