//! Workpieces: regular hexagonal prisms of diamond with atomically flat, hydrogen-terminated
//! C(111) top and bottom faces and C(110):H sides.
//!
//! Every surface atom of this shape has exactly one dangling bond, except along the edges, so it
//! needs no reconstruction. A cuboid would have to expose {112} or {100} faces, which do.

use std::f64::consts::FRAC_PI_3;

use glam::{DVec2, DVec3};

use super::lattice::{BILAYER, Carve};
use crate::structure::{Motion, Role, Structure};

/// Prism `2 apothem` Å across opposite sides and `bilayers` (111) bilayers thick, whose uppermost
/// carbon layer lies at `z = 0` and has an atom at the origin.
fn prism(apothem: f64, bilayers: usize) -> Structure {
    let depth = (bilayers as f64 - 0.5) * BILAYER;
    let reach = 1.2 * apothem + depth;
    let normals: [DVec2; 3] = std::array::from_fn(|k| DVec2::from_angle(k as f64 * FRAC_PI_3));
    Carve::new(reach, |p| {
        (-depth..0.1).contains(&p.z) && normals.iter().all(|n| p.truncate().dot(*n).abs() < apothem)
    })
    .passivated(Role::Workpiece)
}

/// C(111):H slab whose lowest bilayer, with its hydrogens, is anchored.
pub fn slab(apothem: f64, bilayers: usize) -> Structure {
    let mut slab = prism(apothem, bilayers);
    let anchored_below = -(bilayers as f64 - 1.0) * BILAYER + 0.1;
    for atom in &mut slab.atoms {
        if atom.position.z < anchored_below {
            atom.role = Role::Anchor;
            atom.motion = Motion::Fixed;
        }
    }
    slab
}

/// Free-standing brick of diamond centred on the origin, `long` × `wide` Å and `bilayers` high. Top and bottom are
/// C(111):H and the long sides C(112):H, on which hydrogens stand close together; the ends are C(110):H.
pub fn brick(long: f64, wide: f64, bilayers: usize) -> Structure {
    let depth = (bilayers as f64 - 0.5) * BILAYER;
    let mut brick = Carve::new(0.6 * long.hypot(wide) + depth, |p| {
        (-depth..0.1).contains(&p.z) && p.x.abs() < 0.5 * long && p.y.abs() < 0.5 * wide
    })
    .passivated(Role::Workpiece);
    let centre = brick.positions().iter().sum::<DVec3>() / brick.atoms.len() as f64;
    brick.translate(-centre);
    brick
}

/// Free-standing diamond block centred on the origin, with C(111):H top and bottom faces.
pub fn block(apothem: f64, bilayers: usize) -> Structure {
    let mut block = prism(apothem, bilayers);
    let centre = block.positions().iter().sum::<DVec3>() / block.atoms.len() as f64;
    block.translate(-centre);
    block
}
