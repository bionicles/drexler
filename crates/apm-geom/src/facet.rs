//! The atoms on a flat face of diamond, as a pattern that repeats.
//!
//! Everything that stands upright is taken to be cut from crystals that all lie the same way: *y* along [110], *x*
//! along [001] and *z* along [1̄10]. Each of the three kinds of face then repeats a small rectangle of atoms for ever,
//! which the graphics card can draw on a surface of any size without anyone storing its atoms.
//!
//! As with carved parts, positions are those of the undisturbed lattice, capped with hydrogen.

use std::collections::HashSet;

use glam::{IVec3, Vec2, Vec3};

use crate::crystal::{CH_BOND, DIAMOND, basis, bonds};

/// Atoms deeper than this below the topmost are hidden by those above, nm.
const DEEPEST: f32 = 0.24;
/// The most atoms that a pattern can have.
pub const MOST: usize = 24;

/// One atom of a pattern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacetAtom {
    /// Where it is in the rectangle, nm.
    pub at: Vec2,
    /// How far its centre is below that of the topmost atom, nm.
    pub depth: f32,
    /// Whether it is a hydrogen; if not, a carbon.
    pub hydrogen: bool,
}

/// The pattern of one kind of face.
#[derive(Clone, Debug)]
pub struct Facet {
    /// The rectangle that repeats, along the next axis after the face's normal and the one after that (after *x* come
    /// *y* and *z*, after *y* come *z* and *x*), nm.
    pub cell: Vec2,
    /// Its atoms, the topmost first.
    pub atoms: Vec<FacetAtom>,
}

/// Directions of the scene's axes in the crystal's own.
fn axes() -> [Vec3; 3] {
    [Vec3::Z, Vec3::new(1.0, 1.0, 0.0), Vec3::new(-1.0, 1.0, 0.0)].map(Vec3::normalize)
}

/// How far one has to go along each axis until the lattice repeats, nm.
fn periods() -> [f32; 3] {
    [1.0, 0.5f32.sqrt(), 0.5f32.sqrt()].map(|period| period * DIAMOND)
}

impl Facet {
    /// The pattern on the face whose normal is axis number `normal`.
    pub fn new(normal: usize) -> Self {
        if normal == 0 {
            return Self::dimers();
        }
        // Where to cut? Where the fewest bonds are left dangling.
        let period = periods()[normal];
        let cuts = (0..24).map(|n| Self::cut(normal, (n as f32 + 0.5) / 24.0 * period));
        let dangling = |facet: &Self| facet.atoms.iter().filter(|atom| atom.hydrogen).count();
        cuts.min_by_key(dangling).expect("some cut")
    }

    /// The face (001). As it is cut, every carbon would have two hydrogens, and those of neighbours would share one place.
    /// So neighbours pair up, and each keeps one. Bond lengths from the literature on C(001)-(2×1):H.
    fn dimers() -> Self {
        /// Half the length of the bond between the two, and how far their hydrogens lean out and stand up.
        const HALF: f32 = 0.0808;
        const LEAN: f32 = 0.042;
        const UP: f32 = 0.102;
        let [below, step] = [0.25 * DIAMOND, 0.5f32.sqrt() * DIAMOND];
        let cell = Vec2::new(2.0 * step, step);
        let atom = |x: f32, y: f32, depth: f32, hydrogen: bool| FacetAtom { at: Vec2::new(x, y), depth, hydrogen };
        // The two atoms on both sides of the middle of the rectangle, and then those that they stand on.
        let both = |from_middle: f32, y: f32, depth: f32, hydrogen: bool| {
            [-1.0, 1.0].map(|side| atom(step + side * from_middle, y, depth, hydrogen))
        };
        let atoms = [
            both(HALF + LEAN, 0.0, 0.0, true),
            both(HALF, 0.0, UP, false),
            both(0.5 * step, 0.5 * step, UP + below, false),
        ];
        Self { cell, atoms: atoms.concat() }
    }

