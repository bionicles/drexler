//! Calculated ways of a tool, played back inside the mill by moving its atoms.

use std::sync::Arc;

use apm_geom::{
    Atom, Paint,
    crystal::CH_BOND,
    mill::{DRUM, LAYER, PAIRS_PER_TILE, PITCH, ROW},
};
use apm_md::{
    build::ridge_tool::Part, element::Element, metadata::Event, scenario::rounds, structure::Role,
    traj::Trajectory,
};
use glam::{Affine3A, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::{
    ease::ramp,
    frame::{Assets, AtomsId},
    layer::{self, Hand},
    library::{capped, mirrored, pair_tool},
};

/// The pictures of two rounds of a tool on the same piece of diamond.
const ROUNDS: &str = include_str!("../../apm-md/data/two_rounds.xyz");
/// The most atoms of an unfinished layer on a tile: two hydrogens on every pair of carbon atoms, as many on the places where the next
/// ones are to go, and the carbon atoms below.
pub const ON_TILE: usize = 8 * PAIRS_PER_TILE;

/// How a tool lays a pair next to another, played back inside the mill by moving groups of atoms.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recording {
    /// The atoms, three times: tools follow each other so closely that this many can be at work at once.
    pub atoms: [AtomsId; 3],
    /// Room for the other atoms of the unfinished layer on the same tile, for each of them.
    pub tiles: [AtomsId; 3],
    /// Named moments, as fractions of the whole.
    events: Vec<(String, f32)>,
    /// Which atoms to show, and what they are: all but those of the surface that are so far from the middle that the drawn ones
    /// take over.
    shown: Vec<(u32, Kind)>,
    /// How far the tool is above its lowest place in every picture, nm.
    rise: Vec<f32>,
    /// How far its top has moved sideways since the first one, along the belt and across it, nm.
    aside: Vec<Vec2>,
    /// Every position at every moment. Stored apart from the other handles.
    #[serde(skip)]
    pub run: Arc<Trajectory>,
}

/// What an atom of a recording is in the picture.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
enum Kind {
    /// One of the block, which is drawn here as long as nothing pushes it.
    Block(Vec3),
    /// One that changes hands. The drawn tool has it here, and the drawn block there.
    Pair(Vec3, Vec3),
    /// One of the tool. The drawn one has it here, in this paint.
    Tool(Vec3, Paint),
}

/// Half the width of the hexagon in which recorded atoms take the place of the drawn surface, nm: those that the tool meets
/// and their neighbours. Those further out hardly move. No atom is near the rim, where it could be drawn twice or not at all.
pub const PATCH: f32 = 0.295;

/// Half the width of the hole that is left for them in the drawn surface, nm. The atoms at its rim reach into it from both
/// sides, so it is a little smaller.
pub const HOLE: f32 = PATCH - 0.095;

/// Whether a place, seen from where the pair belongs, is in that hexagon. Shaders have to decide the same about holes.
pub fn is_in_patch(p: Vec3) -> bool {
    p.z.abs().max(p.x.abs() * 0.75f32.sqrt() + p.z.abs() * 0.5) < PATCH
}

impl Recording {
    /// Of both rounds.
    pub(crate) fn both(assets: &mut Assets) -> Vec<Self> {
        let rounds = rounds::read(ROUNDS).unwrap_or_else(|error| panic!("the two rounds: {error}"));
        rounds.into_iter().enumerate().map(|(round, run)| Self::new(assets, round, run)).collect()
    }

