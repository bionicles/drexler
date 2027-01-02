//! Calculated ways of a tool, played back inside the mill by moving its atoms.

use std::sync::Arc;

use apm_geom::{
    Atom, Paint,
    mill::{DRUM, LAYER, PAIRS_PER_TILE, PITCH, ROW},
};
use apm_md::{
    build::ridge_tool::Part, element::Element, metadata::Event, scenario::rounds, structure::Role,
    traj::Trajectory,
};
use glam::{Affine3A, Mat3, Quat, Vec3};
use serde::{Deserialize, Serialize};

use crate::{
    ease::ramp,
    frame::{Assets, AtomsId},
    layer::{self, Hand},
    library::{capped, mirrored, pair_tool},
};

/// The pictures of three rounds of a tool on the same piece of diamond.
const ROUNDS: &str = include_str!("../../apm-md/data/close_row.xyz");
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
    /// Rigid motion measured on the driven collar, including its tilt.
    grip: Vec<(Quat, Vec3)>,
    numbers: Vec<usize>,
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

/// Half the length of the strip in which recorded atoms take the place of the drawn surface, nm: those that the tool meets
/// and their neighbours. Those further out hardly move. No atom is near the rim, where it could be drawn twice or not at all.
pub const PATCH: f32 = 0.36;

/// Half the width of the hole that is left for them in the drawn surface, nm. The atoms at its rim reach into it from both
/// sides, so it is a little smaller.
pub const HOLE: f32 = 0.33;

/// The strip includes both neighbours and their supports, and stops before the next row.
pub fn is_in_patch(p: Vec3) -> bool {
    p.z.abs() < PATCH && p.x.abs() < 0.24
}

impl Recording {
    /// Of all three rounds.
    pub(crate) fn row(assets: &mut Assets) -> Vec<Self> {
        let rounds = rounds::read(ROUNDS).unwrap_or_else(|error| panic!("the three rounds: {error}"));
        rounds.into_iter().enumerate().map(|(round, run)| Self::new(assets, round, run)).collect()
    }

    fn new(assets: &mut Assets, round: usize, landing: rounds::Landing) -> Self {
        let rounds::Landing { run, numbers, heights, events } = landing;
        let whole = (run.frame_count() - 1) as f32;
        let events = events.into_iter().map(|Event { name, frame }| (name, frame as f32 / whole)).collect();
        let all = |frame: usize| -> Vec<Vec3> { run.frame(frame).iter().map(|&p| mirrored(p)).collect() };
        let (first, last) = (all(0), all(run.frame_count() - 1));
        // Where the block has its atoms in the end, drawn one by one from the hydrogens on the surface upwards.
        let site = layer::goal(round);
        let mut block: Vec<Vec3> = layer::during(round, 1)
            .iter()
            .chain(layer::below_rounds())
            .map(|a| Vec3::from(a.position) - site)
            .filter(|p| is_in_patch(*p))
            .collect();
        // The repeating cell and the mill tile have different edges.
        // Only replace lattice sites common to both, once each.
        let mut belongs = |at: Vec3| {
            let (i, p) =
                block.iter().enumerate().min_by(|(_, a), (_, b)| a.distance(at).total_cmp(&b.distance(at)))?;
            (p.distance(at) < 0.071).then(|| block.swap_remove(i))
        };
        // The drawn tool has its atoms in the same order.
        let drawn = pair_tool();
        let mut drawn = drawn.iter();
        let mut shown = Vec::new();
        for (index, at) in first.iter().enumerate() {
            let kind = match run.roles[index] {
                Role::Workpiece | Role::Anchor => {
                    if at.y < -0.06 {
                        (run.elements[index] == Element::C
                            && at.z.abs().max(at.x.abs() * 0.75f32.sqrt() + at.z.abs() * 0.5) < 0.295)
                            .then_some(Kind::Block(*at))
                    } else {
                        belongs(last[index]).map(Kind::Block)
                    }
                }
                role => {
                    let atom = drawn.next().expect("the drawn tool has at least as many atoms");
                    match atom.part {
                        Part::Pair => {
                            assert_eq!(role, Role::Payload, "the pair comes first");
                            Some(Kind::Pair(atom.at, belongs(last[index]).expect("pair site")))
                        }
                        // The drawn tool goes on where the recorded one was cut off.
                        Part::Cut => None,
                        _ => Some(Kind::Tool(atom.at, atom.paint)),
                    }
                }
            };
            shown.extend(kind.map(|kind| (index as u32, kind)));
        }
        assert!(block.is_empty(), "round {round} unmatched {block:?}");
        // Three non-collinear atoms on the fixed part of the handle.
        // Take the full change of basis, including the rotation from
        // the original tool model into the new loading orientation.
        let socket = |[a, b, c]: [Vec3; 3]| {
            let x = (b - a).normalize();
            let z = x.cross(c - a).normalize();
            Affine3A::from_mat3_translation(Mat3::from_cols(x, z.cross(x), z), a)
        };
        let collar = [6, 12, 24];
        let tool = pair_tool();
        let home = socket(collar.map(|n| tool[n + 2].at)).inverse();
        let slots = collar.map(|id| numbers.iter().position(|&n| n == id).unwrap());
        let grip = (0..run.frame_count())
            .map(|frame| {
                let driven = socket(slots.map(|n| mirrored(run.frame(frame)[n]))) * home;
                let (_, q, t) = driven.to_scale_rotation_translation();
                (q, t)
            })
            .collect();
        let lowest = heights.iter().copied().fold(f32::MAX, f32::min);
        let rise = heights.iter().map(|h| (h - lowest) * 0.1).collect();

        // Room for the atoms; their positions are filled in as they move. Until then, all are as far away as any of them gets: whether
        // they are in the picture is decided by that.
        let mut room = |atoms: usize, furthest: Vec3| {
            [0, 1, 2].map(|_| assets.atoms(vec![Atom::new(furthest, Paint::Carbon); atoms]))
        };
        let highest = first.iter().map(|at| at.length()).fold(0.0, f32::max);
        let atoms = room(shown.len(), Vec3::Y * highest);
        let tiles = room(ON_TILE, Vec3::new(PITCH, LAYER, ROW));
        Self { atoms, tiles, events, shown, rise, grip, numbers, run: Arc::new(run) }
    }

