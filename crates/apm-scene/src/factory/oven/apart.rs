//! A block that comes apart in the hot gas: into the 27 pieces that it was pressed together from, each of them again, and
//! once more, until only blocks as they left the mills are left. These wear away.
//!
//! All sizes shrink threefold from one step to the next, so the course is told by a clock that moves on by one while the
//! picture gets three times narrower. That a block falls apart along its joints first is an assumption: hydrogen gets in
//! there, and what holds the faces together is weaker than the bonds within.
//!
//! What a block loses leaves it as molecules, at the pace at which it gets smaller. There would be hundreds of thousands of
//! them, so only one in many is drawn.

use apm_geom::Paint;
use glam::{Affine3A, Mat3, Quat, Vec3};

use super::{super::split, NANOMETRE, NUMBERS, Painter, Place, RED, WORKS, noise};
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
/// How much of its length that piece loses until then.
const SHRINKS: f32 = 0.8;
/// The piece in which we end up: in the middle of the front.
const FOLLOWED: usize = 1 + 3 * (1 + 3 * 2);
/// Worn pieces that are not as wide as this, in pixels, are drawn with sharp corners.
const SMALLEST: f32 = 40.0;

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
    /// Whether it will be so close to us that we can see it fall apart.
    pub(super) is_close: bool,
}

/// How far a block's pieces are apart after `since` steps, as a share of how far they were from the middle of it.
fn spread(since: f32) -> f32 {
    0.62 * since.max(0.0).powf(1.2)
}

/// How much larger the room is that all pieces of a block take up, when its `clock` shows so much, than the block was.
pub(super) fn grown(clock: f32) -> f32 {
    1.0 + spread(clock - BEGIN)
}

