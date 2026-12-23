//! Deliberately altered bonds.

use serde::{Deserialize, Serialize};

/// Scales the covalent energy of the bond between one specific pair of atoms.
///
/// This is a **surrogate**: it lets a carbon atom stand in for a heavier group-14 atom (Ge, Sn,
/// Pb) whose bond to carbon is weaker. The bond keeps the length and angles of a C–C bond. Its
/// use must be declared in trajectory metadata.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurrogateBond {
    /// The two atom indices, in either order.
    pub atoms: [u32; 2],
    /// Factor applied to the pair's covalent energy.
    pub strength: f64,
}

impl SurrogateBond {
    /// Whether this is the bond between atoms `i` and `j`.
    pub fn joins(&self, i: usize, j: usize) -> bool {
        let [a, b] = self.atoms.map(|k| k as usize);
        (a, b) == (i, j) || (a, b) == (j, i)
    }
}
