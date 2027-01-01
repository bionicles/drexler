//! The stock of blocks: rows behind the hatches of the last stage with arms, and the check that blocks must pass before
//! they go back into it.

use crate::factory::{Factory, PRODUCT_FILL};

/// How deep the rows are for a whole car's worth of blocks, m, on average and rounded up: a test in `apm-geom` counts them.
pub const DEPTH: f64 = 1.5;
/// Cars' worth of blocks that fit on all shelves together: those of an old car that is taken apart, and as many to spare.
pub const CARS: f64 = 2.0;
/// How deep the shelves are, m, on average.
pub const DEEP: f64 = CARS * DEPTH;
/// From one block in a row to the next, in lengths of the chamber that makes them.
pub const PITCH: f64 = 26.0 / 41.0;
/// How much room a block takes in its row, in block lengths.
const ROOM: f64 = PITCH / PRODUCT_FILL;

/// How deep the rows have to be for so many `blocks`, m, if all of them are equally long.
pub fn depth(factory: &Factory, blocks: f64) -> f64 {
    let hatches = f64::from(factory.ratio).powi(2 * factory.stages as i32);
    blocks / hatches * ROOM * factory.microblock()
}

/// Share of the time in which a row of blocks moves. The rest of the time, it stands still.
pub const MOVING: f64 = 0.25;
/// How much faster it gets than it is on average while it moves: it starts and stops without a jerk.
const FASTEST: f64 = 15.0 / 8.0;

/// Atoms on each square metre of a diamond face, more or less.
const ATOMS_PER_AREA: f64 = 1.8e19;
/// Distance between the tracks of two needles, m: that between two atoms.
const TRACK: f64 = 0.25e-9;

/// A gate lined with needles that feel every atom on the faces of a block that passes, like a scanning microscope.
#[derive(Clone, Copy, Debug)]
pub struct Gate {
    /// Size of the block, m; the first is its length, along which it moves.
    pub block: [f64; 3],
    /// How fast it moves, m/s.
    pub speed: f64,
}

impl Gate {
    /// The gate behind a hatch of the last stage with arms, while a car is taken apart as fast as it was built.
    pub fn of(factory: &Factory) -> Self {
        let long = factory.microblock();
        let last = factory.stage(factory.stages - 1);
        let hatches = f64::from(factory.ratio * factory.ratio);
        let steps_per_second = f64::from(factory.parts()) / hatches / last.period;
        // The parts of a product, in its lengths: as those of the car.
        let block = crate::plan::BLOCK_PROPORTIONS.map(|side| side * long);
        Self { block, speed: FASTEST * long * ROOM * steps_per_second / MOVING }
    }

    /// Needles all around the block.
    pub fn needles(&self) -> f64 {
        2.0 * (self.block[1] + self.block[2]) / TRACK
    }

    /// Atoms that each of them passes per second.
    pub fn atoms_per_second(&self) -> f64 {
        self.speed / TRACK
    }

    /// Atoms on the faces of a block.
    pub fn atoms(&self) -> f64 {
        let [x, y, z] = self.block;
        2.0 * (x * y + y * z + z * x) * ATOMS_PER_AREA
    }
}

/// How far from an atom that sticks out by `height` two solid faces fail to touch, m. The solid gives way around it: the
/// energy that takes, about `modulus · width · height²`, is paid for by what the faces lose in `adhesion`, J/m².
pub fn held_apart(height: f64, modulus: f64, adhesion: f64) -> f64 {
    /// Width of an atom, m.
    const WIDTH: f64 = 0.15e-9;
    (modulus * WIDTH * height * height / (std::f64::consts::PI * adhesion)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::joint::{DIAMOND_MODULUS, Faces};

    #[test]
    fn needles_can_keep_up() {
        let gate = Gate::of(&Factory::demo());
        assert!((5_000.0..6_000.0).contains(&gate.needles()), "{} needles", gate.needles());
        assert!((3e6..3e7).contains(&gate.atoms()), "{} atoms", gate.atoms());
        // A needle as stiff as the mill's tools, 10 N/m, whose tip weighs as much as 10,000 atoms of carbon.
        let ringing = (10.0f64 / (1e4 * 12.0 * 1.66e-27)).sqrt() / std::f64::consts::TAU;
        // What the list of gaps says.
        assert!((gate.atoms_per_second() / 4.1e9 - 1.0).abs() < 0.02, "{:e} atoms/s", gate.atoms_per_second());
        assert!(ringing > 8.5 * gate.atoms_per_second(), "{ringing:e} Hz");
    }

    /// Why it takes needles, and pressing a block against a perfect face does not do: hardly less of it would hold.
    #[test]
    fn a_single_atom_is_not_felt_by_the_whole_face() {
        let apart = held_apart(0.1e-9, DIAMOND_MODULUS, Faces::clean().energy);
        assert!((1e-9..4e-9).contains(&apart), "{apart}");
        let [x, y, _] = Gate::of(&Factory::demo()).block;
        assert!(std::f64::consts::PI * apart * apart < 1e-3 * x * y);
    }
}
