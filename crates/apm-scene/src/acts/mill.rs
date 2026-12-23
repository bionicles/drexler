//! The molecular mill: acetylene is sorted from impurities, bound, and activated.
//!
//! Units are nanometres. Everything is driven by one beat: each beat, one pocket passes, one molecule
//! arrives and one cup moves on. A molecule's whole journey is a function of how many beats ago it set
//! out, so any moment can be drawn directly.

use std::f32::consts::{PI, TAU};

use apm_core::mill::ENCOUNTERS_PER_SECOND;
use apm_geom::mill::{PANEL, PITCH, POCKETS, PULLEY, ROTOR, SITE, STOREY, TIPS, tip_radius};
use glam::{Affine3A, Quat, Vec2, Vec3, Vec4};

use super::Act;
use crate::{
    ease::{linstep, ramp, smoother},
    factory::Eye,
    frame::{AtomsId, Form, Frame, Instance},
    library::Kits,
    shot::{Orbit, Reel, Shot, Viewport},
    story::Status,
    timeline::Cues,
};

/// Watching time per beat, s.
const BEAT: f32 = 1.25;
/// Distance between sorting rotors.
const SPACING: f32 = 13.4;
/// Number of sorting rotors.
const ROTORS: usize = 3;
/// Beats a molecule spends riding a rotor (half a turn) and drifting to the next one.
const RIDE: f32 = POCKETS as f32 / 2.0;
const DRIFT: f32 = 5.0;
/// Beats a molecule has been on its way when it comes near the first rotor: it sets out beyond the picture.
const APPROACH: f32 = 18.0;
/// Beats from the last rotor to a cup.
const HANDOVER: f32 = 2.0;
/// Hinge line of the conveyor's upper run, and the centre of its pulley.
const BELT: f32 = -1.25;
const PULLEY_X: f32 = LAST + ROTOR + 1.9;
/// Centre of the last rotor.
const LAST: f32 = SPACING * (ROTORS - 1) as f32;
/// Where the activation wheel meets the conveyor.
const STATION: f32 = PULLEY_X + 11.0;
/// Cups on the upper run of the conveyor, and on the way back up to it.
const CUPS: i32 = 46;
const CUPS_BELOW: i32 = CUPS + 4;

/// Distance of the back wall behind the machinery.
const HOUSING: f32 = 3.6;
/// Radius a carbon atom is drawn with.
const ATOM: f32 = 0.17;

/// Root-mean-square thermal displacement per axis at 300 K, nm. Bonded atoms in diamond move about
/// 0.004; atoms in a loosely held molecule about 0.008.
const SOLID: f32 = 0.0042;
const LOOSE: f32 = 0.0080;

/// Mills are stacked. This many are drawn above and below the one in focus, as far as they are in view.
const NEIGHBOURS: i32 = 4;
/// More activation wheels follow along the belt, this far apart.
const STATIONS: f32 = PITCH * 12.0;
const WHEELS: usize = 3;

/// Beats for which a tool tip carries the hydrogens it has pulled off, and which they take to leave.
const CARRIED: f32 = 0.42 * TIPS as f32;
const LEAVING: f32 = 3.0;

/// Plays the "Sorting molecules" chapter, and the part of "Placing atoms" about doing it in bulk.
pub struct MillTour {
    /// When the act begins and when it returns.
    entrances: [f32; 3],
    /// When the heat of new bonds is shown.
    heat: f32,
    reel: Reel,
}

