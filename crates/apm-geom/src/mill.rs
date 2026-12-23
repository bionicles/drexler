//! Parts of the molecular mill, in nanometres. Shapes describe where atom *centres* may be, so gaps are
//! wider than they look by about an atom's radius on each side.

use glam::{Vec2, Vec3};

use crate::{
    crystal::Atom,
    palette::Paint,
    shape::{Aabb, Shape},
};

/// Sorting rotor: radius of the ring that pocket centres sit on.
pub const ROTOR: f32 = 4.2;
/// Pockets around a sorting rotor.
pub const POCKETS: usize = 12;
/// Distance between cups on the conveyor.
pub const PITCH: f32 = 2.0;
/// Radius of the pulley that turns the conveyor, to the cups' hinge line.
pub const PULLEY: f32 = 2.6;
/// Height of a cup's binding site above the hinge line.
pub const SITE: f32 = 0.62;
/// Tips on the activation wheel. Their spacing at the working radius matches the cups.
pub const TIPS: usize = 10;

/// Working radius of the activation wheel, where its tips meet the cups.
pub fn tip_radius() -> f32 {
    TIPS as f32 * PITCH / std::f32::consts::TAU
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Sorting rotor, axis along z: a spoked wheel with binding pockets around its rim.
pub fn rotor() -> Vec<(Shape, Paint)> {
    let disc = Shape::rod(Vec3::Z, ROTOR + 0.05, 0.85, 0.12);
    let pocket = Shape::rod(Vec3::Z, 0.36, 2.0, 0.0).at(Vec3::X * (ROTOR + 0.03)).around(Vec3::Z, POCKETS);
    let window = Shape::rod(Vec3::Z, 0.78, 2.0, 0.0).at(Vec3::X * 2.35).around(Vec3::Z, 6);
    let recess = Shape::rod(Vec3::Z, 3.35, 0.35, 0.0);
    let recess = Shape::union([recess.clone().at(Vec3::Z * 0.95), recess.at(Vec3::NEG_Z * 0.95)]);
    let hub = Shape::rod(Vec3::Z, 1.05, 0.95, 0.1);
    let bore = Shape::rod(Vec3::Z, 0.62, 3.0, 0.0);
    let wheel = disc.minus(recess).melt(hub, 0.1).minus(Shape::union([pocket, window, bore]));
    vec![(wheel, Paint::Coral)]
}

/// Fixed shaft that a rotor turns on.
pub fn axle() -> Vec<(Shape, Paint)> {
    let shaft = Shape::rod(Vec3::Z, 0.38, 1.7, 0.08);
    let cap = Shape::rod(Vec3::Z, 0.80, 0.22, 0.08).at(Vec3::Z * 1.35);
    vec![(Shape::union([shaft, cap]), Paint::Mustard)]
}

/// Height of one mill. They are stacked, so its walls end where the next one's begin.
pub const STOREY: f32 = 17.2;

/// The wall between two chambers, with a round opening that the rotor nearly fills. Origin: rotor centre.
pub fn wall() -> Vec<(Shape, Paint)> {
    let half = 0.5 * STOREY;
    let slab = Shape::span(v(-1.5, -half, -1.25), v(1.5, half, 1.05), 0.15);
    let rib = |y: f32| Shape::span(v(-2.0, y - 0.35, -1.25), v(2.0, y + 0.35, 1.3), 0.15);
    let back = Shape::span(v(-1.5, -half, -1.95), v(1.5, half, -1.35), 0.1);
    let opening = Shape::rod(Vec3::Z, ROTOR + 0.42, 1.32, 0.0);
    let wall = Shape::union([slab, rib(1.7 - half), rib(half - 1.7), back]).minus(opening);
    vec![(wall, Paint::Ivory)]
}

/// One link of the conveyor: a cup with a shaped binding site. Origin: hinge line, y pointing outwards.
pub fn cup() -> Vec<(Shape, Paint)> {
    let body = Shape::span(v(-0.78, -0.20, -0.80), v(0.78, 0.80, 0.80), 0.12);
    // Snug around a molecule lying along the belt.
    let site = Shape::limb(v(-0.17, SITE, 0.0), v(0.17, SITE, 0.0), 0.37, 0.37);
    let mouth = Shape::span(v(-0.46, SITE, -0.32), v(0.46, 1.2, 0.32), 0.0);
    let hinge = Shape::rod(Vec3::Z, 0.26, 0.95, 0.05);
    vec![
        (body.minus(Shape::union([site, mouth])), Paint::Ivory),
        (hinge.at(Vec3::X * 0.5 * PITCH), Paint::Mustard),
    ]
}

/// One stretch of the rail under the conveyor, [`PITCH`] long.
pub fn rail() -> Vec<(Shape, Paint)> {
    let beam = Shape::span(v(-1.0, -1.05, -0.9), v(1.0, -0.62, 0.9), 0.0);
    let web = Shape::span(v(-0.3, -1.75, -0.55), v(0.3, -1.0, 0.55), 0.0);
    vec![(Shape::union([beam, web]), Paint::Slate)]
}

/// Pulley, axis along z.
pub fn pulley() -> Vec<(Shape, Paint)> {
    let rim = Shape::rod(Vec3::Z, PULLEY - 0.50, 0.75, 0.1);
    let window = Shape::rod(Vec3::Z, 0.42, 2.0, 0.0).at(Vec3::X * 1.25).around(Vec3::Z, 5);
    let bore = Shape::rod(Vec3::Z, 0.45, 2.0, 0.0);
    vec![(rim.minus(Shape::union([window, bore])), Paint::Tool)]
}

/// Activation wheel, axis along z: tapered tool tips that each do one chemical step.
pub fn wheel() -> Vec<(Shape, Paint)> {
    let reach = tip_radius();
    let base = reach - 1.40;
    let disc = Shape::rod(Vec3::Z, base, 0.75, 0.1);
    let window = Shape::rod(Vec3::Z, 0.30, 2.0, 0.0).at(Vec3::X * 1.02).around(Vec3::Z, 5);
    let bore = Shape::rod(Vec3::Z, 0.40, 2.0, 0.0);
    let holder = Shape::limb(Vec3::X * base, Vec3::X * (base + 0.42), 0.46, 0.38).around(Vec3::Z, TIPS);
    let tip = Shape::limb(Vec3::X * (base + 0.40), Vec3::X * (reach - 0.52), 0.34, 0.20).around(Vec3::Z, TIPS);
    vec![(disc.minus(Shape::union([window, bore])), Paint::Coral), (holder, Paint::Mustard), (tip, Paint::Tool)]
}

/// Side of a [`panel`], nm: ten unit cells, so that panels join without a seam.
pub const PANEL: f32 = 10.0 * crate::crystal::DIAMOND;

/// One tile of the housing behind everything, facing +z. Only the front of it is ever seen.
pub fn panel() -> Vec<(Shape, Paint)> {
    // Neighbours overlap a little. Their lattices coincide, so shared atoms fall exactly on each other.
    let half = 0.5 * PANEL + 0.25;
    // Three layers of atoms: with fewer, none would have enough bonds to stay.
    vec![(Shape::span(v(-half, -half, -0.30), v(half, half, 0.0), 0.0), Paint::Slate)]
}

/// A cube of diamond `side` nm wide: one building block, with every surface capped.
pub fn nanoblock(half: Vec3) -> Vec<(Shape, Paint)> {
    let bounds = Aabb::centered(Vec3::ZERO, half);
    // Bevelled edges, so that blocks read as separate even when packed tight.
    let bevel = Shape::new(bounds, move |p| {
        let q = p.abs() - half;
        let cut = |a: Vec2| (a.x + a.y) * std::f32::consts::FRAC_1_SQRT_2 + 0.10;
        q.max_element().max(cut(Vec2::new(q.x, q.y))).max(cut(Vec2::new(q.y, q.z))).max(cut(Vec2::new(q.x, q.z)))
    });
    vec![(bevel, Paint::Ivory)]
}

/// Small molecules, centred on the origin with their long axis along x. Bond lengths from experiment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Molecule {
    /// C₂H₂, the feedstock.
    Acetylene,
    /// C₂: acetylene after its hydrogens have been pulled off, bound to a tool or cup.
    Dimer,
    /// The two hydrogens that were pulled off.
    Hydrogens,
    /// CO₂.
    CarbonDioxide,
    /// N₂.
    Nitrogen,
    /// H₂O.
    Water,
}

