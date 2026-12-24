//! Time integration with energy bookkeeping.

use std::f64::consts::PI;
use std::ops::Range;

use glam::{DMat3, DQuat, DVec3};

use crate::covalent::SurrogateBond;
use crate::neighbor::Boundary;
use crate::path::{Hinge, Path};
use crate::potential::{Energy, Model, Potential};
use crate::rng::Rng;
use crate::structure::{Motion, Structure};
use crate::thermostat::{Thermostat, kinetic_energy, thermal_speed};
use crate::traj::Trajectory;
use crate::units::{ACCEL, BOLTZMANN};

/// Parameters of a [`Simulation`].
#[derive(Clone, Debug)]
pub struct Config {
    /// Time step, fs. The fastest vibration (C–H stretch) has a period of about 11 fs.
    pub time_step: f64,
    /// Bath temperature and temperature of the initial velocities, K.
    pub temperature: f64,
    /// Langevin friction, fs⁻¹. Zero gives constant-energy velocity Verlet.
    pub friction: f64,
    /// Range of the non-bonded interactions, Å.
    pub cutoff: f64,
    /// Seed of the initial velocities and the bath.
    pub seed: u64,
    /// Surrogate bonds; empty for a purely physical C/H system.
    pub surrogate_bonds: Vec<SurrogateBond>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            time_step: 0.25,
            temperature: 300.0,
            friction: 0.001,
            cutoff: 8.5,
            seed: 1,
            surrogate_bonds: Vec::new(),
        }
    }
}

/// How the driven atoms move.
#[derive(Clone, Debug, PartialEq)]
pub enum HandleMotion {
    /// Constant velocity, Å/fs. Zero holds the handle still.
    Velocity(DVec3),
    /// A prescribed path that started at the given simulation time, fs.
    Path {
        /// The path.
        path: Path,
        /// Its starting time, fs.
        start: f64,
    },
}

/// A round container, centred on the origin, whose wall pushes back like a spring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Container {
    /// Distance from the origin at which the wall begins to push, Å.
    pub radius: f64,
    /// Rise of the force per ångström beyond that, eV/Å².
    pub stiffness: f64,
}

impl Container {
    /// Force on an atom at `x`, eV/Å.
    fn force(&self, x: DVec3) -> DVec3 {
        let distance = x.length();
        x * (-self.stiffness * (distance - self.radius).max(0.0) / distance.max(f64::MIN_POSITIVE))
    }

    /// Energy of an atom at `x`, eV.
    fn energy(&self, x: DVec3) -> f64 {
        0.5 * self.stiffness * (x.length() - self.radius).max(0.0).powi(2)
    }
}

/// Where the energy has gone since the simulation was created, eV.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ledger {
    /// Work done on the system by the driven handle.
    pub handle_work: f64,
    /// Heat delivered to the thermostat.
    pub heat_out: f64,
}

/// A running molecular dynamics simulation.
///
/// Free atoms follow the BAOAB splitting of Langevin dynamics (Leimkuhler & Matthews 2013),
/// which is velocity Verlet when the friction is zero.
pub struct Simulation {
    potential: Potential,
    thermostat: Thermostat,
    handle: HandleMotion,
    container: Option<Container>,
    rng: Rng,
    time_step: f64,
    time: f64,
    motion: Vec<Motion>,
    masses: Vec<f64>,
    positions: Vec<DVec3>,
    velocities: Vec<DVec3>,
    energy: Energy,
    ledger: Ledger,
}

impl Simulation {
    /// Starts from the positions and velocities of `structure`, in vacuum.
    pub fn new(structure: &Structure, config: Config) -> Self {
        Self::within(structure, Boundary::Open, config)
    }

    /// The same with the given boundary.
    pub fn within(structure: &Structure, boundary: Boundary, config: Config) -> Self {
        let atoms = &structure.atoms;
        let mut potential = Potential::new(structure.elements(), boundary, Model::full(config.cutoff));
        potential.set_rigid_groups(atoms.iter().map(|a| a.motion as u8).collect());
        potential.set_surrogates(config.surrogate_bonds);
        let positions = structure.positions();
        let energy = potential.eval(&positions);
        Self {
            potential,
            thermostat: Thermostat {
                temperature: config.temperature,
                friction: config.friction,
                coupled: structure.movable(),
            },
            handle: HandleMotion::Velocity(DVec3::ZERO),
            container: None,
            rng: Rng::new(config.seed),
            time_step: config.time_step,
            time: 0.0,
            motion: atoms.iter().map(|a| a.motion).collect(),
            masses: atoms.iter().map(|a| a.element.mass()).collect(),
            velocities: atoms.iter().map(|a| a.velocity).collect(),
            positions,
            energy,
            ledger: Ledger::default(),
        }
    }

