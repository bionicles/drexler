//! Places to look at in a mill.

use apm_geom::mill::{AXES, DUCT, ROTORS, ROW, ROWS, TALL};
use glam::Vec3;

use super::{
    BAY, DRUMS, FLOOR, HELD, LAYER, LAYERS, LOADED, PITCH, SECTION, SURFACE,
    gas::{self, Roller, SETTLING, bound},
    has_work, latches, met, next_time, scrap,
};
use crate::layer::{Hand, Layer, Step, first_to_lay, in_the_open};

/// Depth of the front row of tools, from the middle of the drum.
const FRONT: f32 = 0.5 * (ROWS - 1) as f32 * ROW;
/// The section in which the last layer is laid.
pub(super) const LAYING: usize = 0;

/// Where a certain drum of a section is. Sections are counted from the hatch.
pub fn drum(section: usize, step: usize) -> f32 {
    super::drum(step) - SECTION * section as f32
}

/// Where a certain drum is at work.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// The section, and the drum there.
    pub section: usize,
    /// See above.
    pub step: usize,
}

impl Spot {
    fn todo(self, layer: &Layer) -> Step {
        *layer.steps(self.section).nth(self.step).expect("the section has that drum").1
    }

    /// Where the front row of its tools meets the block.
    pub fn meeting(self, layer: &Layer) -> Vec3 {
        let at = self.todo(layer).at;
        Vec3::new(drum(self.section, self.step), SURFACE + at.y, FRONT + at.z - 0.5 * ROW)
    }

    /// Pitches that the belt has to move until one of its tools has something to do, if it has moved so many, but not less than
    /// `least`.
    pub fn until_work(self, layer: &Layer, pitches: f64, least: f64) -> f64 {
        let step = self.todo(layer);
        let met = met(pitches, drum(self.section, self.step) - step.at.x);
        let next = (met + least).ceil() as i64;
        let tool = (next..).find(|tool| has_work(&step, *tool)).expect("some tool always has");
        tool as f64 - met
    }
}

/// A needle that jumps, and the first two lofts for scrap.
pub fn needle() -> Vec3 {
    scrap::needle()
}
/// See [`needle`].
pub fn lofts() -> [Vec3; 2] {
    scrap::lofts()
}

/// Where the last layer is laid on what a mill makes for latches, so many floors below: slots on the first, and rails on the
/// second.
pub fn latch_mill(floor: usize) -> Vec3 {
    Vec3::new(drum(LAYING, 2), 0.35 * LAYERS as f32 * LAYER + FLOOR - floor as f32 * latches::STOREY, FRONT)
}
/// Where rails are taken from one mill down to the next.
pub fn shaft() -> Vec3 {
    latches::shaft()
}

/// What happens to a block with a fault, and when: pitches that the belt has moved.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    /// The number of the block.
    pub block: i64,
    /// When a needle feels it.
    pub felt: f64,
    /// What happens to the block that failed before it: when it begins to be lifted, when a spare is in its place, when it is in
    /// the hatch on its way out, and when the next spare hangs ready.
    pub lifted: [f64; 4],
    /// The same for the first two of these, for one that failed soon after that, at the next gate.
    pub next: [f64; 2],
}

impl Fault {
    /// On the next block that gets to the needles when the belt has moved so many pitches.
    pub fn next(pitches: f64) -> Self {
        let (block, felt) = scrap::reading(pitches);
        let [lifted, next] = scrap::lifting(scrap::before(block));
        let ways = [0.0, scrap::LOWERED - scrap::LIFTED, scrap::IN_HATCH, scrap::READY];
        let [lifted, next] = [lifted, next].map(|start| ways.map(|way| start + f64::from(way / PITCH)));
        Self { block, felt, lifted, next: [next[0], next[1]] }
    }
}

/// Where the corner of a tile is when the tool of a drum of the last layer meets it.
fn corner_at(layer: &Layer, step: usize) -> f32 {
    drum(LAYING, step) - layer.pass(LAYING).steps[step].at.x
}

/// The first drum of the last layer that lays carbon and stands between two posts, with its roller and the wheels with takers.
pub fn roller() -> Vec3 {
    Vec3::new(drum(LAYING, in_the_open()), DRUMS + 2.6, FRONT)
}

/// The one that stands next to the sorting rotors.
pub fn first_roller() -> Vec3 {
    roller().with_x(drum(LAYING, first_to_lay()))
}

/// A molecule in the duct, on its way to a drum: the number of the tool that will take it, and its row.
#[derive(Clone, Copy, Debug)]
pub struct Molecule {
    drum: usize,
    tool: i64,
    row: i64,
}

impl Molecule {
    /// One on its way to one of the first drums that is worth following, when the belt has moved by `pitches`: for the next
    /// half a beat it stays close to the window, high up, and out from behind the posts.
    pub fn find(layer: &Layer, pitches: f64) -> Self {
        /// How far it should be from the middle of a post, nm.
        const CLEAR: f32 = 7.0;
        /// How many tools ahead to look, and how far from the first drum. The rest is too far away.
        const TOOLS: i64 = 40;
        const NEAR: f32 = 60.0;
        let first = Roller::first(layer, LAYING).axis.x;
        let of_drum = |roller: Roller| {
            let next = met(pitches - f64::from(LOADED), corner_at(layer, roller.index)).ceil() as i64
                + (HELD + SETTLING) as i64;
            let step = *roller.step;
            (next + 1..=next + TOOLS)
                .filter(move |tool| has_work(&step, next_time(*tool)))
                .flat_map(move |tool| (0..ROWS as i64).map(move |row| Self { drum: roller.index, tool, row }))
        };
        let worth = |molecule: &Self| {
            let at_worst = |at: Vec3| {
                let post = ((at.x / BAY).rem_euclid(1.0) - 0.5).abs() * BAY;
                let is_open = (DUCT[0] + DUCT[1] + 0.9..TALL - 0.9).contains(&at.y)
                    && post > CLEAR
                    && (at.x - first).abs() < NEAR;
                if is_open { at.z } else { at.z - 100.0 }
            };
            [0.0, 0.25, 0.5]
                .map(|later| at_worst(molecule.at(layer, pitches + later)))
                .into_iter()
                .fold(f32::MAX, f32::min)
        };
        Roller::between(layer, LAYING, [first, first + 2.0 * NEAR])
            .flat_map(of_drum)
            .max_by(|a, b| worth(a).total_cmp(&worth(b)))
            .expect("there are always some")
    }

    /// Where it is then.
    pub fn at(&self, layer: &Layer, pitches: f64) -> Vec3 {
        let there = [super::drum(self.drum); 2];
        let roller = Roller::between(layer, LAYING, there).next().expect("it feeds a drum");
        let since = (met(pitches - f64::from(LOADED), corner_at(layer, self.drum)) - self.tool as f64) as f32;
        let seed = gas::seed(self.tool, self.row, self.drum);
        let beats = pitches.rem_euclid(1e5) as f32;
        let hand = Hand::on(crate::layer::layers_below(LAYING));
        let at = bound(&roller, self.row as usize, since, seed, beats, hand).translation;
        Vec3::from(at) - Vec3::X * SECTION * LAYING as f32
    }
}

/// The middle of the sorting rotors for the last layer.
pub fn rotors() -> Vec3 {
    Vec3::new(gas::MIDDLE - SECTION * LAYING as f32, AXES, ROTORS[0])
}
