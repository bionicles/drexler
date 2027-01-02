//! The engineering model behind the simulation: pure functions, no graphics, no I/O.
//!
//! One idea organises everything: a factory is a *similarity transform applied repeatedly*.
//! Each stage is the stage before it, shrunk by a ratio `r` in space **and** time. Every law in
//! the book passage (length, latency, frequency, mass balance) follows from that one statement.
//!
//! Claim numbers such as `C16` refer to `docs/source/radical-abundance-ch10-paraphrase.md`.

pub mod beam;
pub mod body;
pub mod business;
pub mod carbon;
pub mod crash;
pub mod energy;
pub mod exhaust;
pub mod factory;
pub mod gaps;
pub mod heat;
pub mod joint;
pub mod ladder;
pub mod line;
pub mod material;
pub mod mill;
pub mod plan;
pub mod power;
pub mod programme;
pub mod recycle;
pub mod schedule;
pub mod store;
pub mod strategy;
pub mod supply;
pub mod twin;
pub mod units;

pub use factory::{Factory, Method, Stage};
pub use material::{Element, Lattice, Material, MaterialId};
pub use plan::{BuildPlan, Design};
pub use schedule::{Schedule, Task};
