//! A C(111):H surface that repeats for ever, and the places of the layer that grows on it.
//!
//! The cell is a rectangle of [`COLUMNS`] by [`ROWS`] surface carbons, *x* along a row. The next
//! layer is made of pairs. The lower atom `A` of pair `(i, r)` stands on surface carbon `(i, r)`.
//! The upper atom `B` lies between `A(i, r)` and `A(i + 1, r)` of its own row and is also bonded
//! to an `A` of row `r + 1`.

use glam::{DVec3, dvec3};
use serde::{Deserialize, Serialize};

use super::lattice::{BILAYER, CC_BOND, CH_BOND, LATTICE_CONSTANT};
use crate::element::Element;
use crate::structure::{Atom, Motion, Role, Structure};

/// Surface carbons in one row of the cell.
pub const COLUMNS: usize = 9;

/// Rows in the cell. Even, because every other row is shifted by half a step.
pub const ROWS: usize = 10;

/// Places of the cell: surface carbons, and pairs in a full layer.
pub const PLACES: usize = COLUMNS * ROWS;

/// Height of the periodic cell, Å; enough to keep a tool out of reach of the next slab.
const HEIGHT: f64 = 70.0;

/// Distance between the upper and the lower plane of one bilayer, Å.
const BUCKLE: f64 = CC_BOND / 3.0;

/// Distance of neighbouring atoms in a row, Å.
fn step() -> f64 {
    LATTICE_CONSTANT / 2f64.sqrt()
}

/// Distance of neighbouring rows, Å.
fn row() -> f64 {
    step() * 0.75f64.sqrt()
}

/// Edges of the periodic cell, Å.
pub fn edges() -> DVec3 {
    dvec3(COLUMNS as f64 * step(), ROWS as f64 * row(), HEIGHT)
}

/// One of the [`PLACES`]: column and row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Place {
    /// Position within the row, below [`COLUMNS`].
    pub column: usize,
    /// Row, below [`ROWS`].
    pub row: usize,
}

impl Place {
    /// The place `columns` and `rows` further, wrapped into the cell. A step to the next row goes
    /// up and half a step to the right.
    pub fn new(column: i64, row: i64) -> Self {
        Self { column: column.rem_euclid(COLUMNS as i64) as usize, row: row.rem_euclid(ROWS as i64) as usize }
    }

    /// All places, row by row.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..PLACES).map(|n| Self { column: n % COLUMNS, row: n / COLUMNS })
    }

    /// Position in [`Place::all`].
    pub fn index(self) -> usize {
        self.row * COLUMNS + self.column
    }

    /// Where the surface carbon belongs, at height 0.
    pub fn surface(self) -> DVec3 {
        dvec3((self.column as f64 + 0.5 * (self.row % 2) as f64) * step(), self.row as f64 * row(), 0.0)
    }

    /// Where the lower atom of the pair belongs.
    pub fn lower(self) -> DVec3 {
        self.surface() + DVec3::Z * CC_BOND
    }

    /// Where the upper atom of the pair belongs.
    pub fn upper(self) -> DVec3 {
        self.lower() + dvec3(0.5 * step(), row() / 3.0, BUCKLE)
    }

    /// The places whose upper atoms are bonded to the lower atom of this one: its own, that of
    /// its left neighbour and one in the row before.
    pub fn uppers(self) -> [Self; 3] {
        let (i, r) = (self.column as i64, self.row as i64);
        [self, Self::new(i - 1, r), Self::new(i - 1 + r.rem_euclid(2), r - 1)]
    }

    /// The places whose lower atoms are bonded to the upper atom of this one: its own, that of
    /// its right neighbour and one in the next row.
    pub fn lowers(self) -> [Self; 3] {
        let (i, r) = (self.column as i64, self.row as i64);
        [self, Self::new(i + 1, r), Self::new(i + r.rem_euclid(2), r + 1)]
    }
}

/// The bare surface: `bilayers` bilayers with a hydrogen on every atom above and below. The first
/// [`PLACES`] atoms are the surface carbons in the order of [`Place::all`] and the next
/// [`PLACES`] their hydrogens. The lowest bilayer is anchored.
pub fn terrace(bilayers: usize) -> Structure {
    let atom = |element, x| Atom::at_rest(element, Role::Workpiece, x);
    let mut atoms: Vec<Atom> = Place::all().map(|p| atom(Element::C, p.surface())).collect();
    atoms.extend(Place::all().map(|p| atom(Element::H, p.surface() + DVec3::Z * CH_BOND)));
    // From one bilayer to the next below, everything shifts by a third of the unit cell, away from
    // the side to which a pair leans. The other way round, the new layer would be a stacking fault.
    let shift = dvec3(-0.5 * step(), -row() / 3.0, -BILAYER);
    for depth in 0..bilayers {
        let down = shift * depth as f64;
        let start = atoms.len();
        if depth > 0 {
            atoms.extend(Place::all().map(|p| atom(Element::C, p.surface() + down)));
        }
        // The lower plane of the bilayer lies between three atoms of the upper one.
        let hollow = dvec3(-0.5 * step(), -row() / 3.0, -BUCKLE);
        atoms.extend(Place::all().map(|p| atom(Element::C, p.surface() + down + hollow)));
        if depth + 1 == bilayers {
            let below = down + hollow - DVec3::Z * CH_BOND;
            atoms.extend(Place::all().map(|p| atom(Element::H, p.surface() + below)));
            for atom in &mut atoms[start..] {
                (atom.role, atom.motion) = (Role::Anchor, Motion::Fixed);
            }
        }
    }
    Structure { atoms }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::neighbor::Boundary;

    #[test]
    fn neighbours_are_a_bond_away() {
        let cell = Boundary::Periodic(edges());
        for place in Place::all() {
            for upper in place.uppers() {
                let distance = cell.displacement(place.lower(), upper.upper()).length();
                assert!((distance - CC_BOND).abs() < 1e-9, "{place:?} {upper:?} {distance}");
                assert!(upper.lowers().contains(&place));
            }
        }
    }

    #[test]
    fn terrace_and_layer_are_the_same_crystal() {
        let carbons = terrace(3).atoms.into_iter().filter(|a| a.element == Element::C).map(|a| a.position);
        let layer = Place::all().flat_map(|p| [p.lower(), p.upper()]);
        for position in carbons.chain(layer) {
            assert!(super::super::lattice::belongs(position), "{position}");
        }
    }

    #[test]
    fn every_carbon_of_the_terrace_has_four_bonds() {
        let terrace = terrace(3);
        let cell = Boundary::Periodic(edges());
        assert_eq!(terrace.atoms.len(), 8 * PLACES);
        for atom in &terrace.atoms {
            let near = |other: &&Atom| cell.displacement(atom.position, other.position).length() < 1.6;
            let count = terrace.atoms.iter().filter(near).count() - 1;
            assert_eq!(count, if atom.element == Element::C { 4 } else { 1 }, "{atom:?}");
        }
    }
}