    /// Continues from one frame of a recorded trajectory. Trajectories hold no velocities, so
    /// they are drawn afresh at the configured temperature.
    pub fn from_trajectory_frame(trajectory: &Trajectory, frame: usize, config: Config) -> Self {
        let mut simulation = Self::new(&trajectory.structure(frame), config);
        simulation.randomize_velocities();
        simulation
    }

    /// Draws Maxwell–Boltzmann velocities for the free atoms at the bath temperature. If nothing
    /// holds the system in place its net translation and rotation are removed.
    pub fn randomize_velocities(&mut self) {
        let temperature = self.thermostat.temperature;
        for ((v, &mass), &motion) in self.velocities.iter_mut().zip(&self.masses).zip(&self.motion) {
            *v = match motion {
                Motion::Free => self.rng.normal3() * thermal_speed(temperature, mass),
                Motion::Fixed | Motion::Driven => DVec3::ZERO,
            };
        }
        if self.motion.iter().all(|&m| m == Motion::Free) {
            self.remove_rigid_motion(0..self.motion.len());
        }
    }

    /// Removes the net translation and rotation of a group of atoms.
    pub fn remove_rigid_motion(&mut self, group: Range<usize>) {
        let atoms = || group.clone().map(|i| (self.masses[i], self.positions[i], self.velocities[i]));
        let mass: f64 = atoms().map(|(m, ..)| m).sum();
        let centre = atoms().map(|(m, x, _)| m * x).sum::<DVec3>() / mass;
        let drift = atoms().map(|(m, _, v)| m * v).sum::<DVec3>() / mass;
        let spin: DVec3 = atoms().map(|(m, x, v)| m * (x - centre).cross(v)).sum();
        let mut inertia = DMat3::ZERO;
        for (m, x, _) in atoms() {
            let r = x - centre;
            let outer = DMat3::from_cols(r * r.x, r * r.y, r * r.z);
            inertia += m * (DMat3::from_diagonal(DVec3::splat(r.length_squared())) - outer);
        }
        let rate = inertia.inverse() * spin;
        for i in group {
            self.velocities[i] -= drift + rate.cross(self.positions[i] - centre);
        }
    }

    /// Advances by `steps` time steps.
    pub fn step(&mut self, steps: usize) {
        for _ in 0..steps {
            self.step_once();
        }
    }

    fn step_once(&mut self) {
        let dt = self.time_step;
        self.kick(0.5 * dt);
        self.drift(0.5 * dt);
        self.ledger.heat_out += self.thermostat.apply(dt, &self.masses, &mut self.velocities, &mut self.rng);
        self.drift(0.5 * dt);
        let turn = self.turn_handle(dt);
        let moved = self.move_handle(dt);
        self.time += dt;

        let resisting_before = self.handle_force();
        let twisting_before = turn.map(|(hinge, _)| self.handle_torque(hinge));
        self.energy = self.potential.eval(&self.positions);
        let resisting = 0.5 * (resisting_before + self.handle_force());
        self.ledger.handle_work -= resisting.dot(moved);
        if let Some(((hinge, angle), before)) = turn.zip(twisting_before) {
            self.ledger.handle_work -= 0.5 * (before + self.handle_torque(hinge)) * angle;
        }
        self.kick(0.5 * dt);
    }

    fn kick(&mut self, dt: f64) {
        let forces = self.potential.forces();
        for (i, v) in self.velocities.iter_mut().enumerate() {
            if self.motion[i] == Motion::Free {
                *v += forces[i] * (dt * ACCEL / self.masses[i]);
            }
        }
        if let Some(container) = self.container {
            for (i, v) in self.velocities.iter_mut().enumerate() {
                if self.motion[i] == Motion::Free {
                    *v += container.force(self.positions[i]) * (dt * ACCEL / self.masses[i]);
                }
            }
        }
    }

    fn drift(&mut self, dt: f64) {
        for (i, x) in self.positions.iter_mut().enumerate() {
            if self.motion[i] == Motion::Free {
                *x += self.velocities[i] * dt;
            }
        }
    }

    /// Moves the driven atoms and returns their common displacement.
    fn move_handle(&mut self, dt: f64) -> DVec3 {
        let by = match &self.handle {
            HandleMotion::Velocity(v) => *v * dt,
            HandleMotion::Path { path, start } => {
                let t = self.time - start;
                path.displacement(t + dt) - path.displacement(t)
            }
        };
        if by != DVec3::ZERO {
            for (x, motion) in self.positions.iter_mut().zip(&self.motion) {
                if *motion == Motion::Driven {
                    *x += by;
                }
            }
        }
        by
    }

