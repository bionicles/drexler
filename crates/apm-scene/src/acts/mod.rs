//! The acts of the story. Each one is a plugin: it says when it takes the stage, and draws itself.

mod bay;
mod clock;
pub mod factory;
mod holds;
pub mod key;
mod recycler;
mod store;

use apm_geom::Paint;

use crate::{
    frame::Frame,
    library::Kits,
    shot::{Orbit, Viewport},
    story::Status,
    timeline::Cues,
};

/// The kind of block that we follow, from the stockroom to the mill and back again. Most kinds come together from pieces of
/// several colours, and this one shows where each colour comes from.
pub(crate) const FOLLOWED: Paint = Paint::Computer;

/// A self-contained part of the story.
pub trait Act: Send + Sync {
    /// The times at which this act takes the stage. It stays until another act does.
    fn entrances(&self, cues: &Cues) -> Vec<f32>;
    /// Draws the moment `t` (seconds from the start of the story).
    fn compose(&self, t: f32, kits: &Kits, view: &Viewport, orbit: &Orbit, out: &mut Frame) -> Status;
}
