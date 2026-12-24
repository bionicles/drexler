//! Etching: a damaged diamond nanoblock in hot hydrogen comes apart into small molecules.
//!
//! The model is coal or carbon dust in a hydrogen arc, which turns mostly into ethyne
//! (acetylene). The block is damaged first by a thermal spike, a burst of heat at one corner such
//! as a fast ion leaves where it stops. Then it is shut into a round container of hot hydrogen.
//! The heat bath acts on the hydrogen alone, which passes the heat on to the block. No reaction
//! is prescribed.
//!
//! Hot atoms cross the container within a few hundred femtoseconds, but the block takes hundreds
//! of picoseconds to go. A recording fine enough to follow the atoms and long enough to
//! show the whole course would be far too large, so [`EtchRun::trajectory`] is made of stretches
//! with cuts between them, while the census of molecules covers the whole time.

use std::ops::Range;

use glam::DVec3;

use super::{TEMPERATURE as ROOM_TEMPERATURE, first_lasting, mean, potential_for, relax_structure};
use crate::build::block;
use crate::element::Element;
use crate::minimize::relax;
use crate::molecules::{Formula, Molecule, molecules, molecules_at};
use crate::neighbor::Boundary;
use crate::potential::{Model, Potential};
use crate::rng::Rng;
use crate::simulation::{Config, Container, Simulation};
use crate::structure::{Atom, Role, Structure};
use crate::thermostat::thermal_speed;
use crate::traj::{Observables, Trajectory, bonds};

/// Range of the non-bonded interactions, Å. Short, because dispersion hardly matters here.
pub const CUTOFF: f64 = 6.0;

/// Integration time step while etching, fs. The energy error does not get smaller below this.
pub const TIME_STEP: f64 = 0.2;

/// Time between frames, fs. The fastest hydrogens cover about 3 Å in it.
pub const FRAME_INTERVAL: f64 = 12.0;

/// Time between entries of the census, fs.
const CENSUS_INTERVAL: f64 = 2400.0;

/// Friction on the hydrogen that was let in as gas, fs⁻¹.
const FRICTION: f64 = 0.01;

/// Stiffness of the container's wall, eV/Å².
const WALL_STIFFNESS: f64 = 5.0;

/// Most carbon atoms a molecule may have to count as gas. Hydrocarbons up to butane are gases at
/// room temperature, too.
pub const GAS_CARBONS: usize = 4;

/// Frames in each recorded stretch.
const STRETCH: usize = 100;

/// Text for the metadata.
pub const THERMOSTAT: &str = "Langevin (BAOAB) on the hydrogen atoms that were let in as gas. \
    The atoms of the block are not coupled to the bath and get their heat from collisions.";

/// The thermal spike that damages the block.
mod spike {
    /// Atoms within this distance of one corner are heated, Å.
    pub const RADIUS: f64 = 6.0;
    /// Temperature of their first velocities, K. Half of it goes into stretching bonds at once.
    pub const TEMPERATURE: f64 = 80_000.0;
    /// Time step, fs.
    pub const TIME_STEP: f64 = 0.1;
    /// Time the heat has to do its work before the block is cooled, fs.
    pub const DURATION: f64 = 300.0;
    /// Friction while the block cools, fs⁻¹.
    pub const FRICTION: f64 = 0.02;
    /// Time for cooling, fs.
    pub const COOLING: f64 = 2000.0;
}

/// A damaged block and what is done to it.
#[derive(Clone, Debug)]
pub struct EtchExperiment {
    /// The block at room temperature after the spike, without the pieces that flew off.
    pub block: Structure,
    /// Carbon atoms that the spike knocked out of the block.
    pub knocked_out: usize,
    /// Temperature of the hydrogen, K.
    pub temperature: f64,
    /// Hydrogen atoms let in.
    pub hydrogens: usize,
    /// Radius of the container, Å.
    pub radius: f64,
    /// Time in the hot gas, fs.
    pub duration: f64,
}

/// What there is at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Tally {
    /// Frame of the whole simulation.
    pub frame: usize,
    /// All molecules, by formula.
    pub formulas: Vec<Formula>,
}

