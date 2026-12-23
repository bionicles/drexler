//! Non-bonded part of the potential: dispersion attraction and closed-shell repulsion.
//!
//! `E = Σ_{i<j} (1 − c_ij) (1 − q_ij) V(r_ij)`
//!
//! * `V` is the AIREBO Lennard-Jones potential outside its minimum and the AIREBO-M Morse wall
//!   inside it (`pair.rs`).
//! * `c_ij` is AIREBO's connectivity factor (Stuart 2000, eq. 11): the largest product of bond
//!   weights along any path of at most three bonds, so 1–2, 1–3 and 1–4 neighbours are excluded
//!   (`connectivity.rs`).
//! * `q_ij` lets reactive species through the wall: it fades `V` out below the Lennard-Jones
//!   minimum when either atom carries an unpaired electron (`radical.rs`).
//!
//! **Approximation.** AIREBO decides whether to fade the wall from a hypothetical bond order
//! `b*_ij`. That test does not recognise hydrogen *transfer*: AIREBO as distributed with LAMMPS
//! puts a barrier of about 1.8 eV on collinear abstraction from isobutane by ethynyl, for which
//! REBO2 was fitted to have none. The radical test used here is cheaper and leaves the fitted
//! REBO2 reaction surfaces intact. It identifies radicals by coordination, so electrons
//! delocalised over a conjugated system (an allyl radical, say) go unrecognised.

mod batch;
mod connectivity;
mod pair;
mod radical;

use glam::DVec3;

use crate::bond_table::BondTable;
use crate::gradient::Gradient;
use crate::neighbor::{Boundary, NeighborLists};
use batch::Batch;
use connectivity::{Connectivity, Path};
use pair::PairTable;
use radical::Radicals;

/// Distance over which the dispersion tail is faded to zero before the cutoff, Å.
const TAIL_FADE: f64 = 1.0;

/// The non-bonded potential.
pub struct Nonbonded {
    pairs: PairTable,
    radicals: Radicals,
    connectivity: Connectivity,
    /// Distant pairs with carbon and hydrogen neighbours.
    batches: [Batch; 2],
    cutoff: f64,
}

impl Nonbonded {
    /// Creates the potential with its tail reaching zero at `cutoff` Å.
    pub fn new(cutoff: f64) -> Self {
        Self {
            pairs: PairTable::new(cutoff - TAIL_FADE, cutoff),
            radicals: Radicals::default(),
            connectivity: Connectivity::default(),
            batches: Default::default(),
            cutoff,
        }
    }

    /// Range of the interaction, Å.
    pub fn cutoff(&self) -> f64 {
        self.cutoff
    }

    /// Returns the non-bonded energy in eV, accumulating its derivatives.
    pub(crate) fn eval(
        &mut self,
        positions: &[DVec3],
        boundary: Boundary,
        table: &BondTable,
        lists: &NeighborLists,
        gradient: &mut Gradient,
    ) -> f64 {
        let elements = table.elements();
        let cutoff2 = self.cutoff * self.cutoff;
        self.radicals.update(table);
        let mut energy = 0.0;
        for i in 0..positions.len() {
            self.connectivity.search(table, i);
            let (origin, row) = (positions[i], self.pairs.row(elements[i]));
            let mut on_i = DVec3::ZERO;
            for &j in lists.nonbonded(i) {
                let j = j as usize;
                let d = boundary.displacement(origin, positions[j]);
                let r2 = d.length_squared();
                if r2 >= cutoff2 {
                    continue;
                }
                let element = elements[j].index();
                let pair = &row[element];
                let path = self.connectivity.path_to(j);
                if path.is_none() && r2 >= pair.min2 {
                    self.batches[element].push(j as u32, d, r2);
                    continue;
                }
                let share = path.map_or(1.0, |p| 1.0 - p.weight);
                if share == 0.0 {
                    continue;
                }
                let (e, slope_over_r) = if r2 >= pair.min2 {
                    pair.attractive(r2)
                } else {
                    let bond = path.and_then(Path::direct_bond);
                    let both_ends = bond.map(|index| {
                        let bond = table.bond(index);
                        [bond, table.bond(bond.reverse)]
                    });
                    let character = self.radicals.pair(i, j, both_ends);
                    let near = pair.near(r2.sqrt(), character.value);
                    let slope = share * near.d_character;
                    self.radicals.add_slope(table, [i, j], bond, &character, slope, gradient);
                    (near.energy, near.slope_over_r)
                };
                if let Some(path) = path {
                    path.add_slope(table, -e, gradient);
                }
                energy += share * e;
                let pull = d * (share * slope_over_r);
                on_i += pull;
                gradient.forces[j] -= pull;
            }
            for (batch, pair) in self.batches.iter_mut().zip(row) {
                let (e, pull) = batch.flush(pair, &mut gradient.forces);
                energy += e;
                on_i += pull;
            }
            gradient.forces[i] += on_i;
        }
        self.radicals.propagate(table, gradient);
        energy
    }
}
