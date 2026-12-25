//! A bare C(110) surface that repeats for ever, and the places of the layers that grow on it.
//!
//! Every layer consists of zigzag rows along *x*. The rows of one layer lie over the grooves of the one below, and each atom
//! has one bond down, one up, and two in its row. A new layer is made of pairs of neighbours in a row.

use glam::{DVec3, dvec3};

use super::lattice::{CC_BOND, CH_BOND, LATTICE_CONSTANT};
use crate::element::Element;
use crate::structure::{Atom, Motion, Role, Structure};

/// Pairs in one row of the cell. Their number is even, so that every second one can be laid first.
pub const PAIRS: usize = 6;
/// Rows in the cell.
pub const ROWS: usize = 6;
/// Atoms in one layer of the cell.
pub const LAYER: usize = 2 * PAIRS * ROWS;
/// Height of the periodic cell, Å.
const HEIGHT: f64 = 60.0;

/// Length of a pair along its row, Å.
fn step() -> f64 {
    LATTICE_CONSTANT / 2f64.sqrt()
}

/// From one layer to the next, Å.
pub fn rise() -> f64 {
    LATTICE_CONSTANT / 8f64.sqrt()
}

/// Edges of the periodic cell, Å.
pub fn edges() -> DVec3 {
    dvec3(PAIRS as f64 * step(), ROWS as f64 * LATTICE_CONSTANT, HEIGHT)
}

/// Where atom `n` of a `layer` belongs. The surface is layer 0. Atoms are counted along a row, and then row by row, so that
/// atoms 2n and 2n + 1 are a pair.
pub fn site(layer: i32, n: usize) -> DVec3 {
    let (row, along) = (n / (2 * PAIRS), n % (2 * PAIRS));
    // Each layer is shifted by half a lattice constant against the one below, and its zigzag begins on the other foot.
    let odd = layer.rem_euclid(2);
    let zigzag = if along % 2 == 0 { -1.0 } else { 1.0 } * if odd == 0 { 1.0 } else { -1.0 };
    let y = (row as f64 + 0.5 * f64::from(odd) + 0.125 * zigzag) * LATTICE_CONSTANT;
    dvec3(0.5 * along as f64 * step(), y, f64::from(layer) * rise())
}

/// The surface: so many `layers`, the lowest two of which are held, with hydrogen underneath. The first [`LAYER`] atoms are
/// those of the surface, and so on downwards.
pub fn ridges(layers: usize) -> Structure {
    let mut atoms = Vec::new();
    for depth in 0..layers {
        for n in 0..LAYER {
            let mut atom = Atom::at_rest(Element::C, Role::Workpiece, site(-(depth as i32), n));
            if depth + 2 >= layers {
                (atom.role, atom.motion) = (Role::Anchor, Motion::Fixed);
            }
            atoms.push(atom);
        }
    }
    // Straight on from the bond that is cut.
    let lowest = 1 - layers as i32;
    let edges = edges();
    for n in 0..LAYER {
        let from = site(lowest, n);
        let below = (0..LAYER).map(|m| site(lowest - 1, m)).map(|q| {
            let mut away = q - from;
            away.x -= edges.x * (away.x / edges.x).round();
            away.y -= edges.y * (away.y / edges.y).round();
            away
        });
        let bond = below.min_by(|a, b| a.length().total_cmp(&b.length())).expect("a layer has atoms");
        debug_assert!((bond.length() - CC_BOND).abs() < 1e-6);
        let mut atom = Atom::at_rest(Element::H, Role::Anchor, from + bond * CH_BOND / CC_BOND);
        atom.motion = Motion::Fixed;
        atoms.push(atom);
    }
    Structure { atoms }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::neighbor::Boundary;

    #[test]
    fn every_atom_has_its_neighbours() {
        let cell = Boundary::Periodic(edges());
        let near = |from: DVec3, layer: i32| {
            (0..LAYER)
                .filter(|&m| (cell.displacement(from, site(layer, m)).length() - CC_BOND).abs() < 1e-6)
                .count()
        };
        for layer in 0..2 {
            for n in 0..LAYER {
                let from = site(layer, n);
                assert_eq!(
                    [near(from, layer - 1), near(from, layer), near(from, layer + 1)],
                    [1, 2, 1],
                    "{layer} {n}"
                );
            }
        }
    }

    #[test]
    fn below_the_surface_every_atom_has_four_bonds() {
        let surface = ridges(5);
        let cell = Boundary::Periodic(edges());
        for (i, atom) in surface.atoms.iter().enumerate() {
            let near = |other: &&Atom| cell.displacement(atom.position, other.position).length() < 1.6;
            let count = surface.atoms.iter().filter(near).count() - 1;
            let wanted = if atom.element == Element::H { 1 } else { 4 - usize::from(i < LAYER) };
            assert_eq!(count, wanted, "{i}");
        }
    }
}
