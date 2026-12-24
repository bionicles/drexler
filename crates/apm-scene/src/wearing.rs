//! The last piece of a block, from ten nanometres down to the crumb whose end was recorded: a simulation of its own, see
//! [`apm_md::wear`]. It is worked out anew whenever a library is loaded, which takes less time than reading it would.

use apm_geom::{Atom, Paint};
use apm_md::{
    build::{Carve, block},
    element::Element,
    structure::Role,
    traj::Trajectory,
    wear::{Leaving, Wear, wear},
};
use glam::{DAffine3, DMat3, DQuat, DVec3, Vec3};

use crate::library::{CAP, capped, upright};

/// Half the size of the piece, nm: that of a block from a mill, a third as large.
pub const HALF: Vec3 = Vec3::new(4.7, 2.42, 2.17);
/// How square it is still: where |x|ⁿ + |y|ⁿ + |z|ⁿ is less than 1, there is something. 2 would be an ellipsoid.
pub const SQUARE: f32 = 4.0;
/// What share of the length of a block from a mill that is.
pub const SHARE: f32 = 0.33;
/// Room for the atoms that can be seen at one time.
const ROOM: usize = 14_000;
/// The crumb of the recording: half its width, Å, and its layers.
const CRUMB: (f64, usize) = (5.6, 5);

/// The piece and how it wears away.
#[derive(Clone, Debug, Default)]
pub struct Wearing {
    course: Wear,
    /// The atoms that the recording begins with: where they are, nm, what they are, and when they come to light.
    core: Vec<(Vec3, Paint, f32)>,
}

impl Wearing {
    /// The piece around the crumb with which a `run` begins.
    pub fn around(run: &Trajectory) -> Self {
        let place = |p: &[f32; 3]| Vec3::from(*p).as_dvec3();
        let crumb: Vec<(DVec3, Element)> = (run.frame(0).iter().map(place))
            .zip(run.elements.iter().copied())
            .zip(&run.roles)
            .filter(|(_, role)| **role != Role::Payload)
            .map(|(atom, _)| atom)
            .collect();
        let carbon = |atom: &&(DVec3, Element)| atom.1 == Element::C;
        // How the lattice lies: the crumb was cut from it, and has drifted and turned a little since.
        let cut = block(CRUMB.0, CRUMB.1);
        let sites: Vec<DVec3> =
            cut.atoms.iter().filter(|atom| atom.element == Element::C).map(|atom| atom.position).collect();
        let lies = settle(&sites, crumb.iter().filter(carbon).map(|(p, _)| *p));
        // One of the uppermost carbon atoms, the one nearest to the axis, was at the origin of the lattice.
        let height = sites.iter().map(|p| p.z).fold(f64::NEG_INFINITY, f64::max);
        let top = sites.iter().filter(|p| height - p.z < 0.1).map(|p| p.with_z(0.0));
        let origin = top.min_by(by_length).unwrap_or_default().with_z(height);
        let settled = |p: DVec3| lies.transform_point3(p + origin);
        let inside = |p: DVec3| {
            let p = upright(settled(p).as_vec3().to_array()) / HALF;
            p.abs().powf(SQUARE).element_sum() < 1.0
        };
        let piece = Carve::rough(1.25 * 10.0 * f64::from(HALF.max_element()), inside);
        let is_crumb = |p: DVec3| crumb.iter().filter(carbon).any(|(c, _)| c.distance(settled(p)) < 0.6);
        let mut course = wear(&piece, is_crumb, 1);
        for atom in &mut course.atoms {
            atom.position = settled(atom.position);
            atom.bonds.iter_mut().for_each(|(towards, _)| *towards = settled(*towards));
        }
        course.leaving.iter_mut().for_each(|molecule| molecule.from = settled(molecule.from));
        // An atom of the crumb comes to light when the last of the piece that is in its place has gone.
        let core = crumb
            .iter()
            .map(|(p, element)| {
                let over = course.atoms.iter().filter(|atom| atom.gone.is_finite());
                let last = over.filter(|atom| atom.position.distance(*p) < 1.2).map(|atom| atom.gone);
                let paint = if *element == Element::H { Paint::Hydrogen } else { Paint::Carbon };
                (upright(p.as_vec3().to_array()), paint, last.fold(-1.0, f32::max))
            })
            .collect();
        Self { course, core }
    }

    /// The atoms that can be seen when so much of the time is over, 0–1, nm from the middle: always [`ROOM`], of which
    /// those that are not needed are all in one place inside. The carbon has the block's `paint`.
    pub fn atoms(&self, over: f32, paint: Paint) -> Vec<Atom> {
        let place = |p: DVec3| upright(p.as_vec3().to_array());
        let crumb = self.core.iter().filter(|(.., from)| *from <= over);
        let mut atoms: Vec<Atom> = crumb
            .map(|&(p, kind, _)| capped(p, if kind == Paint::Hydrogen { kind } else { paint }, paint))
            .collect();
        for atom in &self.course.atoms {
            let is_bare = atom.gone > over && atom.bonds.iter().any(|(_, gone)| *gone <= over);
            if !is_bare {
                continue;
            }
            let at = place(atom.position);
            if atom.gone.is_finite() {
                atoms.push(Atom::new(at, paint));
            }
            for (towards, _) in atom.bonds.iter().filter(|(_, gone)| *gone <= over && atom.gone.is_finite()) {
                let up = (place(*towards) - at).normalize_or_zero();
                atoms.push(capped(at + CAP * up, Paint::Hydrogen, paint));
            }
        }
        debug_assert!(atoms.len() <= ROOM, "{} atoms to be seen", atoms.len());
        let hidden = atoms.first().copied().unwrap_or_else(|| Atom::new(Vec3::ZERO, Paint::Carbon));
        atoms.resize(ROOM, hidden);
        atoms
    }

