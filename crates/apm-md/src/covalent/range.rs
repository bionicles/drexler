//! How far bonds reach.
//!
//! REBO2 as published ends every C–C bond between 1.7 and 2.0 Å, so that second neighbours in
//! diamond (2.52 Å) do not count as bonded. That squeezes the outer half of the bond energy into
//! 0.3 Å, and pulling a C–C bond apart takes over 40 nN instead of the 6–8 nN of quantum
//! chemistry. When a tool withdraws, which of two bonds gives way is the whole question, so this
//! matters here.
//!
//! L. Pastewka, P. Pou, R. Pérez, P. Gumbsch, M. Moseler, *Phys. Rev. B* **78**, 161402(R) (2008)
//! make the range depend on the surroundings instead: a C–C bond reaches further unless a third
//! atom sits between the partners and *screens* it. Equilibrium structures, where all longer
//! pairs are screened, keep their energies exactly.
//!
//! **Departure from the original.** Pastewka et al. fade the pair energy, the angular sum and
//! the coordination numbers over three different windows, the longest ending at 4.0 Å. Here one
//! window, 2.0–3.4 Å, serves for all three. It was chosen to give realistic rupture forces: 6.6 nN
//! for the C–C bond of ethane, against 43 nN with the published cutoff (`tests/bond_range.rs`).
//! The inner window and the screening function are the original ones, with the numbers of the
//! authors' implementation (<https://github.com/Atomistica/atomistica>). C–H and H–H bonds keep
//! their published range, as in the original.

use super::pair::{bond_cutoff, bond_weight};
use crate::element::Element;
use crate::switching::cosine_down;

/// Which rule decides how far C–C bonds reach.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BondRange {
    /// The fixed cutoff of Brenner 2002.
    Published,
    /// An environment-dependent range after Pastewka 2008.
    #[default]
    Screened,
}

/// Window over which a C–C bond goes from unconditional to subject to screening, Å.
const INNER: (f64, f64) = (1.95, 2.25);

/// Window over which an unscreened C–C bond fades out, Å.
const OUTER: (f64, f64) = (2.0, 3.4);

/// Longest distance at which any two atoms can be bonded, Å.
pub const MAX_BOND_CUTOFF: f64 = OUTER.1;

/// Screening coefficient at which a bond is fully blocked.
const C_MIN: f64 = 1.0;
/// Screening coefficient from which a bond is not affected at all.
const C_MAX: f64 = 2.0;

/// Weight of a bond before screening is taken into account: the total is
/// `free + screenable Σ`, where `Σ ∈ [0, 1]` is the product of the shades cast by other atoms.
pub struct Reach {
    /// Value and slope of the part that cannot be screened.
    pub free: (f64, f64),
    /// Value and slope of the part that can.
    pub screenable: (f64, f64),
}

impl BondRange {
    fn is_adaptive(self, a: Element, b: Element) -> bool {
        self == Self::Screened && (a, b) == (Element::C, Element::C)
    }

    /// Longest possible bond between the two elements, Å.
    pub fn longest(self, a: Element, b: Element) -> f64 {
        if self.is_adaptive(a, b) { OUTER.1 } else { bond_cutoff(a, b) }
    }

    /// Whether third atoms can weaken a bond of length `r`.
    pub fn can_be_screened(self, a: Element, b: Element, r: f64) -> bool {
        self.is_adaptive(a, b) && r > INNER.0
    }

    /// Whether a bond of length `r` vanishes entirely if it is blocked.
    pub fn needs_line_of_sight(self, a: Element, b: Element, r: f64) -> bool {
        self.is_adaptive(a, b) && r >= INNER.1
    }

    /// Weight of a bond of length `r`.
    pub fn reach(self, a: Element, b: Element, r: f64) -> Reach {
        if !self.is_adaptive(a, b) {
            return Reach { free: bond_weight(a, b, r), screenable: (0.0, 0.0) };
        }
        let (inner, d_inner) = cosine_down(r, INNER.0, INNER.1);
        let (outer, d_outer) = cosine_down(r, OUTER.0, OUTER.1);
        Reach {
            free: (inner, d_inner),
            screenable: ((1.0 - inner) * outer, (1.0 - inner) * d_outer - d_inner * outer),
        }
    }
}

/// Partial shade cast on a bond by a third atom: the bond's weight is multiplied by `exp(log)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shade {
    /// Logarithm of the factor.
    pub log: f64,
    /// Derivatives of `log` with respect to the bond length and to the distances from the two
    /// bonded atoms to the third.
    pub slopes: [f64; 3],
}

/// Whether an atom blocks a bond completely, given the squares of the bond length and of the
/// atom's distances from both ends. With `C_min = 1` this is Thales' sphere over the bond.
pub fn blocks(r2: f64, a2: f64, b2: f64) -> bool {
    a2 + b2 <= r2
}

/// Shade cast on a bond of length `r` by an atom at distances `a` and `b` from its ends that
/// does not block it, or `None` if the atom is out of the way (Pastewka 2008; Baskes, Angelo &
/// Bisson, *Modelling Simul. Mater. Sci. Eng.* **2**, 505 (1994)).
pub fn shade(r: f64, a: f64, b: f64) -> Option<Shade> {
    let (x, y) = ((a / r).powi(2), (b / r).powi(2));
    let (sum, difference) = (x + y, x - y);
    let denominator = 1.0 - difference * difference;
    if denominator <= 0.0 {
        return None;
    }
    let c = (2.0 * sum - difference * difference - 1.0) / denominator;
    if c >= C_MAX {
        return None;
    }
    let ratio = (C_MAX - c) / (c - C_MIN);
    let d_log = 2.0 * ratio * (C_MAX - C_MIN) / (c - C_MIN).powi(2);
    // ∂c/∂x and ∂c/∂y
    let skew = 2.0 * difference * (c - 1.0);
    let (dc_dx, dc_dy) = ((2.0 + skew) / denominator, (2.0 - skew) / denominator);
    let r2 = r * r;
    Some(Shade {
        log: -ratio * ratio,
        slopes: [
            -2.0 * d_log * (dc_dx * x + dc_dy * y) / r,
            2.0 * d_log * dc_dx * a / r2,
            2.0 * d_log * dc_dy * b / r2,
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diamond_second_neighbours_are_screened_and_open_bonds_are_not() {
        let second_neighbours: f64 = 2.522;
        assert!(blocks(second_neighbours.powi(2), 1.544_f64.powi(2), 1.544_f64.powi(2)));
        assert_eq!(shade(second_neighbours, 1.544, 3.6), None);
    }

    #[test]
    fn shade_slopes_match_central_differences() {
        let log = |x: [f64; 3]| {
            let shade = shade(x[0], x[1], x[2]).unwrap();
            (shade.log, shade.slopes)
        };
        for x in [[2.3, 1.8, 1.8], [2.4, 1.9, 2.0], [2.2, 1.9, 1.6]] {
            for axis in 0..3 {
                let at = |h: f64| {
                    let mut y = x;
                    y[axis] += h;
                    log(y).0
                };
                let numeric = (at(1e-6) - at(-1e-6)) / 2e-6;
                assert!((log(x).1[axis] - numeric).abs() < 1e-6 * (1.0 + numeric.abs()));
            }
        }
    }
}
