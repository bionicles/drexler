//! What a block of one kind is made of, one level down.
//!
//! Every generic block is a 3×3×3 arrangement of smaller blocks. By symmetry a cell is one of four
//! sorts: corner, edge, face centre or core, so a recipe is four paints. The renderer applies the
//! same table per pixel, which is why a finished block looks identical whether it is drawn as
//! twenty-seven parts or as one.

use crate::palette::Paint;

/// Paints for the corner, edge, face and core cells of a block.
pub const fn recipe(paint: Paint) -> [Paint; 4] {
    use Paint::*;
    match paint {
        Frame => [Frame, Frame, Block, Computer],
        Block => [Frame, Block, Block, Conductor],
        Motor => [Frame, Motor, Conductor, Motor],
        Battery => [Frame, Battery, Battery, Conductor],
        Computer => [Frame, Computer, Conductor, Computer],
        Conductor => [Block, Conductor, Conductor, Conductor],
        Solar => [Frame, Solar, Solar, Conductor],
        Lamp => [Frame, Lamp, Lamp, Conductor],
        other => [other, other, other, other],
    }
}

/// Paint of the cell at `[i, j, k]` (each 0–2) in a block painted `paint`.
pub fn cell_paint(paint: Paint, at: [usize; 3]) -> Paint {
    recipe(paint)[at.iter().filter(|&&index| index == 1).count()]
}
