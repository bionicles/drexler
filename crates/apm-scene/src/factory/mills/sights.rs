//! Places to look at in the last section of a mill.

use apm_geom::mill::{AXES, ROTORS, ROW, ROWS};
use glam::Vec3;

use super::{
    BAY, DRUMS, FIRST, HELD, ROLLERS, SURFACE, drum,
    gas::{self, Roller, SETTLING, bound},
    met,
};
use crate::layer::{Deed, Layer, shift};

/// Depth of the front row of tools, from the middle of the drum.
const FRONT: f32 = 0.5 * (ROWS - 1) as f32 * ROW;

/// Where the front row of tools of a certain drum meets the block.
pub fn meeting(layer: &Layer, step: usize) -> Vec3 {
    let at = layer.steps[step].at;
    Vec3::new(drum(step), SURFACE + at.y, FRONT + at.z - 0.5 * ROW)
}

/// Pitches that the belt has to move until a tool of that drum meets a block again, when it has moved so many.
pub fn until_met(layer: &Layer, step: usize, pitches: f64) -> f64 {
    1.0 - met(pitches, corner_at(layer, step)).rem_euclid(1.0)
}

/// Where the corner of a tile is when the tool of a drum meets it.
fn corner_at(layer: &Layer, step: usize) -> f32 {
    drum(step) - layer.steps[step].at.x - shift(super::LAYERS - 1)
}

/// The place where a roller hands molecules to the first drum that lays carbon.
pub fn roller(layer: &Layer) -> Vec3 {
    let step = first(layer);
    Vec3::new(drum(step), 0.5 * (ROLLERS + DRUMS), FRONT)
}

/// The first drum that lays carbon.
fn first(layer: &Layer) -> usize {
    layer.steps.iter().position(|step| step.deed == Deed::Lay).expect("some lay carbon")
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
        let of_drum = |roller: Roller| {
            let next = met(pitches + 0.5, corner_at(layer, roller.index)).ceil() as i64 + (HELD + SETTLING) as i64;
            (next + 1..=next + TOOLS)
                .flat_map(move |tool| (0..ROWS as i64).map(move |row| Self { drum: roller.index, tool, row }))
        };
        let worth = |molecule: &Self| {
            let at_worst = |at: Vec3| {
                let post = ((at.x / BAY).rem_euclid(1.0) - 0.5).abs() * BAY;
                let is_open = (8.0..11.0).contains(&at.y) && post > CLEAR && (at.x - FIRST).abs() < NEAR;
                if is_open { at.z } else { at.z - 100.0 }
            };
            [0.0, 0.25, 0.5]
                .map(|later| at_worst(molecule.at(layer, pitches + later)))
                .into_iter()
                .fold(f32::MAX, f32::min)
        };
        Roller::between(layer, FIRST, FIRST + 2.0 * NEAR)
            .flat_map(of_drum)
            .max_by(|a, b| worth(a).total_cmp(&worth(b)))
            .expect("there are always some")
    }

    /// Where it is then.
    pub fn at(&self, layer: &Layer, pitches: f64) -> Vec3 {
        let roller = Roller::between(layer, drum(self.drum), drum(self.drum)).next().expect("it feeds a drum");
        let since = (met(pitches + 0.5, corner_at(layer, self.drum)) - self.tool as f64) as f32;
        let seed = gas::seed(self.tool, self.row, self.drum);
        let beats = pitches.rem_euclid(1e5) as f32;
        bound(&layer.steps, &roller, self.row as usize, since, seed, beats).translation.into()
    }
}

/// The middle of the sorting rotors.
pub fn rotors() -> Vec3 {
    Vec3::new(gas::MIDDLE, AXES, ROTORS[0])
}
