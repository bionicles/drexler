//! Atoms: carving any shape out of diamond, and closing its surface.
//!
//! Lengths are nanometres. Where two atoms of the surface would each put a hydrogen into the same empty place, they pair up
//! instead, as on the face (001) of real diamond. What comes out has the right bonds, but not yet the right distances:
//! `apm-scene` relaxes it when it bakes the library.

use std::collections::{HashMap, HashSet};

use bytemuck::{Pod, Zeroable};
use glam::{IVec3, Vec2, Vec3};

use crate::{palette::Paint, shape::Shape};

/// Cubic lattice constant of diamond, nm.
pub const DIAMOND: f32 = 0.3567;
/// C–H bond length, nm.
pub const CH_BOND: f32 = 0.109;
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
    /// Paint index; openness to the outside (0–255); facing, see `facing`; for what covers a surface, one more than the paint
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
        Self::covers(position, Paint::Hydrogen, owner)
    }
    /// The same for an atom of another element.
    pub fn covers(position: Vec3, paint: Paint, owner: Paint) -> Self {
        let mut atom = Self::new(position, paint);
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

/// Lattice sites, in quarters of the cell.
type Sites = HashSet<IVec3>;

/// Which of a site's four neighbours are there, or are not.
fn neighbours(kept: &Sites, site: IVec3, there: bool) -> impl Iterator<Item = IVec3> {
    bonds(site).into_iter().map(move |bond| site + bond).filter(move |other| kept.contains(other) == there)
}

/// Lattice sites inside `shape` that can hold an atom: with at least two bonds to others. And where three would hold one
/// just outside, there is one, too.
fn sites(shape: &Shape) -> Sites {
    let quarter = 0.25 * DIAMOND;
    let bounds = shape.bounds();
    let (low, high) = ((bounds.min / DIAMOND).floor().as_ivec3() - 1, (bounds.max / DIAMOND).ceil().as_ivec3());
    let cells = (low.z..=high.z)
        .flat_map(|z| (low.y..=high.y).flat_map(move |y| (low.x..=high.x).map(move |x| IVec3::new(x, y, z))));
    let mut kept: Sites = cells
        .flat_map(|cell| BASIS.map(|basis| cell * 4 + basis))
        .filter(|site| shape.distance(site.as_vec3() * quarter) < 0.0)
        .collect();
    loop {
        let loose: Vec<IVec3> =
            kept.iter().copied().filter(|&site| neighbours(&kept, site, true).count() < 2).collect();
        if loose.is_empty() {
            break;
        }
        loose.iter().for_each(|site| _ = kept.remove(site));
    }
    loop {
        let held: Sites = kept
            .iter()
            .flat_map(|&site| neighbours(&kept, site, false))
            .filter(|&empty| neighbours(&kept, empty, true).count() > 2)
            .collect();
        if held.is_empty() {
            return kept;
        }
        kept.extend(held);
    }
}

/// Atoms that pair up, each with its partner: those that share an empty place. Along a row, it is the first with the second,
/// and the third with the fourth. Those with two open bonds choose first.
fn pairs(kept: &Sites) -> HashMap<IVec3, IVec3> {
    let mut sharing: Vec<(usize, [i32; 3], [IVec3; 2])> = kept
        .iter()
        .flat_map(|&site| neighbours(kept, site, false).map(move |empty| (site, empty)))
        .filter_map(|(site, empty)| {
            let other = neighbours(kept, empty, true).find(|&other| other != site)?;
            let bonds = [site, other].map(|site| neighbours(kept, site, true).count()).iter().sum();
            (site.to_array() < other.to_array()).then_some((bonds, site.to_array(), [site, other]))
        })
        .collect();
    sharing.sort_by_key(|&(bonds, first, [_, other])| (bonds, first, other.to_array()));
    let mut partner = HashMap::new();
    for (_, _, [one, other]) in sharing {
        if !partner.contains_key(&one) && !partner.contains_key(&other) {
            partner.extend([(one, other), (other, one)]);
        }
    }
    partner
}

/// Something carved out of a single crystal.
pub struct Crystal {
    /// Its atoms, also those too deep to see. Move them as you like, but keep their order.
    pub atoms: Vec<Atom>,
    /// How far each is below the surface of the shape, nm.
    pub depth: Vec<f32>,
    shape: Shape,
}

impl Crystal {
    /// Fills painted shapes with diamond, later ones on top, and closes the bonds that were cut.
    pub fn carve(solids: &[(Shape, Paint)]) -> Self {
        /// Half the length of the bond between two that have paired up, nm.
        const HALF: f32 = 0.081;
        let quarter = 0.25 * DIAMOND;
        let shape = Shape::union(solids.iter().map(|(shape, _)| shape.clone()));
        let kept = sites(&shape);
        let partner = pairs(&kept);
        let place = |site: IVec3| {
            let at = site.as_vec3() * quarter;
            partner.get(&site).map_or(at, |other| {
                let middle = 0.5 * (at + other.as_vec3() * quarter);
                middle + (at - middle).normalize() * HALF
            })
        };
        let paint = |at: Vec3| {
            let depth = |(shape, _): &&(Shape, Paint)| shape.distance(at);
            let inside = solids.iter().rev().find(|solid| depth(solid) < 0.0);
            let nearest = || solids.iter().min_by(|a, b| depth(a).total_cmp(&depth(b)));
            inside.or_else(nearest).expect("something to carve").1
        };
        // A fixed order keeps every run identical.
        let mut order: Vec<IVec3> = kept.iter().copied().collect();
        order.sort_by_key(|site| site.to_array());
        let mut atoms = Vec::new();
        for site in order {
            let (lattice, at) = (site.as_vec3() * quarter, place(site));
            let paint = paint(lattice);
            atoms.push(Atom::new(at, paint));
            // The partner takes one of the empty places between the two.
            let shared = partner.get(&site).and_then(|&other| {
                neighbours(&kept, site, false).find(|&empty| neighbours(&kept, empty, true).any(|it| it == other))
            });
            let open: Vec<IVec3> = neighbours(&kept, site, false).filter(|&empty| Some(empty) != shared).collect();
            // A lone hydrogen stands opposite the three other bonds, wherever these have gone.
            let bonded = neighbours(&kept, site, true).chain(partner.get(&site).copied());
            let away = -bonded.map(|other| (place(other) - at).normalize()).sum::<Vec3>();
            for empty in &open {
                let out = if open.len() == 1 { away } else { (empty.as_vec3() * quarter - lattice).normalize() };
                atoms.push(Atom::cap(at + out.normalize() * CH_BOND, paint));
            }
        }
        let depth = atoms.iter().map(|atom| -shape.distance(atom.position.into())).collect();
        Self { atoms, depth, shape }
    }

    /// The atoms that one can see from somewhere.
    pub fn visible(self) -> Vec<Atom> {
        let deep = |(atom, depth): (Atom, f32)| {
            (depth < VISIBLE_DEPTH || atom.look[0] == Paint::Hydrogen as u8).then_some(atom)
        };
        let mut atoms: Vec<Atom> = self.atoms.into_iter().zip(self.depth).filter_map(deep).collect();
        for atom in &mut atoms {
            atom.look[2] = facing(&self.shape, atom.position.into());
        }
        // Front to back spares the graphics card most of what is hidden: these parts are nearly always seen from +z.
        let order = |atom: &Atom| [-atom.position[2], atom.position[0], atom.position[1]];
        atoms.sort_by(|a, b| order(a).partial_cmp(&order(b)).expect("finite positions"));
        bake_openness(&mut atoms);
        atoms
    }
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
        assert!(kept.iter().all(|&site| neighbours(&kept, site, true).count() >= 2));
    }

    #[test]
    fn every_atom_has_all_its_bonds_and_room() {
        for shape in [Shape::ball(1.0), Shape::block(Vec3::new(1.2, 1.0, 0.9), 0.1)] {
            let crystal = Crystal::carve(&[(shape, Paint::Ivory)]);
            let is_hydrogen = |atom: &Atom| atom.look[0] == Paint::Hydrogen as u8;
            let caps = crystal.atoms.iter().filter(|atom| is_hydrogen(atom)).count();
            assert!(caps > 100, "{caps}");
            for (n, atom) in crystal.atoms.iter().enumerate() {
                let at = Vec3::from(atom.position);
                let others = || crystal.atoms.iter().enumerate().filter(move |(m, _)| *m != n);
                let near = |reach: f32| {
                    others().filter(move |(_, other)| at.distance(other.position.into()) < reach).map(|(_, it)| it)
                };
                match is_hydrogen(atom) {
                    // Far enough from each other that they are not a molecule. The rest is up to their relaxation.
                    true => {
                        assert_eq!(near(0.125).count(), 1);
                        assert_eq!(near(0.10).filter(|other| is_hydrogen(other)).count(), 0, "at {at}");
                    }
                    false => assert_eq!(near(0.125).chain(near(0.20).filter(|it| !is_hydrogen(it))).count(), 4),
                }
            }
        }
    }

    #[test]
    fn carving_is_deterministic() {
        let atoms = || Crystal::carve(&[(Shape::ball(1.0), Paint::Ivory)]).visible();
        assert_eq!(atoms(), atoms());
    }
}
