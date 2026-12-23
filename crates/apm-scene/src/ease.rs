//! Interpolation helpers.

/// 0 before `a`, 1 after `b`, linear between.
pub fn linstep(a: f32, b: f32, x: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// Minimum-jerk ease: zero velocity and acceleration at both ends.
pub fn smoother(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// [`smoother`] over `[a, b]`.
pub fn ramp(a: f32, b: f32, x: f32) -> f32 {
    smoother(linstep(a, b, x))
}

/// Rises from 0 at `a` to 1 at `b`, holds, and falls back to 0 between `c` and `d`.
pub fn window(a: f32, b: f32, c: f32, d: f32, x: f32) -> f32 {
    ramp(a, b, x) * (1.0 - ramp(c, d, x))
}
