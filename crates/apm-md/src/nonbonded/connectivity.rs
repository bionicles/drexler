//! Which atoms are connected through at most three bonds, and how strongly.

use crate::bond_table::BondTable;
use crate::gradient::Gradient;

/// Longest path, in bonds, whose end atoms do not feel each other's non-bonded potential.
const MAX_BONDS: usize = 3;

/// Strongest path of at most three bonds between two atoms.
#[derive(Clone, Copy, Debug)]
pub struct Path {
    /// Atom at the far end; its index exceeds that of the starting atom.
    pub end: usize,
    /// Product of the bond weights along the path.
    pub weight: f64,
    bonds: [usize; MAX_BONDS],
    len: usize,
}

impl Path {
    /// The bond between the two atoms, if that is what the path consists of.
    pub fn direct_bond(&self) -> Option<usize> {
        (self.len == 1).then_some(self.bonds[0])
    }

    /// Propagates `dE/d(weight) = slope` to the bonds of the path.
    pub fn add_slope(&self, table: &BondTable, slope: f64, gradient: &mut Gradient) {
        for &b in &self.bonds[..self.len] {
            gradient.weight[b] += slope * self.weight / table.bond(b).w;
        }
    }
}

/// Finds the paths that start at one atom, with reusable storage.
#[derive(Clone, Debug, Default)]
pub struct Connectivity {
    found: Vec<Path>,
    /// One past the position in `found` of each atom reached in this search; 0 if not reached.
    slot: Vec<u32>,
}

impl Connectivity {
    /// Finds the strongest path from `start` to every connected atom with a larger index,
    /// replacing the result of the previous search.
    pub fn search(&mut self, table: &BondTable, start: usize) {
        self.slot.resize(table.elements().len(), 0);
        for path in self.found.drain(..) {
            self.slot[path.end] = 0;
        }
        self.extend(table, start, Path { end: start, weight: 1.0, bonds: [0; MAX_BONDS], len: 0 });
    }

    /// The path from the last search's start to `end`, if there is one.
    #[inline]
    pub fn path_to(&self, end: usize) -> Option<&Path> {
        match self.slot[end] {
            0 => None,
            slot => Some(&self.found[slot as usize - 1]),
        }
    }

    fn extend(&mut self, table: &BondTable, start: usize, path: Path) {
        for index in table.range(path.end) {
            let bond = table.bond(index);
            let mut longer = path;
            longer.end = bond.to;
            longer.weight *= bond.w;
            longer.bonds[path.len] = index;
            longer.len += 1;
            if longer.end > start {
                self.record(longer);
            }
            if longer.len < MAX_BONDS && longer.end != start {
                self.extend(table, start, longer);
            }
        }
    }

    fn record(&mut self, path: Path) {
        match self.slot[path.end] {
            0 => {
                self.found.push(path);
                self.slot[path.end] = self.found.len() as u32;
            }
            slot => {
                let known = &mut self.found[slot as usize - 1];
                if path.weight > known.weight {
                    *known = path;
                }
            }
        }
    }
}
