//! Pair terms `V_R` and `V_A` (eqs. 5, 6 and 20; Tables 2, 6 and 7).

use crate::bond_table::Bond;
use crate::element::{Element, pair_index};
use crate::switching::cosine_down;

struct PairParams {
    q: f64,
    a: f64,
    alpha: f64,
    /// `(B_n, β_n)`.
    attraction: &'static [(f64, f64)],
    /// Bond cutoff window `(D_min, D_max)`, Å.
    cutoff: (f64, f64),
}

/// Indexed by [`pair_index`].
const PAIRS: [PairParams; 3] = [
    PairParams {
        q: 0.313_460_296_083_3,
        a: 10_953.544_162_17,
        alpha: 4.746_539_060_659_5,
        attraction: &[
            (12_388.791_977_98, 4.720_452_312_7),
            (17.567_406_465_09, 1.433_213_249_9),
            (30.714_932_080_65, 1.382_691_250_6),
        ],
        cutoff: (1.7, 2.0),
    },
    PairParams {
        q: 0.340_775_728,
        a: 149.940_987_23,
        alpha: 4.102_549_83,
        attraction: &[(32.355_186_658_7, 1.434_458_059_249_837)],
        cutoff: (1.3, 1.8),
    },
    PairParams {
        q: 0.370_471_487_045,
        a: 32.817_355_747,
        alpha: 3.536_298_648,
        attraction: &[(29.632_593, 1.715_892_17)],
        cutoff: (1.1, 1.7),
    },
];

/// Distance at which a bond between `a` and `b` ends in the published potential, Å.
pub fn bond_cutoff(a: Element, b: Element) -> f64 {
    PAIRS[pair_index(a, b)].cutoff.1
}

/// Published bond weight `f^c(r)` and its derivative.
pub fn bond_weight(a: Element, b: Element, r: f64) -> (f64, f64) {
    let (lo, hi) = PAIRS[pair_index(a, b)].cutoff;
    cosine_down(r, lo, hi)
}

/// Weight of a bond in the torsion term, which uses a tighter cutoff for C–H
/// (Stuart 2000, `r^max'`).
pub fn torsion_weight(bond: &Bond) -> (f64, f64) {
    match bond.element {
        Element::C => (bond.w, bond.dw),
        Element::H => cosine_down(bond.r, PAIRS[1].cutoff.0, 1.6),
    }
}

/// Repulsive and attractive pair energies with their derivatives, before the cutoff weight.
pub struct PairTerms {
    pub repulsion: f64,
    pub d_repulsion: f64,
    pub attraction: f64,
    pub d_attraction: f64,
}

/// Evaluates the bare pair terms at distance `r`.
pub fn pair_terms(a: Element, b: Element, r: f64) -> PairTerms {
    let p = &PAIRS[pair_index(a, b)];
    let core = p.a * (-p.alpha * r).exp();
    let screening = 1.0 + p.q / r;
    let (attraction, d_attraction) = p.attraction.iter().fold((0.0, 0.0), |(f, d), &(b, beta)| {
        let term = b * (-beta * r).exp();
        (f + term, d - beta * term)
    });
    PairTerms {
        repulsion: core * screening,
        d_repulsion: -core * (p.alpha * screening + p.q / (r * r)),
        attraction,
        d_attraction,
    }
}