    /// The pattern if everything above `height` is cut away.
    fn cut(normal: usize, height: f32) -> Self {
        let quarter = 0.25 * DIAMOND;
        let axes = axes();
        let (u, v) = ((normal + 1) % 3, (normal + 2) % 3);
        let cell = Vec2::new(periods()[u], periods()[v]);
        // Only the top matters, and enough around the rectangle that its own atoms have all their neighbours.
        let along = |site: IVec3, axis: usize| (site.as_vec3() * quarter).dot(axes[axis]);
        let near = |site: IVec3| {
            let (a, b, c) = (along(site, u) / cell.x, along(site, v) / cell.y, height - along(site, normal));
            (-2.0..3.0).contains(&a) && (-2.0..3.0).contains(&b) && (0.0..1.0).contains(&c)
        };
        let reach = 14;
        let grid = |axis: i32| (-reach..reach).map(move |n| n * axis);
        let mut kept: HashSet<IVec3> = grid(4)
            .flat_map(|x| grid(4).flat_map(move |y| grid(4).map(move |z| IVec3::new(x, y, z))))
            .flat_map(|corner| basis().map(|site| corner + site))
            .filter(|&site| near(site))
            .collect();
        // A carbon with fewer than two bonds would not stay. The sides and the bottom of the sample do not count.
        let inside = |site: IVec3| {
            let (a, b) = (along(site, u) / cell.x, along(site, v) / cell.y);
            (-1.0..2.0).contains(&a) && (-1.0..2.0).contains(&b) && height - along(site, normal) < 0.6
        };
        loop {
            let degree = |site: IVec3| bonds(site).iter().filter(|&&bond| kept.contains(&(site + bond))).count();
            let loose: Vec<IVec3> = kept.iter().copied().filter(|&s| inside(s) && degree(s) < 2).collect();
            if loose.is_empty() {
                break;
            }
            loose.iter().for_each(|site| {
                kept.remove(site);
            });
        }
        let mut atoms: Vec<(Vec3, bool)> = Vec::new();
        for &site in kept.iter().filter(|&&site| inside(site)) {
            let position = site.as_vec3() * quarter;
            atoms.push((position, false));
            for bond in bonds(site).into_iter().filter(|&bond| !kept.contains(&(site + bond))) {
                atoms.push((position + bond.as_vec3().normalize() * CH_BOND, true));
            }
        }
        let height_of = |position: Vec3| position.dot(axes[normal]);
        let top = atoms.iter().map(|(position, _)| height_of(*position)).fold(f32::MIN, f32::max);
        // Of the copies of an atom, exactly one is in the rectangle; rounding must not make that none or two.
        const HAIR: f32 = 1e-3;
        let mut atoms: Vec<FacetAtom> = atoms
            .into_iter()
            .map(|(position, hydrogen)| FacetAtom {
                at: Vec2::new(position.dot(axes[u]), position.dot(axes[v])),
                depth: top - height_of(position),
                hydrogen,
            })
            .filter(|atom| {
                let place = (atom.at + HAIR) / cell;
                atom.depth < DEEPEST && place.min_element() >= 0.0 && place.max_element() < 1.0
            })
            .collect();
        atoms.sort_by(|a, b| {
            (a.depth, a.at.x, a.at.y).partial_cmp(&(b.depth, b.at.x, b.at.y)).expect("no atom is nowhere")
        });
        assert!(atoms.len() <= MOST, "{} atoms", atoms.len());
        Self { cell, atoms }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes_are_square_to_each_other_and_right_handed() {
        let [x, y, z] = axes();
        assert!(x.cross(y).distance(z) < 1e-6);
    }

    #[test]
    fn the_top_of_a_block_has_zigzag_rows_with_a_hydrogen_on_every_atom() {
        let facet = Facet::new(1);
        // Along z and x: one pair of a row, and the distance between two rows.
        assert!((facet.cell - Vec2::new(0.5f32.sqrt(), 1.0) * DIAMOND).length() < 1e-5);
        let top: Vec<_> = facet.atoms.iter().filter(|atom| !atom.hydrogen && atom.depth < 0.10).collect();
        let hydrogens: Vec<_> = facet.atoms.iter().filter(|atom| atom.hydrogen).collect();
        assert_eq!([top.len(), hydrogens.len()], [2, 2]);
        // Neighbours in a row are bonded, and lie by turns on one side and on the other.
        let apart = top[0].at - top[1].at;
        let apart = (apart - facet.cell * (apart / facet.cell).round()).abs();
        assert!((apart - Vec2::new(0.5f32.sqrt() * 0.5, 0.25) * DIAMOND).length() < 1e-4, "{apart}");
    }

    /// Nowhere do two hydrogens share one place.
    #[test]
    fn hydrogens_keep_their_distance() {
        for normal in 0..3 {
            let facet = Facet::new(normal);
            let hydrogens: Vec<_> = facet.atoms.iter().filter(|atom| atom.hydrogen).collect();
            let near = |a: &FacetAtom, b: &FacetAtom, shift: Vec2| (a.at - b.at + shift * facet.cell).length();
            for (n, a) in hydrogens.iter().enumerate() {
                for (m, b) in hydrogens.iter().enumerate() {
                    for shift in (0..9).map(|k| Vec2::new((k % 3) as f32 - 1.0, (k / 3) as f32 - 1.0)) {
                        let distance = near(a, b, shift);
                        assert!((n == m && shift == Vec2::ZERO) || distance > 0.18, "{normal}: {distance} nm");
                    }
                }
            }
        }
    }

    #[test]
    fn every_face_is_capped_and_as_dense_as_diamond() {
        for normal in 0..3 {
            let facet = Facet::new(normal);
            let carbons = facet.atoms.iter().filter(|atom| !atom.hydrogen).count() as f32;
            let hydrogens = facet.atoms.len() as f32 - carbons;
            let area = facet.cell.element_product();
            assert!((10.0..32.0).contains(&(hydrogens / area)), "{normal}: {} H per nm²", hydrogens / area);
            assert!(carbons >= hydrogens / 2.0, "{normal}: {facet:?}");
            println!("{normal}: {:?}, {carbons} C, {hydrogens} H", facet.cell);
        }
    }
}
