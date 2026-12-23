//! Angular functions `g_C(cos θ, N)` and `g_H(cos θ)` (eqs. 8, 11 and 12, Tables 3 and 6).

use crate::switching::cosine_down;

type Quintic = [f64; 6];

/// Value and derivative of `Σ c_n x^n`.
fn horner(c: &Quintic, x: f64) -> (f64, f64) {
    c.iter().rev().fold((0.0, 0.0), |(f, d), &a| (f * x + a, d * x + f))
}

/// `(upper limit of cos θ, coefficients)` for each carbon segment up to the tetrahedral angle.
const CARBON: [(f64, Quintic); 3] = [
    (-0.666_666_666_7, [0.281_695, 1.062_743, 2.136_307_5, 2.533_414_5, 1.554_403_5, 0.386_248_5]),
    (-0.5, [0.282_739, 1.071_877, 2.168_136_5, 2.588_571, 1.601_91, 0.402_516]),
    (-0.333_333_333_3, [0.690_025, 5.460_16, 23.010_8, 54.908_64, 68.612_4, 34.705_152]),
];

/// `γ_C`: beyond the tetrahedral angle, for undercoordinated carbon.
const CARBON_LOW: Quintic =
    [0.271_856_091_8, 0.489_274_013_7, -0.432_817_753_9, -0.561_681_738_3, 1.270_870_224_6, -0.037_500_837_9];

/// `G_C`: beyond the tetrahedral angle, for overcoordinated carbon.
const CARBON_HIGH: Quintic =
    [0.375_451_443_4, 1.407_269_130_9, 2.255_132_011_7, 2.028_874_746_1, 1.426_920_732_4, 0.506_351_935_5];

/// Coordination window over which `g_C` moves from `γ_C` to `G_C` (eq. 12).
const COORDINATION_SWITCH: (f64, f64) = (3.2, 3.7);

const HYDROGEN: [(f64, Quintic); 3] = [
    (
        -0.833_333_333_3,
        [
            270.456_800_002_6,
            1_549.635_800_014_3,
            3_781.771_900_031_6,
            4_582.154_400_034_8,
            2_721.430_800_019_1,
            630.633_600_004_2,
        ],
    ),
    (-0.5, [16.953_440_625, -21.082_387_5, -102.468_3, -210.643_229_999_9, -229.847_129_999_9, -94.994_64]),
    (
        f64::INFINITY,
        [19.065_024_932_1, 2.017_756_284, -2.566_421_919_8, 3.291_332_234_6, -2.653_561_506_2, 0.837_669_975_3],
    ),
];

/// `g_C`, `∂g_C/∂cos θ` and `∂g_C/∂N` for a carbon apex with `coordination` other neighbours.
pub fn carbon(cos: f64, coordination: f64) -> (f64, f64, f64) {
    if let Some((_, c)) = CARBON.iter().find(|(limit, _)| cos < *limit) {
        let (g, dg) = horner(c, cos);
        return (g, dg, 0.0);
    }
    let (low, d_low) = horner(&CARBON_LOW, cos);
    let (q, dq) = cosine_down(coordination, COORDINATION_SWITCH.0, COORDINATION_SWITCH.1);
    if q == 1.0 {
        return (low, d_low, 0.0);
    }
    let (high, d_high) = horner(&CARBON_HIGH, cos);
    (high + q * (low - high), d_high + q * (d_low - d_high), dq * (low - high))
}

/// `g_H` and `∂g_H/∂cos θ` for a hydrogen apex.
pub fn hydrogen(cos: f64) -> (f64, f64) {
    let (_, c) = HYDROGEN.iter().find(|(limit, _)| cos < *limit).unwrap_or(&HYDROGEN[2]);
    horner(c, cos)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Table 3 of Brenner 2002: G and γ at the fitted angles. At 180° the table prints −0.001,
    /// but the text on the facing page, the distributed coefficients and the energy of ethyne
    /// all say −0.01.
    #[test]
    fn carbon_matches_published_table_3() {
        let cases = [
            (1.0, 4.0, 8.0),
            (0.5, 4.0, 2.0014),
            (0.0, 4.0, 0.375_45),
            (1.0, 3.0, 1.0),
            (0.5, 3.0, 0.416_335),
            (0.0, 3.0, 0.271_856),
            (-1.0 / 3.0, 3.0, 0.097_33),
            (-0.5, 2.0, 0.052_80),
            (-1.0, 1.0, -0.01),
        ];
        for (cos, n, expected) in cases {
            let g = carbon(cos, n).0;
            assert!((g - expected).abs() < 2e-3 * expected.abs().max(0.05), "{cos} {n}: {g}");
        }
    }

    /// Table 6 of Brenner 2002.
    #[test]
    fn hydrogen_matches_published_table_6() {
        for (degrees, expected) in [
            (0.0_f64, 19.991_787),
            (60.0, 19.704_059),
            (90.0, 19.065_124),
            (120.0, 16.811_574),
            (150.0, 12.164_186),
            (180.0, 11.235_870),
        ] {
            let g = hydrogen(degrees.to_radians().cos()).0;
            assert!((g - expected).abs() < 2e-3, "{degrees}: {g}");
        }
    }
}
