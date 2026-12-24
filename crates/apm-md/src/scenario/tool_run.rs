//! What the two tool-tip experiments have in common: a tool on a driven handle approaches an
//! anchored slab, dwells, and withdraws, and the bonds are inspected afterwards.

use glam::{DQuat, DVec3};

use super::stiffness::{self, Stiffness};
use super::{TEMPERATURE, first_lasting, potential_within, relax_structure};
use crate::build::Tool;
use crate::covalent::SurrogateBond;
use crate::neighbor::Boundary;
use crate::path::{Leg, Path};
use crate::potential::{Model, Potential};
use crate::simulation::{Config, Simulation};
use crate::structure::{Motion, Role, Structure};
use crate::traj::{Observables, Trajectory, bonds_with};
use crate::units::METRE_PER_SECOND;

/// Integration time step, fs.
pub const TIME_STEP: f64 = 0.25;

/// Range of the non-bonded interactions, Å.
pub const CUTOFF: f64 = 7.0;

/// Cruise speed of the handle, m/s.
pub const TOOL_SPEED: f64 = 50.0;

/// Slower speeds at which the outcome is checked, too, m/s.
pub const SLOWER: [f64; 2] = [25.0, 10.0];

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

/// Height of the tip above the target atom from which the surface leaves it alone, Å. The
/// hydrogens of the surface are then no nearer than the distance at which dispersion is
/// strongest.
const FREE_HEIGHT: f64 = 4.5;

/// Height of the tip above the target atom below which something can react, Å.
const REACH: f64 = 3.5;

/// Distance by which the tool is lifted to measure it on its own, Å.
const OUT_OF_REACH: f64 = 20.0;

/// Text for the metadata.
pub const THERMOSTAT: &str = "Langevin (BAOAB). While recording, only atoms next to the anchored \
    layer and to the tool handle are coupled to the bath; the reaction zone evolves freely.";

/// A bond, as a pair of atom indices.
pub type BondPair = (usize, usize);

/// The bond as [`bonds`] lists it.
fn key((i, j): BondPair) -> (u32, u32) {
    (i.min(j) as u32, i.max(j) as u32)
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

/// Where a tool goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    /// Position of the target atom, Å.
    pub target: DVec3,
    /// Direction from which the tool comes, a unit vector.
    pub axis: DVec3,
    /// What surrounds the atoms.
    pub boundary: Boundary,
}

