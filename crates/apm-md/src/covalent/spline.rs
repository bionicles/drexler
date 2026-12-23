//! Hermite splines on integer coordination grids (eqs. 8, 14 and 18).
//!
//! Every correction table in REBO is given as values, and a few first derivatives, at integer
//! nodes. All unlisted derivatives, and all cross derivatives, are zero.

/// Cubic Hermite basis on the unit interval, with derivatives.
struct Basis {
    /// Weights of the two node values.
    value: [f64; 2],
    /// Weights of the two node slopes.
    slope: [f64; 2],
    d_value: [f64; 2],
    d_slope: [f64; 2],
}

impl Basis {
    fn at(t: f64) -> Self {
        let (t2, u) = (t * t, 1.0 - t);
        let rise = t2 * (3.0 - 2.0 * t);
        let d_rise = 6.0 * t * u;
        Self {
            value: [1.0 - rise, rise],
            slope: [t * u * u, -t2 * u],
            d_value: [-d_rise, d_rise],
            d_slope: [u * (1.0 - 3.0 * t), t * (3.0 * t - 2.0)],
        }
    }
}

/// A coordinate clamped to the table and split into cell index and fraction.
struct Axis {
    cell: usize,
    basis: Basis,
    /// Zero when the coordinate was clamped, which freezes the spline outside its table.
    gain: f64,
}

impl Axis {
    fn locate(x: f64, lo: usize, hi: usize) -> Self {
        let clamped = x.clamp(lo as f64, hi as f64);
        let cell = (clamped as usize).min(hi - 1);
        Self { cell, basis: Basis::at(clamped - cell as f64), gain: if clamped == x { 1.0 } else { 0.0 } }
    }
}

/// Bicubic spline on the grid `[0, 4]²` with zero slope at every node: the `P` tables.
#[derive(Clone, Debug)]
pub struct Bicubic {
    nodes: [[f64; 5]; 5],
}

impl Bicubic {
    /// Builds the table from `(N_C, N_H, value)` entries; all other nodes are zero.
    pub fn new(entries: &[(usize, usize, f64)]) -> Self {
        let mut nodes = [[0.0; 5]; 5];
        for &(i, j, value) in entries {
            nodes[i][j] = value;
        }
        Self { nodes }
    }

    /// Value and gradient at `(x, y)`.
    pub fn eval(&self, x: f64, y: f64) -> (f64, [f64; 2]) {
        let (ax, ay) = (Axis::locate(x, 0, 4), Axis::locate(y, 0, 4));
        let (mut f, mut dx, mut dy) = (0.0, 0.0, 0.0);
        for p in 0..2 {
            for q in 0..2 {
                let node = self.nodes[ax.cell + p][ay.cell + q];
                f += node * ax.basis.value[p] * ay.basis.value[q];
                dx += node * ax.basis.d_value[p] * ay.basis.value[q];
                dy += node * ax.basis.value[p] * ay.basis.d_value[q];
            }
        }
        (f, [dx * ax.gain, dy * ay.gain])
    }
}

/// Value and first derivatives at one node of a [`Tricubic`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Node {
    pub f: f64,
    pub d: [f64; 3],
}

/// Nodes of a [`Tricubic`], indexed by the two coordination numbers and the conjugation number.
pub type Grid = [[[Node; 10]; 5]; 5];

/// Tricubic spline on `[0, 4] × [0, 4] × [1, 9]`: the `F` and `T` tables.
///
/// Arguments beyond the table are clamped to it, as Tables 4, 5 and 9 prescribe.
#[derive(Clone, Debug)]
pub struct Tricubic {
    nodes: Grid,
    /// `true` where the whole conjugation column vanishes, so the lookup can be skipped.
    empty: [[bool; 5]; 5],
}

impl Tricubic {
    const MAX_NEIGHBOURS: usize = 4;
    const MAX_CONJUGATION: usize = 9;

    /// Builds the table from a dense grid.
    pub fn new(nodes: Grid) -> Self {
        let empty = nodes.map(|row| row.map(|col| col.iter().all(|n| *n == Node::default())));
        Self { nodes, empty }
    }

