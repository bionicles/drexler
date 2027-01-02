//! How a layer of diamond is added to a block: by one drum after another, each of which does one thing in one place of every
//! tile.
//!
//! The block grows on a face of ridges: rows of carbon atoms that run across the belt in a zigzag, with a hydrogen on every atom.
//! The next layer has a row over each groove between two of them. Row by row, takers clear one groove of its hydrogens, tools lay the
//! new row into it, first every second pair and then those in the gaps, and other takers cover it. All other places stay covered: in
//! our trials with heat, that is what keeps the diamond below whole. But the row itself has to be bare until it is complete, for
//! hydrogen on a pair reaches into the gap beside it, and would keep the next one out.
//!
//! The ends of a block along the belt lean: each layer begins half a row further on than the one below, four times, and then half a
//! row further back, four times. So the front of one block fits into the rear of the next, and an atom on a slope lacks one
//! neighbour, and gets one hydrogen. Upright ends could not be closed that way: there, hydrogens would sit on top of each other.
//! Only an atom at a tip takes two. At the bottom of a notch there is no room for any, and the atoms above and below bond to each
//! other. How the ends would relax has been calculated for each of these places, but not yet for a whole end.
//!
//! A tile is the piece of a block's top that belongs to one tool of a drum: six rows, one behind the other along the belt,
//! of six pairs each. Lengths are nanometres. Places are measured from the corner of a tile that is furthest back, along
//! the belt and across it, and upwards from the middles of the carbon atoms at the surface. Atoms are drawn where they are in a
//! perfect crystal.
//!
//! The rows of one layer lie over the grooves of the one below, and their zigzag begins on the other foot. So every other
//! layer is the mirror image of the last one.

use std::{collections::HashMap, sync::LazyLock};

use apm_geom::{
    Paint,
    crystal::{Atom, CH_BOND, DIAMOND},
    mill::{LAYER, LAYERS, PAIRS_PER_TILE, PITCH, ROW, ROWS as TOOLS, STEPS},
};
use apm_md::build::ridges::{PAIRS, ROWS, edges, site};
use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::{
    frame::{Assets, AtomsId},
    library::upright,
};

/// What a tool or a taker does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    /// It fetches a hydrogen from where a new atom is to go.
    Clear,
    /// It leaves a pair of carbon atoms.
    Lay,
    /// It puts a hydrogen on.
    Give,
}

/// One meeting of a tool or a taker with a tile.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step {
    /// What it does.
    pub deed: Deed,
    /// The middle of what it leaves there, or fetches.
    pub at: Vec3,
    /// On which kinds of tiles there is something to do.
    on: On,
    /// Whether only the first row of tools has something to do (0), or only the last one (1), at the side of the block.
    side: Option<usize>,
}

/// Which tile a tool meets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// The one at the rear end of a block.
    Rear,
    /// One in the middle.
    Inner,
    /// The place in front of a block: the gap behind the next one, into which the front end leans.
    Front,
}

impl Tile {
    /// All of them, in the order in which things for each are kept.
    pub const ALL: [Self; 3] = [Self::Rear, Self::Inner, Self::Front];
}

/// Something for every kind of tile: whether it is there.
type On = [bool; 3];

impl Step {
    /// Whether there is something to do on that tile.
    pub fn is_for(&self, tile: Tile) -> bool {
        self.on[tile as usize]
    }
    /// Whether there is something to do for a row of tools, counted across the belt.
    pub fn is_in(&self, row: usize) -> bool {
        self.side.is_none_or(|side| row == AT_SIDES[side])
    }
}

/// The rows of tools, and of tiles, at both sides of a block.
pub const AT_SIDES: [usize; 2] = [0, TOOLS - 1];

/// What one section of a mill does to a tile.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Pass {
    /// In the order in which it happens.
    pub steps: Vec<Step>,
    /// What stands on the finished layers after so many steps, for each [`Tile`]: the hydrogens on the last one, and new atoms.
    states: [Vec<Option<AtomsId>>; 3],
    /// The hydrogens beside that, at each side of a block: on the ends of the rows of the last finished layer, and of the new ones.
    sides: [[Vec<Option<AtomsId>>; 3]; 2],
}

