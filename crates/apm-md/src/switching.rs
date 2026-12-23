//! Smooth switching functions. Each returns `(value, derivative)`.

use std::f64::consts::PI;

/// Cosine taper: 1 below `lo`, 0 above `hi`. This is REBO's bond cutoff `f^c`
/// (Brenner 2002, eq. 20) and its coordination switches (eqs. 12 and 16).
pub fn cosine_down(x: f64, lo: f64, hi: f64) -> (f64, f64) {
    if x <= lo {
        (1.0, 0.0)
    } else if x >= hi {
        (0.0, 0.0)
    } else {
        let k = PI / (hi - lo);
        let (sin, cos) = (k * (x - lo)).sin_cos();
        (0.5 * (1.0 + cos), -0.5 * k * sin)
    }
}

/// Cubic smoothstep: 1 below `lo`, 0 above `hi`.
pub fn cubic_down(x: f64, lo: f64, hi: f64) -> (f64, f64) {
    if x <= lo {
        (1.0, 0.0)
    } else if x >= hi {
        (0.0, 0.0)
    } else {
        let width = hi - lo;
        let t = (x - lo) / width;
        (1.0 - t * t * (3.0 - 2.0 * t), -6.0 * t * (1.0 - t) / width)
    }
}

/// Continuously differentiable `max(0, x)`: cubic below `KNEE`, exactly `x` above it.
pub fn soft_ramp(x: f64) -> (f64, f64) {
    const KNEE: f64 = 0.2;
    if x <= 0.0 {
        (0.0, 0.0)
    } else if x >= KNEE {
        (x, 1.0)
    } else {
        let t = x / KNEE;
        (x * t * (2.0 - t), t * (4.0 - 3.0 * t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derivatives_match_central_differences() {
        let h = 1e-6;
        let functions: [fn(f64) -> (f64, f64); 3] =
            [|x| cosine_down(x, 0.3, 0.9), |x| cubic_down(x, 0.3, 0.9), soft_ramp];
        for f in functions {
            for x in [-0.1, 0.05, 0.13, 0.35, 0.6, 0.89, 1.2] {
                let numeric = (f(x + h).0 - f(x - h).0) / (2.0 * h);
                assert!((f(x).1 - numeric).abs() < 1e-8, "x = {x}");
            }
        }
    }
}
