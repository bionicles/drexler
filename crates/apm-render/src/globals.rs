//! The uniform block shared by every pass (mirrors `Globals` in `common.wgsl`).

use apm_geom::{Paint, recipe::recipe};
use apm_scene::{
    Frame,
    frame::{SHADOW_REACH, SUN},
};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, UVec4, Vec3, Vec4};

use crate::theme::{Colors, radii};

/// Side of the shadowed region, in multiples of the focus distance.
const SHADOW_SPAN: f32 = 1.5;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Globals {
    clip_from_view: Mat4,
    view_from_world: Mat4,
    shadow_from_view: Mat4,
    sun: Vec4,
    viewport: Vec4,
    lens: Vec4,
    look: Vec4,
    haze: Vec4,
    backdrop: Vec4,
    vignette: Vec4,
    ink: Vec4,
    palette: [Vec4; Paint::COUNT],
    radii: [Vec4; Paint::COUNT / 4],
    recipes: [UVec4; Paint::COUNT / 4],
}

/// Per-frame settings that do not come from the scene.
#[derive(Clone, Copy)]
pub(crate) struct Settings {
    pub size: (u32, u32),
    pub darkness: f32,
    /// Internal pixels per CSS pixel.
    pub density: f32,
    pub shadow_size: u32,
}

impl Globals {
    pub fn new(frame: &Frame, settings: &Settings) -> Self {
        let camera = &frame.camera;
        let (width, height) = (settings.size.0 as f32, settings.size.1 as f32);
        let near = 0.01 * camera.focus;
        let tan_y = (0.5 * camera.fov_y).tan();
        let view_from_world = Mat4::from_quat(camera.rotation);
        let sun = view_from_world.transform_vector3(SUN).normalize();
        let colors = Colors::at(settings.darkness);
        Self {
            clip_from_view: Mat4::perspective_infinite_reverse_rh(camera.fov_y, width / height, near),
            view_from_world,
            shadow_from_view: shadow_projection(sun, camera.focus, settings.shadow_size),
            sun: sun.extend(0.85),
            viewport: Vec4::new(width, height, 1.0 / width, 1.0 / height),
            lens: Vec4::new(tan_y * width / height, tan_y, near, frame.jiggle_clock),
            look: Vec4::new(1.05 * settings.density, 0.9, settings.darkness, settings.density),
            haze: colors.haze.with_w(frame.veil),
            backdrop: colors.backdrop,
            vignette: colors.vignette,
            ink: colors.ink,
            palette: colors.palette,
            radii: radii(),
            recipes: recipes(),
        }
    }
}

/// Orthographic view from the sun over the region around the focus point.
fn shadow_projection(sun: Vec3, focus: f32, resolution: u32) -> Mat4 {
    let half = SHADOW_SPAN * focus;
    let center = Vec3::NEG_Z * focus;
    let up = if sun.y.abs() > 0.99 { Vec3::X } else { Vec3::Y };
    let turn = Mat4::look_to_rh(Vec3::ZERO, -sun, up);
    // Snapping to whole texels stops shadow edges from crawling as the camera moves.
    let texel = 2.0 * half / resolution as f32;
    let at = turn.transform_point3(center);
    let snapped = Vec3::new((at.x / texel).round() * texel, (at.y / texel).round() * texel, at.z);
    let depth = SHADOW_REACH * focus;
    Mat4::orthographic_rh(-half, half, -half, half, 0.0, 2.0 * depth)
        * Mat4::from_translation(-(snapped + Vec3::Z * depth))
        * turn
}

/// Block recipes, one `u32` per paint: corner, edge, face and core from the low byte up.
fn recipes() -> [UVec4; Paint::COUNT / 4] {
    std::array::from_fn(|i| {
        UVec4::from_array(std::array::from_fn(|j| {
            u32::from_le_bytes(recipe(Paint::ALL[4 * i + j]).map(|p| p as u8))
        }))
    })
}