impl Pass {
    /// The atoms on a tile after so many steps, if there are any.
    pub fn after(&self, steps: usize, tile: Tile) -> Option<AtomsId> {
        self.states[tile as usize][steps]
    }
    /// The hydrogens at a side of the block then, beside a tile of the first row (0) or the last one (1).
    pub fn beside(&self, steps: usize, tile: Tile, side: usize) -> Option<AtomsId> {
        self.sides[side][tile as usize][steps]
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

/// After so many layers, the ends of a block look the same again.
pub const PERIOD: usize = 8;

/// How many rows further on than its first tile a layer begins, at least and at most. So its last row is always on the tile in front of the
/// block, and not on one of those in the middle, which are all alike.
pub const BEGINS: [f32; 2] = [1.0, 3.0];

/// How many rows further on a layer begins, if so many lie on top of it in a finished block. It may be −1 or more: that is the
/// layer that would come next.
pub fn begins(above: i32) -> f32 {
    // So that the last layer begins in the middle of a slope.
    let phase = (above + 2).rem_euclid(PERIOD as i32);
    BEGINS[0] + 0.5 * phase.min(PERIOD as i32 - phase) as f32
}

/// Whether a row is there, for each kind of tile. Its middle is so many rows from the corner of the tile.
fn is_there(above: i32, middle: f32) -> On {
    const BETWEEN: f32 = 0.25;
    let is_on = middle + BETWEEN > begins(above);
    [is_on, true, !is_on]
}

/// Everything that happens to a tile.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Layer {
    /// What adds a layer, by how many come after it.
    laying: Vec<Pass>,
    /// The carbon atoms that this layer is laid on, by how many come after it, for each [`Tile`].
    floors: Vec<[Option<AtomsId>; 3]>,
    /// The hydrogens on the slopes at both ends, between a layer and the one below it, by how many come after it: at the rear,
    /// and in front.
    slopes: Vec<[Option<AtomsId>; 2]>,
    /// The last row of a layer at both ends, by how many come after it: at the rear, and in front.
    tips: Vec<[Tip; 2]>,
    /// What closes the walls of slots that look back along the belt, and forwards.
    walls: [Option<AtomsId>; 2],
}

/// The last row of a layer at an end of a block.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Tip {
    /// Its carbon atoms on one tile.
    pub row: Option<AtomsId>,
    /// The hydrogens that close it at each side of the block.
    pub sides: [Option<AtomsId>; 2],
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

    /// Which row and which pair of a tile is at this place. What closes a row at its end belongs to its last pair.
    pub fn row_and_pair(self, at: Vec3) -> [i32; 2] {
        let pair = (at.z / (2.0 * LAYER)).floor() as i32;
        [(at.x / DIAMOND - self.shift()).round() as i32, pair.clamp(0, PAIRS as i32 - 1)]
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
    LAYERS - 1 - section
}

impl Layer {
    pub(crate) fn build(assets: &mut Assets) -> Self {
        // Many states are the same: all tiles in the middle, and those at an end for which a step has nothing to do.
        let mut known = HashMap::new();
        let mut put = |atoms: Vec<Atom>| {
            let key: Vec<u8> = bytemuck::cast_slice(&atoms).to_vec();
            (!atoms.is_empty()).then(|| *known.entry(key).or_insert_with(|| assets.atoms(atoms)))
        };
        let plans: Vec<Plan> = (0..PERIOD).map(Plan::new).collect();
        let slopes = plans.iter().map(|plan| [Tile::Rear, Tile::Front].map(|end| put(plan.slope(end)))).collect();
        let floors = (0..PERIOD).map(|above| Tile::ALL.map(|tile| put(floor(above, tile)))).collect();
        let tips = (0..PERIOD).map(|above| {
            [Tile::Rear, Tile::Front].map(|end| {
                let (row, sides) = tip(above, end);
                Tip { row: put(row), sides: sides.map(&mut put) }
            })
        });
        let tips = tips.collect();
        let walls = [1.0, -1.0].map(|side| put(wall(side)));
        let laying = plans.into_iter().map(|plan| {
            let mut all = |things: &[Thing]| {
                Tile::ALL.map(|tile| (0..=STEPS).map(|steps| put(there(things, steps, tile))).collect())
            };
            let (states, sides) = (all(&plan.things), [0, 1].map(|side| all(&plan.sides[side])));
            Pass { steps: plan.steps, states, sides }
        });
        Self { laying: laying.collect(), floors, slopes, tips, walls }
    }

