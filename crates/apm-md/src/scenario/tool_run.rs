//! What the two tool-tip experiments have in common: a tool on a driven handle approaches an
//! anchored slab, dwells, and withdraws, and the bonds are inspected afterwards.

use glam::DVec3;

use super::{TEMPERATURE, potential_for, relax_structure};
use crate::build::Tool;
use crate::covalent::SurrogateBond;
use crate::path::{Leg, Path};
use crate::potential::Potential;
use crate::simulation::{Config, Simulation};
use crate::structure::{Motion, Role, Structure};
use crate::traj::{Observables, Trajectory, bonds};
use crate::units::METRE_PER_SECOND;

/// Integration time step, fs.
pub const TIME_STEP: f64 = 0.25;

/// Range of the non-bonded interactions, Å.
pub const CUTOFF: f64 = 7.0;

/// Cruise speed of the handle, m/s.
pub const TOOL_SPEED: f64 = 50.0;

/// Time between frames, fs.
pub const FRAME_INTERVAL: f64 = 70.0;

/// Time the tool rests at its lowest point, fs.
const DWELL: f64 = 1000.0;

/// Equilibration at temperature before recording starts, fs.
const EQUILIBRATION: f64 = 2000.0;

/// Friction while equilibrating every free atom, fs⁻¹.
const EQUILIBRATION_FRICTION: f64 = 0.01;

/// Friction on the heat-reservoir atoms while recording, fs⁻¹.
const RESERVOIR_FRICTION: f64 = 0.005;

/// Atoms this close to a held or driven atom belong to the heat reservoir, Å.
const RESERVOIR_DEPTH: f64 = 2.2;

/// Text for the metadata.
pub const THERMOSTAT: &str = "Langevin (BAOAB). While recording, only atoms next to the anchored \
    layer and to the tool handle are coupled to the bath; the reaction zone evolves freely.";

/// A bond, as a pair of atom indices.
pub type BondPair = (usize, usize);

/// The bond as [`bonds`] lists it.
fn key((i, j): BondPair) -> (u32, u32) {
    (i.min(j) as u32, i.max(j) as u32)
}

/// First of `frames` from which `holds` stays true until the end, if there is one.
fn first_lasting(frames: usize, holds: impl Fn(usize) -> bool) -> Option<usize> {
    let lasting = (0..frames).rev().take_while(|&f| holds(f)).count();
    (lasting > 0).then(|| frames - lasting)
}

/// Heights the handle would bring an unloaded tool's tip to, Å above the target atom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach {
    /// At the start.
    pub start: f64,
    /// At the turning point.
    pub lowest: f64,
    /// At the end.
    pub end: f64,
}

/// A fully specified experiment, ready to run with any seed.
#[derive(Clone, Debug)]
pub struct ToolExperiment {
    /// Relaxed starting structure: the slab, its surface carbons at `z ≈ 0`, then the tool.
    pub structure: Structure,
    /// Index of the first atom that arrives with the tool.
    pub tool_start: usize,
    /// Vertical course of the tool.
    pub approach: Approach,
    /// Bond that must form.
    pub forms: BondPair,
    /// Bond that must break.
    pub breaks: BondPair,
    /// Deliberately altered bonds.
    pub surrogate_bonds: Vec<SurrogateBond>,
}

/// Result of running a [`ToolExperiment`] once.
#[derive(Clone, Debug)]
pub struct ToolRun {
    /// Seed it was run with.
    pub seed: u64,
    /// The recording.
    pub trajectory: Trajectory,
    /// Final atoms, with velocities.
    pub last: Structure,
    /// `None` if the final bonds are exactly the intended ones, else the differences.
    pub failure: Option<String>,
    /// First frame from which the intended bond exists for good.
    pub formed: Option<usize>,
    /// First frame from which the intended bond is broken for good.
    pub broken: Option<usize>,
}

impl ToolExperiment {
    /// Hangs `tool` above the origin of `slab` and relaxes both. Atom indices refer to the slab
    /// followed by the tool.
    pub fn new(
        slab: Structure,
        tool: Tool,
        approach: Approach,
        forms: BondPair,
        breaks: BondPair,
        surrogate_bonds: Vec<SurrogateBond>,
    ) -> Self {
        let Tool { structure: mut hanging, tip, .. } = tool;
        hanging.translate(DVec3::Z * approach.start - hanging.atoms[tip].position);
        let mut structure = slab;
        let tool_start = structure.append(&hanging);
        let mut experiment = Self { structure, tool_start, approach, forms, breaks, surrogate_bonds };
        let mut potential = experiment.potential();
        relax_structure(&mut experiment.structure, &mut potential);
        experiment
    }

    fn potential(&self) -> Potential {
        let mut potential = potential_for(&self.structure, CUTOFF);
        potential.set_surrogates(self.surrogate_bonds.clone());
        potential
    }

    fn path(&self) -> Path {
        let speed = TOOL_SPEED * METRE_PER_SECOND;
        let Approach { start, lowest, end } = self.approach;
        let to = |rise: f64| Leg::Move { by: DVec3::Z * rise, speed };
        Path::new(vec![to(lowest - start), Leg::Hold(DWELL), to(end - lowest)])
    }