/// A fully specified experiment, ready to run with any seed.
#[derive(Clone, Debug)]
pub struct ToolExperiment {
    /// Relaxed starting structure: the slab, its surface carbons at `z ≈ 0`, then the tool.
    pub structure: Structure,
    /// Index of the first atom that arrives with the tool.
    pub tool_start: usize,
    /// Index of the outermost atom of the tool.
    pub tip: usize,
    /// Course of the tool, along [`ToolExperiment::axis`].
    pub approach: Approach,
    /// Direction from which the tool comes, a unit vector: straight up unless it leans.
    pub axis: DVec3,
    /// How far the tool moves aside at its lowest point before it leaves, Å. Zero if it does not.
    pub swing: DVec3,
    /// What surrounds the atoms.
    pub boundary: Boundary,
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
        let aim = Aim { target: DVec3::ZERO, axis: DVec3::Z, boundary: Boundary::Open };
        Self::aimed(slab, tool, aim, approach, forms, breaks, surrogate_bonds)
    }

    /// The same for any target and direction.
    pub fn aimed(
        slab: Structure,
        tool: Tool,
        aim: Aim,
        approach: Approach,
        forms: BondPair,
        breaks: BondPair,
        surrogate_bonds: Vec<SurrogateBond>,
    ) -> Self {
        let Aim { target, axis, boundary } = aim;
        let Tool { structure: mut hanging, tip, .. } = tool;
        if axis != DVec3::Z {
            hanging.rotate(DQuat::from_rotation_arc(DVec3::Z, axis));
        }
        hanging.translate(target + axis * approach.start - hanging.atoms[tip].position);
        let mut structure = slab;
        let tool_start = structure.append(&hanging);
        let tip = tool_start + tip;
        let mut experiment = Self {
            structure,
            tool_start,
            tip,
            approach,
            axis,
            swing: DVec3::ZERO,
            boundary,
            forms,
            breaks,
            surrogate_bonds,
        };
        let mut potential = experiment.potential();
        relax_structure(&mut experiment.structure, &mut potential);
        experiment
    }

    fn potential(&self) -> Potential {
        let mut potential = potential_within(&self.structure, self.boundary, CUTOFF);
        potential.set_surrogates(self.surrogate_bonds.clone());
        potential
    }

    fn path(&self, speed: f64) -> Path {
        let speed = speed * METRE_PER_SECOND;
        let Approach { start, lowest, end } = self.approach;
        let to = |rise: f64| Leg::Move { by: self.axis * rise, speed };
        let mut legs = vec![to(lowest - start), Leg::Hold(DWELL)];
        if self.swing != DVec3::ZERO {
            legs.extend([Leg::Move { by: self.swing, speed }, Leg::Hold(DWELL)]);
        }
        legs.push(to(end - lowest));
        Path::new(legs)
    }

    /// Number of frames at [`TOOL_SPEED`] in which the surface does not yet hold the tip.
    pub fn free_frames(&self) -> usize {
        let path = self.path(TOOL_SPEED);
        let height =
            |frame: &usize| self.approach.start + path.displacement(*frame as f64 * FRAME_INTERVAL).dot(self.axis);
        (0..).take_while(|frame| height(frame) > FREE_HEIGHT).count()
    }

    /// Time in one run at [`TOOL_SPEED`] during which the tip is close enough to react, fs.
    pub fn time_in_reach(&self) -> f64 {
        let path = self.path(TOOL_SPEED);
        let steps = (path.duration() / TIME_STEP) as usize;
        let height = |step: usize| self.approach.start + path.displacement(step as f64 * TIME_STEP).dot(self.axis);
        (0..steps).filter(|&step| height(step) < REACH).count() as f64 * TIME_STEP
    }

    /// Stiffness of the tool at its tip, measured on `runs` before the surface comes into play.
    pub fn stiffness(&self, runs: &[ToolRun]) -> Stiffness {
        let runs: Vec<&Trajectory> = runs.iter().map(|run| &run.trajectory).collect();
        stiffness::thermal(&runs, self.tip, self.free_frames(), TEMPERATURE)
    }

    /// The same from a single run, sideways and vertical, N/m.
    pub fn stiffness_in(&self, run: &ToolRun) -> [f64; 2] {
        stiffness::thermal_once(&run.trajectory, self.tip, self.free_frames(), TEMPERATURE)
    }

    /// Sideways and vertical stiffness of the tool at its tip without heat, N/m.
    pub fn stiffness_at_rest(&self) -> [f64; 2] {
        let mut structure = self.structure.clone();
        for atom in &mut structure.atoms[self.tool_start..] {
            atom.position.z += OUT_OF_REACH;
        }
        stiffness::at_rest(&structure, &mut self.potential(), self.tip)
    }

    /// Bonds the finished experiment should have.
    fn intended_bonds(&self) -> Vec<(u32, u32)> {
        let positions = self.structure.positions();
        let mut intended =
            bonds_with(&self.structure.elements(), &positions, &self.surrogate_bonds, self.boundary);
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

    /// Equilibrates and then performs the experiment at [`TOOL_SPEED`].
    pub fn run(&self, seed: u64) -> ToolRun {
        self.run_at(seed, TOOL_SPEED)
    }

    /// The same with the tool cruising at `speed` m/s, in about as many frames.
    pub fn run_at(&self, seed: u64, speed: f64) -> ToolRun {
        let config = Config {
            time_step: TIME_STEP,
            temperature: TEMPERATURE,
            friction: EQUILIBRATION_FRICTION,
            model: Model::full(CUTOFF),
            seed,
            surrogate_bonds: self.surrogate_bonds.clone(),
        };
        let mut simulation = Simulation::within(&self.structure, self.boundary, config);
        simulation.randomize_velocities();
        simulation.step((EQUILIBRATION / TIME_STEP) as usize);

        let bath = simulation.thermostat_mut();
        bath.coupled = self.reservoir();
        bath.friction = RESERVOIR_FRICTION;
        simulation.reset_ledger();
        let path = self.path(speed);
        let steps_per_frame = (FRAME_INTERVAL * TOOL_SPEED / speed / TIME_STEP) as usize;
        let interval = steps_per_frame as f64 * TIME_STEP;
        let frames = (path.duration() / interval).ceil() as usize;
        simulation.follow(path);

        let mut trajectory = Trajectory::new(&self.structure, interval as f32);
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
        let bonded = |frame: usize, bond: BondPair| {
            let positions = trajectory.structure(frame).positions();
            bonds_with(&elements, &positions, &self.surrogate_bonds, self.boundary).contains(&key(bond))
        };
        let frames = trajectory.frame_count();
        ToolRun {
            seed,
            failure: self.compare_bonds(&bonds_with(
                &elements,
                &last.positions(),
                &self.surrogate_bonds,
                self.boundary,
            )),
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
            atom.position += self.axis * (self.approach.end - self.approach.start);
        }
        let mut after = run.last.clone();
        let mut potential = self.potential();
        let start = relax_structure(&mut before, &mut potential);
        relax_structure(&mut after, &mut potential) - start
    }
}