/// How far a piece of `half` this size strays and turns, if it wants to do so by so much, but only has `room` for itself.
/// They push each other apart, and none goes through another.
fn kept(half: Vec3, room: Vec3, stray: Vec3, angles: Vec3) -> (Vec3, Quat) {
    let part = |share: f32| {
        let [x, y, z] = (share * angles).to_array();
        (share * stray, Quat::from_euler(glam::EulerRot::XYZ, x, y, z))
    };
    let fits = |share: f32| {
        let (stray, turn) = part(share);
        let axes = Mat3::from_quat(turn);
        let reach = axes.x_axis.abs() * half.x + axes.y_axis.abs() * half.y + axes.z_axis.abs() * half.z;
        (reach + stray.abs()).cmple(room).all()
    };
    if fits(1.0) {
        return part(1.0);
    }
    let mut share = 0.0;
    for step in 1..=10 {
        let more = share + 0.5f32.powi(step);
        share = if fits(more) { more } else { share };
    }
    part(share)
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
        if since <= 0.0 || piece.fallen >= falls.min(FALLS) || !piece.is_close {
            return self.whole(place, piece, clock, look);
        }
        let half = piece.half / 3.0;
        for cell in 0..27 {
            let is_followed = piece.is_followed && cell == FOLLOWED;
            let seed = piece.seed.wrapping_mul(31).wrapping_add(cell as u32 + 1);
            let random = |stream: u32| 2.0 * noise(seed, stream) - 1.0;
            let home = 2.0 * half * Vec3::from(split(cell).map(|n| n as f32 - 1.0));
            let random = |stream: u32| Vec3::new(random(stream), random(stream + 1), random(stream + 2));
            // The one that we follow stays as it is, and the others drift away from it.
            let (stray, turn) = if is_followed {
                (Vec3::ZERO, Quat::IDENTITY)
            } else {
                // Soon it comes apart itself, and needs more room.
                let falls_too = piece.is_followed && piece.fallen + 1 < falls.min(FALLS);
                let grown = if falls_too { 1.0 + spread(since - 1.0) } else { 1.0 };
                let stray = random(1) * half * 0.5 * since.min(2.0);
                kept(half * grown, half * (1.0 + spread(since)), stray, random(4) * 0.32 * since)
            };
            let child = Piece {
                work: piece.work.contents(cell),
                center: piece.center + piece.turn * (home * (1.0 + spread(since)) + stray) * piece.left,
                turn: piece.turn * turn,
                half,
                fallen: piece.fallen + 1,
                seed,
                is_followed,
                is_close: piece.is_followed,
                ..*piece
            };
            self.apart(place, &child, (clock, falls), look);
        }
    }

    /// Draws a piece that is still whole. A block from a mill is worn already, and round at the corners.
    fn whole(&mut self, place: &Place, piece: &Piece<'w>, clock: f32, look: &impl Fn(Instance) -> Instance) {
        let is_from_mill = piece.fallen == FALLS;
        if is_from_mill && piece.is_followed && clock >= WEARS[1] {
            return self.shed(place, piece, clock); // We see its atoms instead, and what has left it before.
        }
        if is_from_mill {
            self.shed(place, piece, clock);
        }
        let worn = ((clock - WEARS[0]) / (WEARS[1] - WEARS[0])).clamp(0.0, 1.0);
        let Some(part) = piece.work.lump(self.kits.cubes(0.0)) else { return };
        // What is too small to be seen falling apart wears away with the rest.
        let left = piece.left * left_of(clock);
        let pose = Affine3A::from_scale_rotation_translation(2.0 * piece.half * left, piece.turn, piece.center);
        let instance = look(Instance::new(place.put(pose)).tag(NUMBERS + 20_000 + piece.seed % 60_000));
        let pebbles = &self.kits.pebbles;
        let width = self.eye.pixels(place.point(piece.center), 2.0 * piece.half.x * left * place.scale);
        if is_from_mill && worn > 0.0 && width > SMALLEST {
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

    /// The molecules that have just come off a block from a mill. They begin on its surface, and fly away from it.
    fn shed(&mut self, place: &Place, piece: &Piece<'w>, clock: f32) {
        /// How long one can be seen, in steps of the clock, and how far it gets in that time, in lengths of the block.
        const SPAN: f32 = 0.45;
        const FAR: f32 = 3.0;
        /// So many are drawn of all that leave the block that we follow, and any other.
        const DRAWN: [f32; 2] = [9000.0, 900.0];
        let nanometre = place.scale / WORKS as f32;
        if self.eye.pixels(place.point(piece.center), nanometre) < 0.5 * NANOMETRE {
            return;
        }
        let drawn = DRAWN[usize::from(!piece.is_followed)];
        // From then on, all of its atoms are followed one by one.
        let last = if piece.is_followed { clock.min(WEARS[1]) } else { clock };
        let numbers = [clock - SPAN, last].map(|then| (drawn * lost(then)) as u32);
        let shed = (numbers[0]..numbers[1]).map(|number| {
            let left_at = when_lost((number as f32 + 0.5) / drawn);
            let age = ((clock - left_at) / SPAN).clamp(0.0, 1.0);
            let seed = piece.seed.wrapping_mul(131).wrapping_add(number);
            let random = |stream: u32| 2.0 * noise(seed, stream) - 1.0;
            // Anywhere on the surface of a box as large as it was then.
            let side = Vec3::new(random(11), random(12), random(13));
            let side = side / side.abs().max_element().max(1e-3);
            let half = piece.half * left_of(left_at);
            let away =
                (side.powf(3.0) + 0.6 * Vec3::new(random(14), random(15), random(16))).normalize_or(Vec3::Y);
            let at = 0.98 * side * half + away * FAR * 2.0 * half.x * age;
            let turn = super::mills::tumble(seed, 9.0 * age);
            let size = Vec3::splat(shown(age) / WORKS as f32);
            let pose = Affine3A::from_scale_rotation_translation(size, turn, piece.center + piece.turn * at);
            Instance::of_atoms(place.put(pose), 0.0, NUMBERS + 200_000 + seed % 60_000)
        });
        let shed: Vec<Instance> = shed.collect();
        self.gather(self.kits.mill.acetylene, shed);
    }

    /// The last piece, atom by atom, down to the crumb. `place` is in nanometres.
    pub(super) fn last_piece(&mut self, place: &Place, clock: f32, paint: Paint) {
        let over = (clock - WEARS[1]) / (CRUMB_LEFT - WEARS[1]);
        /// Share of the time that a molecule can be seen after it has left, and how far it gets, nm.
        const SPAN: f32 = 0.22;
        const FAR: f32 = 13.0;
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
                let pose = Affine3A::from_scale_rotation_translation(
                    Vec3::splat(shown(age)),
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
        is_close: true,
    }
}

/// How red the pieces of the block that we follow are. Single atoms do not glow, so this fades as we get close to them.
pub(super) fn red(clock: f32) -> f32 {
    RED * (1.0 - ((clock - WEARS[0]) / (WEARS[1] - WEARS[0])).clamp(0.0, 1.0))
}

/// How large a molecule is drawn, at an `age` from 0 to 1. By the end, nearly all have flown out of the picture, and the few
/// that have not would vanish at once.
fn shown(age: f32) -> f32 {
    ((1.0 - age) / 0.06).clamp(1e-3, 1.0)
}

/// How large what is left of a block from a mill is, compared to the whole.
fn left_of(clock: f32) -> f32 {
    let worn = ((clock - WEARS[0]) / (WEARS[1] - WEARS[0])).clamp(0.0, 1.0);
    (1.0 - worn * (1.0 - wearing::SHARE)) * size_of_last(clock)
}

/// The share of its atoms that has left it.
fn lost(clock: f32) -> f32 {
    1.0 - left_of(clock).powi(3)
}

/// When it has lost that share.
fn when_lost(lost: f32) -> f32 {
    let left = (1.0 - lost).max(0.0).cbrt();
    if left > wearing::SHARE {
        WEARS[0] + (WEARS[1] - WEARS[0]) * (1.0 - left) / (1.0 - wearing::SHARE)
    } else {
        WEARS[1] + (CRUMB_LEFT - WEARS[1]) * (1.0 - left / wearing::SHARE) / SHRINKS
    }
}

/// How large what is left of the last piece is, compared to when we begin to follow its atoms.
pub(super) fn size_of_last(clock: f32) -> f32 {
    let over = ((clock - WEARS[1]) / (CRUMB_LEFT - WEARS[1])).clamp(0.0, 1.0);
    1.0 - SHRINKS * over
}

/// The paint of the piece that we end up in.
pub(super) fn paint_of_last(paint: Paint) -> Paint {
    let block = Work::Cube { half: Vec3::ONE, paint, parts: Parts::Mixed };
    match block.contents(FOLLOWED) {
        Work::Cube { paint, .. } => paint,
        _ => paint,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is gone from a block has left it as molecules, no more and no less, at any time.
    #[test]
    fn as_many_molecules_leave_a_block_as_it_loses() {
        assert!(lost(WEARS[0]) == 0.0 && lost(CRUMB_LEFT) > 0.999);
        for step in 1..500 {
            let clock = WEARS[0] + (CRUMB_LEFT - WEARS[0]) * step as f32 / 500.0;
            assert!(lost(clock) > lost(clock - 0.004), "{clock}");
            assert!((lost(when_lost(lost(clock))) - lost(clock)).abs() < 1e-4, "{clock}");
        }
        // Half of them are gone when half of its volume is.
        assert!((left_of(when_lost(0.5)).powi(3) - 0.5).abs() < 1e-3);
    }

    /// Every piece stays in a box of its own, turned or not.
    #[test]
    fn pieces_keep_to_the_room_that_they_have() {
        let half = Vec3::new(0.2883, 0.1489, 0.1336);
        for seed in 0..500 {
            let random = |stream: u32| Vec3::from([0, 1, 2].map(|n| 2.0 * noise(seed, stream + n) - 1.0));
            for step in 1..40 {
                let since = step as f32 * 0.1;
                let room = half * (1.0 + spread(since));
                let grown = half * (1.0 + spread(since - 1.0));
                let (stray, turn) = kept(grown, room, random(1) * half, random(4) * 0.32 * since);
                for corner in 0..8 {
                    let side = Vec3::from([0, 1, 2].map(|n| if corner >> n & 1 == 1 { 1.0 } else { -1.0 }));
                    let at = stray + turn * (side * grown);
                    assert!((at.abs() - room).max_element() < 1e-5, "{at} of {room} after {since}");
                }
            }
        }
    }
}
