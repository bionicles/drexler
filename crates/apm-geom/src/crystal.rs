//! Atoms: carving any shape out of diamond and capping the cut bonds with hydrogen.
//!
//! Lengths are nanometres. Carved parts are *not* energy-minimised (see the gap ledger): the
//! lattice is exact, the surface is only valence-correct.

use std::collections::HashMap;

use bytemuck::{Pod, Zeroable};
use glam::{IVec3, Vec2, Vec3};

use crate::{palette::Paint, shape::Shape};

/// Cubic lattice constant of diamond, nm.
pub const DIAMOND: f32 = 0.3567;
/// C–H bond length, nm.
pub(crate) const CH_BOND: f32 = 0.109;
/// Atoms this far below the surface can never be seen, nm.
const VISIBLE_DEPTH: f32 = 0.27;
/// Radius of the neighbourhood used for baked occlusion, nm.
const OCCLUSION_REACH: f32 = 0.55;

/// One atom, 16 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct Atom {
    /// Position, nm.
    pub position: [f32; 3],
    /// Paint index; openness to the outside (0–255); facing, see `facing`; for a hydrogen, one more than the paint
    /// of what it belongs to, or 0 if that is nothing.
    pub look: [u8; 4],
}

impl Atom {
    /// An unoccluded atom.
    pub fn new(position: Vec3, paint: Paint) -> Self {
        Self { position: position.into(), look: [paint as u8, 255, ANYWHERE, 0] }
    }
    /// A hydrogen that caps something painted like `owner`, and takes on some of that paint.
    pub fn cap(position: Vec3, owner: Paint) -> Self {
        let mut atom = Self::new(position, Paint::Hydrogen);
        atom.look[3] = 1 + owner as u8;
        atom
    }
}

/// The code for an atom that may be seen from anywhere.
const ANYWHERE: u8 = 0;
/// Steps along each axis of the octahedral map used by [`facing`].
const FACINGS: f32 = 15.0;

/// Which way the surface at `p` faces, in one byte: half of all atoms are on the far side of whatever they
/// belong to, and need not be drawn. The shader decodes it.
fn facing(shape: &Shape, p: Vec3) -> u8 {
    // A wide step: next to an edge the answer should lie between the two faces.
    const STEP: f32 = 0.25;
    let slope = |axis: Vec3| (shape.distance(p + axis * STEP) - shape.distance(p - axis * STEP)) / (2.0 * STEP);
    let slopes = Vec3::new(slope(Vec3::X), slope(Vec3::Y), slope(Vec3::Z));
    if slopes.length() < 0.5 {
        return ANYWHERE; // In the middle of something thin.
    }
    let n = slopes / slopes.abs().element_sum();
    let flat = n.truncate();
    let folded = (Vec2::ONE - Vec2::new(n.y, n.x).abs()) * Vec2::new(1f32.copysign(n.x), 1f32.copysign(n.y));
    let map = if n.z >= 0.0 { flat } else { folded };
    let step = ((map * 0.5 + 0.5) * (FACINGS - 1.0)).round();
    1 + (step.x + FACINGS * step.y) as u8
}

/// Fractional coordinates of the diamond basis, in quarters of the cell.
const BASIS: [IVec3; 8] = [
    IVec3::new(0, 0, 0),
    IVec3::new(0, 2, 2),
    IVec3::new(2, 0, 2),
    IVec3::new(2, 2, 0),
    IVec3::new(1, 1, 1),
    IVec3::new(1, 3, 3),
    IVec3::new(3, 1, 3),
    IVec3::new(3, 3, 1),
];
/// Bond directions from the first sublattice; the second sublattice uses their negatives.
const BONDS: [IVec3; 4] =
    [IVec3::new(1, 1, 1), IVec3::new(1, -1, -1), IVec3::new(-1, 1, -1), IVec3::new(-1, -1, 1)];

/// The sites of one cell.
pub(crate) fn basis() -> [IVec3; 8] {
    BASIS
}

/// The directions of a site's four bonds.
pub(crate) fn bonds(site: IVec3) -> [IVec3; 4] {
    // In the first sublattice all quarter-coordinates are even.
    if site.x.rem_euclid(2) == 0 { BONDS } else { BONDS.map(|b| -b) }
}