    /// Nothing yet, but room for all of it.
    pub fn room() -> Vec<Atom> {
        vec![Atom::new(Vec3::ZERO, Paint::Carbon); ROOM]
    }

    /// The molecules that have left during the last `span` of the time, and how long ago, as a share of that: numbers,
    /// places in nm, and whether it is acetylene.
    pub fn leaving(&self, over: f32, span: f32) -> impl Iterator<Item = (u32, Vec3, f32, bool)> + '_ {
        let all = &self.course.leaving;
        let first = all.partition_point(|molecule| molecule.at <= over - span);
        let last = all.partition_point(|molecule| molecule.at <= over);
        all[first..last].iter().zip(first as u32..).map(move |(molecule, number): (&Leaving, u32)| {
            let from = upright(molecule.from.as_vec3().to_array());
            (number, from, (over - molecule.at) / span, molecule.is_pair)
        })
    }
}

/// How to move and turn the `sites` of a lattice so that they lie where the `atoms` are. Those that are not near any of them
/// do not count.
fn settle(sites: &[DVec3], atoms: impl Iterator<Item = DVec3> + Clone) -> DAffine3 {
    let mut lies = DAffine3::IDENTITY;
    for round in 0..40 {
        // Å. Wide at first, as nobody knows yet how far it has turned, but less than half a bond.
        let near = if round < 20 { 0.75 } else { 0.4 };
        let pairs: Vec<(DVec3, DVec3)> = atoms
            .clone()
            .filter_map(|atom| {
                let off = sites.iter().map(|site| atom - lies.transform_point3(*site)).min_by(by_length)?;
                (off.length() < near).then_some((atom - off, off))
            })
            .collect();
        let count = pairs.len().max(1) as f64;
        let middle = pairs.iter().map(|(at, _)| at).sum::<DVec3>() / count;
        let shift = pairs.iter().map(|(_, off)| off).sum::<DVec3>() / count;
        // The small turn that brings them closest.
        let (mut inertia, mut torque) = (DMat3::from_diagonal(DVec3::splat(1e-6)), DVec3::ZERO);
        for (at, off) in &pairs {
            let arm = *at - middle;
            let outer = DMat3::from_cols(arm * arm.x, arm * arm.y, arm * arm.z);
            inertia += DMat3::from_diagonal(DVec3::splat(arm.length_squared())) - outer;
            torque += arm.cross(*off - shift);
        }
        let turn = DQuat::from_scaled_axis(inertia.inverse() * torque);
        let step = DAffine3::from_translation(middle + shift)
            * DAffine3::from_quat(turn)
            * DAffine3::from_translation(-middle);
        lies = step * lies;
    }
    lies
}

fn by_length(a: &DVec3, b: &DVec3) -> std::cmp::Ordering {
    a.length_squared().total_cmp(&b.length_squared())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recorded() -> Trajectory {
        Trajectory::from_bytes(include_bytes!("../../../web/assets/md/etch.apmt")).unwrap()
    }

    #[test]
    fn the_piece_ends_as_the_crumb_that_was_recorded() {
        let run = recorded();
        let wearing = Wearing::around(&run);
        let carbons = wearing.core.iter().filter(|(_, kind, _)| *kind == Paint::Carbon).count();
        let kept = wearing.course.atoms.iter().filter(|atom| atom.gone.is_infinite()).count();
        // All but those that the burst of heat has pushed out of their places.
        assert!((carbons - kept) * 5 < carbons, "{kept} of {carbons} are where they were in the lattice");
        assert!(wearing.core.iter().all(|(.., from)| *from <= 1.0));
        // In the end, nothing else is there.
        let left = wearing.atoms(1.0, Paint::Block);
        let crumb: Vec<Vec3> = wearing.core.iter().map(|(p, ..)| *p).collect();
        assert!(left.iter().all(|atom| crumb.contains(&atom.position.into())));
    }

    #[test]
    fn there_is_always_room_for_what_can_be_seen() {
        let wearing = Wearing::around(&recorded());
        for step in 0..=40 {
            let atoms = wearing.atoms(step as f32 / 40.0, Paint::Block);
            let hidden = atoms.iter().filter(|atom| **atom == atoms[0]).count();
            assert!(atoms.len() == ROOM && hidden > 100, "{} of {ROOM}", ROOM - hidden);
        }
        assert!(wearing.leaving(0.5, 0.1).count() > 100);
    }
}
