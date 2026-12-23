//! Carbon placement: a tool bonds a C₂ group to a radical site on C(111):H and leaves it behind.
//!
//! The idea is that of the germanium-based dimer placement tools of Merkle & Freitas
//! (*J. Nanosci. Nanotechnol.* **3**, 319 (2003)): the payload is held by Ge–C bonds, which are
//! weaker than the C–C bonds it forms with the workpiece, so withdrawing the tool breaks the
//! former. The potential knows no germanium. Here the apex is a carbon atom whose bond to the
//! payload is weakened, see [`GERMANIUM_SURROGATE`]. Unlike in the published tools the dimer
//! hangs from one bond instead of two, and lands on one radical site instead of two.

use super::tool_run::{Approach, ToolExperiment, ToolRun};
use crate::build::Tool;
use crate::covalent::SurrogateBond;
use crate::structure::{Role, Structure};

/// Strength of the apex–payload bond relative to C–C: the ratio of the average bond enthalpies
/// of C–Ge (238 kJ/mol) and C–C (346 kJ/mol).
pub const GERMANIUM_SURROGATE: f64 = 238.0 / 346.0;

/// Heights of the outer payload carbon above the target. The bond it forms is 1.46 Å long.
const APPROACH: Approach = Approach { start: 6.0, lowest: 1.45, end: 7.5 };

/// Sets up the experiment on the slab that `abstraction` left behind.
pub fn experiment(abstraction: &ToolExperiment, result: &ToolRun) -> ToolExperiment {
    let (site, hydrogen) = abstraction.breaks;
    let mut atoms = result.last.atoms[..abstraction.tool_start].to_vec();
    // Everything keeps its place except the hydrogen, which left with the first tool.
    atoms.remove(hydrogen);
    let site = if site > hydrogen { site - 1 } else { site };
    onto(Structure { atoms }, site)
}

/// Aims a C₂-carrying tool at the radical `site`, which must be at the origin of `slab`.
pub fn onto(slab: Structure, site: usize) -> ToolExperiment {
    let mut tool = Tool::new();
    for carbon in [tool.inner, tool.tip] {
        tool.structure.atoms[carbon].role = Role::Payload;
    }
    let [apex, inner, tip] = [tool.apex, tool.inner, tool.tip].map(|i| slab.atoms.len() + i);
    let surrogate = SurrogateBond { atoms: [apex as u32, inner as u32], strength: GERMANIUM_SURROGATE };
    ToolExperiment::new(slab, tool, APPROACH, (site, tip), (apex, inner), vec![surrogate])
}
