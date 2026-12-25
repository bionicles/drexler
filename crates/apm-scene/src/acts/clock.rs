//! Clocks for machines that we watch from near and far. They slow down as the view is magnified, hurry where nobody
//! looks closely, and can be told to be at a certain point when the narrator speaks of it.

use crate::ease::{linstep, ramp};

/// Spacing of the tabulated clock, s.
pub const TICK: f32 = 0.05;

/// A stretch of time in which a clock runs `factor` times faster than usual.
#[derive(Clone, Copy, Debug)]
pub struct Hurry {
    /// When it begins, and when it is over.
    pub span: [f32; 2],
    /// How many times faster.
    pub factor: f64,
}

impl Hurry {
    /// How many times faster the clock runs at `t`.
    pub fn at(&self, t: f32) -> f64 {
        let [from, to] = self.span;
        let share = ramp(from, from + 2.0, t) * (1.0 - ramp(to - 2.0, to, t));
        self.factor.powf(f64::from(share))
    }

    /// The factor between `bounds` with which a clock arrives just in time. `late` tells whether it is late with one.
    pub fn just_in_time(span: [f32; 2], mut bounds: [f64; 2], late: impl Fn(Self) -> bool) -> Self {
        for _ in 0..50 {
            let factor = 0.5 * (bounds[0] + bounds[1]);
            bounds[usize::from(!late(Self { span, factor }))] = factor;
        }
        Self { span, factor: 0.5 * (bounds[0] + bounds[1]) }
    }
}

/// Where something has to be when.
#[derive(Clone, Debug)]
pub struct Beats {
    /// Watching times, and what it is to have reached by then. In order, and never standing still.
    pub keys: Vec<(f32, f64)>,
}

impl Beats {
    /// Evenly from key to key, with soft changes of speed.
    pub fn at(&self, t: f32) -> f64 {
        let next = self.keys.partition_point(|(at, _)| *at <= t).clamp(1, self.keys.len() - 1);
        let slope = |n: usize| {
            let secant = |n: usize| {
                let ((a, x), (b, y)) = (self.keys[n], self.keys[n + 1]);
                (y - x) / f64::from(b - a)
            };
            match n {
                0 => secant(0),
                n if n + 1 == self.keys.len() => secant(n - 1),
                // The harmonic mean never overshoots.
                n => 2.0 / (1.0 / secant(n - 1) + 1.0 / secant(n)),
            }
        };
        let ((a, x), (b, y)) = (self.keys[next - 1], self.keys[next]);
        let (long, s) = (f64::from(b - a), f64::from(linstep(a, b, t)));
        let (p, q) = (slope(next - 1) * long, slope(next) * long);
        let (s2, s3) = (s * s, s * s * s);
        x * (2.0 * s3 - 3.0 * s2 + 1.0) + p * (s3 - 2.0 * s2 + s) + y * (3.0 * s2 - 2.0 * s3) + q * (s3 - s2)
    }

    /// Whether they say anything about `t`.
    fn cover(&self, t: f32) -> bool {
        self.keys[0].0 <= t && t <= self.keys[self.keys.len() - 1].0
    }
}

/// What a clock shows at every moment of the story.
#[derive(Clone, Debug, Default)]
pub struct Clock(Vec<f64>);

impl Clock {
    /// A clock that shows `start` at first and then runs at `rate` for `duration`, except where it is `told` what to
    /// show.
    pub fn run(start: f64, duration: f32, rate: impl Fn(f32) -> f64, told: impl Fn(f32) -> Option<f64>) -> Self {
        let mut shows = start;
        let ticks = 0..=(duration / TICK) as usize + 1;
        Self(
            ticks
                .map(|tick| {
                    let (t, now) = (tick as f32 * TICK, shows);
                    shows = told(t + TICK).unwrap_or(shows + f64::from(TICK) * rate(t));
                    now
                })
                .collect(),
        )
    }

    /// The same, never showing more than `most`.
    pub fn up_to(self, most: f64) -> Self {
        Self(self.0.into_iter().map(|shows| shows.min(most)).collect())
    }

    /// What it shows at `t`.
    pub fn at(&self, t: f32) -> f64 {
        let at = f64::from((t / TICK).max(0.0));
        let index = (at as usize).min(self.0.len() - 2);
        let (a, b) = (self.0[index], self.0[index + 1]);
        a + (b - a) * (at - index as f64).min(1.0)
    }

    /// How fast it runs at `t`.
    pub fn rate(&self, t: f32) -> f64 {
        (self.at(t + TICK) - self.at(t - TICK)) / f64::from(2.0 * TICK)
    }

    /// What it shows at every tick.
    #[cfg(test)]
    pub fn ticks(&self) -> &[f64] {
        &self.0
    }
}

/// What to tell a clock: what `reading` it has when things are where any of these `beats` want them.
pub fn told<'a>(beats: &'a [Beats], reading: impl Fn(f64) -> f64 + 'a) -> impl Fn(f32) -> Option<f64> + 'a {
    move |t| beats.iter().find(|beats| beats.cover(t)).map(|beats| reading(beats.at(t)))
}

/// Leaves the clock alone.
pub fn untold(_: f32) -> Option<f64> {
    None
}