    /// The same without the atoms, for tests.
    #[cfg(test)]
    pub(crate) fn planned() -> Self {
        let laying = (0..PERIOD).map(|above| {
            let none = || Tile::ALL.map(|_| vec![None; STEPS + 1]);
            Pass { steps: Plan::new(above).steps, states: none(), sides: [none(), none()] }
        });
        Self { laying: laying.collect(), ..Self::default() }
    }

    /// What a section of a mill does, counted from its hatch.
    pub fn pass(&self, section: usize) -> &Pass {
        &self.laying[section % PERIOD]
    }

    /// All steps of a section, each with the number of its drum.
    pub fn steps(&self, section: usize) -> impl Iterator<Item = (usize, &Step)> {
        self.pass(section).steps.iter().enumerate()
    }

    /// The carbon atoms on a tile that a section of a mill lays its layer on, counted from its hatch.
    pub fn floor(&self, section: usize, tile: Tile) -> Option<AtomsId> {
        self.floors[section % PERIOD][tile as usize]
    }

    /// The hydrogens on the slope at the rear end, or in front, around a layer with so many above it.
    pub fn slope(&self, above: usize, end: Tile) -> Option<AtomsId> {
        self.slopes[above % PERIOD][usize::from(end == Tile::Front)]
    }

    /// The last row at the rear end, or in front, of a layer with so many above it.
    pub fn tip(&self, above: usize, end: Tile) -> Tip {
        self.tips[above % PERIOD][usize::from(end == Tile::Front)]
    }

    /// What closes the walls of slots that look back along the belt, and forwards, for a tile that has one at its corner.
    pub fn walls(&self) -> [Option<AtomsId>; 2] {
        self.walls
    }
}

/// Three successive drums in the fifth row, two isolated sites then the gap,
/// with a finished row on one side, and a covered groove on the other. All their neighbours are on the same tile.
pub fn calculated() -> [usize; 3] {
    static STEPS_OF_IT: LazyLock<[usize; 3]> = LazyLock::new(|| {
        const ROW: usize = 4;
        let laid: Vec<usize> = numbers(&Plan::new(0).steps, |step| step.deed == Deed::Lay).collect();
        [1, 2, 3].map(|pass| laid[ROW * PAIRS + pass])
    });
    *STEPS_OF_IT
}

/// The first step of the last layer that lays carbon and whose drum stands between two posts of the mill, where nothing hides it.
pub fn in_the_open() -> usize {
    static STEP: LazyLock<usize> = LazyLock::new(|| {
        let steps = &Plan::new(0).steps;
        numbers(steps, |step| step.deed == Deed::Lay).find(|step| step % 3 == 2).expect("every third one is")
    });
    *STEP
}

/// The first step of the last layer that lays carbon. Its drum stands next to the wheels that sort the gas.
pub fn first_to_lay() -> usize {
    numbers(&Plan::new(0).steps, |step| step.deed == Deed::Lay).next().expect("every layer lays carbon")
}

/// Which of the three rounds this step of the last layer belongs to, if any.
pub fn round_of(step: usize) -> Option<usize> {
    calculated().iter().position(|calculated| *calculated == step)
}

/// The step of the last layer that gives an atom at the tip of a block its second hydrogen: the last of those.
pub fn at_the_tip() -> usize {
    let is_it = |step: &Step| step.deed == Deed::Give && !step.is_for(Tile::Inner);
    numbers(&Plan::new(0).steps, is_it).last().expect("a row hangs over at one of the ends")
}

/// The atoms on a tile in the middle when a round begins that has been calculated.
pub fn around(round: usize) -> &'static [Atom] {
    static ATOMS: LazyLock<[Vec<Atom>; 3]> = LazyLock::new(|| [0, 1, 2].map(|round| during(round, 0)));
    &ATOMS[round]
}

