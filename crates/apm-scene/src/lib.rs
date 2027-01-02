//! Turns a moment in time into a list of things to draw. No graphics API in here.
//!
//! Everything is a pure function of time, which is what makes the timeline scrubbable: drawing
//! minute two never depends on having drawn minute one.

pub use apm_geom::ease;

pub mod acts;
pub mod arm;
pub mod cut;
pub mod factory;
mod file;
pub mod frame;
pub mod journey;
pub mod layer;
pub mod library;
pub mod recording;
mod service;
pub mod shot;
pub mod story;
mod surface;
mod takers;
pub mod timeline;
pub mod wearing;
pub mod workshop;

pub use frame::{Assets, AtomsId, Camera, Form, Frame, Instance, MeshId, Structure};
pub use library::Library;
