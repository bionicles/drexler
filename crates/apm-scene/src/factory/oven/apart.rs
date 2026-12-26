//! A block that wears away in glowing hydrogen.
//!
//! From near, we see its corner, atom by atom: see [`crate::wearing`]. What leaves it flies off as methane, one molecule for
//! every carbon atom, of which we draw a few. From afar, all sides move inwards, and the block stays a block. That all of them do so in the same
//! proportion is a simplification: nobody has measured how fast each kind of face goes here.

use apm_geom::Paint;
use glam::{Affine3A, Quat, Vec3};

use super::{super::split, NANOMETRE, NUMBERS, Painter, Place, WORKS};
use crate::{
    factory::{Parts, Work, mills},
    frame::Instance,
    wearing::{SIZE, Wearing},
};

/// How often a block consists of 27 pieces, each of them again, and so on, until these are blocks from a mill.
const DEPTH: u32 = 3;
/// The piece in which we end up: at the upper corner, at the front.
const FOLLOWED: usize = 2 + 3 * (2 + 3 * 2);
/// A piece has to be wider than this, in pixels, if we are to see what it consists of.
const WIDE: f32 = 300.0;

/// A block, or a piece of one.
#[derive(Clone, Copy)]
pub(super) struct Piece<'w> {
    pub(super) work: Work<'w>,
    /// Where it is and how it lies, in units of the place that it is drawn in.
    pub(super) center: Vec3,
    pub(super) turn: Quat,
    /// Half its size when it was whole, and how much of that is left.
    pub(super) half: Vec3,
    pub(super) left: f32,
    /// How many times smaller than a block it is: this power of three.
    pub(super) depth: u32,
    /// Something of its own.
    pub(super) number: u32,
}

/// A whole block.
pub(super) fn block<'w>(half: Vec3, paint: Paint, center: Vec3) -> Piece<'w> {
    let work = Work::Cube { half: half / 3.0, paint, parts: Parts::Mixed };
    Piece { work, center, turn: Quat::IDENTITY, half, left: 1.0, depth: 0, number: 7 }
}

impl<'w> Painter<'w> {
    /// Draws a block, or a piece of one, in one piece.
    pub(super) fn whole(&mut self, place: &Place, piece: &Piece<'w>, look: &impl Fn(Instance) -> Instance) {
        let Some(part) = piece.work.lump(self.kits.cubes(0.0)) else { return };
        let size = 2.0 * piece.half * piece.left;
        let pose = Affine3A::from_scale_rotation_translation(size, piece.turn, piece.center);
        part.draw(self.out, look(Instance::new(place.put(pose)).tag(NUMBERS + 20_000 + piece.number % 60_000)));
    }

    /// Draws a block whose corner we look at. The nearer that is, the smaller are the pieces that we see there, and the last
    /// one's corner consists of atoms: so much of the time that we watch them is `over`, 0–1.
    pub(super) fn corner(
        &mut self,
        place: &Place,
        piece: &Piece<'w>,
        over: f32,
        look: &impl Fn(Instance) -> Instance,
    ) {
        let width = self.eye.pixels(place.point(piece.center + piece.half), 2.0 * piece.half.x * place.scale);
        if piece.left < 1.0 || width < WIDE {
            return self.whole(place, piece, look);
        }
        if piece.depth == DEPTH {
            return self.last(place, piece, over, look);
        }
        let half = piece.half / 3.0;
        for cell in 0..27 {
            let home = 2.0 * half * Vec3::from(split(cell).map(|n| n as f32 - 1.0));
            let child = Piece {
                work: piece.work.contents(cell),
                center: piece.center + home,
                half,
                depth: piece.depth + 1,
                number: piece.number.wrapping_mul(31).wrapping_add(cell as u32 + 1),
                ..*piece
            };
            if cell == FOLLOWED {
                self.corner(place, &child, over, look);
            } else if self.eye.sees(place.point(child.center), half.length() * place.scale) {
                self.whole(place, &child, look);
            }
        }
    }

    /// The last piece: its corner atom by atom, and the rest of it.
    fn last(&mut self, place: &Place, piece: &Piece<'w>, over: f32, look: &impl Fn(Instance) -> Instance) {
        let nanometre = 1.0 / WORKS as f32;
        let corner = piece.center + piece.half;
        if self.eye.pixels(place.point(corner), nanometre * place.scale) < NANOMETRE {
            return self.whole(place, piece, look);
        }
        let paint = paint_of(&piece.work);
        // The outside of a solid is where the outermost atoms end, and these are drawn as they are.
        let (low, cut) = (piece.center - piece.half, corner - SIZE * nanometre);
        let rest = [
            [low, Vec3::new(cut.x, corner.y, corner.z)],
            [Vec3::new(cut.x, low.y, low.z), Vec3::new(corner.x, cut.y, corner.z)],
            [Vec3::new(cut.x, cut.y, low.z), Vec3::new(corner.x, corner.y, cut.z)],
        ];
        // All of it is one thing, with the atoms: only where some are missing is there an edge.
        const LAST: u32 = 70;
        for [low, high] in rest {
            self.slab(place, low, high, LAST, |slab| look(slab.paint(paint)));
        }
        let near = Place { at: place.point(corner), scale: nanometre * place.scale, ..*place };
        let atoms = self.kits.corner.wearing.atoms(over, paint);
        self.out.atom_updates.push((self.kits.corner.atoms, atoms));
        // Hydrogen on the faces is what ends where solids do.
        let inside = Affine3A::from_translation(Vec3::splat(-OUTSIDE));
        self.gather(self.kits.corner.atoms, [Instance::of_atoms(near.put(inside), 0.0, NUMBERS + LAST)]);
        self.fly_off(&near, &self.kits.corner.wearing, over);
    }

    /// The molecules that have just left the corner. `place` is in nanometres.
    fn fly_off(&mut self, place: &Place, wearing: &Wearing, over: f32) {
        /// Share of the time that one can be seen after it has left, and how far it gets, nm.
        const SPAN: f32 = 0.09;
        const FAR: f32 = 9.0;
        /// One in so many is drawn: all of them would hide the crystal.
        const DRAWN: u32 = 9;
        let leaving = wearing.leaving(over, SPAN).filter(|(number, ..)| number % DRAWN == 0);
        let leaving = leaving.map(|(number, from, age)| {
            // Away from the faces, and a little to any side.
            let away = (Vec3::ONE + from / SIZE).normalize_or(Vec3::Y) + 0.8 * mills::drift(number, 0.0);
            let pose = Affine3A::from_scale_rotation_translation(
                Vec3::splat(shown(age)),
                mills::tumble(number, 5.0 * age),
                from + away * (0.2 + FAR * age),
            );
            Instance::of_atoms(place.put(pose), 0.0, NUMBERS + 100_000 + number % 60_000)
        });
        let leaving: Vec<Instance> = leaving.collect();
        self.gather(self.kits.mill.methane, leaving);
    }
}

/// How far the outside of a solid is from the middles of the outermost carbon atoms, nm.
const OUTSIDE: f32 = 0.10;

/// How large a molecule is drawn, at an `age` from 0 to 1. By the end, nearly all have flown out of the picture, and the few
/// that have not would vanish at once.
fn shown(age: f32) -> f32 {
    ((1.0 - age) / 0.1).clamp(1e-3, 1.0)
}

/// The paint of a piece that is all of one kind.
fn paint_of(work: &Work) -> Paint {
    match work {
        Work::Cube { paint, .. } => *paint,
        _ => Paint::Block,
    }
}
