//! Taking two diamond nanoblocks apart again, in two ways: straight up, the whole face at once,
//! and from one edge, like opening a book.
//!
//! The blocks are the ones that [`snap`](super::snap) left in contact. The lower one stands on
//! an anchored bilayer. The upper one is held by its topmost bilayer in a rigid grip, and only
//! the course of that grip is prescribed. The pull is read from the energy ledger: it is the
//! work the grip has to do for each ångström it moves.

use glam::{DQuat, DVec3};

use super::{TEMPERATURE, first_lasting, mean, potential_for};
use crate::build::LATTICE_CONSTANT;
use crate::element::Element;
use crate::minimize::relax;
use crate::neighbor::{Boundary, for_each_pair};
use crate::path::{Hinge, Leg, Path};
use crate::potential::{Model, Potential};
use crate::simulation::{Config, Simulation};
use crate::structure::{Motion, Role, Structure};
use crate::traj::{Observables, Trajectory, bonds};
use crate::units::{METRE_PER_SECOND, NANONEWTON};

/// Integration time step, fs. No bonds form or break here.
pub const TIME_STEP: f64 = 0.5;

/// Range of the dispersion in the dynamics, Å. The same as while the blocks met.
pub const CUTOFF: f64 = 10.0;

/// Speeds of the grip (or, when it turns, of the lifting edge), m/s. The first is recorded.
pub const SPEEDS: [f64; 2] = [20.0, 40.0];

/// Distance travelled at these speeds between frames, Å.
const FRAME_TRAVEL: f64 = 0.08;

/// Thickness of the layers that are held, hydrogens included, Å.
const HELD_DEPTH: f64 = 2.0;

/// How far the block is lifted, straight or after the turn, Å.
const LIFT: f64 = 8.0;

/// Angle through which the joint is opened from its edge, rad.
const OPENING: f64 = 0.6;

/// Equilibration before the grip starts to move, fs.
const EQUILIBRATION: f64 = 2000.0;

/// Friction while equilibrating every free atom, fs⁻¹.
const EQUILIBRATION_FRICTION: f64 = 0.01;

/// Friction on the heat-reservoir atoms while the grip moves, fs⁻¹.
const RESERVOIR_FRICTION: f64 = 0.005;

/// Atoms this close to an anchored atom belong to the heat reservoir, Å.
const RESERVOIR_DEPTH: f64 = 2.2;

/// Travel over which the pull is averaged to tame the thermal noise, in frames.
const SMOOTHING: usize = 5;

/// Step of the grip between relaxed structures, Å.
pub const STATIC_STEP: f64 = 0.1;

/// Range used for the reported energy of separation, Å.
const STATIC_CUTOFF: f64 = 24.0;

/// Separation at which the blocks no longer feel each other at all, Å.
const FAR_APART: f64 = 80.0;

/// Text for the metadata.
pub const THERMOSTAT: &str = "Langevin (BAOAB). While the grip moves, only atoms next to the \
    anchored layer of the lower block are coupled to the bath. The upper block is not, because a \
    bath at rest would hold back a moving block.";

/// Widening of the gap at the lifting edge that counts as open, Å. The attraction between two
/// flat faces is past its greatest pull by then.
const OPEN: f64 = 1.5;

/// Distance between the nearest atoms of two blocks that count as apart, Å.
const CLEARANCE: f64 = 5.0;

/// Largest residual force on an atom of a relaxed structure, eV/Å. Small, because in the total
/// force on a block the residuals of hundreds of atoms add up.
const FORCE_TOLERANCE: f64 = 1e-4;

/// How the upper block is taken off the lower one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Straight up, the whole face at once.
    Straight,
    /// Turned about one of its bottom edges until the joint gapes, then lifted.
    FromEdge,
}

/// Two blocks in contact, one held at the bottom and one at the top.
#[derive(Clone, Debug)]
pub struct PeelExperiment {
    /// The relaxed pair, with the joint in the plane `z = 0`.
    pub structure: Structure,
    /// Atoms in the lower block; the rest are the upper block.
    per_block: usize,
    /// Hydrogens of the lower block's top face and of the upper block's bottom face.
    faces: [Vec<usize>; 2],
    /// The upper block's bottom edge about which it turns.
    hinge: Hinge,
    /// Distance from the hinge to the opposite edge of the face, Å.
    pub width: f64,
}

