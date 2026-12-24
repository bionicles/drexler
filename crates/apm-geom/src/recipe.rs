//! What a microblock of one kind is made of.
//!
//! A microblock is a 3×3×3 arrangement of smaller pieces, each of one kind only. A hatch pushes out three in a row, and it
//! always makes the same kind, as do the machines behind it. So the nine bars of a microblock each have one paint. By
//! symmetry a bar is at a corner, at an edge or in the core, so a recipe is three paints. The renderer applies the same
//! table per pixel, which is why a finished block looks identical whether it is drawn as twenty-seven parts or as one.
//! Everything larger than a microblock is made of whole microblocks.

use crate::palette::Paint;

/// Paints for the corner, edge and core bars of a microblock: those with a function have it between a frame and a wire.
pub const fn recipe(paint: Paint) -> [Paint; 3] {
    use Paint::*;
    match paint {
        Motor | Battery | Computer | Solar | Lamp => [Frame, paint, Conductor],
        plain => [plain; 3],
    }
}

/// Paint of the cell at `[i, j, k]` (each 0–2) in a microblock painted `paint`.
pub fn cell_paint(paint: Paint, [_, j, k]: [usize; 3]) -> Paint {
    recipe(paint)[[j, k].iter().filter(|&&index| index == 1).count()]
}
