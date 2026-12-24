//! Deliberately altered bonds.

use serde::{Deserialize, Serialize};

/// Alters the covalent energy of the bond between one specific pair of atoms.
///
/// This is a **surrogate**: it lets a carbon atom stand in for a heavier group-14 atom (Ge, Sn,
/// Pb) whose bond to carbon is longer, softer and a little weaker. The bond is evaluated as the
/// C–C bond of length [`SurrogateBond::span`], and its energy is multiplied by
/// [`SurrogateBond::strength`]. Forces remain the gradient of the energy. The angles are still
/// those of carbon. Its use must be declared in trajectory metadata.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurrogateBond {
    /// The two atom indices, in either order.
    pub atoms: [u32; 2],
    /// Factor applied to the pair's covalent energy.
    pub strength: f64,
    /// How much further the bond has to be pulled than a C–C bond for the same share of its
    /// energy.
    #[serde(default = "unchanged")]
    pub stretch: f64,
    /// Length at which the bond has the span [`SurrogateBond::reference`], Å.
    #[serde(default)]
    pub length: f64,
    /// Length of the relaxed C–C bond that the bond replaces, Å.
    #[serde(default)]
    pub reference: f64,
}

fn unchanged() -> f64 {
    1.0
}

impl SurrogateBond {
    /// A bond of the length and range of a C–C bond, with its energy scaled by `strength`.
    pub fn scaled(atoms: [u32; 2], strength: f64) -> Self {
        Self { atoms, strength, stretch: 1.0, length: 0.0, reference: 0.0 }
    }

    /// Whether this is the bond between atoms `i` and `j`.
    pub fn joins(&self, i: usize, j: usize) -> bool {
        let [a, b] = self.atoms.map(|k| k as usize);
        (a, b) == (i, j) || (a, b) == (j, i)
    }

    /// Length of the C–C bond that is as far from rest as this bond is at the length `r`, Å.
    pub fn span(&self, r: f64) -> f64 {
        self.reference + (r - self.length) / self.stretch
    }

    /// Inverse of [`SurrogateBond::span`].
    pub fn length_at(&self, span: f64) -> f64 {
        self.length + (span - self.reference) * self.stretch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "bake")]
    #[test]
    fn files_without_a_stretch_mean_a_scaled_bond() {
        let bond: SurrogateBond = serde_json::from_str(r#"{ "atoms": [1, 2], "strength": 0.7 }"#).unwrap();
        assert_eq!(bond, SurrogateBond::scaled([1, 2], 0.7));
        assert_eq!(bond.span(1.7), 1.7);
    }

    #[test]
    fn span_and_length_are_inverse() {
        let bond =
            SurrogateBond { stretch: 1.3, length: 1.9, reference: 1.46, ..SurrogateBond::scaled([0, 1], 1.0) };
        assert_eq!(bond.span(1.9), 1.46);
        assert!((bond.span(bond.length_at(2.7)) - 2.7).abs() < 1e-12);
    }
}
