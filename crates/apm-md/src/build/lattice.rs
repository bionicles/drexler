//! Hydrogen-passivated pieces of diamond, carved with the [111] axis along +z.

use std::collections::{BTreeMap, BTreeSet};

use glam::DVec3;

use crate::element::Element;
use crate::structure::{Atom, Role, Structure};

/// Cubic lattice constant of diamond at the energy minimum of the full potential, Å.
pub const LATTICE_CONSTANT: f64 = 3.557;

/// Spacing of the (111) bilayers, `a/√3`, Å.
pub const BILAYER: f64 = LATTICE_CONSTANT * 0.577_350_269_189_625_8;

/// Length of a C–C bond, `a √3/4`, Å.
pub(super) const CC_BOND: f64 = 0.75 * BILAYER;

/// Length of a relaxed C–H bond, Å.
pub(super) const CH_BOND: f64 = 1.09;

/// A lattice site in units of a quarter of the cubic lattice constant.
type Site = [i32; 3];

/// Bond directions from a site of the first sublattice; those of the second are opposite.
const TETRAHEDRON: [Site; 4] = [[1, 1, 1], [1, -1, -1], [-1, 1, -1], [-1, -1, 1]];

fn neighbours(site: Site) -> [Site; 4] {
    // Sites of the first sublattice have even coordinates.
    let sign = if site[0].rem_euclid(2) == 0 { 1 } else { -1 };
    TETRAHEDRON.map(|d| std::array::from_fn(|axis| site[axis] + sign * d[axis]))
}

fn is_site([x, y, z]: Site) -> bool {
    let even = |x: i32, y: i32, z: i32| {
        x.rem_euclid(2) == 0 && y.rem_euclid(2) == 0 && z.rem_euclid(2) == 0 && (x + y + z).rem_euclid(4) == 0
    };
    even(x, y, z) || even(x - 1, y - 1, z - 1)
}

/// Cartesian position with x ∥ [1̄10], y ∥ [1̄1̄2] and z ∥ [111].
fn cartesian(site: Site) -> DVec3 {
    let [x, y, z] = site.map(|c| f64::from(c) * LATTICE_CONSTANT / 4.0);
    DVec3::new((y - x) / 2f64.sqrt(), (2.0 * z - x - y) / 6f64.sqrt(), (x + y + z) / 3f64.sqrt())
}

/// Whether a carbon atom of perfect diamond belongs at `position`, in the axes of [`cartesian`].
#[cfg(test)]
pub(super) fn belongs(position: DVec3) -> bool {
    let DVec3 { x, y, z } = position * 4.0 / LATTICE_CONSTANT;
    let (x, y, z) = (x / 2f64.sqrt(), y / 6f64.sqrt(), z / 3f64.sqrt());
    let site = [z - y - x, z - y + x, z + 2.0 * y].map(|c| c.round() as i32);
    is_site(site) && cartesian(site).distance(position) < 1e-6
}

/// The carbon skeleton of a passivated piece of diamond.
///
/// The origin is a lattice site whose fourth bond points along +z, the kind of site that carries
/// the hydrogen on a C(111):H surface.
#[derive(Clone, Debug)]
pub struct Carve {
    sites: BTreeSet<Site>,
}

/// A carbon atom in a piece of diamond.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    /// Where it is, Å.
    pub position: DVec3,
    /// Where its four neighbours are or would be, and their numbers if they are there.
    pub bonds: [(DVec3, Option<usize>); 4],
}

impl Carve {
    /// Keeps the lattice sites within `reach` Å of the origin that satisfy `inside`, then repairs
    /// the surface: carbons with fewer than two carbon neighbours are dropped and vacancies that
    /// two or more carbons point at are filled, so that every dangling bond has room for one
    /// hydrogen.
    pub fn new(reach: f64, inside: impl Fn(DVec3) -> bool) -> Self {
        let mut carve = Self::rough(reach, inside);
        carve.repair();
        carve
    }

