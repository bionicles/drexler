//! The ride along the shelves behind the hatches. They are three metres deep on average, and only their two ends are drawn: all
//! that is in between looks alike, and goes by in a blur.

use apm_core::store::DEEP as DEPTH;

use crate::{ease::ramp, factory::STOCK_BAYS};

/// From where to where most of the way is made, in bays from the hatch. From there, neither end can be seen.
const RUSH: [f32; 2] = [11.0, STOCK_BAYS as f32 - 11.0];

/// How much what we pass blurs, this many bays from the hatch.
pub fn blur(bays: f64) -> f32 {
    let bays = bays as f32;
    ramp(RUSH[0] - 4.0, RUSH[0], bays) * (1.0 - ramp(RUSH[1], RUSH[1] + 4.0, bays))
}

/// How far that is from the hatch, m, if a bay is `long` metres long.
pub fn depth(bays: f64, long: f64) -> f64 {
    let shown = bays.max(0.0) * long;
    shown + (DEPTH - STOCK_BAYS as f64 * long) * f64::from(ramp(RUSH[0], RUSH[1], bays as f32))
}

/// The same in words.
pub fn whereabouts(bays: f64, long: f64) -> String {
    match depth(bays, long) {
        near if near < 1e-3 => "Stockroom".into(),
        far => format!("Stockroom, {:.0} centimetres in", (100.0 * far).max(1.0)),
    }
}