/// How the contact holds out against the grip. Force and travel are those of the grip, or of the
/// lifting edge while the block turns.
#[derive(Clone, Debug)]
pub struct Resistance {
    /// Pull, nN, against travel, Å: pairs of travel and pull.
    pub curve: Vec<(f64, f64)>,
    /// Work done by the grip from start to finish, eV.
    pub work: f64,
}

/// Result of one parting.
#[derive(Clone, Debug)]
pub struct PeelRun {
    /// Seed it was run with.
    pub seed: u64,
    /// How the block was taken off.
    pub way: Way,
    /// Speed of the grip, or of the lifting edge while it turns, m/s.
    pub speed: f64,
    /// The recording.
    pub trajectory: Trajectory,
    /// What the grip felt.
    pub resistance: Resistance,
    /// First frame from which the lifting edge is open for good.
    pub opens: Option<usize>,
    /// First frame from which the blocks are out of each other's reach for good.
    pub apart: Option<usize>,
    /// What went wrong, if anything.
    pub failure: Option<String>,
}

/// Relaxes the free atoms in place and returns the energy, eV.
fn settle(structure: &mut Structure, potential: &mut Potential) -> f64 {
    let mut positions = structure.positions();
    let relaxed = relax(potential, &mut positions, &structure.movable(), FORCE_TOLERANCE, 20_000);
    structure.set_positions(&positions);
    relaxed.energy.total()
}

/// Mean height of some atoms, Å.
fn height(positions: &[DVec3], indices: &[usize]) -> f64 {
    mean(indices.iter().map(|&i| positions[i].z))
}

/// Turns and shifts the pair in the last frame of the `snap` recording so that the lower block
/// stands as it did in the first frame. On the way into contact both had drifted and turned.
pub fn contact(snap: &Trajectory) -> Structure {
    let (reference, mut pair) = (snap.structure(0), snap.structure(snap.frame_count() - 1));
    let lower = 0..reference.atoms.len() / 2;
    let centre = |s: &Structure| {
        let sum: DVec3 = s.atoms[lower.clone()].iter().map(|a| a.position).sum();
        sum / lower.len() as f64
    };
    let home = centre(&reference);
    pair.translate(-centre(&pair));
    // First moment of the block along an axis of the reference: the direction this axis has now.
    let axis = |along: DVec3| -> DVec3 {
        let atoms = reference.atoms[lower.clone()].iter().zip(&pair.atoms);
        atoms.map(|(a, b)| b.position * (a.position - home).dot(along)).sum()
    };
    let upright = DQuat::from_rotation_arc(axis(DVec3::Z).normalize(), DVec3::Z);
    let side = upright * axis(DVec3::X);
    pair.rotate(DQuat::from_rotation_z(-side.y.atan2(side.x)) * upright);
    pair
}

impl PeelExperiment {
    /// Relaxes `pair`, two equal blocks in contact, one above the other, and takes hold of them.
    pub fn new(mut pair: Structure) -> Self {
        let mut potential = potential_for(&pair, CUTOFF);
        settle(&mut pair, &mut potential);
        let per_block = pair.atoms.len() / 2;
        let block = |upper: bool| if upper { per_block..2 * per_block } else { 0..per_block };
        let extreme = |upper: bool, sign: f64| {
            block(upper).map(|i| sign * pair.atoms[i].position.z).fold(f64::NEG_INFINITY, f64::max)
        };
        let face = |upper: bool, sign: f64| {
            let limit = extreme(upper, sign) - 0.5;
            let on_face =
                |i: &usize| pair.atoms[*i].element == Element::H && sign * pair.atoms[*i].position.z > limit;
            block(upper).filter(on_face).collect::<Vec<usize>>()
        };
        let faces = [face(false, 1.0), face(true, -1.0)];
        let (bottom, top) = (-extreme(false, -1.0), extreme(true, 1.0));
        for (i, atom) in pair.atoms.iter_mut().enumerate() {
            if i < per_block && atom.position.z < bottom + HELD_DEPTH {
                (atom.role, atom.motion) = (Role::Anchor, Motion::Fixed);
            } else if i >= per_block && atom.position.z > top - HELD_DEPTH {
                atom.motion = Motion::Driven;
            }
        }
        let positions = pair.positions();
        let joint = 0.5 * (height(&positions, &faces[0]) + height(&positions, &faces[1]));
        pair.translate(DVec3::NEG_Z * joint);

        let across = |i: &usize| pair.atoms[*i].position.x;
        let far = faces[1].iter().map(across).fold(f64::INFINITY, f64::min);
        let near = faces[1].iter().map(across).fold(f64::NEG_INFINITY, f64::max);
        let point = DVec3::new(far, 0.0, height(&pair.positions(), &faces[1]));
        // Turning about −y lifts the side at +x.
        let hinge = Hinge { point, axis: DVec3::NEG_Y };
        Self { structure: pair, per_block, faces, hinge, width: near - far }
    }