    /// The same without repairing the surface, which would grow flat faces: only what hangs by less than two bonds is
    /// dropped.
    pub fn rough(reach: f64, inside: impl Fn(DVec3) -> bool) -> Self {
        let n = (4.0 * reach / LATTICE_CONSTANT).ceil() as i32;
        let mut sites = BTreeSet::new();
        for x in -n..=n {
            for y in -n..=n {
                for z in -n..=n {
                    let site = [x, y, z];
                    if is_site(site) && inside(cartesian(site)) {
                        sites.insert(site);
                    }
                }
            }
        }
        let mut carve = Self { sites };
        while carve.drop_sparse() {}
        carve
    }

    /// Drops all carbons with fewer than two neighbours. Whether there were any.
    fn drop_sparse(&mut self) -> bool {
        let sparse: Vec<Site> = self.sites.iter().copied().filter(|&s| self.occupied_neighbours(s) < 2).collect();
        for site in &sparse {
            self.sites.remove(site);
        }
        !sparse.is_empty()
    }

    fn occupied_neighbours(&self, site: Site) -> usize {
        neighbours(site).iter().filter(|n| self.sites.contains(*n)).count()
    }

    fn repair(&mut self) {
        loop {
            let was_sparse = self.drop_sparse();
            let contested: BTreeSet<Site> = self
                .sites
                .iter()
                .flat_map(|&s| neighbours(s))
                .filter(|&s| !self.sites.contains(&s) && self.occupied_neighbours(s) >= 2)
                .collect();
            if !was_sparse && contested.is_empty() {
                return;
            }
            self.sites.extend(contested);
        }
    }

    /// The carbon atoms and who is bonded to whom.
    pub fn network(&self) -> Vec<Node> {
        let numbers: BTreeMap<Site, usize> = self.sites.iter().copied().zip(0..).collect();
        let bonds = |site: Site| neighbours(site).map(|n| (cartesian(n), numbers.get(&n).copied()));
        self.sites.iter().map(|&site| Node { position: cartesian(site), bonds: bonds(site) }).collect()
    }

    /// Emits the atoms: carbons first, then one hydrogen for every dangling bond.
    pub fn passivated(&self, role: Role) -> Structure {
        let mut atoms: Vec<Atom> =
            self.sites.iter().map(|&s| Atom::at_rest(Element::C, role, cartesian(s))).collect();
        for &site in &self.sites {
            for vacancy in neighbours(site) {
                if !self.sites.contains(&vacancy) {
                    let (from, towards) = (cartesian(site), cartesian(vacancy));
                    let position = from + (towards - from).normalize() * CH_BOND;
                    atoms.push(Atom::at_rest(Element::H, role, position));
                }
            }
        }
        Structure { atoms }
    }
}

/// `cells³` cubic unit cells of bulk diamond and the edge length of their periodic box.
pub fn periodic_diamond(cells: usize, lattice_constant: f64) -> (Vec<DVec3>, DVec3) {
    let n = 4 * cells as i32;
    let mut positions = Vec::with_capacity(8 * cells.pow(3));
    for x in 0..n {
        for y in 0..n {
            for z in 0..n {
                if is_site([x, y, z]) {
                    let corner = DVec3::new(x.into(), y.into(), z.into());
                    positions.push(corner * lattice_constant / 4.0);
                }
            }
        }
    }
    (positions, DVec3::splat(cells as f64 * lattice_constant))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_bond_points_up_and_bonds_have_diamond_length() {
        let site = [0, 0, 0];
        let up = cartesian(neighbours(site)[0]);
        assert!((up - DVec3::new(0.0, 0.0, CC_BOND)).length() < 1e-12);
    }

    #[test]
    fn passivation_leaves_no_crowded_hydrogens() {
        let carve = Carve::new(12.0, |p| p.z.abs() < 5.0 && p.truncate().abs().max_element() < 7.0);
        let atoms = carve.passivated(Role::Workpiece).atoms;
        for (i, a) in atoms.iter().enumerate() {
            for b in &atoms[..i] {
                assert!(a.position.distance(b.position) > 1.05);
            }
        }
    }
}
