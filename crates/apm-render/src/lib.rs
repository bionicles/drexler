//! A small deferred renderer: solids and atoms go into one surface buffer, then lighting, then a
//! *style*, a plugin in WGSL that decides what the picture looks like.
//!
//! ```text
//! shadow ─┐
//! surface ┴─ light (½ res) ─ blur ─ shade(style) ─ finish (AA, scaling, encoding)
//! ```

mod geometry;
mod globals;
mod passes;
pub mod style;
pub mod theme;

pub use passes::{Quality, Renderer};
pub use style::{STYLES, Style};
pub use wgpu;
