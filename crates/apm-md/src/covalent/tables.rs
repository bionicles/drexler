//! Node values of the REBO2 correction tables.
//!
//! `P` is Table 8 of Brenner 2002. `F` and `T` are the values distributed with LAMMPS as
//! `CH.rebo` (<https://github.com/lammps/lammps/tree/develop/potentials>); they equal half the
//! numbers printed in Tables 4, 5 and 9 (which are sums over both ends of the bond) except for
//! `F_CC(0, ·, k ≥ 3)`, `T(2, 2, 2..8)` and most of `F_CH(1, ·, ·)`. The distributed set is used
//! because it is what the community has validated. With it this crate reproduces LAMMPS
//! (`tests/lammps_reference.rs`) and the molecular energies printed in Table 12
//! (`tests/reference_energies.rs`).

use super::spline::{Bicubic, Grid, Node, Tricubic};

/// `(i, j, first k, last k, value)`, implicitly symmetric in `i` and `j`.
type Entry = (usize, usize, usize, usize, f64);

const F_CC: &[Entry] = &[
    (0, 0, 3, 9, 0.004_958_607_9),
    (0, 1, 1, 1, 0.021_693_495),
    (0, 1, 2, 9, 0.004_958_607_9),
    (0, 2, 1, 1, 0.024_698_831_85),
    (0, 2, 2, 2, -0.005_971_334_5),
    (0, 2, 3, 9, 0.004_958_607_9),
    (0, 3, 1, 2, -0.059_899_467_5),
    (0, 3, 3, 9, 0.004_958_607_9),
    (1, 1, 1, 1, 0.052_5),
    (1, 1, 2, 2, -0.002_088_75),
    (1, 1, 3, 9, -0.008_042_8),
    (1, 2, 1, 1, 0.004_824_784_9),
    (1, 2, 2, 2, 0.015),
    (1, 2, 3, 3, -0.01),
    (1, 2, 4, 4, -0.011_688_938_7),
    (1, 2, 5, 5, -0.013_377_877_4),
    (1, 2, 6, 9, -0.015_066_816),
    (1, 3, 2, 9, -0.062_418_376),
    (2, 2, 1, 1, 0.047_224_785),
    (2, 2, 2, 2, 0.011),
    (2, 2, 3, 3, 0.019_852_935),
    (2, 2, 4, 4, 0.016_544_112_5),
    (2, 2, 5, 5, 0.013_235_29),
    (2, 2, 6, 6, 0.009_926_467_5),
    (2, 2, 7, 7, 0.006_617_645),
    (2, 2, 8, 8, 0.003_308_822_5),
    (2, 3, 1, 9, -0.022_354_691_5),
];

/// `∂F_CC/∂i`; the `(j, i)` mirror supplies `∂F_CC/∂j`.
const F_CC_DI: &[Entry] =
    &[(1, 3, 2, 2, 0.018_772_388_2), (2, 1, 1, 1, -0.026_25), (2, 1, 5, 9, -0.027_188), (2, 3, 2, 9, 0.031_209)];

/// `∂F_CC/∂k`.
const F_CC_DK: &[Entry] = &[(1, 1, 2, 2, -0.030_271_5), (1, 2, 4, 5, -0.010_022), (2, 2, 4, 8, -0.003_309)];

const F_CH: &[Entry] = &[
    (0, 2, 5, 9, -0.004_523_893_758_064),
    (1, 1, 1, 2, -0.05),
    (1, 1, 3, 3, -0.3),
    (1, 1, 4, 9, -0.05),
    (1, 2, 2, 3, -0.25),
    (1, 3, 1, 1, -0.1),
    (1, 3, 2, 3, -0.125),
    (1, 3, 4, 9, -0.1),
];

const F_HH: &[Entry] = &[(1, 1, 1, 1, 0.124_915_958)];

const T_CC: &[Entry] = &[(2, 2, 1, 1, -0.035_14), (2, 2, 2, 9, -0.004_048)];

/// `P_CC(N_C, N_H)`.
const P_CC: &[(usize, usize, f64)] = &[
    (0, 2, 0.007_860_700_254_745),
    (0, 3, 0.016_125_364_564_267),
    (1, 1, 0.003_026_697_473_481),
    (1, 2, 0.006_326_248_241_119),
    (2, 1, 0.003_179_530_830_731),
];

/// `P_CH(N_C, N_H)`.
const P_CH: &[(usize, usize, f64)] = &[
    (0, 1, 0.209_336_732_825_038),
    (0, 2, -0.064_449_615_432_525),
    (0, 3, -0.303_927_546_346_162),
    (1, 0, 0.01),
    (1, 1, -0.125_123_400_628_709),
    (1, 2, -0.298_905_245_783),
    (2, 0, -0.122_042_146_278_255_5),
    (2, 1, -0.300_529_172_406_757_9),
    (3, 0, -0.307_584_705_066),
];

/// Radical and conjugation correction `F` for C–C bonds.
pub fn f_cc() -> Tricubic {
    tricubic(F_CC, F_CC_DI, F_CC_DK)
}

/// Radical and conjugation correction `F` for C–H bonds.
pub fn f_ch() -> Tricubic {
    tricubic(F_CH, &[], &[])
}

/// Radical correction `F` for H–H bonds.
pub fn f_hh() -> Tricubic {
    tricubic(F_HH, &[], &[])
}

/// Double-bond rotation term `T`.
pub fn t_cc() -> Tricubic {
    tricubic(T_CC, &[], &[])
}

/// Coordination correction `P` for a carbon bonded to carbon.
pub fn p_cc() -> Bicubic {
    Bicubic::new(P_CC)
}

/// Coordination correction `P` for a carbon bonded to hydrogen.
pub fn p_ch() -> Bicubic {
    Bicubic::new(P_CH)
}

fn tricubic(values: &[Entry], d_i: &[Entry], d_k: &[Entry]) -> Tricubic {
    let mut nodes = Grid::default();
    let mut fill = |entries: &[Entry], set: fn(&mut Node, f64), set_mirror: fn(&mut Node, f64)| {
        for &(i, j, first, last, value) in entries {
            nodes[i][j][first..=last].iter_mut().for_each(|n| set(n, value));
            nodes[j][i][first..=last].iter_mut().for_each(|n| set_mirror(n, value));
        }
    };
    fill(values, |n, v| n.f = v, |n, v| n.f = v);
    fill(d_i, |n, v| n.d[0] = v, |n, v| n.d[1] = v);
    fill(d_k, |n, v| n.d[2] = v, |n, v| n.d[2] = v);

    // F(i > 3, j, k) = F(3, j, k), reached with zero slope.
    let level = |column: [Node; 10]| column.map(|n| Node { f: n.f, ..Node::default() });
    nodes[4] = nodes[3].map(level);
    for row in &mut nodes {
        row[4] = level(row[3]);
    }
    Tricubic::new(nodes)
}
