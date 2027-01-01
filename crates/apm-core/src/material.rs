//! What blocks are made of, and how their properties are programmed.
//!
//! A microblock is a *function* (structure, motor, battery…) wrapped in a standard outline. For
//! structural blocks the programmable quantity is the internal lattice: the same atoms give a
//! rigid beam or a soft cushion depending on how much of the block is filled, and how.

use serde::Serialize;

use crate::units::DALTON;

/// The elements that everything is made of. The book's supply chain also delivers nitrogen, oxygen, aluminium and silicon
/// (C29). We do without them: the only chemistry that our mills have is the placing of carbon on diamond, and what they
/// cannot make must not turn up in a car.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[allow(missing_docs)]
pub enum Element {
    H,
    C,
}

impl Element {
    /// Every element, in atomic-number order.
    pub const ALL: [Self; 2] = [Self::H, Self::C];

    /// Standard atomic weight, Da. CIAAW (2021), https://ciaaw.org/abridged-atomic-weights.htm
    pub const fn weight(self) -> f64 {
        match self {
            Self::H => 1.008,
            Self::C => 12.011,
        }
    }

    /// Commercial-grade source for the element, following the page (C29).
    pub const fn feedstock(self) -> &'static str {
        match self {
            Self::H => "acetylene and, if needed, extra hydrogen",
            Self::C => "acetylene",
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

use Element::{C, H};

// Treat each strut as a stack of independently capped mill pieces.
const DIAMOND: &[(Element, f64)] = &[(C, crate::carbon::DIAMOND_C), (H, 1.0 - crate::carbon::DIAMOND_C)];
/// Machinery of small diamond parts, with hydrogen on every surface.
const MACHINERY: &[(Element, f64)] = &[(C, 0.97), (H, 0.03)];
const NANOTUBES: &[(Element, f64)] = &[(C, 1.0)];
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
            basis: "bulk diamond, as clear as glass; it reflects more, unless its surface is structured, and every joint between blocks dims it",
            ..diamond(MaterialId::Window, "Window", "transparent panels", 0.25)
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
            role: "stores energy in twisted ropes",
            composition: NANOTUBES,
            density: 1500.0,
            modulus: 300e9,
            strength: 4e9,
            fill: 0.80,
            basis: "twisted ropes of nanotubes with a coat of carbon; 1.35 MJ/kg measured in 2024, and 2.1 with plastic in them (doi:10.1038/s41565-024-01645-x)",
        },
        Material {
            id: MaterialId::Motor,
            name: "Motor",
            role: "turns electric power into motion",
            composition: MACHINERY,
            density: 3000.0,
            modulus: 300e9,
            strength: 2e9,
            fill: 0.50,
            basis: "assumed electrostatic motor: diamond, with nanotubes as wires",
        },
        Material {
            id: MaterialId::Computer,
            name: "Computer",
            role: "senses and decides",
            composition: MACHINERY,
            density: 3000.0,
            modulus: 150e9,
            strength: 1e9,
            fill: 0.40,
            basis: "assumed mechanical logic of diamond links and joints (Merkle et al., arXiv:1801.03534)",
        },
        Material {
            id: MaterialId::Conductor,
            name: "Conductor",
            role: "carries power and signals",
            composition: NANOTUBES,
            density: 1500.0,
            modulus: 300e9,
            strength: 4e9,
            fill: 0.90,
            basis: "spun nanotubes; by weight, 80 % of copper's conductivity (doi:10.1016/j.carbon.2020.07.058)",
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
            basis: "assumed strip of carbon that glows, behind diamond; diodes of diamond only shine in ultraviolet",
            ..diamond(MaterialId::Lamp, "Lamp", "emits light", 0.30)
        },
        Material {
            id: MaterialId::Solar,
            name: "Solar",
            role: "turns light into electric power",
            composition: NANOTUBES,
            density: 1500.0,
            modulus: 130e9,
            strength: 1e9,
            fill: 0.60,
            basis: "nanotubes and fullerenes; an early cell turned 1.3 % of light into power, with contacts of metal (arXiv:1206.5042)",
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