impl MillTour {
    /// Plans camera moves around the narration.
    pub fn new(cues: &Cues) -> Self {
        let v = Vec3::new;
        let fluid = Shot::new(v(-7.2, 0.4, 0.3), v(2.3, 1.7, 1.0), [22.0, 22.0], [6.0, 6.0]);
        let rotor = Shot::new(v(-1.0, 0.0, 0.0), v(8.2, 5.2, 1.5), [16.0, 14.0], [8.0, 8.0]);
        let along = Shot::new(v(LAST - 4.0, 0.0, 0.0), v(9.5, 5.4, 1.5), [10.0, 12.0], [8.0, 8.0]);
        let belt = Shot::new(v(PULLEY_X + 4.5, -0.3, 0.0), v(6.5, 3.2, 1.5), [18.0, 20.0], [16.0, 18.0]);
        let station = Shot::new(v(STATION + 0.4, 0.3, 0.0), v(4.4, 2.6, 1.2), [20.0, 22.0], [16.0, 18.0]);
        let wall = Shot::new(v(LAST + 6.0, 0.0, 0.0), v(28.0, 27.0, 1.5), [16.0, 18.0], [8.0, 10.0]);
        let reel = Reel::default()
            .at(cues.start("molecules"), Shot { half: fluid.half * 1.15, ..fluid })
            .at(cues.start("acetylene") + 6.0, fluid)
            .at(cues.end("acetylene"), rotor)
            .at(cues.start("sort") + 4.0, rotor)
            .at(cues.end("sort") - 0.5, along)
            .at(cues.start("held") + 1.5, belt)
            .at(cues.end("held") + 0.5, station)
            .at(cues.start("rate"), Shot { half: station.half * 0.9, ..station })
            .at(cues.start("alone") + 1.0, station)
            .at(cues.end("alone") - 1.0, wall)
            .at(cues.start("motion") - 1.0, station)
            .at(cues.start("motion") + 4.0, station)
            .at(cues.end("motion") - 1.0, wall);
        let heat = cues.start("motion");
        Self { entrances: [cues.start("molecules"), cues.start("rate") - 0.5, heat - 0.4], heat, reel }
    }
}

impl Act for MillTour {
    fn entrances(&self, _: &Cues) -> Vec<f32> {
        self.entrances.to_vec()
    }

    fn compose(&self, t: f32, kits: &Kits, view: &Viewport, orbit: &Orbit, out: &mut Frame) -> Status {
        let (eye, camera, seen) = self.reel.view(t).frame(view, orbit);
        out.camera = camera;
        let hot = ramp(self.heat, self.heat + 1.5, t);
        let mut stage = Stage { kits, eye, seen, beats: (t - self.entrances[0]) / BEAT, hot, out };
        let tall = (0.5 * camera.fov_y).tan() * (camera.focus + HOUSING);
        stage.machinery();
        stage.fluid();
        stage.stream();
        // Last, so that everything in front of it saves work.
        stage.housing(self.reel.view(t).center.truncate(), Vec2::new(tall * view.aspect, tall));
        let width = 2.0 * (0.5 * camera.fov_y).tan() * view.aspect * camera.focus;
        Status {
            view_width: f64::from(width) * 1e-9,
            place: "Molecular mill".into(),
            hertz: Some(ENCOUNTERS_PER_SECOND),
            parallel: None,
            clock: 1.0 / (f64::from(BEAT) * ENCOUNTERS_PER_SECOND),
            style: None,
            legend: if t >= self.heat - 0.4 {
                vec![
                    ("Coral", "heat of new bonds: 30 million joules a kilogram"),
                    ("Slate", "moving blocks: less than a hundred"),
                ]
            } else {
                vec![
                    ("Carbon", "carbon"),
                    ("Hydrogen", "hydrogen"),
                    ("Oxygen", "impurity: carbon dioxide or water"),
                    ("Nitrogen", "impurity: nitrogen"),
                ]
            },
        }
    }
}

/// One moment of the mill.
struct Stage<'a> {
    kits: &'a Kits,
    eye: Vec3,
    seen: Eye,
    beats: f32,
    /// How clearly the heat of new bonds shows.
    hot: f32,
    out: &'a mut Frame,
}

