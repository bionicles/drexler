//! The two chemical elements the potential knows about.

use serde::{Deserialize, Serialize};

/// A chemical element. The discriminant is the index used in every parameter table and on disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Element {
    /// Carbon.
    C = 0,
    /// Hydrogen.
    H = 1,
}

impl Element {
    /// Standard atomic mass, amu.
    pub const fn mass(self) -> f64 {
        match self {
            Self::C => 12.011,
            Self::H => 1.008,
        }
    }

    /// Table index: 0 for carbon, 1 for hydrogen.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Inverse of [`Element::index`].
    pub const fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::C),
            1 => Some(Self::H),
            _ => None,
        }
    }

    /// Chemical symbol.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::C => "C",
            Self::H => "H",
        }
    }
}

/// Index of an unordered element pair in the pair tables: CC = 0, CH = 1, HH = 2.
pub const fn pair_index(a: Element, b: Element) -> usize {
    a.index() + b.index()
}
