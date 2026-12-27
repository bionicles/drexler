//! Cutting a product into the blocks that a factory stage delivers.

use apm_core::{MaterialId, material::MATERIALS};
use glam::{UVec3, Vec3};

use crate::{
    mesh::{Detail, Mesh},
    palette::Paint,
    shape::{Aabb, Solid},
};

/// A product cut along three sets of parallel planes.
#[derive(Clone, Debug)]
pub struct BlockGrid {
    cuts: [Vec<f32>; 3],
}

/// One non-empty cell of a grid, ready to draw.
#[derive(Clone, Debug)]
pub struct Block {
    /// Position in the grid: x along the flow, y up, z towards the window.
    pub at: UVec3,
    /// The cell's box.
    pub cell: Aabb,
    /// Surface of the product inside the cell, relative to the cell's centre.
    pub mesh: Mesh,
}

impl BlockGrid {
    /// A grid from explicit cut positions, outer faces included.
    pub fn new(cuts: [Vec<f32>; 3]) -> Self {
        assert!(cuts.iter().all(|axis| axis.len() >= 2 && axis.is_sorted()), "cuts must be increasing");
        Self { cuts }
    }

    /// `n` equal cells along each side of a box.
    pub fn even(region: Aabb, n: u32) -> Self {
        let axis = |low: f32, high: f32| (0..=n).map(|i| low + (high - low) * i as f32 / n as f32).collect();
        Self::new(std::array::from_fn(|a| axis(region.min[a], region.max[a])))
    }

    /// The same grid after moving by `offset`, then scaling about the origin.
    pub fn moved(&self, offset: Vec3, scale: f32) -> Self {
        Self::new(std::array::from_fn(|a| self.cuts[a].iter().map(|cut| (cut + offset[a]) * scale).collect()))
    }

    /// Number of cells along each side.
    pub fn counts(&self) -> UVec3 {
        UVec3::from_array(std::array::from_fn(|a| self.cuts[a].len() as u32 - 1))
    }

    /// The box of one cell.
    pub fn cell(&self, at: UVec3) -> Aabb {
        let pick = |plus: u32| Vec3::from_array(std::array::from_fn(|a| self.cuts[a][(at[a] + plus) as usize]));
        Aabb { min: pick(0), max: pick(1) }
    }

    /// All cell positions, x fastest.
    pub fn cells(&self) -> impl Iterator<Item = UVec3> + use<> {
        let n = self.counts();
        (0..n.element_product()).map(move |i| UVec3::new(i % n.x, i / n.x % n.y, i / (n.x * n.y)))
    }

    /// Cuts one cell out of `solids` and meshes it, with real cut faces. `gap` is shaved off each
    /// face so neighbours never share a plane.
    pub fn block(&self, solids: &[Solid], at: UVec3, detail: Detail, gap: f32) -> Option<Block> {
        let cell = self.cell(at);
        let region = cell.grow(-gap);
        let pieces: Vec<Solid> = solids
            .iter()
            .filter(|solid| !solid.shape.bounds().intersect(region).is_empty())
            .map(|solid| Solid { shape: solid.shape.clone().clipped(region), ..solid.clone() })
            .collect();
        let mut mesh = Mesh::of(&pieces, detail);
        mesh.translate(-cell.center());
        (!mesh.is_empty()).then_some(Block { at, cell, mesh })
    }

    /// Every non-empty block.
    pub fn blocks<'a>(
        &'a self,
        solids: &'a [Solid],
        detail: Detail,
        gap: f32,
    ) -> impl Iterator<Item = Block> + 'a {
        self.cells().filter_map(move |at| self.block(solids, at, detail, gap))
    }
}

/// Envelope volume of each material in a product, by sampling on a grid of spacing `step`. What is painted in a colour of its
/// own, for the looks, is made of the same as the frame.
pub fn volumes(solids: &[Solid], step: f32) -> Vec<(MaterialId, f64)> {
    let per_sample = f64::from(step).powi(3);
    let mut totals = [0u64; Paint::COUNT];
    for solid in solids {
        let bounds = solid.shape.bounds();
        let n = (bounds.size() / step).ceil().as_uvec3();
        for z in 0..n.z {
            for y in 0..n.y {
                for x in 0..n.x {
                    let p = bounds.min + (UVec3::new(x, y, z).as_vec3() + 0.5) * step;
                    if solid.shape.distance(p) < 0.0 {
                        let paint = solid.paint_at(p) as usize;
                        totals[if paint < MATERIALS.len() { paint } else { MaterialId::Frame as usize }] += 1;
                    }
                }
            }
        }
    }
    MATERIALS
        .iter()
        .map(|material| (material.id, totals[material.id as usize] as f64 * per_sample))
        .filter(|(_, volume)| *volume > 0.0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::Shape;

    #[test]
    fn blocks_tile_the_product() {
        let solid = [Shape::ball(1.0).painted(Paint::Skin)];
        let grid = BlockGrid::even(solid[0].shape.bounds(), 3);
        let blocks: Vec<_> = grid.blocks(&solid, Detail::full(0.06), 0.0).collect();
        assert_eq!(blocks.len(), 27);
        for block in &blocks {
            let bounds = block.mesh.bounds();
            assert!(bounds.min.cmpge(-0.5 * block.cell.size() - 1e-3).all(), "{bounds:?}");
            assert!(bounds.max.cmple(0.5 * block.cell.size() + 1e-3).all(), "{bounds:?}");
        }
    }

    #[test]
    fn sampled_volume_matches_a_known_box() {
        let solids = [Shape::block(Vec3::new(0.5, 0.25, 1.0), 0.0).painted(Paint::Frame)];
        let volume = volumes(&solids, 0.02)[0].1;
        assert!((volume - 1.0).abs() < 0.02, "{volume}");
    }
}
