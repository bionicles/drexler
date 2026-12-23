//! Hydrogen abstraction: a C≡C• radical takes one chosen hydrogen off C(111):H.
//!
//! The reaction was proposed for mechanosynthesis by Drexler (*Nanosystems*, 1992, ch. 8) and
//! studied by Musgrave, Perry, Merkle & Goddard (*Nanotechnology* **2**, 187 (1991)); Sinnott,
//! Colton, White & Brenner (*Surf. Sci.* **316**, L1055 (1994)) simulated it with the
//! first-generation version of the potential used here.

use glam::{DVec3, dvec3};

use super::tool_run::{Approach, ToolExperiment};
use crate::build::{Tool, slab};
use crate::element::Element;
use crate::structure::Role;

/// Distance across the slab from centre to side, Å, and its thickness in bilayers.
const SLAB: (f64, usize) = (12.0, 4);

/// Heights of the tip carbon above the target's carbon. Quasi-statically the hydrogen jumps
/// across at about 2.7 Å.
const APPROACH: Approach = Approach { start: 6.0, lowest: 2.55, end: 9.0 };

/// Sets up the experiment.
pub fn experiment() -> ToolExperiment {
    let mut slab = slab(SLAB.0, SLAB.1);
    let site = slab.nearest(Element::C, DVec3::ZERO);
    let hydrogen = slab.nearest(Element::H, dvec3(0.0, 0.0, 1.1));
    slab.atoms[hydrogen].role = Role::Payload;

    let tool = Tool::new();
    let tip = slab.atoms.len() + tool.tip;
    ToolExperiment::new(slab, tool, APPROACH, (hydrogen, tip), (site, hydrogen), Vec::new())
}