    /// Area of the contact, nm²: that of the C(111) surface cells under the facing hydrogens.
    pub fn area(&self) -> f64 {
        let cell = LATTICE_CONSTANT.powi(2) * 3f64.sqrt() / 4.0;
        self.faces[0].len() as f64 * cell / 100.0
    }

    /// Course of the grip at `speed` Å/fs.
    fn path(&self, way: Way, speed: f64) -> Path {
        let lift = Leg::Move { by: DVec3::Z * LIFT, speed };
        match way {
            Way::Straight => Path::new(vec![lift]),
            Way::FromEdge => {
                let turn = Leg::Turn { hinge: self.hinge, angle: OPENING, rate: speed / self.width };
                Path::new(vec![turn, lift])
            }
        }
    }

    /// Mean gap between the facing hydrogen planes, Å.
    fn gap(&self, positions: &[DVec3]) -> f64 {
        height(positions, &self.faces[1]) - height(positions, &self.faces[0])
    }

    /// Gap at the lifting edge: between the hydrogens on the third of each face next to it, Å.
    fn edge_gap(&self, positions: &[DVec3]) -> f64 {
        let near = self.hinge.point.x + self.width * 2.0 / 3.0;
        let heights = self.faces.each_ref().map(|face| {
            let edge: Vec<usize> =
                face.iter().copied().filter(|&i| self.structure.atoms[i].position.x > near).collect();
            height(positions, &edge)
        });
        heights[1] - heights[0]
    }

    /// Whether no atom of one block is within `CLEARANCE` of an atom of the other.
    fn clear(&self, positions: &[DVec3]) -> bool {
        let mut clear = true;
        for_each_pair(positions, Boundary::Open, CLEARANCE, |i, j| {
            clear &= (i < self.per_block) == (j < self.per_block);
        });
        clear
    }

    /// Free atoms near the anchored ones, which carry the heat bath.
    fn reservoir(&self) -> Vec<bool> {
        let atoms = &self.structure.atoms;
        let held: Vec<DVec3> = atoms.iter().filter(|a| a.motion == Motion::Fixed).map(|a| a.position).collect();
        let near = |x: DVec3| held.iter().any(|h| h.distance(x) < RESERVOIR_DEPTH);
        atoms.iter().map(|a| a.motion == Motion::Free && near(a.position)).collect()
    }

    /// Takes the upper block off with the grip moving at `speed` m/s.
    pub fn run(&self, way: Way, speed: f64, seed: u64) -> PeelRun {
        let config = Config {
            time_step: TIME_STEP,
            temperature: TEMPERATURE,
            friction: EQUILIBRATION_FRICTION,
            model: Model::full(CUTOFF),
            seed,
            surrogate_bonds: Vec::new(),
        };
        let mut simulation = Simulation::new(&self.structure, config);
        simulation.randomize_velocities();
        simulation.step((EQUILIBRATION / TIME_STEP) as usize);
        let bath = simulation.thermostat_mut();
        bath.coupled = self.reservoir();
        bath.friction = RESERVOIR_FRICTION;
        simulation.reset_ledger();

        let pace = speed * METRE_PER_SECOND;
        let path = self.path(way, pace);
        let steps_per_frame = (FRAME_TRAVEL / pace / TIME_STEP).round() as usize;
        let interval = steps_per_frame as f64 * TIME_STEP;
        let frames = (path.duration() / interval).ceil() as usize;
        simulation.follow(path.clone());

        let mut trajectory = Trajectory::new(&self.structure, interval as f32);
        let reference = simulation.potential_energy().total();
        for frame in 0..=frames {
            if frame > 0 {
                simulation.step(steps_per_frame);
            }
            let observables = Observables {
                potential_energy: (simulation.potential_energy().total() - reference) as f32,
                temperature: simulation.temperature() as f32,
                handle_work: simulation.ledger().handle_work as f32,
                tool_height: self.gap(simulation.positions()) as f32,
            };
            trajectory.push(simulation.positions(), observables);
        }
        let travel: Vec<f64> = (0..=frames).map(|f| self.travel(&path, f as f64 * interval)).collect();
        let work: Vec<f64> = trajectory.observables.iter().map(|o| o.handle_work.into()).collect();

        let elements = self.structure.elements();
        let intact = bonds(&elements, simulation.positions()) == bonds(&elements, &self.structure.positions());
        let positions = |frame: usize| trajectory.structure(frame).positions();
        let closed = self.edge_gap(&positions(0));
        let apart = first_lasting(frames + 1, |f| self.clear(&positions(f)));
        PeelRun {
            seed,
            way,
            speed,
            resistance: Resistance::new(&travel, &work, SMOOTHING),
            opens: first_lasting(frames + 1, |f| self.edge_gap(&positions(f)) > closed + OPEN),
            apart,
            failure: match (intact, apart) {
                (false, _) => Some("covalent bonds changed".into()),
                (true, None) => Some("the blocks still touch".into()),
                (true, Some(_)) => None,
            },
            trajectory,
        }
    }

