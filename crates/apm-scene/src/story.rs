//! The guided tour: which act is on stage, what it draws, and what the read-outs should say.

use serde::Serialize;

use crate::{
    acts::{Act, factory::FactoryTour},
    ease::window,
    frame::Frame,
    library::Kits,
    shot::{Orbit, Viewport},
    timeline::Timeline,
};

/// Facts about the current view, for the read-outs.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Status {
    /// Real width of the scene at the point of focus, m.
    pub view_width: f64,
    /// What the thing in view is, e.g. "Stage 3 of 14".
    pub place: String,
    /// Cycles per second of one arm or mechanism, in real time.
    pub hertz: Option<f64>,
    /// How many of these work side by side.
    pub parallel: Option<f64>,
    /// Real seconds that pass per second of watching.
    pub clock: f64,
    /// Drawing style this moment asks for, if any.
    pub style: Option<&'static str>,
    /// Coloured labels: paint name and meaning.
    pub legend: Vec<(&'static str, &'static str)>,
    /// Whether the chamber in view never gets anything to do, because the product is hollow there.
    pub idle: bool,
}

/// Plays the story. Every frame is computed from the time alone.
pub struct Director {
    timeline: Timeline,
    kits: Kits,
    acts: Vec<Box<dyn Act>>,
    /// Who takes the stage when: (time, act), in order.
    cast: Vec<(f32, usize)>,
}

impl Director {
    /// Rehearses all acts against the timeline.
    pub fn new(kits: Kits) -> Self {
        let timeline = Timeline::load();
        let cues = timeline.cues();
        let acts: Vec<Box<dyn Act>> =
            vec![Box::new(FactoryTour::new(&cues, timeline.duration, &kits.products[0], &kits.layer))];
        let mut cast: Vec<(f32, usize)> = acts
            .iter()
            .enumerate()
            .flat_map(|(number, act)| act.entrances(&cues).into_iter().map(move |t| (t, number)))
            .collect();
        cast.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self { timeline, kits, acts, cast }
    }

    /// The geometry handles all scenes share.
    pub fn kits(&self) -> &Kits {
        &self.kits
    }

    /// The timeline being played.
    pub fn timeline(&self) -> &Timeline {
        &self.timeline
    }

    /// Fills `out` with the moment `t`.
    pub fn compose(&self, t: f32, view: &Viewport, orbit: &Orbit, out: &mut Frame) -> Status {
        out.clear();
        out.jiggle_clock = t;
        out.veil = self.veil(t);
        let playing = self.cast.iter().rfind(|(start, _)| *start <= t).map_or(0, |(_, act)| *act);
        let mut detail = *view;
        // Looking down the length of the works exposes many adjacent mills.
        let oblique = crate::ease::ramp(0.14, 0.70, orbit.yaw.abs()) * crate::ease::ramp(1., 1.78, orbit.distance);
        detail.height *= 1. - 0.61 * oblique;
        loop {
            let status = self.acts[playing].compose(t, &self.kits, &detail, orbit, out);
            if self.kits.fits(out, &mut detail) {
                return status;
            }
            out.clear();
        }
    }

    /// Dips to the background wherever one act hands over to another.
    fn veil(&self, t: f32) -> f32 {
        const DIP: f32 = 0.45;
        let cuts = self.cast.iter().skip(1).map(|(cut, _)| *cut);
        cuts.map(|cut| window(cut - DIP, cut, cut, cut + DIP, t)).fold(0.0, f32::max)
    }
}
