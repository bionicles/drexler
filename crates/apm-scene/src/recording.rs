//! Recorded molecular dynamics, played back by moving groups of atoms.

use std::{ops::Range, sync::Arc};

use apm_geom::{Atom, Paint};
use apm_md::{element::Element, structure::Role, traj::Trajectory};
use glam::{Affine3A, Vec3};
use serde::{Deserialize, Serialize};

use crate::{
    ease::ramp,
    frame::{Assets, AtomsId},
    library::{CAP, capped, catch_at_rest, tool_at_rest, upright},
    wearing::Wearing,
};

/// A molecular dynamics run as the simulator leaves it.
#[derive(Clone, Debug)]
pub struct Footage {
    /// What it shows: `abstract`, `place` or `etch`.
    pub name: String,
    /// Every position at every moment.
    pub run: Trajectory,
    /// Named moments, by frame.
    pub events: Vec<(String, usize)>,
    /// Where the recording leaves time out: the first frame after each cut, and the time then, ps.
    pub cuts: Vec<(usize, f32)>,
}

/// A recorded run of a tool on diamond, played back inside the mill by moving groups of atoms.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recording {
    /// What it shows: `abstract` or `place`.
    pub name: String,
    /// The atoms, three times: tools follow each other so closely that this many can be at work at once.
    pub atoms: [AtomsId; 3],
    /// The surface as the recording leaves it, without the tool.
    pub after: AtomsId,
    /// Named moments, as fractions of the whole.
    pub events: Vec<(String, f32)>,
    /// Which atoms to show: all but those so far from the middle that the drawn surface takes over.
    shown: Vec<u32>,
    /// Where the atoms of the drawn tool are, with what it carries, in the order of `shown`. Nothing for the rest.
    drawn: Vec<Option<Vec3>>,
    /// How far the tool is above its lowest place in every frame, nm.
    rise: Vec<f32>,
    /// Every position at every moment. Stored apart from the other handles.
    #[serde(skip)]
    pub run: Arc<Trajectory>,
}

/// Half the width of the hexagon in which recorded atoms take the place of the drawn surface, nm: the one that the tool
/// meets and its six neighbours. Those further out hardly move.
pub const PATCH: f32 = 0.30;

impl Recording {
    pub(crate) fn new(assets: &mut Assets, Footage { name, run, events, .. }: Footage) -> Self {
        let whole = (run.frame_count() - 1) as f32;
        let events = events.into_iter().map(|(event, frame)| (event, frame as f32 / whole)).collect();
        let first: Vec<Vec3> = run.frame(0).iter().map(|&p| upright(p)).collect();
        let near = |p: Vec3| (p.x.abs() * 0.75f32.sqrt() + p.z.abs() * 0.5).max(p.z.abs()) < PATCH;
        let moves = |index: usize| run.roles[index] == Role::Tool || run.roles[index] == Role::Payload;
        let shown: Vec<u32> = (0..first.len()).filter(|&n| moves(n) || near(first[n])).map(|n| n as u32).collect();

        // The top of the tool goes just where the simulation drove it.
        let top = (0..first.len()).filter(|&n| moves(n)).map(|n| first[n].y).fold(f32::MIN, f32::max);
        let held: Vec<usize> = (0..first.len()).filter(|&n| moves(n) && first[n].y > top - 0.2).collect();
        let height = |frame: usize| held.iter().map(|&n| run.frame(frame)[n][2]).sum::<f32>() / held.len() as f32;
        let heights: Vec<f32> = (0..run.frame_count()).map(|frame| 0.1 * height(frame)).collect();
        let lowest = heights.iter().copied().fold(f32::MAX, f32::min);
        let rise = heights.iter().map(|height| height - lowest).collect();

        // Room for the atoms; their positions are filled in as they move.
        let atoms = [0, 1, 2].map(|_| assets.atoms(vec![Atom::new(Vec3::ZERO, Paint::Carbon); shown.len()]));
        // A carbon pair that is placed comes with the tool; a hydrogen that is pulled off does not.
        let of_tool = |index: usize| run.roles[index] == Role::Tool || (name == "place" && moves(index));
        let mut rest = tool_at_rest().into_iter();
        let drawn = |&n: &u32| match n as usize {
            index if of_tool(index) => rest.next(),
            index => moves(index).then(catch_at_rest),
        };
        let drawn: Vec<_> = shown.iter().map(drawn).collect();
        assert!(rest.next().is_none(), "{name}: the recorded tool lacks atoms of the drawn one");
        // Each atom of the one has to turn into the same atom of the other, or the change would show.
        let away = |(&n, drawn): (&u32, &Option<Vec3>)| {
            drawn.filter(|_| of_tool(n as usize)).map(|drawn| first[n as usize] - drawn)
        };
        let shifts: Vec<Vec3> = shown.iter().zip(&drawn).filter_map(away).collect();
        let shift = shifts.iter().sum::<Vec3>() / shifts.len() as f32;
        let furthest = shifts.iter().map(|other| other.distance(shift)).fold(0.0, f32::max);
        assert!(furthest < 0.12, "{name}: an atom of the tool starts {furthest} nm from where it is drawn");
        let mut recording =
            Self { name, atoms, after: AtomsId(0), events, shown, drawn, rise, run: Arc::new(run) };
        let surface = |atom: &Atom| atom.position[1] < 0.35 && atom.look[0] != Paint::Tool as u8;
        let left: Vec<Atom> = recording.atoms_at(1.0, Paint::Block, None).into_iter().filter(surface).collect();
        recording.after = assets.atoms(left);
        recording
    }

