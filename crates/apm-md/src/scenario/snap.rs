//! Self-assembly by dispersion: two hydrogen-passivated diamond nanoblocks are released a few
//! ångström apart and pull themselves into contact.
//!
//! Nothing pushes the blocks. To let them come to rest instead of bouncing for ever, the bilayer
//! of each block furthest from the contact is coupled to a heat bath, standing in for whatever
//! holds the block in a real assembler. The bath's friction also acts as a mild drag.

use std::ops::Range;

use glam::DVec3;

use super::{TEMPERATURE, potential_for, relax_structure};
use crate::build::block;
use crate::element::Element;
use crate::potential::Model;
use crate::simulation::{Config, Simulation};
use crate::structure::Structure;
use crate::traj::{Observables, Trajectory, bonds};

/// Distance from the axis of a block to its sides, Å, and its height in bilayers.
const BLOCK: (f64, usize) = (8.6, 8);

/// Gap between the facing hydrogen planes at release, Å.
pub const RELEASE_GAP: f64 = 5.0;

/// Integration time step, fs. No bonds form or break here, so it can be longer than for the
/// reactions.
pub const TIME_STEP: f64 = 0.5;

/// Range of the dispersion in the dynamics, Å.
pub const CUTOFF: f64 = 10.0;

/// Range used for the reported adhesion energy, Å.
const STATIC_CUTOFF: f64 = 24.0;

/// Recorded time after release, fs.
const DURATION: f64 = 20_000.0;

/// Time between frames, fs.
pub const FRAME_INTERVAL: f64 = 80.0;

/// Friction on the outermost bilayers after release, fs⁻¹.
const MOUNT_FRICTION: f64 = 0.004;

/// Thickness of the layer coupled to the bath, hydrogens included, Å.
const MOUNT_DEPTH: f64 = 2.0;

/// Separation at which the blocks are brought to temperature, out of each other's reach, Å.
const APART: f64 = 40.0;

/// Equilibration before release, fs.
const EQUILIBRATION: f64 = 2000.0;

/// Text for the metadata.
pub const THERMOSTAT: &str = "Langevin (BAOAB). Each block is equilibrated separately and its net \
    translation and rotation are removed. After release only the outermost bilayer of each \
    block, away from the contact, is coupled to the bath.";

/// The two relaxed blocks, ready to be released with any seed.
#[derive(Clone, Debug)]
pub struct SnapExperiment {
    /// Both blocks, `RELEASE_GAP` apart along z.
    pub structure: Structure,
    /// Atoms in the lower block; the rest are the upper block.
    per_block: usize,
    /// Hydrogens of the lower block's top face and of the upper block's bottom face.
    faces: [Vec<usize>; 2],
    /// Atoms coupled to the bath after release.
    mount: Vec<bool>,
}

/// Result of one release.
#[derive(Clone, Debug)]
pub struct SnapRun {
    /// Seed it was run with.
    pub seed: u64,
    /// The recording.
    pub trajectory: Trajectory,
    /// Final atoms.
    pub last: Structure,
    /// First frame at which the gap is as small as its settled mean.
    pub contact: Option<usize>,
    /// Mean gap over the last quarter of the recording, Å.
    pub settled_gap: f64,
    /// What went wrong, if anything.
    pub failure: Option<String>,
}

/// Mean position of the atoms with the given indices.
fn mean(positions: &[DVec3], indices: &[usize]) -> DVec3 {
    indices.iter().map(|&i| positions[i]).sum::<DVec3>() / indices.len() as f64
}

impl Default for SnapExperiment {
    fn default() -> Self {
        Self::new()
    }
}

impl SnapExperiment {
    /// Relaxes a block and places two copies face to face.
    pub fn new() -> Self {
        let mut lower = block(BLOCK.0, BLOCK.1);
        let mut potential = potential_for(&lower, CUTOFF);
        relax_structure(&mut lower, &mut potential);
        let per_block = lower.atoms.len();
        let extreme = |sign: f64| {
            let heights = lower.atoms.iter().map(|a| sign * a.position.z);
            let limit = heights.fold(f64::NEG_INFINITY, f64::max) - 0.3;
            let on_face = |i: &usize| {
                let atom = &lower.atoms[*i];
                atom.element == Element::H && sign * atom.position.z > limit
            };
            (0..per_block).filter(on_face).collect::<Vec<usize>>()
        };
        let (top, bottom) = (extreme(1.0), extreme(-1.0));

        let positions = lower.positions();
        let rise = mean(&positions, &top).z - mean(&positions, &bottom).z + RELEASE_GAP;
        let mut upper = lower.clone();
        upper.translate(DVec3::Z * rise);
        let mut structure = lower;
        structure.append(&upper);
        structure.translate(DVec3::Z * (-0.5 * rise));
        let faces = [top, bottom.iter().map(|i| i + per_block).collect()];
        let end = structure.atoms.iter().map(|a| a.position.z).fold(0.0, f64::max);
        let mount = structure.atoms.iter().map(|a| a.position.z.abs() > end - MOUNT_DEPTH);
        Self { mount: mount.collect(), structure, per_block, faces }
    }

