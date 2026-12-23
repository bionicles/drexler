//! Builders for diamond workpieces and mechanosynthesis tools.

mod lattice;
mod tool;
mod workpiece;

pub use lattice::{BILAYER, Carve, LATTICE_CONSTANT, periodic_diamond};
pub use tool::Tool;
pub use workpiece::{block, slab};