/// Lattice sites (in quarter cells) inside `shape`, keeping only carbons with two or more bonds.
fn sites(shape: &Shape) -> HashMap<IVec3, u8> {
    let quarter = 0.25 * DIAMOND;
    let bounds = shape.bounds();
    let (low, high) = ((bounds.min / DIAMOND).floor().as_ivec3() - 1, (bounds.max / DIAMOND).ceil().as_ivec3());
    let mut kept: HashMap<IVec3, u8> = HashMap::new();
    for z in low.z..=high.z {
        for y in low.y..=high.y {
            for x in low.x..=high.x {
                for basis in BASIS {
                    let site = IVec3::new(x, y, z) * 4 + basis;
                    if shape.distance(site.as_vec3() * quarter) < 0.0 {
                        kept.insert(site, 0);
                    }
                }
            }
        }
    }
    loop {
        let degree = |site: IVec3| bonds(site).iter().filter(|&&b| kept.contains_key(&(site + b))).count() as u8;
        let loose: Vec<IVec3> = kept.keys().copied().filter(|&site| degree(site) < 2).collect();
        if loose.is_empty() {
            let degrees: Vec<_> = kept.keys().map(|&site| (site, degree(site))).collect();
            return degrees.into_iter().collect();
        }
        for site in loose {
            kept.remove(&site);
        }
    }
}

/// Fills `shape` (in nm) with diamond, caps it with hydrogen, and drops atoms too deep to see.
pub fn carve(shape: &Shape, paint: Paint) -> Vec<Atom> {
    let quarter = 0.25 * DIAMOND;
    let kept = sites(shape);
    let mut atoms = Vec::new();
    for (&site, &degree) in &kept {
        let position = site.as_vec3() * quarter;
        if degree == 4 && shape.distance(position) < -VISIBLE_DEPTH {
            continue;
        }
        let mut add = |mut atom: Atom| {
            atom.look[2] = facing(shape, atom.position.into());
            atoms.push(atom);
        };
        add(Atom::new(position, paint));
        for bond in bonds(site) {
            if !kept.contains_key(&(site + bond)) {
                add(Atom::cap(position + bond.as_vec3().normalize() * CH_BOND, paint));
            }
        }
    }
    // A fixed order keeps every run identical, and front to back spares the graphics card most of what
    // is hidden: these parts are nearly always seen from +z.
    let depth = |atom: &Atom| [-atom.position[2], atom.position[0], atom.position[1]];
    atoms.sort_by(|a, b| depth(a).partial_cmp(&depth(b)).expect("finite positions"));
    bake_openness(&mut atoms);
    atoms
}

/// Darkens atoms whose surroundings are crowded: cheap ambient occlusion that never flickers.
pub fn bake_openness(atoms: &mut [Atom]) {
    let key = |p: Vec3| (p / OCCLUSION_REACH).floor().as_ivec3();
    let mut buckets: HashMap<IVec3, Vec<Vec3>> = HashMap::new();
    for atom in atoms.iter() {
        let p = Vec3::from(atom.position);
        buckets.entry(key(p)).or_default().push(p);
    }
    for atom in atoms.iter_mut() {
        let p = Vec3::from(atom.position);
        let home = key(p);
        let (mut lean, mut weight) = (Vec3::ZERO, 0.0f32);
        for z in -1..=1 {
            for y in -1..=1 {
                for x in -1..=1 {
                    for q in buckets.get(&(home + IVec3::new(x, y, z))).into_iter().flatten() {
                        let d = *q - p;
                        let near = (1.0 - d.length() / OCCLUSION_REACH).max(0.0);
                        lean += d.normalize_or_zero() * near;
                        weight += near;
                    }
                }
            }
        }
        // Buried atoms have neighbours all round, so directions cancel; exposed ones lean inwards.
        let exposure = (1.6 * lean.length() / weight.max(1e-3)).clamp(0.0, 1.0);
        atom.look[1] = (255.0 * (0.35 + 0.65 * exposure)) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carbon_sites_have_diamond_density_and_bonds() {
        let shape = Shape::block(Vec3::splat(1.5), 0.0);
        let kept = sites(&shape);
        // Loose surface carbons are pruned, so a 3 nm cube falls a little short of bulk density.
        let density = kept.len() as f32 / 27.0;
        assert!((0.90..1.02).contains(&(density / 176.0)), "{density} atoms/nm³");
        let bond = BONDS[0].as_vec3().length() * 0.25 * DIAMOND;
        assert!((bond - 0.1545).abs() < 1e-3, "{bond}");
        assert!(kept.values().all(|&degree| (2..=4).contains(&degree)));
    }

    #[test]
    fn carving_is_deterministic_and_capped() {
        let shape = Shape::ball(1.0);
        let atoms = carve(&shape, Paint::Ivory);
        assert_eq!(atoms, carve(&shape, Paint::Ivory));
        let caps = atoms.iter().filter(|a| a.look[0] == Paint::Hydrogen as u8).count();
        assert!(caps > 100, "{caps}");
    }
}
