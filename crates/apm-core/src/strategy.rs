//! Open inventions, each with rival answers that have to pass the same test.
//!
//! Two parts of this factory don't exist even on paper: a latch that holds blocks together and lets go on command, and a
//! way to lay carbon next to carbon that is already there. Each is a trait here. Whoever has a better idea implements it,
//! and the test says how it compares.

pub mod latch;
pub mod placement;

pub use latch::{LATCHES, Latch};
pub use placement::{PLACEMENTS, Placement};
