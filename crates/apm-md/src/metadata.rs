//! The JSON sidecar that accompanies every baked trajectory.

use serde::{Deserialize, Serialize};

use crate::covalent::SurrogateBond;
use crate::scenario::stiffness::Stiffness;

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
    /// Places where the recording leaves out time. Frames on either side of a cut do not follow
    /// from each other and must not be blended.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<Cut>,
    /// Radius of the container around the atoms, centred on the origin, Å.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container_radius_angstrom: Option<f64>,
    /// How firmly the tool holds its tip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip_stiffness: Option<TipStiffness>,
    /// The same experiment with a slower tool.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slower: Vec<SlowerRuns>,
    /// What it takes to pull the two parts of the system from each other.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pulls: Vec<Pull>,
    /// Which molecules there are, and when.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub census: Option<Census>,
    /// What happens in each frame of a layer that is built pair by pair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<Layer>,
}

/// A layer built one encounter at a time. Frame 0 is the bare surface, and frame `n` is what
/// encounter `n - 1` of [`Layer::steps`] leaves behind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    /// How the axes of the recording and those of the places are related.
    pub axes: String,
    /// Edges of the cell that repeats, along *x* and *y* of the recording, Å.
    pub cell_angstrom: [f64; 2],
    /// Height at which atoms are kept that are not there yet, or gone, Å.
    pub parked_at_angstrom: f64,
    /// Number of encounters of each kind.
    pub counts: LayerCounts,
    /// The places, with the position of their surface carbon.
    pub places: Vec<LayerPlace>,
    /// Every atom of the recording.
    pub atoms: Vec<LayerAtom>,
    /// The encounters, in order.
    pub steps: Vec<LayerStep>,
    /// What came of putting in the products, by surrounding.
    pub products: Vec<LayerProducts>,
    /// What came of encounters with the tool present, failures included.
    pub tools: Vec<LayerTool>,
    /// What those runs mean for the sequence.
    pub tools_summary: String,
    /// Other sequences that were tried.
    pub alternatives: Vec<LayerAlternative>,
    /// The same energies from density functional theory.
    pub theory: Vec<LayerTheory>,
}

/// How many encounters of each kind there are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerCounts {
    /// Hydrogens taken off.
    pub take: usize,
    /// Pairs of carbon set down.
    pub lay: usize,
    /// Hydrogens given.
    pub give: usize,
}

/// One place of the layer.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayerPlace {
    /// Row of atoms along the belt, 0 to 9.
    pub i: usize,
    /// Position within that row, 0 to 8.
    pub j: usize,
    /// Position of the surface carbon along the belt, nm.
    pub x_nm: f64,
    /// Position of the surface carbon across the belt, nm.
    pub z_nm: f64,
}

/// One atom of the recording.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerAtom {
    /// `S` in the old surface, `A` below and `B` above in the new layer, or `H`.
    pub kind: String,
    /// Its place; for hydrogen, that of the carbon it sits on at first.
    pub place: [usize; 2],
    /// First frame in which it exists.
    pub first: usize,
    /// Last frame in which it exists.
    pub last: usize,
}

/// One encounter.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayerStep {
    /// `take` (one hydrogen), `lay` (C₂) or `give` (one hydrogen).
    pub kind: String,
    /// The carbon that the tool acts on: `S`, `A` or `B`.
    pub carbon: String,
    /// The place of that carbon, `i` and `j`.
    pub place: [usize; 2],
    /// Direction from that carbon to the hydrogen, or to where C₂ goes: *x*, *y*, *z* of the
    /// recording.
    pub side: [f64; 3],
    /// The place of the pair that is being built.
    pub pair: [usize; 2],
    /// What is around that pair.
    pub surrounding: String,
    /// Atoms that come or go.
    pub atoms: Vec<usize>,
    /// Change of the potential energy of the relaxed surface, eV. The atoms that come or go count as
    /// free atoms with no energy, so this is not the energy that the tool has to spend or gains.
    pub energy_ev: f64,
    /// Whether the state after this encounter has just the bonds of the lattice between the atoms
    /// that are there, with the hydrogens it should have.
    pub lattice_bonds: bool,
    /// How it differs, if it does. Bonds still to come count.
    pub unlike_diamond: Vec<String>,
}

/// How often the products of a group of encounters settle as they should.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayerProducts {
    /// What is around the pair.
    pub surrounding: String,
    /// How many pairs of the layer have it.
    pub pairs: usize,
    /// Tries, over all these pairs.
    pub tries: usize,
    /// Tries that ended with all the bonds of diamond.
    pub right: usize,
}

