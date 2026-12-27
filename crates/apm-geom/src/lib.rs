//! Geometry for every scale from one idea: a solid is a signed-distance field ([`Shape`]).
//!
//! The same shape can be *realised* three ways: as a triangle [`mesh`], as a grid of [`blocks`], or as
//! atoms carved from a diamond [`crystal`]. Products, robot arms and molecular wheels all go through
//! this one path, so adding a new product or machine part means writing one function that returns
//! solids.

pub mod blocks;
pub mod crystal;
pub mod ease;
pub mod facet;
pub mod latch;
pub mod machines;
pub mod mesh;
pub mod mill;
pub mod palette;
pub mod products;
pub mod recipe;
pub mod shape;
mod simplify;

pub use blocks::BlockGrid;
pub use crystal::{Atom, Crystal};
pub use mesh::{Detail, Mesh, Vertex};
pub use palette::Paint;
pub use products::Product;
pub use shape::{Aabb, Shape, Solid};