impl Stage<'_> {
    /// Draws a group of atoms in each of `poses`, in every mill, where in view.
    fn draw(&mut self, atoms: AtomsId, poses: impl IntoIterator<Item = Affine3A>, jiggle: f32) {
        self.draw_numbered(atoms, (0..).zip(poses), jiggle);
    }

    /// The same for copies that come and go: each keeps its number, so that it goes on trembling as it did.
    fn draw_numbered(&mut self, atoms: AtomsId, poses: impl IntoIterator<Item = (u32, Affine3A)>, jiggle: f32) {
        self.draw_warm(atoms, poses.into_iter().map(|(number, pose)| (number, pose, 0.0)), jiggle);
    }

    /// The same for things as hot as the third number says. Heat is jiggling, so they also tremble more.
    fn draw_warm(&mut self, atoms: AtomsId, poses: impl IntoIterator<Item = (u32, Affine3A, f32)>, jiggle: f32) {
        let (eye, seen, radius) = (self.eye, self.seen, self.kits.reach[atoms.0 as usize]);
        let instances = poses.into_iter().flat_map(|(number, pose, heat)| {
            (-NEIGHBOURS..=NEIGHBOURS).filter_map(move |storey| {
                let shift = Vec3::Y * (storey as f32 * STOREY) - eye;
                let number = number.wrapping_add(1009 * atoms.0 + 4001 * (storey + NEIGHBOURS) as u32);
                let pose = seen
                    .sees(shift + Vec3::from(pose.translation), radius)
                    .then(|| Affine3A::from_translation(shift) * pose)?;
                Some(Instance::of_atoms(pose, jiggle * (1.0 + 2.0 * heat), number).heat(heat))
            })
        });
        self.out.draw_atoms(atoms, Form::Disc, instances);
    }

    /// The back wall: every tile that a view `half` wide and tall around `center` can reach, with room to
    /// spare for the camera looking at it askew. Hazy, so that it stays in the background.
    fn housing(&mut self, center: Vec2, half: Vec2) {
        const HAZE: f32 = 0.78;
        // Pixels per atom radius below which nobody can tell atoms from a flat wall.
        const SMALLEST: f32 = 1.7;
        let eye = Affine3A::from_translation(-self.eye);
        let half = half * 1.25 + PANEL;
        let backing = Affine3A::from_scale_rotation_translation(
            (3.0 * half).extend(1.0),
            Quat::IDENTITY,
            center.extend(-HOUSING - 0.2),
        );
        self.out.draw(self.kits.mill.backing, Instance::new(eye * backing).haze(HAZE));
        if self.seen.pixels(Vec3::Z * (self.eye.z + HOUSING), ATOM) < SMALLEST {
            return;
        }
        let first = ((center - half) / PANEL).floor().as_ivec2();
        let last = ((center + half) / PANEL).ceil().as_ivec2();
        let seen = self.seen;
        let tiles =
            (first.x..=last.x).flat_map(|x| (first.y..=last.y).map(move |y| Vec2::new(x as f32, y as f32)));
        let instances = tiles
            .map(|at| eye * Affine3A::from_translation((at * PANEL).extend(-HOUSING)))
            .filter(|pose| seen.sees(pose.translation.into(), PANEL))
            .map(|pose| Instance::of_atoms(pose, 0.0, 0).haze(HAZE));
        self.out.draw_atoms(self.kits.mill.panel, Form::Disc, instances);
    }

    fn machinery(&mut self) {
        let mill = self.kits.mill;
        let still = Affine3A::from_translation;
        let rotors = || (0..ROTORS).map(|n| Vec3::X * (n as f32 * SPACING));
        let turn = Quat::from_rotation_z(-TAU * self.beats / POCKETS as f32);
        self.draw(mill.rotor, rotors().map(|at| Affine3A::from_rotation_translation(turn, at)), SOLID);
        self.draw(mill.wall, rotors().map(still), SOLID);

        let beats = self.beats;
        let first = beats.fract() - CUPS_BELOW as f32;
        let hot = self.hot;
        let cups = (0..CUPS_BELOW + CUPS).map(|n| {
            let along = first + n as f32;
            (started(beats, n as f32), belt(along), hot * warmth(along))
        });
        self.draw_warm(mill.cup, cups, SOLID);
        let rail = (0..CUPS).map(|n| still(Vec3::new(PULLEY_X + 1.0 + n as f32 * PITCH, BELT, 0.0)));
        self.draw(mill.rail, rail, SOLID);
        let roll = Quat::from_rotation_z(-self.beats * PITCH / PULLEY);
        let hub = Vec3::new(PULLEY_X, BELT - PULLEY, 0.0);
        self.draw(mill.pulley, [Affine3A::from_rotation_translation(roll, hub)], SOLID);
        self.draw(mill.wheel, (0..WHEELS).map(|n| wheel(n, beats)), SOLID);
        let axles = rotors().chain([hub]).chain((0..WHEELS).map(wheel_center));
        self.draw(mill.axle, axles.map(still), SOLID);
    }

    /// Molecules that are just wandering about, each in its own small region so that none overlap.
    /// Impurities thin out by the same factor at every rotor. (Real cascades do far better per stage;
    /// at the true ratio you would never see one here.)
    fn fluid(&mut self) {
        const CELL: Vec3 = Vec3::new(1.05, 1.14, 1.25);
        const ROWS: i32 = 15;
        let mill = self.kits.mill;
        let mut crowd: [Vec<Affine3A>; 4] = Default::default();
        for chamber in 0..ROTORS as i32 {
            let share = 0.34 * 0.12f32.powi(chamber);
            let left = chamber as f32 * SPACING - SPACING + 2.6;
            // The first chamber reaches back to where the feedstock comes from.
            let columns = if chamber == 0 { 24 } else { 8 };
            for index in 0..columns * ROWS * 2 {
                let seed = (chamber * 1000 + index) as u32;
                let (column, row, layer) = (index % columns, index / columns % ROWS, index / (columns * ROWS));
                let cell = Vec3::new((column + 8 - columns) as f32, (row - ROWS / 2) as f32, layer as f32 - 0.5);
                // Nudged off the grid by as much as leaves room to wander without touching a neighbour.
                let nudge = Vec3::from_array(std::array::from_fn(|axis| noise(seed, 80 + axis as u32) - 0.5));
                let home = Vec3::new(left, 0.0, 0.0) + (cell + 0.5 * Vec3::X) * CELL + 0.62 * nudge;
                let near_rotor = (0..ROTORS).any(|rotor| {
                    let center = Vec2::X * (rotor as f32 * SPACING);
                    home.truncate().distance(center) < ROTOR + 0.75
                });
                // The feedstock stream itself runs along the middle.
                let in_stream = home.y.abs() < 0.8;
                if near_rotor || in_stream || noise(seed, 9) > 0.82 {
                    continue;
                }
                let pose = Affine3A::from_rotation_translation(
                    tumble(seed, self.beats),
                    home + 0.12 * drift(seed, self.beats),
                );
                let kind = if noise(seed, 5) < share { 1 + seed as usize % 3 } else { 0 };
                crowd[kind].push(pose);
            }
        }
        let [acetylene, others @ ..] = crowd;
        self.draw(mill.acetylene, acetylene, LOOSE);
        for (kind, poses) in mill.impurities.into_iter().zip(others) {
            self.draw(kind, poses, LOOSE);
        }
    }

    /// The molecules that go all the way through: one per beat.
    fn stream(&mut self) {
        let (mill, beats) = (self.kits.mill, self.beats);
        let ages = (0..100 + APPROACH as i32).map(|n| beats.fract() + n as f32 - APPROACH);
        let journeys: Vec<(f32, u32)> = ages.map(|age| (age, started(beats, age.floor()))).collect();
        let activated = arrival_at_belt() + (STATION - PULLEY_X) / PITCH;
        let (fresh, active): (Vec<_>, Vec<_>) = journeys.into_iter().partition(|(age, _)| *age < activated);
        let poses = |molecules: Vec<(f32, u32)>| {
            molecules.into_iter().map(move |(age, seed)| (seed, journey(age, seed, beats)))
        };
        self.draw_numbered(mill.acetylene, poses(fresh), LOOSE);
        let hot = self.hot;
        let warm =
            |&(age, seed): &(f32, u32)| (seed, journey(age, seed, beats), hot * warmth(age - arrival_at_belt()));
        self.draw_warm(mill.dimer, active.iter().map(warm), SOLID);

        let carried = active.into_iter().map(|(age, seed)| (seed, age - activated));
        let poses = carried
            .filter(|(_, since)| *since < CARRIED + LEAVING)
            .map(|(seed, since)| (seed, pulled_off(since, beats)));
        self.draw_numbered(mill.hydrogens, poses, LOOSE);
    }
}

