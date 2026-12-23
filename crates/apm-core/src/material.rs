//! What blocks are made of, and how their properties are programmed.
//!
//! A microblock is a *function* (structure, motor, battery…) wrapped in a standard outline. For
//! structural blocks the programmable quantity is the internal lattice: the same atoms give a
//! rigid beam or a soft cushion depending on how much of the block is filled, and how.

use serde::Serialize;

use crate::units::DALTON;

/// The elements the demo supply chain delivers (C29).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[allow(missing_docs)]
pub enum Element {
    H,
    C,
    N,
    O,
    Al,
    Si,
}

impl Element {
    /// Every element, in atomic-number order.
    pub const ALL: [Self; 6] = [Self::H, Self::C, Self::N, Self::O, Self::Al, Self::Si];

    /// Standard atomic weight, Da.
    pub const fn weight(self) -> f64 {
        match self {
            Self::H => 1.008,
            Self::C => 12.011,
            Self::N => 14.007,
            Self::O => 15.999,
            Self::Al => 26.982,
            Self::Si => 28.085,
        }
    }

    /// Commercial-grade source for the element, following the page (C29).
    pub const fn feedstock(self) -> &'static str {
        match self {
            Self::H | Self::C => "light hydrocarbons",
            Self::N | Self::O => "air",
            Self::Al => "soluble aluminium salts",
            Self::Si => "soluble silicates",
        }
    }
}

/// Index into [`MATERIALS`]; also the material number the renderer uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum MaterialId {
    Frame,
    Skin,
    Window,
    Tread,
    Battery,
    Motor,
    Computer,
    Conductor,
    Cushion,
    Lamp,
    Solar,
}

/// A kind of microblock and the solid it is mostly made of.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Material {
    /// Which one.
    pub id: MaterialId,
    /// Name shown to people.
    pub name: &'static str,
    /// What a block of this kind does.
    pub role: &'static str,
    /// Mass fractions by element; sums to 1.
    pub composition: &'static [(Element, f64)],
    /// Density of the solid phase, kg/m³.
    pub density: f64,
    /// Young's modulus of the solid phase, Pa.
    pub modulus: f64,
    /// Design strength of the solid phase, Pa (well below ideal strength).
    pub strength: f64,
    /// Default fraction of the block filled with solid.
    pub fill: f64,
    /// Where the solid-phase numbers come from.
    pub basis: &'static str,
}

use Element::{Al, C, H, O, Si};

const DIAMOND: &[(Element, f64)] = &[(C, 0.99), (H, 0.01)];
const SAPPHIRE: &[(Element, f64)] = &[(Al, 0.529), (O, 0.471)];
const POLYMER: &[(Element, f64)] = &[(C, 0.857), (H, 0.143)];

/// The library of block kinds, indexed by [`MaterialId`].
pub const MATERIALS: [Material; 11] = {
    const fn diamond(id: MaterialId, name: &'static str, role: &'static str, fill: f64) -> Material {
        Material {
            id,
            name,
            role,
            composition: DIAMOND,
            density: 3515.0,
            modulus: 1050e9,
            strength: 20e9,
            fill,
            basis: "bulk diamond; design strength about a fifth of ideal",
        }
    }
    [
        diamond(MaterialId::Frame, "Frame", "stiff open lattice that carries load", 0.05),
        diamond(MaterialId::Skin, "Skin", "smooth outer panels; colour from surface structure", 0.10),
        Material {
            id: MaterialId::Window,
            name: "Window",
            role: "transparent panels",
            composition: SAPPHIRE,
            density: 3980.0,
            modulus: 400e9,
            strength: 2e9,
            fill: 0.25,
            basis: "single-crystal sapphire",
        },
        Material {
            id: MaterialId::Tread,
            name: "Tread",
            role: "elastic, high-grip surfaces",
            composition: POLYMER,
            density: 940.0,
            modulus: 0.05e9,
            strength: 0.03e9,
            fill: 0.60,
            basis: "hydrocarbon elastomer",
        },
        Material {
            id: MaterialId::Battery,
            name: "Energy cell",
            role: "stores energy",
            composition: &[(C, 0.62), (Al, 0.30), (O, 0.08)],
            density: 2400.0,
            modulus: 50e9,
            strength: 0.5e9,
            fill: 0.55,
            basis: "assumed carbon–aluminium cell; chemistry not designed here",
        },
        Material {
            id: MaterialId::Motor,
            name: "Motor",
            role: "turns electric power into motion",
            composition: &[(C, 0.75), (Al, 0.20), (H, 0.05)],
            density: 3000.0,
            modulus: 300e9,
            strength: 2e9,
            fill: 0.50,
            basis: "assumed electrostatic motor blocks",
        },
        Material {
            id: MaterialId::Computer,
            name: "Computer",
            role: "senses and decides",
            composition: &[(Si, 0.70), (O, 0.15), (C, 0.10), (Al, 0.05)],
            density: 2500.0,
            modulus: 150e9,
            strength: 1e9,
            fill: 0.50,
            basis: "silicon logic; today's transistors already fit",
        },
        Material {
            id: MaterialId::Conductor,
            name: "Conductor",
            role: "carries power and signals",
            composition: &[(Al, 1.0)],
            density: 2700.0,
            modulus: 70e9,
            strength: 0.3e9,
            fill: 0.90,
            basis: "aluminium",
        },
        Material {
            id: MaterialId::Cushion,
            name: "Cushion",
            role: "soft, springy lattice",
            composition: POLYMER,
            density: 940.0,
            modulus: 0.3e9,
            strength: 0.03e9,
            fill: 0.04,
            basis: "hydrocarbon polymer foam-like lattice",
        },
        Material {
            id: MaterialId::Lamp,
            name: "Lamp",
            role: "emits light",
            composition: &[(C, 0.50), (Al, 0.26), (O, 0.24)],
            density: 3500.0,
            modulus: 300e9,
            strength: 1e9,
            fill: 0.30,
            basis: "assumed diamond/sapphire emitter",
        },
        Material {
            id: MaterialId::Solar,
            name: "Solar",
            role: "turns light into electric power",
            composition: &[(Si, 0.80), (Al, 0.10), (O, 0.10)],
            density: 2400.0,
            modulus: 130e9,
            strength: 1e9,
            fill: 0.40,
            basis: "silicon photovoltaics",
        },
    ]
};

