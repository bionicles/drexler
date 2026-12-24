//! A block that comes apart in the hot gas: into the 27 pieces that it was pressed together from, each of them again, and
//! once more, until only blocks as they left the mills are left. These wear away.
//!
//! All sizes shrink threefold from one step to the next, so the course is told by a clock that moves on by one while the
//! picture gets three times narrower. That a block falls apart along its joints first is an assumption: hydrogen gets in
//! there, and what holds the faces together is weaker than the bonds within.

use apm_geom::Paint;
use glam::{Affine3A, Quat, Vec3};

use super::{super::split, NUMBERS, Painter, Place, RED, noise};
use crate::{
    factory::{Parts, Work},
    frame::Instance,
    wearing::{self, Wearing},
};

/// How often a block falls into 27 pieces before only blocks from the mills are left.
const FALLS: u32 = 3;
/// How far into a step it begins.
const BEGIN: f32 = 0.12;
/// When the blocks from the mills begin to wear, and when they are so small that we can follow every atom.
const WEARS: [f32; 2] = [2.7, 4.0];
/// When only the crumb is left.
pub const CRUMB_LEFT: f32 = 5.0;
/// The piece in which we end up: in the middle of the front.
const FOLLOWED: usize = 1 + 3 * (1 + 3 * 2);
/// Pieces that are not as wide as this, in pixels, are drawn whole, and those that are not as wide as the second number
/// with sharp corners.
const SMALLEST: [f32; 2] = [26.0, 40.0];

/// A block, or a piece of one.
pub(super) struct Piece<'w> {
    pub(super) work: Work<'w>,
    /// Where it is and how it lies, in units of the place that it is drawn in.
    pub(super) center: Vec3,
    pub(super) turn: Quat,
    /// Half its size.
    pub(super) half: Vec3,
    /// How much of its size is left.
    pub(super) left: f32,
    /// How often it has fallen apart already.
    pub(super) fallen: u32,
    /// Something of its own.
    pub(super) seed: u32,
    /// Whether the picture ends up in it.
    pub(super) is_followed: bool,
}

/// How far a block's pieces are apart after `since` steps, as a share of how far they were from the middle of it.
fn spread(since: f32) -> f32 {
    0.62 * since.max(0.0).powf(1.2)
}

/// Where the middle of the piece that we follow is, seen from the middle of the whole block of `half` this size.
pub(super) fn followed(half: Vec3, clock: f32) -> Vec3 {
    (0..FALLS).fold(Vec3::ZERO, |at, fall| {
        let piece = half / 3f32.powi(fall as i32 + 1);
        at + Vec3::Z * 2.0 * piece.z * (1.0 + spread(clock - fall as f32 - BEGIN))
    })
}

impl<'w> Painter<'w> {
    /// Draws a piece as it is when the `clock` shows so much, or what has become of it, but goes no further than so many
    /// `falls`.
    pub(super) fn apart(
        &mut self,
        place: &Place,
        piece: &Piece<'w>,
        (clock, falls): (f32, u32),
        look: &impl Fn(Instance) -> Instance,
    ) {
        let center = place.point(piece.center);
        let radius = piece.half.length() * place.scale;
        let since = clock - piece.fallen as f32 - BEGIN;
        // Its own pieces do not get any further than this.
        if !self.eye.sees(center, radius * (1.0 + spread(since))) {
            return;
        }
        let width = self.eye.pixels(center, 2.0 * piece.half.x * place.scale);
        let is_whole = since <= 0.0 || piece.fallen >= falls.min(FALLS);
        if is_whole || (width < SMALLEST[0] && !piece.is_followed) {
            return self.whole(place, piece, clock, look);
        }
        let half = piece.half / 3.0;
        for cell in 0..27 {
            let is_followed = piece.is_followed && cell == FOLLOWED;
            let seed = piece.seed.wrapping_mul(31).wrapping_add(cell as u32 + 1);
            let random = |stream: u32| 2.0 * noise(seed, stream) - 1.0;
            let home = 2.0 * half * Vec3::from(split(cell).map(|n| n as f32 - 1.0));
            let angle = |stream: u32| 0.32 * since * random(stream);
            // The one that we follow stays as it is, and the others drift away from it.
            let (stray, turn) = if is_followed {
                (Vec3::ZERO, Quat::IDENTITY)
            } else {
                let stray = Vec3::new(random(1), random(2), random(3)) * half * 0.5 * since.min(2.0);
                (stray, Quat::from_euler(glam::EulerRot::XYZ, angle(4), angle(5), angle(6)))
            };
            let child = Piece {
                work: piece.work.contents(cell),
                center: piece.center + piece.turn * (home * (1.0 + spread(since)) + stray) * piece.left,
                turn: piece.turn * turn,
                half,
                fallen: piece.fallen + 1,
                seed,
                is_followed,
                ..*piece
            };
            self.apart(place, &child, (clock, falls), look);
        }
    }

