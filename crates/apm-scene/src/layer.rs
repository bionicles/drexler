//! How a layer of diamond is added to a block: by one drum of tools after another, each of which does one thing in one
//! place of every tile.
//!
//! The order of the steps, and where every atom is after each, come from a simulation (`apm_md::scenario::layer`). It puts
//! in what each step should leave behind, and lets it settle. It does not show that a tool can do it.
//!
//! A tile is the piece of a block's top that belongs to one tool of a drum: ten rows of atoms along the belt and nine
//! across it, so that a layer takes ninety pairs of carbon atoms on every tile. Lengths are nanometres. Places are
//! measured from the corner of a tile that is furthest back, along the belt and across it, and upwards from the middles
//! of the carbon atoms at the surface.

use std::{error::Error, sync::LazyLock};

use apm_geom::{
    Paint,
    crystal::Atom,
    facet::Facet,
    mill::{PITCH, ROW},
};
use apm_md::{
    metadata::{LayerAtom, LayerStep},
    traj::Trajectory,
};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::{
    frame::{Assets, AtomsId},
    library::upright,
};

/// What a tool does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    /// It pulls off a hydrogen.
    Take,
    /// It leaves a pair of carbon atoms.
    Lay,
    /// It puts a hydrogen on.
    Give,
}

/// One meeting of a tool with a tile.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Step {
    /// What it does.
    pub deed: Deed,
    /// Where the carbon atom is that it does this to.
    pub at: Vec3,
}

/// Everything that happens to a tile until it has one more layer.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Layer {
    /// In the order in which it happens.
    pub steps: Vec<Step>,
    /// What stands on the finished layers after so many steps.
    states: Vec<Option<AtomsId>>,
    /// Which carbon at the surface has lost its hydrogen, and has nothing else yet, after so many steps.
    bare: Vec<Option<Vec2>>,
}

impl Layer {
    pub(crate) fn build(assets: &mut Assets, grown: &Grown) -> Self {
        let plan = Plan::of(grown);
        let group = |state: &State| (!state.atoms.is_empty()).then(|| assets.atoms(state.atoms.clone()));
        let states = plan.states.iter().map(group).collect();
        Self { steps: plan.steps, states, bare: plan.states.iter().map(|state| state.bare).collect() }
    }

    /// The same without the atoms, for tests.
    #[cfg(test)]
    pub(crate) fn planned() -> Self {
        let Plan { steps, states } = tests::plan();
        Self { steps, states: vec![None; states.len()], bare: vec![None; states.len()] }
    }

    /// The atoms on a tile after so many steps, if there are any.
    pub fn after(&self, steps: usize) -> Option<AtomsId> {
        self.states[steps]
    }
    /// See [`Self::bare`].
    pub fn bare(&self, steps: usize) -> Option<Vec2> {
        self.bare[steps]
    }
}

/// The recording that shows a step as it is on this surface, if there is one: the first two, on a flat face.
pub fn film(step: usize) -> Option<&'static str> {
    ["abstract", "place"].get(step).copied()
}

/// The steps alone, for tests of what follows from them.
#[cfg(test)]
pub(crate) fn steps() -> Vec<Step> {
    Layer::planned().steps
}

/// How far every layer is shifted along the belt against the one below. After three, they repeat.
pub fn shift(layers: usize) -> f32 {
    [0.0, 1.0, -1.0][layers % 3] * lean()
}

/// The upper atom of a pair is so much further along the belt than the lower.
fn lean() -> f32 {
    PITCH / 15.0
}

/// A tile at some moment.
#[derive(Clone, Default)]
struct State {
    atoms: Vec<Atom>,
    bare: Option<Vec2>,
}

/// Steps, and what there is before the first and after each of them.
struct Plan {
    steps: Vec<Step>,
    states: Vec<State>,
}

/// The simulated growth of a layer on a surface that repeats after one tile, with a frame for every state.
#[derive(Clone, Debug)]
pub struct Grown {
    /// What happens in it.
    pub about: apm_md::metadata::Layer,
    /// Where the atoms are.
    pub run: Trajectory,
}

impl Grown {
    /// From what the simulator has written.
    pub fn read(about: &[u8], run: &[u8]) -> Result<Self, Box<dyn Error>> {
        let mut about: serde_json::Value = serde_json::from_slice(about)?;
        let about = serde_json::from_value(about["layer"].take())?;
        Ok(Self { about, run: Trajectory::from_bytes(run)? })
    }