    /// Contacts visible at this instant. Test interpolated coordinates,
    /// including the instant at which the germanium lets go.
    pub(crate) fn contacts(&self, frame: &[Atom]) -> Vec<(Vec3, Vec3, Paint)> {
        let mut bonds = Vec::new();
        for (i, &(slot, _)) in self.shown.iter().enumerate() {
            let a = Vec3::from(frame[i].position);
            let id = self.numbers[slot as usize];
            for (j, &(other, _)) in self.shown[..i].iter().enumerate() {
                let k = other as usize;
                let b = Vec3::from(frame[j].position);
                let payload = self.run.roles[slot as usize] == Role::Payload || self.run.roles[k] == Role::Payload;
                let ge = id < 2 || self.numbers[k] < 2;
                let h = self.run.elements[slot as usize] == Element::H || self.run.elements[k] == Element::H;
                let cutoff = if h {
                    0.125
                } else if ge {
                    0.23
                } else {
                    0.175
                };
                if a.distance_squared(b) < cutoff * cutoff {
                    let color = match (payload, ge) {
                        (true, true) => Paint::Mustard,
                        (true, false) => Paint::Coral,
                        _ => Paint::Slate,
                    };
                    bonds.push((a, b, color));
                }
            }
        }
        bonds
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
        1.0 - ramp(-HANDING_OVER, 0.0, t01 - self.event("landed"))
    }