/// Centre of an activation wheel: its tips just touch the molecules in the cups.
fn wheel_center(number: usize) -> Vec3 {
    Vec3::new(STATION + number as f32 * STATIONS, BELT + SITE + tip_radius() - 0.12, 0.0)
}

/// An activation wheel rolls over the conveyor, one tip per cup, against the rotors' sense.
fn wheel(number: usize, beats: f32) -> Affine3A {
    // A tip points straight down exactly when a cup's site is under the centre.
    let center = wheel_center(number);
    let cups = beats - (center.x - PULLEY_X) / PITCH;
    let angle = -0.5 * PI + TAU * cups / TIPS as f32;
    Affine3A::from_rotation_translation(Quat::from_rotation_z(angle), center)
}

/// The number of what set out `ago` whole beats before the latest: the same from beat to beat.
fn started(beats: f32, ago: f32) -> u32 {
    (beats.floor() - ago + 4096.0) as u32
}

/// Beats from setting out until lying in a cup at the top of the pulley.
fn arrival_at_belt() -> f32 {
    DRIFT + ROTORS as f32 * RIDE + (ROTORS - 1) as f32 * DRIFT + HANDOVER
}

/// Where a molecule is, `age` beats after it came near the first rotor.
fn journey(age: f32, seed: u32, beats: f32) -> Affine3A {
    let along_axis = Quat::from_rotation_y(0.5 * PI);
    let leg = RIDE + DRIFT;
    let sorting = ROTORS as f32 * leg;
    if age < sorting {
        let rotor = (age / leg).floor().max(0.0);
        let center = Vec3::X * (rotor * SPACING);
        let within = age - rotor * leg;
        if within >= DRIFT {
            // Riding over the top in a pocket.
            let angle = PI - TAU * (within - DRIFT) / POCKETS as f32;
            let spot = center + ROTOR * Vec3::new(angle.cos(), angle.sin(), 0.0);
            return Affine3A::from_rotation_translation(along_axis, spot);
        }
        // Drifting through the fluid towards the next pocket.
        let t = within / DRIFT;
        let (from, to) = (center - Vec3::X * (SPACING - ROTOR), center - Vec3::X * ROTOR);
        // How far along it is, how freely it wanders, and how freely it tumbles. Those from the feedstock are on the
        // move already; the others start from rest in a pocket.
        let (way, wander, loose) = match (rotor == 0.0, t < 0.5) {
            (true, true) => (t + t.max(0.0).powi(2) * (1.0 - t), 1.0, 1.0),
            (true, false) => (t + t * t * (1.0 - t), (PI * t).sin(), 1.0),
            _ => (smoother(t), (PI * t).sin(), ramp(0.0, 0.25, t)),
        };
        let spot = from.lerp(to, way) + 0.55 * wander * drift(seed, beats) * Vec3::new(0.6, 1.0, 0.8);
        let turn = blend(along_axis, tumble(seed, beats), loose * (1.0 - ramp(0.65, 1.0, t)));
        return Affine3A::from_rotation_translation(turn, spot);
    }
    // On a cup, after a short handover from the last rotor.
    let cup = belt(age - arrival_at_belt());
    let seat = cup * Affine3A::from_translation(Vec3::Y * SITE);
    let t = smoother((age - sorting) / HANDOVER);
    let (_, turn, spot) = seat.to_scale_rotation_translation();
    let leaving = Vec3::X * (LAST + ROTOR);
    let arc = Vec3::Y * 0.7 * (PI * t).sin();
    Affine3A::from_rotation_translation(along_axis.slerp(turn, t), leaving.lerp(spot, t) + arc)
}