    /// The same length in the simulated diamond and in ours, whose bonds are a little longer.
    fn scale(&self) -> f32 {
        10.0 * PITCH / self.about.cell_angstrom[1] as f32
    }

    /// Where the surface carbon is that belongs to a place.
    fn surface(&self, [i, j]: [usize; 2]) -> Vec3 {
        let place = self.about.places.iter().find(|place| [place.i, place.j] == [i, j]);
        let place = place.expect("steps are at places");
        first_cap() + Vec3::new(place.x_nm as f32, 0.0, place.z_nm as f32) * self.scale()
    }

    /// Where an atom is in some frame: always next to the place it belongs to, even if the tile has repeated in between.
    fn at(&self, frame: usize, atom: usize) -> Vec3 {
        let place = self.surface(self.about.atoms[atom].place);
        let away = first_cap() + upright(self.run.frame(frame)[atom]) * self.scale() - place;
        let within = |away: f32, whole: f32| away - whole * (away / whole).round();
        place + Vec3::new(within(away.x, PITCH), away.y, within(away.z, ROW))
    }

    /// Number of the carbon of a certain kind at a place, if it is there in that frame.
    fn carbon(&self, frame: usize, kind: &str, place: [usize; 2]) -> Option<usize> {
        let is_it = |atom: &LayerAtom| {
            atom.kind == kind && atom.place == place && (atom.first..=atom.last).contains(&frame)
        };
        self.about.atoms.iter().position(is_it)
    }

    fn state(&self, frame: usize) -> State {
        let mut state = State::default();
        for (number, atom) in self.about.atoms.iter().enumerate() {
            let (is_there, of_old) = ((atom.first..=atom.last).contains(&frame), atom.first == 0);
            match atom.kind.as_str() {
                // The surface itself is drawn with the block, but for one hydrogen.
                "H" if of_old && !is_there && self.carbon(frame, "A", atom.place).is_none() => {
                    let at = self.surface(atom.place);
                    state.bare = Some(Vec2::new(at.x, at.z));
                }
                "H" if is_there && !of_old => state.atoms.push(Atom::cap(self.at(frame, number), Paint::Block)),
                "A" | "B" if is_there => state.atoms.push(Atom::new(self.at(frame, number), Paint::Block)),
                _ => {}
            }
        }
        state
    }
}

/// Where the first surface carbon is.
fn first_cap() -> Vec3 {
    let mut caps: Vec<Vec2> = TOP.atoms.iter().filter(|atom| atom.hydrogen).map(|atom| atom.at).collect();
    caps.sort_by(|a, b| a.y.total_cmp(&b.y));
    Vec3::new(caps[0].y, 0.0, caps[0].x)
}

/// The atoms on a flat top.
static TOP: LazyLock<Facet> = LazyLock::new(|| Facet::new(1));