    /// When something happens, as a fraction of the whole recording.
    pub fn event(&self, name: &str) -> f32 {
        let found = self.events.iter().find(|(event, _)| event == name);
        found.unwrap_or_else(|| panic!("{} has no event {name}", self.name)).1
    }

    /// How much of what moves from one to the other belongs to the tool at moment `t01`, 0–1: carbon until it has bonded
    /// to the surface, and hydrogen from when it has let go of it.
    fn carried(&self, t01: f32) -> f32 {
        const HANDING_OVER: f32 = 0.04;
        let since = |event: &str| ramp(0.0, HANDING_OVER, t01 - self.event(event));
        if self.name == "place" { 1.0 - since("payload_bonded") } else { since("h_transfer") }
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

    /// How far the tool comes down in the recording, nm.
    pub fn height(&self) -> f32 {
        self.rise[0].min(self.rise[self.rise.len() - 1])
    }

    /// The atoms at moment `t01` (0–1), nm, on a block of the given `paint`. The carbon in the middle of the surface is at
    /// the origin. A drawn tool, given by its pose, turns into the recorded one as the share that comes with it goes from 0
    /// to 1.
    pub fn atoms_at(&self, t01: f32, paint: Paint, instead: Option<(Affine3A, f32)>) -> Vec<Atom> {
        let mut positions = Vec::with_capacity(self.run.atom_count());
        self.run.sample(t01, &mut positions);
        let carried = self.carried(t01);
        let atom = |(&index, drawn): (&u32, &Option<Vec3>)| {
            let index = index as usize;
            let (element, role) = (self.run.elements[index], self.run.roles[index]);
            let mut position = upright(positions[index]);
            if let (Some((pose, share)), Some(drawn)) = (instead, drawn) {
                let of_tool = if role == Role::Payload { carried } else { 1.0 };
                position = position.lerp(pose.transform_point3(*drawn), (1.0 - share) * of_tool);
            }
            let (own, owner) = match role {
                Role::Payload => (Paint::Coral, Paint::Coral),
                Role::Tool => (Paint::Tool, Paint::Tool),
                Role::Workpiece | Role::Anchor => (paint, paint),
            };
            let own = if element == Element::H && role != Role::Payload { Paint::Hydrogen } else { own };
            let mut atom = capped(position, own, owner);
            if role != Role::Tool && role != Role::Payload && element != Element::H {
                // As dark as the drawn pattern makes atoms this deep.
                let depth = CAP - position.y;
                atom.look[1] = (255.0 * (1.0 - 2.2 * depth).clamp(0.25, 1.0)) as u8;
            }
            atom
        };
        self.shown.iter().zip(&self.drawn).map(atom).collect()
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

    fn recorded(name: &str, run: &[u8], about: &str) -> Recording {
        let about: serde_json::Value = serde_json::from_str(about).unwrap();
        let event = |event: &serde_json::Value| {
            (event["name"].as_str().unwrap().into(), event["frame"].as_u64().unwrap() as usize)
        };
        let events = about["events"].as_array().unwrap().iter().map(event).collect();
        let run = Trajectory::from_bytes(run).unwrap();
        Recording::new(&mut Assets::default(), Footage { name: name.into(), run, events, cuts: vec![] })
    }

    /// Also while the tool is drawn as it is elsewhere, and not as it was recorded.
    #[test]
    fn carbon_stays_on_the_surface_and_hydrogen_leaves_with_the_tool() {
        let place = recorded(
            "place",
            include_bytes!("../../../web/assets/md/place.apmt"),
            include_str!("../../../web/assets/md/place.json"),
        );
        let pull = recorded(
            "abstract",
            include_bytes!("../../../web/assets/md/abstract.apmt"),
            include_str!("../../../web/assets/md/abstract.json"),
        );
        let tool = Affine3A::from_translation(Vec3::Y);
        let heights = |recording: &Recording, t01: f32, share: f32| -> Vec<f32> {
            let atoms = recording.atoms_at(t01, Paint::Block, Some((tool, share)));
            let carried = |atom: &&Atom| atom.look[0] == Paint::Coral as u8;
            atoms.iter().filter(carried).map(|atom| atom.position[1]).collect()
        };
        for share in [0.0, 0.5, 1.0] {
            assert!(heights(&place, 1.0, share).iter().all(|height| (0.0..0.4).contains(height)), "{share}");
            assert!(heights(&pull, 0.0, share).iter().all(|height| (0.0..0.2).contains(height)), "{share}");
        }
        assert_eq!((heights(&place, 0.0, 0.0).len(), heights(&pull, 1.0, 0.0).len()), (2, 1));
        assert!(heights(&place, 0.0, 0.0).iter().chain(&heights(&pull, 1.0, 0.0)).all(|height| *height > 0.8));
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
