//! The way that a view takes inwards, from chamber to chamber.
//!
//! Behind each chamber there are nine that feed it. Three of them stand at the window, one above the other, and can be seen from
//! outside. The tour always goes on into the middle one. In the workshop, viewers choose.

use glam::{DVec3, Vec3};

use super::{HERO, RATIO, feeder_center};

/// Which of the three chambers at the window comes next at every stage, the lowest being 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route([u8; Self::LONGEST]);

impl Default for Route {
    /// The way of the tour.
    fn default() -> Self {
        Self([(HERO / RATIO) as u8; Self::LONGEST])
    }
}

impl Route {
    /// No factory has more stages.
    const LONGEST: usize = 24;

    /// The hatches that can be chosen, from the lowest up.
    pub(super) const HATCHES: [usize; RATIO] = [RATIO - 1, 2 * RATIO - 1, 3 * RATIO - 1];

    /// The way through these chambers, and through the middle ones from there on.
    pub fn through(rows: &[u8]) -> Self {
        let mut way = Self::default();
        for (stage, row) in way.0.iter_mut().zip(rows) {
            *stage = (*row).min(RATIO as u8 - 1);
        }
        way
    }

    /// Which chambers it goes through on the way to stage `depth`.
    pub fn to(&self, depth: usize) -> &[u8] {
        &self.0[..depth.min(Self::LONGEST)]
    }

    /// The hatch behind which it goes on from a stage.
    pub(super) fn hatch(&self, stage: u32) -> usize {
        self.0.get(stage as usize).map_or(HERO, |row| Self::HATCHES[usize::from(*row)])
    }

    /// How far its chamber at a stage is from the one on the way of the tour, in lengths of the outermost one.
    pub(super) fn aside(&self, stage: u32) -> DVec3 {
        (0..stage).map(|outer| self.step(outer)).sum()
    }

    /// The same for the point that a view looks at when it is magnified by so many stages. In between, it moves on so that the
    /// picture slides evenly.
    pub(crate) fn looks_aside(&self, zoom: f64) -> DVec3 {
        let zoom = zoom.max(0.0);
        let stage = zoom.floor();
        let ratio = RATIO as f64;
        let gone = (1.0 - ratio.powf(stage - zoom)) / (1.0 - ratio.recip());
        self.aside(stage as u32) + gone * self.step(stage as u32)
    }

    /// How much further aside the next chamber is.
    fn step(&self, outer: u32) -> DVec3 {
        let turn: Vec3 = feeder_center(self.hatch(outer)) - feeder_center(HERO);
        turn.as_dvec3() * (RATIO as f64).powi(-(outer as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_of_the_tour_goes_straight_on() {
        let way = Route::default();
        assert!((0..30).all(|stage| way.hatch(stage) == HERO && way.aside(stage) == DVec3::ZERO));
        assert_eq!(way.looks_aside(3.7), DVec3::ZERO);
    }

    #[test]
    fn the_view_slides_evenly_from_one_chamber_into_the_next() {
        let way = Route::through(&[2, 0, 1, 2]);
        assert_eq!(way.to(4), [2, 0, 1, 2]);
        for stage in 0..5 {
            let there = way.looks_aside(f64::from(stage)) - way.aside(stage);
            assert!(there.length() < 1e-12, "at stage {stage}, it looks {there} past the chamber");
        }
        // On the screen, everything is magnified. What it looks at moves on by the same distance in equal times.
        let zooms = (0..=400).map(|n| f64::from(n) / 100.0);
        let seen: Vec<DVec3> = zooms.map(|zoom| way.looks_aside(zoom)).collect();
        for (n, pair) in seen.windows(2).enumerate() {
            let moved = (pair[1] - pair[0]).length() * 3f64.powf(n as f64 / 100.0);
            assert!(moved < 0.003, "at {n}, it jumps by {moved}");
        }
    }
}
