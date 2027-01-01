//! A block that burns away in oxygen.
//!
//! From near, we see its corner, atom by atom: see [`crate::wearing`]. What leaves it flies off as carbon monoxide, one molecule for
//! every carbon atom, of which we draw a few. It burns on to carbon dioxide in the gas. From afar, all sides move inwards, and what is behind them
//! stays where it is. That all of them do so equally fast is a simplification: nobody has measured how fast each kind of face goes here.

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
/// Below so many pixels a nanometre, nobody can tell that a corner is worn.
const SHARP: f32 = 0.7;

/// A block, or a piece of one.
#[derive(Clone, Copy)]
pub(super) struct Piece<'w> {
    pub(super) work: Work<'w>,
    /// Where it is and how it lies, in units of the place that it is drawn in.
    pub(super) center: Vec3,
    pub(super) turn: Quat,
    /// Half its size when it was whole, and how much of its thickness is left.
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
    /// Draws a block, or a piece of one, or what is left of it.
    pub(super) fn whole(&mut self, place: &Place, piece: &Piece<'w>, look: &impl Fn(Instance) -> Instance) {
        let mut draw = |work: Work<'w>, [low, high]: [Vec3; 2]| {
            let Some(part) = work.lump(self.kits.cubes(0.0)) else { return };
            let middle = piece.center + piece.turn * (0.5 * (low + high));
            let pose = Affine3A::from_scale_rotation_translation(high - low, piece.turn, middle);
            part.draw(
                self.out,
                look(Instance::new(place.put(pose)).tag(NUMBERS + 20_000 + piece.number % 60_000)),
            );
        };
        if piece.left >= 1.0 {
            return draw(piece.work, [-piece.half, piece.half]);
        }
        for (cell, left) in remains(piece.half, piece.left) {
            draw(piece.work.contents(cell), left);
        }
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
        let near = |long: f32| self.eye.pixels(place.point(piece.center + piece.half), long * place.scale);
        let is_worn = over > 0.0 && near(1.0 / WORKS as f32) > SHARP;
        if piece.left < 1.0 || (near(2.0 * piece.half.x) < WIDE && !is_worn) {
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
        if self.eye.pixels(place.point(corner), nanometre * place.scale) < NANOMETRE {
            for row in self.kits.corner.wearing.rows(over) {
                let [low, high] = row.map(|at| corner + at * nanometre);
                self.slab(place, low, high, LAST, |slab| look(slab.paint(paint)));
            }
            return;
        }
        let near = Place { at: place.point(corner), scale: nanometre * place.scale, ..*place };
        let atoms = self.kits.corner.wearing.atoms(over, paint);
        self.out.atom_updates.push((self.kits.corner.atoms, atoms));
        // What covers the faces ends where solids do.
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
        self.gather(self.kits.mill.monoxide, leaving);
    }
}

/// What is left of each of a block's 27 pieces, as boxes around its middle, when all its faces have moved inwards equally far.
/// `half` is half the size of the whole block, and so much of its thickness is `left`.
fn remains(half: Vec3, left: f32) -> impl Iterator<Item = (usize, [Vec3; 2])> {
    let (kept, piece) = (half - (1.0 - left) * half.min_element(), half / 3.0);
    (0..27).filter_map(move |cell| {
        let home = 2.0 * piece * Vec3::from(split(cell).map(|n| n as f32 - 1.0));
        let [low, high] = [(home - piece).max(-kept), (home + piece).min(kept)];
        low.cmplt(high).all().then_some((cell, [low, high]))
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Every face moves inwards equally far, nothing behind them moves, and no piece is lost before a face gets to it.
    #[test]
    fn blocks_wear_away_from_outside() {
        let half = Vec3::new(3.0, 1.0, 1.5);
        for left in [0.99, 0.7, 0.4, 0.1] {
            let kept = half - (1.0 - left) * half.min_element();
            let volume: f32 = remains(half, left).map(|(_, [low, high])| (high - low).element_product()).sum();
            assert!((volume / (8.0 * kept.element_product()) - 1.0).abs() < 1e-4, "{left}: {volume}");
        }
        assert_eq!(remains(half, 0.99).count(), 27);
        assert_eq!(remains(half, 0.0).count(), 0);
        // Of the shortest side, only the middle third is left, but some of every third of the longest.
        let cells: Vec<_> = remains(half, 0.3).map(|(cell, _)| split(cell)).collect();
        assert!(cells.iter().all(|[_, y, _]| *y == 1) && (0..3).all(|x| cells.iter().any(|cell| cell[0] == x)));
    }
}
