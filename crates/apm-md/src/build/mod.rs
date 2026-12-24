//! Builders for diamond workpieces and mechanosynthesis tools.

mod lattice;
pub mod ridges;
mod terrace;
mod tool;
mod workpiece;

pub use lattice::{BILAYER, Carve, LATTICE_CONSTANT, Node, periodic_diamond};
pub use terrace::{COLUMNS, PLACES, Place, ROWS, edges, terrace};
pub use tool::Tool;
pub use workpiece::{block, brick, slab};