impl Plan {
    fn of(grown: &Grown) -> Self {
        let step = |(frame, step): (usize, &LayerStep)| {
            // Carbon that is laid is not there before.
            let (deed, frame, carbon) = match step.kind.as_str() {
                "take" => (Deed::Take, frame, step.carbon.as_str()),
                "lay" => (Deed::Lay, frame + 1, "A"),
                _ => (Deed::Give, frame, step.carbon.as_str()),
            };
            let carbon = grown.carbon(frame, carbon, step.place).expect("a step is at a carbon");
            Step { deed, at: grown.at(frame, carbon) }
        };
        Self {
            steps: grown.about.steps.iter().enumerate().map(step).collect(),
            states: (0..grown.run.frame_count()).map(|frame| grown.state(frame)).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use apm_geom::mill::{LAYER, STEPS};

    use super::*;
    use crate::library::CAP;

    /// Rows of atoms in a tile, along the belt and across it.
    const PAIRS: usize = 90;

    fn grown() -> Grown {
        let run = include_bytes!("../../../web/assets/md/layer.apmt");
        Grown::read(include_bytes!("../../../web/assets/md/layer.json"), run).unwrap()
    }

    pub(super) fn plan() -> Plan {
        static GROWN: LazyLock<Grown> = LazyLock::new(grown);
        Plan::of(&GROWN)
    }

    fn is_hydrogen(atom: &Atom) -> bool {
        atom.look[0] == Paint::Hydrogen as u8
    }

    /// Distance along the belt and across it to the nearest place where the lattice, shifted by so much, has an atom.
    fn off(at: Vec3, shift: f32) -> f32 {
        let cell = TOP.cell;
        let caps = [Vec3::ZERO, Vec3::new(0.5 * cell.y, 0.0, 0.5 * cell.x)];
        let away = caps.map(|cap| {
            let away = at - first_cap() - cap - Vec3::X * shift;
            let within = |away: f32, whole: f32| away - whole * (away / whole).round();
            Vec2::new(within(away.x, cell.y), within(away.z, cell.x)).length()
        });
        away[0].min(away[1])
    }

    #[test]
    fn a_layer_takes_as_many_steps_as_there_are_drums() {
        let plan = plan();
        assert_eq!(plan.steps.len(), STEPS);
        assert_eq!(plan.states.len(), STEPS + 1);
    }

    /// Hydrogen is only borrowed: as much of it is taken as is given, and what is left is a surface like the one before.
    #[test]
    fn every_atom_of_a_layer_is_accounted_for() {
        let Plan { steps, states } = plan();
        let count = |deed: Deed| steps.iter().filter(|step| step.deed == deed).count();
        let last = states.last().expect("there are steps");
        let hydrogens = last.atoms.iter().filter(|atom| is_hydrogen(atom)).count();
        assert_eq!(count(Deed::Lay), PAIRS);
        assert_eq!(last.atoms.len() - hydrogens, 2 * PAIRS);
        assert_eq!(hydrogens, PAIRS);
        assert_eq!(count(Deed::Give), count(Deed::Take));
        assert!(last.bare.is_none() && states[0].bare.is_none() && states[0].atoms.is_empty());
    }

    /// Nothing comes or goes but what a tool brings or takes.
    #[test]
    fn a_step_changes_only_what_its_tool_does() {
        let Plan { steps, states } = plan();
        let count = |state: &State| {
            let hydrogens = state.atoms.iter().filter(|atom| is_hydrogen(atom)).count() as i32;
            (state.atoms.len() as i32 - hydrogens, hydrogens - i32::from(state.bare.is_some()))
        };
        for (number, (step, pair)) in steps.iter().zip(states.windows(2)).enumerate() {
            let [(carbon, hydrogen), (more_carbon, more_hydrogen)] = [&pair[0], &pair[1]].map(count);
            // Under a pair that is laid, the bare atom is no longer to be seen.
            let covered = i32::from(step.deed == Deed::Lay);
            let expected = match step.deed {
                Deed::Take => (0, -1),
                Deed::Lay => (2, covered),
                Deed::Give => (0, 1),
            };
            assert_eq!((more_carbon - carbon, more_hydrogen - hydrogen), expected, "step {number}: {step:?}");
        }
    }

    /// The simulated crystal lies just like the one that blocks are drawn with, and goes on where it ends.
    #[test]
    fn a_finished_layer_looks_like_the_one_below_shifted() {
        let states = plan().states;
        let mut found = 0;
        for atom in &states.last().expect("there are steps").atoms {
            let at = Vec3::from(atom.position);
            if is_hydrogen(atom) {
                assert!(off(at, shift(1)) < 0.02, "{at}");
                assert!((at.y - LAYER - CAP).abs() < 0.02, "{at}");
                found += 1;
            } else {
                assert!(off(at, 0.0).min(off(at, shift(1))) < 0.02, "{at}");
            }
        }
        assert_eq!(found, PAIRS);
        assert!((PITCH * ROW - 0.5 * PAIRS as f32 * TOP.cell.element_product()).abs() < 1e-3);
    }

    /// The upper atom of a pair stands half a place aside from the lower.
    #[test]
    fn steps_are_at_places_of_the_lattice() {
        const ASIDE: f32 = 0.15;
        for (number, step) in plan().steps.iter().enumerate() {
            let Step { at, .. } = step;
            assert!((-ASIDE..PITCH + ASIDE).contains(&at.x), "{number}: {at}");
            assert!((-ASIDE..ROW + ASIDE).contains(&at.z), "{number}: {at}");
            assert!((-0.05..LAYER + 0.1).contains(&at.y), "{number}: {at}");
        }
    }
}
