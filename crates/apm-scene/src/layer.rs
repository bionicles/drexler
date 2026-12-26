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
//!
//! At the ends of a block along the belt, every other layer has half a row: only those of its atoms that have one below them.
//! Neighbours pair up there, as on the face (001) of real diamond, and each keeps one hydrogen. So whole acetylene is what it
//! takes. Drums of their own lay it before the rest of the layer, with tools that lean over the block.
//!
//! The rows of one layer lie over the grooves of the one below, and their zigzag begins on the other foot. So every other
//! layer is the mirror image of the one that was simulated, and all rows end where the block does.

use std::error::Error;

use apm_geom::{
    Paint,
    crystal::{Atom, CH_BOND, DIAMOND},
    mill::{LAYER, LAYERS, PITCH, ROW, STEPS},
};
use apm_md::{
    build::ridges::{PAIRS, ROWS, edges, site},
    scenario::ridges::{About, atoms_of, order},
    traj::Trajectory,
};
use glam::{DVec3, Vec3};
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
    /// It leaves whole acetylene at an end of a block.
    Close,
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

/// Which tile a tool meets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// The one at the rear end of a block.
    Rear,
    /// One in the middle.
    Inner,
    /// The place in front of a block: the gap behind the next one.
    Front,
}

impl Tile {
    /// All of them, in the order in which things for each are kept.
    pub const ALL: [Self; 3] = [Self::Rear, Self::Inner, Self::Front];
}

impl Step {
    /// Whether there is something to do on that tile. The first row of a tile may lie over its edge. At the rear end of a
    /// block, only what is on this side of the edge has a place, and at its front, only what is on the other.
    pub fn is_for(&self, tile: Tile) -> bool {
        const EDGE: f32 = 0.01;
        match tile {
            Tile::Rear => self.at.x > EDGE,
            Tile::Inner => self.deed != Deed::Close,
            Tile::Front => self.at.x < -EDGE,
        }
    }
}

/// What one section of a mill does to a tile.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Pass {
    /// In the order in which it happens.
    pub steps: Vec<Step>,
    /// What stands on the finished layers after so many steps, for each [`Tile`].
    states: [Vec<Option<AtomsId>>; 3],
}

impl Pass {
    /// The atoms on a tile after so many steps, if there are any.
    pub fn after(&self, steps: usize, tile: Tile) -> Option<AtomsId> {
        self.states[tile as usize][steps]
    }
}

/// Which pairs of a tile there are, if a mill leaves some out: bits 0–5 say which of the six rows there are among the first
/// pairs, and bits 6–11 among those from another number on, which is in bits 12–14. Bit 15 is set if the rows are half a row
/// further on, and bit 16 always. For a whole tile, all bits are 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mask(pub u32);

impl Mask {
    /// Nothing is left out.
    pub const WHOLE: Self = Self(0);

    /// Those for which `is_there`, by row and pair on the tile. `hand` is that of the layer.
    pub fn of(hand: Hand, is_there: impl Fn(usize, usize) -> bool) -> Self {
        let rows = |pair: usize| (0..ROWS).filter(|row| is_there(*row, pair)).fold(0, |bits, row| bits | 1 << row);
        let first: u32 = rows(0);
        let split = (1..PAIRS).find(|pair| rows(*pair) != first).unwrap_or(PAIRS);
        let then = if split < PAIRS { rows(split) } else { first };
        if [first, then] == [(1 << ROWS) - 1; 2] {
            return Self::WHOLE;
        }
        Self(first | then << 6 | (split as u32) << 12 | (hand as u32) << 15 | 1 << 16)
    }

    /// Whether nothing is left.
    pub fn is_empty(self) -> bool {
        self != Self::WHOLE && self.0 & 0xfff == 0
    }
}

/// How often the finished top is gone over with hydrogen.
pub const CROWN: usize = 2;

/// Everything that happens to a tile.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Layer {
    /// What adds a layer, for each [`Hand`].
    laying: [Pass; 2],
    /// The atoms of the new layer after so many of its steps, as filmed.
    grown: Vec<Vec<Vec3>>,
    /// What closes the top.
    crowning: [Pass; CROWN],
    /// What closes the ends of a block for the next layer.
    closing: Pass,
}

/// Which way round a layer is, seen from above.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hand {
    /// As it was simulated: its first row is over the edge of the tile.
    AsFilmed,
    /// As in a mirror that stands across the belt: all rows are half a row further on.
    Mirrored,
}