/// The carbon atoms on that tile that all rounds lay theirs on.
pub fn below_rounds() -> &'static [Atom] {
    static ATOMS: LazyLock<Vec<Atom>> = LazyLock::new(|| floor(0, Tile::Inner));
    &ATOMS
}

/// Where the middle of its pair goes, on the surface of that tile.
pub fn goal(round: usize) -> Vec3 {
    Plan::new(0).steps[calculated()[round]].at.with_y(0.0)
}

/// What is on the tile after so many steps of the round.
pub fn during(round: usize, steps: usize) -> Vec<Atom> {
    there(&Plan::new(0).things, calculated()[round] + steps, Tile::Inner)
}

/// Which of some steps are like that.
fn numbers(steps: &[Step], is_it: impl Fn(&Step) -> bool) -> impl Iterator<Item = usize> {
    steps.iter().enumerate().filter(move |(_, step)| is_it(step)).map(|(number, _)| number)
}

/// Where atom `n` of the new layer (1) or of the surface below it (0) belongs on a tile, as filmed. Rows are cut between two
/// atoms, and the first new one lies over the edge.
pub(crate) fn place(layer: i32, n: usize) -> Vec3 {
    // The simulated diamond is a little smaller than ours.
    let scale = 10.0 * PITCH / edges().y as f32;
    let first = Vec3::new(-0.5, 0.0, 0.25 * 0.5f32.sqrt()) * DIAMOND;
    first + scale * upright(site(layer, n).as_vec3().to_array())
}

/// An atom of a tile, from when it is there until when, for each kind of tile.
#[derive(Clone, Copy, Debug)]
struct Thing {
    atom: Atom,
    on: On,
    from: usize,
    until: [usize; 3],
}

/// Everything that happens to a tile while a layer is laid that has so many `above` it in the end.
struct Plan {
    above: usize,
    steps: Vec<Step>,
    things: Vec<Thing>,
    /// What is there besides at each side of a block.
    sides: [Vec<Thing>; 2],
}

/// Which of these atoms are on a tile after so many steps.
fn there(things: &[Thing], steps: usize, tile: Tile) -> Vec<Atom> {
    let tile = tile as usize;
    let is_there = |thing: &&Thing| thing.on[tile] && (thing.from..thing.until[tile]).contains(&steps);
    things.iter().filter(is_there).map(|thing| thing.atom).collect()
}

/// An atom of the new layer.
#[derive(Clone, Copy)]
struct Fresh {
    at: Vec3,
    /// Where its row is, in rows from the corner of the tile.
    row: f32,
    /// From it to its neighbours in the layers below and above. Both are on the same side of its row.
    down: Vec3,
    up: Vec3,
}

impl Fresh {
    fn new(n: usize, hand: Hand) -> Self {
        let from = place(1, n);
        let to = |layer: i32| hand.turn_around(nearest(from, (0..2 * PAIRS_PER_TILE).map(|m| place(layer, m))));
        let at = hand.turn(from);
        let row = ((at.x / DIAMOND - hand.shift()).round() + hand.shift()).max(0.0);
        Self { at, row, down: to(0), up: to(2) }
    }
    /// Where the rows below and above are that it is bonded to.
    fn beside(&self) -> f32 {
        self.row + 0.5 * self.down.x.signum()
    }
}

/// Where a hydrogen is that takes the place of a neighbour.
fn capped(from: Vec3, neighbour: Vec3) -> Vec3 {
    from + neighbour.normalize() * CH_BOND
}

/// In which rows there is something, on every kind of tile.
fn both(a: On, b: On) -> On {
    std::array::from_fn(|n| a[n] && b[n])
}
fn not(a: On) -> On {
    a.map(|is| !is)
}

