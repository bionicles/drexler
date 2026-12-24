//! Assembly of the covalent energy (eqs. 1, 3, 4, 14 and 18).

use super::order::{HalfOrder, add_conjugation, conjugation_sum, coordination_without};
use super::pair::pair_terms;
use super::spline::Tricubic;
use super::{tables, torsion};
use crate::bond_table::BondTable;
use crate::element::pair_index;
use crate::gradient::Gradient;

/// The REBO2 covalent potential.
pub struct Rebo {
    half_order: HalfOrder,
    /// `F` tables indexed by [`pair_index`].
    radical: [Tricubic; 3],
    torsion: Tricubic,
}

impl Rebo {
    /// Builds the potential. For `shared_hydrogen` see [`Model`](crate::potential::Model).
    pub fn new(shared_hydrogen: f64) -> Self {
        Self {
            half_order: HalfOrder::new(shared_hydrogen),
            radical: [tables::f_cc(), tables::f_ch(), tables::f_hh()],
            torsion: tables::t_cc(),
        }
    }

    /// Returns the covalent energy in eV and accumulates its derivatives.
    pub fn eval(&mut self, table: &BondTable, gradient: &mut Gradient) -> f64 {
        let mut energy = 0.0;
        for i in 0..table.elements().len() {
            for ij in table.range(i) {
                let bond = *table.bond(ij);
                let j = bond.to;
                if j < i {
                    continue;
                }
                let ji = bond.reverse;
                let pair = pair_terms(table.element(i), bond.element, bond.span);
                // dE/db̄
                let slope = -bond.strength * bond.w * pair.attraction;
                let mut half = |from, index| self.half_order.eval(table, from, index, 0.5 * slope, gradient);
                let sigma_pi = 0.5 * (half(i, ij) + half(j, ji));
                let ends = [(i, ij), (j, ji)];
                let order = sigma_pi + self.pi_order(table, ends, slope, gradient);

                let bare = pair.repulsion - order * pair.attraction;
                energy += bond.strength * bond.w * bare;
                gradient.weight[ij] += bond.strength * bare;
                let d_bare = (pair.d_repulsion - order * pair.d_attraction) * bond.d_span;
                gradient.length[ij] += bond.strength * bond.w * d_bare;
            }
        }
        energy
    }

    /// `b^π = F + T Σ(1 − cos²ω)` (eq. 4), propagating `dE/db^π = slope`.
    fn pi_order(&self, table: &BondTable, ends: [(usize, usize); 2], slope: f64, gradient: &mut Gradient) -> f64 {
        let [(i, ij), (j, ji)] = ends;
        let pair = pair_index(table.element(i), table.element(j));
        let radical = &self.radical[pair];
        let n = ends.map(|(atom, bond)| coordination_without(table, atom, bond).iter().sum());
        let has_radical = !radical.vanishes_at(n[0], n[1]);
        let has_torsion = pair == 0 && !self.torsion.vanishes_at(n[0], n[1]);
        if !has_radical && !has_torsion {
            return 0.0;
        }

        let sums = ends.map(|(atom, bond)| conjugation_sum(table, atom, bond));
        let conjugation = 1.0 + sums[0] * sums[0] + sums[1] * sums[1];
        let (mut order, mut d_order) = (0.0, [0.0; 3]);
        if has_radical {
            (order, d_order) = radical.eval(n[0], n[1], conjugation);
        }
        if has_torsion {
            let (t, dt) = self.torsion.eval(n[0], n[1], conjugation);
            let sum = torsion::dihedral_sum(table, i, ij, ji, slope * t, gradient);
            order += t * sum;
            for (g, d) in d_order.iter_mut().zip(dt) {
                *g += d * sum;
            }
        }
        for (end, (atom, bond)) in ends.into_iter().enumerate() {
            gradient.add_coordination(table, atom, bond, [slope * d_order[end]; 2]);
            let d_sum = slope * d_order[2] * 2.0 * sums[end];
            add_conjugation(table, atom, bond, d_sum, gradient);
        }
        order
    }
}
