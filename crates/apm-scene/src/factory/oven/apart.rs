//! A grain that burns away in oxygen.
//!
//! From near, we see its corner, atom by atom: see [`crate::wearing`]. What leaves it flies off as carbon monoxide, one molecule for
//! every carbon atom, of which we draw a few. It burns on to carbon dioxide in the gas.
//! The large view shows recession of the facets. The atomic view uses the separate corner simulation.

use apm_geom::Paint;
use glam::{Affine3A, Quat, Vec3};

use super::{NUMBERS, Painter, Place, WORKS};
use crate::{
    factory::mills,
    frame::Instance,
    wearing::{SIZE, Wearing},
};

/// A single faceted fragment in the conveyor, or on the hot tray.
#[derive(Clone, Copy)]
pub(super) struct Piece {
    pub center: Vec3,
    pub half: Vec3,
    pub left: f32,
    pub number: u32,
}

impl Painter<'_> {
    pub(super) fn whole(&mut self, place: &Place, piece: &Piece, look: &impl Fn(Instance) -> Instance) {
        self.grain(place, piece, false, look);
    }

    fn grain(&mut self, place: &Place, piece: &Piece, exposed: bool, look: &impl Fn(Instance) -> Instance) {
        let half = piece.half * piece.left;
        let center = piece.center - Vec3::Y * (piece.half.y - half.y);
        let pose = Affine3A::from_scale_rotation_translation(half, Quat::IDENTITY, center);
        self.out.draw(self.kits.grain.unwrap()[exposed as usize], {
            let mut surface = Instance::new(place.put(pose)).tag(NUMBERS + piece.number);
            surface.extent[1] = 0xa705;
            look(surface)
        });
    }

    pub(super) fn corner(
        &mut self,
        place: &Place,
        piece: &Piece,
        over: f32,
        look: &impl Fn(Instance) -> Instance,
    ) {
        // Do not display the boundary of the finite simulation as an
        // edge of the crystal. Until it fills the view the same three
        // oxygenated facets continue all the way to the tip.
        let nanometre = 1. / WORKS as f32;
        let corner = piece.center + piece.half;
        let span = 2. * self.eye.tan_half.max_element() * place.point(corner).length() / (nanometre * place.scale);
        let exposed = piece.left >= 1. && span < 6.74;
        self.grain(place, piece, exposed, look);
        if !exposed {
            return;
        }
        let paint = Paint::Block;
        const LAST: u32 = 70;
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
                Vec3::ONE,
                mills::tumble(number, 5.0 * age),
                from + away * (0.2 + FAR * age * (1. + 3. * age.powi(4))),
            );
            Instance::of_atoms(place.put(pose), 0.0, NUMBERS + 100_000 + number % 60_000)
        });
        let leaving: Vec<Instance> = leaving.collect();
        self.gather(self.kits.mill.monoxide, leaving);
    }
}

/// Half-width of the strip that rests on a runner.
pub(super) fn runner(half: Vec3) -> f32 {
    half.z / 9.0
}

/// How far the outside of a solid is from the middles of the outermost carbon atoms, nm.
const OUTSIDE: f32 = 0.10;
