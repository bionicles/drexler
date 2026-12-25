//! Recorded molecular dynamics, played back by moving groups of atoms.

use std::{ops::Range, sync::Arc};

use apm_geom::{Atom, Paint, mill::STEPS};
use apm_md::{build::ridge_tool::Part, element::Element, structure::Role, traj::Trajectory};
use glam::{Affine3A, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::{
    ease::ramp,
    frame::{Assets, AtomsId},
    layer::Hand,
    library::{capped, mirrored, pair_tool, upright},
    wearing::Wearing,
};

/// A molecular dynamics run as the simulator leaves it.
#[derive(Clone, Debug)]
pub struct Footage {
    /// What it shows: `lay` or `etch`.
    pub name: String,
    /// Every position at every moment.
    pub run: Trajectory,
    /// Named moments, by frame.
    pub events: Vec<(String, usize)>,
    /// Where the recording leaves time out: the first frame after each cut, and the time then, ps.
    pub cuts: Vec<(usize, f32)>,
}

/// A recorded run of a tool that lays a pair next to another, played back inside the mill by moving groups of atoms.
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
    /// How far the tool is above its lowest place in every frame, nm.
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
    /// One of the block.
    Block,
    /// One that changes hands. The drawn tool has it here.
    Pair(Vec3),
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
    pub(crate) fn new(assets: &mut Assets, Footage { name, run, events, .. }: Footage) -> Self {
        let whole = (run.frame_count() - 1) as f32;
        let events = events.into_iter().map(|(event, frame)| (event, frame as f32 / whole)).collect();
        let first: Vec<Vec3> = run.frame(0).iter().map(|&p| mirrored(p)).collect();
        // The drawn tool has its atoms in the same order.
        let drawn = pair_tool();
        let mut drawn = drawn.iter();
        let mut shown = Vec::new();
        for (index, at) in first.iter().enumerate() {
            let kind = match run.roles[index] {
                Role::Workpiece | Role::Anchor => is_in_patch(*at).then_some(Kind::Block),
                role => {
                    let atom = drawn.next().expect("the drawn tool has at least as many atoms");
                    match atom.part {
                        Part::Pair => {
                            assert_eq!(role, Role::Payload, "{name}: the pair comes first");
                            Some(Kind::Pair(atom.at))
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
            Kind::Block => None,
            Kind::Pair(drawn) | Kind::Tool(drawn, _) => Some(first[index as usize] - drawn),
        });
        let shifts: Vec<Vec3> = shifts.collect();
        let shift = shifts.iter().sum::<Vec3>() / shifts.len() as f32;
        let furthest = shifts.iter().map(|other| other.distance(shift)).fold(0.0, f32::max);
        assert!(furthest < 0.12, "{name}: an atom of the tool starts {furthest} nm from where it is drawn");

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

        // Room for the atoms; their positions are filled in as they move.
        let mut room =
            |atoms: usize| [0, 1, 2].map(|_| assets.atoms(vec![Atom::new(Vec3::ZERO, Paint::Carbon); atoms]));
        let (atoms, tiles) = (room(shown.len()), room(2 * STEPS));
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

    /// How far the top of the tool has moved sideways at moment `t01` (0–1), nm.
    pub fn aside(&self, t01: f32) -> Vec3 {
        let at = t01.clamp(0.0, 1.0) * (self.aside.len() - 1) as f32;
        let before = at as usize;
        let after = (before + 1).min(self.aside.len() - 1);
        let moved = self.aside[before].lerp(self.aside[after], at.fract());
        Vec3::new(moved.x, 0.0, moved.y)
    }

    /// How far the tool comes down in the recording, nm.
    pub fn height(&self) -> f32 {
        self.rise[0].min(self.rise[self.rise.len() - 1])
    }

    /// The atoms at moment `t01` (0–1), nm, on a block of the given `paint`. The middle of the place where the pair belongs is
    /// above the origin, which is as high as the surface. A drawn tool, given by its pose, turns into the recorded one as the
    /// share that comes with it goes from 0 to 1.
    pub fn atoms_at(&self, t01: f32, paint: Paint, hand: Hand, instead: Option<(Affine3A, f32)>) -> Vec<Atom> {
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
                Kind::Pair(drawn) => Atom::new(turned(drawn, carried), Paint::Coral),
                Kind::Tool(drawn, paint) => capped(turned(drawn, 1.0), paint, Paint::Tool),
                Kind::Block => {
                    let is_hydrogen = self.run.elements[index] == Element::H;
                    let mut atom = capped(recorded, if is_hydrogen { Paint::Hydrogen } else { paint }, paint);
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

/// A recorded crumb of a block that turns into gas. Too long to show in full, so it consists of short stretches.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Dissolving {
    /// The atoms.
    pub atoms: AtomsId,
    /// The atoms of the piece of a block that wears down to the crumb.
    pub piece: AtomsId,
    /// The stretches: their frames, and the time at the first one, ps.
    stretches: Vec<(Range<usize>, f32)>,
    /// Every position at every moment. Stored apart from the other handles.
    #[serde(skip)]
    pub run: Arc<Trajectory>,
    /// How that piece wears away. Worked out from the recording.
    #[serde(skip)]
    pub wearing: Arc<Wearing>,
}

/// A moment of [`Dissolving`].
#[derive(Clone, Debug)]
pub struct Scene {
    /// The atoms, nm from the middle, if they are to be drawn at `size` times their usual scale.
    pub atoms: Vec<Atom>,
    /// How large the atoms are, as a share of their real size: they shrink before a cut, and grow back in their new
    /// places, so that nobody takes the jump for motion.
    pub size: f32,
}

/// Gas is left out if it is nearer to the window than this, nm from the middle, unless it touches what is left.
pub const CUT: f32 = 0.3;

impl Dissolving {
    /// Share of a stretch in which atoms grow, and in which they shrink again.
    const BLINK: f32 = 0.07;

    pub(crate) fn new(assets: &mut Assets, Footage { run, cuts, .. }: Footage) -> Self {
        let starts = || std::iter::once((0, 0.0)).chain(cuts.iter().copied());
        let ends = cuts.iter().map(|(frame, _)| *frame).chain([run.frame_count()]);
        let stretches = starts().zip(ends).map(|((from, time), to)| (from..to, time)).collect();
        let atoms = assets.atoms(vec![Atom::new(Vec3::ZERO, Paint::Carbon); run.atom_count()]);
        let piece = assets.atoms(Wearing::room());
        let mut dissolving = Self { atoms, piece, stretches, run: Arc::new(run), wearing: Arc::default() };
        dissolving.prepare();
        dissolving
    }

    /// Works out what comes before the recording.
    pub(crate) fn prepare(&mut self) {
        self.wearing = Arc::new(Wearing::around(&self.run));
    }

    /// What there is at `t01` of the way (0–1) through all stretches, with atoms `large` times their real size or less.
    /// Of the gas that was let in, there is only a share of `gas` of that size, and none that would hide the rest. Carbon has the `paint` of the block while
    /// it is held by three others or more.
    pub fn at(&self, t01: f32, large: f32, gas: f32, paint: Paint) -> Scene {
        let count = self.stretches.len();
        let (number, within) = self.locate(t01);
        let frames = &self.stretches[number].0;
        let frame = frames.start as f32 + within * (frames.len() - 1) as f32;
        let grown = if number == 0 { 1.0 } else { ramp(0.0, Self::BLINK, within) };
        let left = if number + 1 == count { 1.0 } else { 1.0 - ramp(1.0 - Self::BLINK, 1.0, within) };
        let size = (large * grown * left).max(1e-3);

        let mut positions = Vec::with_capacity(self.run.atom_count());
        self.run.sample(frame / (self.run.frame_count() - 1) as f32, &mut positions);
        let carbons: Vec<Vec3> = (positions.iter().zip(&self.run.elements))
            .filter(|(_, element)| **element == Element::C)
            .map(|(p, _)| Vec3::from(*p))
            .collect();
        /// Å.
        const BOND: f32 = 1.9;
        /// How far from any carbon gas may be in front of it, Å.
        const CLEAR: f32 = 2.6;
        let near = |p: Vec3, reach: f32| carbons.iter().filter(move |q| q.distance_squared(p) < reach * reach);
        let is_held = |p: Vec3| near(p, BOND).count() > 3;
        let atom = |(index, p): (usize, &[f32; 3])| {
            // What was let in as gas is not part of the block.
            let is_gas = self.run.roles[index] == Role::Payload;
            let is_in_the_way = is_gas && upright(*p).z > CUT && near(Vec3::from(*p), CLEAR).next().is_none();
            if is_gas && gas <= 0.0 || is_in_the_way {
                return Atom::new(Vec3::ZERO, Paint::Carbon);
            }
            let kind = match self.run.elements[index] {
                Element::H => Paint::Hydrogen,
                _ if is_held(Vec3::from(*p)) => paint,
                _ => Paint::Carbon,
            };
            // Å.
            const CAPPED: f32 = 1.4;
            let owner = match near(Vec3::from(*p), CAPPED).next() {
                Some(carbon) if is_held(*carbon) => paint,
                _ if is_gas => Paint::Hydrogen,
                _ => Paint::Carbon,
            };
            capped(upright(*p) / size, kind, owner)
        };
        Scene { atoms: positions.iter().enumerate().map(atom).collect(), size }
    }

    /// Time since the start at `t01`, ps.
    pub fn time(&self, t01: f32) -> f32 {
        let (number, within) = self.locate(t01);
        self.stretches[number].1 + within * self.length(number)
    }

    /// How many picoseconds pass while the recording is played, without what has been left out.
    pub fn shown(&self) -> f32 {
        (0..self.stretches.len()).map(|number| self.length(number)).sum()
    }

    fn length(&self, number: usize) -> f32 {
        (self.stretches[number].0.len() - 1) as f32 * self.run.frame_dt_fs * 1e-3
    }

    /// The stretch that is played at `t01`, and how much of it has passed.
    fn locate(&self, t01: f32) -> (usize, f32) {
        let along = t01.clamp(0.0, 1.0) * self.stretches.len() as f32;
        let number = (along as usize).min(self.stretches.len() - 1);
        (number, along - number as f32)
    }
}

#[cfg(test)]
mod tests {
    use apm_geom::mill::LAYER;

    use super::*;

    /// A run of atoms that all move by a nanometre per frame, and by ten where time has been left out.
    fn dissolving() -> Dissolving {
        let some_atoms = apm_md::build::slab(3.0, 1);
        let mut run = Trajectory::new(&some_atoms, 100.0);
        for frame in 0..30 {
            let height = 10.0 * f64::from(frame + 9 * (frame / 10));
            run.push(&vec![glam::DVec3::Z * height; some_atoms.atoms.len()], Default::default());
        }
        let cuts = vec![(10, 50.0), (20, 70.0)];
        Dissolving::new(&mut Assets::default(), Footage { name: "etch".into(), run, events: vec![], cuts })
    }

    fn recorded() -> Recording {
        let about = include_str!("../../../web/assets/md/lay.json");
        let about: apm_md::scenario::laying::About = serde_json::from_str(about).unwrap();
        let events = about.events.into_iter().map(|event| (event.name, event.frame)).collect();
        let run = Trajectory::from_bytes(include_bytes!("../../../web/assets/md/lay.apmt")).unwrap();
        Recording::new(&mut Assets::default(), Footage { name: "lay".into(), run, events, cuts: vec![] })
    }

    /// Also while the tool is drawn as it is elsewhere, and not as it was recorded.
    #[test]
    fn the_pair_comes_with_the_tool_and_stays_on_the_surface() {
        let recording = recorded();
        let tool = Affine3A::from_translation(Vec3::Y);
        let heights = |t01: f32, share: f32| -> Vec<f32> {
            let atoms = recording.atoms_at(t01, Paint::Block, Hand::AsFilmed, Some((tool, share)));
            let pair = atoms.iter().filter(|atom| atom.look[0] == Paint::Coral as u8);
            pair.map(|atom| atom.position[1]).collect()
        };
        for share in [0.0, 0.5, 1.0] {
            let end = heights(1.0, share);
            // It has only just lain down, leans to one side and trembles.
            assert!(end.len() == 2 && end.iter().all(|y| (y - LAYER).abs() < 0.05), "{share}: {end:?}");
            // Nor does the tool drag it along on its way up, whichever way that is drawn.
            let released = heights(recording.event("released"), share);
            assert!(released.iter().all(|y| *y < 0.3), "{share}: {released:?}");
        }
        assert!(heights(0.0, 0.0).iter().all(|height| *height > 0.9));
    }

    /// Recorded atoms take the place of drawn ones in the top of a block. If they did not lie exactly where those were, there
    /// would be a gap around them.
    #[test]
    fn recorded_diamond_lies_just_like_drawn_diamond() {
        let recording = recorded();
        let layer = crate::layer::Layer::planned();
        let step = (0..STEPS).find(|step| crate::layer::is_filmed(*step)).expect("one is like the recording");
        let at = layer.pass(crate::layer::CROWN).steps[step].at.with_y(0.0);
        let mut found = 0;
        for &(index, kind) in &recording.shown {
            if matches!(kind, Kind::Block) && recording.run.elements[index as usize] == Element::C {
                let p = mirrored(recording.run.frame(0)[index as usize]);
                let off = crate::layer::off_lattice(at + p, step);
                // A pair at the open end of a row leans to one side.
                let most = if p.y > 0.05 { 0.06 } else { 0.03 };
                assert!(off < most, "{p} is {off} nm from the nearest drawn atom");
                found += 1;
            }
        }
        assert!(found > 12, "only {found} atoms");
    }

    #[test]
    fn nothing_moves_across_a_cut_while_it_can_be_seen() {
        let run = dissolving();
        let height = |scene: &Scene| scene.atoms[0].position[1] * scene.size;
        let scenes: Vec<Scene> = (0..=3000).map(|n| run.at(n as f32 / 3000.0, 1.0, 1.0, Paint::Block)).collect();
        for pair in scenes.windows(2) {
            let moved = (height(&pair[1]) - height(&pair[0])).abs();
            assert!(
                moved < 0.02 || pair[0].size.min(pair[1].size) < 0.02,
                "moved by {moved} at size {}",
                pair[0].size
            );
        }
        assert_eq!((scenes[0].size, scenes[3000].size), (1.0, 1.0));
        let times: Vec<f32> = (0..=3000).map(|n| run.time(n as f32 / 3000.0)).collect();
        assert!(times.is_sorted() && times[0] == 0.0);
        assert!((times[3000] - 70.9).abs() < 1e-3 && (run.shown() - 2.7).abs() < 1e-3);
    }
}
