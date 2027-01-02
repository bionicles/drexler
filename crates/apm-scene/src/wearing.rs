//! The corner of a block that burns away in the oven, atom by atom: a simulation of its own, see [`apm_md::wear`]. It is
//! worked out anew whenever a library is loaded, which takes less time than reading it would.

use apm_geom::{Atom, Paint};
use apm_md::{
    build::Carve,
    wear::{Wear, wear},
};
use glam::{DVec3, Vec3};

/// How much of the block is followed atom by atom, from its upper corner at the front: along *x* to the left, down, and to
/// the back, nm.
pub const SIZE: Vec3 = apm_geom::mesh::SAMPLE;
/// So many atoms leave while we watch.
pub const LEAVE: usize = 9000;
/// From a carbon atom to an oxygen that it holds by one bond, or by two, nm.
const OXYGEN: [f32; 2] = [0.143, 0.121];
/// Oxygen uses a single bond or fills two vacancies with a double bond.
fn oxygen_order(vacancies: usize) -> usize {
    vacancies.min(2)
}

/// Room for the atoms that can be seen at one time.
const ROOM: usize = 31_000;

/// The corner and how it wears away.
#[derive(Clone, Debug, Default)]
pub struct Wearing(Wear);

/// How far below each of the three faces a place in the crystal is, nm. The middle of the piece is the crystal's origin.
fn below(p: DVec3) -> Vec3 {
    0.5 * SIZE - turned(p)
}

/// From the crystal's axes, in ångström, to the scene's, in nanometres: *x* along [001], *y* along [110], *z* along [1̄10], as
/// in [`apm_geom::facet`].
fn turned(p: DVec3) -> Vec3 {
    let half = 0.5f64.sqrt();
    0.1 * DVec3::new(p.z, half * (p.x + p.y), half * (p.y - p.x)).as_vec3()
}

/// The same, from the corner of the block.
fn place(p: DVec3) -> Vec3 {
    -below(p)
}

impl Wearing {
    /// Works it out.
    pub fn simulated() -> Self {
        /// Near the cut, atoms are missing that would hang by one bond. They count as there.
        const NEAR: f32 = 0.3;
        let reach = 10.0 * f64::from(0.5 * SIZE.length());
        let piece = Carve::rough(reach, |p| {
            let below = below(p);
            below.min_element() > 0.0 && below.cmplt(SIZE).all()
        });
        Self(wear(
            &piece,
            |p| below(p).cmpge(SIZE - NEAR).any(),
            LEAVE,
            1,
            apm_core::units::thermal_energy(apm_core::recycle::OVEN) / apm_core::units::EV,
        ))
    }

    /// The atoms that can be seen when so much of the time is over, 0–1, nm from the corner of the block: always [`ROOM`], of
    /// which those that are not needed are all in one place inside. The carbon has the block's `paint`.
    pub fn atoms(&self, over: f32, paint: Paint) -> Vec<Atom> {
        let mut atoms = vec![];
        for atom in self.0.atoms.iter().filter(|atom| atom.gone > over) {
            let at = place(atom.position);
            let bare = atom.bonds.iter().filter(|(_, gone)| *gone <= over);
            let ways: Vec<Vec3> = bare.map(|(towards, _)| (place(*towards) - at).normalize_or_zero()).collect();
            // Oxygen uses up to two free bonds. A carbonyl leaves no surface dimer.
            if ways.is_empty() {
                // Show the next layers of the same crystal through the steps.
                if at.max_element() > -0.78 {
                    atoms.push(Atom::new(at, paint));
                }
            } else {
                let up = ways.iter().sum::<Vec3>().normalize_or(Vec3::Y);
                let far = OXYGEN[oxygen_order(ways.len()) - 1];
                atoms.extend([Atom::new(at, paint), Atom::covers(at + far * up, Paint::Oxygen, paint)]);
            }
        }
        debug_assert!(atoms.len() < ROOM, "{} atoms to be seen", atoms.len());
        atoms.resize(ROOM, Atom::new(-0.5 * SIZE, paint));
        atoms
    }