/// Runs of one encounter with the tool present.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayerTool {
    /// What is around the pair.
    pub surrounding: String,
    /// Kind of encounter and the carbon.
    pub step: String,
    /// State before the run, where it matters, and how the tool moved.
    pub course: String,
    /// Speed of the handle, m/s.
    pub tool_speed_m_per_s: f64,
    /// Number of runs.
    pub runs: usize,
    /// Runs in which the tool did its own part: just the intended bonds formed and broke.
    pub handed_over: usize,
    /// Runs after which all bonds were those of diamond.
    pub right: usize,
    /// For C₂: the shortest distance in any run between its upper carbon and a neighbour that it
    /// should bond to, Å, where that was measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nearest_neighbor_angstrom: Option<f64>,
    /// What happened instead.
    pub outcome: String,
}

/// Another way to set down a pair.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayerAlternative {
    /// What is around the pair.
    pub surrounding: String,
    /// The encounters, in order.
    pub steps: Vec<String>,
    /// How it was tried and how it ended.
    pub outcome: String,
}

/// One energy from both methods.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayerTheory {
    /// What is around the pair.
    pub surrounding: String,
    /// The reaction.
    pub reaction: String,
    /// From the potential, eV.
    pub potential_ev: f64,
    /// From density functional theory, eV.
    pub theory_ev: f64,
}

/// Stiffness of the tool at its outermost atom, relative to its handle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TipStiffness {
    /// How it was measured.
    pub method: String,
    /// Index of the atom.
    pub atom: usize,
    /// Number of frames at the start of the recording in which the surface leaves the tip alone.
    pub free_frames: usize,
    /// From the thermal motion in those frames, all runs together, N/m.
    pub thermal: Stiffness,
    /// The same from this recording alone, sideways and vertical, N/m. One short run gives no
    /// more than the order of magnitude.
    pub recording: [f64; 2],
    /// Sideways and vertical stiffness without heat, N/m.
    pub at_rest: [f64; 2],
}

/// Outcome of repeating the experiment at another speed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SlowerRuns {
    /// Cruise speed of the tool handle, m/s.
    pub tool_speed_m_per_s: f64,
    /// How often it worked.
    pub reliability: Reliability,
}

/// A frame that does not follow from the one before.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cut {
    /// Index of the first frame after the cut.
    pub frame: usize,
    /// Time of that frame since the start of the simulation, ps.
    pub time_ps: f64,
}

/// Measured resistance to one way of pulling two blocks apart, over several seeds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pull {
    /// How they were pulled.
    pub way: String,
    /// Speed of the grip, or of the lifting edge, m/s. Zero is a series of relaxed structures at
    /// absolute zero.
    pub speed_m_per_s: f64,
    /// Number of independent runs.
    pub runs: usize,
    /// Greatest pull in the mean over all runs, nN.
    pub peak_nn: f64,
    /// Mean of the greatest pulls in the single runs, nN. Averaging the curves first, as for
    /// `peak_nn`, blurs a peak that comes a little earlier or later in each run. The noise of a
    /// single run, on the other hand, can only raise its peak.
    #[serde(default)]
    pub mean_peak_nn: f64,
    /// Smallest and largest of the greatest pulls in the single runs, nN.
    pub peak_range_nn: [f64; 2],
    /// Greatest pull divided by the area of the contact, GPa.
    pub peak_pressure_gpa: f64,
    /// Travel of the grip, or of the lifting edge, at the greatest pull, Å.
    pub peak_at_angstrom: f64,
    /// Mean work done by the grip, eV.
    pub work_ev: f64,
    /// Smallest and largest work in the single runs, eV.
    pub work_range_ev: [f64; 2],
    /// Pull against travel, mean over all runs: pairs of Å and nN.
    pub curve: Vec<[f64; 2]>,
}

/// Counts of molecules over time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Census {
    /// How a molecule is recognised and what the kinds mean.
    pub criterion: String,
    /// Carbon atoms in the whole system.
    pub carbon_atoms: usize,
    /// The kinds counted, in the order of [`CensusEntry::counts`].
    pub kinds: Vec<String>,
    /// The counts, in order of time, including times that the recording leaves out.
    pub entries: Vec<CensusEntry>,
    /// Every molecule at the end, by formula.
    pub products: Vec<Product>,
    /// Share of the carbon that is in acetylene at the end.
    pub carbon_in_acetylene: f64,
    /// Share of the carbon that is in methane at the end.
    pub carbon_in_methane: f64,
}

/// The molecules at one moment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CensusEntry {
    /// Time since the start of the simulation, ps.
    pub time_ps: f64,
    /// Share of the carbon that has turned into gas.
    pub carbon_in_gas: f64,
    /// Number of molecules of each kind.
    pub counts: Vec<usize>,
}

/// A kind of molecule and how often it occurs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    /// Its formula, such as `C2H2`.
    pub formula: String,
    /// Number of molecules.
    pub count: usize,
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
