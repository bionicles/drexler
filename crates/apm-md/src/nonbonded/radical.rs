//! Radical character of each atom, estimated from coordination.
//!
//! An atom's free valence is what its coordination leaves unused, `u = [4 − N]₊` for carbon and
//! `u = [1 − N]₊` for hydrogen. A free valence that a neighbouring carbon can match is a π bond;
//! what remains is an unpaired electron, `x_i = [u_i − Σ_k w_ik u_k]₊`. This gives 1 for the
//! terminal carbon of ethynyl, for methyl and for a dehydrogenated diamond surface site, and 0
//! for saturated carbon, ethene, ethyne and benzene.
//!
//! Between two atoms that are themselves partly bonded, the character counts as if that bond
//! were absent. Otherwise two radicals would lose their right to approach each other halfway
//! through forming a bond.

use crate::bond_table::{Bond, BondTable};
use crate::element::Element;
use crate::gradient::Gradient;
use crate::switching::{cubic_down, soft_ramp};

/// Per-atom radical character and the energy derivatives with respect to it.
#[derive(Clone, Debug, Default)]
pub struct Radicals {
    /// `u` and its derivative with respect to `−N`.
    free_valence: Vec<(f64, f64)>,
    /// `u_i − Σ_k w_ik u_k`, before the outer ramp.
    unpaired: Vec<f64>,
    /// `∂E/∂u`.
    d_free_valence: Vec<f64>,
    /// `∂E/∂` of `unpaired`.
    d_unpaired: Vec<f64>,
}

/// Radical character of a pair of atoms.
pub struct PairCharacter {
    /// How far the non-bonded wall is lifted, in `[0, 1]`.
    pub value: f64,
    /// Derivatives with respect to the unpaired electrons of the two atoms.
    slopes: [f64; 2],
}

impl Radicals {
    /// Recomputes the characters and clears the accumulated derivatives.
    pub fn update(&mut self, table: &BondTable) {
        let atoms = table.elements().len();
        for accumulator in [&mut self.d_free_valence, &mut self.d_unpaired] {
            accumulator.clear();
            accumulator.resize(atoms, 0.0);
        }
        self.free_valence.clear();
        self.free_valence.extend(table.elements().iter().enumerate().map(|(i, e)| {
            let valence = match e {
                Element::C => 4.0,
                Element::H => 1.0,
            };
            soft_ramp(valence - table.total_coordination(i))
        }));
        self.unpaired.clear();
        for i in 0..atoms {
            let matched: f64 = pi_bonds(table, i).map(|(_, bond)| bond.w * self.free_valence[bond.to].0).sum();
            self.unpaired.push(self.free_valence[i].0 - matched);
        }
    }

    /// How much more unpaired the owner of a partial `bond` would be without it, per unit weight.
    fn release(&self, owner: Element, bond: &Bond) -> f64 {
        match (owner, bond.element) {
            (Element::C, Element::C) => 1.0 + self.free_valence[bond.to].0,
            _ => 1.0,
        }
    }

    /// Character of the pair `i`, `j`, given the bond from `i` to `j` if there is one.
    pub fn pair(&self, i: usize, j: usize, bonds: Option<[&Bond; 2]>) -> PairCharacter {
        let released = bonds.map_or([0.0; 2], |[ij, ji]| {
            [ij.w * self.release(ji.element, ij), ji.w * self.release(ij.element, ji)]
        });
        let (x, dx) = soft_ramp(self.unpaired[i] + released[0]);
        let (y, dy) = soft_ramp(self.unpaired[j] + released[1]);
        let (down, slope) = cubic_down(x + y, 0.0, 1.0);
        PairCharacter { value: 1.0 - down, slopes: [-slope * dx, -slope * dy] }
    }

    /// Accumulates `dE/d(character) = slope` for a pair evaluated by [`Radicals::pair`].
    pub fn add_slope(
        &mut self,
        table: &BondTable,
        [i, j]: [usize; 2],
        bond: Option<usize>,
        character: &PairCharacter,
        slope: f64,
        gradient: &mut Gradient,
    ) {
        let [on_i, on_j] = character.slopes.map(|s| s * slope);
        self.d_unpaired[i] += on_i;
        self.d_unpaired[j] += on_j;
        let Some(index) = bond else { return };
        let ij = table.bond(index);
        let ji = table.bond(ij.reverse);
        gradient.weight[index] += on_i * self.release(ji.element, ij) + on_j * self.release(ij.element, ji);
        if (ij.element, ji.element) == (Element::C, Element::C) {
            self.d_free_valence[j] += on_i * ij.w;
            self.d_free_valence[i] += on_j * ij.w;
        }
    }

    /// Passes the accumulated derivatives on to bond weights and coordination numbers.
    pub fn propagate(&mut self, table: &BondTable, gradient: &mut Gradient) {
        for (i, &slope) in self.d_unpaired.iter().enumerate() {
            if slope == 0.0 {
                continue;
            }
            self.d_free_valence[i] += slope;
            for (index, bond) in pi_bonds(table, i) {
                gradient.weight[index] -= slope * self.free_valence[bond.to].0;
                self.d_free_valence[bond.to] -= slope * bond.w;
            }
        }
        for (i, &slope) in self.d_free_valence.iter().enumerate() {
            let d_n = -slope * self.free_valence[i].1;
            gradient.coordination[i][0] += d_n;
            gradient.coordination[i][1] += d_n;
        }
    }
}

/// Bonds of atom `i` that can be π bonds: those between two carbons.
fn pi_bonds(table: &BondTable, i: usize) -> impl Iterator<Item = (usize, &Bond)> {
    let is_carbon = table.element(i) == Element::C;
    table.range(i).zip(table.of(i)).filter(move |(_, bond)| is_carbon && bond.element == Element::C)
}