    /// Draws a piece that is still whole. A block from a mill is worn already, and round at the corners.
    fn whole(&mut self, place: &Place, piece: &Piece<'w>, clock: f32, look: &impl Fn(Instance) -> Instance) {
        let is_from_mill = piece.fallen == FALLS;
        if is_from_mill && piece.is_followed && clock >= WEARS[1] {
            return; // We see its atoms instead.
        }
        let worn = ((clock - WEARS[0]) / (WEARS[1] - WEARS[0])).clamp(0.0, 1.0);
        let Some(part) = piece.work.lump(self.kits.cubes(0.0)) else { return };
        // What is too small to be seen falling apart wears away with the rest.
        let left = piece.left * (1.0 - worn * (1.0 - wearing::SHARE)) * size_of_last(clock);
        let pose = Affine3A::from_scale_rotation_translation(2.0 * piece.half * left, piece.turn, piece.center);
        let instance = look(Instance::new(place.put(pose)).tag(NUMBERS + 20_000 + piece.seed % 60_000));
        let pebbles = &self.kits.pebbles;
        let width = self.eye.pixels(place.point(piece.center), 2.0 * piece.half.x * left * place.scale);
        if is_from_mill && worn > 0.0 && width > SMALLEST[1] {
            let stage = (worn * (pebbles.len() - 1) as f32).round() as usize;
            return self.out.draw(
                pebbles[stage],
                match part.paint {
                    Some(paint) => instance.paint(paint),
                    None => instance,
                },
            );
        }
        part.draw(self.out, instance);
    }

    /// The last piece, atom by atom, down to the crumb. `place` is in nanometres.
    pub(super) fn last_piece(&mut self, place: &Place, clock: f32, paint: Paint) {
        let over = (clock - WEARS[1]) / (CRUMB_LEFT - WEARS[1]);
        /// Share of the time that a molecule can be seen after it has left, and how far it gets, nm.
        const SPAN: f32 = 0.16;
        const FAR: f32 = 7.0;
        /// One in so many is drawn: all of them would hide the crystal.
        const DRAWN: u32 = 6;
        if !(0.0..1.0 + SPAN).contains(&over) {
            return;
        }
        let wearing: &Wearing = &self.kits.crumb.wearing;
        let leaving: Vec<Instance> = wearing
            .leaving(over, SPAN)
            .filter(|(number, .., is_pair)| number % DRAWN == 0 && *is_pair)
            .map(|(number, from, age, _)| {
                let away = (from / wearing::HALF).normalize_or(Vec3::Y) + 0.7 * super::mills::drift(number, 0.0);
                let size = 1.0 - ((age - 0.7) / 0.3).clamp(0.0, 1.0);
                let pose = Affine3A::from_scale_rotation_translation(
                    Vec3::splat(size.max(1e-3)),
                    super::mills::tumble(number, 5.0 * age),
                    from + away * (0.25 + FAR * age),
                );
                Instance::of_atoms(place.put(pose), 0.0, NUMBERS + 100_000 + number % 60_000)
            })
            .collect();
        self.gather(self.kits.mill.acetylene, leaving);
        if over < 1.0 {
            let atoms = wearing.atoms(over, paint);
            self.out.atom_updates.push((self.kits.crumb.piece, atoms));
            self.gather(
                self.kits.crumb.piece,
                [Instance::of_atoms(place.put(Affine3A::IDENTITY), 0.0, NUMBERS + 51)],
            );
        }
    }
}

/// The block that we follow, before anything happens to it.
pub(super) fn block<'w>(half: Vec3, paint: Paint, center: Vec3) -> Piece<'w> {
    Piece {
        work: Work::Cube { half: half / 3.0, paint, parts: Parts::Mixed },
        center,
        turn: Quat::IDENTITY,
        half,
        left: 1.0,
        fallen: 0,
        seed: 7,
        is_followed: true,
    }
}

/// How red the pieces of the block that we follow are. Single atoms do not glow, so this fades as we get close to them.
pub(super) fn red(clock: f32) -> f32 {
    RED * (1.0 - ((clock - WEARS[0]) / (WEARS[1] - WEARS[0])).clamp(0.0, 1.0))
}

/// How large what is left of the last piece is, compared to when we begin to follow its atoms.
pub(super) fn size_of_last(clock: f32) -> f32 {
    let over = ((clock - WEARS[1]) / (CRUMB_LEFT - WEARS[1])).clamp(0.0, 1.0);
    1.0 - 0.8 * over
}

/// The paint of the piece that we end up in.
pub(super) fn paint_of_last(paint: Paint) -> Paint {
    let block = Work::Cube { half: Vec3::ONE, paint, parts: Parts::Mixed };
    match block.contents(FOLLOWED) {
        Work::Cube { paint, .. } => paint,
        _ => paint,
    }
}