impl Plan {
    fn new(above: usize) -> Self {
        let hand = Hand::on(LAYERS - 1 - above);
        let mut plan = Self { above, steps: vec![], things: vec![], sides: [vec![], vec![]] };
        let above = above as i32;
        let closes = |layer, first, side| closes(hand, layer, first, side);
        for (side, things) in plan.sides.iter_mut().enumerate() {
            for first in (0..ROWS).map(|row| 2 * PAIRS * row) {
                let (atom, shift) = (closes(0, first, side), 0.5 - hand.shift());
                let row = (hand.turn(place(0, first)).x / DIAMOND - shift).round() + shift;
                things.push(Thing { atom, on: is_there(above + 1, row), from: 0, until: [usize::MAX; 3] });
            }
        }
        // Row by row, from the last to the first: so the row before is on the same side as in our calculations.
        let finished = (hand.turn(place(1, 2 * PAIRS)) - hand.turn(place(1, 0))).x.signum();
        for row in 0..ROWS {
            let first = 2 * PAIRS * (ROWS - 1 - row);
            let atoms: [Fresh; 2 * PAIRS] = std::array::from_fn(|n| Fresh::new(first + n, hand));
            let laid = is_there(above, atoms[0].row);
            // Where such an atom has another one below it; and where the one two layers below is near instead, at the bottom of a notch.
            let has_foot = |atom: &Fresh| is_there(above + 1, atom.beside());
            let meets = |atom: &Fresh| both(not(has_foot(atom)), both(laid, is_there(above + 2, atom.row)));
            let is_end = |on: On| on[Tile::Rear as usize] || on[Tile::Front as usize];
            // First beside the finished row, and then on the other side: across the groove, a bare carbon would bond to the taker.
            let [near, far]: [Vec<&Fresh>; 2] = [true, false]
                .map(|near| atoms.iter().filter(|atom| (atom.down.x * finished > 0.0) == near).collect());
            for atom in near.into_iter().chain(far) {
                let foot = atom.at + atom.down;
                plan.clear(capped(foot, -atom.down), has_foot(atom), both(has_foot(atom), laid));
            }
            for atom in atoms.iter().filter(|atom| is_end(meets(atom))) {
                let other = atom.at + atom.down - atom.up;
                plan.clear(capped(other, atom.up), meets(atom), meets(atom));
            }
            // Fill alternate sites first. Start the return pass in the
            // middle so the next drum sees both recorded neighbours.
            for pair in [0, 2, 4, 3, 1, 5] {
                let [a, b] = [atoms[2 * pair], atoms[2 * pair + 1]];
                plan.step(Deed::Lay, 0.5 * (a.at + b.at), laid);
                [a, b].iter().for_each(|atom| plan.comes(Atom::new(atom.at, Paint::Block), laid));
            }
            for atom in &atoms {
                // Where there is nothing below, it gets two: the first one gives way when the second one comes.
                let hangs = both(both(laid, not(has_foot(atom))), not(meets(atom)));
                let [up, down] = [atom.up, atom.down].map(|way| Atom::cap(capped(atom.at, way), Paint::Block));
                plan.step(Deed::Give, up.position.into(), laid);
                plan.comes(up, laid);
                if is_end(hangs) {
                    plan.step(Deed::Give, up.position.into(), hangs);
                    plan.comes(down, hangs);
                }
            }
            for side in 0..2 {
                let atom = closes(1, first, side);
                plan.steps.push(Step { deed: Deed::Give, at: atom.position.into(), on: laid, side: Some(side) });
                let from = plan.steps.len();
                plan.sides[side].push(Thing { atom, on: laid, from, until: [usize::MAX; 3] });
            }
        }
        plan
    }

    fn step(&mut self, deed: Deed, at: Vec3, on: On) {
        self.steps.push(Step { deed, at, on, side: None });
    }

    /// Something that is there from now on.
    fn comes(&mut self, atom: Atom, on: On) {
        self.things.push(Thing { atom, on, from: self.steps.len(), until: [usize::MAX; 3] });
    }

