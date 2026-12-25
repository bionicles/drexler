//! How a layer of diamond is added to a block: by one drum of tools after another, each of which does one thing in one
//! place of every tile.
//!
//! The block grows on a face of bare ridges: rows of carbon atoms that run across the belt in a zigzag. The next layer has
//! a row over each groove between two of them, laid pair by pair. When the last layer is finished, the open bonds on top of
//! it get hydrogen, in two passes: first one atom of every pair, and then the other.
//!
//! The order of the pairs, and where every atom is after each, come from a simulation (`apm_md::scenario::ridges`). It puts
//! each pair where it belongs, and lets it settle. Whether a tool can do it is asked with quantum mechanics, for some of
//! them (`apm-md/scripts/lay_pair.py`).
//!
//! A tile is the piece of a block's top that belongs to one tool of a drum: six rows, one behind the other along the belt,
//! of six pairs each. Lengths are nanometres. Places are measured from the corner of a tile that is furthest back, along
//! the belt and across it, and upwards from the middles of the carbon atoms at the surface.

use std::{error::Error, sync::LazyLock};

use apm_geom::{
    Paint,
    crystal::{Atom, CH_BOND, DIAMOND},
    facet::Facet,
    mill::{LAYER, PITCH, ROW},
};
use apm_md::{
    build::ridges::{PAIRS, ROWS, edges, site},
    scenario::ridges::{About, atoms_of, order},
    traj::Trajectory,
};
use glam::{DVec3, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::{
    frame::{Assets, AtomsId},
    library::upright,
};

/// What a tool does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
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
    /// The middle of what it leaves there.
    pub at: Vec3,
}

/// What one section of a mill does to a tile.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Pass {
    /// In the order in which it happens.
    pub steps: Vec<Step>,
    /// What stands on the finished layers after so many steps.
    states: Vec<Option<AtomsId>>,
}

impl Pass {
    /// The atoms on a tile after so many steps, if there are any.
    pub fn after(&self, steps: usize) -> Option<AtomsId> {
        self.states[steps]
    }
}

/// How often the finished top is gone over with hydrogen.
pub const CROWN: usize = 2;

/// Everything that happens to a tile.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Layer {
    /// What adds a layer.
    laying: Pass,
    /// The atoms of the new layer after so many of its steps.
    grown: Vec<Vec<Vec3>>,
    /// What closes the top.
    crowning: [Pass; CROWN],
}

impl Layer {
    pub(crate) fn build(assets: &mut Assets, grown: &Grown) -> Self {
        let Plan { laying, crowning } = Plan::of(grown);
        let places = |state: &Vec<Atom>| state.iter().map(|atom| atom.position.into()).collect();
        let grown = laying.1.iter().map(places).collect();
        let mut pass = |(steps, states): (Vec<Step>, Vec<Vec<Atom>>)| {
            let group = |state: Vec<Atom>| (!state.is_empty()).then(|| assets.atoms(state));
            Pass { steps, states: states.into_iter().map(group).collect() }
        };
        Self { laying: pass(laying), grown, crowning: crowning.map(pass) }
    }

    /// The same without the atoms, for tests.
    #[cfg(test)]
    pub(crate) fn planned() -> Self {
        let Plan { laying, crowning } = tests::plan();
        let pass = |(steps, states): (Vec<Step>, Vec<Vec<Atom>>)| Pass { steps, states: vec![None; states.len()] };
        Self { laying: pass(laying), grown: vec![], crowning: crowning.map(pass) }
    }

    /// What a section of a mill does, counted from its hatch: the last ones give hydrogen, and all before them lay carbon.
    pub fn pass(&self, section: usize) -> &Pass {
        CROWN.checked_sub(1 + section).map_or(&self.laying, |round| &self.crowning[round])
    }

    /// What adds a layer.
    pub fn laying(&self) -> &Pass {
        &self.laying
    }

    /// Where the atoms of the new layer are after so many steps.
    pub fn grown(&self, steps: usize) -> &[Vec3] {
        &self.grown[steps]
    }
}

/// Whether the recorded trial shows this step of a new layer as it is: a pair goes into a gap of its row, with a finished row
/// on one side, and open ridges on the other. Its neighbours are on the same tile.
pub fn is_filmed(step: usize) -> bool {
    let [row, along] = order().nth(step).expect("a layer has that step");
    along % 2 == 1 && along + 1 < PAIRS && (1..ROWS - 1).contains(&row)
}

/// How far every layer is shifted against the one below, along the belt and across it: its rows lie over the grooves, and
/// their zigzag begins on the other foot. After two, they repeat.
pub fn shift(layers: usize) -> Vec2 {
    (layers % 2) as f32 * 0.5 * Vec2::new(DIAMOND, 0.5f32.sqrt() * DIAMOND)
}

/// From the axes of the simulations to a tile's corner, nm. Every tile looks the same, so this takes the nearest place in it.
fn on_tile(at: Vec3) -> Vec3 {
    Vec3::new(at.x.rem_euclid(PITCH), at.y, at.z.rem_euclid(ROW))
}