impl MaterialId {
    /// The material's properties.
    pub fn get(self) -> &'static Material {
        &MATERIALS[self as usize]
    }
}

impl Material {
    /// Atoms per kilogram.
    pub fn atoms_per_kg(&self) -> f64 {
        self.composition.iter().map(|(element, share)| share / (element.weight() * DALTON)).sum()
    }

    /// The block's programmable lattice at a given fill.
    pub const fn lattice(&self, fill: f64) -> Lattice {
        Lattice { density: self.density, modulus: self.modulus, strength: self.strength, fill }
    }
}

/// A stretch-dominated octet-truss lattice: Deshpande, Fleck & Ashby, *J. Mech. Phys. Solids* 49
/// (2001) 1747. Effective stiffness falls only linearly with fill, which is why light parts can
/// still be stiff. Strength does too, until the struts get so thin that they buckle.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Lattice {
    density: f64,
    modulus: f64,
    strength: f64,
    /// Solid fraction, 0–1.
    pub fill: f64,
}

impl Lattice {
    /// Bulk density, kg/m³.
    pub fn density(&self) -> f64 {
        self.density * self.fill
    }
    /// Effective Young's modulus, Pa: E·ρ̄/9 for a truss, blending to the solid value when full.
    pub fn modulus(&self) -> f64 {
        self.modulus * self.blend(9.0)
    }
    /// Effective strength under pressure, Pa: σ·ρ̄/3 for a truss, blending to the solid value when full. What its struts
    /// bear is the strength of the solid or the stress at which they buckle, whichever is less. Joints between blocks
    /// are another matter: see [`crate::joint`].
    pub fn strength(&self) -> f64 {
        let truss = self.fill / 3.0 * self.strength.min(self.buckling());
        truss + (self.fill * self.strength - truss) * self.solidity()
    }
    /// Stress at which a strut buckles, Pa: Euler's π²E/4·(a/l)², with the slenderness that goes with the fill, ρ̄ =
    /// 6√2π·(a/l)². As if its ends could turn freely. If they can't, it bears up to four times that.
    fn buckling(&self) -> f64 {
        use std::f64::consts::{PI, SQRT_2};
        PI * self.modulus * self.fill / (24.0 * SQRT_2)
    }
    /// Fill at which the lattice would reach a target modulus: the "programme" for a block.
    pub fn fill_for_modulus(&self, target: f64) -> f64 {
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..40 {
            let fill = 0.5 * (low + high);
            if (Self { fill, ..*self }).modulus() < target { low = fill } else { high = fill }
        }
        high
    }
    /// The truss law ρ̄/n, blending to the solid.
    fn blend(&self, n: f64) -> f64 {
        let truss = self.fill / n;
        truss + (self.fill - truss) * self.solidity()
    }
    /// Truss laws hold below ~30 % fill; above it we interpolate to the solid (our choice).
    fn solidity(&self) -> f64 {
        ((self.fill - 0.3) / 0.7).clamp(0.0, 1.0).powi(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_is_indexed_by_id_and_mass_balanced() {
        for (index, material) in MATERIALS.iter().enumerate() {
            assert_eq!(material.id as usize, index);
            let total: f64 = material.composition.iter().map(|(_, share)| share).sum();
            assert!((total - 1.0).abs() < 1e-9, "{}: {total}", material.name);
        }
    }

    #[test]
    fn diamond_has_176_atoms_per_cubic_nanometre() {
        let pure = 3515.0 / (Element::C.weight() * DALTON) * 1e-27;
        assert!((pure - 176.2).abs() < 0.5, "{pure}");
    }

    #[test]
    fn five_percent_frame_beats_steel_per_kilogram_even_though_it_buckles() {
        let frame = MaterialId::Frame.get().lattice(0.05);
        assert!((75e6..90e6).contains(&frame.strength()), "{} Pa", frame.strength());
        let steel = 1.0e9 / 7850.0;
        assert!((3.0..4.0).contains(&(frame.strength() / frame.density() / steel)));
        // Thicker struts do not buckle.
        let dense = MaterialId::Frame.get().lattice(0.3);
        assert!((dense.strength() / (20e9 * 0.3 / 3.0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn programming_a_modulus_round_trips() {
        let base = MaterialId::Frame.get().lattice(1.0);
        for target in [1e9, 10e9, 200e9] {
            let fill = base.fill_for_modulus(target);
            let reached = MaterialId::Frame.get().lattice(fill).modulus();
            assert!((reached / target - 1.0).abs() < 1e-6, "{target} → {fill} → {reached}");
        }
    }
}