    /// A step that takes a hydrogen away, which is there from the beginning.
    fn clear(&mut self, at: Vec3, is: On, goes: On) {
        self.step(Deed::Clear, at, goes);
        let until = goes.map(|goes| if goes { self.steps.len() } else { usize::MAX });
        self.things.push(Thing { atom: Atom::cap(at, Paint::Block), on: is, from: 0, until });
    }

    /// The hydrogens on a slope that stay: those of this layer where there is nothing below, and those of the one below where nothing of
    /// this one lies on them. Heights are as in this layer's own section.
    fn slope(&self, end: Tile) -> Vec<Atom> {
        let hand = Hand::on(LAYERS - 1 - self.above);
        let above = self.above as i32;
        let at = |on: On| on[end as usize];
        let mut found = vec![];
        for atom in (0..2 * PAIRS_PER_TILE).map(|n| Fresh::new(n, hand)) {
            let [laid, foot] = [is_there(above, atom.row), is_there(above + 1, atom.beside())].map(at);
            let [lower, upper] =
                [(above + 2, atom.row), (above - 1, atom.beside())].map(|(above, row)| at(is_there(above, row)));
            if laid && !foot && !lower {
                found.push(Atom::cap(capped(atom.at, atom.down), Paint::Block));
            }
            // At the bottom of a notch, the atom above this place holds on to the one below.
            if foot && !laid && !upper {
                found.push(Atom::cap(capped(atom.at + atom.down, -atom.down), Paint::Block));
            }
        }
        found
    }
}

/// The carbon atoms on a tile of the last finished layer, before one is laid on them that has so many `above` it in the end.
fn floor(above: usize, tile: Tile) -> Vec<Atom> {
    let hand = Hand::on(layers_below(above));
    // As with what lies on them, one row is cut lengthwise at the edge of the tile: between its two lines of atoms.
    let edge = -0.5 * DIAMOND;
    let places = (0..2 * PAIRS_PER_TILE).map(|n| {
        let at = place(0, n);
        hand.turn(at.with_x((at.x - edge).rem_euclid(PITCH) + edge))
    });
    // These rows are between those of the new layer.
    let shift = 0.5 - hand.shift();
    let is_laid = |at: &Vec3| {
        let row = (at.x / DIAMOND - shift).round() + shift;
        is_there(above as i32 + 1, row)[tile as usize]
    };
    places.filter(is_laid).map(|at| Atom::new(at, Paint::Block)).collect()
}

/// What closes the end of a row of a layer at each side of the block. `first` is the first atom of that row.
fn closes(hand: Hand, layer: i32, first: usize, side: usize) -> Atom {
    let [end, other] = [side, 1 - side].map(|end| hand.turn(place(layer, first + end * (2 * PAIRS - 1))));
    // The row would go on there.
    let next = other + Vec3::Z * if side == 0 { -ROW } else { ROW };
    Atom::cap(capped(end, next - end), Paint::Block)
}

/// The last row of a layer at an end of a block, and what closes it at each side. Heights are as in this layer's own section.
fn tip(above: usize, end: Tile) -> (Vec<Atom>, [Vec<Atom>; 2]) {
    let hand = Hand::on(layers_below(above));
    let begins = begins(above as i32);
    let is_last = |first: &usize| {
        let row = Fresh::new(*first, hand).row;
        let beyond = if end == Tile::Rear { row - begins } else { begins - 1.0 - row };
        beyond.abs() < 0.25
    };
    let Some(first) = (0..ROWS).map(|row| 2 * PAIRS * row).find(is_last) else { return Default::default() };
    let row = (first..first + 2 * PAIRS).map(|n| Atom::new(hand.turn(place(1, n)), Paint::Block)).collect();
    (row, [0, 1].map(|side| vec![closes(hand, 1, first, side)]))
}