/// Where the first atom of the simulated surface is on a tile: at one of the pattern that blocks are drawn with whose
/// neighbours in the row are further on along the belt.
static BEGINNING: LazyLock<Vec3> = LazyLock::new(|| {
    let facet = Facet::new(1);
    let top: Vec<Vec2> = (facet.atoms.iter().filter(|atom| !atom.hydrogen && atom.depth < 0.1))
        .map(|atom| Vec2::new(atom.at.y, atom.at.x))
        .collect();
    let back = |from: Vec2, to: Vec2| (from.x - to.x).rem_euclid(DIAMOND);
    let first = if back(top[0], top[1]) < 0.5 * DIAMOND { top[1] } else { top[0] };
    Vec3::new(first.x, 0.0, first.y)
});

/// Where atom `n` of the new layer (1) or of the surface below it (0) belongs.
fn place(layer: i32, n: usize) -> Vec3 {
    // The simulated diamond is a little smaller than ours.
    let scale = 10.0 * PITCH / edges().y as f32;
    *BEGINNING + scale * upright((site(layer, n) - site(0, 0)).as_vec3().to_array())
}

/// The simulated growth of a layer on a surface that repeats after one tile, with a frame for every state.
#[derive(Clone, Debug)]
pub struct Grown {
    /// What happens in it.
    pub about: About,
    /// Where the atoms of the new layer are.
    pub run: Trajectory,
}

impl Grown {
    /// From what the simulator has written.
    pub fn read(about: &[u8], run: &[u8]) -> Result<Self, Box<dyn Error>> {
        Ok(Self { about: serde_json::from_slice(about)?, run: Trajectory::from_bytes(run)? })
    }

    /// The new atoms after so many pairs. They have moved a little from where they belong.
    fn state(&self, pairs: usize) -> Vec<Atom> {
        let edges = edges().with_z(f64::INFINITY);
        let frame = self.run.frame(pairs);
        let atom = |n: usize| {
            let away = Vec3::from(frame[n]).as_dvec3() - site(1, n);
            // It may be recorded on the other side of the cell.
            let moved = away - DVec3::select(edges.is_finite_mask(), edges * (away / edges).round(), DVec3::ZERO);
            Atom::new(on_tile(place(1, n)) + upright(moved.as_vec3().to_array()), Paint::Block)
        };
        self.atoms(pairs).map(atom).collect()
    }

    /// The numbers of the atoms that are there after so many pairs, in the order in which they come.
    fn atoms(&self, pairs: usize) -> impl Iterator<Item = usize> {
        self.about.pairs[..pairs].iter().flat_map(|laid| atoms_of(laid.place))
    }
}

/// Steps, and what there is before the first and after each of them.
type Course = (Vec<Step>, Vec<Vec<Atom>>);

/// Everything that happens to a tile, with the atoms.
struct Plan {
    laying: Course,
    crowning: [Course; CROWN],
}

impl Plan {
    fn of(grown: &Grown) -> Self {
        let pairs = grown.about.pairs.len();
        assert_eq!(pairs, PAIRS * ROWS, "a tile has room for so many");
        let lay = |pair: usize| {
            let [a, b] = atoms_of(grown.about.pairs[pair].place).map(|n| place(1, n));
            let middle = 0.5 * (a + b);
            Step { deed: Deed::Lay, at: on_tile(middle).with_y(LAYER) }
        };
        // Hydrogen goes where the next layer would.
        let hydrogen = |n: usize| {
            let from = place(0, n);
            let up = nearest(from, (0..2 * pairs).map(|m| place(1, m)));
            on_tile(from + up.normalize() * CH_BOND)
        };
        let give = |foot: usize| {
            let places: Vec<Vec3> = (0..pairs).map(|pair| hydrogen(2 * pair + foot)).collect();
            // What the passes before have left.
            let before: Vec<Vec3> =
                (0..foot).flat_map(|foot| (0..pairs).map(move |pair| hydrogen(2 * pair + foot))).collect();
            let atoms = |given: usize| {
                before.iter().chain(&places[..given]).map(|at| Atom::cap(*at, Paint::Block)).collect()
            };
            let states = (0..=pairs).map(atoms).collect();
            (places.iter().map(|at| Step { deed: Deed::Give, at: *at }).collect(), states)
        };
        Self {
            laying: ((0..pairs).map(lay).collect(), (0..=pairs).map(|pairs| grown.state(pairs)).collect()),
            crowning: std::array::from_fn(give),
        }
    }
}

/// The way from a place to the nearest of others, if every tile looks the same.
fn nearest(from: Vec3, others: impl Iterator<Item = Vec3>) -> Vec3 {
    let within = |away: f32, whole: f32| away - whole * (away / whole).round();
    others
        .map(|to| to - from)
        .map(|away| Vec3::new(within(away.x, PITCH), away.y, within(away.z, ROW)))
        .min_by(|a, b| a.length().total_cmp(&b.length()))
        .expect("there are others")
}

