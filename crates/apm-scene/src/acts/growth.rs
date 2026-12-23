//! Blocks from blocks: twenty-seven cubes make one, five times over, from two nanometres to a microblock.

use apm_geom::{Paint, recipe::cell_paint};
use glam::{Affine3A, Vec3};

use super::Act;
use crate::{
    ease::{linstep, ramp, smoother},
    frame::{Form, Frame, Instance},
    library::{Kits, NANOBLOCK},
    shot::{Orbit, Shot, Viewport},
    story::Status,
    timeline::Cues,
};

/// Levels of assembly from nanoblock to microblock: 1.8 nm × 3⁵ = 437 nm.
const LEVELS: usize = 5;
/// The cell that is already there when the other 26 arrive: bottom, right, front.
const SEED: [usize; 3] = [2, 0, 2];
/// What the finished microblock is.
const MICROBLOCK: Paint = Paint::Motor;
/// Root-mean-square thermal displacement per axis of atoms in diamond, nm.
const JIGGLE: f32 = 0.0042;

/// Plays the "Blocks from blocks" chapter up to the finished microblock.
pub struct Growth {
    first: f32,
    last: f32,
}

impl Growth {
    /// Fits the five assemblies to the narration.
    pub fn new(cues: &Cues) -> Self {
        Self { first: cues.start("cube") - 0.5, last: cues.end("micro") - 0.5 }
    }

    /// Paint of the seed block at each level, found by walking down from the microblock.
    fn seed_paint(level: usize) -> Paint {
        (level..LEVELS).fold(MICROBLOCK, |paint, _| cell_paint(paint, SEED))
    }
}

/// Offset from the centre of a block to the centre of one of its cells, in units of the cell's side.
fn cell_offset(at: [usize; 3]) -> Vec3 {
    Vec3::from(at.map(|index| index as f32 - 1.0))
}

impl Act for Growth {
    fn entrances(&self, _: &Cues) -> Vec<f32> {
        vec![self.first]
    }

    fn compose(&self, t: f32, kits: &Kits, view: &Viewport, orbit: &Orbit, out: &mut Frame) -> Status {
        // Levels done, fraction included. Assembly runs in the first part of each level's time.
        let progress = LEVELS as f32 * linstep(self.first, self.last, t);
        let level = (progress.floor() as usize).min(LEVELS - 1);
        let within = progress - level as f32;

        // All lengths below are in units of the current block's side, which triples at each level.
        let zoom_out = smoother(within);
        let grown = 3f32.powf(zoom_out);
        // The new, larger block is centred elsewhere; glide there as the view widens.
        let center = -cell_offset(SEED) * (grown - 1.0) / 2.0;
        let shot = Shot::new(center, Vec3::splat(0.78 * grown), [32.0, 34.0], [24.0, 26.0]);
        let (eye, camera, _) = shot.frame(view, orbit);
        out.camera = camera;

        let whole = Self::seed_paint(level + 1);
        for cell in 0..27 {
            let at = [cell % 3, cell / 3 % 3, cell / 9];
            let home = cell_offset(at) - cell_offset(SEED);
            // Bottom layer first, each block a little after the one before.
            let turn = (at[1] * 9 + at[2] * 3 + (2 - at[0])) as f32 / 26.0;
            let arrival = if at == SEED { 1.0 } else { ramp(0.02 + 0.55 * turn, 0.27 + 0.55 * turn, within) };
            if arrival <= 0.0 {
                continue;
            }
            // Down from above, out of frame, so nothing has to pass through anything.
            let approach = Vec3::new(0.35 * cell_offset(at).x, 5.0, 0.35 * cell_offset(at).z) * (1.0 - arrival);
            let place = Affine3A::from_translation(home + approach - eye);
            let paint = cell_paint(whole, at);
            block(kits, out, &Cell { level, within, place, paint, is_seed: at == SEED, number: cell as u32 });
        }

        let side = f64::from(NANOBLOCK) * 1e-9 * 3f64.powi(level as i32);
        let width = 2.0 * (0.5 * camera.fov_y).tan() * view.aspect * camera.focus;
        Status {
            view_width: f64::from(width) * side,
            place: match level {
                0 => "Nanoblocks".into(),
                n if n + 1 < LEVELS => format!("Join {} of {LEVELS}", n + 1),
                _ => "Microblock".into(),
            },
            hertz: None,
            parallel: None,
            clock: 1e-7,
            style: None,
            legend: Vec::new(),
        }
    }
}

/// One of the 27 blocks being joined.
struct Cell {
    level: usize,
    /// Progress through the level, 0–1.
    within: f32,
    /// Pose of a unit cube.
    place: Affine3A,
    paint: Paint,
    /// Whether it is the block made at the level before.
    is_seed: bool,
    number: u32,
}

/// Draws a block: as atoms at the first level, as a cube of cubes above that. A block that has just been
/// made is still its 27 pieces; they sink into a smooth cube that swells out from under them.
fn block(kits: &Kits, out: &mut Frame, cell: &Cell) {
    if !cell.is_seed || cell.level == 0 {
        return piece(kits, out, cell.level, cell.place, cell.paint, cell.number, 1.0);
    }
    let swap = ramp(0.0, 0.5, cell.within);
    if swap < 1.0 {
        for number in 0..27 {
            let at = [number % 3, number / 3 % 3, number / 9];
            let third = Affine3A::from_scale(Vec3::splat(1.0 / 3.0)) * Affine3A::from_translation(cell_offset(at));
            let paint = cell_paint(cell.paint, at);
            // In the end they are small enough for the cube's bevelled edges to cover them.
            piece(kits, out, cell.level - 1, cell.place * third, paint, number as u32, 1.0 - 0.08 * swap);
        }
    }
    // Atoms stick out, so the first cube has to start from deeper inside.
    let start = if cell.level == 1 { 0.80 } else { 0.97 };
    // Its joints begin as bold as the gaps were, then settle.
    let seams = Instance::BOLD - (Instance::BOLD - 1.0) * ramp(0.3, 0.8, cell.within);
    let pose = cell.place * Affine3A::from_scale(Vec3::splat(start + (1.0 - start) * swap));
    out.draw(kits.cubes[0].mixed, Instance::new(pose).paint(cell.paint).seams(seams).tag(cell.number));
}

/// Draws one block, `size` times a unit across, as what it is made of at its level.
fn piece(kits: &Kits, out: &mut Frame, level: usize, place: Affine3A, paint: Paint, number: u32, size: f32) {
    if level == 0 {
        let pose = place * Affine3A::from_scale(Vec3::splat(size / NANOBLOCK));
        out.draw_atoms(kits.mill.nanoblock, Form::Ball, [Instance::of_atoms(pose, JIGGLE, number).paint(paint)]);
    } else {
        let pose = place * Affine3A::from_scale(Vec3::splat(size));
        out.draw(kits.cubes[0].mixed, Instance::new(pose).paint(paint).tag(number));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_joins_reach_a_microblock_of_half_a_micron() {
        let side = NANOBLOCK * 3f32.powi(LEVELS as i32);
        assert!((400.0..500.0).contains(&side), "{side} nm");
    }

    #[test]
    fn a_finished_block_is_the_next_seed() {
        for level in 0..LEVELS {
            assert_eq!(cell_paint(Growth::seed_paint(level + 1), SEED), Growth::seed_paint(level));
        }
    }
}
