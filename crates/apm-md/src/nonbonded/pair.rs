//! The bare non-bonded pair potential.
//!
//! Outside the minimum: Lennard-Jones 12–6 with the AIREBO parameters (Stuart, Tutein & Harrison
//! 2000, Table II). Inside: the Morse wall of AIREBO-M (T. C. O'Connor, J. Andzelm,
//! M. O. Robbins, *J. Chem. Phys.* **142**, 024903 (2015)), which was fitted to quantum chemistry
//! of compressed hydrocarbons and, unlike `r⁻¹²`, stays finite at bonding distances. Both
//! branches have value `−ε` and zero slope at the joint, `2^{1/6} σ`.

use crate::element::Element;
use crate::switching::cubic_down;

/// `(ε in eV, σ in Å, Morse α in Å⁻¹)` for CC, CH and HH.
const PARAMS: [(f64, f64, f64); 3] = [
    (0.002_843_732_471_143, 3.4, 1.816_808_4),
    (0.002_064_935_027_177, 3.025, 1.531_686_321_29),
    (0.001_499_422_575_693, 2.65, 1.748_443_101_91),
];

/// Parameters of one element pair, ready for evaluation.
#[derive(Clone, Copy, Debug)]
pub struct PairPotential {
    epsilon: f64,
    sigma: f64,
    sigma2: f64,
    alpha: f64,
    minimum: f64,
    /// Square of the distance of the minimum, where the two branches meet.
    pub min2: f64,
    /// Square of the distance where the tail starts to fade out.
    fade_from2: f64,
    /// Reciprocal of the width of the fade in r².
    fade_rate: f64,
}

/// Result of the short-range branch.
pub struct Near {
    pub energy: f64,
    /// `(1/r) dV/dr`.
    pub slope_over_r: f64,
    /// Derivative with respect to the pair's radical character.
    pub d_character: f64,
}

impl PairPotential {
    /// Energy and `(1/r) dV/dr` for `r² ≥ min2`.
    ///
    /// Free of branches, so that a loop over it can be vectorised.
    #[inline(always)]
    pub fn attractive(&self, r2: f64) -> (f64, f64) {
        let inv2 = r2.recip();
        let s2 = self.sigma2 * inv2;
        let s6 = s2 * s2 * s2;
        let energy = 4.0 * self.epsilon * s6 * (s6 - 1.0);
        let slope_over_r = 24.0 * self.epsilon * s6 * (1.0 - 2.0 * s6) * inv2;
        // Smoothstep in r², from 1 where the fade begins to 0 at the cutoff.
        let t = ((r2 - self.fade_from2) * self.fade_rate).clamp(0.0, 1.0);
        let fade = 1.0 - t * t * (3.0 - 2.0 * t);
        let d_fade_over_r = -12.0 * t * (1.0 - t) * self.fade_rate;
        (energy * fade, slope_over_r * fade + energy * d_fade_over_r)
    }

    /// Energy inside the minimum, for a pair with the given radical character in `[0, 1]`.
    pub fn near(&self, r: f64, character: f64) -> Near {
        let rise = (-self.alpha * (r - self.minimum)).exp();
        let bare = self.epsilon * ((rise - 1.0) * (rise - 1.0) - 1.0);
        let d_bare = -2.0 * self.epsilon * self.alpha * rise * (rise - 1.0);
        let (reach, d_reach) = cubic_down(r, self.sigma, self.minimum);
        let open = 1.0 - reach * character;
        Near {
            energy: bare * open,
            slope_over_r: (d_bare * open - bare * d_reach * character) / r,
            d_character: -bare * reach,
        }
    }
}

/// Pair potentials by element.
#[derive(Clone, Debug)]
pub struct PairTable([[PairPotential; 2]; 2]);

impl PairTable {
    /// Builds the table with the dispersion tail faded out between the two distances.
    pub fn new(fade_from: f64, fade_to: f64) -> Self {
        let make = |index: usize| {
            let (epsilon, sigma, alpha) = PARAMS[index];
            let minimum = sigma * 2f64.powf(1.0 / 6.0);
            PairPotential {
                epsilon,
                sigma,
                sigma2: sigma * sigma,
                alpha,
                minimum,
                min2: minimum * minimum,
                fade_from2: fade_from * fade_from,
                fade_rate: (fade_to * fade_to - fade_from * fade_from).recip(),
            }
        };
        Self([[make(0), make(1)], [make(1), make(2)]])
    }

    /// Potentials between `element` and each other element.
    #[inline]
    pub fn row(&self, element: Element) -> &[PairPotential; 2] {
        &self.0[element.index()]
    }
}
