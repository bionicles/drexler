//! Things cut from one crystal of diamond, with hydrogen on every surface, on the grid of a mill (`apm_geom::latch`): *x* is
//! [001], and *y* and *z* are both ⟨110⟩.

use std::collections::{BTreeMap, BTreeSet};

use glam::DVec3;

use crate::{
    element::Element,
    structure::{Atom, Role},
};

/// Edge of diamond's cube, Å.
pub const CUBE: f64 = 3.567;
/// Thickness of a layer across ⟨110⟩, Å. Pairs in a row of atoms are two of these apart.
pub const LAYER: f64 = CUBE * 0.353_553_390_6;
/// From a carbon atom to its hydrogen, Å.
const CAP: f64 = 1.09;
/// A place on the grid: quarters of a cube across the slot, and layers along it and upwards.
pub type Site = [i32; 3];

/// Where a site is, Å.
pub fn at([x, y, z]: Site) -> DVec3 {
    DVec3::new(0.25 * CUBE * f64::from(x), LAYER * f64::from(y), LAYER * f64::from(z))
}

/// Where the four neighbours of a site are, or none if diamond has no atom there.
fn neighbours([x, y, z]: Site) -> Option<[Site; 4]> {
    let kind = x.rem_euclid(4);
    if [y, z].map(|n| n.rem_euclid(2) == 1) != [kind > 1, matches!(kind, 1 | 2)] {
        return None;
    }
    // Within a row on one side, and to the rows of the layers before and after it on the other.
    let beside = |to: i32, is_row: bool| {
        [-1, 1].map(|step| if is_row { [x + to, y, z + step] } else { [x + to, y + step, z] })
    };
    let [[a, b], [c, d]] = [beside(1, kind % 2 == 0), beside(-1, kind % 2 == 1)];
    Some([a, b, c, d])
}

/// Diamond wherever `inside` says so: places are cubes across the slot, from the middle of a row, and layers along it and
/// upwards. On the sides, two neighbours in a row bond to each other, and keep one hydrogen each. Nothing is further from the
/// middle than `out` cubes across the slot.
pub fn carve(role: Role, out: f64, inside: impl Fn(f64, i32, i32) -> bool) -> Vec<Atom> {
    const REACH: i32 = 90;
    let is_there = |&[x, y, z]: &Site| inside(0.25 * f64::from(x) - 0.125, y, z);
    let wide = 4 * out as i32 + 1;
    let all =
        (-wide..=wide).flat_map(|x| (-REACH..=REACH).flat_map(move |y| (-REACH..=REACH).map(move |z| [x, y, z])));
    let mut sites: BTreeSet<Site> = all.filter(|site| is_there(site) && neighbours(*site).is_some()).collect();
    let around = |site: Site| neighbours(site).expect("it is a site");
    // What hangs by one bond would not stay.
    loop {
        let loose = |site: &Site| around(*site).iter().filter(|n| sites.contains(*n)).count() < 2;
        let loose: Vec<Site> = sites.iter().copied().filter(loose).collect();
        if loose.is_empty() {
            break;
        }
        loose.iter().for_each(|site| assert!(sites.remove(site)));
    }
    // Atoms on the sides, whose two open bonds are in their row, pair up.
    let mut partner: BTreeMap<Site, Site> = BTreeMap::new();
    for &site in &sites {
        let open: Vec<Site> = around(site).into_iter().filter(|n| !sites.contains(n)).collect();
        let [a, b] = open[..] else { continue };
        if a[0] != b[0] || partner.contains_key(&site) {
            continue;
        }
        let next = [0, 1, 2].map(|n| site[n] + b[n] - a[n]);
        let is_alike = sites.contains(&next) && around(next).iter().filter(|n| !sites.contains(*n)).count() == 2;
        if is_alike && !partner.contains_key(&next) {
            partner.extend([(site, next), (next, site)]);
        }
    }
    let place = |site: Site| match partner.get(&site) {
        Some(&other) => at(site) + (at(other) - at(site)) * 0.18,
        None => at(site),
    };
    let mut atoms = vec![];
    for &site in &sites {
        let here = place(site);
        let mut add = |element, position| atoms.push(Atom::at_rest(element, role, position));
        add(Element::C, here);
        let bonds: Vec<Site> = around(site).into_iter().collect();
        if let Some(&other) = partner.get(&site) {
            let kept = bonds.iter().filter(|n| sites.contains(*n)).map(|n| place(*n)).chain([place(other)]);
            let away: DVec3 = kept.map(|other| (here - other).normalize()).sum();
            add(Element::H, here + away.normalize() * CAP);
        } else {
            for open in bonds.into_iter().filter(|n| !sites.contains(n)) {
                add(Element::H, here + (at(open) - at(site)).normalize() * CAP);
            }
        }
    }
    atoms
}