/// Result of one etching.
#[derive(Clone, Debug)]
pub struct EtchRun {
    /// Seed it was run with.
    pub seed: u64,
    /// The recorded stretches, one after the other.
    pub trajectory: Trajectory,
    /// Which frames of the whole simulation the stretches are.
    pub stretches: Vec<Range<usize>>,
    /// The molecules at regular intervals of the whole simulation, and at its end.
    pub census: Vec<Tally>,
    /// Frame of the whole simulation in which the first molecule has left the block.
    pub first_molecule: Option<usize>,
    /// Frame of the whole simulation from which at least a quarter of the carbon is gas.
    pub quarter_gone: Option<usize>,
    /// Frame of the whole simulation from which at least half of the carbon is gas.
    pub half_gone: Option<usize>,
    /// Mean temperature of all atoms over the second half of the simulation, K.
    pub temperature: f64,
    /// Mean pressure on the wall over the same time, eV/Å³.
    pub pressure: f64,
    /// Change of the covalent energy between the relaxed first and last frames, eV.
    pub energy: f64,
    /// What went wrong, if anything.
    pub failure: Option<String>,
}

impl Tally {
    /// Carbon atoms in all molecules for which `include` holds.
    pub fn carbon(&self, include: impl Fn(&Formula) -> bool) -> usize {
        self.formulas.iter().filter(|f| include(f)).map(|f| f.carbons).sum()
    }

    /// Share of all carbon atoms that are in molecules for which `include` holds.
    pub fn carbon_share(&self, include: impl Fn(&Formula) -> bool) -> f64 {
        self.carbon(include) as f64 / self.carbon(|_| true) as f64
    }

    /// Share of the carbon that has turned into gas.
    pub fn carbon_in_gas(&self) -> f64 {
        self.carbon_share(|f| f.carbons <= GAS_CARBONS)
    }
}

impl Default for EtchExperiment {
    fn default() -> Self {
        Self::new()
    }
}

impl EtchExperiment {
    /// The recorded experiment.
    pub fn new() -> Self {
        Self::with_block(5.6, 5)
    }

    /// Damages a block of the given size, see [`block`], and puts it under the conditions of the
    /// recorded experiment.
    pub fn with_block(apothem: f64, bilayers: usize) -> Self {
        let (block, knocked_out) = damaged(apothem, bilayers);
        Self { block, knocked_out, temperature: 4000.0, hydrogens: 600, radius: 22.0, duration: 240_000.0 }
    }

    /// Carbon atoms of the block that do not have four neighbours.
    pub fn misfits(&self) -> usize {
        let elements = self.block.elements();
        let mut neighbours = vec![0; elements.len()];
        for (i, j) in bonds(&elements, &self.block.positions()) {
            neighbours[i as usize] += 1;
            neighbours[j as usize] += 1;
        }
        elements.iter().zip(neighbours).filter(|&(&e, n)| e == Element::C && n != 4).count()
    }

    /// The block in the middle of the container, with hydrogen molecules scattered around it.
    pub fn filled(&self, rng: &mut Rng) -> Structure {
        const HALF_BOND: f64 = 0.375;
        const ROOM: f64 = 2.2;
        let mut structure = self.block.clone();
        let speed = thermal_speed(self.temperature, Element::H.mass());
        while structure.atoms.len() < self.block.atoms.len() + self.hydrogens {
            let centre = (DVec3::new(rng.uniform(), rng.uniform(), rng.uniform()) * 2.0 - 1.0) * self.radius;
            let half = rng.normal3().normalize() * HALF_BOND;
            let ends = [centre + half, centre - half];
            let fits = |x: DVec3| {
                x.length() < self.radius && structure.atoms.iter().all(|a| a.position.distance(x) > ROOM)
            };
            if ends.into_iter().all(fits) {
                structure.atoms.extend(ends.map(|x| Atom {
                    velocity: rng.normal3() * speed,
                    ..Atom::at_rest(Element::H, Role::Payload, x)
                }));
            }
        }
        structure
    }