/// Where two hydrogens are, `since` beats after a tool tip pulled them off: they ride up on the tip, are let go near
/// the top, and leave through the housing.
fn pulled_off(since: f32, beats: f32) -> Affine3A {
    let tip = (since - (beats - (STATION - PULLEY_X) / PITCH)).round().rem_euclid(TIPS as f32);
    let spoke = Quat::from_rotation_z(tip * TAU / TIPS as f32);
    let on_tip =
        Affine3A::from_rotation_translation(Quat::from_rotation_z(0.5 * PI), Vec3::X * (tip_radius() - 0.14));
    let free = (since - CARRIED).max(0.0);
    let held = wheel(0, beats - free) * Affine3A::from_quat(spoke) * on_tip;
    // They keep the speed they had, one pitch per beat along the rim, until they slow down.
    let rim = Vec3::from(held.translation) - wheel_center(0);
    let along = rim.cross(Vec3::NEG_Z).normalize() * PITCH * free * (1.0 - 0.5 * free / LEAVING);
    let away = Vec3::NEG_Z * (HOUSING + 0.6) * ramp(0.0, LEAVING, free);
    Affine3A::from_translation(along + away) * held
}

/// How hot a cup is, `n` cups past the top of the pulley. Under every activation wheel new bonds form, and what
/// they let go of is heat, which then spreads.
fn warmth(n: f32) -> f32 {
    let station = (STATION - PULLEY_X) / PITCH;
    let past = (0..WHEELS).map(|wheel| n - station - wheel as f32 * STATIONS / PITCH);
    past.map(|past| linstep(-0.1, 0.2, past) * (-past.max(0.0) / 2.5).exp()).fold(0.0, f32::max)
}