    /// Whether the spline and its gradient vanish at `(x, y, ·)` for every conjugation number.
    pub fn vanishes_at(&self, x: f64, y: f64) -> bool {
        let limit = Self::MAX_NEIGHBOURS as f64;
        let (x, y) = (x.min(limit), y.min(limit));
        x.fract() == 0.0 && y.fract() == 0.0 && self.empty[x as usize][y as usize]
    }

    /// Value and gradient at `(x, y, z)`.
    pub fn eval(&self, x: f64, y: f64, z: f64) -> (f64, [f64; 3]) {
        let axes = [
            Axis::locate(x, 0, Self::MAX_NEIGHBOURS),
            Axis::locate(y, 0, Self::MAX_NEIGHBOURS),
            Axis::locate(z, 1, Self::MAX_CONJUGATION),
        ];
        let [bx, by, bz] = [&axes[0].basis, &axes[1].basis, &axes[2].basis];
        let mut f = 0.0;
        let mut grad = [0.0; 3];
        for p in 0..2 {
            for q in 0..2 {
                for r in 0..2 {
                    let node = &self.nodes[axes[0].cell + p][axes[1].cell + q][axes[2].cell + r];
                    if *node == Node::default() {
                        continue;
                    }
                    let (vx, vy, vz) = (bx.value[p], by.value[q], bz.value[r]);
                    let (ux, uy, uz) = (bx.d_value[p], by.d_value[q], bz.d_value[r]);
                    let (sx, sy, sz) = (bx.slope[p], by.slope[q], bz.slope[r]);
                    let (tx, ty, tz) = (bx.d_slope[p], by.d_slope[q], bz.d_slope[r]);
                    let [dx, dy, dz] = node.d;
                    let node_f = node.f;
                    f += node_f * vx * vy * vz + dx * sx * vy * vz + dy * vx * sy * vz + dz * vx * vy * sz;
                    grad[0] += node_f * ux * vy * vz + dx * tx * vy * vz + dy * ux * sy * vz + dz * ux * vy * sz;
                    grad[1] += node_f * vx * uy * vz + dx * sx * uy * vz + dy * vx * ty * vz + dz * vx * uy * sz;
                    grad[2] += node_f * vx * vy * uz + dx * sx * vy * uz + dy * vx * sy * uz + dz * vx * vy * tz;
                }
            }
        }
        for (g, axis) in grad.iter_mut().zip(&axes) {
            *g *= axis.gain;
        }
        (f, grad)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tables;

    #[test]
    fn nodes_are_reproduced() {
        let f = tables::f_cc();
        assert!((f.eval(1.0, 1.0, 1.0).0 - 0.0525).abs() < 1e-15);
        assert!((f.eval(2.0, 2.0, 2.0).0 - 0.011).abs() < 1e-15);
        assert!((f.eval(2.0, 3.0, 9.0).1[0] - 0.031_209).abs() < 1e-15);
        assert!((f.eval(3.0, 2.0, 40.0).1[1] - 0.031_209).abs() < 1e-15);
        assert!((f.eval(5.0, 2.0, 40.0).0 + 0.022_354_691_5).abs() < 1e-15);
        assert!(f.vanishes_at(3.0, 4.0) && !f.vanishes_at(2.0, 3.0));
    }

    #[test]
    fn gradient_matches_central_differences() {
        let (f, h) = (tables::f_cc(), 1e-6);
        for x in [[0.7, 1.4, 2.3], [2.2, 2.9, 5.5], [1.0, 2.6, 1.0 + 2.0 * h], [1.5, 0.5, 8.8]] {
            let grad = f.eval(x[0], x[1], x[2]).1;
            for axis in 0..3 {
                let at = |s: f64| {
                    let mut y = x;
                    y[axis] += s;
                    f.eval(y[0], y[1], y[2]).0
                };
                let numeric = (at(h) - at(-h)) / (2.0 * h);
                assert!((grad[axis] - numeric).abs() < 1e-6, "{x:?} axis {axis}");
            }
        }
    }
}