    /// Lets the block sit in the hot gas.
    pub fn run(&self, seed: u64) -> EtchRun {
        let start = self.filled(&mut Rng::new(seed));
        let config = Config {
            time_step: TIME_STEP,
            temperature: self.temperature,
            friction: FRICTION,
            model: Model::full(CUTOFF),
            seed,
            surrogate_bonds: Vec::new(),
        };
        let mut simulation = Simulation::new(&start, config);
        simulation.thermostat_mut().coupled = start.atoms.iter().map(|a| a.role == Role::Payload).collect();
        simulation.enclose(Container { radius: self.radius, stiffness: WALL_STIFFNESS });
        let reference = simulation.potential_energy().total();
        let mut whole = Trajectory::new(&start, FRAME_INTERVAL as f32);
        let frames = (self.duration / FRAME_INTERVAL).round() as usize;
        let mut pressures = Vec::with_capacity(frames + 1);
        for frame in 0..=frames {
            if frame > 0 {
                simulation.step((FRAME_INTERVAL / TIME_STEP).round() as usize);
            }
            let observables = Observables {
                potential_energy: (simulation.potential_energy().total() - reference) as f32,
                temperature: simulation.temperature() as f32,
                ..Observables::default()
            };
            whole.push(simulation.positions(), observables);
            pressures.push(simulation.wall_pressure());
        }
        judge(seed, &whole, &pressures)
    }
}

/// A block of the given size, see [`block`], with a corner damaged by a thermal spike, and the
/// number of carbon atoms knocked out of it.
fn damaged(apothem: f64, bilayers: usize) -> (Structure, usize) {
    let mut block = block(apothem, bilayers);
    let mut potential = potential_for(&block, CUTOFF);
    relax_structure(&mut block, &mut potential);
    let towards = DVec3::new(1.0, 0.6, 1.0);
    let corner = block
        .positions()
        .into_iter()
        .max_by(|a, b| a.dot(towards).total_cmp(&b.dot(towards)))
        .expect("the block has atoms");
    let mut rng = Rng::new(1);
    for atom in &mut block.atoms {
        // Half of the heat of the relaxed rest goes into its springs.
        let hot = atom.position.distance(corner) < spike::RADIUS;
        let temperature = if hot { spike::TEMPERATURE } else { 2.0 * ROOM_TEMPERATURE };
        atom.velocity = rng.normal3() * thermal_speed(temperature, atom.element.mass());
    }
    let config = Config {
        time_step: spike::TIME_STEP,
        temperature: ROOM_TEMPERATURE,
        friction: 0.0,
        model: Model::full(CUTOFF),
        seed: 1,
        surrogate_bonds: Vec::new(),
    };
    let mut simulation = Simulation::new(&block, config);
    simulation.step((spike::DURATION / spike::TIME_STEP).round() as usize);
    simulation.thermostat_mut().friction = spike::FRICTION;
    simulation.step((spike::COOLING / spike::TIME_STEP).round() as usize);

    let elements = block.elements();
    let carbons = |elements: &[Element]| elements.iter().filter(|&&e| e == Element::C).count();
    let rest = molecules(&elements, &simulation.bonds()).swap_remove(0);
    let atoms = rest.atoms.iter().map(|&i| i as usize).map(|i| Atom {
        position: simulation.positions()[i],
        velocity: simulation.velocities()[i],
        ..block.atoms[i]
    });
    let mut rest = Structure { atoms: atoms.collect() };
    let centre = rest.positions().iter().sum::<DVec3>() / rest.atoms.len() as f64;
    rest.translate(-centre);
    let knocked_out = carbons(&elements) - carbons(&rest.elements());
    (rest, knocked_out)
}