    /// The moment at which the tool is `rise` nanometres above its lowest place, on its way down or on its way up. While
    /// it rests there, `dwell` says how much of that time has passed. None if it is never so high.
    pub fn moment(&self, rise: f32, down: bool, dwell: f32) -> Option<f32> {
        const RESTING: f32 = 1e-7;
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

    /// Rigid pose of the entire holder relative to the landing site.
    pub fn holder(&self, t: f32, pose: Affine3A, share: f32) -> Affine3A {
        let at = t.clamp(0., 1.) * (self.grip.len() - 1) as f32;
        let (a, p) = self.grip[at as usize];
        let (b, q) = self.grip[(at as usize + 1).min(self.grip.len() - 1)];
        let (_, base, origin) = pose.to_scale_rotation_translation();
        Affine3A::from_rotation_translation(
            base.slerp(a.slerp(b, at.fract()), share),
            origin.lerp(p.lerp(q, at.fract()), share),
        )
    }

    /// How far a drum turns from where the tool is at its lowest until it is as high as it gets in the recording.
    pub fn leaves(&self) -> f32 {
        (1.0 - self.rise.last().unwrap() / DRUM).acos()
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
        let (pose, share) = instead.unwrap_or((Affine3A::IDENTITY, 1.));
        let grip = self.holder(t01, pose, share);
        let as_recorded = self.holder(t01, pose, 1.).inverse();
        let atom = |&(index, kind): &(u32, Kind)| {
            let index = index as usize;
            let recorded = hand.turn_around(mirrored(positions[index]));
            let turned = |drawn: Vec3, of_tool: f32| {
                let local = drawn.lerp(as_recorded.transform_point3(recorded), share);
                recorded.lerp(grip.transform_point3(local), of_tool)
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
                    let old_pair = (37..=46).contains(&self.numbers[index]);
                    let color = if is_hydrogen {
                        Paint::Hydrogen
                    } else if old_pair {
                        Paint::Mustard
                    } else {
                        paint
                    };
                    let mut atom = capped(at, color, paint);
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
        Recording::row(&mut Assets::default())
    }

    #[test]
    fn drawn_positions_follow_the_numbered_atoms_through_each_rest() {
        for rec in recorded() {
            let last = rec.run.frame_count() - 1;
            for n in 0..=last {
                let t = n as f32 / last as f32;
                let frame = rec.atoms_at(t, Paint::Block, Hand::AsFilmed, None, 1.);
                for (&(slot, _), atom) in rec.shown.iter().zip(&frame) {
                    let at = mirrored(rec.run.frame(n)[slot as usize]);
                    assert!(
                        at.distance(atom.position.into()) < 1e-5,
                        "atom {} frame {n}",
                        rec.numbers[slot as usize]
                    );
                }
            }
        }
    }

    #[test]
    fn the_seat_turns_with_the_driven_collar_and_returns() {
        let gap = recorded().pop().unwrap();
        let (start, _) = gap.grip[0];
        let (tilted, _) = gap.grip[217 - 211];
        assert!((start.angle_between(tilted).to_degrees() - 12.).abs() < 0.02);
        assert!(start.angle_between(gap.grip.last().unwrap().0) < 0.001);
        let tool = pair_tool();
        for (n, &(q, p)) in gap.grip.iter().enumerate() {
            for id in [6, 12, 24] {
                let slot = gap.numbers.iter().position(|&num| num == id).unwrap();
                let driven = mirrored(gap.run.frame(n)[slot]);
                let rigid = p + q * tool[id + 2].at;
                assert!(driven.distance(rigid) < 0.001, "collar {id} at frame {n}: {}", driven.distance(rigid));
            }
        }
    }

    #[test]
    fn three_new_contacts_then_four_on_the_first_lift() {
        let gap = recorded().pop().unwrap();
        for (n, feet, held) in [(216, 0, 2), (217, 3, 1), (218, 4, 0), (227, 4, 0)] {
            let t = (n - 211) as f32 / 16.;
            let frame = gap.atoms_at(t, Paint::Block, Hand::AsFilmed, None, 1.);
            let bonds = gap.contacts(&frame);
            let count = |paint| bonds.iter().filter(|b| b.2 == paint).count();
            assert_eq!(count(Paint::Coral), feet + 1, "including the internal pair bond at {n}");
            assert_eq!(count(Paint::Mustard), held, "Ge contacts at {n}");
        }
    }

    #[test]
    fn the_same_pairs_stand_either_side_of_the_gap() {
        let [first, second, gap]: [Recording; 3] = recorded().try_into().unwrap();
        for (round, landing) in [&first, &second, &gap].into_iter().enumerate() {
            let here = layer::goal(round);
            let count = |steps| {
                layer::during(round, steps)
                    .iter()
                    .filter(|a| {
                        let p = Vec3::from(a.position) - here;
                        a.look[0] == Paint::Block as u8 && p.y > 0.055 && is_in_patch(p)
                    })
                    .count()
            };
            let neighbours = if round == 2 { 4 } else { 0 };
            assert_eq!(count(0), neighbours);
            assert_eq!(count(1), neighbours + 2);
            if round < 2 {
                for id in [37 + 4 * round, 38 + 4 * round] {
                    let find = |rec: &Recording| {
                        rec.shown.iter().find(|(slot, _)| rec.numbers[*slot as usize] == id).unwrap().1
                    };
                    let Kind::Pair(_, laid) = find(landing) else { panic!("missing incoming atom {id}") };
                    let Kind::Block(prior) = find(&gap) else { panic!("missing neighbouring atom {id}") };
                    assert!((here + laid).distance(layer::goal(2) + prior) < 1e-5, "pair atom {id} changed sites");
                }
            }
        }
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
            let on_top = |at: &Vec3| at.y > 0.055;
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
                assert!(off < 0.071, "round {round}: atom {index} is {off} nm from {place}");
                let found = drawn.iter().position(|at| at == place);
                drawn.swap_remove(found.unwrap_or_else(|| panic!("round {round}: two atoms belong at {place}")));
            }
            assert!(drawn.is_empty(), "round {round}: nothing was calculated at {drawn:?}");
        }
    }
}