/// Pose of the conveyor `n` cups past the top of the pulley. Negative: still on its way up.
fn belt(n: f32) -> Affine3A {
    let distance = n * PITCH;
    let half_turn = PI * PULLEY;
    if distance >= 0.0 {
        Affine3A::from_translation(Vec3::new(PULLEY_X + distance, BELT, 0.0))
    } else if distance > -half_turn {
        let angle = distance / PULLEY;
        let spot = Vec3::new(PULLEY_X + PULLEY * angle.sin(), BELT - PULLEY + PULLEY * angle.cos(), 0.0);
        Affine3A::from_rotation_translation(Quat::from_rotation_z(-angle), spot)
    } else {
        let spot = Vec3::new(PULLEY_X - half_turn - distance, BELT - 2.0 * PULLEY, 0.0);
        Affine3A::from_rotation_translation(Quat::from_rotation_z(PI), spot)
    }
}

/// A repeatable random number in 0–1.
fn noise(seed: u32, stream: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9) ^ stream.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// Smooth wandering within the unit cube: two waves per axis, with periods that never line up.
fn drift(seed: u32, beats: f32) -> Vec3 {
    let wave = |axis: u32| {
        let phase = |k: u32| TAU * noise(seed, 20 + axis * 4 + k);
        let rate = |k: u32| 0.9 + 1.5 * noise(seed, 40 + axis * 4 + k);
        0.6 * (rate(0) * beats + phase(0)).sin() + 0.4 * (2.1 * rate(1) * beats + phase(1)).sin()
    };
    Vec3::new(wave(0), wave(1), wave(2))
}

/// From `a` to `b`, always the same way round. (Taking the shorter way would flip things over whenever the other
/// way becomes the shorter one.)
fn blend(a: Quat, b: Quat, t: f32) -> Quat {
    Quat::from_vec4(Vec4::from(a).lerp(b.into(), t).normalize())
}

/// Smooth tumbling.
fn tumble(seed: u32, beats: f32) -> Quat {
    let spin = |k: u32| (noise(seed, 60 + k) - 0.5) * 2.4 * beats + TAU * noise(seed, 70 + k);
    Quat::from_euler(glam::EulerRot::XYZ, spin(0), spin(1), spin(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_molecule_ever_jumps() {
        for step in 0..15_000 {
            let age = step as f32 * 0.005 - APPROACH;
            let place = |age: f32| Vec3::from(journey(age, 7, age).translation);
            let moved = place(age).distance(place(age + 0.005));
            assert!(moved < 0.05, "jumped {moved} nm at age {age}");
        }
    }

    #[test]
    fn hydrogens_leave_smoothly_and_end_up_behind_the_housing() {
        let pulled = |since: f32| Vec3::from(pulled_off(since, 40.0 + since).translation);
        let end = CARRIED + LEAVING;
        let steps = 2_000;
        let step = end / steps as f32;
        let speeds: Vec<Vec3> =
            (0..steps).map(|i| (pulled((i + 1) as f32 * step) - pulled(i as f32 * step)) / step).collect();
        for pair in speeds.windows(2) {
            assert!(pair[0].distance(pair[1]) < 0.1, "speed jumps from {} to {}", pair[0], pair[1]);
        }
        assert!(pulled(end).z < -HOUSING - 0.5);
    }

    #[test]
    fn cups_and_tips_meet_in_step() {
        // The conveyor moves one pitch per beat, and so does the wheel's working circle.
        let per_beat = TAU / TIPS as f32 * tip_radius();
        assert!((per_beat - PITCH).abs() < 1e-5);
        assert!(belt(0.0).translation.distance(belt(1.0).translation) - PITCH < 1e-5);
    }
}