impl Hand {
    /// Both, in the order in which things for each are kept.
    pub const BOTH: [Self; 2] = [Self::AsFilmed, Self::Mirrored];

    /// That of what goes on top of so many layers. The last one is as filmed.
    pub fn on(layers: usize) -> Self {
        Self::BOTH[(layers + LAYERS + 1) % 2]
    }

    /// Where something on a tile is that is `at` this place in the simulation.
    pub fn turn(self, at: Vec3) -> Vec3 {
        match self {
            Self::AsFilmed => at,
            Self::Mirrored => Vec3::new(PITCH - 0.5 * DIAMOND - at.x, at.y, at.z),
        }
    }

    /// Which row and which pair of a tile is at this place.
    pub fn row_and_pair(self, at: Vec3) -> [i32; 2] {
        [(at.x / DIAMOND - self.shift()).round() as i32, (at.z / (2.0 * LAYER)).floor() as i32]
    }

    /// Where the middle of the first row is, in rows.
    pub fn shift(self) -> f32 {
        if self == Self::Mirrored { 0.5 } else { 0.0 }
    }

    /// The same for something seen from the middle of a pair.
    pub fn turn_around(self, at: Vec3) -> Vec3 {
        match self {
            Self::AsFilmed => at,
            Self::Mirrored => at.with_x(-at.x),
        }
    }
}

/// How many layers there are when a section of a mill begins, if all are wanted. Sections are counted from the hatch.
pub fn layers_below(section: usize) -> usize {
    (LAYERS + CROWN - 1 - section).min(LAYERS)
}

impl Layer {
    pub(crate) fn build(assets: &mut Assets, grown: &Grown) -> Self {
        let Plan { laying, crowning } = Plan::of(grown);
        let places = |state: &State| state.iter().map(|(_, atom)| atom.position.into()).collect();
        let grown = laying[0].1.iter().map(places).collect();
        let mut pass = |(steps, states): Course| {
            let states = Tile::ALL.map(|tile| {
                let mut group = |state: &State| {
                    let there = state.iter().filter(|(step, _)| step.is_for(tile));
                    let atoms: Vec<Atom> = there.map(|(_, atom)| *atom).collect();
                    (!atoms.is_empty()).then(|| assets.atoms(atoms))
                };
                states.iter().map(&mut group).collect()
            });
            Pass { steps, states }
        };
        Self { laying: laying.map(&mut pass), grown, crowning: crowning.map(&mut pass), closing: pass(closing()) }
    }

    /// The same without the atoms, for tests.
    #[cfg(test)]
    pub(crate) fn planned() -> Self {
        let Plan { laying, crowning } = tests::plan();
        let pass = |(steps, states): Course| Pass { steps, states: Tile::ALL.map(|_| vec![None; states.len()]) };
        Self { laying: laying.map(pass), grown: vec![], crowning: crowning.map(pass), closing: pass(closing()) }
    }

    /// What a section of a mill does, counted from its hatch: the last ones give hydrogen, and all before them lay carbon.
    pub fn pass(&self, section: usize) -> &Pass {
        let laying = &self.laying[Hand::on(layers_below(section)) as usize];
        CROWN.checked_sub(1 + section).map_or(laying, |round| &self.crowning[round])
    }

    /// What happens at the ends of a block, once a section of a mill has finished its layer. That is where the next one has half
    /// a row.
    pub fn closing(&self, section: usize) -> Option<&Pass> {
        let is_next_halved = Hand::on(layers_below(section) + 1) == Hand::AsFilmed;
        (section > CROWN && is_next_halved).then_some(&self.closing)
    }

    /// All steps of a section, each with the number of its drum.
    pub fn steps(&self, section: usize) -> impl Iterator<Item = (usize, &Step)> {
        let closing = self.closing(section).into_iter().flat_map(|pass| &pass.steps);
        self.pass(section).steps.iter().enumerate().chain((STEPS..).zip(closing))
    }

