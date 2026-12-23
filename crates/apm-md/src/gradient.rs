//! Reverse-mode accumulation of energy derivatives.
//!
//! REBO energies depend on coordination numbers of neighbours of neighbours. Rather than
//! scattering chain-rule forces along every such path, each energy term adds its partial
//! derivatives with respect to bond lengths, bond weights and coordination numbers to a
//! [`Gradient`]; one sweep over the bonds then turns them into forces.

use glam::DVec3;

use crate::bond_table::{Bond, BondTable};

/// Accumulated partial derivatives of the energy.
#[derive(Clone, Debug, Default)]
pub struct Gradient {
    /// Force on each atom, eV/Å: complete only after [`Gradient::finish`].
    pub forces: Vec<DVec3>,
    /// `∂E/∂r` of each directed bond, excluding what flows through its weight.
    pub length: Vec<f64>,
    /// `∂E/∂w` of each directed bond, excluding what flows through coordination numbers.
    pub weight: Vec<f64>,
    /// `[∂E/∂N_C, ∂E/∂N_H]` of each atom.
    pub coordination: Vec<[f64; 2]>,
}

impl Gradient {
    /// Zeroes and resizes the accumulators to fit `table`.
    pub fn reset(&mut self, table: &BondTable) {
        let atoms = table.elements().len();
        self.forces.clear();
        self.forces.resize(atoms, DVec3::ZERO);
        self.length.clear();
        self.length.resize(table.len(), 0.0);
        self.weight.clear();
        self.weight.resize(table.len(), 0.0);
        self.coordination.clear();
        self.coordination.resize(atoms, [0.0; 2]);
    }

    /// Adds `∂E/∂N = slope` for the coordination of `atom` counted *without* bond `excluded`,
    /// where `N = [N_C, N_H]`.
    pub fn add_coordination(&mut self, table: &BondTable, atom: usize, excluded: usize, slope: [f64; 2]) {
        self.coordination[atom][0] += slope[0];
        self.coordination[atom][1] += slope[1];
        self.weight[excluded] -= slope[table.bond(excluded).element.index()];
    }

    /// Adds the force pair for `dE/dcos θ = slope`, where θ is the angle at `apex` between the
    /// directed bonds `a` and `b` and `cos` is its cosine.
    pub fn add_bend(&mut self, apex: usize, a: &Bond, b: &Bond, cos: f64, slope: f64) {
        let on_a = (b.dir - cos * a.dir) * (-slope / a.r);
        let on_b = (a.dir - cos * b.dir) * (-slope / b.r);
        self.forces[a.to] += on_a;
        self.forces[b.to] += on_b;
        self.forces[apex] -= on_a + on_b;
    }

    /// Folds every bond and coordination derivative into the forces.
    pub fn finish(&mut self, table: &BondTable) {
        for i in 0..self.coordination.len() {
            for index in table.range(i) {
                let bond = table.bond(index);
                self.weight[index] += self.coordination[i][bond.element.index()];
                let pull = bond.dir * (self.length[index] + self.weight[index] * bond.dw);
                self.forces[i] += pull;
                self.forces[bond.to] -= pull;
            }
        }
        for screen in table.screens() {
            let bond = table.bond(screen.bond);
            let (owner, far_end) = (table.bond(bond.reverse).to, bond.to);
            let d_weight = self.weight[screen.bond] + self.weight[bond.reverse];
            let [from_owner, from_far_end] = screen.gradients.map(|g| g * d_weight);
            self.forces[owner] += from_owner;
            self.forces[far_end] += from_far_end;
            self.forces[screen.atom] -= from_owner + from_far_end;
        }
    }
}