    /// Turns the driven atoms if the path says so, and returns about which hinge and how far.
    fn turn_handle(&mut self, dt: f64) -> Option<(Hinge, f64)> {
        let HandleMotion::Path { path, start } = &self.handle else {
            return None;
        };
        let t = self.time - start;
        let (hinge, angle) = path.turn(t, t + dt)?;
        let rotation = DQuat::from_axis_angle(hinge.axis, angle);
        for (x, motion) in self.positions.iter_mut().zip(&self.motion) {
            if *motion == Motion::Driven {
                *x = hinge.point + rotation * (*x - hinge.point);
            }
        }
        Some((hinge, angle))
    }

    /// Total force the rest of the system exerts on the driven atoms, eV/Å.
    pub fn handle_force(&self) -> DVec3 {
        self.potential
            .forces()
            .iter()
            .zip(&self.motion)
            .filter(|(_, m)| **m == Motion::Driven)
            .map(|(f, _)| *f)
            .sum()
    }

    /// Torque of the rest of the system on the driven atoms, along the axis of `hinge`, eV.
    pub fn handle_torque(&self, hinge: Hinge) -> f64 {
        let torque: DVec3 = self
            .potential
            .forces()
            .iter()
            .zip(&self.positions)
            .zip(&self.motion)
            .filter(|(_, m)| **m == Motion::Driven)
            .map(|((f, x), _)| (*x - hinge.point).cross(*f))
            .sum();
        torque.dot(hinge.axis)
    }

    /// Changes how the driven atoms move from now on.
    pub fn drive(&mut self, motion: HandleMotion) {
        self.handle = motion;
    }

    /// Starts moving the driven atoms along `path`.
    pub fn follow(&mut self, path: Path) {
        self.drive(HandleMotion::Path { path, start: self.time });
    }

    /// Puts a container around the free atoms, or replaces the one there is.
    pub fn enclose(&mut self, container: Container) {
        self.container = Some(container);
    }

    /// Pressure of the free atoms on the wall of the container at this moment, eV/Å³.
    pub fn wall_pressure(&self) -> f64 {
        self.container.map_or(0.0, |container| {
            let force: f64 = self.contained().map(|x| container.force(x).length()).sum();
            force / (4.0 * PI * container.radius * container.radius)
        })
    }

    /// Energy stored in the wall of the container, eV.
    fn wall_energy(&self) -> f64 {
        self.container.map_or(0.0, |container| self.contained().map(|x| container.energy(x)).sum())
    }

    /// Positions of the atoms that feel the container.
    fn contained(&self) -> impl Iterator<Item = DVec3> {
        self.positions.iter().zip(&self.motion).filter(|(_, m)| **m == Motion::Free).map(|(x, _)| *x)
    }

    /// Sets the bath temperature, K.
    pub fn set_temperature(&mut self, kelvin: f64) {
        self.thermostat.temperature = kelvin;
    }

    /// Access to the heat bath: friction and the set of coupled atoms.
    pub fn thermostat_mut(&mut self) -> &mut Thermostat {
        &mut self.thermostat
    }

    /// Resets the energy ledger.
    pub fn reset_ledger(&mut self) {
        self.ledger = Ledger::default();
    }

    /// Current positions, Å.
    pub fn positions(&self) -> &[DVec3] {
        &self.positions
    }

    /// Writes the current positions in the form [`Trajectory::sample`] uses.
    pub fn positions_f32(&self, out: &mut Vec<[f32; 3]>) {
        out.clear();
        out.extend(self.positions.iter().map(|x| x.as_vec3().to_array()));
    }

    /// Pairs of atoms bonded at the current positions, see
    /// [`BondTable::formed`](crate::bond_table::BondTable::formed).
    pub fn bonds(&self) -> Vec<(u32, u32)> {
        self.potential.bonds().formed()
    }

    /// Current velocities, Å/fs.
    pub fn velocities(&self) -> &[DVec3] {
        &self.velocities
    }

    /// Current potential energy, eV.
    pub fn potential_energy(&self) -> Energy {
        self.energy
    }

    /// Kinetic energy of the free atoms, eV.
    pub fn kinetic_energy(&self) -> f64 {
        self.masses.iter().zip(&self.velocities).map(|(&m, &v)| kinetic_energy(m, v)).sum()
    }

    /// Kinetic temperature of the free atoms, K.
    pub fn temperature(&self) -> f64 {
        let free = self.motion.iter().filter(|m| **m == Motion::Free).count();
        2.0 * self.kinetic_energy() / (3.0 * free.max(1) as f64 * BOLTZMANN)
    }

    /// Work and heat exchanged so far.
    pub fn ledger(&self) -> Ledger {
        self.ledger
    }

    /// Quantity that exact dynamics would conserve: internal energy, minus the work put in, plus
    /// the heat taken out, eV.
    pub fn conserved_energy(&self) -> f64 {
        self.energy.total() + self.wall_energy() + self.kinetic_energy() - self.ledger.handle_work
            + self.ledger.heat_out
    }

    /// Elapsed time, fs.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// The potential, as last evaluated at the current positions.
    pub fn potential(&self) -> &Potential {
        &self.potential
    }
}
