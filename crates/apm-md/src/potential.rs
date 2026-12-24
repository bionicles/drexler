//! The complete potential energy function: REBO2 plus non-bonded interactions.

use glam::DVec3;

use crate::bond_table::BondTable;
use crate::covalent::{BondRange, Rebo, SurrogateBond};
use crate::element::Element;
use crate::gradient::Gradient;
use crate::neighbor::{Boundary, NeighborLists};
use crate::nonbonded::Nonbonded;

/// Short human-readable name of the model.
pub const NAME: &str = "REBO2 (Brenner 2002) with screened C-C range + AIREBO-type dispersion";

/// Literature the implementation follows.
pub const CITATION: &str = "Brenner et al., J. Phys.: Condens. Matter 14, 783 (2002); \
    environment-dependent bond range after Pastewka et al., Phys. Rev. B 78, 161402(R) (2008); \
    dispersion: Stuart, Tutein & Harrison, J. Chem. Phys. 112, 6472 (2000); \
    repulsive wall: O'Connor, Andzelm & Robbins, J. Chem. Phys. 142, 024903 (2015)";

/// Skin of the neighbour lists, Å.
const SKIN: f64 = 0.8;

/// Which terms the potential includes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Model {
    /// How far C–C bonds reach.
    pub bond_range: BondRange,
    /// Distance at which non-bonded interactions end, Å, or `None` to leave them out.
    pub dispersion_cutoff: Option<f64>,
    /// Factor on the term that weakens the bonds of a hydrogen between two carbons, 1 in REBO2.
    pub shared_hydrogen: f64,
}

impl Model {
    /// The [`shared_hydrogen`](Self::shared_hydrogen) that comes closest to quantum chemistry. REBO2
    /// makes a hydrogen pass between two atoms 0.8 to 1.0 eV too hard; with this it is within 0.15 eV
    /// of M06-2X, between two carbons and from germanium (`scripts/hydrogen_transfer.py`).
    pub const EASY_TRANSFER: f64 = 0.33;

    /// REBO2 exactly as published, which other codes implement too.
    pub const REBO2: Self =
        Self { bond_range: BondRange::Published, dispersion_cutoff: None, shared_hydrogen: 1.0 };

    /// The complete model used for simulations.
    pub const fn full(dispersion_cutoff: f64) -> Self {
        Self { bond_range: BondRange::Screened, dispersion_cutoff: Some(dispersion_cutoff), shared_hydrogen: 1.0 }
    }
}

/// Potential energy by contribution, eV.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Energy {
    /// REBO2 bond energy.
    pub covalent: f64,
    /// Dispersion and closed-shell repulsion.
    pub nonbonded: f64,
}

impl Energy {
    /// Sum of all contributions, eV.
    pub fn total(&self) -> f64 {
        self.covalent + self.nonbonded
    }
}

/// Potential energy function for a fixed set of atoms.
pub struct Potential {
    boundary: Boundary,
    /// Atoms sharing a non-zero id are held rigidly together; their mutual non-bonded energy is
    /// a constant and is left out.
    rigid_group: Vec<u8>,
    rebo: Rebo,
    nonbonded: Option<Nonbonded>,
    lists: NeighborLists,
    table: BondTable,
    gradient: Gradient,
}

impl Potential {
    /// Creates the potential for the given atoms.
    pub fn new(elements: Vec<Element>, boundary: Boundary, model: Model) -> Self {
        Self {
            rigid_group: vec![0; elements.len()],
            boundary,
            rebo: Rebo::new(model.shared_hydrogen),
            nonbonded: model.dispersion_cutoff.map(Nonbonded::new),
            lists: NeighborLists::new(SKIN),
            table: BondTable::new(elements, model.bond_range),
            gradient: Gradient::default(),
        }
    }

    /// Declares rigid groups (0 = not rigid), whose internal non-bonded pairs are skipped.
    pub fn set_rigid_groups(&mut self, groups: Vec<u8>) {
        assert_eq!(groups.len(), self.elements().len());
        self.rigid_group = groups;
        self.lists.invalidate();
    }

    /// Replaces the set of surrogate bonds.
    pub fn set_surrogates(&mut self, surrogates: Vec<SurrogateBond>) {
        self.table.set_surrogates(surrogates);
        self.lists.set_bond_range(self.table.longest());
    }

    /// Elements of the atoms, in index order.
    pub fn elements(&self) -> &[Element] {
        self.table.elements()
    }

    /// Bonds found by the latest [`Potential::eval`].
    pub fn bonds(&self) -> &BondTable {
        &self.table
    }

    /// Forces found by the latest [`Potential::eval`], eV/Å.
    pub fn forces(&self) -> &[DVec3] {
        &self.gradient.forces
    }

    /// Computes the energy, forces and bonds at `positions`.
    pub fn eval(&mut self, positions: &[DVec3]) -> Energy {
        assert_eq!(positions.len(), self.elements().len());
        let group = &self.rigid_group;
        let keep = |i: usize, j: usize| group[i] == 0 || group[i] != group[j];
        let range = self.nonbonded.as_ref().map(Nonbonded::cutoff);
        self.lists.refresh(positions, self.boundary, range, keep);
        self.table.update(positions, self.boundary, &self.lists);
        self.gradient.reset(&self.table);

        let nonbonded = self.nonbonded.as_mut().map_or(0.0, |nonbonded| {
            nonbonded.eval(positions, self.boundary, &self.table, &self.lists, &mut self.gradient)
        });
        let covalent = self.rebo.eval(&self.table, &mut self.gradient);
        self.gradient.finish(&self.table);
        Energy { covalent, nonbonded }
    }
}
