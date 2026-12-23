//! Rotation about carbon–carbon double bonds: the sum in eq. 18.

use glam::DVec3;

use super::pair::torsion_weight;
use crate::bond_table::{Bond, BondTable};
use crate::gradient::Gradient;
use crate::switching::cubic_down;

/// Below this cosine an arm is collinear with the axis and its dihedral angle is undefined, so
/// its contribution is faded out between here and −1.
const COLLINEAR: f64 = -0.995;

/// An arm of the dihedral: weight, with derivatives with respect to length and cosine.
struct Arm {
    bond: Bond,
    vector: DVec3,
    cos: f64,
    w: f64,
    dw_dr: f64,
    dw_dcos: f64,
}

impl Arm {
    fn new(bond: &Bond, axis: DVec3) -> Option<Self> {
        let (taper, d_taper) = torsion_weight(bond);
        let cos = axis.dot(bond.dir);
        let (straight, d_straight) = cubic_down(cos, -1.0, COLLINEAR);
        let bent = 1.0 - straight;
        (taper * bent > 0.0).then(|| Self {
            bond: *bond,
            vector: bond.dir * bond.r,
            cos,
            w: taper * bent,
            dw_dr: d_taper * bent,
            dw_dcos: -taper * d_straight,
        })
    }
}

/// `1 − cos²ω` between the planes `(a, b)` and `(c, b)`, with gradients for `a`, `b` and `c`.
fn sin_squared_dihedral(a: DVec3, b: DVec3, c: DVec3) -> (f64, [DVec3; 3]) {
    let (m, n) = (a.cross(b), c.cross(b));
    let (m2, n2, mn) = (m.length_squared(), n.length_squared(), m.dot(n));
    let k = -2.0 * mn / (m2 * n2);
    let d_m = k * (n - m * (mn / m2));
    let d_n = k * (m - n * (mn / n2));
    (1.0 - mn * mn / (m2 * n2), [b.cross(d_m), d_m.cross(a) + d_n.cross(c), b.cross(d_n)])
}

/// `Σ_kl (1 − cos²ω_kijl) w_ik w_jl` for the bond `ij`.
///
/// `slope` is `dE/dΣ`; with `slope == 0` only the value is computed.
pub fn dihedral_sum(
    table: &BondTable,
    i: usize,
    ij: usize,
    ji: usize,
    slope: f64,
    gradient: &mut Gradient,
) -> f64 {
    let (axis, reverse) = (table.bond(ij), table.bond(ji));
    let j = axis.to;
    let b = axis.dir * axis.r;
    let mut sum = 0.0;
    for ik in table.range(i).filter(|&ik| ik != ij) {
        let Some(near) = Arm::new(table.bond(ik), axis.dir) else {
            continue;
        };
        for jl in table.range(j).filter(|&jl| jl != ji) {
            if table.bond(jl).to == near.bond.to {
                continue;
            }
            let Some(far) = Arm::new(table.bond(jl), reverse.dir) else {
                continue;
            };
            let (phi, [da, db, dc]) = sin_squared_dihedral(near.vector, b, far.vector);
            sum += phi * near.w * far.w;
            if slope == 0.0 {
                continue;
            }
            let (ka, kb) = (slope * phi * far.w, slope * phi * near.w);
            gradient.length[ik] += ka * near.dw_dr;
            gradient.length[jl] += kb * far.dw_dr;
            gradient.add_bend(i, &near.bond, axis, near.cos, ka * near.dw_dcos);
            gradient.add_bend(j, &far.bond, reverse, far.cos, kb * far.dw_dcos);
            let k = slope * near.w * far.w;
            gradient.forces[near.bond.to] -= k * da;
            gradient.forces[far.bond.to] -= k * dc;
            gradient.forces[i] += k * (da + db);
            gradient.forces[j] += k * (dc - db);
        }
    }
    sum
}
