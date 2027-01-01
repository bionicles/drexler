//! Colours. One palette for light surroundings, one for dark, blended by the system setting.

use apm_geom::Paint;
use glam::{Vec3, Vec4};

/// Colours for one setting, as sRGB hex.
struct Theme {
    paints: [(Paint, u32, f32); Paint::COUNT],
    haze: u32,
    backdrop: u32,
    vignette: u32,
    ink: u32,
}

macro_rules! paints {
    ($($paint:ident $hex:literal $gloss:literal,)*) => { [$((Paint::$paint, $hex, $gloss)),*] };
}

const LIGHT: Theme = Theme {
    paints: paints![
        Frame 0xB9BEC4 0.15, Skin 0x2F8F8B 0.80, Window 0x35505E 1.00, Tread 0x3B3F46 0.05,
        Battery 0xE3A72F 0.20, Motor 0xD9694F 0.25, Computer 0x6C5B9E 0.30, Conductor 0xE58A5C 0.45,
        Cushion 0xE9DFC8 0.00, Lamp 0xFFF1C9 0.90, Solar 0x2D4B7C 0.80, Ivory 0xF1E9D8 0.35,
        Slate 0x5F6E7C 0.25, Mustard 0xDDA63A 0.30, Coral 0xDE6E58 0.30, Floor 0xA9B1B6 0.10,
        Wall 0xD9D2C1 0.05, Glow 0xFFF3D0 0.00, Carbon 0x5C6670 0.20, Hydrogen 0xF6F2E8 0.20,
        Oxygen 0xD9543F 0.20, Nitrogen 0x4C74B8 0.20, Tool 0x2F9A8E 0.20, Block 0xCFC7B4 0.20,
        Germanium 0xC24E93 0.25,
    ],
    haze: 0x8E969B,
    backdrop: 0xEDE6D8,
    vignette: 0xD8D2C6,
    ink: 0x232A33,
};

const DARK: Theme = Theme {
    paints: paints![
        Frame 0x949CA6 0.15, Skin 0x2B918C 0.80, Window 0x24404F 1.00, Tread 0x30343B 0.05,
        Battery 0xD89C2B 0.20, Motor 0xCF5F48 0.25, Computer 0x7A68B0 0.30, Conductor 0xDD8154 0.45,
        Cushion 0xD6CBB2 0.00, Lamp 0xFFE9B0 0.90, Solar 0x34568F 0.80, Ivory 0xD9D1BF 0.35,
        Slate 0x4C5A68 0.25, Mustard 0xD49C32 0.30, Coral 0xD4634E 0.30, Floor 0x4B5661 0.10,
        Wall 0x6B7078 0.05, Glow 0xFFEDC2 0.00, Carbon 0x6B7681 0.20, Hydrogen 0xE6E1D4 0.20,
        Oxygen 0xD9543F 0.20, Nitrogen 0x5A84CC 0.20, Tool 0x35A598 0.20, Block 0xA9A394 0.20,
        Germanium 0xD264A6 0.25,
    ],
    haze: 0x343D47,
    backdrop: 0x1B232D,
    vignette: 0x0F141B,
    ink: 0x080B10,
};

/// Display radius of an atom, nm: about 85 % of its van der Waals radius, so molecules read as
/// solid bodies while neighbours stay distinct.
fn radius(paint: Paint) -> f32 {
    match paint {
        Paint::Hydrogen => 0.100,
        Paint::Oxygen | Paint::Nitrogen => 0.132,
        Paint::Germanium => 0.180,
        _ => 0.145,
    }
}

/// Theme colours in linear light, blended by `darkness` 0–1.
pub(crate) struct Colors {
    pub palette: [Vec4; Paint::COUNT],
    pub haze: Vec4,
    pub backdrop: Vec4,
    pub vignette: Vec4,
    pub ink: Vec4,
}

impl Colors {
    pub fn at(darkness: f32) -> Self {
        let mix = |light: u32, dark: u32| linear(light).lerp(linear(dark), darkness);
        let palette = std::array::from_fn(|i| {
            let ((paint, light, gloss), (_, dark, _)) = (LIGHT.paints[i], DARK.paints[i]);
            debug_assert_eq!(paint as usize, i);
            mix(light, dark).extend(gloss)
        });
        Self {
            palette,
            haze: mix(LIGHT.haze, DARK.haze).extend(1.0),
            backdrop: mix(LIGHT.backdrop, DARK.backdrop).extend(1.0),
            vignette: mix(LIGHT.vignette, DARK.vignette).extend(1.0),
            ink: mix(LIGHT.ink, DARK.ink).extend(1.0),
        }
    }
}

/// Every paint by name with its sRGB colour for light and for dark surroundings, for legends.
pub fn swatches() -> impl Iterator<Item = (Paint, u32, u32)> {
    LIGHT.paints.iter().zip(&DARK.paints).map(|((paint, light, _), (_, dark, _))| (*paint, *light, *dark))
}

/// Vectors that it takes to hold a number for every paint, four to each.
pub(crate) const FOURS: usize = Paint::COUNT.div_ceil(4);

/// Atom radii, four to a vector as the shader wants them.
pub(crate) fn radii() -> [Vec4; FOURS] {
    let radius = |index: usize| Paint::ALL.get(index).map_or(0.0, |paint| radius(*paint));
    std::array::from_fn(|i| Vec4::from_array(std::array::from_fn(|j| radius(4 * i + j))))
}

fn linear(hex: u32) -> Vec3 {
    Vec3::from_array([16, 8, 0].map(|shift| {
        let c = (hex >> shift & 0xff) as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_themes_list_paints_in_index_order() {
        for theme in [&LIGHT, &DARK] {
            for (index, (paint, ..)) in theme.paints.iter().enumerate() {
                assert_eq!(*paint as usize, index);
            }
        }
    }
    #[test]
    fn the_shader_has_room_for_just_as_many_paints() {
        for list in [format!("palette: array<vec4f, {}>", Paint::COUNT), format!("radii: array<vec4f, {FOURS}>")] {
            assert!(crate::style::COMMON.contains(&list), "{list}");
        }
    }
}
