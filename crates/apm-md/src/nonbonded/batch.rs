//! Vectorised evaluation of the many distant pairs around one atom.

use glam::DVec3;

use super::pair::PairPotential;

/// Neighbours of one element around one atom, all beyond the potential minimum.
#[derive(Clone, Debug, Default)]
pub struct Batch {
    atoms: Vec<u32>,
    displacements: Vec<DVec3>,
    r2: Vec<f64>,
    slopes: Vec<f64>,
}

impl Batch {
    /// Queues a neighbour at `displacement`, whose square is `r2`.
    #[inline]
    pub fn push(&mut self, atom: u32, displacement: DVec3, r2: f64) {
        self.atoms.push(atom);
        self.displacements.push(displacement);
        self.r2.push(r2);
    }

    /// Evaluates and empties the queue. Adds to the neighbours' forces; returns the energy and
    /// the force on the central atom.
    pub fn flush(&mut self, pair: &PairPotential, forces: &mut [DVec3]) -> (f64, DVec3) {
        self.slopes.resize(self.r2.len(), 0.0);
        // Overwrites r² with the energy, which lets the compiler vectorise the loop.
        for (r2, slope) in self.r2.iter_mut().zip(&mut self.slopes) {
            (*r2, *slope) = pair.attractive(*r2);
        }
        let energy = self.r2.iter().sum();
        let mut on_centre = DVec3::ZERO;
        for ((&j, &d), &slope) in self.atoms.iter().zip(&self.displacements).zip(&self.slopes) {
            let pull = d * slope;
            on_centre += pull;
            forces[j as usize] -= pull;
        }
        self.atoms.clear();
        self.displacements.clear();
        self.r2.clear();
        (energy, on_centre)
    }
}