    fn new(assets: &mut Assets, round: usize, (run, events): (Trajectory, Vec<Event>)) -> Self {
        let whole = (run.frame_count() - 1) as f32;
        let events = events.into_iter().map(|Event { name, frame }| (name, frame as f32 / whole)).collect();
        let all = |frame: usize| -> Vec<Vec3> { run.frame(frame).iter().map(|&p| mirrored(p)).collect() };
        let (first, last) = (all(0), all(run.frame_count() - 1));
        // Where the block has its atoms in the end, drawn one by one from the hydrogens on the surface upwards.
        let site = layer::goal(round);
        let block: Vec<Vec3> =
            layer::during(round, 1).iter().map(|atom| Vec3::from(atom.position) - site).collect();
        let belongs = |at: Vec3| {
            let nearest = block.iter().copied().min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
            nearest.filter(|_| at.y > 0.5 * CH_BOND).unwrap_or(at)
        };
        // The drawn tool has its atoms in the same order.
        let drawn = pair_tool();
        let mut drawn = drawn.iter();
        let mut shown = Vec::new();
        for (index, at) in first.iter().enumerate() {
            let kind = match run.roles[index] {
                Role::Workpiece | Role::Anchor => {
                    Some(belongs(*at)).filter(|place| is_in_patch(*place)).map(Kind::Block)
                }
                role => {
                    let atom = drawn.next().expect("the drawn tool has at least as many atoms");
                    match atom.part {
                        Part::Pair => {
                            assert_eq!(role, Role::Payload, "the pair comes first");
                            Some(Kind::Pair(atom.at, belongs(last[index])))
                        }
                        // The drawn tool goes on where the recorded one was cut off.
                        Part::Cut => None,
                        _ => Some(Kind::Tool(atom.at, atom.paint)),
                    }
                }
            };
            shown.extend(kind.map(|kind| (index as u32, kind)));
        }
        // Each atom of the one tool has to turn into the same atom of the other, or the change would show.
        let shifts = shown.iter().filter_map(|&(index, kind)| match kind {
            Kind::Block(_) => None,
            Kind::Pair(drawn, _) | Kind::Tool(drawn, _) => Some(first[index as usize] - drawn),
        });
        let shifts: Vec<Vec3> = shifts.collect();
        let shift = shifts.iter().sum::<Vec3>() / shifts.len() as f32;
        let furthest = shifts.iter().map(|other| other.distance(shift)).fold(0.0, f32::max);
        assert!(furthest < 0.12, "an atom of the tool starts {furthest} nm from where it is drawn");

        // The top of the tool goes just where the simulation drove it.
        let top = (0..first.len()).filter(|&n| run.roles[n] == Role::Tool);
        let highest = top.clone().map(|n| first[n].y).fold(f32::MIN, f32::max);
        let held: Vec<usize> = top.filter(|&n| first[n].y > highest - 0.1).collect();
        let middle =
            |frame: usize| held.iter().map(|&n| mirrored(run.frame(frame)[n])).sum::<Vec3>() / held.len() as f32;
        let way: Vec<Vec3> = (0..run.frame_count()).map(middle).collect();
        let lowest = way.iter().map(|at| at.y).fold(f32::MAX, f32::min);
        let rise = way.iter().map(|at| at.y - lowest).collect();
        let aside = way.iter().map(|at| Vec2::new(at.x - way[0].x, at.z - way[0].z)).collect();

        // Room for the atoms; their positions are filled in as they move. Until then, all are as far away as any of them gets: whether
        // they are in the picture is decided by that.
        let mut room = |atoms: usize, furthest: Vec3| {
            [0, 1, 2].map(|_| assets.atoms(vec![Atom::new(furthest, Paint::Carbon); atoms]))
        };
        let highest = first.iter().map(|at| at.length()).fold(0.0, f32::max);
        let atoms = room(shown.len(), Vec3::Y * highest);
        let tiles = room(ON_TILE, Vec3::new(PITCH, LAYER, ROW));
        Self { atoms, tiles, events, shown, rise, aside, run: Arc::new(run) }
    }

    /// When something happens, as a fraction of the whole recording.
    pub fn event(&self, name: &str) -> f32 {
        let found = self.events.iter().find(|(event, _)| event == name);
        found.unwrap_or_else(|| panic!("there is no event {name}")).1
    }

    /// How much the pair belongs to the tool at moment `t01`, 0–1: until it has landed. From then on, both hold it for a while,
    /// and it must not follow the tool when that goes.
    fn carried(&self, t01: f32) -> f32 {
        const HANDING_OVER: f32 = 0.04;
        1.0 - ramp(0.0, HANDING_OVER, t01 - self.event("landed"))
    }

    /// The moment at which the tool is `rise` nanometres above its lowest place, on its way down or on its way up. While
    /// it rests there, `dwell` says how much of that time has passed. None if it is never so high.
    pub fn moment(&self, rise: f32, down: bool, dwell: f32) -> Option<f32> {
        const RESTING: f32 = 2e-4;
        let frames = &self.rise;
        let landed = frames.iter().position(|&height| height < RESTING)?;
        let lifted = frames.iter().rposition(|&height| height < RESTING)?;
        let whole = (frames.len() - 1) as f32;
        if rise < RESTING {
            return Some((landed as f32 + dwell * (lifted - landed) as f32) / whole);
        }
        // Between which two frames does it pass that height?
        let after = if down {
            frames[..=landed].partition_point(|&height| height > rise)
        } else {
            lifted + frames[lifted..].partition_point(|&height| height < rise)
        };
        let (a, b) = (frames.get(after.checked_sub(1)?)?, frames.get(after)?);
        Some((after as f32 - 1.0 + (rise - a) / (b - a)) / whole)
    }

    /// The moment at which this share of what happens when the tool has gone is over.
    pub fn later(&self, share: f32) -> f32 {
        let gone = self.event("gone");
        gone + (1.0 - gone) * share.clamp(0.0, 1.0)
    }

    /// How far the top of the tool has moved sideways at moment `t01` (0–1), nm.
    pub fn aside(&self, t01: f32) -> Vec3 {
        let at = t01.clamp(0.0, 1.0) * (self.aside.len() - 1) as f32;
        let before = at as usize;
        let after = (before + 1).min(self.aside.len() - 1);
        let moved = self.aside[before].lerp(self.aside[after], at.fract());
        Vec3::new(moved.x, 0.0, moved.y)
    }

    /// How far a drum turns from where the tool is at its lowest until it is as high as it gets in the recording.
    pub fn leaves(&self) -> f32 {
        (1.0 - self.height() / DRUM).acos()
    }

