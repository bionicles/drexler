//! Carbon placement: a tool bonds a C₂ group to a radical site on C(111):H and leaves it behind.
//!
//! The idea is that of the germanium-based dimer placement tools of Merkle & Freitas
//! (*J. Nanosci. Nanotechnol.* **3**, 319 (2003)): the payload is held by a Ge–C bond, which gives
//! way before the C–C bond that the payload forms with the workpiece. The two cost nearly the same
//! energy, but the Ge–C bond is longer and softer and bears less force. The potential knows no
//! germanium. Here the apex is a carbon atom with an altered bond to the payload, see
//! [`GERMANIUM`]. Unlike in the published tools the dimer hangs from one bond instead of two, and
//! lands on one radical site instead of two.

use super::tool_run::{Approach, ToolExperiment, ToolRun};
use crate::build::Tool;
use crate::covalent::SurrogateBond;
use crate::structure::{Role, Structure};

/// The bond that stands in for Ge–C≡C, with the atoms still to be filled in.
///
/// * **Energy.** Two calculations of just this pair of bonds put Ge–C≡C at 0.95 of C–C≡C: 5.213
///   against 5.488 eV (Blue et al., arXiv 2606.13876, for a germa-adamantane tool and its carbon
///   twin) and 4.81 against 5.06 eV (Freitas & Merkle, *J. Comput. Theor. Nanosci.* **5**, 760
///   (2008), reaction set RS5). A factor of 0.94 on the bond itself gives this ratio for the whole
///   process of pulling it apart, part of which is the relaxation of the two radicals.
/// * **Length.** 1.896 Å in germylacetylene (Thomas & Laurie, *J. Chem. Phys.* **44**, 2602
///   (1966)). It takes the place of the 1.540 Å that this potential gives the C–C≡C bond of the
///   carbon tool, which is 0.08 Å too long.
/// * **Stretch.** Chosen for the stiffness. Density functional theory (B3LYP/def2-SVP,
///   `scripts/ge_c_bond.py`) gives H₃C–C≡CH 535 N/m and H₃Ge–C≡CH 307 N/m, a ratio of 0.57,
///   which is the factor on the energy divided by the square of the stretch. The breaking force
///   follows from the two: 0.76 of that of C–C≡C in this potential. Pulled apart in the same
///   calculations, the two molecules bear 7.7 and 5.5 nN, a ratio of 0.72; with the energies of
///   the cages instead of those of the small molecules it would be about 0.74.
///
/// Average bond enthalpies (238 and 346 kJ/mol, ratio 0.69) do not apply: they are those of bonds
/// between sp³ atoms, and so are the breaking forces of 3.64 and 5.53 nN in Freitas & Merkle's
/// paper, which follow from them.
pub const GERMANIUM: SurrogateBond =
    SurrogateBond { atoms: [0, 0], strength: 0.94, stretch: 1.28, length: 1.896, reference: 1.54 };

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
        let atom = &mut tool.structure.atoms[carbon];
        atom.role = Role::Payload;
        atom.position.z -= GERMANIUM.length - GERMANIUM.reference;
    }
    let [apex, inner, tip] = [tool.apex, tool.inner, tool.tip].map(|i| slab.atoms.len() + i);
    let surrogate = SurrogateBond { atoms: [apex as u32, inner as u32], ..GERMANIUM };
    ToolExperiment::new(slab, tool, APPROACH, (site, tip), (apex, inner), vec![surrogate])
}