/// How far a place on a tile is from the nearest atom, while a certain pair of the layer is to come.
#[cfg(test)]
pub(crate) fn off_lattice(at: Vec3, step: usize) -> f32 {
    let below = (-2..=0).flat_map(|layer| (0..2 * PAIRS * ROWS).map(move |n| place(layer, n)));
    let all = below.chain(order().take(step).flat_map(atoms_of).map(|n| place(1, n)));
    nearest(at, all).length()
}

#[cfg(test)]
mod tests {
    use apm_geom::mill::STEPS;

    use super::*;

    fn grown() -> Grown {
        let run = include_bytes!("../../../web/assets/md/ridges.apmt");
        Grown::read(include_bytes!("../../../web/assets/md/ridges.json"), run).unwrap()
    }

    pub(super) fn plan() -> Plan {
        static GROWN: LazyLock<Grown> = LazyLock::new(grown);
        Plan::of(&GROWN)
    }

    /// Distance to the nearest atom of the pattern that blocks are drawn with, shifted by so much, along the belt and across it.
    fn off(at: Vec3, shift: Vec2, hydrogen: bool) -> f32 {
        let facet = Facet::new(1);
        let cell = Vec2::new(facet.cell.y, facet.cell.x);
        let top = facet.atoms.iter().filter(|atom| atom.hydrogen == hydrogen && atom.depth < 0.1);
        top.map(|atom| {
            let away = Vec2::new(at.x, at.z) - Vec2::new(atom.at.y, atom.at.x) - shift;
            (away - cell * (away / cell).round()).length()
        })
        .fold(f32::MAX, f32::min)
    }

    #[test]
    fn a_layer_takes_as_many_steps_as_there_are_drums() {
        let Plan { laying, crowning } = plan();
        for (steps, states) in [&laying].into_iter().chain(&crowning) {
            assert_eq!([steps.len(), states.len()], [STEPS, STEPS + 1]);
        }
    }

    /// Nothing comes or goes but what a tool brings.
    #[test]
    fn a_step_changes_only_what_its_tool_does() {
        let Plan { laying, crowning } = plan();
        for (steps, states) in [&laying].into_iter().chain(&crowning) {
            for (step, pair) in steps.iter().zip(states.windows(2)) {
                let brought = if step.deed == Deed::Lay { 2 } else { 1 };
                assert_eq!(pair[1].len() - pair[0].len(), brought, "{step:?}");
            }
        }
    }

    /// The simulated crystal lies just like the one that blocks are drawn with, and goes on where it ends.
    #[test]
    fn a_finished_layer_looks_like_the_one_below_shifted() {
        let Plan { laying: (_, states), .. } = plan();
        let last = states.last().expect("there are steps");
        assert_eq!(last.len(), 2 * STEPS);
        for atom in last {
            let at = Vec3::from(atom.position);
            assert!(off(at, shift(1), false) < 0.02, "{at}: {}", off(at, shift(1), false));
            assert!(off(at, Vec2::ZERO, false) > 0.05, "{at} is right above one of the layer below");
            assert!((at.y - LAYER).abs() < 0.025, "{at}");
        }
        let area = Facet::new(1).cell.element_product();
        assert!((PITCH * ROW - 0.5 * last.len() as f32 * area).abs() < 1e-3);
    }

    /// Every bond of the new layer is as long as in diamond, also those to the surface that blocks are drawn with.
    #[test]
    fn new_atoms_are_bonded_to_the_surface() {
        const BOND: f32 = 0.1545;
        for n in 0..2 * STEPS {
            let down = nearest(place(1, n), (0..2 * STEPS).map(|m| place(0, m)));
            assert!((down.length() - BOND).abs() < 1e-3, "{n}: {down}");
            assert!(off(place(0, n), Vec2::ZERO, false) < 1e-3, "{n}");
        }
    }

    /// When the last drum has given its hydrogen, the top looks just like the pattern that takes over.
    #[test]
    fn the_crown_is_that_of_a_finished_block() {
        let Plan { crowning, .. } = plan();
        let last = crowning[CROWN - 1].1.last().expect("there are steps").clone();
        assert_eq!(last.len(), 2 * STEPS);
        for atom in &last {
            let at = Vec3::from(atom.position);
            assert!(off(at, Vec2::ZERO, true) < 2e-3, "{at}: {}", off(at, Vec2::ZERO, true));
        }
        for (n, a) in last.iter().enumerate() {
            let others = last.iter().enumerate().filter(|(m, _)| *m != n).map(|(_, b)| Vec3::from(b.position));
            assert!(nearest(a.position.into(), others).length() > 0.18);
        }
    }

    #[test]
    fn steps_are_on_their_tile() {
        let Plan { laying, crowning } = plan();
        for step in laying.0.iter().chain(crowning.iter().flat_map(|course| &course.0)) {
            let at = step.at;
            assert!((0.0..PITCH).contains(&at.x) && (0.0..ROW).contains(&at.z), "{at}");
            assert!((0.0..LAYER + 0.01).contains(&at.y), "{at}");
        }
    }
}
