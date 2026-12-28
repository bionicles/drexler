//! Camera work: shots that frame a box, whatever the shape of the screen.

use glam::{Quat, Vec2, Vec3};

use crate::{
    ease::{ramp, smoother},
    factory::Eye,
    frame::Camera,
};

/// The output image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// Width ÷ height.
    pub aspect: f32,
    /// Height for choosing levels of detail: pixels, but no more of them than the eye can use.
    pub height: f32,
    /// Fractions of the height covered by labels above and by controls below.
    pub covered: [f32; 2],
    /// How finely to draw chambers in chambers, 0–1: see [`Least`](crate::factory::Least::new).
    pub fineness: f32,
}

impl Viewport {
    /// A canvas of `size` device pixels, `density` of them to a CSS pixel. `effort` below 1 asks for less
    /// detail, for slow machines.
    pub fn new(size: (u32, u32), density: f32, covered: [f32; 2], effort: f32) -> Self {
        /// Side of the largest square drawn in full detail, CSS pixels. Nested chambers get nine times as
        /// many with every level, so detail has to have a budget.
        const BUDGET: f32 = 900.0;
        /// How much of a dense screen's extra resolution is worth extra detail.
        const DENSEST: f32 = 1.25;
        let (width, height) = (size.0 as f32 / density, size.1 as f32 / density);
        let detail = density.clamp(1.0, DENSEST).min(BUDGET / (width * height).sqrt());
        Self { aspect: width / height, height: height * detail * effort.min(1.0), covered, fineness: 1.0 }
    }

    /// The same with other chambers in it.
    pub fn with_fineness(self, fineness: f32) -> Self {
        Self { fineness, ..self }
    }
}

/// What the viewer has done with their fingers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    /// Extra turn, radians.
    pub yaw: f32,
    /// Extra tilt, radians.
    pub pitch: f32,
    /// Distance multiplier.
    pub distance: f32,
    /// Where to look instead of at the middle of the scene: a direction in it, times the usual distance of the eye.
    pub slide: Vec3,
}

impl Orbit {
    /// How [`Self::slide`] has to change for what is in the middle of the picture to follow a finger that moves to the right and
    /// down by these shares of the picture's height.
    pub fn followed(&self, camera: &Camera, by: Vec2) -> Vec3 {
        let world_from_view = camera.rotation.inverse();
        let high = 2.0 * (0.5 * camera.fov_y).tan() * self.distance;
        world_from_view * Vec3::new(-by.x, by.y, 0.0) * high
    }
}

impl Default for Orbit {
    fn default() -> Self {
        Self { yaw: 0.0, pitch: 0.0, distance: 1.0, slide: Vec3::ZERO }
    }
}

/// A view that fits a box into the screen. Angles have one value for wide screens and one for tall
/// ones, because a long factory fits a phone only when seen from its end.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    /// Centre of the box.
    pub center: Vec3,
    /// Half-size of the box.
    pub half: Vec3,
    /// Degrees to the right of head-on: [wide, tall].
    pub yaw: [f32; 2],
    /// Degrees above the horizon: [wide, tall].
    pub pitch: [f32; 2],
}

/// Vertical field of view on wide and tall screens, radians.
const FOV: [f32; 2] = [0.62, 0.80];

impl Shot {
    /// A shot of the box around `center`.
    pub const fn new(center: Vec3, half: Vec3, yaw: [f32; 2], pitch: [f32; 2]) -> Self {
        Self { center, half, yaw, pitch }
    }

    /// Between this shot and `other`.
    pub fn blend(&self, other: &Self, t: f32) -> Self {
        let mix = |a: [f32; 2], b: [f32; 2]| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        Self {
            center: self.center.lerp(other.center, t),
            // Sizes blend by ratio, so zooming feels even.
            half: (self.half.map(f32::ln).lerp(other.half.map(f32::ln), t)).map(f32::exp),
            yaw: mix(self.yaw, other.yaw),
            pitch: mix(self.pitch, other.pitch),
        }
    }

    /// Eye position and camera for a screen.
    pub fn frame(&self, view: &Viewport, orbit: &Orbit) -> (Vec3, Camera, Eye) {
        // 0 for wide screens, 1 for phones held upright.
        let tall = smoother((1.25 - view.aspect) / 0.75);
        let pick = |pair: [f32; 2]| pair[0] + (pair[1] - pair[0]) * tall;
        let yaw = pick(self.yaw).to_radians() + orbit.yaw;
        let pitch = (pick(self.pitch).to_radians() + orbit.pitch).clamp(-0.25, 1.45);
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
        let (right, up, back) = (turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z);

        let fov = pick(FOV);
        let tan = Vec2::new((0.5 * fov).tan() * view.aspect, (0.5 * fov).tan());
        let [above, below] = view.covered;
        let free = 1.0 - above - below;
        let extent = |axis: Vec3| axis.abs().dot(self.half);
        let usual = (extent(right) / tan.x).max(extent(up) / (tan.y * free)) + 0.6 * extent(back);
        let distance = usual * orbit.distance;
        // Centre the picture in what is left free.
        let look = self.center + orbit.slide * usual - up * ((below - above) * tan.y * distance);
        let eye = look + back * distance;
        let mut camera = Camera::looking(-back, fov, distance);
        // Chambers are open at the front only. From behind, one would look at the back of a wall. So everything is cut away
        // that is closer than the scene itself, once the eye has turned to the back.
        let behind = ramp(0.0, 0.15, -back.z);
        camera.near = camera.near.max(behind * (distance - extent(back)));
        (eye, camera, Eye::new(&camera, view.aspect, view.height, view.fineness))
    }
}