    /// Distance covered along `path` after `t` fs, measured at the lifting edge while it turns, Å.
    fn travel(&self, path: &Path, t: f64) -> f64 {
        let turned = path.turn(0.0, t).map_or(0.0, |(_, angle)| angle);
        turned * self.width + path.displacement(t).z
    }

    /// The same course without heat and without haste: the grip moves in steps of `step` Å and
    /// everything else relaxes after each.
    pub fn quasi_static(&self, way: Way, step: f64) -> Resistance {
        let mut potential = potential_for(&self.structure, CUTOFF);
        let mut structure = self.structure.clone();
        let start = settle(&mut structure, &mut potential);
        let steps = |length: f64| (length / step).round() as usize;
        let turning = match way {
            Way::Straight => 0,
            Way::FromEdge => steps(OPENING * self.width),
        };
        let turn = DQuat::from_axis_angle(self.hinge.axis, step / self.width);
        let (mut travel, mut energies) = (vec![0.0], vec![0.0]);
        for k in 1..=turning + steps(LIFT) {
            for atom in &mut structure.atoms[self.per_block..] {
                if k <= turning {
                    atom.position = self.hinge.point + turn * (atom.position - self.hinge.point);
                } else {
                    atom.position.z += step;
                }
            }
            travel.push(k as f64 * step);
            energies.push(settle(&mut structure, &mut potential) - start);
        }
        Resistance::new(&travel, &energies, 1)
    }

    /// Energy of the relaxed, separated blocks minus that of the relaxed contact, eV.
    pub fn separation_energy(&self) -> f64 {
        let (mut joined, mut apart) = (self.structure.clone(), self.structure.clone());
        for atom in &mut apart.atoms[self.per_block..] {
            atom.position.z += FAR_APART;
        }
        let mut potential = potential_for(&joined, STATIC_CUTOFF);
        settle(&mut apart, &mut potential) - settle(&mut joined, &mut potential)
    }
}

impl Resistance {
    /// From the work done, eV, up to each point of the travel, Å. The pull is averaged over
    /// stretches of `window` points.
    fn new(travel: &[f64], work: &[f64], window: usize) -> Self {
        let ends = travel.iter().zip(work);
        let curve = ends
            .clone()
            .zip(ends.skip(window))
            .filter(|((from, _), (to, _))| to > from)
            .map(|((s0, w0), (s1, w1))| (0.5 * (s0 + s1), (w1 - w0) / (s1 - s0) * NANONEWTON))
            .collect();
        Self { curve, work: work[work.len() - 1] - work[0] }
    }

    /// Mean of several runs over the same course.
    pub fn mean(runs: &[&Self]) -> Self {
        let mut curve = runs[0].curve.clone();
        for (k, (_, pull)) in curve.iter_mut().enumerate() {
            *pull = mean(runs.iter().map(|run| run.curve[k].1));
        }
        Self { curve, work: mean(runs.iter().map(|run| run.work)) }
    }

    /// The travel, Å, at which the pull is greatest, and this pull, nN.
    pub fn peak(&self) -> (f64, f64) {
        self.curve.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)).expect("the grip moved")
    }
}
