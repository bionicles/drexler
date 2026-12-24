//! How firmly a tool holds its tip.
//!
//! Heat moves the outermost atom of a tool about the place where the handle would have it. From
//! the mean square of that motion, equipartition gives the stiffness, `k = k_B T / ⟨x²⟩`, just as
//! the tip feels it: chain, cone and handle in series.

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::minimize::relax;
use crate::potential::Potential;
use crate::structure::{Motion, Structure};
use crate::traj::Trajectory;
use crate::units::{BOLTZMANN, NANONEWTON};

/// Newtons per metre in one eV/Å².
const NEWTON_PER_METRE: f64 = 10.0 * NANONEWTON;

/// A measured number and its standard error.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Measured {
    /// Best estimate.
    pub value: f64,
    /// Standard error.
    pub error: f64,
}

/// Stiffness of a tool at its tip, N/m.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stiffness {
    /// Against a sideways push.
    pub sideways: Measured,
    /// Against a push along the tool's axis.
    pub vertical: Measured,
}

/// Place of atom `tip` relative to the handle in each of the first `frames` frames, Å.
fn places(run: &Trajectory, tip: usize, frames: usize) -> Vec<DVec3> {
    let handle: Vec<usize> = (0..run.atom_count()).filter(|&i| run.motions[i] == Motion::Driven).collect();
    let at = |frame: &[[f32; 3]], i: usize| glam::Vec3::from_array(frame[i]).as_dvec3();
    let place = |frame: &[[f32; 3]]| {
        let centre = handle.iter().map(|&i| at(frame, i)).sum::<DVec3>() / handle.len() as f64;
        at(frame, tip) - centre
    };
    (0..frames).map(|f| place(run.frame(f))).collect()
}

/// Mean square displacement of the places from `rest`, per axis: sideways and vertical, Å².
fn mean_squares(places: &[DVec3], rest: DVec3) -> [f64; 2] {
    let sum: DVec3 = places.iter().map(|&x| (x - rest) * (x - rest)).sum();
    [0.5 * (sum.x + sum.y), sum.z].map(|total| total / places.len() as f64)
}

fn mean_place(places: &[DVec3]) -> DVec3 {
    places.iter().sum::<DVec3>() / places.len() as f64
}

fn from_mean_square(square: f64, temperature: f64) -> f64 {
    BOLTZMANN * temperature / square * NEWTON_PER_METRE
}

/// Stiffness from the thermal motion of atom `tip` in the first `frames` frames of several
/// repetitions of one experiment. The error is from the scatter between the runs.
pub fn thermal(runs: &[&Trajectory], tip: usize, frames: usize, temperature: f64) -> Stiffness {
    let parts: Vec<Vec<DVec3>> = runs.iter().map(|run| places(run, tip, frames)).collect();
    let rest = mean_place(&parts.concat());
    let squares: Vec<[f64; 2]> = parts.iter().map(|part| mean_squares(part, rest)).collect();
    let count = squares.len() as f64;
    let [sideways, vertical] = [0, 1].map(|direction| {
        let mean = squares.iter().map(|s| s[direction]).sum::<f64>() / count;
        let variance = squares.iter().map(|s| (s[direction] - mean).powi(2)).sum::<f64>() / (count - 1.0);
        let value = from_mean_square(mean, temperature);
        Measured { value, error: value * (variance / count).sqrt() / mean }
    });
    Stiffness { sideways, vertical }
}

/// The same from a single run, sideways and vertical, N/m. Such a value is rough: the few
/// vibrations that move the tip keep most of the energy they happened to start with, so it may
/// easily be off by a factor of two. The scatter within the run does not show this.
pub fn thermal_once(run: &Trajectory, tip: usize, frames: usize, temperature: f64) -> [f64; 2] {
    let places = places(run, tip, frames);
    mean_squares(&places, mean_place(&places)).map(|square| from_mean_square(square, temperature))
}

/// Sideways and vertical stiffness without heat, N/m: atom `tip` is moved a little, the other
/// free atoms relax, and the force on it is read off.
pub fn at_rest(structure: &Structure, potential: &mut Potential, tip: usize) -> [f64; 2] {
    const STEP: f64 = 0.03;
    const TOLERANCE: f64 = 1e-5;
    let mut movable = structure.movable();
    let mut rest = structure.positions();
    relax(potential, &mut rest, &movable, TOLERANCE, 40_000);
    movable[tip] = false;
    let mut resistance = |along: DVec3| {
        let mut force = |step: f64| {
            let mut positions = rest.clone();
            positions[tip] += along * step;
            relax(potential, &mut positions, &movable, TOLERANCE, 40_000);
            potential.forces()[tip].dot(along)
        };
        (force(-STEP) - force(STEP)) / (2.0 * STEP) * NEWTON_PER_METRE
    };
    [0.5 * (resistance(DVec3::X) + resistance(DVec3::Y)), resistance(DVec3::Z)]
}