    fn blocks(&self) -> [Range<usize>; 2] {
        [0..self.per_block, self.per_block..2 * self.per_block]
    }

    /// Gap between the facing hydrogen planes, Å.
    fn gap(&self, positions: &[DVec3]) -> f64 {
        let [top, bottom] = &self.faces;
        mean(positions, bottom).z - mean(positions, top).z
    }

    /// A copy of `structure` with the upper block lifted by `by` Å.
    fn lifted(&self, structure: &Structure, by: f64) -> Structure {
        let mut lifted = structure.clone();
        for atom in &mut lifted.atoms[self.per_block..] {
            atom.position.z += by;
        }
        lifted
    }

    /// Both blocks at temperature, at the release separation, without net motion of either.
    fn thermalised(&self, seed: u64) -> Structure {
        let mut apart = self.lifted(&self.structure, APART);
        let config = Config {
            time_step: TIME_STEP,
            temperature: TEMPERATURE,
            friction: 0.01,
            model: Model::full(CUTOFF),
            seed,
            surrogate_bonds: Vec::new(),
        };
        let mut simulation = Simulation::new(&apart, config);
        simulation.randomize_velocities();
        simulation.step((EQUILIBRATION / TIME_STEP) as usize);
        for (block, home) in self.blocks().into_iter().zip([0.0, APART]) {
            let expected = self.centre(&self.structure.positions(), block.clone()) + DVec3::Z * home;
            let shift = expected - self.centre(simulation.positions(), block.clone());
            simulation.remove_rigid_motion(block.clone());
            for i in block {
                apart.atoms[i].position = simulation.positions()[i] + shift;
                apart.atoms[i].velocity = simulation.velocities()[i];
            }
        }
        self.lifted(&apart, -APART)
    }

    fn centre(&self, positions: &[DVec3], block: Range<usize>) -> DVec3 {
        mean(positions, &block.collect::<Vec<_>>())
    }

    /// Releases the blocks and records what happens.
    pub fn run(&self, seed: u64) -> SnapRun {
        let start = self.thermalised(seed);
        let config = Config {
            time_step: TIME_STEP,
            temperature: TEMPERATURE,
            friction: MOUNT_FRICTION,
            model: Model::full(CUTOFF),
            seed,
            surrogate_bonds: Vec::new(),
        };
        let mut simulation = Simulation::new(&start, config);
        simulation.thermostat_mut().coupled.clone_from(&self.mount);
        let reference = simulation.potential_energy().total();
        let mut trajectory = Trajectory::new(&start, FRAME_INTERVAL as f32);
        let frames = (DURATION / FRAME_INTERVAL) as usize;
        for frame in 0..=frames {
            if frame > 0 {
                simulation.step((FRAME_INTERVAL / TIME_STEP) as usize);
            }
            let observables = Observables {
                potential_energy: (simulation.potential_energy().total() - reference) as f32,
                temperature: simulation.temperature() as f32,
                handle_work: 0.0,
                tool_height: self.gap(simulation.positions()) as f32,
            };
            trajectory.push(simulation.positions(), observables);
        }
        let mut last = start;
        last.set_positions(simulation.positions());
        self.judge(seed, trajectory, last)
    }

    fn judge(&self, seed: u64, trajectory: Trajectory, last: Structure) -> SnapRun {
        let gaps: Vec<f64> = trajectory.observables.iter().map(|o| f64::from(o.tool_height)).collect();
        let settled = &gaps[3 * gaps.len() / 4..];
        let settled_gap = settled.iter().sum::<f64>() / settled.len() as f64;
        let elements = last.elements();
        let failure = if bonds(&elements, &last.positions()) != bonds(&elements, &self.structure.positions()) {
            Some("covalent bonds changed".into())
        } else if settled_gap > 0.6 * RELEASE_GAP {
            Some(format!("no contact: gap still {settled_gap:.2} Å"))
        } else {
            None
        };
        SnapRun {
            seed,
            contact: gaps.iter().position(|&g| g <= settled_gap),
            settled_gap,
            failure,
            trajectory,
            last,
        }
    }

    /// Energy of the relaxed contact minus that of the relaxed, separated blocks, eV.
    pub fn adhesion_energy(&self, run: &SnapRun) -> f64 {
        let mut joined = run.last.clone();
        let mut apart = self.lifted(&self.structure, 2.0 * APART);
        let mut potential = potential_for(&joined, STATIC_CUTOFF);
        relax_structure(&mut joined, &mut potential) - relax_structure(&mut apart, &mut potential)
    }
}
