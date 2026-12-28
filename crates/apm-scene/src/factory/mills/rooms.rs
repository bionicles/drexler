//! Rooms of a mill that do not look like all others, because something passes through their floors or walls.

use apm_geom::machines::{BEAM, WALL};

use super::*;

/// What such a room has.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shell {
    pub floor: bool,
    pub ceiling: bool,
    /// Whether a beam runs along its front, below the ceiling.
    pub front: bool,
    /// Whether beams run across at both of its ends, on the floor and below the ceiling.
    pub across: [[bool; 2]; 2],
    pub hatch: Option<Hatch>,
}

/// A way through the back wall. It reaches up to the ceiling.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hatch {
    /// Half its width, and the height of its sill, nm.
    pub half: f32,
    pub sill: f32,
    /// What is around it.
    pub paint: Paint,
    /// Whether nobody can see what is behind it.
    pub is_dark: bool,
}

/// How thick the bars around a hatch are, nm.
const SURROUND: f32 = 0.9;

impl Painter<'_> {
    /// Draws the room in this bay. Its bars end where others begin: where two filled the same corner, their faces would
    /// flicker.
    pub(super) fn shell(&mut self, bay: &Place, shell: Shell, haze: f32, warmth: f32) {
        let (tall, deep) = (0.5 * HEIGHT, 0.5 * DEPTH);
        let v = Vec3::new;
        let mut number = slot::SHELL;
        let mut wall = |low: Vec3, high: Vec3, paint: Paint, haze: f32| {
            number += 100;
            let slab = bay.instance(number, span(low, high)).paint(paint).haze(haze).heat(warmth);
            self.out.draw(self.kits.mill.slab, slab);
        };
        let back = [-deep, WALL - deep];
        if let Some(Hatch { half, sill, paint, is_dark }) = shell.hatch {
            let ([half, sill], thick) = ([half, sill].map(|length| length / BAY), SURROUND / BAY);
            wall(v(-0.5, -tall, back[0]), v(0.5, sill, back[1]), Paint::Wall, haze);
            let front = back[1] + 0.5 * thick;
            wall(v(-half - thick, sill - thick, back[1]), v(half + thick, sill, front), paint, haze);
            for side in [-1.0, 1.0] {
                let beside = |from: f32, to: f32| [(side * from).min(side * to), (side * from).max(side * to)];
                let [from, to] = beside(half, 0.5);
                wall(v(from, sill, back[0]), v(to, tall, back[1]), Paint::Wall, haze);
                let [from, to] = beside(half, half + thick);
                wall(v(from, sill, back[1]), v(to, tall - WALL, front), paint, haze);
            }
            if is_dark {
                wall(v(-half, sill, back[0] - 0.002), v(half, tall, back[0]), Paint::Wall, 1.0);
            }
        } else {
            wall(v(-0.5, -tall, back[0]), v(0.5, tall, back[1]), Paint::Wall, haze);
        }
        if shell.ceiling {
            wall(v(-0.5, tall - WALL, back[1]), v(0.5, tall, deep - 0.002), Paint::Slate, haze);
        }
        if shell.floor {
            wall(v(-0.5, -tall, back[1]), v(0.5, WALL - tall, deep - 0.002), Paint::Floor, haze);
        }
        let [within, behind] = [0.5 - BEAM, deep - BEAM];
        if shell.front {
            wall(v(-within, tall - BEAM, behind), v(within, tall, deep), Paint::Ivory, haze);
        }
        for (end, [below, above]) in [-1.0, 1.0].into_iter().zip(shell.across) {
            let x = [0.5 * end, within * end];
            let (from, to) = (x[0].min(x[1]), x[0].max(x[1]));
            for z in [-deep, behind] {
                wall(v(from, -tall, z), v(to, tall, z + BEAM), Paint::Ivory, haze);
            }
            for (y, _) in [(-tall, below), (tall - BEAM, above)].into_iter().filter(|(_, is_there)| *is_there) {
                wall(v(from, y, -behind), v(to, y + BEAM, behind), Paint::Ivory, haze);
            }
        }
    }
}