    /// How far the tool comes down in the recording, nm.
    pub fn height(&self) -> f32 {
        self.rise[0].min(self.rise[self.rise.len() - 1])
    }

    /// The atoms at moment `t01` (0–1), nm, on a block of the given `paint`. The middle of the place where the pair belongs is
    /// above the origin, which is as high as the surface. A drawn tool, given by its pose, turns into the recorded one as the
    /// share that comes with it goes from 0 to 1. Likewise, atoms of the block go from where they are drawn to where they are
    /// pushed as `pushed` goes from 0 to 1.
    pub fn atoms_at(
        &self,
        t01: f32,
        paint: Paint,
        hand: Hand,
        instead: Option<(Affine3A, f32)>,
        pushed: f32,
    ) -> Vec<Atom> {
        let mut positions = Vec::with_capacity(self.run.atom_count());
        self.run.sample(t01, &mut positions);
        let carried = self.carried(t01);
        let atom = |&(index, kind): &(u32, Kind)| {
            let index = index as usize;
            let recorded = hand.turn_around(mirrored(positions[index]));
            let turned = |drawn: Vec3, of_tool: f32| match instead {
                Some((pose, share)) => {
                    recorded.lerp(pose.transform_point3(hand.turn_around(drawn)), (1.0 - share) * of_tool)
                }
                None => recorded,
            };
            match kind {
                Kind::Pair(drawn, laid) => {
                    let at = turned(drawn, carried).lerp(hand.turn_around(laid), (1.0 - pushed) * (1.0 - carried));
                    Atom::new(at, Paint::Coral)
                }
                Kind::Tool(drawn, paint) => capped(turned(drawn, 1.0), paint, Paint::Tool),
                Kind::Block(drawn) => {
                    let is_hydrogen = self.run.elements[index] == Element::H;
                    let at = hand.turn_around(drawn).lerp(recorded, pushed);
                    let mut atom = capped(at, if is_hydrogen { Paint::Hydrogen } else { paint }, paint);
                    if !is_hydrogen {
                        // As dark as the drawn pattern makes atoms this deep.
                        atom.look[1] = (255.0 * (1.0 + 2.2 * recorded.y).clamp(0.25, 1.0)) as u8;
                    }
                    atom
                }
            }
        };
        self.shown.iter().map(atom).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recorded() -> Vec<Recording> {
        Recording::both(&mut Assets::default())
    }

    /// Also while the tool is drawn as it is elsewhere, and not as it was calculated.
    #[test]
    fn the_pair_comes_with_the_tool_and_stays_on_the_surface() {
        for recording in recorded() {
            let tool = Affine3A::from_translation(Vec3::Y);
            let heights = |t01: f32, share: f32| -> Vec<f32> {
                let atoms = recording.atoms_at(t01, Paint::Block, Hand::AsFilmed, Some((tool, share)), 1.0);
                let pair = atoms.iter().filter(|atom| atom.look[0] == Paint::Coral as u8);
                pair.map(|atom| atom.position[1]).collect()
            };
            for share in [0.0, 0.5, 1.0] {
                let end = heights(1.0, share);
                assert!(end.len() == 2 && end.iter().all(|y| (y - LAYER).abs() < 0.03), "{share}: {end:?}");
                // Nor does the tool drag it along on its way up, whichever way that is drawn.
                let released = heights(recording.event("released"), share);
                assert!(released.iter().all(|y| *y < 0.3), "{share}: {released:?}");
            }
            assert!(heights(0.0, 0.0).iter().all(|height| *height > 0.9));
        }
    }

    /// Calculated atoms take the place of drawn ones in the top of a block, one for one, and nearly where those were. If not, there would be
    /// a gap around them, or some would be there twice.
    #[test]
    fn calculated_diamond_lies_just_like_drawn_diamond() {
        for (round, recording) in recorded().into_iter().enumerate() {
            let on_top = |at: &Vec3| at.y > 0.5 * CH_BOND;
            let drawn = crate::layer::during(round, 1).into_iter();
            let drawn = drawn.map(|atom| Vec3::from(atom.position) - crate::layer::goal(round));
            let mut drawn: Vec<Vec3> = drawn.filter(|at| is_in_patch(at.with_y(0.0))).collect();
            let last = recording.run.frame(recording.run.frame_count() - 1);
            for (index, kind) in &recording.shown {
                let (Kind::Block(place) | Kind::Pair(_, place)) = kind else { continue };
                if !on_top(place) {
                    continue;
                }
                // Pairs beside a gap lean over it, and hydrogens stand upright here, and lean a little there.
                let off = mirrored(last[*index as usize]).distance(*place);
                assert!(off < 0.06, "round {round}: atom {index} is {off} nm from {place}");
                let found = drawn.iter().position(|at| at == place);
                drawn.swap_remove(found.unwrap_or_else(|| panic!("round {round}: two atoms belong at {place}")));
            }
            assert!(drawn.is_empty(), "round {round}: nothing was calculated at {drawn:?}");
        }
    }
}
