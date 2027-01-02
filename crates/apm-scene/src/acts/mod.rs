//! What the story shows when: the tour of the factory, and the scenes that it stops for.

mod bay;
mod clock;
pub mod factory;
mod holds;
pub mod key;
mod recycler;
mod store;

use apm_geom::Paint;

/// The kind of block that we follow, from the stockroom to the mill and back again. Most kinds come together from pieces of
/// several colours, and this one shows where each colour comes from.
pub(crate) const FOLLOWED: Paint = Paint::Computer;
