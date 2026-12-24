//! The σ–π half bond order `p_ij` and the conjugation number (eqs. 8 and 15).

use super::angular;
use super::spline::Bicubic;
use super::tables;
use crate::bond_table::{Bond, BondTable};
use crate::element::Element;
use crate::gradient::Gradient;
use crate::switching::cosine_down;

/// Coordination window over which a neighbour stops counting as conjugated (eq. 16).
const CONJUGATION_SWITCH: (f64, f64) = (2.0, 3.0);

/// Strength of the length asymmetry in hydrogen-centred terms, Å⁻¹ (Table 6, `λ_HHH`).
const LAMBDA: f64 = 4.0;

/// Cosines of the angles between which a hydrogen goes from being in line with two carbons to not:
/// 160° and 120°.
const IN_LINE: (f64, f64) = (-0.94, -0.5);

/// Reference bond lengths `ρ_HC`, `ρ_HH` in the hydrogen-centred exponent (Stuart 2000), Å.
const RHO: [f64; 2] = [1.09, 0.741_588_7];

/// One neighbour's share of the angular sum, kept between the value and derivative passes.
struct AngularTerm {
    bond: usize,
    cos: f64,
    g: f64,
    dg_dcos: f64,
    dg_dn: f64,
    exponential: f64,
}

/// Evaluates half bond orders. Holds the `P` tables and scratch space.
pub struct HalfOrder {
    p_cc: Bicubic,
    p_ch: Bicubic,
    /// Factor on `g_H` between two carbons.
    shared_hydrogen: f64,
    terms: Vec<AngularTerm>,
}

impl HalfOrder {
    pub fn new(shared_hydrogen: f64) -> Self {
        Self { p_cc: tables::p_cc(), p_ch: tables::p_ch(), shared_hydrogen, terms: Vec::new() }
    }

    /// Returns `p_ij` for the bond `ij` starting at atom `i`, and propagates `dE/dp_ij = slope`.
    pub fn eval(&mut self, table: &BondTable, i: usize, ij: usize, slope: f64, gradient: &mut Gradient) -> f64 {
        let centre = table.element(i);
        let axis = *table.bond(ij);
        let [n_c, n_h] = coordination_without(table, i, ij);

        self.terms.clear();
        let mut sum = 0.0;
        for ik in table.range(i).filter(|&ik| ik != ij) {
            let arm = table.bond(ik);
            let cos = axis.dir.dot(arm.dir);
            let (g, dg_dcos, dg_dn, exponential) = match centre {
                Element::C => {
                    let (g, dcos, dn) = angular::carbon(cos, n_c + n_h);
                    (g, dcos, dn, 1.0)
                }
                Element::H => {
                    let (g, dcos) = angular::hydrogen(cos);
                    let between_carbons = axis.element == Element::C && arm.element == Element::C;
                    let (share, dshare) =
                        if between_carbons { handover(cos, self.shared_hydrogen) } else { (1.0, 0.0) };
                    let stretch = |b: &Bond| RHO[b.element.index()] - b.r;
                    let exponential = (LAMBDA * (stretch(arm) - stretch(&axis))).exp();
                    (share * g, share * dcos + dshare * g, 0.0, exponential)
                }
            };
            sum += arm.w * g * exponential;
            self.terms.push(AngularTerm { bond: ik, cos, g, dg_dcos, dg_dn, exponential });
        }

        let (p, dp) = match (centre, axis.element) {
            (Element::C, Element::C) => self.p_cc.eval(n_c, n_h),
            (Element::C, Element::H) => self.p_ch.eval(n_c, n_h),
            (Element::H, _) => (0.0, [0.0; 2]),
        };
        let order = (1.0 + sum + p).sqrt().recip();
        let d_sum = -0.5 * slope * order * order * order;

        let mut d_n = 0.0;
        for term in &self.terms {
            let arm = table.bond(term.bond);
            let share = d_sum * term.exponential;
            gradient.weight[term.bond] += share * term.g;
            d_n += share * arm.w * term.dg_dn;
            if centre == Element::H {
                let pull = LAMBDA * share * arm.w * term.g;
                gradient.length[term.bond] -= pull;
                gradient.length[ij] += pull;
            }
            let d_cos = share * arm.w * term.dg_dcos;
            gradient.add_bend(i, arm, &axis, term.cos, d_cos);
        }
        let d_coordination = [d_n + d_sum * dp[0], d_n + d_sum * dp[1]];
        gradient.add_coordination(table, i, ij, d_coordination);
        order
    }
}

/// Factor on `g_H` for a hydrogen between two carbons that it sees at an angle with this cosine, and
/// its derivative. It is `shared` where the three are in line, as when a hydrogen passes from one
/// carbon to the other, and 1 at sharp angles, where passing is known to be hard.
fn handover(cos: f64, shared: f64) -> (f64, f64) {
    let (bent, slope) = cosine_down(-cos, -IN_LINE.1, -IN_LINE.0);
    (shared + (1.0 - shared) * bent, -(1.0 - shared) * slope)
}

/// `[N_C, N_H]` of atom `i` not counting the partner across bond `ij`.
pub fn coordination_without(table: &BondTable, i: usize, ij: usize) -> [f64; 2] {
    let mut n = table.coordination(i);
    let bond = table.bond(ij);
    n[bond.element.index()] -= bond.w;
    n
}

/// Conjugation switch `F(x_ik)` of the carbon neighbour across bond `ik` (eqs. 16 and 17).
fn conjugation_switch(table: &BondTable, ik: usize) -> (f64, f64) {
    let bond = table.bond(ik);
    let x = table.total_coordination(bond.to) - bond.w;
    cosine_down(x, CONJUGATION_SWITCH.0, CONJUGATION_SWITCH.1)
}

fn conjugation_arms(table: &BondTable, i: usize, ij: usize) -> impl Iterator<Item = usize> + '_ {
    table.range(i).filter(move |&ik| ik != ij && table.bond(ik).element == Element::C)
}

/// One of the two sums that enter the conjugation number (eq. 15), before squaring.
pub fn conjugation_sum(table: &BondTable, i: usize, ij: usize) -> f64 {
    conjugation_arms(table, i, ij).map(|ik| table.bond(ik).w * conjugation_switch(table, ik).0).sum()
}

/// Propagates `dE/d(conjugation_sum) = slope`.
pub fn add_conjugation(table: &BondTable, i: usize, ij: usize, slope: f64, gradient: &mut Gradient) {
    for ik in conjugation_arms(table, i, ij) {
        let bond = table.bond(ik);
        let (s, ds) = conjugation_switch(table, ik);
        let d_x = slope * bond.w * ds;
        gradient.weight[ik] += slope * s - d_x;
        gradient.coordination[bond.to][0] += d_x;
        gradient.coordination[bond.to][1] += d_x;
    }
}
