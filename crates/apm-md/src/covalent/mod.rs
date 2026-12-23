//! Covalent part of the potential: the second-generation reactive empirical bond order
//! (REBO2) hydrocarbon potential.
//!
//! `E = Σ_{i<j} s_ij [V_R(r_ij) − b̄_ij V_A(r_ij)]`, with the bond order
//! `b̄_ij = ½(p_ij + p_ji) + F_ij + T_ij Σ(1 − cos²ω)`.
//!
//! References
//! * D. W. Brenner, O. A. Shenderova, J. A. Harrison, S. J. Stuart, B. Ni, S. B. Sinnott,
//!   *J. Phys.: Condens. Matter* **14**, 783 (2002). Equation numbers below refer to this paper.
//! * S. J. Stuart, A. B. Tutein, J. A. Harrison, *J. Chem. Phys.* **112**, 6472 (2000), for the
//!   explicit exponent in the hydrogen-centred angular term, which the 2002 paper omits.
//!
//! The range of C–C bonds is a separate choice, [`BondRange`].
//!
//! `s_ij` is 1 for real C/H bonds. Any other value is a deliberate surrogate, see
//! [`SurrogateBond`].

mod angular;
mod order;
mod pair;
mod range;
mod rebo;
mod spline;
mod surrogate;
mod tables;
mod torsion;

pub use range::{BondRange, MAX_BOND_CUTOFF, Shade, blocks, shade};
pub use rebo::Rebo;
pub use surrogate::SurrogateBond;