/// Takes the census of a whole simulation and cuts the recording out of it.
fn judge(seed: u64, whole: &Trajectory, pressures: &[f64]) -> EtchRun {
    let last = whole.frame_count() - 1;
    let every = (CENSUS_INTERVAL / FRAME_INTERVAL).round() as usize;
    let census: Vec<Tally> = (0..last)
        .step_by(every)
        .chain([last])
        .map(|frame| Tally { frame, formulas: molecules_at(whole, frame).iter().map(|m| m.formula).collect() })
        .collect();
    let lasting = |holds: &dyn Fn(&Tally) -> bool| first_lasting(census.len(), |k| holds(&census[k]));
    let first_molecule = lasting(&|t| t.carbon_in_gas() > 0.0).map(|k| departure(whole, census[k].frame));
    let gone = |share: f64| lasting(&|t| t.carbon_in_gas() >= share).map(|k| census[k].frame);
    let (quarter_gone, half_gone) = (gone(0.25), gone(0.5));

    let moments = [Some(0), first_molecule, quarter_gone, half_gone, Some(last)];
    let stretches = stretches(last + 1, moments.into_iter().flatten());
    let trajectory = whole.excerpt(&stretches);
    let second_half = last / 2..last + 1;
    let share = census[census.len() - 1].carbon_in_gas();
    EtchRun {
        seed,
        energy: covalent_energy(whole, last) - covalent_energy(whole, 0),
        temperature: mean(whole.observables[second_half.clone()].iter().map(|o| o.temperature.into())),
        pressure: mean(pressures[second_half].iter().copied()),
        failure: (share < 0.5).then(|| format!("only {:.0} % of the carbon became gas", 100.0 * share)),
        trajectory,
        stretches,
        census,
        first_molecule,
        quarter_gone,
        half_gone,
    }
}

/// Goes back from `frame`, in which there is gas with carbon in it, to the frame in which the
/// earliest such molecule parted from all other carbon.
fn departure(whole: &Trajectory, frame: usize) -> usize {
    let carbons = |m: &Molecule| -> Vec<u32> {
        m.atoms.iter().copied().filter(|&i| whole.elements[i as usize] == Element::C).collect()
    };
    let apart = |frame: usize, group: &[u32]| {
        let together = |m: &Molecule| carbons(m).iter().any(|i| group.contains(i));
        let holders: usize =
            molecules_at(whole, frame).iter().filter(|m| together(m)).map(|m| m.formula.carbons).sum();
        holders == group.len()
    };
    molecules_at(whole, frame)
        .iter()
        .filter(|m| (1..=GAS_CARBONS).contains(&m.formula.carbons))
        .map(|m| {
            let group = carbons(m);
            (0..=frame).rev().take_while(|&f| apart(f, &group)).last().unwrap_or(frame)
        })
        .min()
        .unwrap_or(frame)
}

/// Stretches of [`STRETCH`] frames, each with one of `moments` a third of the way into it if
/// there are enough frames on either side. Stretches that meet are joined.
fn stretches(frames: usize, moments: impl Iterator<Item = usize>) -> Vec<Range<usize>> {
    let length = STRETCH.min(frames);
    let mut starts: Vec<usize> = moments.map(|m| m.saturating_sub(length / 3).min(frames - length)).collect();
    starts.sort_unstable();
    let mut joined: Vec<Range<usize>> = Vec::new();
    for start in starts {
        match joined.last_mut() {
            Some(previous) if start <= previous.end => previous.end = start + length,
            _ => joined.push(start..start + length),
        }
    }
    joined
}

/// Energy of the bonds of one frame once every molecule has relaxed by itself, eV.
fn covalent_energy(run: &Trajectory, frame: usize) -> f64 {
    let model = Model { dispersion_cutoff: None, ..Model::full(CUTOFF) };
    let mut potential = Potential::new(run.elements.clone(), Boundary::Open, model);
    let mut positions = run.structure(frame).positions();
    let movable = vec![true; positions.len()];
    relax(&mut potential, &mut positions, &movable, 1e-2, 5000).energy.covalent
}

impl EtchRun {
    /// Where a frame of the whole simulation is found in the recording, if it is there.
    pub fn recorded(&self, frame: usize) -> Option<usize> {
        let mut before = 0;
        for stretch in &self.stretches {
            if stretch.contains(&frame) {
                return Some(before + frame - stretch.start);
            }
            before += stretch.len();
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stretches_cover_their_moments_and_join_when_they_meet() {
        let found = stretches(1000, [0, 40, 500, 999].into_iter());
        assert_eq!(found, [0..107, 467..567, 900..1000]);
        let short = stretches(60, [0, 59].into_iter());
        assert_eq!((short.len(), &short[0]), (1, &(0..60)));
    }
}