/// What closes the walls of slots: acetylene, which keeps its hydrogens. It lies along the wall, on what would be half a row, which
/// is at the corner of the tile. How it gets there is not drawn.
fn wall(side: f32) -> Vec<Atom> {
    /// Where its carbon atoms are by the quantum trials, and its hydrogens. From the middle between the two along the row, how much
    /// further out than the atoms of a whole row on this side of the edge, and how far above the middle of the new layer, nm.
    const CLOSED: [f32; 3] = [0.067, -0.008, -0.009];
    const HYDROGEN: [f32; 3] = [0.1325, CLOSED[1] + 0.047, CLOSED[2] + 0.069];
    let step = 0.5f32.sqrt() * DIAMOND;
    let middle = |pair: usize| Vec3::new(side * 0.125 * DIAMOND, LAYER, (0.75 + 2.0 * pair as f32) * step);
    let at =
        |pair: usize, [along, out, up]: [f32; 3], end: f32| middle(pair) + Vec3::new(-side * out, up, end * along);
    let ends = (0..PAIRS / 2).flat_map(|pair| [(pair, -1.0), (pair, 1.0)]);
    ends.flat_map(|(pair, end)| {
        [Atom::new(at(pair, CLOSED, end), Paint::Block), Atom::cap(at(pair, HYDROGEN, end), Paint::Block)]
    })
    .collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Two hydrogens of different atoms have to be so far apart, nm. In calculated ones they get as close as 0.19, and the steps leave those
    /// of a perfect crystal where they are.
    const ROOM: f32 = 0.17;

    fn is_hydrogen(atom: &Atom) -> bool {
        atom.look[3] != 0
    }

    /// Everything on a tile, with its neighbours along the belt and across it, as the place of each atom and whether it is a hydrogen.
    fn around_it(plan: &Plan, steps: usize, tile: Tile) -> Vec<(Vec3, bool)> {
        let atoms = there(&plan.things, steps, tile);
        let of = |along: f32, across: f32| {
            let shift = Vec3::new(along * PITCH, 0.0, across * ROW);
            atoms.iter().map(move |atom| (Vec3::from(atom.position) + shift, is_hydrogen(atom)))
        };
        [-1.0, 0.0, 1.0].into_iter().flat_map(|across| of(0.0, across)).collect()
    }

    /// Every hydrogen on the finished layer is bonded to an atom of its floor, and every atom of a new pair stands on two, or on fewer
    /// at a tip.
    #[test]
    fn the_floor_is_where_the_bonds_end() {
        for above in 0..PERIOD {
            let plan = Plan::new(above);
            let of = |tile| -> Vec<Vec3> { floor(above, tile).iter().map(|atom| atom.position.into()).collect() };
            assert_eq!(of(Tile::Inner).len(), 2 * PAIRS_PER_TILE);
            assert_eq!(of(Tile::Rear).len() + of(Tile::Front).len(), 2 * PAIRS_PER_TILE, "under {above} layers");
            for tile in Tile::ALL {
                let floor = of(tile);
                for at in there(&plan.things, 0, tile).iter().map(|atom| Vec3::from(atom.position)) {
                    let near = floor.iter().map(|foot| foot.distance(at)).fold(f32::MAX, f32::min);
                    // At the bottom of a notch, it is bonded to the layer below that.
                    assert!(
                        (near - CH_BOND).abs() < 2e-3 || at.y < 0.0,
                        "{at} is {near} nm from the floor, {tile:?}"
                    );
                }
            }
        }
    }

    /// The last rows at both ends are where the next ones would begin, one row further on, if the block went on there.
    #[test]
    fn tips_of_two_blocks_fit_together() {
        for above in 0..PERIOD {
            let middle = |end| {
                let (row, _) = tip(above, end);
                assert_eq!(row.len(), 2 * PAIRS, "under {above} layers, {end:?}");
                row.iter().map(|atom| atom.position[0]).sum::<f32>() / row.len() as f32
            };
            let apart = middle(Tile::Rear) - middle(Tile::Front);
            assert!((apart - DIAMOND).abs() < 0.1 * DIAMOND, "{apart} nm under {above} layers");
        }
    }

    /// A step brings just what it says to where it says, or takes it from there, and nothing else changes.
    #[test]
    fn every_step_does_one_thing() {
        for above in 0..PERIOD {
            let plan = Plan::new(above);
            assert_eq!(plan.steps.len(), STEPS);
            for (number, step) in plan.steps.iter().enumerate() {
                for tile in Tile::ALL {
                    let things = step.side.map_or(&plan.things, |side| &plan.sides[side]);
                    let [before, after] = [number, number + 1].map(|steps| there(things, steps, tile));
                    let only = |some: &[Atom], others: &[Atom]| -> Vec<Atom> {
                        some.iter().filter(|atom| !others.contains(atom)).copied().collect()
                    };
                    let [gone, come] = [only(&before, &after), only(&after, &before)];
                    let wanted = match step.deed {
                        _ if !step.is_for(tile) => [0, 0],
                        Deed::Clear => [1, 0],
                        Deed::Lay => [0, 2],
                        Deed::Give => [0, 1],
                    };
                    assert_eq!([gone.len(), come.len()], wanted, "step {number} under {above} layers, {tile:?}");
                    let changed = [gone, come].concat();
                    if let Some(first) = changed.first() {
                        let sum = changed.iter().map(|atom| Vec3::from(atom.position)).sum::<Vec3>();
                        let middle = sum / changed.len() as f32;
                        // What hangs at a tip is given from above, to an atom that has one already.
                        let far = middle.distance(step.at);
                        assert!(far < 1e-3 || is_hydrogen(first) && far < 0.2, "{middle} is not {}", step.at);
                    }
                }
            }
        }
    }

    /// Each row stays bare until it is complete, and hydrogen covers everything else.
    #[test]
    fn a_row_is_covered_when_it_is_complete() {
        let plan = Plan::new(0);
        for (number, step) in plan.steps.iter().enumerate().filter(|(_, step)| step.deed == Deed::Lay) {
            let atoms = there(&plan.things, number, Tile::Inner);
            let near = atoms.iter().filter(|atom| (atom.position[0] - step.at.x).abs() < 0.3 * DIAMOND);
            let covered = near.filter(|atom| is_hydrogen(atom) && atom.position[1] > LAYER).count();
            assert_eq!(covered, 0, "step {number}: hydrogen is in the way");
        }
        let done = there(&plan.things, STEPS, Tile::Inner);
        assert_eq!(done.iter().filter(|atom| is_hydrogen(atom)).count(), 2 * PAIRS_PER_TILE);
    }

    #[test]
    fn hydrogens_leave_each_other_room() {
        for above in 0..PERIOD {
            let plan = Plan::new(above);
            for tile in Tile::ALL {
                for steps in 0..=STEPS {
                    let all = around_it(&plan, steps, tile);
                    let hydrogens: Vec<Vec3> = all.iter().filter(|(_, is)| *is).map(|(at, _)| *at).collect();
                    for (n, a) in hydrogens.iter().enumerate() {
                        for b in &hydrogens[..n] {
                            assert!(a.distance(*b) > ROOM, "{above}, {tile:?}, step {steps}: {}", a.distance(*b));
                        }
                    }
                }
            }
        }
    }

    /// The rows end at both sides of a block, and each end gets a hydrogen that points out.
    #[test]
    fn rows_are_closed_at_the_sides() {
        let plan = Plan::new(0);
        for (side, way) in [(0, -1.0), (1, 1.0)] {
            let ends = there(&plan.sides[side], STEPS, Tile::Inner);
            assert_eq!(ends.len(), 2 * ROWS, "one for each row of both layers");
            let edge = if side == 0 { 0.0 } else { ROW };
            assert!(ends.iter().all(|atom| ((atom.position[2] - edge) * way) > -0.02), "{ends:?}");
        }
    }

    /// The ends lean out by half a row in each layer, and then back.
    #[test]
    fn ends_lean_by_half_a_row() {
        let begins: Vec<f32> = (0..2 * PERIOD as i32).map(begins).collect();
        assert!(begins.windows(2).all(|pair| (pair[0] - pair[1]).abs() == 0.5), "{begins:?}");
        assert!(begins.iter().all(|at| (BEGINS[0]..=BEGINS[1]).contains(at)));
        assert_eq!(begins[..PERIOD], begins[PERIOD..]);
    }
}