impl Molecule {
    /// Atoms of the molecule, nm.
    pub fn atoms(self) -> Vec<Atom> {
        let at = |x: f32, y: f32, paint| Atom::new(v(x, y, 0.0), paint);
        let pair = |x: f32, paint| [at(-x, 0.0, paint), at(x, 0.0, paint)];
        match self {
            Self::Acetylene => [pair(0.0601, Paint::Carbon), pair(0.1664, Paint::Hydrogen)].concat(),
            Self::Dimer => pair(0.0625, Paint::Carbon).to_vec(),
            Self::Hydrogens => pair(0.1664, Paint::Hydrogen).to_vec(),
            Self::CarbonDioxide => {
                [vec![at(0.0, 0.0, Paint::Carbon)], pair(0.1163, Paint::Oxygen).to_vec()].concat()
            }
            Self::Nitrogen => pair(0.0549, Paint::Nitrogen).to_vec(),
            Self::Water => vec![
                at(0.0, 0.0065, Paint::Oxygen),
                at(-0.0757, -0.0521, Paint::Hydrogen),
                at(0.0757, -0.0521, Paint::Hydrogen),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_survives_carving() {
        for part in [rotor, axle, wall, cup, rail, pulley, wheel, panel] {
            for (shape, paint) in part() {
                assert!(crate::crystal::carve(&shape, paint).len() > 100, "{paint:?} part has nearly no atoms");
            }
        }
    }

    #[test]
    fn acetylene_has_textbook_bond_lengths() {
        let atoms = Molecule::Acetylene.atoms();
        let distance = |a: usize, b: usize| Vec3::from(atoms[a].position).distance(atoms[b].position.into());
        assert!((distance(0, 1) - 0.1203).abs() < 5e-4);
        assert!((distance(1, 3) - 0.1063).abs() < 5e-4);
    }

    #[test]
    fn binding_sites_leave_room_for_acetylene_but_hold_it_close() {
        for (parts, place, along) in [(cup(), Vec3::Y * SITE, Vec3::X), (rotor(), Vec3::X * ROTOR, Vec3::Z)] {
            let atoms = crate::crystal::carve(&parts[0].0, parts[0].1);
            for guest in Molecule::Acetylene.atoms() {
                let p = place + along * guest.position[0];
                let nearest = atoms.iter().map(|a| p.distance(a.position.into())).fold(f32::MAX, f32::min);
                assert!((0.16..0.45).contains(&nearest), "nearest wall atom at {nearest} nm");
            }
        }
    }
}
