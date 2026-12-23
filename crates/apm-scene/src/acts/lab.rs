//! Placing atoms, and blocks that pull each other in: recorded molecular dynamics.
//!
//! Every position comes from the simulations in `apm-md`. This act only chooses the camera and the speed:
//! each recording is played so that things happen as the narrator describes them.

use glam::{Affine3A, Vec3};

use super::Act;
use crate::{
    ease::linstep,
    frame::{Form, Frame, Instance},
    library::{Kits, Recording},
    shot::{Orbit, Shot, Viewport},
    story::Status,
    timeline::Cues,
};

/// A recording and when to play it.
struct Take {
    recording: &'static str,
    /// Watching time of the first and the last frame, s.
    start: f32,
    end: f32,
    /// Events in the recording, and when each should be seen.
    beats: &'static [&'static str],
    seen: Vec<f32>,
    shot: Shot,
    place: &'static str,
}

impl Take {
    /// Fraction of the recording shown at time `t`. Each event falls exactly on its beat; the speed is
    /// steady in between.
    fn moment(&self, recording: &Recording, t: f32) -> f32 {
        let beats = self.beats.iter().zip(&self.seen).map(|(event, seen)| (*seen, recording.event(event)));
        let mut last = (self.start, 0.0);
        for next in beats.chain([(self.end, 1.0)]) {
            if t < next.0 {
                return last.1 + (next.1 - last.1) * linstep(last.0, next.0, t);
            }
            last = next;
        }
        1.0
    }
}

/// Plays "Placing atoms" and the first line of "Blocks from blocks".
pub struct Lab {
    takes: [Take; 3],
}

impl Lab {
    /// Fits the recordings to the narration.
    pub fn new(cues: &Cues) -> Self {
        let v = Vec3::new;
        let within = |line: &str, share: f32| cues.start(line) + share * (cues.end(line) - cues.start(line));
        let bench = Shot::new(v(0.0, 0.35, 0.0), v(0.85, 0.75, 0.6), [18.0, 24.0], [10.0, 12.0]);
        let takes = [
            Take {
                recording: "abstract",
                start: cues.start("bonding"),
                beats: &["h_transfer"],
                seen: vec![within("abstract", 0.84)],
                end: cues.start("place") - 0.4,
                shot: bench,
                place: "Diamond surface",
            },
            Take {
                recording: "place",
                start: cues.start("place") - 0.4,
                beats: &["payload_bonded", "tool_released"],
                seen: vec![within("place", 0.62), within("place", 1.0)],
                end: cues.start("rate") - 0.5,
                shot: bench,
                place: "Diamond surface",
            },
            Take {
                recording: "snap",
                start: cues.start("growth"),
                beats: &["contact"],
                seen: vec![within("snap", 0.80)],
                end: cues.start("cube") - 0.5,
                shot: Shot::new(v(0.0, 0.0, 0.0), v(1.5, 2.3, 1.2), [24.0, 34.0], [10.0, 14.0]),
                place: "Two nanoblocks",
            },
        ];
        Self { takes }
    }
}

impl Act for Lab {
    fn entrances(&self, _: &Cues) -> Vec<f32> {
        self.takes.iter().map(|take| take.start).collect()
    }

    fn compose(&self, t: f32, kits: &Kits, view: &Viewport, orbit: &Orbit, out: &mut Frame) -> Status {
        let take = self.takes.iter().rfind(|take| take.start <= t).unwrap_or(&self.takes[0]);
        let recording: &Recording = kits.recording(take.recording);
        let moment = take.moment(recording, t);
        let (eye, camera, _) = take.shot.frame(view, orbit);
        out.camera = camera;
        let pose = Affine3A::from_translation(-eye);
        // The recording has its own thermal motion.
        out.draw_atoms(recording.atoms, Form::Ball, [Instance::of_atoms(pose, 0.0, 0)]);
        out.atom_updates.push((recording.atoms, recording.atoms_at(moment)));

        let recorded = f64::from(recording.run.frame_dt_fs) * (recording.run.frame_count() - 1) as f64 * 1e-15;
        let shown = f64::from(take.moment(recording, t + 0.05) - take.moment(recording, t - 0.05)) * recorded;
        let width = 2.0 * (0.5 * camera.fov_y).tan() * view.aspect * camera.focus;
        Status {
            view_width: f64::from(width) * 1e-9,
            place: take.place.into(),
            hertz: None,
            parallel: None,
            clock: shown / 0.1,
            style: None,
            legend: match take.recording {
                "snap" => vec![("Carbon", "carbon"), ("Hydrogen", "hydrogen")],
                _ => vec![
                    ("Coral", "what is being moved"),
                    ("Tool", "tool"),
                    ("Carbon", "diamond"),
                    ("Hydrogen", "hydrogen"),
                ],
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::{AtomsId, timeline::Timeline};

    #[test]
    fn events_fall_on_their_words() {
        for take in Lab::new(&Timeline::load().cues()).takes {
            let events: Vec<(String, f32)> = (1..)
                .zip(take.beats)
                .map(|(n, beat)| (beat.to_string(), n as f32 / (take.beats.len() + 1) as f32))
                .collect();
            let recording = Recording { name: String::new(), atoms: AtomsId(0), events, run: Arc::default() };
            for (beat, seen) in take.beats.iter().zip(&take.seen) {
                assert!(take.start < *seen && *seen < take.end, "{beat} is outside its scene");
                assert!((take.moment(&recording, *seen) - recording.event(beat)).abs() < 1e-5);
            }
            assert_eq!(take.moment(&recording, take.start), 0.0);
            assert_eq!(take.moment(&recording, take.end), 1.0);
        }
    }
}
