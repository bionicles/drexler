//! Turns finished runs into metadata.

use apm_md::covalent::SurrogateBond;
use apm_md::metadata::{Event, Failure, Metadata, Reliability};
use apm_md::potential;
use apm_md::scenario::placement::GERMANIUM_SURROGATE;
use apm_md::scenario::snap::{self, RELEASE_GAP, SnapExperiment, SnapRun};
use apm_md::scenario::tool_run::{self, TOOL_SPEED, ToolExperiment, ToolRun};
use apm_md::scenario::{COMMON_CAVEATS, TEMPERATURE};
use apm_md::traj::Trajectory;
use apm_md::units::BOLTZMANN;

/// The parts of the metadata that differ between scenarios.
struct Story<'a> {
    title: &'a str,
    description: String,
    thermostat: &'a str,
    time_step: f64,
    dispersion_cutoff: f64,
    seed: u64,
    trajectory: &'a Trajectory,
    tool_speed: Option<f64>,
    reliability: Reliability,
    events: Vec<(&'a str, Option<usize>)>,
    energy: f64,
    reaction: &'a str,
    surrogate_bonds: Vec<SurrogateBond>,
    surrogates: Vec<String>,
    caveats: Vec<String>,
}

impl Story<'_> {
    fn into_metadata(self) -> Metadata {
        let events = self
            .events
            .into_iter()
            .filter_map(|(name, frame)| Some(Event { name: name.into(), frame: frame? }))
            .collect();
        let caveats = COMMON_CAVEATS.map(String::from).into_iter().chain(self.caveats).collect();
        Metadata {
            title: self.title.into(),
            description: self.description,
            potential: potential::NAME.into(),
            citation: potential::CITATION.into(),
            temperature_k: TEMPERATURE,
            thermostat: self.thermostat.into(),
            time_step_fs: self.time_step,
            dispersion_cutoff_angstrom: self.dispersion_cutoff,
            frame_dt_fs: self.trajectory.frame_dt_fs.into(),
            frame_count: self.trajectory.frame_count(),
            atom_count: self.trajectory.atom_count(),
            tool_speed_m_per_s: self.tool_speed,
            seed: self.seed,
            reliability: Some(self.reliability),
            events,
            reaction_energy_ev: round(self.energy, 3),
            reaction: self.reaction.into(),
            reaction_energy_kt: round(self.energy / (BOLTZMANN * TEMPERATURE), 1),
            surrogate_bonds: self.surrogate_bonds,
            surrogates: self.surrogates,
            caveats,
        }
    }
}

fn round(x: f64, digits: i32) -> f64 {
    let scale = 10f64.powi(digits);
    (x * scale).round() / scale
}

fn reliability<'a>(criterion: &str, outcomes: impl Iterator<Item = (u64, &'a Option<String>)>) -> Reliability {
    let (mut runs, mut failures) = (0, Vec::new());
    for (seed, failure) in outcomes {
        runs += 1;
        failures.extend(failure.iter().map(|reason| Failure { seed, reason: reason.clone() }));
    }
    let successes = runs - failures.len();
    Reliability {
        criterion: criterion.into(),
        runs,
        successes,
        success_fraction: successes as f64 / runs as f64,
        failures,
    }
}

const BOND_CRITERION: &str = "At the end, the bonds of the whole system are exactly the starting \
    bonds minus the one meant to break plus the one meant to form.";

fn speed_caveat() -> String {
    format!(
        "The tool moves at {TOOL_SPEED} m/s so that the event fits in picoseconds. Proposed \
         machines would move at millimetres to centimetres per second, giving the bonds vastly \
         more time to equilibrate."
    )
}

fn alignment_caveat() -> String {
    "The handle is positioned perfectly; the success fraction reflects thermal motion only.".into()
}

/// Metadata for the hydrogen abstraction runs.
pub fn abstraction(experiment: &ToolExperiment, runs: &[ToolRun], chosen: usize) -> Metadata {
    let run = &runs[chosen];
    Story {
        title: "Hydrogen abstraction from diamond C(111):H",
        description: "An ethynyl radical (-C≡C•) on a diamondoid tool descends on one hydrogen \
            of a passivated diamond surface, bonds to it, and carries it away, leaving a radical \
            site. Only the handle's path is prescribed."
            .into(),
        thermostat: tool_run::THERMOSTAT,
        time_step: tool_run::TIME_STEP,
        dispersion_cutoff: tool_run::CUTOFF,
        seed: run.seed,
        trajectory: &run.trajectory,
        tool_speed: Some(TOOL_SPEED),
        reliability: reliability(BOND_CRITERION, runs.iter().map(|r| (r.seed, &r.failure))),
        events: vec![("h_transfer", run.formed.max(run.broken))],
        energy: experiment.reaction_energy(run),
        reaction: "tool-C≡C• + H-C(111) → tool-C≡C-H + •C(111)",
        surrogate_bonds: Vec::new(),
        surrogates: Vec::new(),
        caveats: vec![speed_caveat(), alignment_caveat()],
    }
    .into_metadata()
}