    /// Nothing yet, but room for all of it.
    pub fn room() -> Vec<Atom> {
        vec![Atom::new(Vec3::ZERO, Paint::Carbon); ROOM]
    }

    /// The atoms that have left during the last `span` of the time, and how long ago, as a share of that: numbers, and places
    /// in nm from the corner.
    pub fn leaving(&self, over: f32, span: f32) -> impl Iterator<Item = (u32, Vec3, f32)> + '_ {
        let count = self.0.leaving.len();
        let passed = |over: f32| ((over * count as f32).ceil().max(0.0) as usize).min(count);
        (passed(over - span)..passed(over)).map(move |number| {
            let atom = &self.0.atoms[self.0.leaving[number]];
            (number as u32, place(atom.position), ((over - atom.gone) / span).clamp(0.0, 1.0))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_always_room_for_what_can_be_seen() {
        let wearing = Wearing::simulated();
        for step in 0..=20 {
            let atoms = wearing.atoms(step as f32 / 20.0, Paint::Block);
            let hidden = atoms.iter().rev().take_while(|atom| **atom == atoms[ROOM - 1]).count();
            assert!(atoms.len() == ROOM && hidden > 100, "{} of {ROOM}", ROOM - hidden);
        }
    }

    /// Nothing sticks out of the block, and what is cut from it is still whole in the end.
    #[test]
    fn oxidation_advances_from_exposed_faces_into_the_block() {
        let wearing = Wearing::simulated();
        let highest = |over: f32| {
            let atoms = wearing.atoms(over, Paint::Block);
            atoms.iter().map(|atom| Vec3::from(atom.position).max_element()).fold(f32::MIN, f32::max)
        };
        assert!(highest(0.0) < OXYGEN[0] && highest(1.0) < OXYGEN[0]);
        let gone: Vec<Vec3> = wearing.leaving(1.0, 1.0).map(|(_, at, _)| -at).collect();
        assert_eq!(gone.len(), LEAVE);
        // Those next to the rest of the block may go, but hardly any does before the corner is gone.
        assert!(gone.iter().all(|below| below.cmplt(SIZE).all()));
        let at_the_cut = gone.iter().filter(|below| below.cmpgt(SIZE - 0.3).any()).count();
        assert!(at_the_cut < LEAVE / 20, "{at_the_cut} atoms went from the cut");
        // A carbon on a flat (100) face can have the same two neighbours as an edge atom.
        // Depth is distance to the nearest free face, regardless of distance to the corner.
        let depth =
            |atoms: &[Vec3]| atoms.iter().map(|below| below.min_element()).sum::<f32>() / atoms.len() as f32;
        let (first, last) = (depth(&gone[..LEAVE / 3]), depth(&gone[LEAVE * 2 / 3..]));
        assert!(first < last, "mean depth {first} to {last} nm");
        for atom in wearing.0.atoms.iter().filter(|a| a.gone.is_finite()) {
            let carbon = atom.bonds.iter().filter(|(_, time)| *time > atom.gone).count();
            assert!(carbon < 4);
            let oxygen = oxygen_order(4 - carbon);
            assert!(carbon + oxygen <= 4);
        }
    }

    #[test]
    fn the_cut_is_hidden_behind_live_layers() {
        let wearing = Wearing::simulated();
        for over in [0., 0.5, 1.] {
            let mut buried = 0;
            let atoms = wearing.atoms(over, Paint::Block);
            for a in &atoms {
                let p = Vec3::from(a.position);
                if p == -0.5 * SIZE {
                    continue;
                }
                if a.look[0] == Paint::Block as u8 {
                    assert!(p.max_element() < 0. && p.cmpgt(-SIZE).all());
                    buried += usize::from(p.max_element() < -0.52);
                }
            }
            assert!(buried > 100);
        }
    }

    /// As many atoms leave in any stretch of time as in any other of that length.
    #[test]
    fn atoms_leave_at_an_even_pace() {
        let wearing = Wearing::simulated();
        for step in 1..10 {
            let count = wearing.leaving(step as f32 / 10.0, 0.1).count();
            assert!(count.abs_diff(LEAVE / 10) <= 1, "{count}");
        }
    }
}
