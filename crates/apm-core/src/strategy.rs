//! Open inventions, each with rival answers that have to pass the same test.
//!
//! Three parts of this factory don't exist even on paper: a latch that holds blocks together and lets go on command, a hand that
//! holds a part and leaves it where it belongs, and a way to lay carbon next to carbon that is already there. Each is a trait here. Whoever has a better idea implements it,
//! and the test says how it compares.

pub mod grip;
pub mod latch;
pub mod placement;

pub use grip::{GRIPS, Grip};
pub use latch::{LATCHES, Latch};
pub use placement::{PLACEMENTS, Placement};