    /// Where the atoms of the new layer are after so many steps, as filmed.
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

/// Where atom `n` of the new layer (1) or of the surface below it (0) belongs on a tile, as filmed. Rows are cut between two
/// atoms, and the first new one lies over the edge.
pub(crate) fn place(layer: i32, n: usize) -> Vec3 {
    // The simulated diamond is a little smaller than ours.
    let scale = 10.0 * PITCH / edges().y as f32;
    let first = Vec3::new(-0.5, 0.0, 0.25 * 0.5f32.sqrt()) * DIAMOND;
    first + scale * upright(site(layer, n).as_vec3().to_array())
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

    /// The new atoms after these steps, two for each. They have moved a little from where they belong.
    fn state(&self, laid: &[Step]) -> State {
        let pairs = laid.len();
        let edges = edges().with_z(f64::INFINITY);
        let frame = self.run.frame(pairs);
        let atom = |n: usize| {
            let away = Vec3::from(frame[n]).as_dvec3() - site(1, n);
            // It may be recorded on the other side of the cell.
            let moved = away - DVec3::select(edges.is_finite_mask(), edges * (away / edges).round(), DVec3::ZERO);
            Atom::new(place(1, n) + upright(moved.as_vec3().to_array()), Paint::Block)
        };
        laid.iter().flat_map(|step| [*step; 2]).zip(self.atoms(pairs).map(atom)).collect()
    }

    /// The numbers of the atoms that are there after so many pairs, in the order in which they come.
    fn atoms(&self, pairs: usize) -> impl Iterator<Item = usize> {
        self.about.pairs[..pairs].iter().flat_map(|laid| atoms_of(laid.place))
    }
}

/// Atoms, and the step that has brought each of them.
type State = Vec<(Step, Atom)>;

/// Steps, and what there is before the first and after each of them.
type Course = (Vec<Step>, Vec<State>);

/// Everything that happens to a tile, with the atoms.
struct Plan {
    laying: [Course; 2],
    crowning: [Course; CROWN],
}

/// Where acetylene has its carbon atoms at the end of a block, by the quantum trials. From the middle between the two along the
/// row, how much further out than the atoms of a whole row on this side of the edge, and how far above the middle of the new
/// layer, nm.
pub const CLOSED: [f32; 3] = [0.067, -0.008, -0.009];
/// The angle that its hydrogens have there about the line between these, from straight down, towards the outside.
pub const RISEN: f32 = 2.54;

/// Acetylene at the ends of a block, three molecules for every tool: at the rear, and then in front. Until the next layer comes,
/// a double bond is left between its carbon atoms. Places are those from the quantum trials.
fn closing() -> Course {
    /// The same for the hydrogens.
    const HYDROGEN: [f32; 3] = [0.1325, CLOSED[1] + 0.047, CLOSED[2] + 0.069];
    let step = 0.5f32.sqrt() * DIAMOND;
    let edge = 0.125 * DIAMOND;
    // Neighbours pair up so that rows are complete at both sides of the block.
    let places = [(1.0, 0.75), (-1.0, 1.25)].into_iter();
    let places =
        places.flat_map(|(end, first)| (0..PAIRS / 2).map(move |pair| (end, (first + 2.0 * pair as f32) * step)));
    let steps: Vec<Step> =
        places.map(|(end, z)| Step { deed: Deed::Close, at: Vec3::new(end * edge, 2.0 * LAYER, z) }).collect();
    let atoms = |step: &Step| {
        let step = *step;
        let at = move |[along, out, up]: [f32; 3], side: f32| {
            step.at + Vec3::new(-out * step.at.x.signum(), up, side * along)
        };
        [-1.0, 1.0].into_iter().flat_map(move |side| {
            let hydrogen = Atom::cap(at(HYDROGEN, side), Paint::Block);
            [(step, Atom::new(at(CLOSED, side), Paint::Block)), (step, hydrogen)]
        })
    };
    let states = (0..=steps.len()).map(|count| steps[..count].iter().flat_map(atoms).collect()).collect();
    (steps, states)
}

/// The same for the other hand.
fn turned((steps, states): Course, hand: Hand) -> Course {
    let step = |step: Step| Step { at: hand.turn(step.at), ..step };
    let atom = |atom: Atom| Atom { position: hand.turn(atom.position.into()).into(), ..atom };
    let state = |state: State| state.into_iter().map(|(by, brought)| (step(by), atom(brought))).collect();
    (steps.into_iter().map(step).collect(), states.into_iter().map(state).collect())
}

impl Plan {
    fn of(grown: &Grown) -> Self {
        let pairs = grown.about.pairs.len();
        assert_eq!(pairs, PAIRS * ROWS, "a tile has room for so many");
        let lay = |pair: usize| {
            let [a, b] = atoms_of(grown.about.pairs[pair].place).map(|n| place(1, n));
            let middle = 0.5 * (a + b);
            Step { deed: Deed::Lay, at: middle.with_y(LAYER) }
        };
        // On top of the last layer, which is as filmed, hydrogen goes where the next one would.
        let hydrogen = |n: usize| {
            let from = place(1, n);
            let up = nearest(from, (0..2 * pairs).map(|m| place(2, m)));
            from + up.normalize() * CH_BOND - Vec3::Y * LAYER
        };
        let give = |foot: usize| {
            // All that is given to the first foot of every pair, and then to the second.
            let all: Vec<Step> = (0..=foot)
                .flat_map(|foot| (0..pairs).map(move |pair| 2 * pair + foot))
                .map(|n| Step { deed: Deed::Give, at: hydrogen(n) })
                .collect();
            let given = |step: &Step| (*step, Atom::cap(step.at, Paint::Block));
            let before = foot * pairs;
            let states = (before..=before + pairs).map(|count| all[..count].iter().map(given).collect()).collect();
            (all[before..].to_vec(), states)
        };
        let steps: Vec<Step> = (0..pairs).map(lay).collect();
        let states = (0..=pairs).map(|pairs| grown.state(&steps[..pairs])).collect();
        let laying: Course = (steps, states);
        Self { laying: Hand::BOTH.map(|hand| turned(laying.clone(), hand)), crowning: std::array::from_fn(give) }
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
    use std::sync::LazyLock;

    use apm_geom::{
        facet::{Facet, LOWEST},
        mill::SIDES,
    };
    use glam::Vec2;

    use super::*;

    fn grown() -> Grown {
        let run = include_bytes!("../../../web/assets/md/ridges.apmt");
        Grown::read(include_bytes!("../../../web/assets/md/ridges.json"), run).unwrap()
    }

    pub(super) fn plan() -> Plan {
        static GROWN: LazyLock<Grown> = LazyLock::new(grown);
        Plan::of(&GROWN)
    }

    /// Distance to the nearest atom of the pattern that blocks with so many layers are drawn with (`top_of` in `grain.wgsl`).
    fn off(at: Vec3, layers: usize, hydrogen: bool) -> f32 {
        let facet = Facet::new(1);
        let cell = Vec2::new(facet.cell.y, facet.cell.x);
        let shift = (layers % 2) as f32 * 0.5 * cell;
        let top = facet.atoms.iter().filter(|atom| atom.hydrogen == hydrogen && atom.depth < 0.1);
        top.map(|atom| {
            let away = Vec2::new(at.x, at.z) - Vec2::new(atom.at.y, atom.at.x) - shift;
            (away - cell * (away / cell).round()).length()
        })
        .fold(f32::MAX, f32::min)
    }

    /// Numbers of layers on top of which something goes one way round, and the other.
    const BELOW: [usize; 2] = [LAYERS - 1, LAYERS - 2];

    #[test]
    fn a_layer_takes_as_many_steps_as_there_are_drums() {
        let Plan { laying, crowning } = plan();
        for (steps, states) in laying.iter().chain(&crowning) {
            assert_eq!([steps.len(), states.len()], [STEPS, STEPS + 1]);
        }
    }

    /// Nothing comes or goes but what a tool brings.
    #[test]
    fn a_step_changes_only_what_its_tool_does() {
        let Plan { laying, crowning } = plan();
        for (steps, states) in laying.iter().chain(&crowning) {
            for (step, pair) in steps.iter().zip(states.windows(2)) {
                let brought = if step.deed == Deed::Lay { 2 } else { 1 };
                assert_eq!(pair[1].len() - pair[0].len(), brought, "{step:?}");
            }
        }
    }

    /// The simulated crystal lies just like the one that blocks are drawn with, and goes on where it ends.
    #[test]
    fn a_finished_layer_looks_like_the_top_of_a_block_with_one_more() {
        let Plan { laying, .. } = plan();
        for below in BELOW {
            let last = laying[Hand::on(below) as usize].1.last().expect("there are steps");
            assert_eq!(last.len(), 2 * STEPS);
            for (_, atom) in last {
                let at = Vec3::from(atom.position);
                assert!(off(at, below + 1, false) < 0.02, "{at}: {}", off(at, below + 1, false));
                assert!(off(at, below, false) > 0.05, "{at} is right above one of the layer below");
                assert!((at.y - LAYER).abs() < 0.025, "{at}");
            }
            let area = Facet::new(1).cell.element_product();
            assert!((PITCH * ROW - 0.5 * last.len() as f32 * area).abs() < 1e-3);
        }
    }

    /// Every bond of the new layer is as long as in diamond, also those to the surface that blocks are drawn with.
    #[test]
    fn new_atoms_are_bonded_to_the_surface() {
        const BOND: f32 = 0.1545;
        for below in BELOW {
            let place = |layer: i32, n: usize| Hand::on(below).turn(place(layer, n));
            for n in 0..2 * STEPS {
                let down = nearest(place(1, n), (0..2 * STEPS).map(|m| place(0, m)));
                assert!((down.length() - BOND).abs() < 1e-3, "{n}: {down}");
                assert!(off(place(0, n), below, false) < 1e-3, "{n}: {}", off(place(0, n), below, false));
            }
        }
    }

    /// All rows of all layers are cut in the same two places across the belt, and what is over the edge along the belt at one
    /// end of a block is missing at the other.
    #[test]
    fn rows_end_where_the_block_does() {
        for hand in Hand::BOTH {
            let atoms: Vec<Vec3> = (0..2 * STEPS).map(|n| hand.turn(place(1, n))).collect();
            let [low, high] = [f32::min, f32::max].map(|most| atoms.iter().map(|at| at.z).reduce(most).unwrap());
            assert!(low > 0.0 && (low - (ROW - high)).abs() < 1e-4, "{low} {high}");
            let middle = atoms.iter().map(|at| at.x).sum::<f32>() / atoms.len() as f32;
            let [first, over] = [middle - 2.5 * DIAMOND, middle - 0.5 * PITCH];
            match hand {
                Hand::AsFilmed => {
                    assert!(first.abs() < 1e-4 && (over + 0.5 * DIAMOND).abs() < 1e-4, "{first} {over}")
                }
                Hand::Mirrored => {
                    assert!((first - 0.5 * DIAMOND).abs() < 1e-4 && over.abs() < 1e-4, "{first} {over}")
                }
            }
        }
    }

    /// The sides that blocks are drawn with go on where their layers end: in front, where one looks at the ends of all rows, and
    /// at the end of the block, where every other layer has half a row.
    #[test]
    fn layers_go_on_at_the_sides() {
        let is_drawn = |normal: usize, depth: [f32; 2], at: Vec2, near: f32| {
            let Facet { cell, atoms } = Facet::new(normal);
            let of_carbon =
                atoms.iter().filter(|atom| !atom.hydrogen && (depth[0]..depth[1]).contains(&atom.depth));
            of_carbon.map(|atom| at - atom.at).any(|away| (away - cell * (away / cell).round()).length() < near)
        };
        for below in BELOW {
            let height = (below + 1) as f32 * LAYER + LOWEST;
            let atoms = (0..2 * STEPS).map(|n| Hand::on(below).turn(place(1, n)));
            for at in atoms {
                // Seen from the corner where patterns begin.
                let [x, z] = [at.x - PITCH, at.z - ROW];
                if z > -0.25 * DIAMOND {
                    assert!(is_drawn(2, [0.0, 0.1], Vec2::new(x, height), 2e-3), "{below}: {at} in front");
                }
                if Hand::on(below) == Hand::Mirrored && x > -0.4 * DIAMOND {
                    assert!(is_drawn(0, [0.15, 0.25], Vec2::new(height, z), 2e-3), "{below}: {at} at the end");
                }
            }
            // The half row at the end, over the edge of the next tile. Its atoms have moved towards each other.
            let half = (0..2 * STEPS).map(|n| place(1, n)).filter(|at| (-0.2 * DIAMOND..0.0).contains(&at.x));
            for at in half.filter(|_| Hand::on(below) == Hand::AsFilmed) {
                assert!(is_drawn(0, [0.0, 0.15], Vec2::new(height, at.z), 0.05), "{below}: {at} in the half row");
            }
        }
    }

    /// Acetylene at the ends of a block is where the pattern of its sides has pairs, bonded to the layer below, and clear of the
    /// rest of its own.
    #[test]
    fn closed_ends_go_on_where_the_block_does() {
        const BOND: f32 = 0.152;
        let (_, states) = closing();
        let all = states.last().expect("there are steps");
        assert_eq!(all.len(), 4 * SIDES);
        let carbon = || all.iter().filter(|(_, atom)| atom.look[0] == Paint::Block as u8);
        let surface = |n: usize| Hand::Mirrored.turn(place(1, n)) - Vec3::X * PITCH;
        for (step, atom) in carbon() {
            // Seen from the end that it is at, and on top of a finished layer that ends there.
            let at = Vec3::from(atom.position) - Vec3::Y * LAYER;
            let below =
                (0..2 * STEPS).flat_map(|n| [surface(n).with_y(0.0), (surface(n) + Vec3::X * PITCH).with_y(0.0)]);
            let is_there = |p: &Vec3| p.x * step.at.x > 0.0;
            let down = below.filter(is_there).map(|p| (p - at).length()).fold(f32::MAX, f32::min);
            assert!((down - BOND).abs() < 0.012, "{at}: {down}");
            let next = (0..2 * STEPS).map(|n| place(1, n)).filter(|p| p.x.abs() > 0.2 * DIAMOND);
            let apart = nearest(at, next).length();
            assert!(apart > 0.2, "{at}: {apart}");
        }
        // Each has one neighbour as near as in a double bond.
        for (n, (_, a)) in carbon().enumerate() {
            // Those at the other end are on the next block.
            let is_other = |(m, (_, b)): &(usize, &(Step, Atom))| *m != n && a.position[0] * b.position[0] > 0.0;
            let others = carbon().enumerate().filter(is_other).map(|(_, (_, b))| Vec3::from(b.position));
            let apart: Vec<f32> = others.map(|b| b.distance(a.position.into())).collect();
            assert_eq!(apart.iter().filter(|apart| **apart < 0.14).count(), 1, "{apart:?}");
        }
    }

    /// When the last drum has given its hydrogen, the top looks just like the pattern that takes over.
    #[test]
    fn the_crown_is_that_of_a_finished_block() {
        let Plan { crowning, .. } = plan();
        let last = crowning[CROWN - 1].1.last().expect("there are steps").clone();
        assert_eq!(last.len(), 2 * STEPS);
        for (_, atom) in &last {
            let at = Vec3::from(atom.position);
            assert!(off(at, LAYERS, true) < 2e-3, "{at}: {}", off(at, LAYERS, true));
        }
        for (n, (_, a)) in last.iter().enumerate() {
            let others =
                last.iter().enumerate().filter(|(m, _)| *m != n).map(|(_, (_, b))| Vec3::from(b.position));
            assert!(nearest(a.position.into(), others).length() > 0.18);
        }
    }

    /// Over a whole block, every place of a layer gets one pair, and nothing hangs over an edge: 84 rows, or 83 between two
    /// halves. On top, there is one hydrogen for each atom.
    #[test]
    fn a_block_gets_what_belongs_on_it() {
        const TILES: usize = apm_geom::mill::TIPS_PER_BLOCK - 1;
        let Plan { laying, crowning } = plan();
        let count = |steps: &[Step]| {
            let times = |tile: Tile| if tile == Tile::Inner { TILES - 1 } else { 1 };
            let of_step =
                |step: &Step| Tile::ALL.into_iter().filter(|tile| step.is_for(*tile)).map(times).sum::<usize>();
            steps.iter().map(of_step).sum::<usize>()
        };
        assert_eq!(count(&laying[Hand::Mirrored as usize].0), 84 * PAIRS);
        assert_eq!(count(&laying[Hand::AsFilmed as usize].0), 83 * PAIRS);
        assert_eq!([closing().0.len(), count(&closing().0)], [SIDES, 2 * PAIRS / 2]);
        assert_eq!(crowning.iter().map(|course| count(&course.0)).sum::<usize>(), (2 * 83 + 2) * PAIRS);
    }

    #[test]
    fn steps_are_on_their_tile() {
        let Plan { laying, crowning } = plan();
        for step in laying.iter().chain(&crowning).flat_map(|course| &course.0) {
            let at = step.at;
            // The first row may lie over the edge.
            assert!((-0.5 * DIAMOND..PITCH).contains(&at.x) && (0.0..ROW).contains(&at.z), "{at}");
            assert!((0.0..LAYER + 0.01).contains(&at.y), "{at}");
        }
    }
}