/// Metadata for the carbon placement runs.
pub fn placement(experiment: &ToolExperiment, runs: &[ToolRun], chosen: usize) -> Metadata {
    let run = &runs[chosen];
    Story {
        title: "Placing a carbon dimer on a radical site of diamond C(111)",
        description: "On the slab left by the abstraction, a second tool brings a C₂ group to \
            the radical site. Its outer carbon bonds to the surface, and withdrawing the tool \
            breaks its weaker bond to the payload. The placed group, -C≡C•, keeps one unpaired \
            electron for the next step. Only the handle's path is prescribed."
            .into(),
        thermostat: tool_run::THERMOSTAT,
        time_step: tool_run::TIME_STEP,
        dispersion_cutoff: tool_run::CUTOFF,
        seed: run.seed,
        trajectory: &run.trajectory,
        tool_speed: Some(TOOL_SPEED),
        reliability: reliability(BOND_CRITERION, runs.iter().map(|r| (r.seed, &r.failure))),
        events: vec![("payload_bonded", run.formed), ("tool_released", run.broken)],
        energy: experiment.reaction_energy(run),
        reaction: "tool-C≡C• + •C(111) → tool• + •C≡C-C(111)",
        surrogate_bonds: experiment.surrogate_bonds.clone(),
        surrogates: vec![format!(
            "The tool's apex atom is carbon standing in for germanium. Its bond to the payload \
             is scaled to {GERMANIUM_SURROGATE:.3} of a C-C bond, the ratio of the average bond \
             enthalpies of C-Ge (238 kJ/mol) and C-C (346 kJ/mol). Bond length, mass and \
             angular terms are still those of carbon."
        )],
        caveats: vec![speed_caveat(), alignment_caveat()],
    }
    .into_metadata()
}

/// Metadata for the nanoblock runs.
pub fn snap(experiment: &SnapExperiment, runs: &[SnapRun], chosen: usize) -> Metadata {
    let run = &runs[chosen];
    Story {
        title: "Two diamond nanoblocks snapping together",
        description: format!(
            "Two hydrogen-passivated diamond prisms are released at rest {RELEASE_GAP} Å apart \
             with their C(111):H faces parallel. Dispersion alone pulls them into contact, where \
             they settle at a mean gap of {:.2} Å between the facing hydrogen planes.",
            run.settled_gap
        ),
        thermostat: snap::THERMOSTAT,
        time_step: snap::TIME_STEP,
        dispersion_cutoff: snap::CUTOFF,
        seed: run.seed,
        trajectory: &run.trajectory,
        tool_speed: None,
        reliability: reliability(
            "The faces meet and stay together, and no covalent bond changes.",
            runs.iter().map(|r| (r.seed, &r.failure)),
        ),
        events: vec![("contact", run.contact)],
        energy: experiment.adhesion_energy(run),
        reaction: "two separate blocks → two blocks in contact (adhesion energy)",
        surrogate_bonds: Vec::new(),
        surrogates: Vec::new(),
        caveats: vec![
            "Dispersion is a sum over atom pairs with AIREBO parameters, which were fitted to \
             graphite and hydrocarbons. For bulk diamond they imply a Hamaker constant of 8.8e-19 J, \
             three times the 3.0e-19 J that Lifshitz theory gives, so the adhesion energy and \
             the pull are overestimated, by up to that factor."
                .into(),
            "The blocks are hexagonal prisms, not cubes, because every side of a prism can be a \
             stable, unreconstructed C(110):H face."
                .into(),
            "The heat bath on the outer bilayers also exerts a drag on the blocks. It slows the \
             approach a little and damps the bounce after first contact within picoseconds; free \
             blocks in vacuum would keep bouncing for much longer."
                .into(),
        ],
    }
    .into_metadata()
}

/// One line for the console.
pub fn summary(metadata: &Metadata) -> String {
    let reliability = metadata.reliability.as_ref();
    let (successes, runs) = reliability.map_or((0, 0), |r| (r.successes, r.runs));
    let events: Vec<String> = metadata.events.iter().map(|e| format!("{} @ {}", e.name, e.frame)).collect();
    format!(
        "{} atoms, {} frames, seed {}, {successes}/{runs} succeeded, ΔE = {:.3} eV ({:.0} kT), {}",
        metadata.atom_count,
        metadata.frame_count,
        metadata.seed,
        metadata.reaction_energy_ev,
        metadata.reaction_energy_kt,
        events.join(", "),
    )
}