    /// Bonds the finished experiment should have.
    fn intended_bonds(&self) -> Vec<(u32, u32)> {
        let mut intended = bonds(&self.structure.elements(), &self.structure.positions());
        intended.retain(|&b| b != key(self.breaks));
        intended.push(key(self.forms));
        intended.sort_unstable();
        intended
    }

    /// Atoms near a held or driven atom, which carry the heat bath.
    fn reservoir(&self) -> Vec<bool> {
        let atoms = &self.structure.atoms;
        let held: Vec<DVec3> = atoms.iter().filter(|a| a.motion != Motion::Free).map(|a| a.position).collect();
        let near = |x: DVec3| held.iter().any(|h| h.distance(x) < RESERVOIR_DEPTH);
        atoms.iter().map(|a| a.motion == Motion::Free && near(a.position)).collect()
    }

    /// Equilibrates and then performs the experiment.
    pub fn run(&self, seed: u64) -> ToolRun {
        let config = Config {
            time_step: TIME_STEP,
            temperature: TEMPERATURE,
            friction: EQUILIBRATION_FRICTION,
            cutoff: CUTOFF,
            seed,
            surrogate_bonds: self.surrogate_bonds.clone(),
        };
        let mut simulation = Simulation::new(&self.structure, config);
        simulation.randomize_velocities();
        simulation.step((EQUILIBRATION / TIME_STEP) as usize);

        let bath = simulation.thermostat_mut();
        bath.coupled = self.reservoir();
        bath.friction = RESERVOIR_FRICTION;
        simulation.reset_ledger();
        let path = self.path();
        let steps_per_frame = (FRAME_INTERVAL / TIME_STEP) as usize;
        let frames = (path.duration() / FRAME_INTERVAL).ceil() as usize;
        simulation.follow(path);

        let mut trajectory = Trajectory::new(&self.structure, FRAME_INTERVAL as f32);
        let reference = simulation.potential_energy().total();
        for frame in 0..=frames {
            if frame > 0 {
                simulation.step(steps_per_frame);
            }
            trajectory.push(simulation.positions(), self.observe(&simulation, reference));
        }
        self.judge(seed, trajectory, &simulation)
    }

    fn observe(&self, simulation: &Simulation, reference: f64) -> Observables {
        let lowest = simulation
            .positions()
            .iter()
            .zip(&self.structure.atoms)
            .filter(|(_, a)| a.role == Role::Tool)
            .map(|(x, _)| x.z)
            .fold(f64::INFINITY, f64::min);
        Observables {
            potential_energy: (simulation.potential_energy().total() - reference) as f32,
            temperature: simulation.temperature() as f32,
            handle_work: simulation.ledger().handle_work as f32,
            tool_height: lowest as f32,
        }
    }

    fn judge(&self, seed: u64, trajectory: Trajectory, simulation: &Simulation) -> ToolRun {
        let elements = self.structure.elements();
        let mut last = self.structure.clone();
        for ((atom, &x), &v) in last.atoms.iter_mut().zip(simulation.positions()).zip(simulation.velocities()) {
            (atom.position, atom.velocity) = (x, v);
        }
        let bonded = |frame: usize, bond: BondPair| trajectory.bonds(frame).contains(&key(bond));
        let frames = trajectory.frame_count();
        ToolRun {
            seed,
            failure: self.compare_bonds(&bonds(&elements, &last.positions())),
            formed: first_lasting(frames, |f| bonded(f, self.forms)),
            broken: first_lasting(frames, |f| !bonded(f, self.breaks)),
            trajectory,
            last,
        }
    }

    fn compare_bonds(&self, found: &[(u32, u32)]) -> Option<String> {
        let intended = self.intended_bonds();
        let describe = |bonds: Vec<&(u32, u32)>| {
            let atoms = &self.structure.atoms;
            let name = |i: u32| {
                let atom = &atoms[i as usize];
                format!("{}{i} ({:?})", atom.element.symbol(), atom.role)
            };
            let names: Vec<String> = bonds.iter().map(|(i, j)| format!("{}-{}", name(*i), name(*j))).collect();
            names.join(", ")
        };
        let missing: Vec<_> = intended.iter().filter(|b| !found.contains(b)).collect();
        let extra: Vec<_> = found.iter().filter(|b| !intended.contains(b)).collect();
        (!missing.is_empty() || !extra.is_empty())
            .then(|| format!("missing [{}]; extra [{}]", describe(missing), describe(extra)))
    }

    /// Static energy change: the relaxed final structure of `run`, minus the relaxed starting
    /// structure with its tool lifted to the same height, eV.
    pub fn reaction_energy(&self, run: &ToolRun) -> f64 {
        let mut before = self.structure.clone();
        for atom in &mut before.atoms[self.tool_start..] {
            atom.position.z += self.approach.end - self.approach.start;
        }
        let mut after = run.last.clone();
        let mut potential = self.potential();
        let start = relax_structure(&mut before, &mut potential);
        relax_structure(&mut after, &mut potential) - start
    }
}