/// Shots at points in time, with soft moves between them.
#[derive(Clone, Debug, Default)]
pub struct Reel(Vec<(f32, Shot)>);

impl Reel {
    /// Adds a shot that is reached at time `t`.
    pub fn at(mut self, t: f32, shot: Shot) -> Self {
        assert!(self.0.last().is_none_or(|(last, _)| *last <= t), "shots must be in order");
        self.0.push((t, shot));
        self
    }

    /// The view at time `t`.
    pub fn view(&self, t: f32) -> Shot {
        let next = self.0.partition_point(|(at, _)| *at <= t);
        match (next.checked_sub(1).map(|i| &self.0[i]), self.0.get(next)) {
            (Some((ta, a)), Some((tb, b))) => a.blend(b, smoother((t - ta) / (tb - ta))),
            (Some((_, only)), None) | (None, Some((_, only))) => *only,
            (None, None) => panic!("a reel needs at least one shot"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_always_fits_the_free_part_of_the_screen() {
        let shot = Shot::new(Vec3::new(0.2, 0.1, 0.0), Vec3::new(0.9, 0.3, 0.3), [25.0, 60.0], [12.0, 18.0]);
        for aspect in [0.46, 0.75, 1.0, 1.78, 2.4] {
            let view = Viewport { aspect, height: 1000.0, covered: [0.1, 0.2], fineness: 1.0 };
            let (eye, camera, seen) = shot.frame(&view, &Orbit::default());
            for corner in apm_geom::Aabb::centered(shot.center, shot.half).corners() {
                let p = camera.rotation * (corner - eye);
                let (x, y) = (p.x / -p.z / seen.tan_half.x, p.y / -p.z / seen.tan_half.y);
                assert!(x.abs() < 1.12, "aspect {aspect}: x {x}");
                assert!((-0.72..1.12).contains(&y), "aspect {aspect}: y {y}");
            }
        }
    }

    /// From the front and from the sides, nothing is cut away. From behind, everything is that is closer than the scene.
    #[test]
    fn from_behind_one_sees_a_section() {
        let shot = Shot::new(Vec3::ZERO, Vec3::new(0.9, 0.3, 0.3), [25.0, 60.0], [12.0, 18.0]);
        let view = Viewport { aspect: 1.5, height: 1000.0, covered: [0.0, 0.0], fineness: 1.0 };
        for degrees in -36..=36 {
            let yaw = (5.0 * degrees as f32).to_radians();
            let (eye, camera, _) = shot.frame(&view, &Orbit { yaw: yaw - 25f32.to_radians(), ..Orbit::default() });
            let is_cut = camera.near > 0.011 * camera.focus;
            assert_eq!(is_cut, eye.z < -1e-3, "{yaw}: {} of {}", camera.near, camera.focus);
            for corner in apm_geom::Aabb::centered(shot.center, shot.half).corners() {
                assert!(
                    -(camera.rotation * (corner - eye)).z > 0.99 * camera.near,
                    "{corner} is cut away at {yaw}"
                );
            }
        }
    }

    #[test]
    fn what_a_finger_holds_follows_it() {
        let shot = Shot::new(Vec3::new(0.2, 0.1, 0.0), Vec3::new(0.9, 0.3, 0.3), [25.0, 60.0], [12.0, 18.0]);
        let view = Viewport { aspect: 1.5, height: 1000.0, covered: [0.0, 0.0], fineness: 1.0 };
        let before = Orbit { yaw: 0.7, pitch: 0.2, distance: 0.6, slide: Vec3::new(0.1, 0.0, -0.05) };
        let (eye, camera, _) = shot.frame(&view, &before);
        let held = eye + camera.rotation.inverse() * Vec3::NEG_Z * camera.focus;
        let by = Vec2::new(0.2, 0.1);
        let after = Orbit { slide: before.slide + before.followed(&camera, by), ..before };
        let (eye, camera, seen) = shot.frame(&view, &after);
        let p = camera.rotation * (held - eye);
        let on_screen = 0.5 * Vec2::new(p.x, -p.y) / (-p.z * seen.tan_half.y);
        assert!((on_screen - by).length() < 1e-4, "it is at {on_screen}");
    }
}
