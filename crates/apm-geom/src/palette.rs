//! What surfaces can be painted with. The renderer owns the actual colours for light and dark.

use apm_core::MaterialId;
use serde::{Deserialize, Serialize};

/// Index into the renderer's palette. The first eleven match [`MaterialId`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum Paint {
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
    Ivory,
    Slate,
    Mustard,
    Coral,
    Floor,
    Wall,
    Glow,
    Carbon,
    Hydrogen,
    Oxygen,
    Nitrogen,
    Tool,
    Block,
    Germanium,
    /// Hydrogen that glows. Its colour is worked out from its lines: see [`apm_core::glow`].
    Plasma,
}

impl Paint {
    /// Number of paints.
    pub const COUNT: usize = Self::Plasma as usize + 1;

    /// Every paint in index order.
    pub const ALL: [Self; Self::COUNT] = {
        use Paint::*;
        [
            Frame, Skin, Window, Tread, Battery, Motor, Computer, Conductor, Cushion, Lamp, Solar, Ivory, Slate,
            Mustard, Coral, Floor, Wall, Glow, Carbon, Hydrogen, Oxygen, Nitrogen, Tool, Block, Germanium, Plasma,
        ]
    };
}

impl From<MaterialId> for Paint {
    fn from(id: MaterialId) -> Self {
        Self::ALL[id as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apm_core::material::MATERIALS;

    #[test]
    fn paints_line_up_with_materials() {
        for (index, paint) in Paint::ALL.iter().enumerate() {
            assert_eq!(*paint as usize, index);
        }
        for material in &MATERIALS {
            assert_eq!(format!("{:?}", Paint::from(material.id)), format!("{:?}", material.id));
        }
    }
}
