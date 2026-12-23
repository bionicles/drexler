//! The acts of the story. Each one is a plugin: it says when it takes the stage, and draws itself.

pub mod factory;
pub mod growth;
pub mod lab;
pub mod mill;

use crate::{
    frame::Frame,
    library::Kits,
    shot::{Orbit, Viewport},
    story::Status,
    timeline::Cues,
};

/// A self-contained part of the story.
pub trait Act: Send + Sync {
    /// The times at which this act takes the stage. It stays until another act does.
    fn entrances(&self, cues: &Cues) -> Vec<f32>;
    /// Draws the moment `t` (seconds from the start of the story).
    fn compose(&self, t: f32, kits: &Kits, view: &Viewport, orbit: &Orbit, out: &mut Frame) -> Status;
}
